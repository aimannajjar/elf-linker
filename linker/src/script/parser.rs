use simple_lexer::{Lex, Lexer, Tokenizer};

use crate::script::Script;

#[derive(Debug, thiserror::Error)]
pub(crate) enum ScriptError {
    #[error("error parsing script")]
    LexerError(#[from] simple_lexer::Error),
}

pub(crate) struct Parser {
    source: String,
}

impl Parser {
    pub(crate) fn from_source(source: String) -> Self {
        Self { source }
    }

    pub(crate) fn parse(self) -> Result<Script, ScriptError> {
        // let mut lexer = Lexer::from_source(&self.source);
        todo!()

        // let token = lexer.next_token()?;
        // println!("token: {:?}", token);
        //
        // Ok(Script {
        //     output_sections: Vec::new(),
        // })
    }
}
