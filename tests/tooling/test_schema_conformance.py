import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[2]
TOOL = ROOT / 'tools/schema_conformance.py'
SCHEMAS = ROOT / 'schemas/foundation/v1'
FIXTURES = ROOT / 'tests/fixtures/foundation/compatibility/v1'


class SchemaConformanceTest(unittest.TestCase):
    def run_tool(self, schemas=SCHEMAS, fixtures=FIXTURES):
        return subprocess.run(
            [sys.executable, str(TOOL), '--schemas', str(schemas), '--fixtures', str(fixtures)],
            capture_output=True, text=True, check=False)

    def test_checked_in_foundation_registry_and_fixtures_pass(self):
        completed = self.run_tool()
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertIn('9 schemas', completed.stdout)

    def test_rejects_duplicate_field_numbers_and_tampered_fixture(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            schemas = root / 'schemas'
            fixtures = root / 'fixtures'
            shutil.copytree(SCHEMAS, schemas)
            shutil.copytree(FIXTURES, fixtures)
            descriptor_path = schemas / 'exact-decimal.schema.json'
            descriptor = json.loads(descriptor_path.read_text())
            descriptor['fields'].append(dict(descriptor['fields'][0]))
            descriptor_path.write_text(json.dumps(descriptor), encoding='utf-8')
            duplicate = self.run_tool(schemas, fixtures)
            self.assertNotEqual(duplicate.returncode, 0)
            self.assertIn('duplicate field number', duplicate.stderr)

            shutil.copyfile(SCHEMAS / 'exact-decimal.schema.json', descriptor_path)
            fixture_path = fixtures / 'valid/decimal.json'
            fixture_path.write_text(fixture_path.read_text() + ' ', encoding='utf-8')
            tampered = self.run_tool(schemas, fixtures)
            self.assertNotEqual(tampered.returncode, 0)
            self.assertIn('fixture digest mismatch', tampered.stderr)


if __name__ == '__main__':
    unittest.main()
