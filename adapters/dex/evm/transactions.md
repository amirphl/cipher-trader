# EVM transaction lifecycle submodule plan

Own typed unsigned construction, canonical encoding/hash, signer correlation, broadcast, pending observation, replacement/cancel, mined receipt/log validation, revert reason classification, confirmation, finality, and reorg transition. Intent, signed bytes, transaction hash, and logical execution ID remain distinct.

State transitions are journaled and idempotent. A mined receipt is provisional until configured finality. Decoded protocol logs must match the intended sender/recipient/contracts/tokens and accounting amounts. Replacement links preserve one logical execution while recording every chain transaction.

Tests cover encoding vectors, duplicate/ambiguous broadcast, dropped transaction, same-nonce replacement, receipt status, missing/malicious logs, partial/multi-hop events, restart, finality, and reorg reversal/reapplication. Raw signed bytes are protected as sensitive operational data.
