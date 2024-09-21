use cipher_core::{CorrelationId, ErrorCode, SessionId};
use cipher_event::{
    EventEnvelope, EventKind, SchemaDescriptor, SchemaField, SchemaRegistry, Watermark,
};
use cipher_time::{ExchangeEventTime, TimeQuality, TimeUnit};

fn descriptor(version: u32, required_quantity: bool, optional_note: bool) -> SchemaDescriptor {
    let mut fields = vec![
        SchemaField {
            number: 1,
            name: "order_id".into(),
            required: true,
        },
        SchemaField {
            number: 2,
            name: "quantity".into(),
            required: required_quantity,
        },
    ];
    if optional_note {
        fields.push(SchemaField {
            number: 3,
            name: "note".into(),
            required: false,
        });
    }
    SchemaDescriptor {
        id: "cipher.order".into(),
        version,
        owner: "execution".into(),
        canonical_encoding: "canonical-v1".into(),
        max_size: 1024,
        max_depth: 8,
        unknown_fields: false,
        fields,
    }
}

#[test]
fn envelope_encodes_taxonomy_and_optional_timestamp_metadata() {
    let envelope = EventEnvelope {
        schema_id: "cipher.trade".into(),
        schema_version: 1,
        kind: EventKind::Fact,
        session_id: SessionId::parse("00112233-4455-6677-8899-aabbccddeeff").unwrap(),
        correlation_id: CorrelationId::parse("10112233-4455-6677-8899-aabbccddeeff").unwrap(),
        causation_id: None,
        ingestion_sequence: 7,
        exchange_event_time: Some(ExchangeEventTime::new(
            10,
            TimeUnit::Milliseconds,
            TimeQuality::Exact,
        )),
        gateway_receive_time: None,
        normalized_time: None,
        local_receive_monotonic: None,
        watermark: Some(Watermark {
            normalized_time_ns: 100,
            sequence: 2,
        }),
        heartbeat: None,
        provenance: vec![],
    };
    let bytes = envelope.canonical_bytes().unwrap();
    assert!(!bytes.is_empty());
    assert_eq!(&bytes[..4], &[12, 0, 0, 0]);
    let oversized = EventEnvelope {
        schema_id: "x".repeat(cipher_core::MAX_CANONICAL_PAYLOAD + 1),
        ..envelope.clone()
    };
    assert_eq!(
        oversized.canonical_bytes().unwrap_err().code(),
        cipher_core::ErrorCode::CapacityExceeded
    );
    assert!(
        EventEnvelope {
            provenance: vec![0; 4097],
            ..envelope
        }
        .canonical_bytes()
        .is_err()
    );
}

#[test]
fn registry_rejects_duplicates_capacity_and_required_field_changes() {
    let mut registry = SchemaRegistry::<1>::new();
    let initial = descriptor(1, true, false);
    registry.register_schema(initial.clone()).unwrap();
    assert_eq!(
        registry
            .register_schema(initial.clone())
            .unwrap_err()
            .code(),
        ErrorCode::DuplicateId
    );
    assert!(SchemaRegistry::<8>::check_compatibility(&initial, &descriptor(2, true, true)).is_ok());
    assert_eq!(
        SchemaRegistry::<8>::check_compatibility(&initial, &descriptor(3, false, false))
            .unwrap_err()
            .code(),
        ErrorCode::IncompatibleSchema
    );
    assert!(
        SchemaRegistry::<8>::check_compatibility(&initial, &descriptor(1, true, false)).is_err()
    );
    assert_eq!(
        registry.lookup("cipher.order", 1).unwrap().owner,
        "execution"
    );
    assert_eq!(
        registry
            .register_schema(descriptor(2, true, true))
            .unwrap_err()
            .code(),
        ErrorCode::CapacityExceeded
    );
}

#[test]
fn evolution_preserves_field_identities_and_only_adds_optional_fields() {
    let base = descriptor(1, true, false);
    for change in 0..4 {
        let mut candidate = descriptor(2, true, true);
        match change {
            0 => candidate.fields[2].required = true,
            1 => candidate.fields[0].name = "replacement".into(),
            2 => candidate.fields[2].number = 1,
            _ => candidate.fields[2].name = "quantity".into(),
        }
        assert!(SchemaRegistry::<2>::check_compatibility(&base, &candidate).is_err());
    }
}

#[test]
fn rejected_descriptor_does_not_consume_registry_capacity() {
    let mut registry = SchemaRegistry::<1>::new();
    let mut bad = descriptor(1, true, false);
    bad.fields[0].number = 0;
    assert!(registry.register_schema(bad).is_err());
    registry
        .register_schema(descriptor(1, true, false))
        .unwrap();
}

#[test]
fn registration_checks_neighboring_versions_in_either_order() {
    let v1 = descriptor(1, true, false);
    let mut v2 = descriptor(2, true, true);
    v2.fields[2].required = true;
    for (first, second) in [(v1.clone(), v2.clone()), (v2, v1)] {
        let mut registry = SchemaRegistry::<2>::new();
        registry.register_schema(first).unwrap();
        let version = second.version;
        assert!(registry.register_schema(second).is_err());
        assert!(registry.lookup("cipher.order", version).is_none());
    }
}
