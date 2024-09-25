use cipher_core::{AssetId, ErrorCode, InstrumentId};
use cipher_instruments::*;
use cipher_numeric::Decimal;
use cipher_time::{NormalizedTime, TimeQuality, TimeUnit};

fn d(s: &str) -> Decimal {
    Decimal::parse(s).unwrap()
}
fn asset(n: u8) -> AssetId {
    AssetId::parse(&format!("00000000-0000-0000-0000-{n:012x}")).unwrap()
}
fn instrument_id(n: u8) -> InstrumentId {
    InstrumentId::parse(&asset(n).to_string()).unwrap()
}
fn spot() -> Instrument {
    Instrument {
        id: instrument_id(3),
        base: asset(1),
        quote: asset(2),
        tick: d("0.01"),
        quantity_step: d("0.1"),
        spec: InstrumentSpec::Spot,
    }
}
fn derivative(form: ContractForm, future: bool) -> Instrument {
    let mut i = spot();
    let contract = Contract {
        form,
        multiplier: d("100"),
        settlement: match form {
            ContractForm::Linear => i.quote,
            ContractForm::Inverse => i.base,
        },
    };
    i.spec = if future {
        InstrumentSpec::DatedFuture {
            contract,
            last_trade_ns: 20,
            expiry_ns: 25,
        }
    } else {
        InstrumentSpec::Perpetual {
            contract,
            funding_interval_ns: 100,
        }
    };
    i
}

#[test]
fn spot_transfers_have_opposite_signs_and_honor_both_grids() {
    let i = spot();
    for (q, payment) in [("2.0", "-20.100"), ("-2.0", "20.100")] {
        assert_eq!(
            i.spot_fill(d(q), d("10.05")).unwrap(),
            [
                AssetAmount {
                    asset: i.base,
                    amount: d(q)
                },
                AssetAmount {
                    asset: i.quote,
                    amount: d(payment)
                }
            ]
        );
    }
    assert!(i.spot_fill(d("0.11"), d("10")).is_err());
    assert!(i.spot_fill(d("0.1"), d("10.001")).is_err());
    assert!(i.spot_fill(d("0"), d("1")).is_err());
    assert!(i.supports(Capability::SpotDelivery));
    assert!(!i.supports(Capability::PeriodicFunding));
}

#[test]
fn derivative_pnl_respects_contract_form_side_and_settlement_asset() {
    for future in [false, true] {
        let linear = derivative(ContractForm::Linear, future);
        let inverse = derivative(ContractForm::Inverse, future);
        for (qty, quote, base) in [("2", "40000.00", "0.2500"), ("-2", "-40000.00", "-0.2500")] {
            assert_eq!(
                linear.settle(d(qty), d("400"), d("600"), 2).unwrap(),
                AssetAmount {
                    asset: linear.quote,
                    amount: d(quote)
                }
            );
            assert_eq!(
                inverse.settle(d(qty), d("400"), d("800"), 4).unwrap(),
                AssetAmount {
                    asset: inverse.base,
                    amount: d(base)
                }
            );
        }
        assert_eq!(
            inverse
                .settle(d("1"), d("1"), d("3"), 8)
                .unwrap_err()
                .code(),
            ErrorCode::InvalidScale
        );
        assert!(inverse.settle(d("1"), d("0"), d("10"), 8).is_err());
        assert_eq!(inverse.supports(Capability::PeriodicFunding), !future);
        assert_eq!(linear.supports(Capability::ExpirySettlement), future);
    }
}

#[test]
fn exact_reduction_handles_high_scale_and_out_of_range_results() {
    let inverse = derivative(ContractForm::Inverse, false);
    assert_eq!(
        inverse
            .settle(
                d("1.000000000000000000"),
                d("1.000000000000000000"),
                d("2.000000000000000000"),
                2
            )
            .unwrap()
            .amount,
        d("50.00")
    );
    assert_eq!(
        inverse
            .settle(d("1"), d("3"), d("3"), 18)
            .unwrap()
            .amount
            .coefficient,
        0
    );
    let linear = derivative(ContractForm::Linear, false);
    assert_eq!(
        linear
            .settle(d("9223372036854775807"), d("1"), d("2"), 0)
            .unwrap_err()
            .code(),
        ErrorCode::Overflow
    );
}

