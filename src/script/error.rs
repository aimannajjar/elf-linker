use std::fmt;

use luxor::{Lex, Lexer};

use crate::script::token::TokenType;

#[derive(Debug)]
pub(crate) enum ErrorKind {
    LexerError(luxor::Error),
    ParseError,
}

#[derive(Debug)]
pub(crate) struct ScriptError(
    pub(crate) ErrorKind,
    pub(crate) String, // message
    pub(crate) String, // source fragment
    pub(crate) usize,  // offset from source where error occurred
    pub(crate) usize,  // line number
);

impl fmt::Display for ScriptError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Syntax Error:\n\n{}: {}\n", &self.4, &self.2)?;
        write!(f, "{:<pad$}^----- ", "", pad = self.3 + 3)?;
        match &self.0 {
            ErrorKind::LexerError(e) => write!(f, "syntax error: {:?}", e),
            ErrorKind::ParseError => write!(f, "{:?}", self.1),
        }
    }
}

impl std::error::Error for ScriptError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        if let ErrorKind::LexerError(ref e) = self.0 {
            return Some(e);
        }
        None
    }
}

impl ScriptError {
    fn error_span(lexer: &Lexer<TokenType>) -> (String, usize) {
        let line = lexer.source().lines().nth(lexer.line()).unwrap_or("");
        let from = (lexer.column() as i32 - 10i32).clamp(0, line.len() as i32) as usize;
        let to = (lexer.column() + 10).clamp(0, line.len());
        let distance = (lexer.column() as i32 - from as i32 - 1i32).clamp(0, line.len() as i32);
        let span = line[from..to].to_string();
        (span, distance as usize)
    }

    pub(super) fn new(message: &str, lexer: &Lexer<TokenType>) -> ScriptError {
        let (span, offset) = Self::error_span(lexer);
        ScriptError(
            ErrorKind::ParseError,
            message.into(),
            span.into(),
            offset,
            lexer.line(),
        )
    }

    pub(super) fn from_lexer(e: luxor::Error, lexer: &Lexer<TokenType>) -> ScriptError {
        let (span, offset) = Self::error_span(lexer);
        ScriptError(
            ErrorKind::LexerError(e),
            "syntax error".into(),
            span.into(),
            offset,
            lexer.line(),
        )
    }
}
