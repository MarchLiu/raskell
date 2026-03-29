use std::fmt;
use std::marker::PhantomData;

pub mod atom;
pub mod combinator;
pub mod commons;
pub mod error;

// Re-export key types
pub use commons::CommonState;
pub use error::{Eof, ParseError, ParsecError};

/// Trait representing a parseable input state/stream.
///
/// Inspired by Haskell Parsec's `State` concept. Implementors define how tokens
/// are consumed, how position is tracked, and how backtracking works.
pub trait State {
    /// The element type being parsed (e.g., `char`).
    type Token;
    /// Position type for error reporting (e.g., `usize` index).
    type Status: Clone + fmt::Display;
    /// Checkpoint type for backtracking.
    type Transaction;
    /// Error type produced on parse failure.
    type Error: std::error::Error + 'static;

    /// Consume and return the next token from the input.
    fn next(&mut self) -> Result<Self::Token, Self::Error>;

    /// Create a checkpoint for potential backtracking.
    fn begin(&mut self) -> Self::Transaction;

    /// Commit the parse state since the checkpoint (discard it).
    fn commit(&mut self, tran: Self::Transaction);

    /// Roll back to the checkpoint, restoring the input position.
    fn rollback(&mut self, tran: Self::Transaction);

    /// Get the current position in the input.
    fn position(&self) -> Self::Status;

    /// Check whether the input is exhausted.
    fn is_eof(&self) -> bool;

    /// Create a parse error at the current position.
    fn error(&self, msg: impl Into<String>) -> Self::Error;

    /// Create an end-of-input error at the current position.
    fn eof_error(&self) -> Self::Error;
}

/// The core parser type: a struct wrapping a generic closure.
///
/// `F` is the parsing function with signature `Fn(&mut S) -> Result<T, S::Error>`.
/// `T` is the output type produced on success. `S` is the state type.
pub struct Parser<F, T, S>
where
    F: Fn(&mut S) -> Result<T, <S as State>::Error>,
    S: State,
{
    pub(crate) f: F,
    _phantom: PhantomData<(T, S)>,
}

impl<F: Clone, T, S> Clone for Parser<F, T, S>
where
    F: Fn(&mut S) -> Result<T, <S as State>::Error>,
    S: State,
{
    fn clone(&self) -> Self {
        Parser {
            f: self.f.clone(),
            _phantom: PhantomData,
        }
    }
}

impl<F, T, S> Parser<F, T, S>
where
    F: Fn(&mut S) -> Result<T, <S as State>::Error>,
    S: State,
{
    /// Create a new parser from a parsing function.
    pub fn new(f: F) -> Self {
        Parser {
            f,
            _phantom: PhantomData,
        }
    }

    /// Run this parser against a state, returning the result.
    pub fn parse(&self, state: &mut S) -> Result<T, <S as State>::Error> {
        (self.f)(state)
    }

    /// Map the output of this parser through a function.
    ///
    /// Haskell equivalent: `fmap` / `<$>`
    pub fn map<U, G>(
        self,
        g: G,
    ) -> Parser<impl Fn(&mut S) -> Result<U, <S as State>::Error>, U, S>
    where
        G: Fn(T) -> U,
    {
        let f = self.f;
        Parser::new(move |state: &mut S| f(state).map(&g))
    }

    /// Monadic bind: chain this parser with a function that produces the next parser.
    ///
    /// Haskell equivalent: `>>=`
    pub fn then<U, G, H>(
        self,
        g: G,
    ) -> Parser<impl Fn(&mut S) -> Result<U, <S as State>::Error>, U, S>
    where
        G: Fn(T) -> Parser<H, U, S>,
        H: Fn(&mut S) -> Result<U, <S as State>::Error>,
    {
        let f = self.f;
        Parser::new(move |state: &mut S| {
            let result = f(state)?;
            let next_parser = g(result);
            (next_parser.f)(state)
        })
    }

    /// Try this parser; on failure, try the alternative.
    ///
    /// Haskell equivalent: `<|>` (from Alternative)
    pub fn or<G>(
        self,
        other: Parser<G, T, S>,
    ) -> Parser<impl Fn(&mut S) -> Result<T, <S as State>::Error>, T, S>
    where
        G: Fn(&mut S) -> Result<T, <S as State>::Error>,
    {
        let f = self.f;
        let g = other.f;
        Parser::new(move |state: &mut S| {
            let tran = state.begin();
            match f(state) {
                ok @ Ok(_) => {
                    state.commit(tran);
                    ok
                }
                Err(e) => {
                    state.rollback(tran);
                    g(state).or_else(|_| Err(e))
                }
            }
        })
    }

    /// Parse zero or more occurrences. Always succeeds (may return empty Vec).
    ///
    /// Haskell equivalent: `many`
    pub fn many(self) -> Parser<impl Fn(&mut S) -> Result<Vec<T>, <S as State>::Error>, Vec<T>, S>
    where
        T: 'static,
    {
        let f = self.f;
        Parser::new(move |state: &mut S| {
            let mut results = Vec::new();
            loop {
                let tran = state.begin();
                match f(state) {
                    Ok(value) => {
                        state.commit(tran);
                        results.push(value);
                    }
                    Err(_) => {
                        state.rollback(tran);
                        return Ok(results);
                    }
                }
            }
        })
    }

    /// Parse one or more occurrences. Fails if zero matches.
    ///
    /// Haskell equivalent: `many1`
    pub fn many1(self) -> Parser<impl Fn(&mut S) -> Result<Vec<T>, <S as State>::Error>, Vec<T>, S>
    where
        T: 'static,
    {
        let f = self.f;
        Parser::new(move |state: &mut S| {
            let mut results = Vec::new();

            // Must match at least once
            let tran = state.begin();
            match f(state) {
                Ok(first) => {
                    state.commit(tran);
                    results.push(first);
                }
                Err(e) => {
                    state.rollback(tran);
                    return Err(e);
                }
            }

            // Then match zero or more
            loop {
                let tran = state.begin();
                match f(state) {
                    Ok(value) => {
                        state.commit(tran);
                        results.push(value);
                    }
                    Err(_) => {
                        state.rollback(tran);
                        return Ok(results);
                    }
                }
            }
        })
    }

    /// Try this parser; on failure, return `None` instead of erroring.
    ///
    /// Haskell equivalent: `optional`
    pub fn optional(
        self,
    ) -> Parser<impl Fn(&mut S) -> Result<Option<T>, <S as State>::Error>, Option<T>, S> {
        let f = self.f;
        Parser::new(move |state: &mut S| {
            let tran = state.begin();
            match f(state) {
                Ok(value) => {
                    state.commit(tran);
                    Ok(Some(value))
                }
                Err(_) => {
                    state.rollback(tran);
                    Ok(None)
                }
            }
        })
    }

    /// Discard the result, returning `()` on success.
    pub fn skip(self) -> Parser<impl Fn(&mut S) -> Result<(), <S as State>::Error>, (), S> {
        let f = self.f;
        Parser::new(move |state: &mut S| {
            f(state)?;
            Ok(())
        })
    }
}
