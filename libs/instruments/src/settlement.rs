use super::*;

impl Instrument {
    /// Signed quantity is positive for a purchase. Legs are from the holder's perspective.
    pub fn spot_fill(&self, signed_quantity: Decimal, price: Decimal) -> Result<[AssetAmount; 2]> {
        self.validate()?;
        if self.spec != InstrumentSpec::Spot {
            return Err(unsupported());
        }
        self.check_position(signed_quantity)?;
        check_positive_multiple(price, self.tick)?;
        let mut coefficient =
            -i128::from(signed_quantity.coefficient) * i128::from(price.coefficient);
        let mut scale = signed_quantity.scale + price.scale;
        while scale > 0
            && coefficient % 10 == 0
            && (scale > MAX_SCALE || i64::try_from(coefficient).is_err())
        {
            coefficient /= 10;
            scale -= 1;
        }
        if scale > MAX_SCALE {
            return Err(error(
                ErrorCode::InvalidScale,
                "spot payment exceeds decimal scale",
            ));
        }
        let payment = i64::try_from(coefficient).map_err(|_| overflow())?;
        Ok([
            AssetAmount {
                asset: self.base,
                amount: signed_quantity,
            },
            AssetAmount {
                asset: self.quote,
                amount: Decimal {
                    coefficient: payment,
                    scale,
                },
            },
        ])
    }

    /// Realized P&L, expressed exactly at the settlement asset's requested scale.
    /// Prices may be average costs or official settlement prices between tradable ticks.
    pub fn settle(
        &self,
        signed_quantity: Decimal,
        entry: Decimal,
        exit: Decimal,
        scale: u8,
    ) -> Result<AssetAmount> {
        self.validate()?;
        let contract = match &self.spec {
            InstrumentSpec::Perpetual { contract, .. }
            | InstrumentSpec::DatedFuture { contract, .. } => contract,
            _ => return Err(unsupported()),
        };
        self.check_position(signed_quantity)?;
        positive(entry)?;
        positive(exit)?;
        if scale > MAX_SCALE {
            return Err(error(ErrorCode::InvalidScale, "invalid settlement scale"));
        }
        let price_scale = entry.scale.max(exit.scale);
        let aligned =
            |p: Decimal| i128::from(p.coefficient) * 10_i128.pow(u32::from(price_scale - p.scale));
        let change = aligned(exit) - aligned(entry);
        // Linear: q * m * (exit - entry). Inverse: divide that same expression
        // by entry * exit. Reduce all factors before multiplying or rounding.
        let mut numerator = [
            signed_quantity.coefficient.unsigned_abs() as u128,
            contract.multiplier.coefficient as u128,
            change.unsigned_abs(),
        ];
        let mut denominator = [1_u128; 2];
        let mut exponent = i32::from(scale)
            - i32::from(signed_quantity.scale)
            - i32::from(contract.multiplier.scale)
            - i32::from(price_scale);
        if contract.form == ContractForm::Inverse {
            denominator = [entry.coefficient as u128, exit.coefficient as u128];
            exponent += i32::from(entry.scale) + i32::from(exit.scale);
        }
        let negative = (signed_quantity.coefficient < 0) != (change < 0);
        let coefficient = exact_coefficient(&mut numerator, &mut denominator, exponent, negative)?;
        Ok(AssetAmount {
            asset: contract.settlement,
            amount: Decimal { coefficient, scale },
        })
    }

    fn check_position(&self, quantity: Decimal) -> Result<()> {
        if quantity.coefficient == 0
            || quantity.scale > MAX_SCALE
            || !is_multiple(quantity, self.quantity_step)
        {
            return Err(invalid(
                "quantity must be a nonzero multiple of the quantity step",
            ));
        }
        Ok(())
    }
}

fn overflow() -> Error {
    error(ErrorCode::Overflow, "settlement coefficient exceeds int64")
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn cancel(divisor: &mut u128, factors: &mut [u128]) {
    for factor in factors {
        let common = gcd(*factor, *divisor);
        *factor /= common;
        *divisor /= common;
    }
}

fn exact_coefficient(
    numerator: &mut [u128],
    denominator: &mut [u128],
    exponent: i32,
    negative: bool,
) -> Result<i64> {
    if numerator.contains(&0) {
        return Ok(0);
    }
    let inexact = || {
        error(
            ErrorCode::InvalidScale,
            "settlement requires a fractional minor unit",
        )
    };
    for divisor in denominator.iter_mut() {
        cancel(divisor, numerator);
    }
    let mut extra = 1_u128;
    for _ in 0..exponent.unsigned_abs() {
        let mut ten = 10;
        if exponent < 0 {
            cancel(&mut ten, numerator);
            if ten != 1 {
                return Err(inexact());
            }
        } else {
            cancel(&mut ten, denominator);
            extra = extra.checked_mul(ten).ok_or_else(overflow)?;
        }
    }
    if denominator.iter().any(|&v| v != 1) {
        return Err(inexact());
    }
    let magnitude = numerator
        .iter()
        .try_fold(extra, |v, &n| v.checked_mul(n))
        .ok_or_else(overflow)?;
    if negative && magnitude == 1_u128 << 63 {
        return Ok(i64::MIN);
    }
    let value = i64::try_from(magnitude).map_err(|_| overflow())?;
    Ok(if negative { -value } else { value })
}
