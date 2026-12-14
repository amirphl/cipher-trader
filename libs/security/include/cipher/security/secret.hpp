#pragma once

#include <ostream>
#include <string>
#include <string_view>

namespace cipher::security {

class SecretString {
   public:
    explicit SecretString(std::string value) : value_(std::move(value)) {}
    ~SecretString();
    SecretString(const SecretString&) = default;
    SecretString& operator=(const SecretString&) = default;
    SecretString(SecretString&&) noexcept = default;
    SecretString& operator=(SecretString&&) noexcept = default;

    [[nodiscard]] std::string_view expose_secret() const noexcept { return value_; }
    [[nodiscard]] static constexpr std::string_view redacted_display() noexcept {
        return "[REDACTED]";
    }

   private:
    std::string value_;
};

inline std::ostream& operator<<(std::ostream& stream, const SecretString&) {
    return stream << SecretString::redacted_display();
}

}  // namespace cipher::security
