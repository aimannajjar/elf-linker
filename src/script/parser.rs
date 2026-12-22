use luxor::{Lex, Lexer, Tokenizer};

use crate::script::{Script, error::ScriptError, token::TokenType};

struct Parser<'a> {
    lexer: Lexer<'a, TokenType>,
    script: Script,
}


struct Location(u64);

macro_rules! expect_token {
    ($self:expr, $type:pat, $msg:expr) => {{
        let token = $self
            .lexer
            .next_token()
            .map_err(|e| ScriptError::from_lexer(e, &$self.lexer))?;
        match token.token_type {
            $type => Ok(()),
            _ => Err(ScriptError::new(
                &format!("expected {}", $msg),
                &$self.lexer,
            )),
        }?;
        token
    }};
}

macro_rules! expect_identifier {
    ($self:expr) => {
        expect_token!($self, TokenType::Identifier, "identifier")
    };
}

pub(crate) fn parse_source(source: String) -> Result<(), ScriptError> {
    let mut parser = Parser {
        lexer: Lexer::from_source(&source),
        script: Script::empty(),
    };

    loop {
        let token = parser.next_token();
        if let Err(e) = token {
            if e != luxor::Error::EOF {
                return Err(ScriptError::from_lexer(e, &parser.lexer));
            }
            break;
        }

        match token.unwrap().token_type {
            TokenType::OutputFormat => parser.parse_output_format()?,
            TokenType::OutputArch => parser.parse_output_arch()?,
            TokenType::Entry => parser.parse_entry()?,
            _ => break,
        };
    }

    Ok(())
}

impl<'a> Parser<'a> {
    fn next_token(&mut self) -> Result<luxor::TokenMatch<'a, TokenType>, luxor::Error> {
        self.lexer.next_token()
    }

    fn parse_entry(&mut self) -> Result<(), ScriptError> {
        expect_token!(self, TokenType::LeftParen, '(');
        let entry = expect_identifier!(self).slice;
        expect_token!(self, TokenType::RightParen, ')');
        log::debug!("Parsed entry: '{}'", entry);
        self.script.entry.replace(entry.to_string());
        Ok(())
    }

    fn parse_output_format(&mut self) -> Result<(), ScriptError> {
        expect_token!(self, TokenType::LeftParen, '(');
        let output_formats = self.parse_string_list()?;
        log::debug!("Parsed output formats: {:?}", output_formats);
        self.script.output_format = output_formats;
        Ok(())
    }

    fn parse_expression(&mut self) -> Result<Location, ScriptError> {


        Ok(Location(0x40))
    }

    fn parse_assignment(&mut self) -> Result<(), ScriptError> {
        let name = expect_identifier!(self).slice;
        expect_token!(self, TokenType::Equals, '=');
        let value = self.parse_expression()?;

        Ok(())
    }

    fn parse_provide(&mut self) -> Result<(), ScriptError> {
        // OUTPUT_ARCH(...) where .. can be a string, an identifier or identifier:identifier
        expect_token!(self, TokenType::LeftParen, '(');
        self.parse_assignment()?;

        Ok(())
    }

    fn parse_output_arch(&mut self) -> Result<(), ScriptError> {
        // OUTPUT_ARCH(...) where .. can be a string, an identifier or identifier:identifier
        expect_token!(self, TokenType::LeftParen, '(');
        let mut output_arch = String::new();

        let token = expect_token!(
            self,
            TokenType::String | TokenType::Identifier,
            "an identifier or double quote-enclosed string"
        );

        match token.token_type {
            TokenType::String => {
                output_arch.push_str(token.slice.trim_matches('"'));
                expect_token!(self, TokenType::RightParen, ")");
            }
            TokenType::Identifier => {
                output_arch.push_str(&format!("{}", token.slice));
                let arch_remainder = expect_token!(
                    self,
                    TokenType::Colon | TokenType::RightParen,
                    "a colon ':' or a right parenthesis ')'"
                );

                if arch_remainder.token_type == TokenType::Colon {
                    let arch_remainder = expect_identifier!(self);
                    output_arch.push_str(&format!(":{}", arch_remainder.slice));

                    expect_token!(self, TokenType::RightParen, ")");
                }
            }
            _ => unreachable!(), // ruled out by expect_token at entry
        }

        log::debug!("Parsed output arch: {}", output_arch);
        self.script.output_arch.replace(output_arch);
        Ok(())
    }

    fn parse_string_list(&mut self) -> Result<Vec<String>, ScriptError> {
        let mut strings = Vec::new();
        loop {
            let token = expect_token!(self, TokenType::String, "a double quote-enclosed string");
            strings.push(token.slice.trim_matches('"').to_string());

            let token = expect_token!(
                self,
                TokenType::Comma | TokenType::RightParen,
                "a right parenthsis ')' or a comma ',' "
            );

            if token.token_type == TokenType::RightParen {
                break;
            }
        }
        Ok(strings)
    }
}
