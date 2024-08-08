from conan import ConanFile


class CipherTraderConan(ConanFile):
    name = 'cipher-trader'
    version = '0.1.0'
    settings = 'os', 'compiler', 'build_type', 'arch'
    generators = 'CMakeDeps', 'CMakeToolchain'

    def requirements(self):
        self.requires('cli11/2.6.2')
        self.requires('fmt/12.1.0')
        self.requires('spdlog/1.17.0')
        self.requires('gtest/1.17.0')
        self.requires('benchmark/1.9.4')

    def configure(self):
        self.options['spdlog'].use_external_fmt = True
