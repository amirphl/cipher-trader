use std::fmt;

pub const MAX_ERROR_TEXT: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ErrorCode {
    InvalidArgument,
    ParseFailed,
    Overflow,
    Underflow,
    DivisionByZero,
    InvalidScale,
    OutOfRange,
    Cancelled,
    CapacityExceeded,
    NotFound,
    DuplicateId,
    IncompatibleSchema,
    UnknownMandatoryField,
    IntegrityMismatch,
    AuthenticationFailed,
    ClockMismatch,
    StaleSample,
    Unsupported,
    Internal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ErrorDomain {
    Core,
    Time,
    Numeric,
    Rng,
    Security,
    Event,
    Config,
    ReferenceData,
    Instrument,
    Accounting,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    code: ErrorCode,
    domain: ErrorDomain,
    retryable: bool,
    message: String,
    context: String,
}

impl Error {
    #[must_use]
    pub fn new(
        code: ErrorCode,
        domain: ErrorDomain,
        message: &str,
        retryable: bool,
        context: &str,
    ) -> Self {
        Self {
            code,
            domain,
            retryable,
            message: bounded(message),
            context: bounded(context),
        }
    }

    #[must_use]
    pub const fn code(&self) -> ErrorCode {
        self.code
    }

    #[must_use]
    pub const fn domain(&self) -> ErrorDomain {
        self.domain
    }

    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    #[must_use]
    pub const fn retryable(&self) -> bool {
        self.retryable
    }

    #[must_use]
    pub fn context(&self) -> &str {
        &self.context
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{:?}/{:?}: {}",
            self.domain, self.code, self.message
        )
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

#[must_use]
pub fn make_error(
    code: ErrorCode,
    domain: ErrorDomain,
    message: &str,
    retryable: bool,
    context: &str,
) -> Error {
    Error::new(code, domain, message, retryable, context)
}

fn bounded(value: &str) -> String {
    let mut end = value.len().min(MAX_ERROR_TEXT);
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    value[..end].to_owned()
}
