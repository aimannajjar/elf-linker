use simple_lexer::{TokenDefinition, TokenMatch};
use simple_lexer_macros::Tokenize;

// /  TokenType defines the actual list of tokens we are looking for during a scan
// #[derive(Debug, Tokenize, PartialEq, Eq, Clone, Copy)]
// #[allow(dead_code)]
// pub enum TokenType {
//     /* Keywords */
//     #[token(keyword = "OUTPUT_FORMAT")]
//     OutputFormat,
//
//     #[token(keyword = "OUTPUT_ARCHIVE")]
//     OutputArchive,
//
//     #[token(keyword = "ENTRY")]
//     Entry,
//
//     #[token(keyword = "SECTION")]
//     Section,
//
//     #[token(keyword = "PROVIDE")]
//     Provide,
//
//     /* Delimiters */
//     #[token(delimiter = '{')]
//     LeftBrace,
//
//     #[token(delimiter = '}')]
//     RightBrace,
//
//     #[token(delimiter = '=')]
//     Equals,
//
//     #[token(delimiter = ':')]
//     Colon,
//
//     #[token(delimiter = ';')]
//     Semicolon,
//
//     #[token(delimiter = '(')]
//     LeftParen,
//
//     #[token(delimiter = ')')]
//     RightParen,
//
//     #[token(delimiter = ',')]
//     Comma,
//
//     /* Literals */
//     #[token(string)]
//     String,
//
//     #[token(hex)]
//     Hex,
//
//     #[token(decimal)]
//     Decimal,
//
//     #[token(identifier)]
//     Identifier,
// }
