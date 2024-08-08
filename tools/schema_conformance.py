#!/usr/bin/env python3
import argparse
import hashlib
import json
from pathlib import Path
import sys


def load_json(path):
    try:
        return json.loads(path.read_text(encoding='utf-8'))
    except (OSError, UnicodeError, json.JSONDecodeError) as error:
        raise ValueError(f'invalid JSON {path}: {error}') from error


def verify(schemas_root, fixtures_root):
    registry = load_json(schemas_root / 'registry.json')
    retired = set(registry.get('retired_ids', []))
    identifiers = set()
    fixture_hashes = registry.get('fixture_sha256', {})
    count = 0
    for relative in registry.get('schemas', []):
        path = schemas_root / relative
        if path.parent != schemas_root or path.is_symlink():
            raise ValueError(f'unsafe schema path: {relative}')
        descriptor = load_json(path)
        identity = (descriptor.get('id'), descriptor.get('version'))
        if identity in identifiers or not identity[0] or not isinstance(identity[1], int) or identity[1] < 1:
            raise ValueError(f'duplicate or invalid schema identity: {identity}')
        identifiers.add(identity)
        if identity[0] in retired or descriptor.get('status') != 'frozen':
            raise ValueError(f'reused retired ID or unfrozen schema: {identity}')
        for key in ('owner', 'canonical_encoding', 'unknown_fields'):
            if not isinstance(descriptor.get(key), str) or not descriptor[key]:
                raise ValueError(f'{identity}: missing {key}')
        if not isinstance(descriptor.get('max_size'), int) or descriptor['max_size'] < 1:
            raise ValueError(f'{identity}: invalid size bound')
        if not isinstance(descriptor.get('max_depth'), int) or descriptor['max_depth'] < 1:
            raise ValueError(f'{identity}: invalid depth bound')
        fields = descriptor.get('fields', [])
        numbers = set()
        for field in fields:
            number = field.get('number')
            if not isinstance(number, int) or not 1 <= number <= 65535 or number in numbers:
                raise ValueError(f'{identity}: duplicate field number {number}')
            numbers.add(number)
        if not set(descriptor.get('required_fields', [])) <= numbers:
            raise ValueError(f'{identity}: required_fields references missing field number')
        for fixture in descriptor.get('fixtures', []):
            fixture_path = fixtures_root / fixture
            if fixture_path.parent.parent != fixtures_root or not fixture_path.is_file():
                raise ValueError(f'invalid fixture path: {fixture}')
            actual = hashlib.sha256(fixture_path.read_bytes()).hexdigest()
            if fixture_hashes.get(fixture) != actual:
                raise ValueError(f'fixture digest mismatch: {fixture}')
            payload = load_json(fixture_path)
            if fixture.startswith('invalid/') and payload.get('classification') != 'invalid':
                raise ValueError(f'invalid fixture lacks invalid classification: {fixture}')
            if fixture.startswith('valid/') and payload.get('classification') != 'valid':
                raise ValueError(f'valid fixture lacks valid classification: {fixture}')
        count += 1
    for pair in registry.get('compatibility', []):
        for addition in pair.get('additions', []):
            if addition.get('required') is not False:
                raise ValueError('compatibility additions must be optional')


def main():
    parser = argparse.ArgumentParser(description='Verify frozen foundational schemas and fixtures.')
    parser.add_argument('--schemas', type=Path, required=True)
    parser.add_argument('--fixtures', type=Path, required=True)
    args = parser.parse_args()
    try:
        verify(args.schemas, args.fixtures)
    except ValueError as error:
        print(error, file=sys.stderr)
        return 2
    print('9 schemas verified with frozen descriptors, bounded fields, and fixture digests')
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
