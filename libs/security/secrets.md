# Secret-safe value submodule plan

Define `SecretString`-like values whose default formatting, inspection and serialization produce a redacted marker. Raw access requires an explicit narrow method and cannot be obtained through ordinary stream/format APIs.

Copy/move/lifetime policy is documented, with secure erasure treated as best effort rather than overpromised. Configuration provenance reports secret source names but not values. Compile-time/API tests ensure common logging, exception and structured-output paths redact.
