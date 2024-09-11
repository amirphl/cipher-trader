Yes. I would treat this as **Jesse Next**, not as “translate every Python file into Rust.”

The current Jesse core is already a fairly broad system: backtesting, optimization, Monte Carlo analysis, significance testing, ML/research workflows, persistence, API/dashboard support, exchange abstractions, candle processing, and a separate Rust acceleration layer. The current package is version 3.1.1, while some live functionality belongs to the wider Jesse ecosystem rather than this repository alone. ([GitHub][1])

The right objective is therefore:

> **Preserve Jesse's important behavior and UX, but redesign its internals around a deterministic, multi-asset, event-driven Rust edition 2024 trading engine.**

I would **not** preserve the current internal architecture.

---

# 1. Target architecture

My recommended architecture is:

**Modular monolith + deterministic event-driven trading kernel + ports/adapters + separate control plane.**

Not microservices.

Not one giant executable either.

Conceptually:

```text
                        ┌─────────────────────────────┐
                        │        Control Plane        │
                        │                             │
 Dashboard / CLI ──────►│ REST / WebSocket API       │
                        │ Jobs / Config / Sessions    │
                        │ Authentication              │
                        └──────────────┬──────────────┘
                                       │ commands / status
                                       ▼
┌────────────────────────────────────────────────────────────────────┐
│                       Trading Data Plane                           │
│                                                                    │
│  Market Data ──► Normalizer ──► Event Engine ──► Strategy         │
│                                       │              │             │
│                                       │              ▼             │
│                                       │          Order Intent      │
│                                       │              │             │
│                                       ▼              ▼             │
│                                  Portfolio ◄──── OMS/EMS           │
│                                       │              │             │
│                                       ▼              ▼             │
│                                     Risk ───────► Venue Adapter    │
│                                                      │             │
│                                     CEX / FX / DEX ◄─┘             │
│                                                                    │
└────────────────────────────────────────────────────────────────────┘

                         ▲                   ▲
                         │                   │
                       Clock             Persistence
                    Real / Simulated    Journal/Snapshot
```

And research:

```text
Historical Parquet
       │
       ▼
 Native Data Loader
       │
       ▼
┌────────────────────────────┐
│ Research Worker            │
│                            │
│ SAME Trading Engine        │
│ SAME Strategy Runtime      │
│ SAME Portfolio             │
│ SAME Risk                  │
│ Simulated Venue Adapter    │
└──────────────┬─────────────┘
               │
       Backtest / Optimize
       Monte Carlo / Metrics
```

That **same engine** requirement is one of the most important architectural decisions.

Backtest, paper, shadow, and live trading should not have separate trading logic.

The differences should primarily be:

```text
Backtest:
    SimulatedClock
    HistoricalMarketData
    SimulatedExecutionVenue

Paper:
    RealClock
    LiveMarketData
    SimulatedExecutionVenue

Live:
    RealClock
    LiveMarketData
    RealExecutionVenue
```

---

# 2. Why I would not port the current architecture directly

After inspecting Jesse, several current patterns should deliberately disappear in the rewrite.

For example, Jesse currently has:

* a large `Strategy` class handling many responsibilities;
* global mutable `store`;
* global router/config behavior;
* models that mix database persistence and trading-domain responsibilities;
* spot/futures accounting encoded directly into exchange objects;
* Python-side services directly coupled to runtime state;
* special handling for dense versus sparse candle replay;
* separate Rust acceleration underneath Python.

These are understandable in an organically grown Python framework, but they are precisely the things a full rewrite gives you the opportunity to fix.

## Explicitly do **not** port

```text
Python Jesse                           New Rust Jesse
──────────────────────────────────────────────────────────────────────
global store                  ─────►   Session-owned State
global router                 ─────►   immutable SessionConfig
global mutable config         ─────►   typed configuration
Peewee Model = domain object  ─────►   Domain ≠ Persistence
huge Strategy class           ─────►   Strategy + Context + services
Spot/Futures subclasses       ─────►   instrument/account models
stringly typed domain         ─────►   enum / strong types
float accounting             ─────►   exact fixed-point accounting
special sparse replay         ─────►   native timestamp event engine
Python + Rust hot paths       ─────►   Rust native kernels
exchange == execution model   ─────►   Venue + Instrument + Mechanism
```

---

# 3. Most important domain redesign

There are three concepts that should be independent:

### Instrument

What you trade.

Examples:

```text
BTC/USDT Spot
BTC/USDT Perpetual
EUR/USD Spot FX
AAPL Equity
BTC-20261225-100000-C Option
ETH/USDC Uniswap Pool
```

### Venue

Where you trade.

Examples:

```text
Binance
Bybit
Interactive Brokers
LMAX
Coinbase
Uniswap
1inch
Deribit
```

### Execution mechanism

How execution happens.

Examples:

```text
Central Limit Order Book
RFQ
FIX broker
AMM swap
Concentrated-liquidity AMM
On-chain transaction
```

Do **not** create another architecture where this is represented as:

```rust
match execution_mechanism {
    ExecutionMechanism::Clob => route_order(intent),
    ExecutionMechanism::Amm => route_swap(intent),
    ExecutionMechanism::Rfq => route_quote_request(intent),
}
```

That becomes painful as soon as FX, options, and DEX enter the picture.

---

# 4. First-class instrument model

I'd use a common `Instrument` plus strongly typed specifications.

Conceptually:

```rust
enum InstrumentSpec {
    Spot(SpotSpec),
    Perpetual(PerpetualSpec),
    Future(FutureSpec),
    FxSpot(FxSpotSpec),
    Option(OptionSpec),
}
```

Common metadata:

```text
InstrumentId
VenueId
symbol
base asset
quote asset
settlement asset
price tick
quantity step
minimum quantity
minimum notional
trading calendar
contract multiplier
fee schedule
```

Then specialized data.

### Perpetual

```text
funding currency
funding schedule
margin type
index
mark-price source
maintenance margin rules
```

### FX

```text
base currency
quote currency
pip size
lot size
settlement convention
trading/session calendar
rollover rules
```

### Option

```text
underlying
strike
expiry
call / put
European / American / ...
cash / physical settlement
contract multiplier
settlement currency
exercise rules
```

Note that Jesse currently has a model named `Option`, but it is essentially a generic persisted option/config record, not a full financial-options contract model. Options therefore need to be designed as an actual domain concept in the Rust version.

---

# 5. Multi-currency accounting from day one

This is critical for FX and options.

Don't make the current assumption that all strategy routes share the same quote currency.

Build a proper:

## `Ledger`

```text
USD cash
EUR cash
BTC inventory
USDT collateral
ETH collateral
realized PnL
fees
funding
interest
option premium
exercise settlement
DEX gas
```

Preferably double-entry internally.

For example:

```text
BUY EUR/USD

USD cash       -108,250
EUR position   +100,000
```

Later:

