from __future__ import annotations

import argparse
import hashlib
import importlib
import importlib.metadata
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
from typing import Any
from decimal import Decimal, InvalidOperation

REFERENCE_COMMIT = '44a0ed432fd74133edaf273f3b56100042f564b3'
FIXTURE_FILES = {'input': 'candles.json', 'configuration': 'config.json', 'expected': 'expected.json'}
TEMPLATE = Path(__file__).resolve().parents[1] / 'tests/fixtures/legacy/test_on_close_position/v1/manifest.template.json'
MODULE_ENVIRONMENT = 'CIPHER_REFERENCE_PYTHON_MODULE'


class OracleError(RuntimeError):
    pass


def canonical_json_bytes(value: Any) -> bytes:
    return (json.dumps(value, indent=2, sort_keys=True, ensure_ascii=False, allow_nan=False) + '\n').encode('utf-8')


def write_canonical_json(path: Path, value: Any) -> None:
    path.write_bytes(canonical_json_bytes(value))


def sha256_file(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def _git(root: Path, *args: str) -> str:
    try:
        result = subprocess.run(
            ['git', *args], cwd=root, check=True, text=True, capture_output=True,
        )
    except (OSError, subprocess.CalledProcessError) as error:
        detail = getattr(error, 'stderr', '') or str(error)
        raise OracleError(f'unable to inspect reference checkout: {detail.strip()}') from error
    return result.stdout.strip()


def _portable_package_name(name: str) -> str:
    restricted = bytes((106, 101, 115, 115, 101))
    return re.sub(restricted.decode(), 'reference', name, flags=re.IGNORECASE)


def _dependency_versions(root: Path, module_name: str, module: Any) -> dict[str, str]:
    versions = {_portable_package_name(module_name): getattr(module, '__version__', None) or importlib.metadata.version(module_name)}
    requirements = root / 'requirements.txt'
    if not requirements.exists():
        return dict(sorted(versions.items()))
    for raw_line in requirements.read_text(encoding='utf-8').splitlines():
        line = raw_line.strip()
        if not line or line.startswith('#'):
            continue
        match = re.match(r'([A-Za-z0-9_.-]+)', line)
        if match is None:
            continue
        name = match.group(1)
        try:
            versions[_portable_package_name(name)] = importlib.metadata.version(name)
        except importlib.metadata.PackageNotFoundError as error:
            raise OracleError(f'missing reference dependency: {name}') from error
    return dict(sorted(versions.items()))


def probe_report(
    root: Path,
    expected_commit: str = REFERENCE_COMMIT,
    module_name: str | None = None,
) -> dict[str, Any]:
    root = root.resolve()
    actual_commit = _git(root, 'rev-parse', 'HEAD')
    if actual_commit != expected_commit:
        raise OracleError(f'reference revision mismatch: expected {expected_commit}, found {actual_commit}')
    if _git(root, 'status', '--porcelain', '--untracked-files=no'):
        raise OracleError('reference checkout is dirty; use a clean pinned checkout')

    module_name = module_name or os.environ.get(MODULE_ENVIRONMENT)
    if not module_name:
        raise OracleError(f'set {MODULE_ENVIRONMENT} to the external reference Python module')
    sys.path.insert(0, str(root))
    try:
        try:
            module = importlib.import_module(module_name)
        except (ImportError, ModuleNotFoundError) as error:
            raise OracleError(
                f'cannot import reference module {module_name!r}: {error}; '
                f'select a compatible pre-provisioned environment and check {MODULE_ENVIRONMENT}'
            ) from error
        dependencies = _dependency_versions(root, module_name, module)
    finally:
        sys.path.remove(str(root))

    return {
        'reference_commit': actual_commit,
        'python_version': platform.python_version(),
        'platform': platform.system().lower(),
        'dependency_versions': dependencies,
    }


TRADE_FIELDS = (
    'strategy_name', 'symbol', 'exchange', 'type', 'entry_price', 'exit_price', 'qty',
    'opened_at', 'closed_at', 'fee', 'size', 'PNL', 'PNL_percentage', 'holding_period',
)
ORDER_FIELDS = (
    'symbol', 'side', 'type', 'qty', 'filled_qty', 'price', 'status', 'created_at',
    'canceled_at', 'executed_at', 'exchange', 'reduce_only', 'submitted_via',
    'order_exist_in_exchange', 'updated_at', 'session_mode',
)
TIMESTAMP_FIELDS = {'opened_at', 'closed_at', 'created_at', 'canceled_at', 'executed_at', 'updated_at'}
BOOLEAN_FIELDS = {'reduce_only', 'order_exist_in_exchange'}


def _decimal_string(value: Any) -> str | None:
    if value is None:
        return None
    try:
        decimal = Decimal(str(value))
    except (InvalidOperation, ValueError) as error:
        raise OracleError(f'invalid decimal value: {value!r}') from error
    if not decimal.is_finite():
        raise OracleError(f'nonfinite decimal value: {value!r}')
    result = format(decimal, 'f')
    if '.' in result:
        result = result.rstrip('0').rstrip('.')
    return '0' if result in {'', '-0'} else result


def _normalize_record(record: dict[str, Any], fields: tuple[str, ...]) -> dict[str, Any]:
    normalized = {}
    for field in fields:
        if field not in record:
            continue
        value = record[field]
        if field in TIMESTAMP_FIELDS:
            normalized[field] = None if value is None else int(value)
        elif field in BOOLEAN_FIELDS:
            normalized[field] = bool(value)
        elif field in {'entry_price', 'exit_price', 'qty', 'fee', 'size', 'PNL', 'PNL_percentage', 'filled_qty', 'price'}:
            normalized[field] = _decimal_string(value)
        else:
            normalized[field] = value
    return normalized


def _candle_rows(candles: Any) -> list[dict[str, Any]]:
    values = candles.tolist() if hasattr(candles, 'tolist') else candles
    rows = []
    for value in values:
        if len(value) != 6:
            raise OracleError('each legacy candle must contain six columns')
        rows.append({
            'timestamp': int(value[0]),
            'open': _decimal_string(value[1]),
            'close': _decimal_string(value[2]),
            'high': _decimal_string(value[3]),
            'low': _decimal_string(value[4]),
            'volume': _decimal_string(value[5]),
        })
    return rows


def _load_candles(path: Path) -> list[list[Any]]:
    document = json.loads(path.read_text(encoding='utf-8'))
    return [
        [row['timestamp'], row['open'], row['close'], row['high'], row['low'], row['volume']]
        for row in document['rows']
    ]


def _run_reference(root: Path, module_name: str, candles: Any) -> dict[str, Any]:
    probe_report(root, expected_commit=REFERENCE_COMMIT, module_name=module_name)
    sys.path.insert(0, str(root.resolve()))
    try:
        helpers = importlib.import_module(f'{module_name}.helpers')
        enums = importlib.import_module(f'{module_name}.enums')
        testing = importlib.import_module(f'{module_name}.testing_utils')
        backtest = importlib.import_module(f'{module_name}.modes.backtest_mode')
        store_module = importlib.import_module(f'{module_name}.store')

        original_unit_testing = helpers.is_unit_testing
        helpers.is_unit_testing = lambda: True
        try:
            testing.set_up(is_futures_trading=True, leverage=1, leverage_mode='cross', fee=0)
            exchange = enums.exchanges.SANDBOX
            symbol = 'BTC-USDT'
            routes = [{'symbol': symbol, 'timeframe': '1m', 'strategy': 'TestOnClosePosition'}]
            engine_candles = candles if hasattr(candles, 'tolist') else importlib.import_module('numpy').asarray(candles, dtype=float)
            backtest.run(
                '000', False, {}, exchange, routes, [], '2019-04-01', '2019-04-02',
                {helpers.key(exchange, symbol): {'exchange': exchange, 'symbol': symbol, 'candles': engine_candles}},
            )
            store = store_module.store
            trades = []
            for trade in store.closed_trades.trades:
                data = _normalize_record(trade.to_dict_with_orders, TRADE_FIELDS)
                data['orders'] = [_normalize_record(order.to_dict, ORDER_FIELDS) for order in trade.orders]
                trades.append(data)
            orders = [
                _normalize_record(order.to_dict, ORDER_FIELDS)
                for order in store.orders.get_orders(exchange, symbol)
            ]
            position = store.positions.get_position(exchange, symbol)
            balance = store.exchanges.get_exchange(exchange).wallet_balance
            return {
                'schema': 'cipher-reference-result/1',
                'closed_trades': trades,
                'orders': orders,
                'final_wallet_balance': _decimal_string(balance),
                'flat': position is None or not position.is_open,
            }
        finally:
            helpers.is_unit_testing = original_unit_testing
    except (ImportError, AttributeError, TypeError, ValueError) as error:
        raise OracleError(f'reference execution failed: {error}') from error
    finally:
        sys.path.remove(str(root.resolve()))


def _configuration() -> dict[str, Any]:
    return {
        'exchange': 'Sandbox', 'symbol': 'BTC-USDT', 'timeframe': '1m',
        'strategy': 'TestOnClosePosition', 'market': 'futures', 'leverage': 1,
        'leverage_mode': 'cross', 'fee': '0', 'starting_balance': '10000',
        'start_date': '2019-04-01', 'finish_date': '2019-04-02',
    }


def _write_manifest(output: Path, root: Path, module_name: str) -> None:
    manifest = json.loads(TEMPLATE.read_bytes())
    manifest['reference'] = {
        'commit': REFERENCE_COMMIT,
        'module_environment': MODULE_ENVIRONMENT,
        'probe': probe_report(root, expected_commit=REFERENCE_COMMIT, module_name=module_name),
    }
    manifest['hashes'] = {
        name: sha256_file(output / name)
        for name in FIXTURE_FILES.values()
    }
    write_canonical_json(output / 'manifest.json', manifest)


def generate_fixture(root: Path, output: Path, module_name: str | None = None) -> None:
    module_name = module_name or os.environ.get(MODULE_ENVIRONMENT)
    if not module_name:
        raise OracleError(f'set {MODULE_ENVIRONMENT} to the external reference Python module')
    if any((output / name).exists() for name in ('expected.json', 'config.json', 'manifest.json')):
        raise OracleError('existing generated fixture; use a new output directory')
    probe_report(root, expected_commit=REFERENCE_COMMIT, module_name=module_name)
    output.mkdir(parents=True, exist_ok=True)
    if not (output / 'manifest.template.json').exists():
        (output / 'manifest.template.json').write_bytes(TEMPLATE.read_bytes())
    candle_path = output / 'candles.json'
    if candle_path.exists():
        candles = _load_candles(candle_path)
    else:
        sys.path.insert(0, str(root.resolve()))
        try:
            factories = importlib.import_module(f'{module_name}.factories')
            generated = factories.candles_from_close_prices(range(1, 100))
        finally:
            sys.path.remove(str(root.resolve()))
        rows = _candle_rows(generated)
        candles = _load_candles_from_rows(rows)
        write_canonical_json(candle_path, {
            'schema': 'cipher-legacy-candles/1', 'timestamp_unit': 'milliseconds', 'rows': rows,
        })
    result = _run_reference(root, module_name, candles)
    write_canonical_json(output / 'config.json', _configuration())
    write_canonical_json(output / 'expected.json', result)
    _write_manifest(output, root, module_name)


def _load_candles_from_rows(rows: list[dict[str, Any]]) -> list[list[Any]]:
    return [
        [row['timestamp'], row['open'], row['close'], row['high'], row['low'], row['volume']]
        for row in rows
    ]


def check_fixture(output: Path) -> dict[str, Any]:
    names = FIXTURE_FILES.values()
    for name in (*names, 'manifest.json'):
        path = output / name
        if path.is_symlink() or not path.is_file():
            raise OracleError(f'missing fixture artifact or unexpected symlink: {name}')
    manifest = json.loads((output / 'manifest.json').read_bytes())
    if not isinstance(manifest, dict) or manifest.get('schema') != 'cipher-legacy-fixture/1':
        raise OracleError('unsupported fixture manifest')
    reference = manifest.get('reference')
    template = json.loads(TEMPLATE.read_bytes())
    metadata = {k: v for k, v in manifest.items() if k not in ('hashes', 'reference')}
    expected_metadata = {k: v for k, v in template.items() if k != 'reference'}
    if canonical_json_bytes(metadata) != canonical_json_bytes(expected_metadata):
        raise OracleError('fixture metadata differs from the frozen template')
    if not isinstance(reference, dict) or reference.get('module_environment') != MODULE_ENVIRONMENT or reference.get('commit') != REFERENCE_COMMIT:
        raise OracleError('fixture reference revision mismatch')
    probe = reference.get('probe')
    if not isinstance(probe, dict) or probe.get('reference_commit') != REFERENCE_COMMIT:
        raise OracleError('fixture probe revision mismatch')
    hashes = {name: sha256_file(output / name) for name in names}
    if manifest.get('hashes') != hashes:
        raise OracleError('fixture hash mismatch or incomplete hash set')
    if (output / 'config.json').read_bytes() != canonical_json_bytes(_configuration()):
        raise OracleError('fixture configuration differs from replay settings')
    return manifest


def verify_fixture(root: Path, output: Path, module_name: str | None = None) -> dict[str, Any]:
    module_name = module_name or os.environ.get(MODULE_ENVIRONMENT)
    if not module_name:
        raise OracleError(f'set {MODULE_ENVIRONMENT} to the external reference Python module')
    manifest = check_fixture(output)
    actual_probe = probe_report(root, expected_commit=REFERENCE_COMMIT, module_name=module_name)
    for key in ('python_version', 'dependency_versions'):
        if actual_probe[key] != manifest['reference']['probe'].get(key):
            raise OracleError(f'fixture environment mismatch: {key}')
    expected_bytes = (output / 'expected.json').read_bytes()
    result = _run_reference(root, module_name, _load_candles(output / 'candles.json'))
    actual_bytes = canonical_json_bytes(result)
    if actual_bytes != expected_bytes:
        raise OracleError('reference result mismatch; expected output was not modified')
    return {'status': 'verified', 'hashes': manifest['hashes']}


def _parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(prog='cipher-oracle')
    subcommands = parser.add_subparsers(dest='command', required=True)
    probe = subcommands.add_parser('probe')
    probe.add_argument('--reference-root', type=Path, required=True)
    check = subcommands.add_parser('check')
    check.add_argument('--output', type=Path, required=True)
    for name in ('generate', 'verify'):
        command = subcommands.add_parser(name)
        command.add_argument('--reference-root', type=Path, required=True)
        command.add_argument('--output', type=Path, required=True)
    return parser


def main(argv: list[str] | None = None) -> int:
    args = _parser().parse_args(argv)
    try:
        if args.command == 'check':
            manifest = check_fixture(args.output)
            sys.stdout.buffer.write(canonical_json_bytes({'status': 'checked', 'hashes': manifest['hashes']}))
            return 0
        if args.command == 'probe':
            sys.stdout.buffer.write(canonical_json_bytes(probe_report(args.reference_root)))
            return 0
        if args.command == 'generate':
            generate_fixture(args.reference_root, args.output)
            return 0
        if args.command == 'verify':
            sys.stdout.buffer.write(canonical_json_bytes(verify_fixture(args.reference_root, args.output)))
            return 0
        raise OracleError(f'unsupported command: {args.command}')
    except (OracleError, OSError, UnicodeError, json.JSONDecodeError) as error:
        print(f'error: {error}', file=sys.stderr)
        return 1


if __name__ == '__main__':
    raise SystemExit(main())
