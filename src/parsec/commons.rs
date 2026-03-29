use crate::parsec::error::{Eof, ParseError, ParsecError};
use crate::parsec::State;

/// A generic state for parsing a `Vec<E>`.
///
/// Uses `usize` for position tracking. Backtracking is implemented by saving
/// and restoring the index position.
#[derive(Debug, Clone)]
pub struct CommonState<E> {
    elements: Vec<E>,
    idx: usize,
}

impl<E: Clone + std::fmt::Debug + PartialEq + 'static> State for CommonState<E> {
    type Token = E;
    type Status = usize;
    type Transaction = usize;
    type Error = Box<dyn ParsecError<usize>>;

    fn next(&mut self) -> Result<Self::Token, Self::Error> {
        if self.idx < self.elements.len() {
            let item = self.elements[self.idx].clone();
            self.idx += 1;
            Ok(item)
        } else {
            Err(self.eof_error())
        }
    }

    fn begin(&mut self) -> Self::Transaction {
        self.idx
    }

    fn commit(&mut self, _tran: Self::Transaction) {
        // No-op: state has advanced correctly
    }

    fn rollback(&mut self, tran: Self::Transaction) {
        self.idx = tran;
    }

    fn position(&self) -> Self::Status {
        self.idx
    }

    fn is_eof(&self) -> bool {
        self.idx >= self.elements.len()
    }

    fn error(&self, msg: impl Into<String>) -> Self::Error {
        Box::new(ParseError {
            status: self.idx,
            msg: msg.into(),
        })
    }

    fn eof_error(&self) -> Self::Error {
        Box::new(Eof { status: self.idx })
    }
}

impl<E> CommonState<E> {
    /// Create a `CommonState` taking ownership of a `Vec`.
    pub fn from_vec(data: Vec<E>) -> Self {
        CommonState {
            elements: data,
            idx: 0,
        }
    }
}

impl CommonState<char> {
    /// Create a `CommonState` from a string slice.
    pub fn from_str(data: &str) -> Self {
        CommonState {
            elements: data.chars().collect(),
            idx: 0,
        }
    }
}
