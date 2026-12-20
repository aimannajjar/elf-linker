use simple_lexer::{Luxor, TokenDefinition, TokenMatch};
use simple_lexer_macros::Tokenize;

#[test]
pub fn test_lexer() {
    let src = " OUTPUT_FORMAT SECTION; MyDoc = { \"This is a string literal\", 0xdeadbeef 2024 }";
    let mut lexer: Luxor<Lexer, TestTokenType> = Luxor::from_source(src);

    let token = lexer.next_token().unwrap();
    assert_eq!(token.token_type, TestTokenType::OutputFormat);
    assert_eq!(token.slice, "OUTPUT_FORMAT");

    let token = lexer.next_token().unwrap();
    assert_eq!(token.token_type, TestTokenType::Section);
    assert_eq!(token.slice, "SECTION");

    let token = lexer.next_token().unwrap();
    assert_eq!(token.token_type, TestTokenType::Semicolon);
    assert_eq!(token.slice, ";");

    let token = lexer.next_token().unwrap();
    assert_eq!(token.token_type, TestTokenType::Identifier);
    assert_eq!(token.slice, "MyDoc");

    let token = lexer.next_token().unwrap();
    assert_eq!(token.token_type, TestTokenType::Equals);
    assert_eq!(token.slice, "=");

    let token = lexer.next_token().unwrap();
    assert_eq!(token.token_type, TestTokenType::LeftBrace);
    assert_eq!(token.slice, "{");

    let token = lexer.next_token().unwrap();
    assert_eq!(token.token_type, TestTokenType::String);
    assert_eq!(token.slice, "\"This is a string literal\"");

    let token = lexer.next_token().unwrap();
    assert_eq!(token.token_type, TestTokenType::Comma);
    assert_eq!(token.slice, ",");

    let token = lexer.next_token().unwrap();
    assert_eq!(token.token_type, TestTokenType::Hex);
    assert_eq!(token.slice, "0xdeadbeef");

    let token = lexer.next_token().unwrap();
    assert_eq!(token.token_type, TestTokenType::Decimal);
    assert_eq!(token.slice, "2024");

    let token = lexer.next_token().unwrap();
    assert_eq!(token.token_type, TestTokenType::RightBrace);
    assert_eq!(token.slice, "}");
}

/// TokenType defines the actual list of tokens we are looking for during a scan
#[derive(Debug, Tokenize, PartialEq, Eq, Clone, Copy)]
#[allow(dead_code)]
pub enum TestTokenType {
    /* Keywords */
    #[token(keyword = "OUTPUT_FORMAT")]
    OutputFormat,

    #[token(keyword = "OUTPUT_ARCHIVE")]
    OutputArchive,

    #[token(keyword = "ENTRY")]
    Entry,

    #[token(keyword = "SECTION")]
    Section,

    #[token(keyword = "PROVIDE")]
    Provide,

    /* Delimiters */
    #[token(delimiter = '{')]
    LeftBrace,

    #[token(delimiter = '}')]
    RightBrace,

    #[token(delimiter = '=')]
    Equals,

    #[token(delimiter = ':')]
    Colon,

    #[token(delimiter = ';')]
    Semicolon,

    #[token(delimiter = ',')]
    Comma,

    /* Literals */
    #[token(string)]
    String,

    #[token(hex)]
    Hex,

    #[token(decimal)]
    Decimal,

    #[token(identifier)]
    Identifier,
}
