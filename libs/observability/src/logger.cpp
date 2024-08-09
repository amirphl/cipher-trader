#include <fmt/format.h>
#include <spdlog/spdlog.h>

#include <algorithm>
#include <cipher/observability/logger.hpp>
#include <cstddef>
#include <iterator>
#include <stdexcept>
#include <type_traits>
#include <utility>

namespace cipher::observability {
namespace {

constexpr std::size_t max_event_size = 128;
constexpr std::size_t max_key_size = 64;
constexpr std::size_t max_value_size = 1024;

std::string_view level_name(Level level) {
    switch (level) {
        case Level::debug:
            return "debug";
        case Level::info:
            return "info";
        case Level::warning:
            return "warning";
        case Level::error:
            return "error";
        case Level::critical:
            return "critical";
    }
    throw std::invalid_argument("unknown log level");
}

void append_text(std::string& output, std::string_view value, std::size_t limit) {
    const bool truncated = value.size() > limit;
    value = value.substr(0, std::min(value.size(), limit));
    for (const char raw : value) {
        const auto character = static_cast<unsigned char>(raw);
        switch (character) {
            case '"':
                output += "\\\"";
                break;
            case '\\':
                output += "\\\\";
                break;
            case '\b':
                output += "\\b";
                break;
            case '\f':
                output += "\\f";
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
                if (character < 0x20) {
                    fmt::format_to(std::back_inserter(output), "\\u{:04x}", character);
                } else {
                    output.push_back(static_cast<char>(character));
                }
        }
    }
    if (truncated) {
        output += "...[truncated]";
    }
}

void append_field(std::string& output, const Field& field) {
    output.push_back('"');
    append_text(output, field.key, max_key_size);
    output += "\":";
    std::visit(
        [&output](const auto& value) {
            using Value = std::decay_t<decltype(value)>;
            if constexpr (std::is_same_v<Value, Secret>) {
                output += "\"<redacted>\"";
            } else if constexpr (std::is_same_v<Value, std::string_view>) {
                output.push_back('"');
                append_text(output, value, max_value_size);
                output.push_back('"');
            } else if constexpr (std::is_same_v<Value, bool>) {
                output += value ? "true" : "false";
            } else {
                fmt::format_to(std::back_inserter(output), "{}", value);
            }
        },
        field.value);
}

spdlog::level::level_enum to_spdlog(Level level) {
    switch (level) {
        case Level::debug:
            return spdlog::level::debug;
        case Level::info:
            return spdlog::level::info;
        case Level::warning:
            return spdlog::level::warn;
        case Level::error:
            return spdlog::level::err;
        case Level::critical:
            return spdlog::level::critical;
    }
    throw std::invalid_argument("unknown log level");
}

}  // namespace

Logger::Logger() = default;

Logger::Logger(Sink sink) : sink_(std::move(sink)) {
    if (!sink_) {
        throw std::invalid_argument("logger sink is required");
    }
}

void Logger::log(Level level, std::string_view event, std::span<const Field> fields) const {
    std::string output;
    output.reserve(256 + fields.size() * 64);
    output += "{\"level\":\"";
    append_text(output, level_name(level), 16);
    output += "\",\"event\":\"";
    append_text(output, event, max_event_size);
    output += "\",\"fields\":{";
    for (std::size_t index = 0; index < fields.size(); ++index) {
        if (index != 0) {
            output.push_back(',');
        }
        append_field(output, fields[index]);
    }
    output += "}}";

    if (sink_) {
        sink_(output);
    } else {
        spdlog::default_logger_raw()->log(to_spdlog(level), output);
    }
}

}  // namespace cipher::observability
