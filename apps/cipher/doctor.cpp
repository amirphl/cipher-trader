#include "doctor.hpp"

#include <fmt/format.h>

#include <cipher/core/build_info.hpp>

namespace cipher::apps {
namespace {

std::string json_escape(std::string_view input) {
    std::string output;
    for (const char character : input) {
        switch (character) {
            case '"':
                output += "\\\"";
                break;
            case '\\':
                output += "\\\\";
                break;
            case '\n':
                output += "\\n";
                break;
            case '\r':
                output += "\\r";
                break;
            case '\t':
                output += "\\t";
                break;
            default:
                output.push_back(character);
        }
    }
    return output;
}

}  // namespace

DoctorReport make_doctor_report() {
    const auto build = cipher::core::build_info();
    const bool cxx23 = build.cxx_standard >= 202302L;
    DoctorReport report{
        .schema = "cipher-doctor/1",
        .status = cxx23 ? "ok" : "error",
        .product = std::string{build.product},
        .version = std::string{build.version},
        .compiler = std::string{build.compiler},
        .cxx_standard = build.cxx_standard,
        .debug = build.debug,
        .checks =
            {
                Check{"native_build", "ok", "native libraries linked successfully"},
                Check{
                    "cxx23",
                    cxx23 ? "ok" : "error",
                    cxx23 ? "C++23 is active" : "the compiler did not enable C++23",
                },
            },
    };
    return report;
}

std::string render_doctor(const DoctorReport& report, OutputFormat format) {
    if (format == OutputFormat::human) {
        std::string output = fmt::format("status: {}\nproduct: {} {}\n", report.status,
                                         report.product, report.version);
        for (const auto& check : report.checks) {
            output += fmt::format("{}: {} — {}\n", check.name, check.status, check.detail);
        }
        return output;
    }

    std::string checks;
    for (std::size_t index = 0; index < report.checks.size(); ++index) {
        if (index != 0) {
            checks += ',';
        }
        const auto& check = report.checks[index];
        checks +=
            fmt::format(R"({{"name":"{}","status":"{}","detail":"{}"}})", json_escape(check.name),
                        json_escape(check.status), json_escape(check.detail));
    }
    return fmt::format(
        "{{\"schema\":\"{}\",\"status\":\"{}\",\"product\":\"{}\",\"version\":\"{}\","
        "\"build\":{{\"compiler\":\"{}\",\"cxx_standard\":{},\"debug\":{}}},"
        "\"checks\":[{}]}}\n",
        report.schema, report.status, json_escape(report.product), report.version,
        json_escape(report.compiler), report.cxx_standard, report.debug, checks);
}

}  // namespace cipher::apps
