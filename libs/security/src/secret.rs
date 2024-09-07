use std::fmt;
use zeroize::Zeroizing;

#[derive(Clone)]
pub struct SecretString {
    value: Zeroizing<String>,
}

impl SecretString {
    #[must_use]
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: Zeroizing::new(value.into()),
        }
    }

    #[must_use]
    pub fn expose_secret(&self) -> &str {
        self.value.as_str()
    }

    #[must_use]
    pub const fn redacted_display() -> &'static str {
        "[REDACTED]"
    }
}

impl fmt::Display for SecretString {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(Self::redacted_display())
    }
}

impl fmt::Debug for SecretString {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, formatter)
    }
}
