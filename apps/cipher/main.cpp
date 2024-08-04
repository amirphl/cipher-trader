#include <CLI/CLI.hpp>
#include <fmt/format.h>

#include <map>
#include <string>

#include <cipher/core/build_info.hpp>

#include "doctor.hpp"

int main(int argc, char** argv) {
    CLI::App app{"Cipher Trader algorithmic trading and research platform", "cipher"};
    app.require_subcommand(1);

    auto* version = app.add_subcommand("version", "Show product and build version");
    auto* doctor = app.add_subcommand("doctor", "Validate the native runtime");
    cipher::apps::OutputFormat output = cipher::apps::OutputFormat::human;
    doctor->add_option("--output", output, "Output format: human or json")
        ->transform(CLI::CheckedTransformer(
            std::map<std::string, cipher::apps::OutputFormat>{
                {"human", cipher::apps::OutputFormat::human},
                {"json", cipher::apps::OutputFormat::json},
            }));

    try {
        app.parse(argc, argv);
        if (version->parsed()) {
            const auto build = cipher::core::build_info();
            fmt::print("{} {}\n", build.product, build.version);
            return 0;
        }
        if (doctor->parsed()) {
            const auto report = cipher::apps::make_doctor_report();
            fmt::print("{}", cipher::apps::render_doctor(report, output));
            return report.status == "ok" ? 0 : 2;
        }
    } catch (const CLI::ParseError& error) {
        return app.exit(error);
    }
    return 0;
}