```text
Option premium
Broker commissions
Funding payment
FX rollover
DEX gas
```

all become ledger entries rather than ad-hoc modifications of a `balance` field.

This will make portfolio accounting substantially more reliable.

---

# 6. Never use `double` for exchange accounting

Use `double` for:

* indicators;
* statistical calculations;
* regression;
* optimization;
* option pricing;
* volatility;
* Greeks.

Do **not** use it as the authoritative representation for:

* order price;
* order quantity;
* balances;
* fees;
* realized PnL;
* margin amounts;
* token amounts.

I would define types along these lines:

```text
Price
Quantity
Money
Rate
Percentage
Lots
Ticks
```

Backed by scaled integers.

Multiplication should use a larger intermediate such as `i128`.

For EVM-specific raw token quantities you may additionally need 256-bit integer arithmetic inside the DEX subsystem.

The adapter performs:

```text
exchange representation
        ↓
validated normalized representation
        ↓
internal exact representation
```

---

# 7. Event-driven core

This should be the heart of the rewrite.

Everything entering the engine becomes an event.

For example:

```rust
enum Event {
    Trade(TradeEvent),
    Quote(QuoteEvent),
    BookSnapshot(BookSnapshotEvent),
    BookDelta(BookDeltaEvent),
    Bar(BarEvent),
    OrderAck(OrderAckEvent),
    OrderRejected(OrderRejectedEvent),
    OrderCanceled(OrderCanceledEvent),
    Fill(FillEvent),
    Funding(FundingEvent),
    Timer(TimerEvent),
    Session(SessionEvent),
    ChainBlock(ChainBlockEvent),
    ChainReorg(ChainReorgEvent),
    OptionExpiry(OptionExpiryEvent),
    Exercise(ExerciseEvent),
    Assignment(AssignmentEvent),
}
```

Then:

```text
Input
  ↓
Sequencer
  ↓
Event Loop
  ├─► Market State
  ├─► Strategy
  ├─► OMS
  ├─► Portfolio
  ├─► Risk
  └─► Persistence
```

---

# 8. Deterministic ordering

This matters enormously for backtesting correctness.

Each engine session should be **single-writer**.

Only its event loop modifies trading state.

Network threads may receive data concurrently, but they publish normalized immutable events into the session queue.

Potential ordering key:

```text
event_time
venue_sequence
source_sequence
ingestion_sequence
```

The exact semantics vary by venue, so the rules have to be documented in an ADR.

This gives you:

* deterministic backtests;
* reproducible bugs;
* fewer locks;
* fewer races;
* simpler live/backtest parity.

Jesse already has logic for timestamp-based replay when market series contain gaps or different timelines. That should become the **native model**, not a special path.

This will especially matter for:

* FX weekends;
* holidays;
* DST;
* instruments with different sessions;
* options expirations;
* data outages;
* multiple venues.

---

# 9. Threading model

I would deliberately avoid pervasive shared-state multithreading.

Use:

```text
Networking:
    asynchronous I/O workers

Parsing:
    network worker / bounded worker pool

Each trading session:
    ONE state-owning execution thread

Research:
    many independent sessions in parallel
```

For example:

```text
                Tokio I/O tasks
                 /     |      \
             Binance Bybit    FX
                \      |      /
                 normalized events
                        │
                   bounded queue
                        │
                  Session thread
                        │
       ┌────────────────┼─────────────────┐
       Strategy       Portfolio          OMS
```

The trading session itself does not need locks around every order/position.

Scale **across sessions**, rather than adding concurrency inside one state machine.

---

# 10. Proposed repository structure

I would make the repository approximately:

```text
jesse/
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── rustfmt.toml
├── clippy.toml
├── .editorconfig
│
├── apps/
│   ├── jesse/
│   ├── traderd/
│   ├── researchd/
│   └── apid/
│
├── libs/
│   ├── core/
│   ├── instruments/
│   ├── marketdata/
│   ├── engine/
│   ├── strategy/
│   ├── execution/
│   ├── portfolio/
│   ├── accounting/
│   ├── risk/
│   ├── simulation/
│   ├── indicators/
│   ├── analytics/
│   ├── research/
│   ├── storage/
│   ├── transport/
│   ├── observability/
│   ├── auth/
│   ├── api/
│   └── plugin/
│
├── adapters/
│   ├── cex/
│   ├── fx/
│   ├── dex/
│   ├── marketdata/
│   └── notifications/
│
├── tests/
│   ├── unit/
│   ├── integration/
│   ├── parity/
│   ├── fuzz/
│   └── fixtures/
│
├── benchmarks/
├── tools/
├── cmake/
└── docs/
    ├── architecture/
    └── adr/
```

---

# 11. Modules and responsibilities

| Module          | Responsibilities                                                    |
| --------------- | ------------------------------------------------------------------- |
| `core`          | IDs, time, clocks, numeric types, errors, serialization primitives  |
| `instruments`   | Assets, currencies, Spot/Future/Perpetual/FX/Option definitions     |
| `marketdata`    | Trades, quotes, order book, bars, normalization, aggregation        |
| `engine`        | Event loop, event sequencing, scheduling, session lifecycle         |
| `strategy`      | User strategy API, contexts, callbacks, plugin loading              |
| `execution`     | OMS/EMS, order state machine, venue routing, capabilities           |
| `portfolio`     | Positions, exposure, valuation, portfolio aggregation               |
| `accounting`    | Cash ledger, fees, funding, interest, settlements                   |
| `risk`          | Pre-trade/post-trade checks, limits, kill switches                  |
| `simulation`    | Fills, slippage, latency, fees, funding, liquidation                |
| `indicators`    | Technical indicator implementations                                 |
| `analytics`     | Metrics, drawdown, PnL, trade statistics, report generation         |
| `research`      | Backtest, optimize, Monte Carlo, significance tests                 |
| `storage`       | PostgreSQL repositories, Parquet historical data, journal/snapshots |
| `transport`     | HTTP, WS, TLS, reconnect, rate limiting                             |
| `observability` | Structured logging, metrics, tracing                                |
| `auth`          | Credentials, API access, secret abstractions                        |
| `api`           | REST/WS DTOs and control-plane commands                             |
| `plugin`        | Stable plugin ABI and discovery                                     |

---

# 12. Dependency direction

Keep this rigorously enforced:

```text
                 adapters
                    │
                    ▼
strategy ────────► engine ◄──────── simulation
                    │
              ┌─────┼─────┐
              ▼     ▼     ▼
          execution risk portfolio
              │           │
              └─────┬─────┘
                    ▼
                accounting
                    │
                    ▼
               instruments
                    │
                    ▼
                   core
```

And:

```text
API
Storage
PostgreSQL
HTTP
WebSocket
Redis
FIX
Ethereum RPC
```

must never leak into `core`.

This should be enforceable through distinct Cargo targets rather than merely convention.

---

# 13. Strategy architecture

Do not replicate the existing ~large all-in-one Strategy object.

