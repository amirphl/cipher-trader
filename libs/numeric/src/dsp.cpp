#include <cipher/numeric/dsp.hpp>
#include <cmath>

namespace cipher::numeric {

cipher::core::Result<std::vector<double>> rolling_sum(std::span<const double> input,
                                                      std::size_t window) {
    if (window == 0 || window > input.size()) {
        return cipher::core::unexpected(cipher::core::make_error(
            cipher::core::ErrorCode::OutOfRange, cipher::core::ErrorDomain::Numeric,
            "rolling sum window is empty or exceeds input"));
    }
    double current = 0;
    for (std::size_t index = 0; index < window; ++index) {
        if (!std::isfinite(input[index])) {
            return cipher::core::unexpected(cipher::core::make_error(
                cipher::core::ErrorCode::InvalidArgument, cipher::core::ErrorDomain::Numeric,
                "rolling sum rejects nonfinite input"));
        }
        current += input[index];
    }
    std::vector<double> output;
    output.reserve(input.size() - window + 1);
    output.push_back(current);
    for (std::size_t index = window; index < input.size(); ++index) {
        if (!std::isfinite(input[index])) {
            return cipher::core::unexpected(cipher::core::make_error(
                cipher::core::ErrorCode::InvalidArgument, cipher::core::ErrorDomain::Numeric,
                "rolling sum rejects nonfinite input"));
        }
        current += input[index] - input[index - window];
        output.push_back(current);
    }
    return output;
}

cipher::core::Result<std::vector<double>> fir_filter(std::span<const double> input,
                                                     std::span<const double> coefficients) {
    if (coefficients.empty()) {
        return cipher::core::unexpected(cipher::core::make_error(
            cipher::core::ErrorCode::OutOfRange, cipher::core::ErrorDomain::Numeric,
            "FIR filter requires at least one coefficient"));
    }
    std::vector<double> output(input.size(), 0.0);
    for (std::size_t index = 0; index < input.size(); ++index) {
        if (!std::isfinite(input[index])) {
            return cipher::core::unexpected(cipher::core::make_error(
                cipher::core::ErrorCode::InvalidArgument, cipher::core::ErrorDomain::Numeric,
                "FIR filter rejects nonfinite input"));
        }
        double value = 0;
        for (std::size_t tap = 0; tap < coefficients.size() && tap <= index; ++tap) {
            if (!std::isfinite(coefficients[tap])) {
                return cipher::core::unexpected(cipher::core::make_error(
                    cipher::core::ErrorCode::InvalidArgument, cipher::core::ErrorDomain::Numeric,
                    "FIR filter rejects nonfinite coefficients"));
            }
            value += input[index - tap] * coefficients[tap];
        }
        output[index] = value;
    }
    return output;
}

}  // namespace cipher::numeric
