use crate::parsec::atom::*;
use crate::parsec::combinator::*;
use crate::parsec::commons::CommonState;
use crate::parsec::{Parser, State};

// ---- State tests ----

#[test]
fn state_next_works() {
    let mut state = CommonState::from_str("abc");
    assert_eq!(state.next().ok(), Some('a'));
    assert_eq!(state.position(), 1);
    assert_eq!(state.next().ok(), Some('b'));
    assert_eq!(state.position(), 2);
    assert_eq!(state.next().ok(), Some('c'));
    assert_eq!(state.position(), 3);
    assert!(state.next().is_err());
    assert!(state.is_eof());
}

#[test]
fn state_rollback_works() {
    let mut state = CommonState::from_str("abc");
    let tran = state.begin();
    assert_eq!(state.next().ok(), Some('a'));
    assert_eq!(state.next().ok(), Some('b'));
    state.rollback(tran);
    assert_eq!(state.position(), 0);
    assert_eq!(state.next().ok(), Some('a'));
}

#[test]
fn state_from_vec() {
    let mut state = CommonState::from_vec(vec![1, 2, 3]);
    assert_eq!(state.next().ok(), Some(1));
    assert_eq!(state.next().ok(), Some(2));
    assert_eq!(state.next().ok(), Some(3));
    assert!(state.next().is_err());
}

// ---- Atom parser tests ----

#[test]
fn parser_one() {
    let mut state = CommonState::from_str("abc");
    let p = one::<CommonState<char>>();
    assert_eq!(p.parse(&mut state).ok(), Some('a'));
    assert_eq!(p.parse(&mut state).ok(), Some('b'));
}

#[test]
fn parser_eof_success() {
    let mut state = CommonState::from_str("");
    let p = eof::<CommonState<char>>();
    assert!(p.parse(&mut state).is_ok());
}

#[test]
fn parser_eof_failure() {
    let mut state = CommonState::from_str("a");
    let p = eof::<CommonState<char>>();
    assert!(p.parse(&mut state).is_err());
}

#[test]
fn parser_satisfy() {
    let mut state = CommonState::from_str("abc");
    let digit_p = satisfy(|c: &char| c.is_ascii_digit());
    let letter_p = satisfy(|c: &char| c.is_ascii_alphabetic());

    // 'a' is not a digit
    assert!(digit_p.parse(&mut state).is_err());
    assert_eq!(state.position(), 0); // should have rolled back

    // 'a' is a letter
    assert_eq!(letter_p.parse(&mut state).ok(), Some('a'));
}

#[test]
fn parser_token() {
    let mut state = CommonState::from_str("abc");
    let p = token('a');
    assert_eq!(p.parse(&mut state).ok(), Some('a'));

    let p2 = token('x');
    assert!(p2.parse(&mut state).is_err()); // 'b' != 'x'
    assert_eq!(state.position(), 1); // should have rolled back
}

#[test]
fn parser_string() {
    let mut state = CommonState::from_str("hello world");
    let p = string("hello");
    assert_eq!(p.parse(&mut state).ok(), Some("hello".to_string()));
    assert_eq!(state.position(), 5);
}

#[test]
fn parser_string_failure_rollback() {
    let mut state = CommonState::from_str("help!");
    let p = string("hello");
    assert!(p.parse(&mut state).is_err());
    assert_eq!(state.position(), 0); // should have rolled back completely
}

#[test]
fn parser_ne_token() {
    let mut state = CommonState::from_str("abc");
    let p = ne_token('b');
    assert_eq!(p.parse(&mut state).ok(), Some('a')); // 'a' != 'b'
}

#[test]
fn parser_pure() {
    let mut state = CommonState::from_str("abc");
    let p = pure(42usize);
    assert_eq!(p.parse(&mut state).ok(), Some(42));
    assert_eq!(state.position(), 0); // does not consume input
}

// ---- Parser method tests ----

