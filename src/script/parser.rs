use std::{collections::HashMap, sync::OnceLock};

use anyhow::Result;
use luxor::{Lex, Lexer, TokenMatch, Tokenizer};

use crate::script::{Script, error::ScriptError, token::TokenType};

type FuncParser<'a> = for<'b> fn(&'b mut Parser<'a>) -> Result<Location, ScriptError>;

struct Parser<'a> {
    lexer: Lexer<'a, TokenType>,
    func_vtable: OnceLock<HashMap<TokenType, FuncParser<'a>>>,
    current_token: Option<Result<TokenMatch<'a, TokenType>, luxor::Error>>,
    script: Script,
}

#[derive(Debug)]
struct Location(u64);

macro_rules! next_token {
    ($parser:expr) => {
        $parser
            .next_token()
            .map_err(|e| ScriptError::from_lexer(e, &$parser.lexer))?
    };
}

macro_rules! expect_token {
    ($parser:expr, $type:pat, $msg:expr) => {{
        let token = $parser
            .next_token()
            .map_err(|e| ScriptError::from_lexer(e, &$parser.lexer))?;
        match token.token_type {
            $type => Ok(token),
            _ => Err(ScriptError::new(
                &format!("expected {}", $msg),
                &$parser.lexer,
            )),
        }?
    }};
}

macro_rules! expect_identifier {
    ($self:expr) => {
        expect_token!($self, TokenType::Identifier, "identifier")
    };
}

pub(crate) fn parse_source(source: String) -> Result<(), ScriptError> {
    let mut parser = Parser::from_source(&source);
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
            TokenType::Sections => parser.parse_sections()?,
            TokenType::Entry => parser.parse_entry()?,
            _ => break,
        };
    }

    Ok(())
}

impl<'a> Parser<'a> {
    fn from_source(source: &'a str) -> Self {
        let mut parser = Parser {
            lexer: Lexer::from_source(&source),
            script: Script::empty(),
            current_token: None,
            func_vtable: OnceLock::new(),
        };
        parser.initialize_vtable();
        parser
    }

    fn initialize_vtable(&mut self) {
        self.func_vtable.get_or_init(|| {
            let mut map: HashMap<TokenType, FuncParser<'a>> = HashMap::new();
            map.insert(TokenType::Align, Parser::parse_align);
            map.insert(TokenType::SegmentStart, Parser::parse_segment_start);

            map
        });
    }

