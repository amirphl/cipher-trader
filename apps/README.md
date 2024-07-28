# Applications plan

Applications are thin composition roots. They parse startup configuration, instantiate approved adapters and libraries, supervise lifecycles, and translate process signals into commands. Business rules remain in libraries.

| Application | Responsibility | Forbidden responsibility |
| --- | --- | --- |
| `jesse` | User CLI and local service orchestration | Trading logic or direct database mutation |
| `traderd` | Live, paper, and shadow session host | Dashboard serving or research scheduling |
| `researchd` | Research job coordinator and worker supervision | In-process execution of untrusted trials |
| `apid` | REST/WebSocket control plane and static/frontend delivery | Ownership of live trading state |
| `workerd` | Optional isolated research/feature task executor | Scheduling policy or coordinator database mutation |
| `recorderd` | Optional raw/normalized append-only event recorder | Strategy processing or silent-loss recovery |
| `dashboard` | Research/operator frontend over public authenticated APIs | Domain business rules or direct session/repository mutation |

All services expose version/build identity, structured startup/shutdown events, health, explicit exit codes and configuration validation. The frontend exposes build/API compatibility and accessibility/health diagnostics appropriate to its deployment. Production packaging may ship components separately or in one bundle while preserving failure domains.

Services depend on libraries/adapters through composition. The dashboard depends only on versioned public REST/WS contracts and authenticated commands. Services do not export reusable domain headers. Startup integration tests verify missing dependencies, incompatible plugins/models/schemas, locked configuration, graceful shutdown and process restart. Frontend/service outages cannot terminate or apply unbounded backpressure to trading.