I'd have:

```rust
trait Strategy {
    fn on_start(&mut self, _ctx: &mut StrategyContext) {}
    fn on_bar(&mut self, _event: &BarEvent, _ctx: &mut StrategyContext) {}
    fn on_quote(&mut self, _event: &QuoteEvent, _ctx: &mut StrategyContext) {}
    fn on_fill(&mut self, _event: &FillEvent, _ctx: &mut StrategyContext) {}
    fn on_timer(&mut self, _event: &TimerEvent, _ctx: &mut StrategyContext) {}
    fn on_stop(&mut self, _ctx: &mut StrategyContext) {}
}
```

`StrategyContext` provides controlled access to:

```text
market()
portfolio()
orders()
risk()
clock()
indicators()
logger()
parameters()
```

Crucially:

```rust
ctx.orders().submit(intent)?;
```

rather than:

```text
strategy modifies global store
```

---

# 14. Preserve Jesse's easy strategy UX

One of Jesse's strengths is the strategy ergonomics.

Don't sacrifice that just because it's Rust.

I would actually provide **two strategy APIs**.

### Advanced API

Event-driven:

```rust
impl Strategy for MyStrategy {
    fn on_bar(&mut self, bar: &BarEvent, ctx: &mut StrategyContext) {
        if self.should_enter(bar) {
            let _ = ctx.orders().submit(self.entry_intent(bar));
        }
    }
}
```

### `SimpleStrategy`

A Jesse-like facade:

```rust
struct GoldenCross;

impl SimpleStrategy for GoldenCross {
    fn should_long(&self) -> bool { /* strategy decision */ }
    fn go_long(&mut self, ctx: &mut StrategyContext) { /* submit target */ }
    fn update_position(&mut self, ctx: &mut StrategyContext) { /* reconcile */ }
}
```

Internally this is translated into the new event/OMS API.

This gives existing Jesse users something familiar while not constraining the internal architecture.

---

# 15. OMS should be first-class

Build a proper order state machine:

```text
Created
   ↓
PendingSubmit
   ↓
Submitted
   ↓
Acknowledged
   ├────────► PartiallyFilled
   │               │
   │               ▼
   ├────────────► Filled
   │
   ├────────────► PendingCancel ─► Canceled
   │
   └────────────► Rejected
```

Handle separately:

```text
requested quantity
acknowledged quantity
executed quantity
remaining quantity
average fill price
fees
exchange order ID
client order ID
```

Every transition must be validated.

For example:

```text
Filled → Acknowledged
```

is impossible.

---

# 16. Venue capability system

Don't write code like:

```rust
if venue == VenueId::BINANCE {
    // venue-specific dispatch is forbidden; query capabilities instead
}
```

Define capabilities.

Example:

```text
MarketOrder
LimitOrder
StopMarket
StopLimit
PostOnly
ReduceOnly
IOC
FOK
GTC
AmendOrder
NativeOCO
BatchOrders
ClientOrderId
PositionMode
CrossMargin
IsolatedMargin
```

An adapter declares its capabilities.

Strategy/execution code can query them.

Later FX could expose:

```text
FIX
RFQ
MarketDataDepth
FractionalLots
```

DEX could expose:

```text
ExactInputSwap
ExactOutputSwap
Permit
PrivateRelay
```

This scales much better.

---

# 17. FX support

Design these now, even if implementation comes later.

## Trading calendar

A first-class calendar abstraction:

```text
market timezone
session open
session close
weekends
holidays
DST
early close
rollover
```

Crypto's `24/7` behavior should simply be one calendar.

Not a special assumption embedded into the simulator.

## FX accounting

Must support:

```text
EUR/USD
USD/JPY
EUR/GBP
AUD/NZD
```

with portfolio base currency perhaps USD.

Therefore you need explicit valuation:

```text
position currency
settlement currency
account currency
reporting currency
```

and a currency conversion graph.

## Rollover

You will eventually need:

```text
swap long
swap short
value date
rollover at broker-defined time
triple swap
```

## FIX

For institutional/broker FX connectivity, QuickFIX is the obvious adapter candidate. It is a mature open-source Rust FIX engine supporting FIX protocol generations through modern FIXT/FIX versions. ([GitHub][2])

But QuickFIX belongs under:

```text
adapters/fx/fix/
```

not inside the engine.

---

# 18. Options support

Options should be a first-class asset model rather than patched onto futures.

## Contract model

At minimum:

```rust
struct OptionSpec {
    underlying: InstrumentId,
    right: OptionRight,
    style: ExerciseStyle,
    strike: Price,
    expiry: Timestamp<NormalizedDomain>,
    settlement_currency: CurrencyId,
    contract_multiplier: Decimal,
    settlement_type: SettlementType,
}
```

Then support market data:

```text
bid
ask
last
mark
underlying
IV
delta
gamma
vega
theta
rho
open interest
```

## Portfolio risk

Eventually:

```text
Portfolio Delta
Portfolio Gamma
Portfolio Vega
Portfolio Theta
```

not merely PnL.

## Option lifecycle

The engine must understand:

```text
expiration
exercise
assignment
cash settlement
physical settlement
```

These are events, which is another reason the event architecture is useful.

## Multi-leg strategies

Do not assume:

```text
one strategy == one symbol == one position
```

because:

```text
bull call spread
iron condor
straddle
calendar spread
```

break that assumption immediately.

Strategies should own a **portfolio scope** rather than a single `Position`.

### QuantLib

I would use QuantLib for:

* pricing models;
* implied volatility;
* Greeks;
* term structures;
* volatility surfaces;
* date/calendar functionality where appropriate.

QuantLib remains a major open-source Rust quantitative-finance library and is actively maintained. ([GitHub][3])

But:

> **QuantLib should be an analytics dependency, not your trading-domain model.**

Your `Option`, `Order`, `Position`, etc. should remain your own domain types.

---

# 19. DEX support

DEX is where a generic `Exchange` abstraction normally breaks.

A Uniswap trade is not fundamentally:

```rust
exchange.market_order(request)
```

It is:

```text
quote route
choose path
set slippage limit
estimate gas
construct transaction
sign
broadcast
wait for inclusion
handle replacement
handle revert
handle reorg/finality
```

So create a separate blockchain subsystem.

```text
adapters/dex/
├── evm/
│   ├── rpc/
│   ├── signer/
│   ├── nonce/
│   ├── gas/
│   ├── txpool/
│   ├── chain_state/
│   └── reorg/
│
├── uniswap_v2/
├── uniswap_v3/
├── curve/
└── aggregators/
    ├── oneinch/
    └── ...
```

First-class events:

```text
BlockArrived
BlockFinalized
BlockReorged
TransactionBroadcast
TransactionPending
TransactionReplaced
TransactionMined
TransactionReverted
```

And execution requests should be something like:

```rust
enum ExecutionIntent {
    Order(OrderIntent),
    Swap(SwapIntent),
    Rfq(RfqIntent),
}
```

