#![doc = include_str!("../README.md")]

use core::fmt;
use std::{iter::Peekable, marker::PhantomData, str::Chars};

pub trait Tokenizer<'a, O> {
    fn scan_token(&mut self) -> Result<TokenMatch<'a, O>, Error>;
    fn next_token(&mut self) -> Result<TokenMatch<'a, O>, Error>;
    fn is_delimiter(c: char) -> bool {
        c.is_whitespace()
    }
}

pub enum TokenDefinition<T> {
    Delimiter(char, T),
    Keyword(&'static str, T),
    LiteralString(T),
    LiteralDecimal(T),
    LiteralHex(T),
    Identifier(T),
}

#[derive(Debug)]
pub struct TokenMatch<'a, T> {
    pub token_type: T,
    pub slice: &'a str,
}

#[derive(Debug, PartialEq, PartialOrd, Eq, Ord)]
pub enum Error {
    NoMatch,
    UnterminatedStringLiteral,
    InvalidHex,
    InvalidDecimal,
    EOF,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl std::error::Error for Error {}

//// Lexer /////
pub struct Lexer<'src, O> {
    source: &'src str,
    iter: Peekable<Chars<'src>>,
    position: usize,
    _marker: PhantomData<O>,
}

pub trait Lex<'a, O> {
    fn peek_char(&mut self) -> Option<char>;
    fn advance(&mut self, len: usize);
    fn next_char(&mut self) -> Option<char>;
    fn peek_char_at(&mut self, offset: usize) -> Option<char>;
    fn peek_slice(&self, len: usize) -> Option<&'a str>;
    fn from_source(source: &'a str) -> Self;
}

// ----------- Lexer Impl ----------------
impl<'a, O> Lex<'a, O> for Lexer<'a, O> {
    fn from_source(source: &'a str) -> Self {
        Self {
            source,
            position: 0,
            iter: source.chars().peekable(),
            _marker: PhantomData,
        }
    }

    fn peek_char(&mut self) -> Option<char> {
        self.iter.peek().copied()
    }

    fn peek_char_at(&mut self, offset: usize) -> Option<char> {
        self.source.chars().nth(self.position + offset)
    }

    fn peek_slice(&self, len: usize) -> Option<&'a str> {
        self.source.get(self.position..self.position + len)
    }

    fn advance(&mut self, len: usize) {
        if len == 0 {
            return
        }
        self.position = (self.position + len).clamp(0, self.source.len());
        self.iter.nth(len - 1);
    }

    fn next_char(&mut self) -> Option<char> {
        match self.iter.next() {
            Some(c) => {
                self.position += 1;
                Some(c)
            }
            None => None,
        }
    }
}
