#include <algorithm>
#include <cipher/core/canonical.hpp>
#include <cipher/core/config.hpp>

namespace cipher::core {

Result<ConfigSet> ConfigSet::create(std::vector<ConfigField> fields) {
    std::ranges::sort(fields, {}, &ConfigField::key);
    for (std::size_t index = 1; index < fields.size(); ++index) {
        if (fields[index - 1].key == fields[index].key) {
            return cipher::core::unexpected(make_error(ErrorCode::DuplicateId, ErrorDomain::Config,
                                                       "configuration key is duplicated"));
        }
    }
    return ConfigSet{std::move(fields)};
}

std::vector<std::byte> ConfigSet::canonical_bytes() const {
    CanonicalWriter writer;
    writer.u32(static_cast<std::uint32_t>(fields_.size()));
    for (const auto& field : fields_) {
        (void)writer.text(field.key);
        writer.u8(static_cast<std::uint8_t>(field.source));
        writer.boolean(field.sensitive);
        if (field.sensitive) {
            writer.u8(0xff);
            (void)writer.text("[REDACTED]");
        } else {
            std::visit(
                [&](const auto& value) {
                    using T = std::decay_t<decltype(value)>;
                    if constexpr (std::is_same_v<T, bool>) {
                        writer.u8(0);
                        writer.boolean(value);
                    } else if constexpr (std::is_same_v<T, std::int64_t>) {
                        writer.u8(1);
                        writer.i64(value);
                    } else if constexpr (std::is_same_v<T, std::string>) {
                        writer.u8(2);
                        (void)writer.text(value);
                    } else {
                        writer.u8(3);
                        writer.bytes(value);
                    }
                },
                field.value);
        }
    }
    return std::vector<std::byte>{writer.bytes().begin(), writer.bytes().end()};
}

Digest256 ConfigSet::digest() const {
    const auto bytes = canonical_bytes();
    return sha256(bytes);
}

std::string ConfigSet::redacted_display() const {
    std::string output;
    for (const auto& field : fields_) {
        if (!output.empty()) {
            output.push_back('\n');
        }
        output += field.key;
        output += '=';
        if (field.sensitive) {
            output += "[REDACTED]";
        } else {
            std::visit(
                [&](const auto& value) {
                    using T = std::decay_t<decltype(value)>;
                    if constexpr (std::is_same_v<T, bool>) {
                        output += value ? "true" : "false";
                    } else if constexpr (std::is_same_v<T, std::int64_t>) {
                        output += std::to_string(value);
                    } else if constexpr (std::is_same_v<T, std::string>) {
                        output += value;
                    } else {
                        output += "<" + std::to_string(value.size()) + " bytes>";
                    }
                },
                field.value);
        }
    }
    return output;
}

}  // namespace cipher::core
