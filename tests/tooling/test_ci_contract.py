from pathlib import Path
import re
import unittest


ROOT = Path(__file__).resolve().parents[2]


class CiContractTest(unittest.TestCase):
    def test_workflow_runs_rust_and_tool_gates(self):
        workflow = (ROOT / '.github/workflows/ci.yml').read_text()
        for command in (
            'cargo fetch --locked',
            'cargo build --workspace --locked',
            'cargo test --workspace --locked',
            "python3 -m unittest discover -s tests -p 'test_*.py' -v",
            'cargo install --path apps/cipher --locked --root build/install',
            './build/install/bin/cipher doctor --output json',
            'cipher_oracle.py check --output tests/fixtures/legacy/test_on_close_position/v1',
            'cargo run --manifest-path tests/consumer/Cargo.toml --locked',
        ):
            self.assertIn(command, workflow)
        self.assertNotIn('pip install', workflow)
        self.assertNotIn('cmake', workflow.lower())
        self.assertNotIn('conan', workflow.lower())

    def test_external_cargo_consumer_has_real_public_api_calls(self):
        source = (ROOT / 'tests/consumer/src/main.rs').read_text()
        manifest = (ROOT / 'tests/consumer/Cargo.toml').read_text()
        self.assertIn('cipher_core::build_info()', source)
        self.assertIn('cipher_observability::Logger', source)
        self.assertIn('cipher-core', manifest)
        self.assertIn('cipher-observability', manifest)

    def test_evidence_does_not_hide_blocked_oracle_or_lockfile(self):
        evidence = (ROOT / 'delivery/evidence/ip-00-ip-01.md').read_text()
        self.assertIn('IP-00', evidence)
        self.assertIn('Blocked', evidence)
        self.assertIn('conan.lock', evidence)
        self.assertIn('403', evidence)

    def test_ci_uses_lockfile_and_publishes_required_artifacts(self):
        workflow = (ROOT / '.github/workflows/ci.yml').read_text()
        self.assertIn('--locked', workflow)
        self.assertIn('dependency_evidence.py', workflow)
        self.assertIn('cargo metadata --format-version 1 --locked', workflow)
        for artifact in ('native-', 'dependency-evidence', 'sbom', 'licenses', 'benchmark-smoke'):
            self.assertIn(artifact, workflow)
        self.assertNotIn('Cargo.lock', (ROOT / '.gitignore').read_text())
        for uses in re.findall(r'uses:\s*([^\s]+)', workflow):
            self.assertRegex(uses, r'@[0-9a-f]{40}$')

    def test_quality_fuzz_coverage_and_benchmark_gates_exist(self):
        workflow = (ROOT / '.github/workflows/ci.yml').read_text()
        for command in (
            'cargo fmt --all --check',
            'cargo clippy --workspace --all-targets --locked -- -D warnings',
            'cargo clippy --manifest-path fuzz/Cargo.toml --all-targets --locked -- -D warnings',
            'cargo clippy --manifest-path tests/consumer/Cargo.toml --all-targets --locked -- -D warnings',
            'cargo install cargo-llvm-cov --version 0.9.4 --locked',
            'cargo llvm-cov --workspace --locked',
            '-Zsanitizer=address',
            'cargo fuzz run id',
            'cargo fuzz run decimal',
            'cargo fuzz run timestamp',
            'cargo install cargo-fuzz --version 0.13.2 --locked',
            'cargo bench -p cipher-benchmarks --bench foundation',
        ):
            self.assertIn(command, workflow)

    def test_evidence_does_not_promote_without_remote_and_owner_gates(self):
        evidence = (ROOT / 'delivery/evidence/ip-00-ip-01.md').read_text()
        self.assertIn('owner review', evidence)
        self.assertNotIn('IP-01 — Promoted', evidence)


if __name__ == '__main__':
    unittest.main()
