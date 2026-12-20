use lex_tokenizer::{TokenDefinition, TokenMatch};
use lex_tokenizer_macros::Tokenize;

use crate::script::lexer::Lexer;

/// TokenType defines the actual list of tokens we are looking for during a scan
#[derive(Debug, Tokenize, PartialEq, Eq, Clone, Copy)]
#[allow(dead_code)]
pub(crate) enum TokenType {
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

    /* Literals */
    // Identifier(&'src str),
    // Hex(u32),
    // Number(u32),
    // String(&'a str),

}


#[derive(Debug)]
pub(crate) struct Token<'src> {
    pub(crate) token_type: TokenType,
    pub(crate) slice: &'src str,
}

impl<'src> From<TokenMatch<'src, TokenType>> for Token<'src> {
    fn from(value: TokenMatch<'src, TokenType>) -> Self {
        Self {
            token_type: value.token_type,
            slice: value.slice,
        }
    }
}

impl<'src> Token<'src> {
    pub(crate) fn scan_token(lexer: &mut Lexer<'src>) -> Option<Token<'src>> {
        match Tokenizer::scan_token(lexer) {
            Some(token_match) => Some(token_match.into()),
            None => None,
        }
    }
}
