import json
import os
from pathlib import Path
import subprocess
import unittest


ROOT = Path(__file__).resolve().parents[2]
BINARY = Path(os.environ.get('CIPHER_TEST_BINARY', ROOT / 'target/debug/cipher'))


class DoctorCliTest(unittest.TestCase):
    def run_cli(self, *args):
        return subprocess.run([BINARY, *args], text=True, capture_output=True, check=False)

    def test_version_reports_product_and_development_version(self):
        result = self.run_cli('version')
        self.assertEqual(0, result.returncode, result.stderr)
        self.assertIn('Cipher Trader', result.stdout)
        self.assertIn('0.1.0-dev', result.stdout)

    def test_doctor_json_is_single_versioned_object_with_empty_stderr(self):
        result = self.run_cli('doctor', '--output', 'json')
        self.assertEqual(0, result.returncode, result.stderr)
        self.assertEqual('', result.stderr)
        document = json.loads(result.stdout)
        self.assertEqual('cipher-doctor/2', document['schema'])
        self.assertEqual('ok', document['status'])
        self.assertEqual('Cipher Trader', document['product'])
        self.assertEqual('0.1.0-dev', document['version'])
        self.assertEqual(2024, document['build']['rust_edition'])
        self.assertIn('rustc', document['build']['compiler'])
        self.assertIn('checks', document)
        self.assertTrue(document['checks'])
        self.assertNotIn(str(ROOT), result.stdout)

    def test_help_lists_commands_and_unknown_option_fails(self):
        help_result = self.run_cli('--help')
        self.assertEqual(0, help_result.returncode, help_result.stdout)
        self.assertIn('doctor', help_result.stdout)
        self.assertIn('version', help_result.stdout)
        unknown = self.run_cli('doctor', '--unknown')
        self.assertNotEqual(0, unknown.returncode)

    def test_human_doctor_reports_success(self):
        result = self.run_cli('doctor')
        self.assertEqual(0, result.returncode, result.stderr)
        self.assertIn('status: ok', result.stdout)


if __name__ == '__main__':
    unittest.main()
