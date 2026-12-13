import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[2]
TOOL = ROOT / 'tools/dependency_evidence.py'


class DependencyEvidenceTest(unittest.TestCase):
    def test_generates_deterministic_graph_sbom_licenses_and_provenance(self):
        graph = {
            'graph': {
                'nodes': {
                    '0': {'name': 'cipher-trader', 'version': '0.1.0', 'dependencies': {'1': '1'}},
                    '1': {
                        'name': 'fmt', 'version': '12.1.0', 'package_id': 'abc',
                        'license': 'MIT', 'sha256': 'f' * 64, 'dependencies': {},
                    },
                },
                'edges': {'0': ['1'], '1': []},
            }
        }
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            graph_path = root / 'graph.json'
            graph_path.write_text(json.dumps(graph), encoding='utf-8')
            first = root / 'first'
            second = root / 'second'
            for output in (first, second):
                completed = subprocess.run(
                    [sys.executable, str(TOOL), '--graph', str(graph_path),
                     '--compiler', 'AppleClang 17.0.0', '--output-dir', str(output)],
                    capture_output=True, text=True, check=False)
                self.assertEqual(completed.returncode, 0, completed.stderr)
            names = ('dependency-graph.json', 'sbom.cyclonedx.json', 'licenses.json', 'provenance.json')
            for name in names:
                self.assertEqual((first / name).read_bytes(), (second / name).read_bytes())

            sbom = json.loads((first / 'sbom.cyclonedx.json').read_text())
            self.assertEqual(sbom['bomFormat'], 'CycloneDX')
            self.assertEqual(sbom['specVersion'], '1.6')
            self.assertEqual(sbom['components'][1]['name'], 'fmt')
            self.assertEqual(sbom['components'][1]['licenses'], [{'license': {'id': 'MIT'}}])
            licenses = json.loads((first / 'licenses.json').read_text())
            self.assertEqual(licenses['dependencies'][0]['name'], 'cipher-trader')
            provenance = json.loads((first / 'provenance.json').read_text())
            expected = hashlib.sha256(graph_path.read_bytes()).hexdigest()
            self.assertEqual(provenance['graph_sha256'], expected)
            self.assertEqual(provenance['compiler'], 'AppleClang 17.0.0')

    def test_rejects_missing_license_and_invalid_graph(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            graph_path = root / 'graph.json'
            graph_path.write_text(json.dumps({'graph': {'nodes': {'0': {
                'name': 'bad', 'version': '1.0', 'dependencies': {},
            }}, 'edges': {'0': []}}}), encoding='utf-8')
            completed = subprocess.run(
                [sys.executable, str(TOOL), '--graph', str(graph_path),
                 '--compiler', 'test', '--output-dir', str(root / 'out')],
                capture_output=True, text=True, check=False)
            self.assertNotEqual(completed.returncode, 0)
            self.assertIn('missing license', completed.stderr)

            graph_path.write_text('{broken', encoding='utf-8')
            completed = subprocess.run(
                [sys.executable, str(TOOL), '--graph', str(graph_path),
                 '--compiler', 'test', '--output-dir', str(root / 'out')],
                capture_output=True, text=True, check=False)
            self.assertNotEqual(completed.returncode, 0)
            self.assertIn('invalid graph JSON', completed.stderr)


if __name__ == '__main__':
    unittest.main()
