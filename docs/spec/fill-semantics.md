# Fill and execution-simulation semantics

Status: normative implementation contract, version 1. Every simulated fill identifies its model, version, parameters, calibration, input dataset, and fidelity.

## Common eligibility rules

An order can fill only after its simulated venue visibility time. That time includes the configured strategy, gateway, transmission, and venue-acknowledgement latency stages. A historical event fills an order only when that event is visible to the simulated venue after order arrival; using an event that occurred before arrival is look-ahead.

Price, quantity, time-in-force, post-only, reduce-only, trigger, session, price-band, and account constraints are evaluated at each eligible event. Partial fills conserve quantity. Canceled or expired orders stop receiving new fills except through the normative cancel/fill race. A fill includes observed evidence and model state sufficient to explain its price and quantity.

Transaction costs are separate components. Spread or slippage changes execution price; commissions, borrow, funding, gas, and other charges post through their own templates. A model cannot both alter price and add an equivalent duplicate slippage charge.

## Fidelity levels

### Level 0: OHLC

The selected bar-path model declares its path, opening-gap, stop-trigger, limit-improvement, protective-order conflict, and same-bar strategy eligibility rules. `LegacyOHLCV1` must reproduce accepted Jesse fixtures. Alternative paths use new model versions.

A bar close cannot be observed before its availability boundary. A price touch alone does not assert queue priority. Where the path cannot determine ordering, the model applies its declared conservative/probabilistic rule and records ambiguity. Probabilistic choices use named addressable RNG streams. Reports disclose the selected ambiguity policy.

### Level 1: trades

Marketable orders consume eligible observed prints subject to participation and latency policy. A resting limit order fills only under the selected trade-through/touch rule. The model cannot claim volume that occurred before order arrival or after cancellation. Missing aggressor side, hidden liquidity, or trade conditions are explicit quality inputs.

### Level 2: books

Executable quantity is bounded by eligible displayed depth and the model's participation policy. Marketable orders walk validated book levels. Resting orders require a trade/queue-depletion model; the presence of a best price alone is insufficient evidence of a fill. Book gaps or stale depth block the affected fill decision or invoke declared degraded behavior.

### Level 3: queues

Queue state records initial ahead quantity, arrivals behind, executions ahead, cancellations ahead/behind, hidden/iceberg assumptions, and self-volume limits. Cancellation-ahead distributions use calibrated, versioned models. Partial fills and restart checkpoint the queue state. L3-identified queues use observed priority where available and never fabricate individual orders from L2 data.

### Level 4: impact and agents

Own trading can change price, depth, queue behavior, and subsequent events only through explicit impact/agent events. Temporary/permanent impact, adverse selection, participation, capacity, and calibration range are reported. Extrapolation outside calibration emits a warning or validation failure according to run policy.

## Latency and causal ordering

Latency schedules visibility and effects; it never mutates original source timestamps. A recorded timestamp model preserves measured stage durations and uncertainty. Empirical/distribution models identify calibration sample, units, percentile behavior, and addressable random stream. Equal-time order arrival and market events use event-ordering stage precedence.

Market-data, strategy, order-gateway, venue-matching, acknowledgement, and blockchain stages are separate. Live measurements feed offline calibration artifacts rather than silently changing an existing model.

## RFQ, auctions, and DEX

RFQ models cover request, quote arrival, expiry, acceptance, rejection, and counterparty settlement. Auction models define indicative price, imbalance, freeze, uncross, and allocation policy. These mechanisms do not reuse continuous-CLOB fills without an explicit adapter policy.

DEX quotes are block-pinned. Simulated transactions model pool state, route, gas, mempool latency, ordering, inclusion, replacement, revert, finality, and reorg. Exact-input/output and protocol rounding match the selected deployed contract. Failed transactions can incur gas without producing the intended swap. Mined-but-unfinalized effects are provisional and reversible through linked facts.

## Calibration and uncertainty

Each realism model has a calibration artifact with training/validation windows, venue/product scope, sample size, feature definitions, goodness-of-fit/error metrics, and valid parameter range. Backtests report point results plus sensitivity over material ambiguity parameters. A fill model cannot be promoted solely because it reproduces Jesse; it must also pass realism validation appropriate to its declared fidelity.

Golden scenarios cover spread crossing, price improvement, gaps, partial fills, queue depletion, cancellations, hidden liquidity, low depth, stop/limit conflicts, cancel/fill races, auctions, funding/liquidation interactions, DEX reverts/reorgs, restart, and canonical/accelerated parity.
