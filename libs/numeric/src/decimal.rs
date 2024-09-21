use cipher_core::{Error, ErrorCode, ErrorDomain, Result, make_error};
use std::fmt;

pub const MAX_SCALE: u8 = 18;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoundingMode {
    HalfEven,
    Floor,
    Ceiling,
    Truncation,
    AwayFromZero,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Decimal {
    pub coefficient: i64,
    pub scale: u8,
}

impl Decimal {
    pub fn parse(text: &str) -> Result<Self> {
        if text.is_empty() {
            return Err(decimal_error(ErrorCode::ParseFailed, "decimal is empty"));
        }
        let raw = text.as_bytes();
        let mut index = 0;
        let negative = raw[0] == b'-';
        if negative {
            index += 1;
        }
        if index >= raw.len() || raw[index] == b'.' {
            return Err(decimal_error(
                ErrorCode::ParseFailed,
                "decimal requires digits before decimal point",
            ));
        }
        let mut magnitude = 0_u128;
        let mut scale = 0_u8;
        let mut point = false;
        let mut any_fraction = false;
        while index < raw.len() {
            let character = raw[index];
            if character == b'.' && !point {
                point = true;
                index += 1;
                continue;
            }
            if !character.is_ascii_digit() {
                return Err(decimal_error(
                    ErrorCode::ParseFailed,
                    "decimal contains a non-digit character",
                ));
            }
            magnitude = magnitude
                .checked_mul(10)
                .and_then(|value| value.checked_add(u128::from(character - b'0')))
                .ok_or_else(|| {
                    decimal_error(
                        ErrorCode::Overflow,
                        "decimal coefficient exceeds int64 range",
                    )
                })?;
            if point {
                scale = scale.saturating_add(1);
                any_fraction = true;
            }
            if scale > MAX_SCALE {
                return Err(decimal_error(
                    ErrorCode::InvalidScale,
                    "decimal scale exceeds 18",
                ));
            }
            index += 1;
        }
        if point && !any_fraction {
            return Err(decimal_error(
                ErrorCode::ParseFailed,
                "decimal point requires fractional digits",
            ));
        }
        let limit = if negative {
            1_u128 << 63
        } else {
            i64::MAX as u128
        };
        if magnitude > limit {
            return Err(decimal_error(
                ErrorCode::Overflow,
                "decimal coefficient exceeds int64 range",
            ));
        }
        let coefficient = if negative && magnitude == (1_u128 << 63) {
            i64::MIN
        } else if negative {
            -(magnitude as i64)
        } else {
            magnitude as i64
        };
        Ok(Self { coefficient, scale })
    }

    pub fn create(coefficient: i64, scale: u8) -> Result<Self> {
        if scale > MAX_SCALE {
            return Err(decimal_error(
                ErrorCode::InvalidScale,
                "decimal scale exceeds 18",
            ));
        }
        Ok(Self { coefficient, scale })
    }

    pub fn rescale(self, target_scale: u8, mode: RoundingMode) -> Result<Self> {
        if target_scale > MAX_SCALE {
            return Err(decimal_error(
                ErrorCode::InvalidScale,
                "target scale exceeds 18",
            ));
        }
        let coefficient = if target_scale >= self.scale {
            narrow(i128::from(self.coefficient) * power_of_ten(target_scale - self.scale))?
        } else {
            round_quotient(
                i128::from(self.coefficient),
                power_of_ten(self.scale - target_scale),
                mode,
            )
            .and_then(narrow)?
        };
        Ok(Self {
            coefficient,
            scale: target_scale,
        })
    }

    pub fn checked_add(self, other: Self) -> Result<Self> {
        let common_scale = self.scale.max(other.scale);
        let left = i128::from(self.coefficient) * power_of_ten(common_scale - self.scale);
        let right = i128::from(other.coefficient) * power_of_ten(common_scale - other.scale);
        Ok(Self {
            coefficient: narrow(left + right)?,
            scale: common_scale,
        })
    }

    pub fn checked_subtract(self, other: Self) -> Result<Self> {
        let common_scale = self.scale.max(other.scale);
        let left = i128::from(self.coefficient) * power_of_ten(common_scale - self.scale);
        let right = i128::from(other.coefficient) * power_of_ten(common_scale - other.scale);
        Ok(Self {
            coefficient: narrow(left - right)?,
            scale: common_scale,
        })
    }

    pub fn checked_multiply(self, other: Self) -> Result<Self> {
        let result_scale = self
            .scale
            .checked_add(other.scale)
            .filter(|scale| *scale <= MAX_SCALE)
            .ok_or_else(|| {
                decimal_error(ErrorCode::InvalidScale, "exact product scale exceeds 18")
            })?;
        let coefficient = narrow(i128::from(self.coefficient) * i128::from(other.coefficient))?;
        Ok(Self {
            coefficient,
            scale: result_scale,
        })
    }

    /// Multiply in a wide intermediate and round once at the settlement scale.
    pub fn multiply_to(self, other: Self, scale: u8, mode: RoundingMode) -> Result<Self> {
        if self.scale > MAX_SCALE || other.scale > MAX_SCALE || scale > MAX_SCALE {
            return Err(decimal_error(
                ErrorCode::InvalidScale,
                "unsupported multiplication scale",
            ));
        }
        let product = i128::from(self.coefficient) * i128::from(other.coefficient);
        let source = self.scale + other.scale;
        let rounded = if source >= scale {
            round_quotient(product, power_of_ten(source - scale), mode)?
        } else {
            product
                .checked_mul(power_of_ten(scale - source))
                .ok_or_else(|| decimal_error(ErrorCode::Overflow, "scaled product overflow"))?
        };
        Self::create(narrow(rounded)?, scale)
    }

    pub fn checked_divide(
        self,
        divisor: Self,
        result_scale: u8,
        mode: RoundingMode,
    ) -> Result<Self> {
        if divisor.coefficient == 0 {
            return Err(decimal_error(
                ErrorCode::DivisionByZero,
                "decimal division by zero",
            ));
        }
        if result_scale > MAX_SCALE {
            return Err(decimal_error(
                ErrorCode::InvalidScale,
                "result scale exceeds 18",
            ));
        }
        let numerator_power = i32::from(result_scale) + i32::from(divisor.scale);
        let denominator_power = i32::from(self.scale);
        let mut numerator = i128::from(self.coefficient);
        let mut denominator = i128::from(divisor.coefficient);
        if numerator_power >= denominator_power {
            numerator = numerator
                .checked_mul(power_of_ten((numerator_power - denominator_power) as u8))
                .ok_or_else(|| {
                    decimal_error(
                        ErrorCode::Overflow,
                        "decimal division intermediate overflow",
                    )
                })?;
        } else {
            denominator = denominator
                .checked_mul(power_of_ten((denominator_power - numerator_power) as u8))
                .ok_or_else(|| {
                    decimal_error(
                        ErrorCode::Overflow,
                        "decimal division intermediate overflow",
                    )
                })?;
        }
        let coefficient = round_quotient(numerator, denominator, mode).and_then(narrow)?;
        Ok(Self {
            coefficient,
            scale: result_scale,
        })
    }

    #[must_use]
    pub fn compare(self, other: Self) -> i8 {
        let common_scale = self.scale.max(other.scale);
        let left = i128::from(self.coefficient) * power_of_ten(common_scale - self.scale);
        let right = i128::from(other.coefficient) * power_of_ten(common_scale - other.scale);
        match left.cmp(&right) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        }
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let negative = self.coefficient < 0;
        let mut digits = (i128::from(self.coefficient).abs()).to_string();
        if self.scale != 0 {
            let scale = usize::from(self.scale);
            if digits.len() <= scale {
                digits.insert_str(0, &"0".repeat(scale - digits.len() + 1));
            }
            digits.insert(digits.len() - scale, '.');
        }
        if negative {
            digits.insert(0, '-');
        }
        formatter.write_str(&digits)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Price {
    pub value: Decimal,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quantity {
    pub value: Decimal,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Money {
    pub value: Decimal,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rate {
    pub value: Decimal,
}

fn power_of_ten(exponent: u8) -> i128 {
    let mut result = 1_i128;
    for _ in 0..exponent {
        result *= 10;
    }
    result
}

fn narrow(value: i128) -> Result<i64> {
    i64::try_from(value)
        .map_err(|_| decimal_error(ErrorCode::Overflow, "decimal coefficient overflow"))
}

fn round_quotient(numerator: i128, denominator: i128, mode: RoundingMode) -> Result<i128> {
    let negative = (numerator < 0) != (denominator < 0);
    let abs_numerator = numerator
        .checked_abs()
        .ok_or_else(|| decimal_error(ErrorCode::Overflow, "decimal intermediate overflow"))?;
    let abs_denominator = denominator
        .checked_abs()
        .ok_or_else(|| decimal_error(ErrorCode::Overflow, "decimal intermediate overflow"))?;
    let mut quotient = abs_numerator / abs_denominator;
    let remainder = abs_numerator % abs_denominator;
    if remainder != 0 {
        let increment = match mode {
            RoundingMode::HalfEven => {
                remainder > abs_denominator - remainder
                    || (remainder == abs_denominator - remainder && quotient % 2 == 1)
            }
            RoundingMode::Floor => negative,
            RoundingMode::Ceiling => !negative,
            RoundingMode::Truncation => false,
            RoundingMode::AwayFromZero => true,
        };
        if increment {
            quotient += 1;
        }
    }
    if negative {
        quotient
            .checked_neg()
            .ok_or_else(|| decimal_error(ErrorCode::Overflow, "decimal intermediate overflow"))
    } else {
        Ok(quotient)
    }
}

fn decimal_error(code: ErrorCode, message: &str) -> Error {
    make_error(code, ErrorDomain::Numeric, message, false, "")
}