rather than pretending all execution is an order book.

---

# 20. DEX security architecture

Keys must not live inside exchange adapter logic.

Define:

```rust
trait Signer {
    fn sign(&self, request: &SigningRequest) -> Result<Signature, SigningError>;
}
```

Implementations:

```text
LocalDevSigner
OSKeychainSigner
VaultSigner
HsmSigner
HardwareWalletSigner
RemoteSigner
```

The execution adapter should never know the private key.

This separation is particularly important once meaningful capital is involved.

---

# 21. Simulation architecture

Simulation should be modular.

```text
SimulationEnvironment
├── FillModel
├── FeeModel
├── SlippageModel
├── LatencyModel
├── FundingModel
├── MarginModel
├── LiquidationModel
├── TradingCalendar
└── ChainModel
```

Then your backtest can choose:

```text
IdealFillModel
TopOfBookFillModel
OrderBookFillModel
HistoricalLatencyModel
DEXConstantProductModel
DEXConcentratedLiquidityModel
```

This is far better than embedding every assumption inside `backtest_mode.rs`.

---

# 22. Backtesting data representation

Canonical historical storage:

**Parquet**

Research/query layer:

**DuckDB**

Simulation hot path:

**native compact Rust arrays**

Flow:

```text
Parquet
   ↓
DuckDB filter/query
   ↓
load requested interval
   ↓
compact native SoA representation
   ↓
simulation
```

Example memory layout:

```rust
struct Bars {
    timestamp: Vec<Timestamp<NormalizedDomain>>,
    open: Vec<f64>,
    high: Vec<f64>,
    low: Vec<f64>,
    close: Vec<f64>,
    volume: Vec<f64>,
}
```

This is usually better for vectorized indicator calculations than:

```rust
Vec<Bar>
```

for large research workloads.

DuckDB has excellent Parquet support. Use the locked `duckdb` Rust crate behind a small storage adapter and keep its types out of domain APIs. Upgrade the native DuckDB library only through the dependency review and compatibility gates. ([DuckDB][4])

---

# 23. Persistence architecture

Use different storage for different jobs.

### PostgreSQL

For:

```text
users
configs
strategies
session metadata
order history
completed trades
API credentials metadata
saved reports
optimization sessions
```

`sqlx` is a suitable native Rust PostgreSQL client and supports modern Rust and the target Unix-like platforms. ([GitHub][5])

### Parquet

For:

```text
candles
trades
quotes
order book history
research datasets
large simulation outputs
```

### Event journal

For live trading:

```text
OrderIntent
OrderAck
Fill
Cancel
BalanceUpdate
PositionUpdate
RiskState
```

Append-only.

### Snapshots

Periodically save:

```text
Portfolio
OMS state
open positions
pending orders
risk state
venue reconciliation cursor
```

Recovery:

```text
latest snapshot
       +
events after snapshot
       +
venue reconciliation
       =
restored session
```

---

# 24. Availability

In trading software, maximizing availability is **not always correct**.

If market/account state becomes uncertain, the safest system often stops submitting new orders.

So distinguish:

### Control-plane availability

If the REST API/dashboard crashes:

> live trading must continue.

### Trading-engine availability

If PostgreSQL reporting is temporarily unavailable:

> live trading should normally continue and journal locally.

### Exchange stream unavailable

Reconnect and reconcile.

### Account/order stream stale

Fail closed:

> stop opening new exposure.

### Market data stale

Configurable:

```text
RejectNewOrders
CancelQuotes
Flatten
ContinueExistingOnly
```

depending on strategy.

---

# 25. Reliability requirements

I would make these architectural invariants.

### No silent loss of execution events

A fill must either be:

```text
processed
persisted/recoverable
or reconciled from venue
```

Never silently discarded because a queue filled.

### Idempotent client order IDs

Every submitted order receives a stable internal ID.

Retrying:

```text
Submit(OrderId=ABC)
```

must not accidentally create multiple logical orders.

### Reconciliation

Every reconnect:

```text
local open orders
local positions
local balances
        VS
venue open orders
venue positions
venue balances
```

and resolve discrepancies before resuming trading.

### Bounded queues

Never:

```text
`VecDeque<T>` growing forever
```

Use explicit queue capacity and backpressure.

### State machine validation

Impossible order transitions should produce errors immediately.

### Deterministic simulation

Same:

```text
build
config
data
random seed
strategy
```

must produce the same result.

---

# 26. Crash safety for live orders

For serious live trading, I'd support two durability modes.

### Strict

```text
Order Intent
    ↓
durable journal
    ↓
send to exchange
```

Maximum crash recoverability.

### Low-latency

```text
Order Intent
    ↓
send
    ↓
async journal
```

with mandatory exchange reconciliation after restart.

Jesse is not primarily an HFT platform, so I would default to the safer model first.

---

# 27. Security

Security needs its own module and architecture.

## Secrets

Never have:

```text
API key in config JSON
secret in logs
private keys in environment dumps
```

Support:

```text
Development:
    encrypted/local file
    environment variable

Desktop:
    macOS Keychain
    Linux secret service

Production:
    Vault
    KMS
    HSM
    remote signer
```

## Exchange credentials

Recommend:

```text
trade permission: YES
withdrawal permission: NO
IP restriction: YES where possible
subaccount isolation: YES
```

## API/control plane

Support:

```text
localhost-only default
TLS
JWT/session authentication
optional mTLS
RBAC
rate limiting
audit trail
```

## Crypto

Never implement cryptographic primitives yourself.

Use mature libraries such as:

```text
RustCrypto
ring
rustls
secp256k1
```

depending on the task.

---

# 28. Memory safety/security testing

Even though this is Rust, treat memory safety as a CI requirement.

Build configurations:

```text
ASan
UBSan
TSan
```

And fuzz:

```text
exchange JSON parsers
WebSocket frame handlers
FIX decoders
order state machine
DEX RPC responses
event deserialization
snapshot recovery
```

Use cargo-fuzz with libFuzzer and Rust sanitizers on supported nightly targets.

---

# 29. Observability

Every operation should carry identifiers such as:

```text
session_id
strategy_id
venue_id
instrument_id
order_id
exchange_order_id
request_id
```

Logs should be structured:

```json
{
  "level": "info",
  "event": "order_filled",
  "session_id": "...",
  "order_id": "...",
  "venue": "binance",
  "instrument": "BTC-USDT",
  "qty": "...",
  "price": "..."
}
```

Metrics:

```text
market_data_lag_ms
exchange_ws_reconnects
order_submit_latency_ms
order_ack_latency_ms
event_queue_depth
events_processed_total
events_dropped_total
reconciliation_failures
strategy_callback_latency
backtest_events_per_second
```

Prometheus plus optional OpenTelemetry is a reasonable stack.

---

# 30. Performance architecture

Do not make “Rust rewrite” synonymous with random low-level optimization.

