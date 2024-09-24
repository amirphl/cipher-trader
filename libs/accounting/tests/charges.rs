use cipher_accounting::{
    AccountKind, LedgerAccount, TransactionKind, TransferPurpose, rate_payment,
};
use cipher_core::StrongId;
use cipher_numeric::{Decimal, RoundingMode};
fn id<Tag>(n: u32) -> StrongId<Tag> {
    StrongId::parse(&format!("00000000-0000-0000-0000-{n:012x}")).unwrap()
}
fn d(value: &str) -> Decimal {
    Decimal::parse(value).unwrap()
}

#[test]
fn negative_funding_flips_payer_and_zero_accrual_omits_transfer() {
    let payer = LedgerAccount::new(id(1), AccountKind::Available);
    let receiver = LedgerAccount::new(id(2), AccountKind::Funding);
    let terms = cipher_accounting::ChargeTerms {
        rate: d("-0.0015"),
        asset: id(1),
        scale: 2,
        rounding: RoundingMode::HalfEven,
        purpose: TransferPurpose::Funding,
    };
    assert_eq!(
        rate_payment(payer, receiver, d("10"), terms).unwrap(),
        Some(TransactionKind::Transfer {
            from: receiver,
            to: payer,
            asset: id(1),
            amount: d("0.02"),
            purpose: TransferPurpose::Funding
        })
    );
    assert_eq!(rate_payment(payer, receiver, d("1"), terms).unwrap(), None);
    assert!(rate_payment(payer, receiver, d("-2"), terms).is_err());
}
