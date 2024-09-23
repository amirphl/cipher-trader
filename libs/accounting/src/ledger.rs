use cipher_core::{
    AccountId, AssetId, CorrelationId, Error, ErrorCode, ErrorDomain, InstrumentId, ReservationId,
    Result, StrategyId, TransactionId, VenueId, make_error,
};
use cipher_numeric::{Decimal, MAX_SCALE};
use std::collections::{HashMap, HashSet};

const ZERO: Decimal = Decimal {
    coefficient: 0,
    scale: 0,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AccountKind {
    Available,
    Held,
    Collateral,
    Settled,
    External,
    Fees,
    Funding,
    Interest,
    RealizedPnl,
    Borrowed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LedgerAccount {
    pub owner: AccountId,
    pub kind: AccountKind,
}

impl LedgerAccount {
    pub const fn new(owner: AccountId, kind: AccountKind) -> Self {
        Self { owner, kind }
    }

    fn constrained(self) -> bool {
        matches!(
            self.kind,
            AccountKind::Available
                | AccountKind::Held
                | AccountKind::Collateral
                | AccountKind::Settled
        )
    }
}

/// Positive amounts flow from the specified source to the destination. For a rebate or negative
/// funding payment the caller supplies the actual payer and recipient.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferPurpose {
    Deposit,
    Withdrawal,
    Fee,
    Rebate,
    Funding,
    Interest,
    Settlement,
    RealizedPnl,
    VariationMargin,
    Collateral,
}

impl TransferPurpose {
    pub(crate) fn validate_accounts(self, from: AccountKind, to: AccountKind) -> Result<()> {
        use AccountKind::{
            Available, Collateral, External, Fees, Funding, Interest, RealizedPnl, Settled,
        };
        let allowed = match self {
            Self::Deposit => (from, to) == (External, Available),
            Self::Withdrawal => (from, to) == (Available, External),
            Self::Fee => (from, to) == (Available, Fees),
            Self::Rebate => (from, to) == (Fees, Available),
            Self::Funding => matches!((from, to), (Available, Funding) | (Funding, Available)),
            Self::Interest => matches!((from, to), (Available, Interest) | (Interest, Available)),
            Self::RealizedPnl | Self::VariationMargin => matches!(
                (from, to),
                (Available, RealizedPnl) | (RealizedPnl, Available)
            ),
            Self::Collateral => matches!(
                (from, to),
                (Available, Collateral) | (Collateral, Available)
            ),
            Self::Settlement => matches!(
                (from, to),
                (Available, Settled | External)
                    | (Settled, Available | External)
                    | (External, Available | Settled)
            ),
        };
        if allowed {
            Ok(())
        } else {
            Err(invalid("transfer account roles do not match its purpose"))
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpotFee {
    pub payer: AccountId,
    pub recipient: LedgerAccount,
    pub asset: AssetId,
    pub amount: Decimal,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransactionKind {
    Transfer {
        from: LedgerAccount,
        to: LedgerAccount,
        asset: AssetId,
        amount: Decimal,
        purpose: TransferPurpose,
    },
    Spot {
        buyer: AccountId,
        seller: AccountId,
        base: AssetId,
        quantity: Decimal,
        quote: AssetId,
        consideration: Decimal,
    },
    SpotWithFee {
        buyer: AccountId,
        seller: AccountId,
        base: AssetId,
        quantity: Decimal,
        quote: AssetId,
        consideration: Decimal,
        fee: SpotFee,
    },
    Reserve {
        reservation: ReservationId,
        owner: AccountId,
        asset: AssetId,
        amount: Decimal,
    },
    Release {
        reservation: ReservationId,
        owner: AccountId,
    },
    /// Use the owner's Available account as the destination to release a partial hold.
    Capture {
        reservation: ReservationId,
        owner: AccountId,
        to: LedgerAccount,
        amount: Decimal,
    },
    Reverse {
        original: TransactionId,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transaction {
    pub id: TransactionId,
    pub effective_ns: i64,
    pub recorded_ns: i64,
    pub correlation: Option<CorrelationId>,
    pub instrument: Option<InstrumentId>,
    pub venue: Option<VenueId>,
    pub strategy: Option<StrategyId>,
    pub catalog_version: Option<u64>,
    pub model_version: Option<u64>,
    pub kind: TransactionKind,
}

impl Transaction {
    pub fn new(
        id: TransactionId,
        effective_ns: i64,
        recorded_ns: i64,
        kind: TransactionKind,
    ) -> Self {
        Self {
            id,
            effective_ns,
            recorded_ns,
            catalog_version: None,
            model_version: None,
            correlation: None,
            instrument: None,
            venue: None,
            strategy: None,
            kind,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Posting {
    pub account: LedgerAccount,
    pub asset: AssetId,
    pub amount: Decimal,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LedgerEntry {
    pub sequence: u64,
    pub transaction: Transaction,
    pub postings: Vec<Posting>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reservation {
    pub owner: AccountId,
    pub asset: AssetId,
    pub amount: Decimal,
    pub remaining: Decimal,
    pub last_transaction: TransactionId,
}

#[derive(Clone, Copy)]
struct ReservationChange {
    id: ReservationId,
    before: Option<Reservation>,
    after: Option<Reservation>,
}

#[derive(Default)]
pub struct Ledger {
    journal: Vec<LedgerEntry>,
    by_id: HashMap<TransactionId, usize>,
    balances: HashMap<(LedgerAccount, AssetId), Decimal>,
    reversed: HashMap<TransactionId, TransactionId>,
    reservations: HashMap<ReservationId, Reservation>,
    changes: HashMap<TransactionId, ReservationChange>,
    used_reservations: HashSet<ReservationId>,
}

impl Ledger {
    pub fn balance(&self, account: LedgerAccount, asset: AssetId) -> Decimal {
        self.balances
            .get(&(account, asset))
            .copied()
            .unwrap_or(ZERO)
    }

    pub fn reservation(&self, id: ReservationId) -> Option<&Reservation> {
        self.reservations.get(&id)
    }

    pub fn entries(&self) -> &[LedgerEntry] {
        &self.journal
    }

    /// The transaction ID is the idempotency key. A retry must reproduce the complete input.
    pub fn post(&mut self, transaction: Transaction) -> Result<u64> {
        if transaction.id.is_nil()
            || transaction.correlation.is_some_and(|id| id.is_nil())
            || transaction.instrument.is_some_and(|id| id.is_nil())
            || transaction.venue.is_some_and(|id| id.is_nil())
            || transaction.strategy.is_some_and(|id| id.is_nil())
        {
            return Err(invalid("transaction identities must be non-nil"));
        }
        if transaction.catalog_version == Some(0) || transaction.model_version == Some(0) {
            return Err(invalid("catalog and model versions must be positive"));
        }
        if let Some(&index) = self.by_id.get(&transaction.id) {
            let previous = &self.journal[index];
            return if previous.transaction == transaction {
                Ok(previous.sequence)
            } else {
                Err(problem(
                    ErrorCode::DuplicateId,
                    "transaction ID has different contents",
                ))
            };
        }
        if self
            .journal
            .last()
            .is_some_and(|entry| entry.transaction.recorded_ns > transaction.recorded_ns)
        {
            return Err(invalid("recorded time regressed"));
        }
        let (postings, change) = self.prepare(&transaction)?;
        // Validate every changed balance before publishing any part of the journal entry.
        let mut totals: HashMap<AssetId, i128> = HashMap::new();
        let mut wide_balances = HashMap::new();
        for posting in &postings {
            let key = (posting.account, posting.asset);
            let current = wide_balances
                .entry(key)
                .or_insert_with(|| wide(self.balance(key.0, key.1)));
            let delta = wide(posting.amount);
            *current = checked_sum(*current, delta)?;
            let total = totals.entry(posting.asset).or_default();
            *total = checked_sum(*total, delta)?;
        }
        if totals.values().any(|&total| total != 0) {
            return Err(invalid("postings do not balance per asset"));
        }
        let balances: HashMap<_, _> = wide_balances
            .into_iter()
            .map(|(key, value)| Ok((key, from_wide(value)?)))
            .collect::<Result<_>>()?;
        if balances
            .iter()
            .any(|((account, _), balance)| account.constrained() && balance.coefficient < 0)
        {
            return Err(problem(
                ErrorCode::OutOfRange,
                "insufficient account balance",
            ));
        }
        let index = self.journal.len();
        let sequence = u64::try_from(index)
            .ok()
            .and_then(|n| n.checked_add(1))
            .ok_or_else(|| problem(ErrorCode::Overflow, "ledger sequence exhausted"))?;
        for (key, value) in balances {
            if value.coefficient == 0 {
                self.balances.remove(&key);
            } else {
                self.balances.insert(key, value);
            }
        }
        if let Some(change) = change {
            if let Some(after) = change.after {
                self.reservations.insert(change.id, after);
            } else {
                self.reservations.remove(&change.id);
            }
            self.changes.insert(transaction.id, change);
        }
        if let TransactionKind::Reverse { original } = transaction.kind {
            self.reversed.insert(original, transaction.id);
        }
        if let TransactionKind::Reserve { reservation, .. } = transaction.kind {
            self.used_reservations.insert(reservation);
        }
        self.by_id.insert(transaction.id, index);
        self.journal.push(LedgerEntry {
            sequence,
            transaction,
            postings,
        });
        Ok(sequence)
    }

    pub fn replay(entries: &[LedgerEntry]) -> Result<Self> {
        let mut rebuilt = Self::default();
        for entry in entries {
            let count = rebuilt.entries().len();
            rebuilt.post(entry.transaction.clone())?;
            if rebuilt.entries().get(count) != Some(entry) {
                return Err(problem(
                    ErrorCode::IntegrityMismatch,
                    "journal sequence or postings mismatch",
                ));
            }
        }
        Ok(rebuilt)
    }

    fn prepare(
        &self,
        transaction: &Transaction,
    ) -> Result<(Vec<Posting>, Option<ReservationChange>)> {
        use TransactionKind::*;
        let mut postings = Vec::new();
        let change = match transaction.kind {
            Transfer {
                from,
                to,
                asset,
                amount,
                purpose,
            } => {
                purpose.validate_accounts(from.kind, to.kind)?;
                transfer(&mut postings, from, to, asset, amount)?;
                None
            }
            Spot {
                buyer,
                seller,
                base,
                quantity,
                quote,
                consideration,
            }
            | SpotWithFee {
                buyer,
                seller,
                base,
                quantity,
                quote,
                consideration,
                ..
            } => {
                if base == quote {
                    return Err(invalid("spot assets must differ"));
                }
                let buyer = LedgerAccount::new(buyer, AccountKind::Available);
                let seller = LedgerAccount::new(seller, AccountKind::Available);
                transfer(&mut postings, seller, buyer, base, quantity)?;
                transfer(&mut postings, buyer, seller, quote, consideration)?;
                if let SpotWithFee { fee, .. } = transaction.kind {
                    if fee.payer != buyer.owner && fee.payer != seller.owner {
                        return Err(invalid("fee payer must be a spot participant"));
                    }
                    if fee.recipient.kind != AccountKind::Fees {
                        return Err(invalid("spot fee recipient must be a fees account"));
                    }
                    let participant = LedgerAccount::new(fee.payer, AccountKind::Available);
                    let (from, to, amount) = if fee.amount.coefficient < 0 {
                        (fee.recipient, participant, negate(fee.amount)?)
                    } else {
                        (participant, fee.recipient, fee.amount)
                    };
                    transfer(&mut postings, from, to, fee.asset, amount)?;
                }
                None
            }
            Reserve {
                reservation,
                owner,
                asset,
                amount,
            } => {
                if reservation.is_nil() {
                    return Err(invalid("reservation ID must be non-nil"));
                }
                if self.used_reservations.contains(&reservation) {
                    return Err(problem(
                        ErrorCode::DuplicateId,
                        "reservation already exists",
                    ));
                }
                transfer(
                    &mut postings,
                    LedgerAccount::new(owner, AccountKind::Available),
                    LedgerAccount::new(owner, AccountKind::Held),
                    asset,
                    amount,
                )?;
                Some(ReservationChange {
                    id: reservation,
                    before: None,
                    after: Some(Reservation {
                        owner,
                        asset,
                        amount,
                        remaining: amount,
                        last_transaction: transaction.id,
                    }),
                })
            }
            Release { reservation, owner }
            | Capture {
                reservation, owner, ..
            } => {
                let prior = *self
                    .reservation(reservation)
                    .ok_or_else(|| problem(ErrorCode::NotFound, "unknown reservation"))?;
                if prior.owner != owner || prior.remaining.coefficient == 0 {
                    return Err(invalid(
                        "reservation is closed or belongs to another account",
                    ));
                }
                let (to, amount) = if let Capture { to, amount, .. } = transaction.kind {
                    (to, amount)
                } else {
                    (
                        LedgerAccount::new(owner, AccountKind::Available),
                        prior.remaining,
                    )
                };
                if to.kind == AccountKind::Held {
                    return Err(invalid("cannot capture into a held account"));
                }
                transfer(
                    &mut postings,
                    LedgerAccount::new(owner, AccountKind::Held),
                    to,
                    prior.asset,
                    amount,
                )?;
                if prior.remaining.compare(amount) < 0 {
                    return Err(problem(
                        ErrorCode::OutOfRange,
                        "capture exceeds reservation",
                    ));
                }
                let remaining = from_wide(wide(prior.remaining) - wide(amount))?;
                Some(ReservationChange {
                    id: reservation,
                    before: Some(prior),
                    after: Some(Reservation {
                        remaining,
                        last_transaction: transaction.id,
                        ..prior
                    }),
                })
            }
            Reverse { original } => {
                let index = self
                    .by_id
                    .get(&original)
                    .ok_or_else(|| problem(ErrorCode::NotFound, "unknown original transaction"))?;
                let prior = &self.journal[*index];
                if matches!(prior.transaction.kind, Reverse { .. })
                    || self.reversed.contains_key(&original)
                {
                    return Err(invalid(
                        "original is a reversal or has already been reversed",
                    ));
                }
                for posting in &prior.postings {
                    postings.push(Posting {
                        amount: negate(posting.amount)?,
                        ..*posting
                    });
                }
                if let Some(change) = self.changes.get(&original) {
                    if self.reservations.get(&change.id).copied() != change.after {
                        return Err(invalid("reverse dependent reservation transactions first"));
                    }
                    Some(ReservationChange {
                        id: change.id,
                        before: change.after,
                        after: change.before,
                    })
                } else {
                    None
                }
            }
        };
        Ok((postings, change))
    }
}

fn transfer(
    postings: &mut Vec<Posting>,
    from: LedgerAccount,
    to: LedgerAccount,
    asset: AssetId,
    amount: Decimal,
) -> Result<()> {
    Decimal::create(amount.coefficient, amount.scale)?;
    if from.owner.is_nil()
        || to.owner.is_nil()
        || asset.is_nil()
        || from == to
        || amount.coefficient <= 0
    {
        return Err(invalid(
            "transfer requires distinct valid accounts, an asset and positive amount",
        ));
    }
    postings.push(Posting {
        account: from,
        asset,
        amount: negate(amount)?,
    });
    postings.push(Posting {
        account: to,
        asset,
        amount,
    });
    Ok(())
}

fn negate(amount: Decimal) -> Result<Decimal> {
    let coefficient = amount
        .coefficient
        .checked_neg()
        .ok_or_else(|| problem(ErrorCode::Overflow, "posting negation overflow"))?;
    Decimal::create(coefficient, amount.scale)
}

// A signed int64 coefficient multiplied by at most 10^18 fits in i128.
// Accumulate the complete posting group before checking the final int64 balance.
fn wide(amount: Decimal) -> i128 {
    i128::from(amount.coefficient) * 10_i128.pow(u32::from(MAX_SCALE - amount.scale))
}

fn checked_sum(left: i128, right: i128) -> Result<i128> {
    left.checked_add(right)
        .ok_or_else(|| problem(ErrorCode::Overflow, "ledger accumulation overflow"))
}

fn from_wide(mut value: i128) -> Result<Decimal> {
    let mut scale = MAX_SCALE;
    while scale > 0 && value % 10 == 0 {
        scale -= 1;
        value /= 10;
    }
    let coefficient = i64::try_from(value)
        .map_err(|_| problem(ErrorCode::Overflow, "balance exceeds decimal range"))?;
    Decimal::create(coefficient, scale)
}

fn problem(code: ErrorCode, message: &str) -> Error {
    make_error(code, ErrorDomain::Accounting, message, false, "")
}

fn invalid(message: &str) -> Error {
    problem(ErrorCode::InvalidArgument, message)
}
