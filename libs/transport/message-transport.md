# Message-transport abstraction submodule plan

Define a versioned message transport port with connection/lifecycle, bounded send/receive, delivery/order guarantees, health, backpressure and peer capability metadata. Initial implementations are in-process and Unix-domain socket transports.

The abstraction supports optional future Aeron/Aeron Archive without making Aeron mandatory or leaking its API. Conformance runs identical ordering, disconnect, saturation and recovery scenarios for every implementation. Transport guarantees are never mistaken for exactly-once domain transitions.