    // This discards current token, most likely you want next_token
    fn advance(&mut self) -> Result<luxor::TokenMatch<'a, TokenType>, luxor::Error> {
        self.current_token.replace(self.lexer.next_token());
        *self.current_token.as_ref().unwrap()
    }

    fn next_token(&mut self) -> Result<luxor::TokenMatch<'a, TokenType>, luxor::Error> {
        if self.current_token.is_none() {
            self.advance();
        }
        let current_token = self.current_token.replace(self.lexer.next_token());
        current_token.unwrap()
    }

    fn peek_token(&mut self) -> &Result<luxor::TokenMatch<'a, TokenType>, luxor::Error> {
        if self.current_token.is_none() {
            self.advance();
        }
        return self.current_token.as_ref().unwrap();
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

    fn parse_arg_list(&mut self) -> Result<Vec<TokenMatch<'a, TokenType>>, ScriptError> {
        expect_token!(self, TokenType::LeftParen, '(');
        let mut args = Vec::new();
        let mut token = next_token!(self);
        loop {
            match token.token_type {
                TokenType::RightParen => break,
                TokenType::Identifier | TokenType::Hex | TokenType::String => args.push(token),
                _ => return Err(ScriptError::new("invalid argument", &self.lexer)),
            }
            token = next_token!(self);
            if token.token_type == TokenType::RightParen {
                break;
            } else if token.token_type == TokenType::Comma {
                token = next_token!(self);
                continue;
            }
            return Err(ScriptError::new("invalid argument list", &self.lexer));
        }

        Ok(args)
    }

    fn parse_segment_start(&mut self) -> Result<Location, ScriptError> {
        let args = self.parse_arg_list()?;
        let invalid_err = ScriptError::new("SEGMENT_START arugments incorrect", &self.lexer);

        if args.len() != 2 {
            return Err(invalid_err);
        }

        let name = args.get(0).unwrap();
        let addr = args.get(1).unwrap();
        if name.token_type != TokenType::String
            || (addr.token_type != TokenType::Decimal && addr.token_type != TokenType::Hex)
        {
            return Err(invalid_err);
        }
        let addr = self.try_parse_numerical_token(addr)?.ok_or(invalid_err)?;

        // TODO: use segment_name's base address if available

        Ok(Location(addr))
    }

    fn parse_align(&mut self) -> Result<Location, ScriptError> {
        todo!()
    }

    fn parse_sections(&mut self) -> Result<(), ScriptError> {
        // { .. list of statements .. }
        expect_token!(self, TokenType::LeftBrace, '{');
        loop {
            let token = next_token!(self);
            if token.token_type == TokenType::RightBrace {
                // end of list
                break;
            }

            self.parse_statement(token)?;
        }

        expect_token!(self, TokenType::RightBrace, '}');

        Ok(())
    }

    fn parse_statement(&mut self, token: TokenMatch<TokenType>) -> Result<(), ScriptError> {
        match token.token_type {
            TokenType::Provide => self.parse_provide()?,
            TokenType::Identifier => {
                // This could be a start of an assignment or output section
                let next_token = next_token!(self);
                match next_token.token_type {
                    TokenType::Equals => {
                        let value = self.parse_expression()?;
                        log::debug!("Parsed an assignment: {} = {:?}", token.slice, value);
                    }
                    _ => todo!(),
                }
            }
            _ => return Err(ScriptError::new("invalid statement", &self.lexer)),
        };
        Ok(())
    }

    fn try_parse_numerical_token(
        &mut self,
        token: &TokenMatch<'a, TokenType>,
    ) -> Result<Option<u64>, ScriptError> {
        Ok(match token.token_type {
            TokenType::Decimal => Some(token.slice.parse::<u64>().map_err(|_| {
                ScriptError::new(
                    &format!("invalid decimal number: {}", token.slice),
                    &self.lexer,
                )
            })?),
            TokenType::Hex => Some(u64::from_str_radix(&token.slice[2..], 16).map_err(|_| {
                ScriptError::new(&format!("invalid hex number: {}", token.slice), &self.lexer)
            })?),
            _ => None,
        })
    }

    fn recurse_expressions(&mut self, curr: Location) -> Result<Location, ScriptError> {
        // check for operators
        if let Ok(peek_token) = self.peek_token()
            && peek_token.token_type == TokenType::Plus
        {
            self.advance()
                .map_err(|e| ScriptError::from_lexer(e, &self.lexer))?;
            let loc = self.parse_expression()?;
            return Ok(Location(loc.0 + curr.0));
        }
        Ok(curr)
    }

    fn parse_expression(&mut self) -> Result<Location, ScriptError> {
        // Valid expressions are function, contants or numerical literals

        // TODO: handle constant evlauation
        const SIZEOF_HEADERS: u64 = 0;

        let token = next_token!(self);
        let loc = self.try_parse_numerical_token(&token)?;
        if let Some(loc) = loc {
            return Ok(self.recurse_expressions(Location(loc))?);
        }

        if token.token_type == TokenType::SizeOfHeaders {
            // this is a constant
            // TODO handle actual evaluation
            return Ok(self.recurse_expressions(Location(SIZEOF_HEADERS))?);
        }

        // Not a number, try to look for a valid function
        let vtable = self
            .func_vtable
            .get()
            .expect("BUG: vtable has not been initialized");

        if let Some(parser) = vtable.get(&token.token_type) {
            let loc = parser(self)?;
            return self.recurse_expressions(loc);
        }

        Err(ScriptError::new("invalid location expression", &self.lexer))
    }

    fn parse_assignment(&mut self) -> Result<(), ScriptError> {
        // `symbol = value`  where value can be any location expressoin
        let name = expect_identifier!(self).slice;
        expect_token!(self, TokenType::Equals, '=');
        let value = self.parse_expression()?;

        log::debug!("Parsed location assignment: {} = {:?}", name, value);

        Ok(())
    }

    fn parse_provide(&mut self) -> Result<(), ScriptError> {
        // `PROVIDE ( assignment_statement );
        expect_token!(self, TokenType::LeftParen, '(');
        self.parse_assignment()?;
        expect_token!(self, TokenType::RightParen, ')');
        expect_token!(self, TokenType::Semicolon, ';');
        Ok(())
    }

    fn parse_output_arch(&mut self) -> Result<(), ScriptError> {
        // `OUTPUT_ARCH(...)` where .. can be a string, an identifier or identifier:identifier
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
