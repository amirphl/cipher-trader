import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

from tools import cipher_oracle


class OracleProbeTest(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.root = Path(self.temporary.name)
        subprocess.run(['git', 'init', '-q'], cwd=self.root, check=True)
        package = self.root / 'reference'
        package.mkdir()
        (package / '__init__.py').write_text("__version__ = '1.0.0'\n")
        self._git('add', '.')
        self._git('-c', 'user.name=Fixture', '-c', 'user.email=fixture@example.invalid', 'commit', '-qm', 'fixture')
        self.commit = self._git('rev-parse', 'HEAD')

    def tearDown(self):
        self.temporary.cleanup()

    def _git(self, *args):
        return subprocess.run(['git', *args], cwd=self.root, check=True, text=True, capture_output=True).stdout.strip()

    def test_probe_accepts_exact_clean_revision_and_configured_module(self):
        report = cipher_oracle.probe_report(self.root, expected_commit=self.commit, module_name='reference')
        self.assertEqual(self.commit, report['reference_commit'])
        self.assertEqual('1.0.0', report['dependency_versions']['reference'])
        self.assertNotIn(str(self.root), json.dumps(report))
        self.assertEqual(['dependency_versions', 'platform', 'python_version', 'reference_commit'], sorted(report))

    def test_probe_rejects_wrong_revision(self):
        with self.assertRaisesRegex(cipher_oracle.OracleError, 'revision mismatch'):
            cipher_oracle.probe_report(self.root, expected_commit='0' * 40, module_name='reference')

    def test_probe_rejects_dirty_source_before_module_import(self):
        (self.root / 'reference' / '__init__.py').write_text('changed\n')
        with self.assertRaisesRegex(cipher_oracle.OracleError, 'dirty'):
            cipher_oracle.probe_report(self.root, expected_commit=self.commit, module_name='missing')

    def test_missing_module_has_actionable_diagnostic_without_installation(self):
        with self.assertRaises(cipher_oracle.OracleError) as caught:
            cipher_oracle.probe_report(self.root, expected_commit=self.commit, module_name='missing')
        message = str(caught.exception)
        self.assertIn('missing', message)
        self.assertIn('CIPHER_REFERENCE_PYTHON_MODULE', message)
        self.assertNotIn('pip install', message)
        self.assertNotIn('conda install', message)

    def test_reference_execution_matches_the_legacy_test_harness(self):
        package = self.root / 'reference_engine'
        package.mkdir()
        (package / '__init__.py').write_text("__version__ = '1.0.0'\n")
        (package / 'enums.py').write_text("class exchanges:\n    SANDBOX = 'Sandbox'\n")
        (package / 'factories.py').write_text('')
        (package / 'helpers.py').write_text(
            "def key(exchange, symbol):\n"
            "    return f'{exchange}-{symbol}'\n"
            "def is_unit_testing():\n"
            "    return False\n"
        )
        (package / 'testing_utils.py').write_text('def set_up(**kwargs):\n    pass\n')
        (package / 'modes').mkdir()
        (package / 'modes' / '__init__.py').write_text('')
        (package / 'modes' / 'backtest_mode.py').write_text(
            'import reference_engine.helpers as helpers\n'
            'def run(*args):\n'
            "    assert helpers.is_unit_testing(), 'unit-test mode was not enabled'\n"
        )
        (package / 'store.py').write_text(
            'class ClosedTrades:\n'
            '    trades = []\n'
            'class Orders:\n'
            '    def get_orders(self, exchange, symbol):\n'
            '        return []\n'
            'class Positions:\n'
            '    def get_position(self, exchange, symbol):\n'
            '        return None\n'
            'class Exchange:\n'
            '    wallet_balance = 10000\n'
            'class Exchanges:\n'
            '    def get_exchange(self, exchange):\n'
            '        return Exchange()\n'
            'class Store:\n'
            '    closed_trades = ClosedTrades()\n'
            '    orders = Orders()\n'
            '    positions = Positions()\n'
            '    exchanges = Exchanges()\n'
            'store = Store()\n'
        )

        class Candles:
            def tolist(self):
                return []

        try:
            with mock.patch.object(cipher_oracle, 'REFERENCE_COMMIT', self.commit):
                result = cipher_oracle._run_reference(self.root, 'reference_engine', Candles())
        except (cipher_oracle.OracleError, AssertionError) as error:
            self.fail(str(error))
        self.assertFalse(sys.modules['reference_engine.helpers'].is_unit_testing())
        self.assertEqual({
            'schema': 'cipher-reference-result/1',
            'closed_trades': [],
            'orders': [],
            'final_wallet_balance': '10000',
            'flat': True,
        }, result)

    def test_canonical_json_is_sorted_and_newline_terminated(self):
        self.assertEqual(b'{\n  "a": 1,\n  "z": 2\n}\n', cipher_oracle.canonical_json_bytes({'z': 2, 'a': 1}))
    def test_generation_refuses_to_overwrite_reviewed_expected_output(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            reviewed = b'reviewed fixture\n'
            (output / 'expected.json').write_bytes(reviewed)
            with self.assertRaisesRegex(cipher_oracle.OracleError, 'existing generated fixture'):
                cipher_oracle.generate_fixture(output / 'absent-reference', output, 'reference')
            self.assertEqual(reviewed, (output / 'expected.json').read_bytes())


class FixtureNormalizationTest(unittest.TestCase):
    def test_decimal_strings_are_canonical_and_finite(self):
        self.assertEqual('1', cipher_oracle._decimal_string('1.00'))
        self.assertEqual('0', cipher_oracle._decimal_string('-0.0'))
        self.assertEqual('0.125', cipher_oracle._decimal_string('0.1250'))
        with self.assertRaisesRegex(cipher_oracle.OracleError, 'nonfinite'):
            cipher_oracle._decimal_string('nan')

    def test_candle_rows_use_exact_decimal_strings_and_integer_timestamps(self):
        rows = cipher_oracle._candle_rows([[1609459140000, 0.5, 1, 1, 0.5, 7]])
        self.assertEqual(1609459140000, rows[0]['timestamp'])
        self.assertEqual('0.5', rows[0]['open'])
        self.assertEqual('1', rows[0]['close'])
        self.assertEqual('7', rows[0]['volume'])
        with self.assertRaisesRegex(cipher_oracle.OracleError, 'six columns'):
            cipher_oracle._candle_rows([[1, 2]])

    def test_record_normalization_uses_allowlisted_fields(self):
        record = {
            'id': 'random', 'entry_price': 10.0, 'exit_price': 12.0,
            'qty': 1.0, 'fee': 0.0, 'PNL': 2.0, 'type': 'long',
            'opened_at': 1.0, 'closed_at': 2.0,
        }
        normalized = cipher_oracle._normalize_record(record, cipher_oracle.TRADE_FIELDS)
        self.assertEqual('10', normalized['entry_price'])
        self.assertEqual('12', normalized['exit_price'])
        self.assertEqual(1, normalized['opened_at'])
        self.assertNotIn('id', normalized)

    def test_verification_refuses_incomplete_fixture(self):
        with tempfile.TemporaryDirectory() as directory:
            with self.assertRaisesRegex(cipher_oracle.OracleError, 'missing fixture'):
                cipher_oracle.verify_fixture(Path(directory), Path(directory), 'reference')


class FrozenFixtureTest(unittest.TestCase):
    def test_incomplete_or_changed_manifest_fails_before_replay(self):
        source = Path(__file__).resolve().parents[2] / 'tests/fixtures/legacy/test_on_close_position/v1'
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            shutil.copytree(source, output, dirs_exist_ok=True)
            path = output / 'manifest.json'
            original = json.loads(path.read_text())
            for key, value in [('timestamp', {'unit': 'seconds'}), ('hashes', {}), ('hashes', {**original['hashes'], 'extra': '0'}),
                               ('hashes', {**original['hashes'], 'config.json': '0' * 64}),
                               ('reference', {**original['reference'], 'commit': '0' * 40})]:
                with self.subTest(key=key, value=value):
                    path.write_text(json.dumps({**original, key: value}))
                    with mock.patch.object(cipher_oracle, '_run_reference') as replay:
                        with self.assertRaises(cipher_oracle.OracleError):
                            cipher_oracle.verify_fixture(output, output, 'reference')
                        replay.assert_not_called()


if __name__ == '__main__':
    unittest.main()
