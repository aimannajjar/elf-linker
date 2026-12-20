use crate::script::{Script, lexer::Lexer};

#[derive(Debug, thiserror::Error)]
pub(crate) enum ScriptError {

}

struct Parser {
    source: String,
}


impl Parser {
    pub(crate) fn from_source(source: String) -> Self {
        Self {
            source
        }
    }


    pub(crate) fn parse(self) -> Result<Script, ScriptError> {

        let lexer = Lexer::from_source(&self.source);

        todo!()

    }
}