The biggest gains will come from architecture.

## Hot path principles

* no database calls;
* no filesystem access;
* no JSON DOM allocation;
* no locks around portfolio state;
* no runtime reflection;
* no unbounded allocation;
* no unnecessary polymorphism.

Prefer:

```text
preallocated buffers
flat containers
cache-friendly arrays
single-writer state
batch calculations
&str and &[T] for borrowed views
preallocated arenas/pools for controlled allocations where useful
```

---

# 31. Network stack

For exchange clients, I recommend:

**Tokio + reqwest + tokio-tungstenite + rustls**

Reqwest provides HTTP client functionality and tokio-tungstenite provides asynchronous WebSocket streams on Tokio; rustls supplies TLS without exposing native library types in domain interfaces. ([tokio-tungstenite][6])

This gives you control over:

```text
DNS
TCP
TLS
HTTP
WebSocket
timeouts
connection pooling
retry
rate limit
```

without introducing a huge framework into the trading hot path.

---

# 32. JSON

For exchange data:

**simd-json**

Especially for large/high-frequency WebSocket JSON messages.

Use typed adapter-specific parsing directly into normalized objects.

Do not build a massive generic JSON document first.

---

# 33. Control-plane HTTP framework

For the dashboard/control-plane service, I would consider:

**Axum**

It provides asynchronous HTTP/WebSocket functionality and works across Linux/macOS/Windows. ([GitHub][7])

So I'd separate:

```text
traderd:
    Tokio/reqwest/tokio-tungstenite

apid:
    Axum
```

The HTTP server convenience framework stays outside your latency-sensitive engine.

---

# 34. Recommended third-party stack

| Purpose           | Recommended                                        |
| ----------------- | -------------------------------------------------- |
| Build             | Cargo                                              |
| Dependencies      | Cargo.lock                                         |
| HTTP/WS client    | reqwest + tokio-tungstenite on Tokio                |
| TLS               | rustls                                             |
| Hot JSON          | simd-json after measured review; otherwise serde_json |
| Control API       | Axum                                               |
| Logging           | project structured logger + `std::fmt`              |
| PostgreSQL        | sqlx                                               |
| Historical format | arrow-rs/parquet                                   |
| Analytical query  | DuckDB Rust bindings                               |
| Configuration     | serde + toml                                       |
| CLI               | clap                                               |
| Unit tests        | Rust built-in tests / trait-based test doubles      |
| Benchmarks        | Criterion                                          |
| Compression       | zstd                                               |
| FX FIX            | reviewed Rust FIX implementation or approved FFI    |
| Options analytics | Rust pricing kernels or approved QuantLib FFI       |
| Metrics           | prometheus                                         |
| Tracing           | OpenTelemetry Rust                                 |
| Fuzzing           | cargo-fuzz                                         |
| Crypto/TLS        | RustCrypto / ring / rustls                         |
| EVM signing       | reviewed alloy/k256 components or external signer   |

Cargo's lockfile, target directory, features, and cross-platform toolchain integration make it appropriate for reproducible Linux/macOS development. ([Cargo][8])

---

# 35. What I would *not* make mandatory

I would avoid making these core requirements:

```text
Qt
gRPC
Kafka
RabbitMQ
NATS
Redis
Arrow
Python
Java
Node.js
```

These refer to optional integrations, not the selected Rust production language. Some can be useful.

But the core engine should have minimal dependency surface.

For example Redis may still be useful for:

```text
control-plane notifications
job status
distributed coordination
```

but should not be required for:

```text
position state
order state
strategy execution
```

---

# 36. Plugin architecture

This is an important one.

You might be tempted to expose:

```rust
trait ExchangePlugin { /* first-party in-process contract */ }
```

Do not expose that trait through a `.so`/`.dylib` as the public third-party plugin ABI.

Rust compiler versions, flags, dependency versions, and target architectures do not provide a stable public Rust ABI.

Use:

## Versioned C ABI

Something like conceptually:

```rust
unsafe extern "C" fn cipher_plugin_init() -> *const CipherPluginV1;
```

with:

```text
opaque handles
function tables
explicit ABI version
explicit structure sizes
```

Then provide a nice:

```text
jesse-plugin-sdk.rs
```

that wraps the C ABI in modern Rust.

Internally, first-party modules can use Rust directly.

---

# 37. Plugin types

Eventually:

```text
StrategyPlugin
VenuePlugin
MarketDataPlugin
RiskPlugin
IndicatorPlugin
ExecutionPlugin
NotificationPlugin
SignerPlugin
```

Each plugin publishes:

```text
ABI version
plugin version
capabilities
configuration schema
```

This makes adding exchanges much easier.

---

# 38. Build environment across Arch / Ubuntu / macOS

Use exactly the same top-level development commands everywhere.

For example:

```bash
cargo fetch --locked
cargo build --workspace --locked
cargo test --workspace --locked
```

Commit `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `rustfmt.toml`, and `clippy.toml`. Ignore `target/` and local editor settings.

---

# 39. Build profiles and quality targets

Use Cargo's development, test, and release profiles, with thin LTO in release. Provide documented CI targets for formatting, Clippy, tests, coverage, AddressSanitizer/ThreadSanitizer where supported, benchmarks, and cargo-fuzz smoke. Pin the stable toolchain and use a separate dated nightly only for sanitizer/fuzz capabilities that require it.

---

# 40. Toolchain baseline

Pin Rust 1.100.0 and edition 2024 in `rust-toolchain.toml` and workspace package metadata. Use the standard library and locked crates consistently on Ubuntu and macOS. Rust edition 2024 defines the language baseline; optional nightly features are confined to explicit sanitizer/fuzz jobs and never required for production builds. ([Rust editions][9])

---

# 41. Developer UX

One command:

```bash
./tools/bootstrap.sh
```

should verify:

```text
Rust 1.100.0
Cargo
rustfmt
Clippy
Python 3.10+ for oracle/tooling only
```

It does not silently mutate the OS. Missing components produce OS-specific package guidance or `rustup toolchain install` / `rustup component add` commands.

---

# 42. rust-analyzer everywhere

Use rust-analyzer against the root Cargo workspace in Zed, VS Code, Neovim, Emacs, and other editors with Language Server Protocol support. Cargo supplies target and dependency information directly, so no generated compilation database is needed.

---

# 43. Rust style

I would adopt a clear house style rather than blindly using Google's entire guide.

Suggested conventions:

```text
modules         snake_case
struct/enum     PascalCase
traits          PascalCase
functions       snake_case
variables       snake_case
constants       SCREAMING_SNAKE_CASE
files           snake_case.rs
```

For example:

```rust
pub struct OrderManager {
    order_store: OrderStore,
}