#[test]
fn parser_map() {
    let mut state = CommonState::from_str("5");
    let p = one::<CommonState<char>>().map(|c| c.to_digit(10).unwrap());
    assert_eq!(p.parse(&mut state).ok(), Some(5));
}

#[test]
fn parser_then() {
    let mut state = CommonState::from_str("ab");
    let p = one::<CommonState<char>>().then(|_first: char| token('b'));
    assert_eq!(p.parse(&mut state).ok(), Some('b'));
}

#[test]
fn parser_or() {
    let mut state = CommonState::from_str("b");
    let p = token('a').or(token('b'));
    assert_eq!(p.parse(&mut state).ok(), Some('b'));
}

#[test]
fn parser_or_first_succeeds() {
    let mut state = CommonState::from_str("a");
    let p = token('a').or(token('b'));
    assert_eq!(p.parse(&mut state).ok(), Some('a'));
}

// ---- Combinator: many / many1 ----

#[test]
fn combinator_many() {
    let mut state = CommonState::from_str("aaabc");
    let p = satisfy(|c: &char| *c == 'a').many();
    let result = p.parse(&mut state);
    assert_eq!(result.ok(), Some(vec!['a', 'a', 'a']));
    assert_eq!(state.position(), 3);
}

#[test]
fn combinator_many_empty() {
    let mut state = CommonState::from_str("bbc");
    let p = satisfy(|c: &char| *c == 'a').many();
    let result = p.parse(&mut state);
    assert_eq!(result.ok(), Some(vec![]));
    assert_eq!(state.position(), 0);
}

#[test]
fn combinator_many1() {
    let mut state = CommonState::from_str("aaabc");
    let p = satisfy(|c: &char| *c == 'a').many1();
    let result = p.parse(&mut state);
    assert_eq!(result.ok(), Some(vec!['a', 'a', 'a']));
}

#[test]
fn combinator_many1_fails_on_empty() {
    let mut state = CommonState::from_str("bbc");
    let p = satisfy(|c: &char| *c == 'a').many1();
    assert!(p.parse(&mut state).is_err());
    assert_eq!(state.position(), 0);
}

// ---- Combinator: optional ----

#[test]
fn combinator_optional_some() {
    let mut state = CommonState::from_str("abc");
    let p = satisfy(|c: &char| *c == 'a').optional();
    assert_eq!(p.parse(&mut state).ok(), Some(Some('a')));
}

#[test]
fn combinator_optional_none() {
    let mut state = CommonState::from_str("bbc");
    let p = satisfy(|c: &char| *c == 'a').optional();
    assert_eq!(p.parse(&mut state).ok(), Some(None));
    assert_eq!(state.position(), 0);
}

// ---- Combinator: between ----

#[test]
fn combinator_between() {
    let mut state = CommonState::from_str("(hello)");
    let p = between(token('('), token(')'), string("hello"));
    assert_eq!(p.parse(&mut state).ok(), Some("hello".to_string()));
}

// ---- Combinator: sep_by / sep_by1 ----

#[test]
fn combinator_sep_by() {
    let mut state = CommonState::from_str("1,2,3");
    let p = sep_by(satisfy(|c: &char| c.is_ascii_digit()), token(','));
    let result = p.parse(&mut state);
    assert_eq!(result.ok(), Some(vec!['1', '2', '3']));
}

#[test]
fn combinator_sep_by_empty() {
    let mut state = CommonState::from_str("abc");
    let p = sep_by(satisfy(|c: &char| c.is_ascii_digit()), token(','));
    let result = p.parse(&mut state);
    assert_eq!(result.ok(), Some(vec![]));
    assert_eq!(state.position(), 0);
}

#[test]
fn combinator_sep_by1() {
    let mut state = CommonState::from_str("1,2,3");
    let p = sep_by1(satisfy(|c: &char| c.is_ascii_digit()), token(','));
    let result = p.parse(&mut state);
    assert_eq!(result.ok(), Some(vec!['1', '2', '3']));
}

