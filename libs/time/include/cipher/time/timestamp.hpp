#pragma once

#include <cipher/core/error.hpp>
#include <cipher/core/wide_integer.hpp>
#include <cstdint>

namespace cipher::time {

enum class TimeUnit { Seconds = 9, Milliseconds = 6, Microseconds = 3, Nanoseconds = 0 };
enum class TimeQuality { Exact, SourceDeclared, Converted, Estimated, Synthesized, Missing };

struct ExchangeEventDomain;
struct GatewayReceiveDomain;
struct NormalizedDomain;
struct LocalReceiveMonotonicDomain;

template <typename Domain>
struct Timestamp {
    std::int64_t ticks;
    TimeUnit unit;
    TimeQuality quality;
};

using ExchangeEventTime = Timestamp<ExchangeEventDomain>;
using GatewayReceiveTime = Timestamp<GatewayReceiveDomain>;
using NormalizedTime = Timestamp<NormalizedDomain>;
using LocalReceiveMonotonic = Timestamp<LocalReceiveMonotonicDomain>;

struct ConversionRecord {
    std::int64_t offset_ns;
    std::int64_t uncertainty_ns;
    std::int64_t sample_age_ns;
    std::uint32_t algorithm_version;
    std::int64_t max_sample_age_ns;
};

template <typename Domain>
struct ConvertedTimestamp {
    Timestamp<Domain> value;
    ConversionRecord record;
};

[[nodiscard]] cipher::core::Result<std::int64_t> to_nanoseconds(std::int64_t ticks,
                                                                TimeUnit unit) noexcept;
[[nodiscard]] cipher::core::Result<std::int64_t> rescale(std::int64_t ticks, TimeUnit source,
                                                         TimeUnit target) noexcept;

template <typename TargetDomain, typename SourceDomain>
[[nodiscard]] cipher::core::Result<ConvertedTimestamp<TargetDomain>> convert(
    Timestamp<SourceDomain> source, TimeUnit target, ConversionRecord record) noexcept {
    if (record.uncertainty_ns < 0 || record.sample_age_ns < 0 || record.max_sample_age_ns < 0 ||
        record.sample_age_ns > record.max_sample_age_ns) {
        return cipher::core::unexpected(cipher::core::make_error(
            record.sample_age_ns > record.max_sample_age_ns ? cipher::core::ErrorCode::StaleSample
                                                            : cipher::core::ErrorCode::OutOfRange,
            cipher::core::ErrorDomain::Time, "invalid or stale timestamp conversion uncertainty"));
    }
    const auto source_ns = to_nanoseconds(source.ticks, source.unit);
    if (!source_ns) {
        return cipher::core::unexpected(source_ns.error());
    }
    const auto adjusted =
        static_cast<cipher::core::WideInt>(*source_ns) + record.offset_ns + record.uncertainty_ns;
    if (adjusted < INT64_MIN || adjusted > INT64_MAX) {
        return cipher::core::unexpected(cipher::core::make_error(
            cipher::core::ErrorCode::Overflow, cipher::core::ErrorDomain::Time,
            "timestamp conversion exceeds signed range"));
    }
    const auto target_value =
        rescale(static_cast<std::int64_t>(adjusted), TimeUnit::Nanoseconds, target);
    if (!target_value) {
        return cipher::core::unexpected(target_value.error());
    }
    return ConvertedTimestamp<TargetDomain>{{*target_value, target, TimeQuality::Converted},
                                            record};
}

}  // namespace cipher::time
