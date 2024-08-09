from __future__ import annotations

import argparse
from dataclasses import dataclass
import os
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


def _compiler_check(output: str) -> Check:
    version = _version(output)
    if 'Apple clang' in output or 'Apple Clang' in output:
        return Check('c++', True, f'Apple Clang {version[0]} detected')
    if 'clang' in output.lower():
        ok = bool(version) and version[0] >= 18
        return Check('c++', ok, f'Clang {version[0] if version else "unknown"}; require 18+')
    if 'GCC' in output or 'g++' in output.lower():
        ok = bool(version) and version[0] >= 14
        return Check('c++', ok, f'GCC {version[0] if version else "unknown"}; require 14+')
    return Check('c++', False, 'use GCC 14+, Clang 18+, or a current Apple Clang')


def evaluate(runner: Callable[[Sequence[str]], str] = _run) -> list[Check]:
    specifications = (
        ('cmake', '3.25'),
        ('ninja', None),
        ('conan', '2.0'),
        ('python3', '3.10'),
    )
    checks = []
    for name, minimum in specifications:
        try:
            output = runner((name, '--version'))
            version = _version(output)
            ok = bool(version) and (minimum is None or version >= _version(minimum))
            requirement = f'; require {minimum}+' if minimum else ''
            checks.append(Check(name, ok, f'{output.splitlines()[0]}{requirement}'))
        except (OSError, subprocess.CalledProcessError):
            checks.append(Check(name, False, f'{name} is unavailable'))
    try:
        checks.append(_compiler_check(runner((os.environ.get('CXX', 'c++'), '--version'))))
    except (OSError, subprocess.CalledProcessError):
        checks.append(Check('c++', False, 'no C++ compiler is available'))
    return sorted(checks, key=lambda check: check.name)


def _guidance(name: str, os_name: str) -> str:
    package = {'ninja': 'ninja-build' if os_name == 'ubuntu' else 'ninja'}.get(name, name)
    if name == 'c++':
        return {
            'macos': 'install or update Xcode Command Line Tools',
            'arch': 'pacman -S gcc',
            'ubuntu': 'apt install g++-14',
        }.get(os_name, 'install GCC 14+, Clang 18+, or current Apple Clang')
    if os_name == 'macos':
        return f'brew install {package}'
    if os_name == 'arch':
        return f'pacman -S {package}'
    return f'apt install {package}'


def render(checks: list[Check], os_name: str) -> str:
    lines = []
    for check in checks:
        display_name = {'c++': 'C++', 'conan': 'Conan'}.get(check.name, check.name)
        lines.append(f'{"ok" if check.ok else "missing"}: {display_name}: {check.message}')
    for check in checks:
        if not check.ok:
            lines.append(f'{os_name}: {_guidance(check.name, os_name)}')
    return '\n'.join(lines) + '\n'


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description='Check Cipher Trader build prerequisites without installing them')
    parser.add_argument('--os', choices=('macos', 'arch', 'ubuntu'))
    parser.add_argument('--check-only', action='store_true', help='diagnose only; installation is never performed')
    args = parser.parse_args(argv)
    os_name = args.os or {'Darwin': 'macos', 'Linux': 'ubuntu'}.get(platform.system(), 'ubuntu')
    checks = evaluate()
    sys.stdout.write(render(checks, os_name))
    return 0 if all(check.ok for check in checks) else 1


if __name__ == '__main__':
    raise SystemExit(main())
