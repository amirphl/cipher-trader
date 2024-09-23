use crate::{AccountKind, Ledger, LedgerAccount, SpotFee, Transaction, TransactionKind};
use cipher_core::{AccountId, ErrorCode, ErrorDomain, Result, TransactionId, VenueId, make_error};
use cipher_numeric::{Decimal, RoundingMode};
use cipher_reference_data::Catalog;

/// Participant whose single-account fee schedule is applied to this spot execution.
#[derive(Clone, Copy, Debug)]
pub enum FeeSide {
    BuyerMaker,
    BuyerTaker,
    SellerMaker,
    SellerTaker,
}

#[derive(Clone, Copy, Debug)]
pub struct SpotExecution<'a> {
    pub id: TransactionId,
    pub effective_ns: i64,
    pub recorded_ns: i64,
    pub venue: VenueId,
    pub provider: &'a str,
    pub symbol: &'a str,
    pub tier: &'a str,
    pub buyer: AccountId,
    pub seller: AccountId,
    pub quantity: Decimal,
    pub price: Decimal,
    pub fee_side: FeeSide,
    pub fees_account: AccountId,
    pub rounding: RoundingMode,
}

fn exact_leg(amount: Decimal, scale: u8) -> Result<Decimal> {
    let settled = amount.rescale(scale, RoundingMode::Truncation)?;
    if settled.compare(amount) != 0 {
        return Err(make_error(
            ErrorCode::InvalidScale,
            ErrorDomain::Accounting,
            "fill leg is a fraction of the asset's minor unit",
            false,
            "",
        ));
    }
    Ok(settled)
}

/// Resolve the execution against the catalog known at recording time. Both
/// asset legs and the participant's quote-currency fee share one transaction.
pub fn book_spot(ledger: &mut Ledger, catalog: &Catalog, fill: &SpotExecution<'_>) -> Result<u64> {
    if fill.quantity.coefficient <= 0
        || fill.fees_account.is_nil()
        || fill.recorded_ns < fill.effective_ns
    {
        return Err(make_error(
            ErrorCode::InvalidArgument,
            ErrorDomain::Accounting,
            "invalid spot quantity, fee account, or recording time",
            false,
            "",
        ));
    }
    let view = catalog.as_of(fill.effective_ns, fill.recorded_ns);
    let id = view.resolve_symbol(fill.venue, fill.provider, fill.symbol)?;
    let instrument = view.instrument(id)?;
    let [base, quote] = instrument.spot_fill(fill.quantity, fill.price)?;
    let quantity = exact_leg(base.amount, view.asset(base.asset)?.accounting_scale)?;
    let quote_scale = view.asset(quote.asset)?.accounting_scale;
    let debit = exact_leg(quote.amount, quote_scale)?;
    let consideration = Decimal::create(0, 0)?.checked_subtract(debit)?;
    let (maker, taker) = view.fees(id, fill.tier)?;
    let (payer, rate) = match fill.fee_side {
        FeeSide::BuyerMaker => (fill.buyer, maker),
        FeeSide::BuyerTaker => (fill.buyer, taker),
        FeeSide::SellerMaker => (fill.seller, maker),
        FeeSide::SellerTaker => (fill.seller, taker),
    };
    let amount = consideration.multiply_to(rate, quote_scale, fill.rounding)?;
    let kind = if amount.coefficient == 0 {
        TransactionKind::Spot {
            buyer: fill.buyer,
            seller: fill.seller,
            base: base.asset,
            quantity,
            quote: quote.asset,
            consideration,
        }
    } else {
        TransactionKind::SpotWithFee {
            buyer: fill.buyer,
            seller: fill.seller,
            base: base.asset,
            quantity,
            quote: quote.asset,
            consideration,
            fee: SpotFee {
                payer,
                recipient: LedgerAccount::new(fill.fees_account, AccountKind::Fees),
                asset: quote.asset,
                amount,
            },
        }
    };
    let mut tx = Transaction::new(fill.id, fill.effective_ns, fill.recorded_ns, kind);
    tx.instrument = Some(id);
    tx.venue = Some(fill.venue);
    tx.catalog_version = Some(catalog.version());
    tx.model_version = Some(1);
    ledger.post(tx)
}
