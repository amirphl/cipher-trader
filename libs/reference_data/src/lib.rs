//! Immutable reference-data snapshots. All instants are signed UTC Unix nanoseconds.
#![forbid(unsafe_code)]

use cipher_core::{
    AssetId, Error, ErrorCode, ErrorDomain, InstrumentId, Result, VenueId, make_error,
};
use cipher_instruments::{Asset, Instrument, InstrumentSpec};
use cipher_numeric::{Decimal, MAX_SCALE};
use std::collections::{BTreeMap, HashMap};
use std::ops::Bound::{Excluded, Unbounded};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum CurveKind {
    Borrow,
    RiskFree,
    Funding,
    Discount,
    Forward,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DayCount {
    Actual360,
    Actual365Fixed,
    Thirty360,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RateQuality {
    Observed,
    Estimated,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RateNode {
    pub tenor_days: u32,
    pub rate: Decimal,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Session {
    pub open_ns: i64,
    pub close_ns: i64,
}

/// Rate and haircut values are decimal fractions. Fee rates can represent rebates.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Fact {
    Asset(Asset),
    Instrument(Instrument),
    Symbol {
        venue: VenueId,
        provider: String,
        symbol: String,
        instrument: InstrumentId,
    },
    Calendar {
        venue: VenueId,
        timezone: String,
        tzdb_version: String,
        sessions: Vec<Session>,
    },
    Fees {
        instrument: InstrumentId,
        tier: String,
        maker: Decimal,
        taker: Decimal,
    },
    Margin {
        instrument: InstrumentId,
        initial: Decimal,
        maintenance: Decimal,
    },
    Collateral {
        venue: VenueId,
        asset: AssetId,
        haircut: Decimal,
    },
    RateCurve {
        asset: AssetId,
        kind: CurveKind,
        day_count: DayCount,
        interpolation: String,
        quality: RateQuality,
        nodes: Vec<RateNode>,
    },
}

/// Keys preserve the original case and punctuation of provider symbols.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum FactKey {
    Asset(AssetId),
    Instrument(InstrumentId),
    Symbol(VenueId, String, String),
    Calendar(VenueId),
    Fees(InstrumentId, String),
    Margin(InstrumentId),
    Collateral(VenueId, AssetId),
    RateCurve(AssetId, CurveKind),
}

fn text(value: &str) -> bool {
    !value.trim().is_empty()
}
fn valid_decimal(value: Decimal) -> bool {
    value.scale <= MAX_SCALE
}
fn unit_fraction(value: Decimal) -> bool {
    valid_decimal(value) && (0..=10_i64.pow(u32::from(value.scale))).contains(&value.coefficient)
}
fn less_or_equal(left: Decimal, right: Decimal) -> bool {
    i128::from(left.coefficient) * 10_i128.pow(u32::from(right.scale))
        <= i128::from(right.coefficient) * 10_i128.pow(u32::from(left.scale))
}
fn error(code: ErrorCode, message: &str) -> Error {
    make_error(code, ErrorDomain::ReferenceData, message, false, "")
}
fn missing() -> Error {
    error(
        ErrorCode::NotFound,
        "reference fact unavailable at the requested instants",
    )
}

impl Fact {
    fn validated_key(&self) -> Result<FactKey> {
        let key = match self {
            Self::Asset(asset) => {
                asset.validate().map_err(|e| error(e.code(), e.message()))?;
                FactKey::Asset(asset.id)
            }
            Self::Instrument(instrument) => {
                instrument
                    .validate()
                    .map_err(|e| error(e.code(), e.message()))?;
                FactKey::Instrument(instrument.id)
            }
            Self::Symbol {
                venue,
                provider,
                symbol,
                instrument,
            } if !venue.is_nil() && !instrument.is_nil() && text(provider) && text(symbol) => {
                FactKey::Symbol(*venue, provider.clone(), symbol.clone())
            }
            Self::Calendar {
                venue,
                timezone,
                tzdb_version,
                sessions,
            } if !venue.is_nil()
                && text(timezone)
                && text(tzdb_version)
                && sessions.iter().all(|s| s.open_ns < s.close_ns)
                && sessions.windows(2).all(|s| s[0].close_ns <= s[1].open_ns) =>
            {
                FactKey::Calendar(*venue)
            }
            Self::Fees {
                instrument,
                tier,
                maker,
                taker,
            } if !instrument.is_nil()
                && text(tier)
                && valid_decimal(*maker)
                && valid_decimal(*taker) =>
            {
                FactKey::Fees(*instrument, tier.clone())
            }
            Self::Margin {
                instrument,
                initial,
                maintenance,
            } if !instrument.is_nil()
                && unit_fraction(*initial)
                && unit_fraction(*maintenance)
                && less_or_equal(*maintenance, *initial) =>
            {
                FactKey::Margin(*instrument)
            }
            Self::Collateral {
                venue,
                asset,
                haircut,
            } if !venue.is_nil() && !asset.is_nil() && unit_fraction(*haircut) => {
                FactKey::Collateral(*venue, *asset)
            }
            Self::RateCurve {
                asset,
                kind,
                interpolation,
                nodes,
                ..
            } if !asset.is_nil()
                && text(interpolation)
                && !nodes.is_empty()
                && nodes.iter().all(|n| valid_decimal(n.rate))
                && nodes.windows(2).all(|n| n[0].tenor_days < n[1].tenor_days) =>
            {
                FactKey::RateCurve(*asset, *kind)
            }
            _ => {
                return Err(error(
                    ErrorCode::InvalidArgument,
                    "invalid reference fact key or parameters",
                ));
            }
        };
        Ok(key)
    }
}

/// An interval is valid from its start inclusive to its optional end exclusive.
/// A correction explicitly identifies its immediately preceding revision by recorded time.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Record {
    pub valid_from_ns: i64,
    pub valid_until_ns: Option<i64>,
    pub recorded_at_ns: i64,
    pub corrects_recorded_at_ns: Option<i64>,
    pub source: String,
    pub fact: Fact,
}

// Permanent identity includes the traded pair and the contract series. Lot
// sizes, multipliers, funding intervals, and last-trade times are dated terms.
fn same_product(a: &Instrument, b: &Instrument) -> bool {
    if a.base != b.base || a.quote != b.quote {
        return false;
    }
    use InstrumentSpec::*;
    match (&a.spec, &b.spec) {
        (Spot, Spot) | (FxSpot(_), FxSpot(_)) => true,
        (Perpetual { contract: a, .. }, Perpetual { contract: b, .. }) => {
            a.form == b.form && a.settlement == b.settlement
        }
        (
            DatedFuture {
                contract: a,
                expiry_ns: x,
                ..
            },
            DatedFuture {
                contract: b,
                expiry_ns: y,
                ..
            },
        ) => a.form == b.form && a.settlement == b.settlement && x == y,
        (Option(a), Option(b)) => {
            a.underlying == b.underlying
                && a.right == b.right
                && a.expiry_ns == b.expiry_ns
                && a.exercise == b.exercise
                && a.delivery == b.delivery
                && a.settlement == b.settlement
                && less_or_equal(a.strike, b.strike)
                && less_or_equal(b.strike, a.strike)
        }
        _ => false,
    }
}

fn validate_identity(prior: &Fact, current: &Fact) -> Result<()> {
    let consistent = match (prior, current) {
        (Fact::Asset(a), Fact::Asset(b)) => a.kind == b.kind,
        (Fact::Instrument(a), Fact::Instrument(b)) => same_product(a, b),
        _ => true,
    };
    if consistent {
        Ok(())
    } else {
        Err(error(
            ErrorCode::InvalidArgument,
            "permanent ID reused for a different asset or instrument",
        ))
    }
}

// Replay announcements in publication order. At a shared publication time the
// earlier interval closes before a subsequent interval starts.
fn validate_history(rows: &mut [Record]) -> Result<()> {
    rows.sort_by_key(|r| (r.recorded_at_ns, r.valid_from_ns));
    for pair in rows.windows(2) {
        validate_identity(&pair[0].fact, &pair[1].fact)?;
    }
    let mut active: BTreeMap<i64, &Record> = BTreeMap::new();
    for row in rows.iter() {
        let start = row.valid_from_ns;
        let predecessor = active.get(&start).map(|p| p.recorded_at_ns);
        if predecessor != row.corrects_recorded_at_ns || predecessor == Some(row.recorded_at_ns) {
            return Err(error(
                ErrorCode::InvalidArgument,
                "ambiguous or missing revision predecessor",
            ));
        }
        let overlaps_prior = active
            .range(..start)
            .next_back()
            .is_some_and(|(_, p)| p.valid_until_ns.is_none_or(|end| end > start));
        let overlaps_next = active
            .range((Excluded(start), Unbounded))
            .next()
            .is_some_and(|(&next, _)| row.valid_until_ns.is_none_or(|end| end > next));
        if overlaps_prior || overlaps_next {
            return Err(error(
                ErrorCode::InvalidArgument,
                "concurrent effective intervals overlap",
            ));
        }
        active.insert(start, row);
    }
    Ok(())
}

#[derive(Clone, Debug)]
pub struct Catalog {
    version: u64,
    history: HashMap<FactKey, Vec<Record>>,
}
impl Catalog {
    pub fn new(version: u64, records: Vec<Record>) -> Result<Self> {
        if version == 0 {
            return Err(error(
                ErrorCode::InvalidArgument,
                "catalog version must be positive",
            ));
        }
        let mut history: HashMap<_, Vec<Record>> = HashMap::new();
        for record in records {
            if record
                .valid_until_ns
                .is_some_and(|end| end <= record.valid_from_ns)
                || !text(&record.source)
            {
                return Err(error(
                    ErrorCode::InvalidArgument,
                    "invalid validity interval or missing provenance",
                ));
            }
            history
                .entry(record.fact.validated_key()?)
                .or_default()
                .push(record);
        }
        for rows in history.values_mut() {
            validate_history(rows)?;
            rows.sort_by_key(|r| (r.valid_from_ns, r.recorded_at_ns));
        }
        Ok(Self { version, history })
    }
    pub fn version(&self) -> u64 {
        self.version
    }
    pub fn as_of(&self, effective_ns: i64, known_at_ns: i64) -> CatalogView<'_> {
        CatalogView {
            catalog: self,
            effective_ns,
            known_at_ns,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct CatalogView<'a> {
    catalog: &'a Catalog,
    effective_ns: i64,
    known_at_ns: i64,
}

impl<'a> CatalogView<'a> {
    /// Returns the fact together with its provenance and validity interval.
    pub fn lookup(&self, key: &FactKey) -> Result<&'a Record> {
        let rows = self.catalog.history.get(key).ok_or_else(missing)?;
        let mut end = rows.partition_point(|r| r.valid_from_ns <= self.effective_ns);
        while end > 0 {
            let from = rows[end - 1].valid_from_ns;
            let start = rows[..end].partition_point(|r| r.valid_from_ns < from);
            let revisions = &rows[start..end];
            let visible = revisions.partition_point(|r| r.recorded_at_ns <= self.known_at_ns);
            if let Some(record) = revisions[..visible].last() {
                return if record
                    .valid_until_ns
                    .is_none_or(|until| self.effective_ns < until)
                {
                    Ok(record)
                } else {
                    Err(missing())
                };
            }
            end = start;
        }
        Err(missing())
    }
    pub fn instrument(&self, id: InstrumentId) -> Result<&'a Instrument> {
        let Fact::Instrument(terms) = &self.lookup(&FactKey::Instrument(id))?.fact else {
            unreachable!()
        };
        Ok(terms)
    }
    pub fn asset(&self, id: AssetId) -> Result<&'a Asset> {
        let Fact::Asset(terms) = &self.lookup(&FactKey::Asset(id))?.fact else {
            unreachable!()
        };
        Ok(terms)
    }
    pub fn resolve_symbol(
        &self,
        venue: VenueId,
        provider: &str,
        symbol: &str,
    ) -> Result<InstrumentId> {
        let Fact::Symbol { instrument, .. } = &self
            .lookup(&FactKey::Symbol(venue, provider.into(), symbol.into()))?
            .fact
        else {
            unreachable!()
        };
        Ok(*instrument)
    }
    pub fn fees(&self, instrument: InstrumentId, tier: &str) -> Result<(Decimal, Decimal)> {
        let Fact::Fees { maker, taker, .. } =
            &self.lookup(&FactKey::Fees(instrument, tier.into()))?.fact
        else {
            unreachable!()
        };
        Ok((*maker, *taker))
    }
    pub fn margin(&self, instrument: InstrumentId) -> Result<(Decimal, Decimal)> {
        let Fact::Margin {
            initial,
            maintenance,
            ..
        } = &self.lookup(&FactKey::Margin(instrument))?.fact
        else {
            unreachable!()
        };
        Ok((*initial, *maintenance))
    }
    pub fn haircut(&self, venue: VenueId, asset: AssetId) -> Result<Decimal> {
        let Fact::Collateral { haircut, .. } =
            &self.lookup(&FactKey::Collateral(venue, asset))?.fact
        else {
            unreachable!()
        };
        Ok(*haircut)
    }
    pub fn is_open(&self, venue: VenueId) -> Result<bool> {
        let Fact::Calendar { sessions, .. } = &self.lookup(&FactKey::Calendar(venue))?.fact else {
            unreachable!()
        };
        let end = sessions.partition_point(|s| s.open_ns <= self.effective_ns);
        Ok(sessions[..end]
            .last()
            .is_some_and(|s| self.effective_ns < s.close_ns))
    }
    /// Exact tenor observation. Pricing and interpolation policies belong to valuation.
    pub fn rate(&self, asset: AssetId, kind: CurveKind, tenor_days: u32) -> Result<Decimal> {
        let Fact::RateCurve { nodes, .. } = &self.lookup(&FactKey::RateCurve(asset, kind))?.fact
        else {
            unreachable!()
        };
        let index = nodes
            .binary_search_by_key(&tenor_days, |node| node.tenor_days)
            .map_err(|_| error(ErrorCode::NotFound, "rate tenor is unavailable"))?;
        Ok(nodes[index].rate)
    }
}