impl OrderManager {
    pub fn submit_order(&mut self, request: &OrderRequest) -> Result<OrderId, OrderError> {
        self.order_store.submit(request)
    }
}
```

---

# 44. Rust coding rules

I would enforce:

### Ownership

Prefer owned values, `Box<T>` for explicit heap ownership, and borrowing with lifetimes. Use `Arc<T>` only where ownership truly is shared, and avoid manual memory management.

### Error handling

Expected runtime failures return `Result<T, Error>`, including order rejection, disconnection, invalid symbols, and insufficient margin. Panics indicate programmer bugs or unrecoverable invariant failures and never represent normal order-state control flow.

### Types

Prefer enums, `Option<T>`, `Result<T, E>`, `&str`, slices, `Vec<T>`, and explicit time-domain types. Use trait objects only at genuine dynamic boundaries.

### Modules

Keep implementation details private and export deliberate public types from `lib.rs`. Avoid wildcard imports in public interfaces.

### Dependencies

Declare direct dependencies in each package manifest and do not rely on transitive crates.

### Interfaces

Prefer composition.

Use runtime inheritance at real polymorphic boundaries:

```text
VenueAdapter
Strategy
Clock
Signer
PersistenceBackend
```

Not for every domain concept.

---

# 45. Formatting

Single canonical formatter:

**rustfmt**

Commit `.rustfmt`.

CI should run:

```bash
rustfmt --dry-run --Werror
```

No style arguments in code review.

The formatter decides.

---

# 46. Static analysis

Use:

**Clippy**

Important classes of checks:

```text
bugprone-*
performance-*
modernize-*
readability-* selected
cppcoreguidelines-* selected
cert-* selected
```

Don't enable every check blindly.

You will otherwise get thousands of low-value warnings.

---

# 47. Compiler warnings

For your code:

```text
-Wall
-Wextra
-Wpedantic
-Wshadow
-Wconversion
-Wsign-conversion
-Wformat=2
```

Evaluate additional warnings individually.

Use warnings-as-errors in CI for **your own targets**, but don't make third-party headers fail compilation.

---

# 48. Testing architecture

This rewrite succeeds or fails based on its **parity harness**.

Before writing the new implementation, turn the old Jesse into your behavioral oracle.

For each fixture:

```text
same candles
same strategy
same configuration
same fees
same starting balance
```

run:

```text
Python Jesse
      VS
Rust Jesse
```

Compare:

```text
orders
order timestamps
fills
fill timestamps
positions
balances
fees
PnL
liquidation
closed trades
metrics
indicator values
```

---

# 49. Golden tests

The current Jesse test corpus already exercises many tricky areas such as:

* partial fills;
* stop loss/take profit;
* reduce-only behavior;
* position lifecycle;
* leverage;
* insufficient margin;
* liquidation;
* multi-instrument replay;
* sparse timestamps;
* portfolio valuation.

Those tests are much more valuable than simply translating Python functions.

Build stable fixtures from them.

Example:

```text
fixtures/
└── futures/
    └── isolated_liquidation_long/
        ├── candles.parquet
        ├── config.json
        ├── strategy.json
        └── expected.json
```

---

# 50. Property/invariant tests

Beyond golden outputs:

```text
filled_qty <= requested_qty

reduce_only order cannot increase exposure

available cash cannot become negative
unless margin rules explicitly allow it

ledger debits == ledger credits

event timestamps never move backwards

same simulation seed -> same result

cancelled order cannot fill
unless venue semantics prove race already occurred

closed position qty == 0
```

These catch entire categories of bugs.

---

# 51. Indicator rewrite

You effectively have two sources today:

```text
Python indicator implementations
+
jesse-rust accelerated kernels
```

The Rust project already separates implementations into categories such as moving averages, oscillators, trend, statistical, volume, bands, candle operations, etc.

I would absorb these into:

```text
libs/indicators/
├── moving_average/
├── momentum/
├── volatility/
├── volume/
├── trend/
├── statistics/
└── candle/
```

For every indicator:

```text
Python/Rust reference vectors
        ↓
Rust implementation
        ↓
numerical tolerance test
```

No indicator is considered migrated until it has numerical parity tests.

---

# 52. Performance benchmarks must exist before optimization

Create representative benchmarks such as:

```text
single symbol, 5 years of 1m candles

100 symbols with sparse timestamps

1 million order lifecycle transitions

10 million indicator samples

high-frequency order-book updates

100 parallel backtests

optimization with N independent trials
```

Track:

```text
events/sec
bars/sec
allocations/event
memory usage
p50 callback latency
p99 callback latency
backtest wall-clock performance
startup time
```

Criterion is appropriate for microbenchmarks.

---

# 53. Optimization/research architecture

Do not embed a large distributed computation framework into the engine.

Define:

```rust
struct OptimizationTrial {
    params: ParameterSet,
    seed: u64,
}
```

Then:

```text
Scheduler
   ├─ Worker Process 1
   ├─ Worker Process 2
   ├─ Worker Process 3
   └─ Worker Process N
```

Each worker runs an isolated engine instance.

Process isolation is very valuable for research workloads:

* leaked strategy state cannot contaminate another trial;
* crash affects one trial;
* memory is reclaimed on process exit;
* easy CPU affinity.

---

# 54. ML support

I would **not** make ML framework selection part of the core rewrite.

Create interfaces:

```text
FeatureRecorder
ModelTrainer
ModelInference
```

and first support:

```text
ONNX Runtime inference
```

Then training can initially remain outside the engine if necessary.

For example:

```text
Jesse research output
        ↓
Parquet
        ↓
Python / sklearn / XGBoost / PyTorch
        ↓
ONNX
        ↓
Rust inference
```

This keeps the trading runtime lean while maintaining excellent ML interoperability.

---

# 55. API compatibility

The engine rewrite and dashboard rewrite are separate decisions.

I would preserve the useful existing:

```text
REST JSON
WebSocket event
session/report
```

contracts where practical.

Create:

```text
Legacy API adapter
        ↓
