use std::fmt::{self, Debug, Display, Formatter};

/// Core error trait for parse errors.
///
/// `Status` represents the parser position type (e.g., `usize` for index-based parsers).
pub trait ParsecError<Status: Clone + Display>: std::error::Error {
    /// Returns a clone of the parser position where the error occurred.
    fn position(&self) -> Status;

    /// Returns a human-readable error message.
    fn message(&self) -> &str;
}

/// Error indicating end-of-input was reached unexpectedly.
#[derive(Debug, Clone)]
pub struct Eof<Status> {
    pub status: Status,
}

impl<Status: Clone + Display> Display for Eof<Status> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "unexpected end of input at position {}", self.status)
    }
}

impl<Status: Clone + Display + Debug + 'static> std::error::Error for Eof<Status> {}

impl<Status: Clone + Display + Debug + 'static> ParsecError<Status> for Eof<Status> {
    fn position(&self) -> Status {
        self.status.clone()
    }

    fn message(&self) -> &str {
        "unexpected end of input"
    }
}

/// General parse error with a message and position.
#[derive(Debug, Clone)]
pub struct ParseError<Status> {
    pub status: Status,
    pub msg: String,
}

impl<Status: Clone + Display> Display for ParseError<Status> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "parse error at position {}: {}",
            self.status, self.msg
        )
    }
}

impl<Status: Clone + Display + Debug + 'static> std::error::Error for ParseError<Status> {}

impl<Status: Clone + Display + Debug + 'static> ParsecError<Status> for ParseError<Status> {
    fn position(&self) -> Status {
        self.status.clone()
    }

    fn message(&self) -> &str {
        &self.msg
    }
}

// Blanket Error impl for Box<dyn ParsecError<Status>> — needed because the std blanket
// impl `impl<E: Error> Error for Box<E>` requires `E: Sized`, but trait objects are !Sized.
// Display and Debug are provided by std's `?Sized` blanket impls for Box.
impl<Status: Clone + Display + Debug + 'static> std::error::Error for Box<dyn ParsecError<Status>> {}
