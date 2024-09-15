from pathlib import Path
import tempfile
import unittest


FORBIDDEN = bytes((106, 101, 115, 115, 101))
EXCLUDED = {'.git', '.superpowers', 'build', '.cache', 'target'}


def find_source_identity_violations(root: Path):
    violations = []
    for path in root.rglob('*'):
        relative = path.relative_to(root)
        if any(part in EXCLUDED for part in relative.parts):
            continue
        if path.suffix.lower() == '.md':
            continue
        if FORBIDDEN in path.name.lower().encode():
            violations.append(f'path: {relative}')
        if path.is_file():
            try:
                content = path.read_bytes().lower()
            except OSError:
                continue
            if FORBIDDEN in content:
                violations.append(f'content: {relative}')
    return violations


class ProjectNamingTest(unittest.TestCase):
    def test_source_identity_policy_distinguishes_reference_documentation(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / 'README.md').write_bytes(FORBIDDEN)
            self.assertEqual([], find_source_identity_violations(root))
            source = root / 'src' / 'example.cpp'
            source.parent.mkdir()
            source.write_bytes(FORBIDDEN)
            self.assertEqual(['content: src/example.cpp'], find_source_identity_violations(root))

    def test_cipher_trader_sources_use_only_project_identity(self):
        root = Path(__file__).resolve().parents[2]
        self.assertEqual([], find_source_identity_violations(root)[:50])


if __name__ == '__main__':
    unittest.main()
