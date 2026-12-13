import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[2]
TOOL = ROOT / 'tools/foundation_vectors.py'


class FoundationVectorsTest(unittest.TestCase):
    def test_generates_independent_decimal_vectors_and_verifies_frozen_fixture(self):
        with tempfile.TemporaryDirectory() as temporary:
            output = Path(temporary) / 'decimal.json'
            generated = subprocess.run(
                [sys.executable, str(TOOL), 'generate-decimal', '--output', str(output)],
                capture_output=True, text=True, check=False)
            self.assertEqual(generated.returncode, 0, generated.stderr)
            document = json.loads(output.read_text())
            self.assertGreaterEqual(len(document['vectors']), 20)
            self.assertIn('9223372036854775807', json.dumps(document))
            verified = subprocess.run(
                [sys.executable, str(TOOL), 'verify', '--decimal', str(output)],
                capture_output=True, text=True, check=False)
            self.assertEqual(verified.returncode, 0, verified.stderr)
            output.write_text('{corrupt', encoding='utf-8')
            rejected = subprocess.run(
                [sys.executable, str(TOOL), 'verify', '--decimal', str(output)],
                capture_output=True, text=True, check=False)
            self.assertNotEqual(rejected.returncode, 0)
            self.assertIn('invalid vector JSON', rejected.stderr)

    def test_checked_in_decimal_fixture_verifies(self):
        completed = subprocess.run(
            [sys.executable, str(TOOL), 'verify', '--decimal',
             str(ROOT / 'tests/fixtures/foundation/numeric/v1/decimal.json')],
            capture_output=True, text=True, check=False)
        self.assertEqual(completed.returncode, 0, completed.stderr)

    def test_rng_vectors_cover_known_answer_and_addressable_boundaries(self):
        completed = subprocess.run(
            [sys.executable, str(TOOL), 'verify', '--rng',
             str(ROOT / 'tests/fixtures/foundation/rng/v1/philox.json')],
            capture_output=True, text=True, check=False)
        self.assertEqual(completed.returncode, 0, completed.stderr)
        document = json.loads((ROOT / 'tests/fixtures/foundation/rng/v1/philox.json').read_text())
        self.assertEqual(document['known_answer']['output'],
                         ['6627e8d5', 'e169c58d', 'bc57ac4c', '9b00dbd8'])
        self.assertIn(4294967296, [case['index'] for case in document['addressable']])


if __name__ == '__main__':
    unittest.main()
