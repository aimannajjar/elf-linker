use crate::script::{lexer::Lexer, token::Token::OutputFormat};

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Token<'a> {
    /* Keywords */
    OutputFormat,
    OutputArchive,
    Entry,
    Section,
    Provide,

    /* Delimiters */
    LeftBrace,
    RightBrace,
    Equals,

    /* Literals */
    Identifier(&'a str),
    Hex(u32),
    Number(u32),
    String(&'a str),
    LocationCounter,
}

impl<'src> Token<'src> {
    pub(crate) fn scan_token(lexer: &mut Lexer<'src>) -> Option<(Token<'src>, usize)> {
        match lexer.peek_char() {
            None => None,
            Some(c) => match c {
                'O' => {
                    if let Some(slice) = lexer.peek_slice("OUTPUT_FORMAT".len())
                        && slice == "OUTPUT_FORMAT"
                    {
                        Some((OutputFormat, "OUTPUT_FORMAT".len()))
                    } else {
                        None
                    }
                }
                _ => None
            },
        }
    }
}
