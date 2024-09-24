use cipher_accounting::{
    AccountKind, Ledger, LedgerAccount, Transaction, TransactionKind, TransferPurpose,
};
use cipher_core::{AccountId, AssetId, ErrorCode, StrongId};
use cipher_numeric::Decimal;
use std::collections::HashMap;

fn id<Tag>(n: u32) -> StrongId<Tag> {
    StrongId::parse(&format!("00000000-0000-0000-0000-{n:012x}")).unwrap()
}

fn d(s: &str) -> Decimal {
    Decimal::parse(s).unwrap()
}
fn account(n: u32, kind: AccountKind) -> LedgerAccount {
    LedgerAccount::new(id(n), kind)
}
fn tx(n: u32, kind: TransactionKind) -> Transaction {
    Transaction::new(id(n), i64::from(n), i64::from(n), kind)
}
fn deposit(n: u32, owner: u32, asset: AssetId, amount: &str) -> Transaction {
    tx(
        n,
        TransactionKind::Transfer {
            from: account(99, AccountKind::External),
            to: account(owner, AccountKind::Available),
            asset,
            amount: d(amount),
            purpose: TransferPurpose::Deposit,
        },
    )
}
fn reverse(n: u32, original: u32) -> Transaction {
    tx(
        n,
        TransactionKind::Reverse {
            original: id(original),
        },
    )
}

#[test]
fn reservations_cannot_spend_each_other_and_reversals_restore_ownership() {
    let owner: AccountId = id(1);
    let mut ledger = Ledger::default();
    let asset = id(10);
    ledger.post(deposit(1, 1, asset, "100")).unwrap();
    let reserve = |n, r, amount: &str| {
        tx(
            n,
            TransactionKind::Reserve {
                reservation: id(r),
                owner,
                asset,
                amount: d(amount),
            },
        )
    };
    let release = |n, r, owner| {
        tx(
            n,
            TransactionKind::Release {
                reservation: id(r),
                owner,
            },
        )
    };
    let capture = |n, amount: &str| {
        tx(
            n,
            TransactionKind::Capture {
                reservation: id(2),
                owner,
                to: account(2, AccountKind::Settled),
                amount: d(amount),
            },
        )
    };
    ledger.post(reserve(2, 2, "30")).unwrap();
    assert!(ledger.post(reserve(3, 3, "71")).is_err());
    ledger.post(reserve(3, 3, "70")).unwrap();
    assert!(ledger.post(release(4, 2, id(2))).is_err());
    assert!(ledger.post(capture(4, "31")).is_err());
    assert_eq!(ledger.post(capture(4, "10")).unwrap(), 4);
    assert_eq!(ledger.post(capture(4, "10")).unwrap(), 4);
    assert_eq!(
        ledger.post(capture(4, "11")).unwrap_err().code(),
        ErrorCode::DuplicateId
    );
    assert!(ledger.post(reverse(5, 2)).is_err());
    ledger.post(release(5, 2, owner)).unwrap();
    assert!(ledger.post(release(6, 2, owner)).is_err());
    assert_eq!(
        ledger.balance(account(1, AccountKind::Held), asset),
        d("70")
    );
    assert_eq!(
        ledger.balance(account(1, AccountKind::Available), asset),
        d("20")
    );
    let mut rebuilt = Ledger::replay(ledger.entries()).unwrap();
    for state in [&mut rebuilt, &mut ledger] {
        assert!(state.post(reverse(6, 4)).is_err());
        state.post(reverse(6, 5)).unwrap();
        state.post(reverse(7, 4)).unwrap();
        state.post(reverse(8, 2)).unwrap();
        state.post(reverse(9, 3)).unwrap();
        assert_eq!(
            state.balance(account(1, AccountKind::Available), asset),
            d("100")
        );
        assert!(state.reservation(id(2)).is_none());
        assert!(state.post(reverse(10, 3)).is_err());
    }
    assert_eq!(rebuilt.entries(), ledger.entries());
}

