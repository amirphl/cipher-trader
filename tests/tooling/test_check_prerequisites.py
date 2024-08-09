import unittest
from unittest.mock import patch

from tools import check_prerequisites


class PrerequisiteTest(unittest.TestCase):
    def setUp(self):
        self.cxx_environment = patch.dict('os.environ', {'CXX': 'c++'})
        self.cxx_environment.start()
        self.addCleanup(self.cxx_environment.stop)
        self.outputs = {
            ('cmake', '--version'): 'cmake version 4.4.5\n',
            ('ninja', '--version'): '1.13.2\n',
            ('conan', '--version'): 'Conan version 2.30.0\n',
            ('c++', '--version'): 'Apple clang version 17.0.0\n',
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

    def test_missing_ninja_has_os_guidance_without_package_execution(self):
        del self.outputs[('ninja', '--version')]
        checks = check_prerequisites.evaluate(self.runner)
        ninja = next(check for check in checks if check.name == 'ninja')
        self.assertFalse(ninja.ok)
        rendered = check_prerequisites.render(checks, os_name='macos')
        self.assertIn('brew install ninja', rendered)
        self.assertNotIn('sudo', rendered)
        self.assertTrue(all(command[1] == '--version' for command in self.calls))

    def test_old_cmake_is_rejected(self):
        self.outputs[('cmake', '--version')] = 'cmake version 3.24.0\n'
        checks = check_prerequisites.evaluate(self.runner)
        cmake = next(check for check in checks if check.name == 'cmake')
        self.assertFalse(cmake.ok)
        self.assertIn('3.25', cmake.message)

    def test_old_gcc_is_rejected(self):
        self.outputs[('c++', '--version')] = 'g++ (GCC) 13.3.0\n'
        checks = check_prerequisites.evaluate(self.runner)
        compiler = next(check for check in checks if check.name == 'c++')
        self.assertFalse(compiler.ok)
        self.assertIn('14', compiler.message)

    def test_cxx_environment_selects_compiler(self):
        self.outputs[('clang++-18', '--version')] = 'Ubuntu clang version 18.1.8\n'
        with patch.dict('os.environ', {'CXX': 'clang++-18'}):
            checks = check_prerequisites.evaluate(self.runner)
        compiler = next(check for check in checks if check.name == 'c++')
        self.assertTrue(compiler.ok)
        self.assertIn(('clang++-18', '--version'), self.calls)

    def test_missing_conan_is_actionable(self):
        del self.outputs[('conan', '--version')]
        rendered = check_prerequisites.render(check_prerequisites.evaluate(self.runner), os_name='arch')
        self.assertIn('Conan', rendered)
        self.assertIn('pacman -S conan', rendered)


if __name__ == '__main__':
    unittest.main()
