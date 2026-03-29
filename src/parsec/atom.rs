use crate::parsec::{Parser, State};

/// Parse any single token. Fails at end of input.
///
/// Haskell equivalent: `anyToken`
pub fn one<S: State>() -> Parser<impl Fn(&mut S) -> Result<S::Token, S::Error>, S::Token, S> {
    Parser::new(|state: &mut S| state.next())
}

/// Succeeds only at end of input. Returns `()` on success.
///
/// Haskell equivalent: `eof`
pub fn eof<S: State>() -> Parser<impl Fn(&mut S) -> Result<(), S::Error>, (), S> {
    Parser::new(|state: &mut S| {
        if state.is_eof() {
            Ok(())
        } else {
            Err(state.error("expected end of input"))
        }
    })
}

/// Parse a token that satisfies a predicate.
///
/// Haskell equivalent: `satisfy`
pub fn satisfy<S, P>(
    pred: P,
) -> Parser<impl Fn(&mut S) -> Result<S::Token, S::Error>, S::Token, S>
where
    S: State,
    S::Token: std::fmt::Debug + Clone,
    P: Fn(&S::Token) -> bool,
{
    Parser::new(move |state: &mut S| {
        let tran = state.begin();
        match state.next() {
            Ok(ref token) if pred(token) => {
                state.commit(tran);
                Ok(token.clone())
            }
            Ok(token) => {
                state.rollback(tran);
                Err(state.error(format!("token {:?} did not satisfy predicate", token)))
            }
            Err(e) => Err(e),
        }
    })
}

/// Parse a specific expected token (by value).
///
/// Haskell equivalent: `char` / `token`
pub fn token<S: State>(
    expected: S::Token,
) -> Parser<impl Fn(&mut S) -> Result<S::Token, S::Error>, S::Token, S>
where
    S::Token: PartialEq + std::fmt::Debug + Clone + 'static,
{
    Parser::new(move |state: &mut S| {
        let tran = state.begin();
        match state.next() {
            Ok(ref t) if t == &expected => {
                state.commit(tran);
                Ok(t.clone())
            }
            Ok(got) => {
                state.rollback(tran);
                Err(state.error(format!("expected {:?}, got {:?}", expected, got)))
            }
            Err(e) => Err(e),
        }
    })
}

/// Parse a sequence of characters matching a string literal.
///
/// Haskell equivalent: `string`
pub fn string<S: State<Token = char>>(
    expected: &str,
) -> Parser<impl Fn(&mut S) -> Result<String, S::Error>, String, S> {
    let expected = expected.to_string();
    Parser::new(move |state: &mut S| {
        let tran = state.begin();
        let mut result = String::new();
        for expected_char in expected.chars() {
            match state.next() {
                Ok(c) if c == expected_char => result.push(c),
                Ok(got) => {
                    state.rollback(tran);
                    return Err(state.error(format!("expected '{}', got '{}'", expected_char, got)));
                }
                Err(e) => {
                    state.rollback(tran);
                    return Err(e);
                }
            }
        }
        state.commit(tran);
        Ok(result)
    })
}

/// Parse any single token that does NOT equal the given value.
///
/// Haskell equivalent: `noneOf`
pub fn ne_token<S: State>(
    forbidden: S::Token,
) -> Parser<impl Fn(&mut S) -> Result<S::Token, S::Error>, S::Token, S>
where
    S::Token: PartialEq + std::fmt::Debug + Clone + 'static,
{
    Parser::new(move |state: &mut S| {
        let tran = state.begin();
        match state.next() {
            Ok(ref t) if t != &forbidden => {
                state.commit(tran);
                Ok(t.clone())
            }
            Ok(got) => {
                state.rollback(tran);
                Err(state.error(format!("unexpected {:?}", got)))
            }
            Err(e) => Err(e),
        }
    })
}

/// Always succeed with the given value, without consuming input.
///
/// Haskell equivalent: `pure` / `return`
pub fn pure<S: State, T: Clone>(value: T) -> Parser<impl Fn(&mut S) -> Result<T, S::Error>, T, S> {
    Parser::new(move |_: &mut S| Ok(value.clone()))
}
