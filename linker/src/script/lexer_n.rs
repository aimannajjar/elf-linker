//! Lexer module converts a Linker script source string into a stream of tokens

use lex_tokenizer::{Lex, TokenMatch, Tokenizer};
use std::{iter::Peekable, str::Chars};

pub(crate) struct Lexer<'src> {
    source: &'src str,
    iter: Peekable<Chars<'src>>,
    position: usize,
}

// ----------- Lexer Impl ----------------
impl<'src> Lex<'src> for Lexer<'src> {
    fn peek_char(&mut self) -> Option<char> {
        self.iter.peek().copied()
    }

    fn peek_char_at(&mut self, offset: usize) -> Option<char> {
        self.source.chars().nth(self.position + offset)
    }

    fn peek_slice(&self, len: usize) -> Option<&'src str> {
        self.source.get(self.position..self.position + len)
    }
}

impl<'src> Lexer<'src> {
    pub(crate) fn from_source(source: &'src str) -> Self {
        Self {
            source,
            position: 0,
            iter: source.chars().peekable(),
        }
    }

    pub(crate) fn next_token(&mut self) -> Option<TokenMatch<'src>> {
        // consume whitespaces
        while let Some(c) = self.peek_char()
            && c.is_whitespace()
        {
            self.next_char();
        }

        let Ok(tok) = Tokenizer::scan_token(self) else {
            return None;
        };


        self.advance(tok.slice.len());

        Some(tok)
    }

    pub(crate) fn advance(&mut self, len: usize) {
        self.position = (self.position + len).clamp(0, self.source.len());
        self.iter.nth(len - 1);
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

    use crate::script::token::TokenType;

    use super::*;

    #[test]
    pub fn test_lexer() {
        let src = " OUTPUT_FORMAT SECTION; MyDoc = { \"This is a string literal\", 0xdeadbeef 2024 }";
        let mut lexer = Lexer::from_source(src);

        let token = lexer.next_token().unwrap();
        assert_eq!(token.token_type, TokenType::OutputFormat);
        assert_eq!(token.slice, "OUTPUT_FORMAT");

        let token = lexer.next_token().unwrap();
        assert_eq!(token.token_type, TokenType::Section);
        assert_eq!(token.slice, "SECTION");

        let token = lexer.next_token().unwrap();
        assert_eq!(token.token_type, TokenType::Semicolon);
        assert_eq!(token.slice, ";");

        let token = lexer.next_token().unwrap();
        assert_eq!(token.token_type, TokenType::Identifier);
        assert_eq!(token.slice, "MyDoc");

        let token = lexer.next_token().unwrap();
        assert_eq!(token.token_type, TokenType::Equals);
        assert_eq!(token.slice, "=");

        let token = lexer.next_token().unwrap();
        assert_eq!(token.token_type, TokenType::LeftBrace);
        assert_eq!(token.slice, "{");

        let token = lexer.next_token().unwrap();
        assert_eq!(token.token_type, TokenType::String);
        assert_eq!(token.slice, "\"This is a string literal\"");

        let token = lexer.next_token().unwrap();
        assert_eq!(token.token_type, TokenType::Comma);
        assert_eq!(token.slice, ",");

        let token = lexer.next_token().unwrap();
        assert_eq!(token.token_type, TokenType::Hex);
        assert_eq!(token.slice, "0xdeadbeef");

        let token = lexer.next_token().unwrap();
        assert_eq!(token.token_type, TokenType::Decimal);
        assert_eq!(token.slice, "2024");

        let token = lexer.next_token().unwrap();
        assert_eq!(token.token_type, TokenType::RightBrace);
        assert_eq!(token.slice, "}");

    }
}
