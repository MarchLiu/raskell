use crate::parsec::{Parser, State};

/// Parse `open`, then `parser`, then `close`, returning the result of `parser`.
///
/// Haskell equivalent: `between open close parser`
pub fn between<S, O, C, T, FO, FC, FP>(
    open: Parser<FO, O, S>,
    close: Parser<FC, C, S>,
    parser: Parser<FP, T, S>,
) -> Parser<impl Fn(&mut S) -> Result<T, S::Error>, T, S>
where
    S: State,
    FO: Fn(&mut S) -> Result<O, S::Error>,
    FC: Fn(&mut S) -> Result<C, S::Error>,
    FP: Fn(&mut S) -> Result<T, S::Error>,
{
    Parser::new(move |state: &mut S| {
        (open.f)(state)?;
        let result = (parser.f)(state)?;
        (close.f)(state)?;
        Ok(result)
    })
}

/// Parse zero or more `parser` occurrences separated by `separator`.
/// Returns a Vec (possibly empty).
///
/// Haskell equivalent: `sepBy`
pub fn sep_by<S, T, Sep, FP, FS>(
    parser: Parser<FP, T, S>,
    separator: Parser<FS, Sep, S>,
) -> Parser<impl Fn(&mut S) -> Result<Vec<T>, S::Error>, Vec<T>, S>
where
    S: State,
    T: 'static,
    FP: Fn(&mut S) -> Result<T, S::Error>,
    FS: Fn(&mut S) -> Result<Sep, S::Error>,
{
    Parser::new(move |state: &mut S| {
        let mut results = Vec::new();

        // Try first element
        let tran = state.begin();
        match (parser.f)(state) {
            Ok(first) => {
                state.commit(tran);
                results.push(first);
            }
            Err(_) => {
                state.rollback(tran);
                return Ok(results);
            }
        }

        // Then try separator + element repeatedly
        loop {
            let tran = state.begin();
            if (separator.f)(state).is_err() {
                state.rollback(tran);
                return Ok(results);
            }
            match (parser.f)(state) {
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

/// Parse one or more `parser` occurrences separated by `separator`.
/// Fails if zero matches.
///
/// Haskell equivalent: `sepBy1`
pub fn sep_by1<S, T, Sep, FP, FS>(
    parser: Parser<FP, T, S>,
    separator: Parser<FS, Sep, S>,
) -> Parser<impl Fn(&mut S) -> Result<Vec<T>, S::Error>, Vec<T>, S>
where
    S: State,
    FP: Fn(&mut S) -> Result<T, S::Error>,
    FS: Fn(&mut S) -> Result<Sep, S::Error>,
{
    Parser::new(move |state: &mut S| {
        let mut results = vec![(parser.f)(state)?];

        loop {
            let tran = state.begin();
            if (separator.f)(state).is_err() {
                state.rollback(tran);
                return Ok(results);
            }
            match (parser.f)(state) {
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

/// Skip zero or more occurrences of `parser` (discard results).
///
/// Haskell equivalent: `skipMany`
pub fn skip_many<S, T, F>(
    parser: Parser<F, T, S>,
) -> Parser<impl Fn(&mut S) -> Result<(), S::Error>, (), S>
where
    S: State,
    F: Fn(&mut S) -> Result<T, S::Error>,
{
    Parser::new(move |state: &mut S| {
        loop {
            let tran = state.begin();
            match (parser.f)(state) {
                Ok(_) => {
                    state.commit(tran);
                }
                Err(_) => {
                    state.rollback(tran);
                    return Ok(());
                }
            }
        }
    })
}

/// Skip one or more occurrences of `parser` (discard results).
///
/// Haskell equivalent: `skipMany1`
pub fn skip_many1<S, T, F>(
    parser: Parser<F, T, S>,
) -> Parser<impl Fn(&mut S) -> Result<(), S::Error>, (), S>
where
    S: State,
    F: Fn(&mut S) -> Result<T, S::Error>,
{
    Parser::new(move |state: &mut S| {
        // Must match at least once
        let tran = state.begin();
        match (parser.f)(state) {
            Ok(_) => {
                state.commit(tran);
            }
            Err(e) => {
                state.rollback(tran);
                return Err(e);
            }
        }

        // Then skip remaining
        loop {
            let tran = state.begin();
            match (parser.f)(state) {
                Ok(_) => {
                    state.commit(tran);
                }
                Err(_) => {
                    state.rollback(tran);
                    return Ok(());
                }
            }
        }
    })
}

/// Count exactly `n` occurrences of `parser`.
///
/// Haskell equivalent: `count n parser`
pub fn count<S, T, F>(
    n: usize,
    parser: Parser<F, T, S>,
) -> Parser<impl Fn(&mut S) -> Result<Vec<T>, S::Error>, Vec<T>, S>
where
    S: State,
    F: Fn(&mut S) -> Result<T, S::Error>,
{
    Parser::new(move |state: &mut S| {
        let mut results = Vec::with_capacity(n);
        for _ in 0..n {
            results.push((parser.f)(state)?);
        }
        Ok(results)
    })
}

/// Parse with `parser` until `end` parser succeeds.
/// Returns the collected results (not including `end`).
///
/// Haskell equivalent: `manyTill parser end`
pub fn many_till<S, T, E, FP, FE>(
    parser: Parser<FP, T, S>,
    end: Parser<FE, E, S>,
) -> Parser<impl Fn(&mut S) -> Result<Vec<T>, S::Error>, Vec<T>, S>
where
    S: State,
    FP: Fn(&mut S) -> Result<T, S::Error>,
    FE: Fn(&mut S) -> Result<E, S::Error>,
{
    Parser::new(move |state: &mut S| {
        let mut results = Vec::new();
        loop {
            // Check for end first
            let tran = state.begin();
            if (end.f)(state).is_ok() {
                state.commit(tran);
                return Ok(results);
            }
            state.rollback(tran);

            results.push((parser.f)(state)?);
        }
    })
}

/// Attempt: run the parser with backtracking guarantee.
/// In this design all parsers already backtrack on failure,
/// so this is mainly for Haskell API compatibility.
///
/// Haskell equivalent: `try`
pub fn attempt<S, T, F>(
    parser: Parser<F, T, S>,
) -> Parser<impl Fn(&mut S) -> Result<T, S::Error>, T, S>
where
    S: State,
    F: Fn(&mut S) -> Result<T, S::Error>,
{
    Parser::new(move |state: &mut S| {
        let tran = state.begin();
        match (parser.f)(state) {
            ok @ Ok(_) => {
                state.commit(tran);
                ok
            }
            Err(e) => {
                state.rollback(tran);
                Err(e)
            }
        }
    })
}

/// Succeeds only if `parser` fails. Does not consume input.
///
/// Haskell equivalent: `notFollowedBy`
pub fn not_followed_by<S, T, F>(
    parser: Parser<F, T, S>,
) -> Parser<impl Fn(&mut S) -> Result<(), S::Error>, (), S>
where
    S: State,
    F: Fn(&mut S) -> Result<T, S::Error>,
    T: std::fmt::Debug,
{
    Parser::new(move |state: &mut S| {
        let tran = state.begin();
        match (parser.f)(state) {
            Ok(t) => {
                state.rollback(tran);
                Err(state.error(format!("unexpected {:?}", t)))
            }
            Err(_) => {
                state.rollback(tran);
                Ok(())
            }
        }
    })
}
