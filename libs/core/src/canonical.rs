use crate::{Error, ErrorCode, ErrorDomain, Result, make_error};

pub const MAX_CANONICAL_PAYLOAD: usize = 16 * 1024 * 1024;

#[derive(Default)]
pub struct CanonicalWriter {
    output: Vec<u8>,
}

impl CanonicalWriter {
    #[must_use]
    pub const fn new() -> Self {
        Self { output: Vec::new() }
    }

    pub fn u8(&mut self, value: u8) {
        self.output.push(value);
    }

    pub fn boolean(&mut self, value: bool) {
        self.u8(u8::from(value));
    }

    pub fn u16(&mut self, value: u16) {
        self.output.extend_from_slice(&value.to_le_bytes());
    }

    pub fn u32(&mut self, value: u32) {
        self.output.extend_from_slice(&value.to_le_bytes());
    }

    pub fn u64(&mut self, value: u64) {
        self.output.extend_from_slice(&value.to_le_bytes());
    }

    pub fn i64(&mut self, value: i64) {
        self.output.extend_from_slice(&value.to_le_bytes());
    }

    pub fn write_bytes(&mut self, value: &[u8]) -> Result<()> {
        if value.len() > MAX_CANONICAL_PAYLOAD {
            return Err(parse_error(
                ErrorCode::CapacityExceeded,
                "canonical bytes exceed maximum payload",
            ));
        }
        self.u32(value.len() as u32);
        self.output.extend_from_slice(value);
        Ok(())
    }

    pub fn text(&mut self, value: &str) -> Result<()> {
        if value.len() > MAX_CANONICAL_PAYLOAD {
            return Err(parse_error(
                ErrorCode::CapacityExceeded,
                "canonical text exceeds maximum payload",
            ));
        }
        self.u32(value.len() as u32);
        self.output.extend_from_slice(value.as_bytes());
        Ok(())
    }

    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.output
    }

    #[must_use]
    pub fn into_bytes(self) -> Vec<u8> {
        self.output
    }
}

pub struct CanonicalReader<'a> {
    input: &'a [u8],
    offset: usize,
}

impl<'a> CanonicalReader<'a> {
    #[must_use]
    pub const fn new(input: &'a [u8]) -> Self {
        Self { input, offset: 0 }
    }

    pub fn u8(&mut self) -> Result<u8> {
        let value = self
            .input
            .get(self.offset)
            .copied()
            .ok_or_else(|| parse_error(ErrorCode::ParseFailed, "truncated canonical input"))?;
        self.offset += 1;
        Ok(value)
    }

    pub fn boolean(&mut self) -> Result<bool> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(parse_error(
                ErrorCode::ParseFailed,
                "canonical boolean must be zero or one",
            )),
        }
    }

    pub fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.integer::<2>()?))
    }

    pub fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.integer::<4>()?))
    }

    pub fn u64(&mut self) -> Result<u64> {
        Ok(u64::from_le_bytes(self.integer::<8>()?))
    }

    pub fn i64(&mut self) -> Result<i64> {
        Ok(i64::from_le_bytes(self.integer::<8>()?))
    }

    pub fn bytes(&mut self, max_length: usize) -> Result<&'a [u8]> {
        let length = self.u32()? as usize;
        if length > max_length
            || length > MAX_CANONICAL_PAYLOAD
            || self.input.len() - self.offset < length
        {
            return Err(parse_error(
                ErrorCode::ParseFailed,
                "canonical byte length is invalid or truncated",
            ));
        }
        let result = &self.input[self.offset..self.offset + length];
        self.offset += length;
        Ok(result)
    }

    pub fn text(&mut self, max_length: usize) -> Result<String> {
        let raw = self.bytes(max_length)?;
        String::from_utf8(raw.to_vec())
            .map_err(|_| parse_error(ErrorCode::ParseFailed, "canonical text is not valid UTF-8"))
    }

    #[must_use]
    pub fn finish(&self) -> bool {
        self.offset == self.input.len()
    }

    fn integer<const N: usize>(&mut self) -> Result<[u8; N]> {
        if self.input.len() - self.offset < N {
            return Err(parse_error(
                ErrorCode::ParseFailed,
                "truncated canonical integer",
            ));
        }
        let mut output = [0_u8; N];
        output.copy_from_slice(&self.input[self.offset..self.offset + N]);
        self.offset += N;
        Ok(output)
    }
}

fn parse_error(code: ErrorCode, message: &str) -> Error {
    make_error(code, ErrorDomain::Core, message, false, "")
}