#[test]
fn two_asset_spot_is_atomic_and_replay_authenticates_postings() {
    let mut ledger = Ledger::default();
    let (base, quote) = (id(1), id(2));
    ledger.post(deposit(1, 1, quote, "119")).unwrap();
    ledger.post(deposit(2, 2, base, "1.25")).unwrap();
    let spot = tx(
        4,
        TransactionKind::Spot {
            buyer: id(1),
            seller: id(2),
            base,
            quantity: d("1.2"),
            quote,
            consideration: d("120"),
        },
    );
    assert!(ledger.post(spot.clone()).is_err());
    assert_eq!(
        ledger.balance(account(2, AccountKind::Available), base),
        d("1.25")
    );
    assert_eq!(ledger.entries().len(), 2);
    ledger.post(deposit(3, 1, quote, "1")).unwrap();
    ledger.post(spot).unwrap();
    assert_eq!(
        ledger.balance(account(2, AccountKind::Available), base),
        d("0.05")
    );
    assert_eq!(
        ledger.balance(account(1, AccountKind::Available), base),
        d("1.2")
    );
    assert_eq!(
        ledger.balance(account(1, AccountKind::Available), quote),
        d("0")
    );
    assert_eq!(
        ledger.balance(account(2, AccountKind::Available), quote),
        d("120")
    );
    let mut corrupted = ledger.entries().to_vec();
    corrupted[3].postings.swap(0, 1);
    assert!(Ledger::replay(&corrupted).is_err());
    let mut duplicate = ledger.entries().to_vec();
    duplicate.push(duplicate[0].clone());
    assert!(Ledger::replay(&duplicate).is_err());
    ledger.post(reverse(5, 4)).unwrap();
    assert_eq!(
        ledger.balance(account(2, AccountKind::Available), base),
        d("1.25")
    );
}

#[test]
fn fees_funding_interest_variation_margin_and_settlement_balance_per_asset() {
    use AccountKind::*;
    let asset = id(1);
    let mut ledger = Ledger::default();
    ledger.post(deposit(1, 1, asset, "100")).unwrap();
    for (n, from, to, amount, purpose) in [
        (2, Available, Fees, "0.035", TransferPurpose::Fee),
        (3, Fees, Available, "0.005", TransferPurpose::Rebate),
        (4, Funding, Available, "1.25", TransferPurpose::Funding),
        (5, Available, Interest, "0.22", TransferPurpose::Interest),
        (
            6,
            RealizedPnl,
            Available,
            "2",
            TransferPurpose::VariationMargin,
        ),
        (7, Available, Settled, "100", TransferPurpose::Settlement),
    ] {
        ledger
            .post(tx(
                n,
                TransactionKind::Transfer {
                    from: account(1, from),
                    to: account(1, to),
                    asset,
                    amount: d(amount),
                    purpose,
                },
            ))
            .unwrap();
    }
    assert_eq!(ledger.balance(account(1, Available), asset), d("3"));
    assert_eq!(ledger.balance(account(1, Settled), asset), d("100"));
    assert_eq!(ledger.balance(account(1, Fees), asset), d("0.03"));
    for entry in ledger.entries() {
        let mut totals = HashMap::new();
        for p in &entry.postings {
            let total = totals.entry(p.asset).or_insert(d("0"));
            *total = total.checked_add(p.amount).unwrap();
        }
        assert!(totals.values().all(|v| v.coefficient == 0));
    }
}

#[test]
fn exact_amount_validation_and_overflow_leave_prior_state_intact() {
    let mut ledger = Ledger::default();
    let asset = id(1);
    ledger
        .post(deposit(1, 1, asset, &i64::MAX.to_string()))
        .unwrap();
    assert!(ledger.post(deposit(2, 1, asset, "1")).is_err());
    let mut invalid = deposit(2, 1, asset, "1");
    if let TransactionKind::Transfer { ref mut amount, .. } = invalid.kind {
        amount.scale = 255;
    }
    assert!(ledger.post(invalid).is_err());
    assert_eq!(ledger.entries().len(), 1);
    assert_eq!(
        ledger
            .balance(account(1, AccountKind::Available), asset)
            .coefficient,
        i64::MAX
    );
}

