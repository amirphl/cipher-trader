#![forbid(unsafe_code)]

//! Stable instrument terms. Effective dates, listing aliases and trading calendars
//! are supplied by the pinned reference-data catalog.
mod settlement;

use cipher_core::{AssetId, Error, ErrorCode, ErrorDomain, InstrumentId, Result, make_error};
use cipher_numeric::{Decimal, MAX_SCALE};
use cipher_time::{NormalizedTime, TimeQuality, to_nanoseconds};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssetKind {
    FiatCurrency,
    NativeToken { network: String },
    Token { network: String, contract: String },
    Commodity,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    pub id: AssetId,
    pub kind: AssetKind,
    pub accounting_scale: u8,
}

impl Asset {
    pub fn validate(&self) -> Result<()> {
        if self.id.is_nil() || self.accounting_scale > MAX_SCALE {
            return Err(invalid("invalid asset identity or accounting scale"));
        }
        let missing_identity = match &self.kind {
            AssetKind::NativeToken { network } => network.trim().is_empty(),
            AssetKind::Token { network, contract } => {
                network.trim().is_empty() || contract.trim().is_empty()
            }
            AssetKind::FiatCurrency | AssetKind::Commodity => false,
        };
        if missing_identity {
            return Err(invalid(
                "token identity requires network and contract metadata",
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContractForm {
    Linear,
    Inverse,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contract {
    pub form: ContractForm,
    /// Base units per linear contract or quote units per inverse contract.
    pub multiplier: Decimal,
    pub settlement: AssetId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionRight {
    Call,
    Put,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExerciseStyle {
    European,
    American,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    Cash,
    Physical,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionSpec {
    pub underlying: InstrumentId,
    pub strike: Decimal,
    pub right: OptionRight,
    pub exercise: ExerciseStyle,
    pub last_trade_ns: i64,
    pub expiry_ns: i64,
    pub multiplier: Decimal,
    pub delivery: Delivery,
    pub settlement: AssetId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FxSpotSpec {
    pub pip: Decimal,
    pub lot: Decimal,
    pub settlement_business_days: u8,
    /// Reference to the versioned session/settlement calendar in the catalog.
    pub calendar: String,
    /// Local time in that calendar's time zone.
    pub rollover_minute: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InstrumentSpec {
    Spot,
    Perpetual {
        contract: Contract,
        funding_interval_ns: u64,
    },
    /// A cash-settled dated contract.
    DatedFuture {
        contract: Contract,
        last_trade_ns: i64,
        expiry_ns: i64,
    },
    FxSpot(FxSpotSpec),
    Option(OptionSpec),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instrument {
    pub id: InstrumentId,
    pub base: AssetId,
    pub quote: AssetId,
    pub tick: Decimal,
    pub quantity_step: Decimal,
    pub spec: InstrumentSpec,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssetAmount {
    pub asset: AssetId,
    pub amount: Decimal,
}

/// Product operations available to a caller. Venue order support belongs to a listing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capability {
    SpotDelivery,
    CashSettlement,
    PeriodicFunding,
    ExpirySettlement,
}

impl Instrument {
    pub fn validate(&self) -> Result<()> {
        if self.id.is_nil() || self.base.is_nil() || self.quote.is_nil() || self.base == self.quote
        {
            return Err(invalid(
                "instrument requires distinct base and quote and non-nil IDs",
            ));
        }
        positive(self.tick)?;
        positive(self.quantity_step)?;
        match &self.spec {
            InstrumentSpec::Spot => Ok(()),
            InstrumentSpec::Perpetual {
                contract,
                funding_interval_ns,
            } => {
                if *funding_interval_ns == 0 {
                    return Err(invalid("funding interval must be positive"));
                }
                self.validate_contract(contract)
            }
            InstrumentSpec::DatedFuture {
                contract,
                last_trade_ns,
                expiry_ns,
            } => {
                validate_expiry(*last_trade_ns, *expiry_ns)?;
                self.validate_contract(contract)
            }
            InstrumentSpec::FxSpot(fx) => {
                if fx.calendar.trim().is_empty() || fx.rollover_minute >= 1440 {
                    return Err(invalid("invalid FX calendar or rollover cutoff"));
                }
                check_positive_multiple(fx.pip, self.tick)?;
                check_positive_multiple(fx.lot, self.quantity_step)
            }
            InstrumentSpec::Option(option) => {
                if option.underlying.is_nil()
                    || option.underlying == self.id
                    || option.settlement.is_nil()
                {
                    return Err(invalid(
                        "option requires an underlying and a settlement asset",
                    ));
                }
                positive(option.strike)?;
                positive(option.multiplier)?;
                validate_expiry(option.last_trade_ns, option.expiry_ns)
            }
        }
    }

    fn validate_contract(&self, contract: &Contract) -> Result<()> {
        positive(contract.multiplier)?;
        let asset = match contract.form {
            ContractForm::Linear => self.quote,
            ContractForm::Inverse => self.base,
        };
        if contract.settlement != asset {
            return Err(invalid("settlement asset conflicts with contract form"));
        }
        Ok(())
    }

    #[must_use]
    pub fn supports(&self, capability: Capability) -> bool {
        matches!(
            (&self.spec, capability),
            (InstrumentSpec::Spot, Capability::SpotDelivery)
                | (
                    InstrumentSpec::Perpetual { .. },
                    Capability::CashSettlement | Capability::PeriodicFunding
                )
                | (
                    InstrumentSpec::DatedFuture { .. },
                    Capability::CashSettlement | Capability::ExpirySettlement
                )
        )
    }

    /// Check the last trading instant separately from post-expiry cash settlement.
    pub fn validate_order(
        &self,
        price: Decimal,
        quantity: Decimal,
        at: NormalizedTime,
    ) -> Result<()> {
        self.validate()?;
        if at.quality == TimeQuality::Missing {
            return Err(invalid("order requires a normalized timestamp"));
        }
        let at_ns = to_nanoseconds(at.ticks, at.unit)?;
        match &self.spec {
            InstrumentSpec::FxSpot(_) | InstrumentSpec::Option(_) => return Err(unsupported()),
            InstrumentSpec::DatedFuture { last_trade_ns, .. } if at_ns > *last_trade_ns => {
                return Err(invalid("future is past last trade"));
            }
            _ => {}
        }
        check_positive_multiple(price, self.tick)?;
        check_positive_multiple(quantity, self.quantity_step)
    }
}

fn validate_expiry(last_trade: i64, expiry: i64) -> Result<()> {
    if last_trade > expiry {
        return Err(invalid("last trade is after expiry"));
    }
    Ok(())
}

fn positive(value: Decimal) -> Result<()> {
    if value.scale > MAX_SCALE || value.coefficient <= 0 {
        return Err(invalid("expected a positive exact decimal"));
    }
    Ok(())
}

fn is_multiple(value: Decimal, step: Decimal) -> bool {
    let common = value.scale.max(step.scale);
    let aligned = |v: Decimal| i128::from(v.coefficient) * 10_i128.pow(u32::from(common - v.scale));
    aligned(value) % aligned(step) == 0
}

fn check_positive_multiple(value: Decimal, step: Decimal) -> Result<()> {
    positive(value)?;
    if !is_multiple(value, step) {
        return Err(invalid("value is off the configured step"));
    }
    Ok(())
}

fn error(code: ErrorCode, message: &str) -> Error {
    make_error(code, ErrorDomain::Instrument, message, false, "")
}

fn invalid(message: &str) -> Error {
    error(ErrorCode::InvalidArgument, message)
}

fn unsupported() -> Error {
    error(
        ErrorCode::Unsupported,
        "operation unavailable for this instrument",
    )
}
