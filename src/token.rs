//! The parts of a value.

/// A part of a value, with only one type of character.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Token<'a> {
    /// Digits from 0 to 9.
    Number(&'a str),
    /// Letters.
    Word(&'a str),
    /// Any other character, and all the spaces together as one.
    Mark(char),
}

/// The tokens of a value.
#[derive(Clone)]
pub(crate) struct Tokens<'a>(pub(crate) &'a str);

impl<'a> Iterator for Tokens<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Token<'a>> {
        let first = self.0.chars().next()?;
        let mut take = |is_same: fn(char) -> bool| {
            let end = self.0.find(|other| !is_same(other)).unwrap_or(self.0.len());
            let (token, rest) = self.0.split_at(end);
            self.0 = rest;
            token
        };
        Some(if first.is_ascii_digit() {
            Token::Number(take(|other| other.is_ascii_digit()))
        } else if first.is_alphabetic() {
            Token::Word(take(char::is_alphabetic))
        } else if first.is_whitespace() {
            take(char::is_whitespace);
            Token::Mark(' ')
        } else {
            self.0 = &self.0[first.len_utf8()..];
            Token::Mark(first)
        })
    }
}
