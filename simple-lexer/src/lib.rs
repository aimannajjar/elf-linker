use simple_lexer_macros::Tokenize;
use std::{iter::Peekable, marker::PhantomData, str::Chars};

pub trait Tokenizer<'a, T> {
    fn scan_token(&mut self) -> Result<TokenMatch<'a, T>, Error>;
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

pub enum Error {
    NoMatch,
    UnterminatedStringLiteral,
    InvalidHex,
    InvalidDecimal,
}

//// Lexer /////
pub struct Lexer<'src> {
    source: &'src str,
    iter: Peekable<Chars<'src>>,
    position: usize,
}

pub trait Lex<'a> {
    fn peek_char(&mut self) -> Option<char>;
    fn advance(&mut self, len: usize);
    fn next_char(&mut self) -> Option<char>;
    fn peek_char_at(&mut self, offset: usize) -> Option<char>;
    fn peek_slice(&self, len: usize) -> Option<&'a str>;
    fn from_source(source: &'a str) -> Self;
}

pub fn next_token<'a, O, T: Tokenizer<'a, O> + Lex<'a>>(
    lexer: &mut T,
) -> Option<TokenMatch<'a, O>> {
    // consume whitespaces
    while let Some(c) = lexer.peek_char()
        && c.is_whitespace()
    {
        lexer.next_char();
    }

    let Ok(tok) = lexer.scan_token() else {
        return None;
    };

    lexer.advance(tok.slice.len());

    Some(tok)
}

pub struct Luxor<T, O> {
    lexer: T,
    _marker: PhantomData<O>,
}

impl<'a, O, T: Tokenizer<'a, O> + Lex<'a>> Luxor<T, O> {
    pub fn from_source(source: &'a str) -> Self {
        Self {
            lexer: T::from_source(source),
            _marker: PhantomData,
        }
    }

    pub fn next_token(&mut self) -> Option<TokenMatch<'a, O>> {
        // consume whitespaces
        while let Some(c) = self.lexer.peek_char()
            && c.is_whitespace()
        {
            self.lexer.next_char();
        }

        let Ok(tok) = self.lexer.scan_token() else {
            return None;
        };

        self.lexer.advance(tok.slice.len());

        Some(tok)
    }
}

// ----------- Lexer Impl ----------------
//
impl<'src> Lex<'src> for Lexer<'src> {
    fn from_source(source: &'src str) -> Self {
        Self {
            source,
            position: 0,
            iter: source.chars().peekable(),
        }
    }
    fn peek_char(&mut self) -> Option<char> {
        self.iter.peek().copied()
    }

    fn peek_char_at(&mut self, offset: usize) -> Option<char> {
        self.source.chars().nth(self.position + offset)
    }

    fn peek_slice(&self, len: usize) -> Option<&'src str> {
        self.source.get(self.position..self.position + len)
    }

    fn advance(&mut self, len: usize) {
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
