use cipher_accounting::{
    AccountKind, Ledger, LedgerAccount, Transaction, TransactionKind, TransferPurpose,
};
use cipher_core::StrongId;
use cipher_numeric::Decimal;
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn id<Tag>(n: u32) -> StrongId<Tag> {
    StrongId::parse(&format!("00000000-0000-0000-0000-{n:012x}")).unwrap()
}

fn replay(c: &mut Criterion) {
    let mut ledger = Ledger::default();
    let from = LedgerAccount::new(id(1), AccountKind::External);
    let to = LedgerAccount::new(id(2), AccountKind::Available);
    for index in 1..=1000 {
        ledger
            .post(Transaction::new(
                id(index),
                index.into(),
                index.into(),
                TransactionKind::Transfer {
                    from,
                    to,
                    asset: id(1),
                    amount: Decimal::create(1, 2).unwrap(),
                    purpose: TransferPurpose::Deposit,
                },
            ))
            .unwrap();
    }
    c.bench_function("replay_1000_deposits", |b| {
        b.iter(|| Ledger::replay(black_box(ledger.entries())).unwrap())
    });
}
criterion_group!(benches, replay);
criterion_main!(benches);
