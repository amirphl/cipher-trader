from __future__ import annotations

import argparse
from dataclasses import dataclass
import platform
import re
import subprocess
import sys
from typing import Callable, Sequence


@dataclass(frozen=True)
class Check:
    name: str
    ok: bool
    message: str


def _version(output: str) -> tuple[int, ...]:
    match = re.search(r'(\d+)(?:\.(\d+))?(?:\.(\d+))?', output)
    if match is None:
        return ()
    return tuple(int(part or 0) for part in match.groups())


def _run(command: Sequence[str]) -> str:
    result = subprocess.run(command, check=True, text=True, capture_output=True)
    return result.stdout + result.stderr


def evaluate(runner: Callable[[Sequence[str]], str] = _run) -> list[Check]:
    specifications = (
        ('rustc', ('rustc', '--version'), '1.100.0'),
        ('cargo', ('cargo', '--version'), '1.100.0'),
        ('rustfmt', ('rustfmt', '--version'), None),
        ('clippy', ('cargo', 'clippy', '--version'), None),
        ('python3', ('python3', '--version'), '3.10'),
    )
    checks = []
    for name, command, minimum in specifications:
        try:
            output = runner(command)
            version = _version(output)
            ok = bool(version) and (minimum is None or version >= _version(minimum))
            requirement = f'; require {minimum}+' if minimum else ''
            first_line = output.splitlines()[0] if output.splitlines() else 'no version output'
            checks.append(Check(name, ok, f'{first_line}{requirement}'))
        except (OSError, subprocess.CalledProcessError):
            checks.append(Check(name, False, f'{name} is unavailable'))
    return sorted(checks, key=lambda check: check.name)


def _guidance(name: str, os_name: str) -> str:
    if name == 'python3':
        package = 'python3'
        if os_name == 'macos':
            return f'brew install {package}'
        if os_name == 'arch':
            return f'pacman -S {package}'
        return f'apt install {package}'
    if name in {'rustfmt', 'clippy'}:
        return f'rustup component add {name}'
    return 'install Rust 1.100.0 with rustup: rustup toolchain install 1.100.0'


def render(checks: list[Check], os_name: str) -> str:
    lines = []
    for check in checks:
        display_name = {'rustc': 'Rust', 'cargo': 'Cargo', 'python3': 'Python'}.get(check.name, check.name)
        lines.append(f'{"ok" if check.ok else "missing"}: {display_name}: {check.message}')
    for check in checks:
        if not check.ok:
            lines.append(f'{os_name}: {_guidance(check.name, os_name)}')
    return '\n'.join(lines) + '\n'


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description='Check Cipher Trader Rust prerequisites without installing them')
    parser.add_argument('--os', choices=('macos', 'arch', 'ubuntu'))
    parser.add_argument('--check-only', action='store_true', help='diagnose only; installation is never performed')
    args = parser.parse_args(argv)
    os_name = args.os or {'Darwin': 'macos', 'Linux': 'ubuntu'}.get(platform.system(), 'ubuntu')
    checks = evaluate()
    sys.stdout.write(render(checks, os_name))
    return 0 if all(check.ok for check in checks) else 1


if __name__ == '__main__':
    raise SystemExit(main())
