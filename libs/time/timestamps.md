# Timestamp-domain submodule plan

Own `exchange_event`, `gateway_receive`, `normalized` and monotonic `local_receive` timestamp meanings, precision, optionality and ordering suitability. Source adapters preserve raw precision and flag synthesized or absent values rather than fabricating certainty.

Normalization records conversion source, offset and uncertainty. Kernel/NIC hardware timestamps can populate a typed receive source later without changing event contracts. Tests cover precision loss, cross-domain misuse, monotonicity and serialization round trips.
