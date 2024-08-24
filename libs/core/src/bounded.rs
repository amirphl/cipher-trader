use crate::{ErrorCode, ErrorDomain, Result, make_error};

pub struct BoundedQueue<T, const N: usize> {
    slots: [Option<T>; N],
    head: usize,
    len: usize,
}

impl<T, const N: usize> BoundedQueue<T, N> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            slots: std::array::from_fn(|_| None),
            head: 0,
            len: 0,
        }
    }

    pub fn push(&mut self, value: T) -> Result<()> {
        if self.full() {
            return Err(make_error(
                ErrorCode::CapacityExceeded,
                ErrorDomain::Core,
                "bounded queue is full",
                false,
                "",
            ));
        }
        self.slots[(self.head + self.len) % N] = Some(value);
        self.len += 1;
        Ok(())
    }

    pub fn try_pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        let result = self.slots[self.head].take();
        self.head = (self.head + 1) % N;
        self.len -= 1;
        result
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[must_use]
    pub const fn full(&self) -> bool {
        self.len == N
    }
}

impl<T, const N: usize> Default for BoundedQueue<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

pub struct BoundedBuffer<const N: usize> {
    bytes: [u8; N],
    len: usize,
}

impl<const N: usize> BoundedBuffer<N> {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            bytes: [0; N],
            len: 0,
        }
    }

    pub fn assign(&mut self, input: &[u8]) -> Result<()> {
        if input.len() > N {
            return Err(make_error(
                ErrorCode::CapacityExceeded,
                ErrorDomain::Core,
                "input exceeds bounded buffer capacity",
                false,
                "",
            ));
        }
        self.bytes[..input.len()].copy_from_slice(input);
        self.len = input.len();
        Ok(())
    }

    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl<const N: usize> Default for BoundedBuffer<N> {
    fn default() -> Self {
        Self::new()
    }
}
