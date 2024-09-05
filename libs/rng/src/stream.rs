use crate::Philox4x32_10;
use cipher_core::{CanonicalWriter, Result, sha256};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StreamKey<'a> {
    pub root_seed: u64,
    pub experiment: &'a str,
    pub trial: &'a str,
    pub label: &'a str,
}

#[derive(Clone, Copy, Debug)]
pub struct AddressableStream {
    key: [u32; 2],
}

impl AddressableStream {
    pub fn new(key: StreamKey<'_>) -> Result<Self> {
        let mut writer = CanonicalWriter::new();
        writer.u64(key.root_seed);
        writer.text(key.experiment)?;
        writer.text(key.trial)?;
        writer.text(key.label)?;
        let digest = sha256(writer.bytes());
        Ok(Self {
            key: [
                u32::from_le_bytes(digest.bytes()[0..4].try_into().expect("fixed digest slice")),
                u32::from_le_bytes(
                    digest.bytes()[8..12]
                        .try_into()
                        .expect("fixed digest slice"),
                ),
            ],
        })
    }

    pub fn at(&self, logical_index: u64) -> Result<u64> {
        let output = Philox4x32_10::draw(
            [logical_index as u32, (logical_index >> 32) as u32, 0, 0],
            self.key,
        );
        Ok(u64::from(output[0]) | (u64::from(output[1]) << 32))
    }

    pub fn cursor(&self, logical_index: u64) -> Result<u64> {
        self.at(logical_index)
    }
}
