#pragma once

#include <cipher/core/digest.hpp>
#include <cipher/core/error.hpp>
#include <cstddef>
#include <cstdint>
#include <string>
#include <string_view>
#include <variant>
#include <vector>

namespace cipher::core {

using ConfigBytes = std::vector<std::byte>;
using ConfigValue = std::variant<bool, std::int64_t, std::string, ConfigBytes>;

enum class ConfigSource { Default, File, Environment, Cli, SecretReference };

struct ConfigField {
    std::string key;
    ConfigValue value;
    ConfigSource source;
    bool sensitive;
};

class ConfigSet {
   public:
    static Result<ConfigSet> create(std::vector<ConfigField> fields);
    [[nodiscard]] std::vector<std::byte> canonical_bytes() const;
    [[nodiscard]] Digest256 digest() const;
    [[nodiscard]] std::string redacted_display() const;
    [[nodiscard]] const std::vector<ConfigField>& fields() const noexcept { return fields_; }

   private:
    explicit ConfigSet(std::vector<ConfigField> fields) : fields_(std::move(fields)) {}
    std::vector<ConfigField> fields_;
};

}  // namespace cipher::core
