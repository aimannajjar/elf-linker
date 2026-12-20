use simple_lexer::{Lexer, Luxor};

use crate::script::{Script, token::TokenType};

#[derive(Debug, thiserror::Error)]
pub(crate) enum ScriptError {

}

pub(crate) struct Parser {
    source: String,
}


impl Parser {
    pub(crate) fn from_source(source: String) -> Self {
        Self {
            source
        }
    }

    pub(crate) fn parse(self) -> Result<Script, ScriptError> {
        let mut lexer: Luxor<Lexer, TokenType> = Luxor::from_source(&self.source);

        if let Some(token) = lexer.next_token() {
            println!("token: {:?}", token);
        }

        Ok(Script { output_sections: Vec::new() })

    }
}
