//! Lexer module converts a Linker script source string into a stream of tokens

use std::{iter::Peekable, str::Chars};

use crate::script::token::Token;

pub(crate) struct Lexer<'src> {
    source: &'src str,
    iter: Peekable<Chars<'src>>,
    position: usize,
}

// ----------- Lexer Impl ----------------
impl<'src> Lexer<'src> {
    pub(crate) fn from_source(source: &'src str) -> Self {
        Self {
            source,
            position: 0,
            iter: source.chars().peekable(),
        }
    }

    pub(crate) fn next_token(&mut self) -> Option<Token<'src>> {
        let Some((tok, len)) = Token::scan_token(self) else {
            return None;
        };
        self.position += len;
        self.iter.nth(len);
        Some(tok)
    }

    pub(crate) fn peek_char(&mut self) -> Option<char> {
        self.iter.peek().copied()
    }

    pub(crate) fn peek_slice(&self, len: usize) -> Option<&'src str> {
        self.source.get(self.position..self.position + len)
    }

    pub(crate) fn next_char(&mut self) -> Option<char> {
        match self.iter.next() {
            Some(c) => {
                self.position += 1;
                Some(c)
            }
            None => None,
        }
    }
}

// ------------- Lexer Tests --------------
#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    pub fn test_lexer() {
        let src = "OUTPUT_FORMAT SECTION";
        let mut lexer = Lexer::from_source(src);
        assert_eq!(lexer.next_token(), Some(Token::OutputFormat));
    }
}
