# Compatibility baseline

## Status

IP-00 has one executable oracle fixture at **Gate evidence ready**, pending owner review. This record covers only the behavior exercised by that fixture; it does not claim native engine parity or coverage of other Jesse surfaces.

## Frozen reference

- Reference: Jesse 3.1.1 at commit `44a0ed432fd74133edaf273f3b56100042f564b3`.
- Fixture: `tests/fixtures/legacy/test_on_close_position/v1/`.
- Reference platform and resolved dependency versions: `manifest.json` in that directory.
- License: MIT.

## Behavior classifications

| Surface | Classification | Executable evidence |
| --- | --- | --- |
| `TestOnClosePosition` lifecycle | Required parity | One long entry followed by `on_open_position` take-profit and `on_close_position` closure. |
| Sandbox futures order execution | Required parity | Market buy at 10 and reduce-only limit sell at 12, both executed for quantity 1. |
| Position and wallet accounting | Required parity | PnL 2, zero fees, final wallet balance 10002, and a flat final position. |
| Trade metrics | Required parity | PnL percentage 20, size 10, and holding period 120 seconds. |
| Timestamps and numeric encoding | Required parity | Integer exchange-event milliseconds and canonical decimal strings. |
| Open-order query after closure | Required parity | No remaining open orders; both historical orders remain on the closed trade. |

## Exceptions and limits

No corrected, removed, deferred, or numerical-tolerance behavior is accepted for this fixture. No compatibility exception has been approved. Random UUID/session fields are deliberately excluded from normalized comparison because they are not deterministic trading behavior. Candle volumes are generated once and frozen as inputs. Other strategies, venues, asset classes, APIs, indicators, and failure modes remain unmapped until their own executable fixtures exist.

Any expected-output change requires a reviewable diff and rationale. Verification never regenerates candles or expected output.
