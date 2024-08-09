#pragma once

#include <cipher/core/id.hpp>
#include <cipher/time/timestamp.hpp>
#include <cstdint>
#include <optional>
#include <string>
#include <vector>

namespace cipher::event {

enum class EventKind : std::uint8_t { Fact = 1, Command = 2, Effect = 3, Observation = 4 };
struct Watermark {
    std::int64_t normalized_time_ns;
    std::uint64_t sequence;
};
struct Heartbeat {
    std::int64_t monotonic_elapsed_ns;
    std::int64_t event_time_progress_ns;
};

struct EventEnvelope {
    std::string schema_id;
    std::uint32_t schema_version;
    EventKind kind;
    cipher::core::SessionId session_id;
    cipher::core::CorrelationId correlation_id;
    std::optional<cipher::core::CorrelationId> causation_id;
    std::uint64_t ingestion_sequence;
    std::optional<cipher::time::ExchangeEventTime> exchange_event_time;
    std::optional<cipher::time::GatewayReceiveTime> gateway_receive_time;
    std::optional<cipher::time::NormalizedTime> normalized_time;
    std::optional<cipher::time::LocalReceiveMonotonic> local_receive_monotonic;
    std::optional<Watermark> watermark;
    std::optional<Heartbeat> heartbeat;
    std::vector<std::byte> provenance;

    [[nodiscard]] cipher::core::Result<std::vector<std::byte>> canonical_bytes() const;
};

}  // namespace cipher::event