// ---- Combinator: count ----

#[test]
fn combinator_count() {
    let mut state = CommonState::from_str("aaa");
    let p = count(3, token('a'));
    assert_eq!(p.parse(&mut state).ok(), Some(vec!['a', 'a', 'a']));
}

#[test]
fn combinator_count_too_few() {
    let mut state = CommonState::from_str("aa");
    let p = count(3, token('a'));
    assert!(p.parse(&mut state).is_err());
}

// ---- Combinator: skip_many / skip_many1 ----

#[test]
fn combinator_skip_many() {
    let mut state = CommonState::from_str("aaabc");
    let p = skip_many(token('a'));
    assert!(p.parse(&mut state).is_ok());
    assert_eq!(state.position(), 3);
}

#[test]
fn combinator_skip_many1() {
    let mut state = CommonState::from_str("aaabc");
    let p = skip_many1(token('a'));
    assert!(p.parse(&mut state).is_ok());
    assert_eq!(state.position(), 3);
}

#[test]
fn combinator_skip_many1_fails_on_empty() {
    let mut state = CommonState::from_str("bbc");
    let p = skip_many1(token('a'));
    assert!(p.parse(&mut state).is_err());
    assert_eq!(state.position(), 0);
}

// ---- Combinator: many_till ----

#[test]
fn combinator_many_till() {
    let mut state = CommonState::from_str("abc!");
    let p = many_till(one::<CommonState<char>>(), token('!'));
    let result = p.parse(&mut state);
    assert_eq!(result.ok(), Some(vec!['a', 'b', 'c']));
}

// ---- Combinator: not_followed_by ----

#[test]
fn combinator_not_followed_by_succeeds() {
    let mut state = CommonState::from_str("b");
    let p = not_followed_by(token('a'));
    // Next token is 'b', not 'a', so not_followed_by should succeed
    assert!(p.parse(&mut state).is_ok());
    assert_eq!(state.position(), 0);
}

#[test]
fn combinator_not_followed_by_fails() {
    let mut state = CommonState::from_str("a");
    let p = not_followed_by(token('a'));
    // Next token is 'a', so not_followed_by should fail
    assert!(p.parse(&mut state).is_err());
}

// ---- Combinator: attempt ----

#[test]
fn combinator_attempt() {
    let mut state = CommonState::from_str("abc");
    let p = attempt(string("ab"));
    assert_eq!(p.parse(&mut state).ok(), Some("ab".to_string()));
}

// ---- Integration test ----

/// Helper: create a parser that matches a word (letters) or number (digits).
fn atom_parser() -> Parser<
    impl Fn(&mut CommonState<char>) -> Result<String, <CommonState<char> as State>::Error>,
    String,
    CommonState<char>,
> {
    let letter = satisfy(|c: &char| c.is_ascii_alphabetic());
    let digit = satisfy(|c: &char| c.is_ascii_digit());
    let word = letter.many1().map(|v: Vec<char>| v.into_iter().collect::<String>());
    let num = digit.many1().map(|v: Vec<char>| v.into_iter().collect::<String>());
    word.or(num)
}

#[test]
fn parse_s_expression() {
    // Parse something like "(add 1 2)"
    let mut state = CommonState::from_str("(add 1 2)");

    let expr = between(
        token('('),
        token(')'),
        atom_parser().then(|first: String| {
            // Parse zero or more (space + atom) pairs
            token(' ').skip().then(|_| atom_parser()).many()
                .map(move |rest: Vec<String>| {
                    let mut result = vec![first.clone()];
                    result.extend(rest);
                    result
                })
        }),
    );

    let result = expr.parse(&mut state);
    assert!(result.is_ok());
    let items = result.unwrap();
    assert_eq!(items, vec!["add", "1", "2"]);
}