New control commands
```

instead of contaminating the engine with old endpoint semantics.

Then you can introduce:

```text
/api/v2/
```

cleanly later.

---

# 56. Migration sequence

This is the order I would follow.

## Phase 0 — Freeze the specification

Before Rust implementation:

* pin an exact Jesse commit;
* record current feature matrix;
* extract golden tests;
* capture representative backtests;
* record REST/WS contracts worth preserving;
* document numerical behaviors;
* document known bugs that **should not** become compatibility requirements.

Deliver:

```text
COMPATIBILITY.md
BEHAVIOR.md
fixtures/
golden/
```

---

## Phase 1 — Project foundation

Implement:

```text
Cargo
Cargo
CI
rustfmt
Clippy
core types
IDs
errors
clock
exact numeric types
typed configuration
```

Gate:

```text
Arch
Ubuntu
macOS
Rust 1.100.0 / edition 2024
```

all build and test the workspace.

---

## Phase 2 — Instruments + accounting

Implement:

```text
Asset
Currency
Instrument
Spot
Perpetual
Future
FX-ready instrument
Option-ready instrument
Ledger
Money
Price
Quantity
```

This has to happen early.

Otherwise crypto assumptions will leak throughout the new project again.

---

## Phase 3 — Event engine

Implement:

```text
Event
Sequencer
Session
SimClock
RealClock
TimerScheduler
bounded queues
deterministic event dispatch
```

Gate:

> replaying one event file produces byte-for-byte deterministic state.

---

## Phase 4 — Market data

Implement:

```text
Trade
Quote
Book
Bar
timeframe aggregation
sparse timelines
historical loader
Parquet
DuckDB query support
```

Test gaps/holidays immediately.

Do not optimize only for 24/7 crypto data.

---

## Phase 5 — Execution + portfolio + risk

Implement:

```text
Order
Fill
OMS
Portfolio
Position
Ledger
fees
margin
leverage
reduce-only
liquidation
risk checks
```

Get spot and perpetual/futures parity.

---

## Phase 6 — Strategy runtime

Implement:

```text
Strategy
StrategyContext
SimpleStrategy
parameters
multi-instrument access
timers
logging
chart annotations
```

Then port representative Jesse strategies.

---

## Phase 7 — Backtesting parity

Implement:

```text
historical event source
fill simulator
fees
funding
margin
liquidation
slippage
latency
reporting
```

Run old/new Jesse side-by-side.

This is the first major parity checkpoint.

---

## Phase 8 — Indicators

Port:

```text
jesse-rust
+
remaining Python indicators
```

with numerical golden vectors.

At this point Rust is no longer required.

---

## Phase 9 — Research capabilities

Implement:

```text
benchmark
optimization
Monte Carlo
significance testing
candle pipelines
research API
ML interfaces
```

---

## Phase 10 — Control plane

Implement:

```text
apid
REST
WebSocket
authentication
PostgreSQL repositories
session management
dashboard compatibility
```

---

## Phase 11 — CEX live trading

Do **one venue first**.

Not ten.

Build the generic infrastructure while implementing one high-quality adapter:

```text
REST
WS
reconnect
snapshot/delta
rate limits
precision
order lifecycle
position sync
balance sync
reconciliation
clock drift
idempotency
```

Once that adapter is excellent, the second venue validates your abstraction.

---

## Phase 12 — Paper + shadow trading

Before execution is allowed:

```text
Real market feeds
+
Real account feeds
+
Rust strategy
-
order transmission
```

Generate hypothetical orders and compare them with expected behavior.

Very useful for finding divergence.

---

## Phase 13 — FX pilot

Implement:

```text
FX calendars
multi-currency accounting
pip/lot semantics
rollover
QuickFIX adapter
one FX broker/provider
```

This is the first major validation that the domain isn't crypto-specific.

---

## Phase 14 — Options pilot

Implement:

```text
OptionSpec
option chains
exercise/assignment
expiry
Greeks
QuantLib integration
multi-leg portfolio
```

Use one options venue such as a crypto-options venue first if that fits your intended ecosystem.

---

## Phase 15 — DEX pilot

Then implement:

```text
chain events
RPC
nonce management
gas
signing
transaction lifecycle
reorg handling
AMM pricing
one protocol
```

Only after CEX OMS/portfolio/risk are mature.

---

# 57. Architecture Decision Records

I would require ADRs from day one.

For example:

```text
ADR-0001  Modular Monolith
ADR-0002  Single-Writer Session State
ADR-0003  Exact Numeric Representation
ADR-0004  Event Ordering
ADR-0005  Multi-Currency Ledger
ADR-0006  Instrument Model
ADR-0007  Plugin ABI
ADR-0008  Historical Data Storage
ADR-0009  Live Recovery and Reconciliation
ADR-0010  Venue Capability Model
ADR-0011  DEX Execution Model
ADR-0012  Options Domain Model
ADR-0013  API Compatibility Strategy
```

The reason is not bureaucracy.

Trading-engine decisions have long-term consequences, and six months later somebody needs to know **why** a particular invariant exists.

---

# 58. Repository rules I would enforce

Every library gets:

```text
Cargo.toml
src/lib.rs
src/<private modules>/
tests/
```

Example:

```text
libs/execution/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── order.rs
│   ├── order_manager.rs
│   └── venue.rs
└── tests/
    ├── order.rs
    └── order_manager.rs
```

No generic:

```text
utils.rs
helpers.rs
common.rs
misc.rs
```

dumping grounds.

The current Jesse has accumulated large helper/service modules; the new codebase should actively prevent that pattern.

---

# 59. CI matrix

At minimum:

| OS             | Toolchain        | Purpose                         |
| -------------- | ---------------- | ------------------------------- |
| Ubuntu         | Rust 1.100.0     | primary Linux gate              |
| macOS ARM64    | Rust 1.100.0     | Apple Silicon                   |
| macOS x86_64   | Rust 1.100.0     | optional compatibility          |
| Arch container | Rust 1.100.0     | rolling distribution detection  |

Separate jobs:

```text
format
static-analysis
unit
integration
parity
asan
ubsan
tsan
fuzz-smoke
benchmark-regression
release-build
```

Do not run every expensive test for every trivial commit, but run the complete matrix before release.

---

# 60. Release engineering

Produce:

```text
jesse
traderd
researchd
apid
```

as self-contained binaries/packages.

Targets:

```text
Linux x86_64
Linux ARM64
macOS ARM64
macOS x86_64 if still required
```

I'd make Docker deployment optional rather than mandatory for developers.

Local:

```text
native binary
```

Production:

```text
Docker/container
or systemd service
```

---

# 61. Dependency reproducibility

Commit:

```text
Cargo.toml
Cargo.lock
rust-toolchain.toml
```

Do not rely on developers having:

```text
/usr/lib/libfoo.so
```

at arbitrary versions.

The only significant system-level dependencies should ideally be:

```text
Rust toolchain
Cargo
OS SDK for selected native FFI dependencies
```

Everything else gets versioned through the package layer.

---

# 62. Licensing

Jesse itself is MIT licensed, which gives substantial freedom to modify/rewrite/reuse the project subject to the MIT license conditions. ([GitHub][1])

I would maintain:

```text
LICENSE
NOTICE/THIRD_PARTY_LICENSES
SBOM
dependency license scan
```

If you copy substantial portions of existing source rather than merely replicate behavior, preserve the required copyright/license notices.

---

# 63. Things I would explicitly forbid

This list is important.

**Do not:**

* translate Python files one-for-one;
* recreate the global `store`;
* create another global config singleton;
* use `double` for authoritative money;
* combine ORM models with domain objects;
* make every exchange derive from one massive `Exchange` base class;
* assume one quote currency;
* assume 24/7 markets;
* assume one strategy = one symbol;
* assume every execution venue is an order book;
* expose Rust standard-library types or compiler-specific ABI across the public plugin C ABI;
* persist every market tick synchronously to PostgreSQL;
* put Redis/Kafka in the strategy hot path;
* use multithreading everywhere just because Rust supports it;
* optimize before creating benchmarks;
* implement DEX signing primitives yourself;
* let a dashboard/API crash kill trading sessions.

---

# 64. Target quality attributes

If I wrote the project's architectural quality requirements, they'd look roughly like this:

| Attribute           | Target design                                            |
| ------------------- | -------------------------------------------------------- |
| **Correctness**     | Strong types, exact accounting, validated state machines |
| **Determinism**     | Single-writer engine, deterministic sequencing           |
| **Availability**    | Control plane separated from trading                     |
| **Reliability**     | Journaling, snapshots, reconciliation, idempotency       |
| **Recoverability**  | Replay + venue reconciliation                            |
| **Security**        | Isolated secrets/signers, least privilege, TLS           |
| **Performance**     | Native arrays, async I/O, no hot-path DB                 |
| **Scalability**     | Parallel independent sessions/workers                    |
| **Testability**     | Simulated clock, venue, market data, deterministic seeds |
| **Extensibility**   | Instrument model + capability adapters + plugin ABI      |
| **Portability**     | Cargo/Cargo, no Linux assumptions in core                |
| **Observability**   | Structured logs, metrics, traces                         |
| **Maintainability** | Explicit modules and dependency direction                |
| **Auditability**    | Event journal and order lifecycle                        |
| **Operability**     | Health/readiness, config validation, kill switches       |

---

# 65. The architectural core I would commit to before writing most code

If I reduce everything above to **10 decisions**, they are:

1. **Rust edition 2024 modular monolith**, not microservices.
2. **Same trading engine for backtest/paper/live.**
3. **Timestamp/event-driven simulation from day one.**
4. **Single-writer state per trading session.**
5. **No global mutable runtime state.**
6. **Exact, strongly typed multi-currency accounting.**
7. **Instrument ≠ Venue ≠ Execution Mechanism.**
8. **OMS, portfolio, ledger, and risk are separate domains.**
9. **Adapters use capabilities; DEX is not faked as a CEX.**
10. **Behavioral parity tests against Python Jesse drive the migration.**

---

# 66. Recommended concrete technology stack

If I were starting the repository today, my initial `README` technology section would effectively be:

```text
Language:
    Rust edition 2024

