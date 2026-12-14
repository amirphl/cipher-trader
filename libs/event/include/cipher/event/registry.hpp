#pragma once

#include <algorithm>
#include <array>
#include <cipher/core/error.hpp>
#include <cstddef>
#include <cstdint>
#include <optional>
#include <string>
#include <string_view>
#include <vector>

namespace cipher::event {

struct SchemaField {
    std::uint16_t number;
    std::string name;
    bool required;
};

struct SchemaDescriptor {
    std::string id;
    std::uint32_t version;
    std::string owner;
    std::string canonical_encoding;
    std::size_t max_size;
    std::size_t max_depth;
    bool unknown_fields;
    std::vector<SchemaField> fields;
};

template <std::size_t Capacity>
class SchemaRegistry {
   public:
    cipher::core::Result<void> register_schema(const SchemaDescriptor& descriptor) {
        for (const auto& existing : entries_) {
            if (existing && existing->id == descriptor.id &&
                existing->version == descriptor.version) {
                return cipher::core::unexpected(cipher::core::make_error(
                    cipher::core::ErrorCode::DuplicateId, cipher::core::ErrorDomain::Event,
                    "schema ID/version is already registered"));
            }
        }
        for (auto& entry : entries_) {
            if (!entry) {
                entry = descriptor;
                return {};
            }
        }
        return cipher::core::unexpected(cipher::core::make_error(
            cipher::core::ErrorCode::CapacityExceeded, cipher::core::ErrorDomain::Event,
            "schema registry capacity is exhausted"));
    }

    [[nodiscard]] const SchemaDescriptor* lookup(std::string_view id,
                                                 std::uint32_t version) const noexcept {
        for (const auto& entry : entries_) {
            if (entry && entry->id == id && entry->version == version) return &*entry;
        }
        return nullptr;
    }

    [[nodiscard]] static cipher::core::Result<void> check_compatibility(
        const SchemaDescriptor& base, const SchemaDescriptor& candidate) {
        if (base.id != candidate.id || candidate.version <= base.version ||
            base.owner != candidate.owner ||
            base.canonical_encoding != candidate.canonical_encoding) {
            return cipher::core::unexpected(cipher::core::make_error(
                cipher::core::ErrorCode::IncompatibleSchema, cipher::core::ErrorDomain::Event,
                "schema identity, version, owner, or encoding is incompatible"));
        }
        for (const auto& required : base.fields) {
            const auto match =
                std::find_if(candidate.fields.begin(), candidate.fields.end(),
                             [&](const auto& field) { return field.number == required.number; });
            if (match == candidate.fields.end() || match->required != required.required) {
                return cipher::core::unexpected(cipher::core::make_error(
                    cipher::core::ErrorCode::IncompatibleSchema, cipher::core::ErrorDomain::Event,
                    "required schema field identity or behavior changed"));
            }
        }
        return {};
    }

   private:
    std::array<std::optional<SchemaDescriptor>, Capacity> entries_{};
};

}  // namespace cipher::event
