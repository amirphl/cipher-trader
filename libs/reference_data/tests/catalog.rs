use cipher_core::{AssetId, ErrorCode, InstrumentId, VenueId};
use cipher_numeric::Decimal;
use cipher_reference_data::*;

fn venue() -> VenueId {
    VenueId::parse("00000000-0000-0000-0000-000000000001").unwrap()
}
fn asset() -> AssetId {
    AssetId::parse("00000000-0000-0000-0000-000000000002").unwrap()
}
fn instrument(n: u8) -> InstrumentId {
    InstrumentId::parse(&format!("00000000-0000-0000-0000-{n:012x}")).unwrap()
}
fn d(s: &str) -> Decimal {
    Decimal::parse(s).unwrap()
}
fn record(fact: Fact, from: i64, until: Option<i64>, at: i64) -> Record {
    Record {
        valid_from_ns: from,
        valid_until_ns: until,
        recorded_at_ns: at,
        corrects_recorded_at_ns: None,
        source: "feed".into(),
        fact,
    }
}
fn alias(n: u8) -> Fact {
    Fact::Symbol {
        venue: venue(),
        provider: "feed".into(),
        symbol: "BTC/USD".into(),
        instrument: instrument(n),
    }
}
#[test]
fn aliases_have_half_open_validity_and_corrections_require_recorded_visibility() {
    let mut correction = record(alias(3), 10, Some(20), 30);
    correction.corrects_recorded_at_ns = Some(8);
    let catalog = Catalog::new(
        1,
        vec![
            correction,
            record(alias(2), 20, None, 17),
            record(alias(1), 10, Some(20), 8),
        ],
    )
    .unwrap();
    let resolve = |t, known| {
        catalog
            .as_of(t, known)
            .resolve_symbol(venue(), "feed", "BTC/USD")
    };
    assert_eq!(resolve(9, 99).unwrap_err().code(), ErrorCode::NotFound);
    assert_eq!(resolve(19, 7).unwrap_err().code(), ErrorCode::NotFound);
    assert_eq!(resolve(19, 29).unwrap(), instrument(1));
    assert_eq!(resolve(19, 30).unwrap(), instrument(3));
    assert_eq!(resolve(20, 30).unwrap(), instrument(2));
    assert!(
        catalog
            .as_of(19, 30)
            .resolve_symbol(venue(), "feed", "btc/usd")
            .is_err()
    );
}
#[test]
fn collisions_and_broken_correction_chains_are_rejected() {
    let first = record(alias(1), 0, Some(20), 0);
    for (from, predecessor) in [(0, None), (0, Some(1)), (2, Some(0)), (2, None)] {
        let mut bad = record(alias(2), from, Some(20), 2);
        bad.corrects_recorded_at_ns = predecessor;
        assert!(Catalog::new(1, vec![first.clone(), bad]).is_err());
    }
}
#[test]
fn schedules_curves_and_calendar_are_scoped_by_key_and_date() {
    let i = instrument(4);
    let facts = vec![
        Fact::Fees {
            instrument: i,
            tier: "retail".into(),
            maker: d("-0.01"),
            taker: d("0.02"),
        },
        Fact::Margin {
            instrument: i,
            initial: d("0.1"),
            maintenance: d("0.05"),
        },
        Fact::Collateral {
            venue: venue(),
            asset: asset(),
            haircut: d("0.25"),
        },
        Fact::Calendar {
            venue: venue(),
            timezone: "UTC".into(),
            tzdb_version: "2026a".into(),
            sessions: vec![Session {
                open_ns: 5,
                close_ns: 10,
            }],
        },
        Fact::RateCurve {
            asset: asset(),
            kind: CurveKind::Borrow,
            day_count: DayCount::Actual360,
            interpolation: "none".into(),
            quality: RateQuality::Observed,
            nodes: vec![RateNode {
                tenor_days: 7,
                rate: d("-0.002"),
            }],
        },
    ];
    let catalog = Catalog::new(
        1,
        facts.into_iter().map(|f| record(f, 0, None, 1)).collect(),
    )
    .unwrap();
    let view = catalog.as_of(5, 1);
    assert_eq!(view.fees(i, "retail").unwrap(), (d("-0.01"), d("0.02")));
    assert!(view.fees(i, "vip").is_err());
    assert_eq!(view.margin(i).unwrap(), (d("0.1"), d("0.05")));
    assert_eq!(view.haircut(venue(), asset()).unwrap(), d("0.25"));
    assert!(view.is_open(venue()).unwrap());
    assert!(!catalog.as_of(10, 1).is_open(venue()).unwrap());
    assert_eq!(
        view.rate(asset(), CurveKind::Borrow, 7).unwrap(),
        d("-0.002")
    );
    assert_eq!(
        view.rate(asset(), CurveKind::Borrow, 1).unwrap_err().code(),
        ErrorCode::NotFound
    );
    assert!(catalog.as_of(5, 0).fees(i, "retail").is_err());
}
#[test]
fn malformed_parameters_never_enter_a_snapshot() {
    for fact in [
        Fact::Margin {
            instrument: instrument(1),
            initial: d("0.1"),
            maintenance: d("0.11"),
        },
        Fact::Collateral {
            venue: venue(),
            asset: asset(),
            haircut: d("1.01"),
        },
        Fact::Calendar {
            venue: venue(),
            timezone: "UTC".into(),
            tzdb_version: "v1".into(),
            sessions: vec![Session {
                open_ns: 3,
                close_ns: 3,
            }],
        },
    ] {
        assert!(Catalog::new(1, vec![record(fact, 0, None, 0)]).is_err());
    }
}

