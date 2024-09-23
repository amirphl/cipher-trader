//! Point-in-time reporting conversions. Each leg settles at its receiving asset's scale.
use cipher_core::{AssetId, Error, ErrorCode, ErrorDomain, Result, make_error};
use cipher_numeric::{Decimal, MAX_SCALE, RoundingMode};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet};

#[derive(Clone, Debug)]
pub struct Quote {
    /// Immutable observation identity within its catalog version.
    pub id: u64,
    pub base: AssetId,
    pub counter: AssetId,
    pub bid: Decimal,
    pub ask: Decimal,
    pub mid: Decimal,
    pub source: String,
    pub observed_ns: i64,
    pub recorded_ns: i64,
    pub max_age_ns: i64,
    pub catalog_version: u64,
    pub fallback: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValuationPolicy {
    Executable,
    Mid,
}

#[derive(Debug)]
pub struct Conversion {
    pub amount: Decimal,
    pub quote_ids: Vec<u64>,
    pub catalog_version: u64,
    pub as_of_ns: i64,
}

pub struct FxGraph {
    catalog_version: u64,
    as_of_ns: i64,
    scales: HashMap<AssetId, u8>,
    quotes: BTreeMap<u64, Quote>,
    edges: HashMap<AssetId, Vec<u64>>,
}

fn invalid(message: &str) -> Error {
    make_error(
        ErrorCode::InvalidArgument,
        ErrorDomain::Accounting,
        message,
        false,
        "",
    )
}

impl FxGraph {
    pub fn snapshot(
        catalog_version: u64,
        as_of_ns: i64,
        assets: impl IntoIterator<Item = (AssetId, u8)>,
        quotes: impl IntoIterator<Item = Quote>,
    ) -> Result<Self> {
        let mut scales = HashMap::new();
        for (asset, scale) in assets {
            if asset.is_nil() || scale > MAX_SCALE || scales.insert(asset, scale).is_some() {
                return Err(invalid("invalid or duplicate asset precision"));
            }
        }
        if catalog_version == 0 {
            return Err(invalid("missing catalog version"));
        }
        let mut latest = HashMap::new();
        let mut ids = HashSet::new();
        for q in quotes {
            if q.catalog_version != catalog_version || q.recorded_ns > as_of_ns {
                continue;
            }
            if q.id == 0
                || !ids.insert(q.id)
                || q.base == q.counter
                || !scales.contains_key(&q.base)
                || !scales.contains_key(&q.counter)
                || q.source.trim().is_empty()
                || q.max_age_ns < 0
                || q.observed_ns > q.recorded_ns
                || [q.bid, q.mid, q.ask]
                    .iter()
                    .any(|d| d.scale > MAX_SCALE || d.coefficient <= 0)
                || q.bid.compare(q.mid) > 0
                || q.mid.compare(q.ask) > 0
            {
                return Err(invalid("invalid FX observation"));
            }
            // A stale replacement must never resurrect the prior quote.
            let key = (q.base, q.counter, q.source.clone());
            let recency = |q: &Quote| (q.observed_ns, q.recorded_ns, q.id);
            let entry = latest.entry(key).or_insert_with(|| q.clone());
            if recency(&q) > recency(entry) {
                *entry = q;
            }
        }
        let mut admitted = BTreeMap::new();
        let mut edges = HashMap::<_, Vec<_>>::new();
        for q in latest.into_values() {
            if i128::from(as_of_ns) - i128::from(q.observed_ns) <= i128::from(q.max_age_ns) {
                edges.entry(q.base).or_default().push(q.id);
                edges.entry(q.counter).or_default().push(q.id);
                admitted.insert(q.id, q);
            }
        }
        Ok(Self {
            catalog_version,
            as_of_ns,
            scales,
            quotes: admitted,
            edges,
        })
    }

    /// Prefer fewer fallback observations, then fewer legs, then lexicographic quote IDs.
    fn path(&self, from: AssetId, to: AssetId) -> Result<Vec<u64>> {
        let mut queue = BinaryHeap::from([Reverse((0usize, 0usize, Vec::<u64>::new(), from))]);
        let mut visited = HashSet::new();
        while let Some(Reverse((fallbacks, hops, path, current))) = queue.pop() {
            if current == to {
                return Ok(path);
            }
            if !visited.insert(current) {
                continue;
            }
            for id in self.edges.get(&current).into_iter().flatten() {
                let q = &self.quotes[id];
                let next = if q.base == current { q.counter } else { q.base };
                if !visited.contains(&next) {
                    let mut extended = path.clone();
                    extended.push(*id);
                    queue.push(Reverse((
                        fallbacks + usize::from(q.fallback),
                        hops + 1,
                        extended,
                        next,
                    )));
                }
            }
        }
        Err(make_error(
            ErrorCode::NotFound,
            ErrorDomain::Accounting,
            "no admissible FX path",
            false,
            "",
        ))
    }

    pub fn convert(
        &self,
        from: AssetId,
        to: AssetId,
        amount: Decimal,
        policy: ValuationPolicy,
        rounding: RoundingMode,
    ) -> Result<Conversion> {
        if !self.scales.contains_key(&from)
            || !self.scales.contains_key(&to)
            || amount.scale > MAX_SCALE
        {
            return Err(invalid("invalid conversion asset or amount scale"));
        }
        let quote_ids = self.path(from, to)?;
        let mut value = amount;
        let mut current = from;
        for id in &quote_ids {
            let q = &self.quotes[id];
            let forward = current == q.base;
            let rate = match policy {
                ValuationPolicy::Mid => q.mid,
                ValuationPolicy::Executable if forward == (amount.coefficient >= 0) => q.bid,
                ValuationPolicy::Executable => q.ask,
            };
            current = if forward { q.counter } else { q.base };
            let scale = self.scales[&current];
            value = if forward {
                value.multiply_to(rate, scale, rounding)?
            } else {
                value.checked_divide(rate, scale, rounding)?
            };
        }
        Ok(Conversion {
            amount: value.rescale(self.scales[&to], rounding)?,
            quote_ids,
            catalog_version: self.catalog_version,
            as_of_ns: self.as_of_ns,
        })
    }

    pub fn quote(&self, id: u64) -> Option<&Quote> {
        self.quotes.get(&id)
    }
}
