import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
import uuid


ROOT = Path(__file__).resolve().parents[2]
TOOL = ROOT / 'tools/dependency_evidence.py'


def cargo_metadata():
    return {
        'packages': [
            {'id': 'root', 'name': 'cipher-trader', 'version': '0.1.0', 'license': 'MIT'},
            {'id': 'sha', 'name': 'sha2', 'version': '0.11.3', 'license': 'MIT OR Apache-2.0'},
        ],
        'resolve': {
            'nodes': [
                {'id': 'root', 'dependencies': ['sha']},
                {'id': 'sha', 'dependencies': []},
            ],
        },
    }


class DependencyEvidenceTest(unittest.TestCase):
    def run_tool(self, graph_path, output):
        return subprocess.run(
            [sys.executable, str(TOOL), '--graph', str(graph_path),
             '--toolchain', 'rustc 1.100.0', '--output-dir', str(output)],
            capture_output=True, text=True, check=False)

    def test_generates_deterministic_graph_sbom_licenses_and_provenance(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            graph_path = root / 'graph.json'
            graph_path.write_text(json.dumps(cargo_metadata()), encoding='utf-8')
            first = root / 'first'
            second = root / 'second'
            for output in (first, second):
                completed = self.run_tool(graph_path, output)
                self.assertEqual(completed.returncode, 0, completed.stderr)
            names = ('dependency-graph.json', 'sbom.cyclonedx.json', 'licenses.json', 'provenance.json')
            for name in names:
                self.assertEqual((first / name).read_bytes(), (second / name).read_bytes())

            graph = json.loads((first / 'dependency-graph.json').read_text())
            self.assertEqual(graph['edges']['root'], ['sha'])
            sbom = json.loads((first / 'sbom.cyclonedx.json').read_text())
            self.assertEqual(sbom['bomFormat'], 'CycloneDX')
            self.assertEqual(sbom['specVersion'], '1.6')
            sha = next(component for component in sbom['components'] if component['name'] == 'sha2')
            self.assertEqual(sha['purl'], 'pkg:cargo/sha2@0.11.3')
            self.assertEqual(sha['licenses'], [{'expression': 'MIT OR Apache-2.0'}])
            serial = sbom['serialNumber']
            self.assertTrue(serial.startswith('urn:uuid:'))
            self.assertEqual(5, uuid.UUID(serial.removeprefix('urn:uuid:')).version)
            self.assertEqual('0.1.0-dev', sbom['metadata']['component']['version'])
            licenses = json.loads((first / 'licenses.json').read_text())
            self.assertEqual(licenses['dependencies'][0]['name'], 'cipher-trader')
            provenance = json.loads((first / 'provenance.json').read_text())
            expected = hashlib.sha256(graph_path.read_bytes()).hexdigest()
            self.assertEqual(provenance['graph_sha256'], expected)
            self.assertEqual(provenance['toolchain'], 'rustc 1.100.0')

    def test_rejects_non_object_and_duplicate_graph_nodes(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            graph_path = root / 'graph.json'
            for invalid in ([], {'resolve': None}):
                graph_path.write_text(json.dumps(invalid), encoding='utf-8')
                completed = self.run_tool(graph_path, root / 'out')
                self.assertNotEqual(completed.returncode, 0)
                self.assertIn('invalid graph JSON', completed.stderr)
                self.assertNotIn('Traceback', completed.stderr)

            document = cargo_metadata()
            document['packages'].append(document['packages'][0].copy())
            graph_path.write_text(json.dumps(document), encoding='utf-8')
            completed = self.run_tool(graph_path, root / 'out')
            self.assertNotEqual(completed.returncode, 0)
            self.assertIn('duplicate', completed.stderr.lower())

    def test_rejects_missing_license_dangling_edges_and_invalid_graph(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            graph_path = root / 'graph.json'
            document = cargo_metadata()
            document['packages'][1]['license'] = None
            graph_path.write_text(json.dumps(document), encoding='utf-8')
            completed = self.run_tool(graph_path, root / 'out')
            self.assertNotEqual(completed.returncode, 0)
            self.assertIn('missing license', completed.stderr)

            document = cargo_metadata()
            document['resolve']['nodes'][1]['dependencies'] = ['missing']
            graph_path.write_text(json.dumps(document), encoding='utf-8')
            completed = self.run_tool(graph_path, root / 'out')
            self.assertNotEqual(completed.returncode, 0)
            self.assertIn('unknown node', completed.stderr)

            graph_path.write_text('{broken', encoding='utf-8')
            completed = self.run_tool(graph_path, root / 'out')
            self.assertNotEqual(completed.returncode, 0)
            self.assertIn('invalid graph JSON', completed.stderr)


if __name__ == '__main__':
    unittest.main()
