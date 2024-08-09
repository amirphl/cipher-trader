#include <gtest/gtest.h>

#include <cipher/event/envelope.hpp>
#include <cipher/event/registry.hpp>

namespace {
using namespace cipher::event;
using cipher::core::CorrelationId;
using cipher::core::SessionId;

TEST(EventEnvelope, EncodesTaxonomyAndOptionalTimestampMetadata) {
    EventEnvelope envelope{"cipher.trade",
                           1,
                           EventKind::Fact,
                           SessionId::parse("00112233-4455-6677-8899-aabbccddeeff").value(),
                           CorrelationId::parse("10112233-4455-6677-8899-aabbccddeeff").value(),
                           std::nullopt,
                           7,
                           cipher::time::ExchangeEventTime{10, cipher::time::TimeUnit::Milliseconds,
                                                           cipher::time::TimeQuality::Exact},
                           std::nullopt,
                           std::nullopt,
                           std::nullopt,
                           Watermark{100, 2},
                           std::nullopt,
                           {}};
    EXPECT_EQ(envelope.kind, EventKind::Fact);
    EXPECT_TRUE(envelope.canonical_bytes().has_value());
    EXPECT_NE(envelope.canonical_bytes().value().size(), 0U);
}

TEST(SchemaRegistry, RejectsDuplicateIdsAndRequiredFieldChanges) {
    SchemaRegistry<8> registry;
    const SchemaDescriptor initial{
        "cipher.order", 1, "execution", "canonical-v1",
        1024,           8, false,       {{1, "order_id", true}, {2, "quantity", true}}};
    ASSERT_TRUE(registry.register_schema(initial).has_value());
    EXPECT_FALSE(registry.register_schema(initial).has_value());
    const SchemaDescriptor optional_addition{
        "cipher.order", 2,
        "execution",    "canonical-v1",
        1024,           8,
        false,          {{1, "order_id", true}, {2, "quantity", true}, {3, "note", false}}};
    EXPECT_TRUE(registry.check_compatibility(initial, optional_addition).has_value());
    const SchemaDescriptor changed_required{
        "cipher.order", 3, "execution", "canonical-v1",
        1024,           8, false,       {{1, "order_id", true}, {2, "quantity", false}}};
    EXPECT_FALSE(registry.check_compatibility(initial, changed_required).has_value());
    EXPECT_EQ(registry.lookup("cipher.order", 1)->owner, "execution");
}
}  // namespace