#[test]
fn reservation_conservation_for_every_fractional_split() {
    for cents in 1..=99 {
        let asset = id(1);
        let mut ledger = Ledger::default();
        ledger.post(deposit(1, 1, asset, "1")).unwrap();
        ledger
            .post(tx(
                2,
                TransactionKind::Reserve {
                    reservation: id(1),
                    owner: id(1),
                    asset,
                    amount: Decimal::create(cents, 2).unwrap(),
                },
            ))
            .unwrap();
        let held = ledger.balance(account(1, AccountKind::Held), asset);
        let available = ledger.balance(account(1, AccountKind::Available), asset);
        assert_eq!(held.checked_add(available).unwrap().compare(d("1")), 0);
        let rebuilt = Ledger::replay(ledger.entries()).unwrap();
        assert_eq!(rebuilt.reservation(id(1)), ledger.reservation(id(1)));
        ledger.post(reverse(3, 2)).unwrap();
        assert_eq!(
            ledger.balance(account(1, AccountKind::Available), asset),
            d("1")
        );
    }
}

#[test]
fn recorded_time_is_monotonic_and_retries_and_backdated_corrections_still_work() {
    let mut ledger = Ledger::default();
    let first = deposit(1, 1, id(1), "1");
    ledger.post(first.clone()).unwrap();
    let mut next = deposit(2, 1, id(1), "1");
    next.recorded_ns = 0;
    assert!(ledger.post(next.clone()).is_err());
    next.recorded_ns = 5;
    next.effective_ns = -1;
    next.catalog_version = Some(7);
    next.model_version = Some(2);
    ledger.post(next.clone()).unwrap();
    next.model_version = Some(3);
    assert_eq!(
        ledger.post(next).unwrap_err().code(),
        ErrorCode::DuplicateId
    );
    assert_eq!(ledger.post(first).unwrap(), 1);
}

#[test]
fn partial_release_can_be_reversed_and_reservation_id_remains_permanent() {
    let mut ledger = Ledger::default();
    ledger.post(deposit(1, 1, id(1), "12")).unwrap();
    let reserve = TransactionKind::Reserve {
        reservation: id(1),
        owner: id(1),
        asset: id(1),
        amount: d("10"),
    };
    ledger.post(tx(2, reserve.clone())).unwrap();
    ledger
        .post(tx(
            3,
            TransactionKind::Capture {
                reservation: id(1),
                owner: id(1),
                to: account(1, AccountKind::Available),
                amount: d("4"),
            },
        ))
        .unwrap();
    assert_eq!(ledger.reservation(id(1)).unwrap().remaining, d("6"));
    assert_eq!(
        ledger.balance(account(1, AccountKind::Available), id(1)),
        d("6")
    );
    ledger.post(reverse(4, 3)).unwrap();
    ledger.post(reverse(5, 2)).unwrap();
    for state in [&mut Ledger::replay(ledger.entries()).unwrap(), &mut ledger] {
        assert_eq!(
            state.post(tx(6, reserve.clone())).unwrap_err().code(),
            ErrorCode::DuplicateId
        );
    }
}

