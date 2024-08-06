from pathlib import Path
import unittest


ROOT = Path(__file__).resolve().parents[2]


class CiContractTest(unittest.TestCase):
    def test_workflow_runs_native_and_tool_gates(self):
        workflow = (ROOT / '.github/workflows/ci.yml').read_text()
        for command in (
            'cmake --preset dev',
            'cmake --build --preset dev',
            'ctest --preset dev --output-on-failure',
            "python3 -m unittest discover -s tests -p 'test_*.py' -v",
            'cipher doctor --output json',
        ):
            self.assertIn(command, workflow)
        self.assertNotIn('pip install', workflow)
        self.assertIn('install_consumer', workflow)

    def test_install_tree_consumer_has_real_public_api_call(self):
        source = (ROOT / 'tests/consumer/main.cpp').read_text()
        self.assertIn('cipher::core::build_info()', source)
        self.assertIn('cipher::observability::Logger', source)
        config = (ROOT / 'cmake/CipherTraderConfig.cmake.in').read_text()
        self.assertIn('CipherTraderTargets', config)

    def test_evidence_does_not_hide_blocked_oracle_or_lockfile(self):
        evidence = (ROOT / 'delivery/evidence/ip-00-ip-01.md').read_text()
        self.assertIn('IP-00', evidence)
        self.assertIn('Blocked', evidence)
        self.assertIn('conan.lock', evidence)
        self.assertIn('403', evidence)


if __name__ == '__main__':
    unittest.main()
