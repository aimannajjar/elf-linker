pub enum TokenDefinition<T> {
    Delimiter(char, T),
    Keyword(&'static str, T),
    LiteralString(T),
    LiteralDecimal(T),
    LiteralHex(T),
    Identifier(&'static str, T),
}


pub trait Lex<'a> {
    fn peek_slice(&self, len: usize) -> Option<&'a str>;
    fn peek_char(&mut self) -> Option<char>;
    fn peek_char_at(&mut self, offset: usize) -> Option<char>;
}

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
