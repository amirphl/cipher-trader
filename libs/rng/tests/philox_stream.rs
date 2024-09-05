use cipher_rng::{
    AddressableStream, Philox4x32_10, StreamKey, TransformVersion, standard_normal, uniform_53,
    uniform_uint64,
};

#[test]
fn philox_matches_published_and_frozen_answers() {
    assert_eq!(
        Philox4x32_10::draw([0; 4], [0; 2]),
        [0x6627e8d5, 0xe169c58d, 0xbc57ac4c, 0x9b00dbd8]
    );
    let vectors = [
        (0, [0x0598de3a, 0x98d2802e]),
        (1, [0x5f027b1e, 0xb2571bcc]),
        (u64::from(u32::MAX), [0x692858e1, 0xf906bbe0]),
        (u64::from(u32::MAX) + 1, [0x40dc5355, 0x4962507b]),
        (u64::MAX, [0x917bce08, 0xbfd2df9c]),
    ];
    for (index, expected) in vectors {
        let output = Philox4x32_10::draw([index as u32, (index >> 32) as u32, 0, 0], [1, 2]);
        assert_eq!(output[..2], expected, "index {index}");
    }
}

#[test]
fn indexed_access_is_independent_of_cursor_scheduling() {
    let key = StreamKey {
        root_seed: 42,
        experiment: "experiment",
        trial: "trial",
        label: "fill-model",
    };
    let first = AddressableStream::new(key).unwrap();
    let second = AddressableStream::new(key).unwrap();
    assert_eq!(first.at(0).unwrap(), second.at(0).unwrap());
    first.at(100).unwrap();
    assert_eq!(second.cursor(100).unwrap(), first.at(100).unwrap());
    assert_ne!(
        AddressableStream::new(StreamKey {
            label: "other",
            ..key
        })
        .unwrap()
        .at(0)
        .unwrap(),
        first.at(0).unwrap()
    );
    assert_eq!(
        first.at(0x1_0000_0000).unwrap(),
        AddressableStream::new(key)
            .unwrap()
            .at(0x1_0000_0000)
            .unwrap()
    );
}

#[test]
fn stream_key_rejects_unencodable_oversized_labels() {
    let oversized = "x".repeat(cipher_core::MAX_CANONICAL_PAYLOAD + 1);
    let result = AddressableStream::new(StreamKey {
        root_seed: 1,
        experiment: "experiment",
        trial: "trial",
        label: &oversized,
    });
    assert_eq!(
        result.unwrap_err().code(),
        cipher_core::ErrorCode::CapacityExceeded
    );
}

#[test]
fn transforms_are_versioned_and_validate_ranges() {
    let words = Philox4x32_10::draw([7, 0, 0, 0], [1, 2]);
    assert_eq!(TransformVersion::UNIFORM_53, "uniform53/v1");
    assert_eq!(TransformVersion::STANDARD_NORMAL, "box-muller-cos/v1");
    assert_eq!(uniform_53(u64::from(words[0])).1, u64::from(words[0]));
    let uniform = uniform_uint64(0x8000_0000_0000_0000, u64::from(words[0])).unwrap();
    assert!(uniform < 0x8000_0000_0000_0000);
    assert!(uniform_uint64(0, u64::from(words[0])).is_err());
    let normal = standard_normal(words);
    assert!(normal[0].is_finite());
    assert!(normal[1].is_finite());
}
