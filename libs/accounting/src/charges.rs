use crate::{LedgerAccount, TransactionKind, TransferPurpose};
use cipher_core::{AssetId, ErrorCode, ErrorDomain, Result, make_error};
use cipher_numeric::{Decimal, RoundingMode};

#[derive(Clone, Copy, Debug)]
pub struct ChargeTerms {
    /// Signed rate applicable to this entire accrual period or fill.
    pub rate: Decimal,
    pub asset: AssetId,
    pub scale: u8,
    pub rounding: RoundingMode,
    pub purpose: TransferPurpose,
}

/// Compute one native-currency accrual. A negative rate pays the usual payer.
pub fn rate_payment(
    payer: LedgerAccount,
    recipient: LedgerAccount,
    basis: Decimal,
    terms: ChargeTerms,
) -> Result<Option<TransactionKind>> {
    if payer == recipient
        || payer.owner.is_nil()
        || recipient.owner.is_nil()
        || terms.asset.is_nil()
        || basis.coefficient < 0
        || !matches!(
            terms.purpose,
            TransferPurpose::Funding | TransferPurpose::Interest | TransferPurpose::Fee
        )
    {
        return Err(make_error(
            ErrorCode::InvalidArgument,
            ErrorDomain::Accounting,
            "invalid rate payment terms",
            false,
            "",
        ));
    }
    terms
        .purpose
        .validate_accounts(payer.kind, recipient.kind)?;
    let signed = basis.multiply_to(terms.rate, terms.scale, terms.rounding)?;
    if signed.coefficient == 0 {
        return Ok(None);
    }
    let (from, to, purpose) = if signed.coefficient < 0 {
        let purpose = if terms.purpose == TransferPurpose::Fee {
            TransferPurpose::Rebate
        } else {
            terms.purpose
        };
        (recipient, payer, purpose)
    } else {
        (payer, recipient, terms.purpose)
    };
    let amount = Decimal::create(
        signed.coefficient.checked_abs().ok_or_else(|| {
            make_error(
                ErrorCode::Overflow,
                ErrorDomain::Accounting,
                "charge magnitude exceeds posting range",
                false,
                "",
            )
        })?,
        signed.scale,
    )?;
    Ok(Some(TransactionKind::Transfer {
        from,
        to,
        asset: terms.asset,
        amount,
        purpose,
    }))
}