#[test]
fn bad_contracts_and_expired_orders_fail_before_execution() {
    let mut i = derivative(ContractForm::Inverse, true);
    let at = |ns| NormalizedTime::new(ns, TimeUnit::Nanoseconds, TimeQuality::Exact);
    assert!(i.validate_order(d("8"), d("1"), at(20)).is_ok());
    assert!(i.validate_order(d("8"), d("1"), at(21)).is_err());
    if let InstrumentSpec::DatedFuture { contract, .. } = &mut i.spec {
        contract.settlement = i.quote;
    }
    assert!(i.validate().is_err());
    let mut bad = spot();
    bad.tick.scale = 255;
    assert!(bad.validate().is_err());
    let mut perp = derivative(ContractForm::Linear, false);
    if let InstrumentSpec::Perpetual {
        funding_interval_ns,
        ..
    } = &mut perp.spec
    {
        *funding_interval_ns = 0;
    }
    assert!(perp.validate().is_err());
}

#[test]
fn dormant_specs_validate_terms_and_reject_execution() {
    let mut i = spot();
    i.spec = InstrumentSpec::FxSpot(FxSpotSpec {
        pip: d("0.1"),
        lot: d("1000"),
        settlement_business_days: 2,
        calendar: "joint-calendar".into(),
        rollover_minute: 17 * 60,
    });
    assert!(i.validate().is_ok());
    assert_eq!(
        i.spot_fill(d("1"), d("1")).unwrap_err().code(),
        ErrorCode::Unsupported
    );
    if let InstrumentSpec::FxSpot(fx) = &mut i.spec {
        fx.pip = d("0.001");
    }
    assert!(i.validate().is_err());
    i.spec = InstrumentSpec::Option(OptionSpec {
        underlying: instrument_id(4),
        strike: d("100"),
        right: OptionRight::Put,
        exercise: ExerciseStyle::American,
        last_trade_ns: 20,
        expiry_ns: 20,
        multiplier: d("100"),
        delivery: Delivery::Physical,
        settlement: i.base,
    });
    assert!(i.validate().is_ok());
    assert_eq!(
        i.settle(d("1"), d("1"), d("2"), 2).unwrap_err().code(),
        ErrorCode::Unsupported
    );
    if let InstrumentSpec::Option(option) = &mut i.spec {
        option.expiry_ns = 19;
    }
    assert!(i.validate().is_err());
}

#[test]
fn assets_preserve_network_identity_and_validate_precision() {
    let mut a = Asset {
        id: asset(1),
        kind: AssetKind::Token {
            network: "net1".into(),
            contract: "123".into(),
        },
        accounting_scale: 18,
    };
    assert!(a.validate().is_ok());
    a.accounting_scale = 19;
    assert!(a.validate().is_err());
    a.accounting_scale = 6;
    if let AssetKind::Token { network, .. } = &mut a.kind {
        network.clear();
    }
    assert!(a.validate().is_err());
}

#[test]
fn spot_payment_reduces_trailing_zeroes_only_if_needed_for_exact_representation() {
    let i = spot();
    assert_eq!(
        i.spot_fill(d("1.000000000000000000"), d("1.00")).unwrap()[1].amount,
        d("-1.000000000000000000")
    );
    assert_eq!(
        i.spot_fill(d("922337203685477580.0"), d("10")).unwrap()[1].amount,
        d("-9223372036854775800")
    );
}

#[test]
fn version_one_descriptor_lists_the_supported_and_dormant_specifications() {
    let schema: serde_json::Value =
        serde_json::from_str(include_str!("../../../schemas/domain/v1/instrument.json")).unwrap();
    assert_eq!(schema["id"], "cipher.instrument");
    assert_eq!(schema["version"], 1);
    let variants = schema["types"]["instrument_spec"].as_object().unwrap();
    for variant in ["Spot", "Perpetual", "DatedFuture", "FxSpot", "Option"] {
        assert!(variants.contains_key(variant));
    }
}
