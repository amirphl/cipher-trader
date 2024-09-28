use cipher_accounting::{
    AccountKind, FeeSide, Ledger, LedgerAccount, SpotExecution, Transaction, TransactionKind,
    TransferPurpose, book_spot,
};
use cipher_core::{AccountId, AssetId, InstrumentId, StrongId, VenueId};
use cipher_instruments::{Asset, AssetKind, Contract, ContractForm, Instrument, InstrumentSpec};
use cipher_numeric::{Decimal, RoundingMode};
use cipher_reference_data::{Catalog, Fact, Record};
use serde_json::Value;

fn id<Tag>(n: u32) -> StrongId<Tag> {
    StrongId::parse(&format!("00000000-0000-0000-0000-{n:012x}")).unwrap()
}
fn dec(s: &str) -> Decimal {
    Decimal::parse(s).unwrap()
}
fn field(record: &Value, key: &str) -> Decimal {
    dec(record[key].as_str().unwrap())
}
fn golden() -> Value {
    serde_json::from_str(include_str!("../fixtures/accounting/v1/golden.json")).unwrap()
}
fn instrument(spec: InstrumentSpec) -> Instrument {
    Instrument {
        id: id(1),
        base: id(2),
        quote: id(3),
        tick: dec("0.01"),
        quantity_step: dec("0.01"),
        spec,
    }
}
fn account(owner: u32, kind: AccountKind) -> LedgerAccount {
    LedgerAccount::new(id(owner), kind)
}
fn post(ledger: &mut Ledger, seq: u32, kind: TransactionKind) {
    ledger
        .post(Transaction::new(id(seq), seq.into(), seq.into(), kind))
        .unwrap();
}
fn transfer(
    ledger: &mut Ledger,
    seq: u32,
    from: LedgerAccount,
    to: LedgerAccount,
    asset: AssetId,
    amount: Decimal,
    purpose: TransferPurpose,
) {
    post(
        ledger,
        seq,
        TransactionKind::Transfer {
            from,
            to,
            asset,
            amount,
            purpose,
        },
    );
}

#[test]
fn historical_spot_fill_posts_catalog_fee_and_replays_both_assets() {
    let spot = instrument(InstrumentSpec::Spot);
    let g = &golden()["spot"];
    let venue: VenueId = id(4);
    let record = |fact| Record {
        valid_from_ns: 0,
        valid_until_ns: None,
        recorded_at_ns: 5,
        corrects_recorded_at_ns: None,
        source: "fixture".into(),
        fact,
    };
    let asset_terms = |id| {
        Fact::Asset(Asset {
            id,
            kind: AssetKind::FiatCurrency,
            accounting_scale: 2,
        })
    };
    let catalog = Catalog::new(
        1,
        vec![
            record(asset_terms(spot.base)),
            record(asset_terms(spot.quote)),
            record(Fact::Instrument(spot.clone())),
            record(Fact::Symbol {
                venue,
                provider: "venue".into(),
                symbol: "BASE/CASH".into(),
                instrument: spot.id,
            }),
            record(Fact::Fees {
                instrument: spot.id,
                tier: "standard".into(),
                maker: dec("0"),
                taker: field(g, "taker_fee"),
            }),
        ],
    )
    .unwrap();
    assert!(
        catalog
            .as_of(10, 4)
            .resolve_symbol(venue, "venue", "BASE/CASH")
            .is_err()
    );
    let view = catalog.as_of(10, 5);
    let listed: InstrumentId = view.resolve_symbol(venue, "venue", "BASE/CASH").unwrap();
    assert_eq!(listed, spot.id);
    let mut ledger = Ledger::default();
    let buyer: AccountId = id(5);
    let seller = id(6);
    let cash = account(5, AccountKind::Available);
    let stock = account(6, AccountKind::Available);
    let fees = account(7, AccountKind::Fees);
    let external = account(7, AccountKind::External);
    transfer(
        &mut ledger,
        1,
        external,
        cash,
        spot.quote,
        field(g, "buyer_cash"),
        TransferPurpose::Deposit,
    );
    transfer(
        &mut ledger,
        2,
        external,
        stock,
        spot.base,
        field(g, "seller_base"),
        TransferPurpose::Deposit,
    );
    let fill = SpotExecution {
        id: id(3),
        effective_ns: 10,
        recorded_ns: 11,
        venue,
        provider: "venue",
        symbol: "BASE/CASH",
        tier: "standard",
        buyer,
        seller,
        quantity: field(g, "quantity"),
        price: field(g, "price"),
        fee_side: FeeSide::BuyerTaker,
        fees_account: fees.owner,
        rounding: RoundingMode::HalfEven,
    };
    assert!(
        book_spot(
            &mut ledger,
            &catalog,
            &SpotExecution {
                effective_ns: 3,
                recorded_ns: 4,
                ..fill
            }
        )
        .is_err()
    );
    let seq = book_spot(&mut ledger, &catalog, &fill).unwrap();
    assert_eq!(book_spot(&mut ledger, &catalog, &fill).unwrap(), seq);
    assert_eq!(
        ledger.entries().last().unwrap().transaction.catalog_version,
        Some(catalog.version())
    );
    let postings = &ledger.entries().last().unwrap().postings;
    let expected_postings = g["fill_postings"].as_array().unwrap();
    assert_eq!(postings.len(), expected_postings.len());
    for (posting, expected) in postings.iter().zip(expected_postings) {
        let account = match expected[0].as_str().unwrap() {
            "seller" => stock,
            "buyer" => cash,
            "venue_fees" => fees,
            other => panic!("unexpected account {other}"),
        };
        let asset = match expected[1].as_str().unwrap() {
            "base" => spot.base,
            "quote" => spot.quote,
            other => panic!("unexpected asset {other}"),
        };
        assert_eq!((posting.account, posting.asset), (account, asset));
        assert_eq!(
            posting.amount.compare(dec(expected[2].as_str().unwrap())),
            0
        );
    }
    let replay = Ledger::replay(ledger.entries()).unwrap();
    for (account, asset, expected) in [
        (cash, spot.quote, field(g, "buyer_cash_after")),
        (stock, spot.quote, field(g, "seller_cash_after")),
        (stock, spot.base, field(g, "seller_base_after")),
        (fees, spot.quote, field(g, "venue_fees")),
        (cash, spot.base, field(g, "quantity")),
    ] {
        assert_eq!(ledger.balance(account, asset).compare(expected), 0);
        assert_eq!(
            ledger.balance(account, asset),
            replay.balance(account, asset)
        );
    }
}

