import unittest

from tools import check_prerequisites


class PrerequisiteTest(unittest.TestCase):
    def setUp(self):
        self.outputs = {
            ('rustc', '--version'): 'rustc 1.100.0 (test)\n',
            ('cargo', '--version'): 'cargo 1.100.0 (test)\n',
            ('rustfmt', '--version'): 'rustfmt 1.11.0 (test)\n',
            ('cargo', 'clippy', '--version'): 'clippy 0.1.100\n',
            ('python3', '--version'): 'Python 3.15.2\n',
        }
        self.calls = []

    def runner(self, command):
        self.calls.append(command)
        key = tuple(command)
        if key not in self.outputs:
            raise FileNotFoundError(command[0])
        return self.outputs[key]

    def test_complete_environment_passes(self):
        checks = check_prerequisites.evaluate(self.runner)
        self.assertTrue(all(check.ok for check in checks))
        self.assertEqual(5, len(checks))
        self.assertNotIn('c++', {check.name for check in checks})
        self.assertNotIn('cmake', {check.name for check in checks})
        self.assertNotIn('conan', {check.name for check in checks})

    def test_missing_cargo_clippy_has_rustup_guidance(self):
        del self.outputs[('cargo', 'clippy', '--version')]
        checks = check_prerequisites.evaluate(self.runner)
        clippy = next(check for check in checks if check.name == 'clippy')
        self.assertFalse(clippy.ok)
        rendered = check_prerequisites.render(checks, os_name='macos')
        self.assertIn('rustup component add clippy', rendered)
        self.assertNotIn('sudo', rendered)

    def test_old_rust_is_rejected(self):
        self.outputs[('rustc', '--version')] = 'rustc 1.99.0\n'
        checks = check_prerequisites.evaluate(self.runner)
        rust = next(check for check in checks if check.name == 'rustc')
        self.assertFalse(rust.ok)
        self.assertIn('1.100.0', rust.message)

    def test_old_python_is_rejected(self):
        self.outputs[('python3', '--version')] = 'Python 3.9.0\n'
        checks = check_prerequisites.evaluate(self.runner)
        python = next(check for check in checks if check.name == 'python3')
        self.assertFalse(python.ok)

    def test_missing_cargo_is_actionable(self):
        del self.outputs[('cargo', '--version')]
        rendered = check_prerequisites.render(check_prerequisites.evaluate(self.runner), os_name='arch')
        self.assertIn('Cargo', rendered)
        self.assertIn('rustup', rendered)


if __name__ == '__main__':
    unittest.main()
