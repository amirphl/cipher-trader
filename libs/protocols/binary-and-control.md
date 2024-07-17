# Binary feed and control protocol submodule plan

Plan SBE, Protobuf and MessagePack schema/codec adapters plus future FAST, ITCH, OUCH and proprietary multicast decoders. Every codec enforces length/range bounds and reports schema ID/version.

SBE targets measured hot paths; Protobuf favors evolvable services/durable events; MessagePack favors compact local control. Selection remains workload-specific. Golden wire fixtures, cross-version compatibility and fuzzing gate each codec.