#[test]
fn legacy_perpetual_and_inverse_expiry_post_in_their_native_currency() {
    let expected: Value = serde_json::from_str(include_str!(
        "../fixtures/legacy/test_on_close_position/v1/expected.json"
    ))
    .unwrap();
    let config: Value = serde_json::from_str(include_str!(
        "../fixtures/legacy/test_on_close_position/v1/config.json"
    ))
    .unwrap();
    let trade = &expected["closed_trades"][0];
    let linear = instrument(InstrumentSpec::Perpetual {
        contract: Contract {
            form: ContractForm::Linear,
            multiplier: dec("1"),
            settlement: id(3),
        },
        funding_interval_ns: 1,
    });
    let gain = linear
        .settle(
            field(trade, "qty"),
            field(trade, "entry_price"),
            field(trade, "exit_price"),
            2,
        )
        .unwrap();
    assert_eq!(gain.amount.compare(field(trade, "PNL")), 0);
    let wallet = account(5, AccountKind::Available);
    let external = account(7, AccountKind::External);
    let mut ledger = Ledger::default();
    transfer(
        &mut ledger,
        1,
        external,
        wallet,
        gain.asset,
        field(&config, "starting_balance"),
        TransferPurpose::Deposit,
    );
    transfer(
        &mut ledger,
        2,
        account(7, AccountKind::RealizedPnl),
        wallet,
        gain.asset,
        gain.amount,
        TransferPurpose::RealizedPnl,
    );
    assert_eq!(
        ledger
            .balance(wallet, gain.asset)
            .compare(field(&expected, "final_wallet_balance")),
        0
    );
    let g = &golden()["inverse_future"];
    let inverse = instrument(InstrumentSpec::DatedFuture {
        contract: Contract {
            form: ContractForm::Inverse,
            multiplier: dec("1"),
            settlement: id(2),
        },
        last_trade_ns: 10,
        expiry_ns: 12,
    });
    let payout = inverse
        .settle(
            field(g, "contracts"),
            field(g, "entry"),
            field(g, "expiry_price"),
            2,
        )
        .unwrap();
    assert_eq!(payout.asset, inverse.base);
    assert_eq!(payout.amount.compare(field(g, "base_settlement")), 0);
    transfer(
        &mut ledger,
        3,
        external,
        wallet,
        payout.asset,
        payout.amount,
        TransferPurpose::Settlement,
    );
    post(&mut ledger, 4, TransactionKind::Reverse { original: id(3) });
    let replay = Ledger::replay(ledger.entries()).unwrap();
    assert_eq!(replay.balance(wallet, payout.asset).coefficient, 0);
    assert_eq!(
        replay.balance(wallet, gain.asset),
        ledger.balance(wallet, gain.asset)
    );
}