#[test]
fn contract_and_asset_terms_are_pinned_to_the_requested_revision() {
    use cipher_instruments::{Asset, AssetKind, Instrument, InstrumentSpec};
    let terms = Instrument {
        id: instrument(3),
        base: asset(),
        quote: AssetId::parse("00000000-0000-0000-0000-000000000033").unwrap(),
        spec: InstrumentSpec::Spot,
        tick: d("1"),
        quantity_step: d("0.01"),
    };
    let asset_terms = Asset {
        id: asset(),
        kind: AssetKind::FiatCurrency,
        accounting_scale: 2,
    };
    let mut revision = record(
        Fact::Instrument(Instrument {
            tick: d("0.25"),
            ..terms.clone()
        }),
        0,
        None,
        20,
    );
    revision.corrects_recorded_at_ns = Some(0);
    let catalog = Catalog::new(
        1,
        vec![
            record(Fact::Asset(asset_terms.clone()), 0, None, 0),
            record(Fact::Instrument(terms.clone()), 0, None, 0),
            revision,
        ],
    )
    .unwrap();
    assert_eq!(catalog.as_of(10, 19).instrument(terms.id).unwrap(), &terms);
    assert_eq!(
        catalog.as_of(10, 20).instrument(terms.id).unwrap().tick,
        d("0.25")
    );
    assert_eq!(catalog.as_of(10, 20).asset(asset()).unwrap(), &asset_terms);
}

#[test]
fn closing_an_open_ended_listing_preserves_earlier_knowledge() {
    let listed = record(alias(1), 0, None, 1);
    let mut delisted = record(alias(1), 0, Some(12), 10);
    delisted.corrects_recorded_at_ns = Some(1);
    let relisted = record(alias(2), 15, None, 10);
    assert!(
        Catalog::new(
            1,
            vec![
                listed.clone(),
                delisted.clone(),
                record(alias(2), 15, None, 9)
            ]
        )
        .is_err()
    );
    let catalog = Catalog::new(2, vec![relisted, listed, delisted]).unwrap();
    let resolve = |time, known| {
        catalog
            .as_of(time, known)
            .resolve_symbol(venue(), "feed", "BTC/USD")
    };
    assert_eq!(resolve(16, 9).unwrap(), instrument(1));
    assert_eq!(resolve(12, 10).unwrap_err().code(), ErrorCode::NotFound);
    assert_eq!(resolve(15, 10).unwrap(), instrument(2));
}

#[test]
fn an_asset_id_cannot_be_reassigned_by_period_or_correction() {
    use cipher_instruments::{Asset, AssetKind};
    let token = |net: &str, address: &str| AssetKind::Token {
        network: net.into(),
        contract: address.into(),
    };
    let terms = |kind, accounting_scale| {
        Fact::Asset(Asset {
            id: asset(),
            kind,
            accounting_scale,
        })
    };
    let first = record(terms(token("main", "a"), 6), 0, Some(10), 0);
    for kind in [token("main", "b"), token("fork", "a"), AssetKind::Commodity] {
        let mut correction = record(terms(kind.clone(), 6), 0, Some(10), 1);
        correction.corrects_recorded_at_ns = Some(0);
        for changed in [correction, record(terms(kind, 6), 10, None, 10)] {
            assert!(Catalog::new(1, vec![first.clone(), changed]).is_err());
        }
    }
    assert!(
        Catalog::new(
            1,
            vec![first, record(terms(token("main", "a"), 8), 10, None, 10)]
        )
        .is_ok()
    );
}

#[test]
fn instrument_id_keeps_pair_product_and_maturity_across_schedule_changes() {
    use cipher_instruments::{Contract, ContractForm, Instrument, InstrumentSpec};
    let quote = AssetId::parse("00000000-0000-0000-0000-000000000033").unwrap();
    let future = |expiry, last_trade, multiplier| InstrumentSpec::DatedFuture {
        contract: Contract {
            form: ContractForm::Linear,
            settlement: quote,
            multiplier: d(multiplier),
        },
        last_trade_ns: last_trade,
        expiry_ns: expiry,
    };
    let old = Instrument {
        id: instrument(3),
        base: asset(),
        quote,
        spec: future(100, 90, "1"),
        tick: d("1"),
        quantity_step: d("1"),
    };
    let first = record(Fact::Instrument(old.clone()), 0, Some(10), 0);
    for changed in [
        Instrument {
            spec: InstrumentSpec::Spot,
            ..old.clone()
        },
        Instrument {
            spec: future(200, 190, "1"),
            ..old.clone()
        },
        Instrument {
            base: AssetId::parse("00000000-0000-0000-0000-000000000034").unwrap(),
            ..old.clone()
        },
    ] {
        assert!(
            Catalog::new(
                1,
                vec![
                    first.clone(),
                    record(Fact::Instrument(changed), 10, None, 10)
                ]
            )
            .is_err()
        );
    }
    assert!(
        Catalog::new(
            1,
            vec![
                first,
                record(
                    Fact::Instrument(Instrument {
                        spec: future(100, 95, "2"),
                        tick: d("0.5"),
                        ..old
                    }),
                    10,
                    None,
                    10
                )
            ]
        )
        .is_ok()
    );
}