Build:
    Cargo
    Cargo.lock
    rust-toolchain.toml

Trading/network:
    Tokio
    reqwest
    tokio-tungstenite
    rustls
    serde_json / reviewed simd-json

Control plane:
    Axum

Database:
    PostgreSQL
    sqlx

Historical/research data:
    arrow-rs / parquet
    DuckDB Rust bindings

Logging:
    project structured logger
    std::fmt

Configuration:
    serde / toml

CLI:
    clap

Testing:
    Rust built-in tests
    trait-based test doubles
    Criterion
    cargo-fuzz
    ASan / TSan / Miri where supported

FX:
    reviewed Rust FIX implementation or approved QuickFIX FFI

Options:
    Rust pricing kernels or approved QuantLib FFI

Observability:
    prometheus
    OpenTelemetry

Packaging:
    Cargo packages and lockfiles
```

---

# 67. One change I consider especially important

The current project evolved from crypto trading, so concepts such as candles, exchange, spot/futures, quote assets and crypto-style continuous time naturally dominate parts of the architecture.

For your future requirements, I would change the conceptual center of Jesse from:

> **crypto backtesting framework**

to:

> **multi-asset trading and research engine**

with crypto simply being the first fully implemented asset class.

Then the progression:

```text
CEX Spot
     ↓
Crypto Perpetual/Futures
     ↓
FX
     ↓
Options
     ↓
DEX
```

does not require rewriting the engine every time.

---

# 68. What I would do first

Before implementing indicators, exchange clients, HTTP APIs, or optimization, I would build this vertical slice:

```text
Instrument
   ↓
Market Event
   ↓
Event Engine
   ↓
Strategy
   ↓
Order Intent
   ↓
OMS
   ↓
Simulated Venue
   ↓
Fill
   ↓
Portfolio
   ↓
Ledger
   ↓
Metrics
```

Then run **one tiny Jesse strategy** against a small deterministic candle fixture and prove that the resulting:

```text
orders
fills
position
balance
fees
PnL
```

match the existing Python implementation.

Once that works, you have the skeleton on which almost the entire rewrite can be built.

The most important principle is that **the old Jesse repository becomes the reference implementation and test oracle—not the architectural blueprint for the new codebase.**

# 69. Implementation-readiness refinements

The implementation-ready planning baseline refines this report through the following authoritative additions:

- `docs/spec/` contains concrete normative event/watermark, order, accounting, fill, margin, bar, time and numerical contracts.
- `docs/adr/` records canonical-first/early venue delivery, explicit durability profiles, watermark boundaries, central allocation/netting and measured deterministic scaling.
- `architecture/implementation-readiness.md`, `architecture/schema-artifact-catalog.md` and `delivery/first-vertical-slice.md` define the first implementation artifacts and vertical slice.
- `architecture/performance-objectives.md`, `architecture/scaling-and-partitioning.md`, `architecture/simulation-calibration.md`, `architecture/high-availability-and-disaster-recovery.md` and `architecture/low-latency-live.md` own the additional production/performance requirements.
- `libs/portfolio-construction.md`, `libs/execution/algorithms.md`, `libs/transaction-cost/analysis-and-feedback.md`, `libs/risk/scenario-and-portfolio-risk.md`, `libs/model-governance.md`, `libs/alternative-data.md`, `libs/storage/continuous-ingestion-and-compaction.md`, `libs/scheduler/distributed-and-data-locality.md` and `apps/dashboard.md` add the missing professional-platform layers.
- `architecture/implementation-gap-matrix.md` is the completeness ledger linking every review conclusion to tests, benchmarks, calibration, runbooks and release evidence.

Implementation proceeds canonical-first with an early real-feed/paper/shadow venue slice. Accelerated replay is admitted per workload only after eligibility analysis and differential proof. Numeric performance objectives are established on named hardware before optimized paths are promoted.

[1]: https://github.com/jesse-ai/jesse/blob/master/setup.py "https://github.com/jesse-ai/jesse/blob/master/setup.py"
[2]: https://github.com/quickfix/quickfix "https://github.com/quickfix/quickfix"
[3]: https://github.com/lballabio/QuantLib "https://github.com/lballabio/QuantLib"
[4]: https://docs.rs/duckdb "https://docs.rs/duckdb"
[5]: https://docs.rs/sqlx "https://docs.rs/sqlx"
[6]: https://docs.rs/tokio-tungstenite "https://docs.rs/tokio-tungstenite"
[7]: https://docs.rs/axum "https://docs.rs/axum"
[8]: https://doc.rust-lang.org/cargo/ "https://doc.rust-lang.org/cargo/"
[9]: https://doc.rust-lang.org/edition-guide/rust-2024/index.html "Rust 2024 edition"
