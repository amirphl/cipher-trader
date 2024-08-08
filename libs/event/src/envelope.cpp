#include <cipher/event/envelope.hpp>

#include <cipher/core/canonical.hpp>

namespace cipher::event {
namespace {
template <typename Domain>
void write_timestamp(cipher::core::CanonicalWriter& writer,
                     const std::optional<cipher::time::Timestamp<Domain>>& timestamp) {
    writer.boolean(timestamp.has_value());
    if (timestamp) {
        writer.i64(timestamp->ticks);
        writer.u8(static_cast<std::uint8_t>(timestamp->unit));
        writer.u8(static_cast<std::uint8_t>(timestamp->quality));
    }
}
}  // namespace

cipher::core::Result<std::vector<std::byte>> EventEnvelope::canonical_bytes() const {
    if (provenance.size() > 4096) {
        return cipher::core::unexpected(cipher::core::make_error(
            cipher::core::ErrorCode::CapacityExceeded, cipher::core::ErrorDomain::Event,
            "event provenance exceeds 4096 bytes"));
    }
    cipher::core::CanonicalWriter writer;
    (void)writer.text(schema_id);
    writer.u32(schema_version);
    writer.u8(static_cast<std::uint8_t>(kind));
    writer.bytes(session_id.bytes());
    writer.bytes(correlation_id.bytes());
    writer.boolean(causation_id.has_value());
    if (causation_id) writer.bytes(causation_id->bytes());
    writer.u64(ingestion_sequence);
    write_timestamp(writer, exchange_event_time);
    write_timestamp(writer, gateway_receive_time);
    write_timestamp(writer, normalized_time);
    write_timestamp(writer, local_receive_monotonic);
    writer.boolean(watermark.has_value());
    if (watermark) {
        writer.i64(watermark->normalized_time_ns);
        writer.u64(watermark->sequence);
    }
    writer.boolean(heartbeat.has_value());
    if (heartbeat) {
        writer.i64(heartbeat->monotonic_elapsed_ns);
        writer.i64(heartbeat->event_time_progress_ns);
    }
    writer.bytes(provenance);
    return std::vector<std::byte>{writer.bytes().begin(), writer.bytes().end()};
}

}  // namespace cipher::event
