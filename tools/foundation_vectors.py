#!/usr/bin/env python3
import argparse
from fractions import Fraction
import json
from pathlib import Path
import sys


def canonical_json(value):
    return (json.dumps(value, indent=2, sort_keys=True) + '\n').encode('utf-8')


def parse_decimal(text):
    if not text or text.count('.') > 1:
        raise ValueError(f'invalid decimal: {text}')
    negative = text.startswith('-')
    unsigned = text[1:] if negative else text
    parts = unsigned.split('.')
    if any(not part or not part.isdigit() for part in parts):
        raise ValueError(f'invalid decimal: {text}')
    scale = len(parts[1]) if len(parts) == 2 else 0
    coefficient = int(''.join(parts))
    return -coefficient if negative else coefficient, scale


def round_fraction(value, mode):
    sign = -1 if value < 0 else 1
    value = abs(value)
    quotient, remainder = divmod(value.numerator, value.denominator)
    if mode == 'truncation':
        rounded = quotient
    elif mode == 'away_from_zero':
        rounded = quotient + (remainder != 0)
    elif mode == 'half_even':
        twice = remainder * 2
        rounded = quotient + (twice > value.denominator or
                              (twice == value.denominator and quotient % 2 == 1))
    elif mode == 'floor':
        rounded = quotient + (remainder != 0 and sign < 0)
    elif mode == 'ceiling':
        rounded = quotient + (remainder != 0 and sign > 0)
    else:
        raise ValueError(mode)
    return sign * rounded


def evaluate(case):
    operation = case['op']
    mode = case.get('rounding', 'half_even')
    target_scale = case.get('scale', 0)
    if operation == 'parse':
        try:
            coefficient, scale = parse_decimal(case['a'])
            if not -(2 ** 63) <= coefficient < 2 ** 63:
                return {'error': 'overflow'}
            if scale > 18:
                return {'error': 'scale'}
            return {'text': case['a']}
        except ValueError:
            return {'error': 'parse'}
    coefficient, scale = parse_decimal(case['a'])
    if operation == 'rescale':
        value = Fraction(coefficient, 10 ** scale)
    else:
        other_coefficient, other_scale = parse_decimal(case['b'])
        if operation in ('add', 'subtract'):
            left = Fraction(coefficient, 10 ** scale)
            right = Fraction(other_coefficient, 10 ** other_scale)
            value = left + right if operation == 'add' else left - right
            target_scale = max(scale, other_scale)
        elif operation == 'multiply':
            value = Fraction(coefficient * other_coefficient, 10 ** (scale + other_scale))
            target_scale = scale + other_scale
        elif operation == 'divide':
            if other_coefficient == 0:
                return {'error': 'division_zero'}
            value = Fraction(coefficient, 10 ** scale) / Fraction(other_coefficient, 10 ** other_scale)
        else:
            raise ValueError(operation)
    scaled = round_fraction(value * (10 ** target_scale), mode)
    if not -(2 ** 63) <= scaled < 2 ** 63 or target_scale > 18:
        return {'error': 'overflow'}
    rendered = str(abs(scaled))
    if target_scale:
        rendered = rendered.rjust(target_scale + 1, '0')
        rendered = rendered[:-target_scale] + '.' + rendered[-target_scale:]
    if scaled < 0:
        rendered = '-' + rendered
    return {'coefficient': str(scaled), 'scale': target_scale, 'text': rendered}


