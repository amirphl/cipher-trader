#pragma once

#include <string>
#include <vector>

namespace cipher::apps {

enum class OutputFormat { human, json };

struct Check {
    std::string name;
    std::string status;
    std::string detail;
};

struct DoctorReport {
    std::string schema;
    std::string status;
    std::string product;
    std::string version;
    std::string compiler;
    long long cxx_standard;
    bool debug;
    std::vector<Check> checks;
};

[[nodiscard]] DoctorReport make_doctor_report();
[[nodiscard]] std::string render_doctor(const DoctorReport& report, OutputFormat format);

}  // namespace cipher::apps
