use cipher_accounting::fx::{FxGraph, Quote, ValuationPolicy};
use cipher_core::AssetId;
use cipher_numeric::{Decimal, RoundingMode};

fn asset(n: u8) -> AssetId {
    AssetId::parse(&format!("00000000-0000-0000-0000-{n:012x}")).unwrap()
}
fn d(s: &str) -> Decimal {
    Decimal::parse(s).unwrap()
}
fn quote(id: u64, base: u8, counter: u8) -> Quote {
    Quote {
        id,
        base: asset(base),
        counter: asset(counter),
        bid: d("2"),
        ask: d("4"),
        mid: d("3"),
        source: format!("fixture-{id}"),
        observed_ns: 10,
        recorded_ns: 11,
        max_age_ns: 5,
        catalog_version: 1,
        fallback: false,
    }
}
fn graph(q: Vec<Quote>, now: i64) -> FxGraph {
    FxGraph::snapshot(1, now, [(asset(1), 2), (asset(2), 2), (asset(3), 2)], q).unwrap()
}

#[test]
fn conversion_preserves_spread_direction_for_assets_and_liabilities() {
    let g = graph(vec![quote(1, 1, 2)], 15);
    for (from, to, input, output) in [
        (1, 2, "1", "2.00"),
        (1, 2, "-1", "-4.00"),
        (2, 1, "1", "0.25"),
        (2, 1, "-1", "-0.50"),
    ] {
        assert_eq!(
            g.convert(
                asset(from),
                asset(to),
                d(input),
                ValuationPolicy::Executable,
                RoundingMode::HalfEven
            )
            .unwrap()
            .amount,
            d(output)
        );
    }
    assert_eq!(
        g.convert(
            asset(1),
            asset(2),
            d("1"),
            ValuationPolicy::Mid,
            RoundingMode::HalfEven
        )
        .unwrap()
        .amount,
        d("3.00")
    );
    for time in [10, 16] {
        assert!(
            graph(vec![quote(1, 1, 2)], time)
                .convert(
                    asset(1),
                    asset(2),
                    d("1"),
                    ValuationPolicy::Mid,
                    RoundingMode::HalfEven
                )
                .is_err()
        );
    }
}

#[test]
fn fresh_primary_path_wins_before_hop_count_then_stable_ids_break_ties() {
    let mut fallback = quote(1, 1, 3);
    fallback.fallback = true;
    let quotes = vec![fallback, quote(4, 1, 2), quote(2, 1, 2), quote(3, 2, 3)];
    for q in [quotes.clone(), quotes.into_iter().rev().collect()] {
        let g = graph(q, 12);
        let value = g
            .convert(
                asset(1),
                asset(3),
                d("2.00"),
                ValuationPolicy::Executable,
                RoundingMode::Floor,
            )
            .unwrap();
        assert_eq!(value.quote_ids, vec![2, 3]);
        assert_eq!(value.amount, d("8.00"));
    }
}

#[test]
fn old_quote_expires_on_replacement_and_future_correction_is_invisible() {
    let first = quote(1, 1, 2);
    let mut second = first.clone();
    second.id = 2;
    second.observed_ns = 11;
    second.recorded_ns = 12;
    second.max_age_ns = 1;
    let rate = |now| {
        graph(vec![second.clone(), first.clone()], now).convert(
            asset(1),
            asset(2),
            d("1"),
            ValuationPolicy::Mid,
            RoundingMode::HalfEven,
        )
    };
    assert_eq!(rate(11).unwrap().quote_ids, [1]);
    assert_eq!(rate(12).unwrap().quote_ids, [2]);
    assert!(rate(13).is_err());
}