#[test]
fn fee_and_fill_commit_and_reverse_together() {
    use cipher_accounting::SpotFee;
    let mut ledger = Ledger::default();
    let (base, quote) = (id(1), id(2));
    ledger.post(deposit(1, 1, quote, "100")).unwrap();
    ledger.post(deposit(2, 2, base, "1")).unwrap();
    let spot = tx(
        4,
        TransactionKind::SpotWithFee {
            buyer: id(1),
            seller: id(2),
            base,
            quantity: d("1"),
            quote,
            consideration: d("100"),
            fee: SpotFee {
                payer: id(1),
                recipient: account(99, AccountKind::Fees),
                asset: quote,
                amount: d("0.5"),
            },
        },
    );
    assert!(ledger.post(spot.clone()).is_err());
    assert_eq!(
        ledger.balance(account(2, AccountKind::Available), base),
        d("1")
    );
    assert_eq!(ledger.entries().len(), 2);
    ledger.post(deposit(3, 1, quote, "0.5")).unwrap();
    ledger.post(spot.clone()).unwrap();
    assert_eq!(ledger.entries()[3].postings.len(), 6);
    assert_eq!(
        ledger.balance(account(99, AccountKind::Fees), quote),
        d("0.5")
    );
    ledger.post(reverse(5, 4)).unwrap();
    assert_eq!(
        ledger.balance(account(1, AccountKind::Available), quote),
        d("100.5")
    );
    assert_eq!(
        ledger.balance(account(99, AccountKind::Fees), quote),
        d("0")
    );
    let mut rebate = spot;
    rebate.id = id(6);
    rebate.recorded_ns = 6;
    if let TransactionKind::SpotWithFee { ref mut fee, .. } = rebate.kind {
        fee.amount = d("-0.125");
    }
    ledger.post(rebate).unwrap();
    assert_eq!(
        ledger.balance(account(99, AccountKind::Fees), quote),
        d("-0.125")
    );
    assert_eq!(
        ledger.balance(account(1, AccountKind::Available), quote),
        d("0.625")
    );
}

#[test]
fn balance_narrows_after_removing_redundant_fractional_digits() {
    let mut ledger = Ledger::default();
    let asset = id(1);
    ledger
        .post(deposit(1, 1, asset, "922337203685477580"))
        .unwrap();
    ledger
        .post(deposit(2, 1, asset, "1.000000000000000000"))
        .unwrap();
    assert_eq!(
        ledger.balance(account(1, AccountKind::Available), asset),
        d("922337203685477581")
    );
    ledger
        .post(tx(
            3,
            TransactionKind::Reserve {
                reservation: id(1),
                owner: id(1),
                asset,
                amount: d("922337203685477581"),
            },
        ))
        .unwrap();
    ledger
        .post(tx(
            4,
            TransactionKind::Capture {
                reservation: id(1),
                owner: id(1),
                to: account(1, AccountKind::Available),
                amount: d("1.000000000000000000"),
            },
        ))
        .unwrap();
    assert_eq!(
        ledger.reservation(id(1)).unwrap().remaining,
        d("922337203685477580")
    );
    assert_eq!(
        ledger.balance(account(1, AccountKind::Held), asset),
        d("922337203685477580")
    );
}

#[test]
fn mislabeled_transfers_leave_balances_and_journal_unchanged() {
    use AccountKind::*;
    let asset = id(1);
    let mut ledger = Ledger::default();
    ledger.post(deposit(1, 1, asset, "100")).unwrap();
    let journal = ledger.entries().to_vec();
    for (purpose, from, to) in [
        (TransferPurpose::Withdrawal, External, Available),
        (TransferPurpose::Deposit, Available, External),
        (TransferPurpose::Fee, Fees, Available),
        (TransferPurpose::Rebate, Available, Fees),
        (TransferPurpose::Funding, Available, Fees),
        (TransferPurpose::Interest, Available, Funding),
        (TransferPurpose::RealizedPnl, External, Available),
        (TransferPurpose::VariationMargin, Interest, Available),
        (TransferPurpose::Collateral, Available, Settled),
        (TransferPurpose::Settlement, Fees, Available),
        (TransferPurpose::Settlement, Available, Held),
    ] {
        let kind = TransactionKind::Transfer {
            from: account(1, from),
            to: account(1, to),
            asset,
            amount: d("1"),
            purpose,
        };
        assert_eq!(
            ledger.post(tx(2, kind)).unwrap_err().code(),
            ErrorCode::InvalidArgument
        );
        assert_eq!(ledger.entries(), journal);
        assert_eq!(ledger.balance(account(1, Available), asset), d("100"));
    }
    let kind = TransactionKind::Transfer {
        from: account(1, Available),
        to: account(1, External),
        asset,
        amount: d("10"),
        purpose: TransferPurpose::Withdrawal,
    };
    ledger.post(tx(2, kind)).unwrap();
    assert_eq!(ledger.balance(account(1, Available), asset), d("90"));
}