def decimal_document():
    cases = [
        {'op': 'add', 'a': '1.23', 'b': '4.5'},
        {'op': 'add', 'a': '-1.25', 'b': '0.25'},
        {'op': 'subtract', 'a': '1.00', 'b': '1'},
        {'op': 'add', 'a': '9223372036854775807', 'b': '1'},
        {'op': 'add', 'a': '-9223372036854775808', 'b': '-1'},
        {'op': 'multiply', 'a': '1.5', 'b': '2'},
        {'op': 'multiply', 'a': '-2.25', 'b': '4'},
        {'op': 'multiply', 'a': '0.0000000001', 'b': '0.0000000001'},
        {'op': 'divide', 'a': '1', 'b': '3', 'scale': 4},
        {'op': 'divide', 'a': '2', 'b': '3', 'scale': 4},
        {'op': 'divide', 'a': '-1', 'b': '8', 'scale': 3},
        {'op': 'divide', 'a': '1', 'b': '0', 'scale': 2},
        {'op': 'divide', 'a': '9223372036854775807', 'b': '1', 'scale': 1},
        {'op': 'rescale', 'a': '0.125', 'scale': 2, 'rounding': 'half_even'},
        {'op': 'rescale', 'a': '0.135', 'scale': 2, 'rounding': 'half_even'},
        {'op': 'rescale', 'a': '-0.125', 'scale': 2, 'rounding': 'half_even'},
        {'op': 'rescale', 'a': '-0.125', 'scale': 2, 'rounding': 'floor'},
        {'op': 'rescale', 'a': '-0.125', 'scale': 2, 'rounding': 'ceiling'},
        {'op': 'rescale', 'a': '-0.125', 'scale': 2, 'rounding': 'truncation'},
        {'op': 'rescale', 'a': '-0.125', 'scale': 2, 'rounding': 'away_from_zero'},
        {'op': 'rescale', 'a': '1', 'scale': 18, 'rounding': 'half_even'},
        {'op': 'parse', 'a': '0.000000000000000001'},
        {'op': 'parse', 'a': '1e3'},
        {'op': 'parse', 'a': '1.'},
        {'op': 'parse', 'a': '-.5'},
        {'op': 'parse', 'a': '9223372036854775808'},
    ]
    return {
        'schema': 'cipher-decimal-vectors/1',
        'reference': 'Python 3 Fraction + explicit signed remainder rounding',
        'vectors': [{'input': case, 'expected': evaluate(case)} for case in cases],
    }


def philox4x32_10(counter, key):
    mask = 0xffffffff
    state = list(counter)
    words = list(key)
    for _ in range(10):
        product0 = 0xd2511f53 * state[0]
        product1 = 0xcd9e8d57 * state[2]
        hi0, lo0 = product0 >> 32, product0 & mask
        hi1, lo1 = product1 >> 32, product1 & mask
        state = [(hi1 ^ state[1] ^ words[0]) & mask, lo1,
                 (hi0 ^ state[3] ^ words[1]) & mask, lo0]
        words = [(words[0] + 0x9e3779b9) & mask, (words[1] + 0xbb67ae85) & mask]
    return state


def rng_document():
    addressable = []
    for index in (0, 1, 0xffffffff, 0x100000000, 0xffffffffffffffff):
        output = philox4x32_10([index & 0xffffffff, index >> 32, 0, 0], [1, 2])
        addressable.append({'index': index, 'output': [f'{output[0]:08x}', f'{output[1]:08x}']})
    return {
        'schema': 'cipher-philox-vectors/1',
        'generator': 'Philox4x32-10',
        'known_answer': {
            'counter': [0, 0, 0, 0], 'key': [0, 0],
            'output': [f'{word:08x}' for word in philox4x32_10([0, 0, 0, 0], [0, 0])],
        },
        'addressable': addressable,
    }


def main():
    parser = argparse.ArgumentParser(description='Generate or verify exact foundation vectors.')
    subcommands = parser.add_subparsers(dest='command', required=True)
    generate = subcommands.add_parser('generate-decimal')
    generate.add_argument('--output', type=Path, required=True)
    generate_rng = subcommands.add_parser('generate-rng')
    generate_rng.add_argument('--output', type=Path, required=True)
    verify = subcommands.add_parser('verify')
    sources = verify.add_mutually_exclusive_group(required=True)
    sources.add_argument('--decimal', type=Path)
    sources.add_argument('--rng', type=Path)
    args = parser.parse_args()
    try:
        if args.command == 'generate-decimal':
            args.output.parent.mkdir(parents=True, exist_ok=True)
            args.output.write_bytes(canonical_json(decimal_document()))
        elif args.command == 'generate-rng':
            args.output.parent.mkdir(parents=True, exist_ok=True)
            args.output.write_bytes(canonical_json(rng_document()))
        else:
            path = args.decimal or args.rng
            expected = decimal_document() if args.decimal else rng_document()
            try:
                actual = json.loads(path.read_text(encoding='utf-8'))
            except (OSError, UnicodeError, json.JSONDecodeError) as error:
                raise ValueError(f'invalid vector JSON: {error}') from error
            if actual != expected:
                raise ValueError(f'vector fixture differs from independent reference: {path}')
    except (OSError, ValueError) as error:
        print(error, file=sys.stderr)
        return 2
    print('vectors verified')
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
