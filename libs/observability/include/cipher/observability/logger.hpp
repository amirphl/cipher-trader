#pragma once

#include <cstdint>
#include <functional>
#include <span>
#include <string>
#include <string_view>
#include <variant>

namespace cipher::observability {

enum class Level { debug, info, warning, error, critical };

struct Secret {
    std::string_view value;
};

using FieldValue = std::variant<std::string_view, std::int64_t, bool, Secret>;

struct Field {
    std::string key;
    FieldValue value;
};

class Logger {
   public:
    using Sink = std::function<void(std::string_view)>;

    Logger();
    explicit Logger(Sink sink);

    void log(Level level, std::string_view event, std::span<const Field> fields = {}) const;

   private:
    Sink sink_;
};

}  // namespace cipher::observability
