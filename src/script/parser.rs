use std::{collections::HashMap, sync::OnceLock};

use anyhow::Result;
use luxor::{Lex, Lexer, TokenMatch, Tokenizer};

use crate::script::{
    BuildStep, Expression, InputRule, Location, Script, SectionDefinition,
    error::{ErrorKind, ScriptError},
    token::TokenType,
};

type FuncParser<'a> = for<'b> fn(&'b mut Parser<'a>) -> Result<Location, ScriptError>;

struct Parser<'a> {
    lexer: Lexer<'a, TokenType>,
    func_vtable: OnceLock<HashMap<TokenType, FuncParser<'a>>>,
    current_token: Option<Result<TokenMatch<'a, TokenType>, luxor::Error>>,
    script: Script,
}

macro_rules! next_token {
    ($parser:expr) => {
        $parser.next_token()?
    };
}

macro_rules! expect_token {
    ($parser:expr, $type:pat, $msg:expr) => {{
        let token = $parser.next_token()?;
        match token.token_type {
            $type => Ok(token),
            _ => Err(ScriptError::new(
                &format!(
                    "expected: {}, found: {} ({:?})",
                    $msg, token.slice, token.token_type
                ),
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

pub(crate) fn parse_source(source: String) -> Result<Script, ScriptError> {
    let mut parser = Parser::from_source(&source);
    loop {
        let token = parser.next_token();
        if let Err(ref e) = token {
            if let ErrorKind::LexerError(e) = e.0
                && e == luxor::Error::EOF
            {
                break;
            }
        } else if let Err(e) = token {
            return Err(e);
        }

        match token.unwrap().token_type {
            TokenType::OutputFormat => parser.parse_output_format()?,
            TokenType::OutputArch => parser.parse_output_arch()?,
            TokenType::Sections => parser.parse_sections()?,
            TokenType::Entry => parser.parse_entry()?,
            _ => break,
        };
    }

    Ok(parser.script)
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
    fn advance(&mut self) -> Result<luxor::TokenMatch<'a, TokenType>, ScriptError> {
        self.current_token.replace(self.lexer.next_token());
        (*self.current_token.as_ref().unwrap()).map_err(|e| ScriptError::from_lexer(e, &self.lexer))
    }

    fn next_token(&mut self) -> Result<luxor::TokenMatch<'a, TokenType>, ScriptError> {
        if self.current_token.is_none() {
            self.advance()?;
        }
        let current_token = self.current_token.replace(self.lexer.next_token());
        current_token
            .unwrap()
            .map_err(|e| ScriptError::from_lexer(e, &self.lexer))
    }

    fn peek_token(&mut self) -> Result<luxor::TokenMatch<'a, TokenType>, ScriptError> {
        if self.current_token.is_none() {
            let _ = self.advance();
        }
        return (*self.current_token.as_ref().unwrap())
            .map_err(|e| ScriptError::from_lexer(e, &self.lexer));
    }

    fn parse_entry(&mut self) -> Result<(), ScriptError> {
        expect_token!(self, TokenType::LeftParen, '(');
        let entry = expect_identifier!(self).slice;
        expect_token!(self, TokenType::RightParen, ')');
        log::trace!("parsed entry: '{}'", entry);
        self.script.steps.push(BuildStep::SetEntry(entry.into()));
        Ok(())
    }

    fn parse_output_format(&mut self) -> Result<(), ScriptError> {
        expect_token!(self, TokenType::LeftParen, '(');
        let output_formats = self.parse_string_list()?;
        log::trace!("parsed output formats: {:?}", output_formats);
        self.script.output_format = output_formats;
        Ok(())
    }

    fn parse_output_section(&mut self, output_section: &'a str) -> Result<(), ScriptError> {
        // `{ input rules }`
        expect_token!(self, TokenType::LeftBrace, '{');
        let rules = self.parse_input_rules()?;

        let def = SectionDefinition {
            name: output_section.to_string(),
            rules,
        };

        log::trace!("parsed output_section: {}", output_section);
        self.script.steps.push(BuildStep::DefineSection(def));

        Ok(())
    }

    fn parse_arg_list(&mut self) -> Result<Vec<TokenMatch<'a, TokenType>>, ScriptError> {
        expect_token!(self, TokenType::LeftParen, '(');
        let mut args = Vec::new();
        let mut token = next_token!(self);
        loop {
            match token.token_type {
                TokenType::RightParen => break,
                TokenType::Identifier | TokenType::Decimal | TokenType::Hex | TokenType::String => {
                    args.push(token)
                }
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

        let name_token = args.get(0).unwrap();
        let addr_token = args.get(1).unwrap();
        if name_token.token_type != TokenType::String {
            return Err(invalid_err);
        }

        let name = name_token.slice.trim_matches('"');
        let addr;

        if let Some(loc) = self.try_parse_numerical_token(addr_token)? {
            addr = loc;
        } else if addr_token.token_type == TokenType::Identifier && addr_token.slice == "." {
            addr = Location::CurrentCounter;
        } else {
            return Err(ScriptError::new(
                "currenlty only location counter '.' or literal addresses are supported in SEGMENT_START",
                &self.lexer,
            ));
        }

        self.script
            .steps
            .push(BuildStep::DefineSegment(name.to_string(), addr));

        Ok(addr)
    }

    fn parse_align(&mut self) -> Result<Location, ScriptError> {
        let args = self.parse_arg_list()?;
        let invalid_err = ScriptError::new("ALIGN arugments incorrect", &self.lexer);

        if args.len() != 1 {
            return Err(invalid_err);
        }

        let addr = args.get(0).unwrap();
        let Location::Literal(alignment) =
            self.try_parse_numerical_token(addr)?.ok_or(invalid_err)?
        else {
            return Err(ScriptError::new(
                "currently ALIGN only supports literals",
                &self.lexer,
            ));
        };
        Ok(Location::AlignCounter(alignment))
    }

    fn parse_sections(&mut self) -> Result<(), ScriptError> {
        // { .. list of statements .. }
        expect_token!(self, TokenType::LeftBrace, '{');
        loop {
            let token = next_token!(self);
            if token.token_type == TokenType::RightBrace {
                break;
            }

            self.parse_statement(token)?;
        }

        Ok(())
    }

    fn parse_statement(&mut self, token: TokenMatch<'a, TokenType>) -> Result<(), ScriptError> {
        match token.token_type {
            TokenType::Provide => self.parse_provide()?,
            TokenType::Identifier => {
                // This could be a start of an assignment or output section
                let next_token = self.peek_token()?;
                match next_token.token_type {
                    TokenType::Equals => {
                        self.advance()?;
                        let name = token.slice;
                        let expr = self.parse_expression()?;
                        expect_token!(self, TokenType::Semicolon, ';');
                        log::trace!("parsed an assignment: {} = {:?}", token.slice, expr);

                        self.script.steps.push(match name {
                            "." => BuildStep::UpdateCounter(expr),
                            _ => BuildStep::DefineSymbol(name.to_string(), expr),
                        });
                    }
                    TokenType::Colon => {
                        self.advance()?;
                        self.parse_output_section(token.slice)?
                    }
                    _ => todo!(),
                }
            }
            _ => {
                return Err(ScriptError::new("invalid statement", &self.lexer));
            }
        };
        Ok(())
    }

    fn try_parse_numerical_token(
        &mut self,
        token: &TokenMatch<'a, TokenType>,
    ) -> Result<Option<Location>, ScriptError> {
        Ok(match token.token_type {
            TokenType::Decimal => Some(Location::Literal(token.slice.parse::<u64>().map_err(
                |_| {
                    ScriptError::new(
                        &format!("invalid decimal number: {}", token.slice),
                        &self.lexer,
                    )
                },
            )?)),
            TokenType::Hex => Some(Location::Literal(
                u64::from_str_radix(&token.slice[2..], 16).map_err(|_| {
                    ScriptError::new(&format!("invalid hex number: {}", token.slice), &self.lexer)
                })?,
            )),
            _ => None,
        })
    }

    fn recurse_expressions(
        &mut self,
        mut locs: Vec<Location>,
    ) -> Result<Vec<Location>, ScriptError> {
        // check for operators
        if let Ok(peek_token) = self.peek_token()
            && peek_token.token_type == TokenType::Plus
        {
            self.advance()?;
            let expr = self.parse_expression()?;
            locs.extend(expr.0);
            return Ok(locs);
        }
        Ok(locs)
    }

    fn parse_expression(&mut self) -> Result<Expression, ScriptError> {
        // Valid expressions are function call, constants, location counter or numerical literals
        let mut locs = Vec::new();

        let token = next_token!(self);
        let loc = self.try_parse_numerical_token(&token)?;
        if let Some(loc) = loc {
            locs.push(loc);
            let locs = self.recurse_expressions(locs)?;
            return Ok(Expression(locs));
        }

        if token.token_type == TokenType::SizeOfHeaders {
            // this is a constant
            // TODO handle actual evaluation
            locs.push(Location::SizeOfHeaders);
            let locs = self.recurse_expressions(locs)?;
            return Ok(Expression(locs));
        } else if token.token_type == TokenType::Identifier {
            let identifier = token.slice;
            if identifier != "." {
                return Err(ScriptError::new(
                    "invalid location expression, only . can be used on right hand side",
                    &self.lexer,
                ));
            }

            locs.push(Location::CurrentCounter);
            let locs = self.recurse_expressions(locs)?;
            return Ok(Expression(locs));
            // We use u64::MAX to represent location counter for now
        }

        // Not a number, try to look for a valid function
        let vtable = self
            .func_vtable
            .get()
            .expect("BUG: vtable has not been initialized");

        if let Some(parser) = vtable.get(&token.token_type) {
            let loc = parser(self)?;
            locs.push(loc);
            let locs = self.recurse_expressions(locs)?;
            return Ok(Expression(locs));
        }

        Err(ScriptError::new(
            "invalid location expression: {}",
            &self.lexer,
        ))
    }

    fn parse_assignment(&mut self) -> Result<(&'a str, Expression), ScriptError> {
        // `symbol = value`  where value can be any location expressoin
        let name = expect_identifier!(self).slice;
        expect_token!(self, TokenType::Equals, '=');
        let value = self.parse_expression()?;

        log::trace!("parsed location assignment: {} = {:?}", name, value);

        Ok((name, value))
    }

    fn parse_provide(&mut self) -> Result<(), ScriptError> {
        // `PROVIDE ( assignment_statement );
        expect_token!(self, TokenType::LeftParen, '(');
        let (name, val) = self.parse_assignment()?;
        expect_token!(self, TokenType::RightParen, ')');
        expect_token!(self, TokenType::Semicolon, ';');
        log::trace!("parsed provide: {} = {:?}", name, val);
        self.script
            .steps
            .push(BuildStep::DefineSymbol(name.to_string(), val));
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

        log::trace!("parsed output arch: {}", output_arch);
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

    fn parse_input_rules(&mut self) -> Result<Vec<InputRule>, ScriptError> {
        // list of rules were each rule
        let mut rules = Vec::new();
        let mut token = next_token!(self);
        loop {
            match token.token_type {
                TokenType::RightBrace => break,
                TokenType::Asterisk => {
                    // parse merge rule: `*( identifier )`
                    // TODO: allow multiple sections per rule, e.g. `*( identifier1 identifier2 )`
                    expect_token!(self, TokenType::LeftParen, '(');
                    let name = expect_identifier!(self).slice;
                    rules.push(InputRule::MergeSections(name.to_string()));
                    expect_token!(self, TokenType::RightParen, ')');
                    token = next_token!(self);
                }
                _ => return Err(ScriptError::new("invalid input rule", &self.lexer)),
            }
        }

        Ok(rules)
    }
}
