#include <gtest/gtest.h>

#include <array>
#include <cipher/observability/logger.hpp>
#include <string>
#include <string_view>

namespace {

using cipher::observability::Field;
using cipher::observability::Level;
using cipher::observability::Logger;
using cipher::observability::Secret;

TEST(Logger, EmitsStructuredFieldsAndRedactsSecrets) {
    std::string output;
    Logger logger{[&output](std::string_view record) { output = record; }};
    const std::array fields{
        Field{"order_id", std::string_view{"abc-123"}},
        Field{"credential", Secret{"raw-secret"}},
    };

    logger.log(Level::info, "order_filled", fields);

    EXPECT_NE(output.find("\"event\":\"order_filled\""), std::string::npos);
    EXPECT_NE(output.find("\"level\":\"info\""), std::string::npos);
    EXPECT_NE(output.find("\"order_id\":\"abc-123\""), std::string::npos);
    EXPECT_NE(output.find("\"credential\":\"<redacted>\""), std::string::npos);
    EXPECT_EQ(output.find("raw-secret"), std::string::npos);
}

TEST(Logger, EscapesJsonAndBoundsTextValues) {
    std::string output;
    Logger logger{[&output](std::string_view record) { output = record; }};
    const std::string oversized(1100, 'x');
    const std::array fields{
        Field{"quoted", std::string_view{"a\"b\nc"}},
        Field{"large", std::string_view{oversized}},
    };

    logger.log(Level::warning, "input_event", fields);

    EXPECT_NE(output.find("a\\\"b\\nc"), std::string::npos);
    EXPECT_NE(output.find("...[truncated]"), std::string::npos);
    EXPECT_LT(output.size(), std::size_t{1400});
}

bool valid_utf8(std::string_view input) {
    std::size_t index = 0;
    while (index < input.size()) {
        const auto lead = static_cast<unsigned char>(input[index]);
        if (lead < 0x80) {
            ++index;
            continue;
        }
        std::size_t length = 0;
        if ((lead & 0xe0) == 0xc0)
            length = 2;
        else if ((lead & 0xf0) == 0xe0)
            length = 3;
        else if ((lead & 0xf8) == 0xf0)
            length = 4;
        else
            return false;
        if (index + length > input.size()) return false;
        for (std::size_t offset = 1; offset < length; ++offset) {
            if ((static_cast<unsigned char>(input[index + offset]) & 0xc0) != 0x80) return false;
        }
        index += length;
    }
    return true;
}

TEST(Logger, TruncationPreservesUtf8Boundaries) {
    std::string output;
    Logger logger{[&output](std::string_view record) { output = record; }};
    std::string oversized;
    for (int index = 0; index < 600; ++index) {
        oversized += "\xce\xbb";
    }
    const std::array fields{Field{"unicode", std::string_view{oversized}}};

    logger.log(Level::info, "unicode_event", fields);

    EXPECT_NE(output.find("...[truncated]"), std::string::npos);
    EXPECT_TRUE(valid_utf8(output));
}

}  // namespace
