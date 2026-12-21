use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, parse_macro_input};

#[proc_macro_derive(Tokenize, attributes(token))]
pub fn derive_tokenize(input: TokenStream) -> TokenStream {
    let mut input = parse_macro_input!(input as DeriveInput);
    expand_derive(&mut input)
        .unwrap_or_else(|err| err.to_compile_error())
        .into()
}

// #[rustfmt::skip]
fn expand_derive(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let Data::Enum(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "Tokenize only supports enums",
        ));
    };

    let enum_name = &input.ident;
    let mut delimiter_defintions = Vec::new();
    let mut keyword_defintions = Vec::new();
    let mut string_definition = None;
    let mut id_definition = None;
    let mut hex_definition = None;
    let mut dec_definition = None;
    for variant in &data.variants {
        let token_attr = variant
            .attrs
            .iter()
            .find(|attr| attr.path().is_ident("token"));
        if let Some(attr) = token_attr {
            attr.parse_nested_meta(|meta| {
                let variant_name = &variant.ident;
                if meta.path.is_ident("keyword") {
                    let keyword = meta.value()?.parse::<syn::LitStr>()?.value();
                    keyword_defintions.push((
                        keyword.len(),
                        quote! {
                            TokenDefinition::Keyword(#keyword, #enum_name::#variant_name)
                        },
                    ));
                } else if meta.path.is_ident("delimiter") {
                    let delimiter = meta.value()?.parse::<syn::LitChar>()?.value();
                    delimiter_defintions.push(quote! {
                        TokenDefinition::Delimiter(#delimiter, #enum_name::#variant_name)
                    });
                } else if meta.path.is_ident("string") {
                    if string_definition.is_some() {
                        return Err(syn::Error::new_spanned(
                            meta.path,
                            "cannot have multiple string token types",
                        ));
                    }
                    string_definition = Some(quote! {
                        Some(TokenDefinition::LiteralString(#enum_name::#variant_name))
                    });
                } else if meta.path.is_ident("identifier") {
                    if id_definition.is_some() {
                        return Err(syn::Error::new_spanned(
                            meta.path,
                            "cannot have multiple identifier token types",
                        ));
                    }
                    id_definition = Some(quote! {
                        Some(TokenDefinition::Identifier(#enum_name::#variant_name))
                    });
                } else if meta.path.is_ident("hex") {
                    if hex_definition.is_some() {
                        return Err(syn::Error::new_spanned(
                            meta.path,
                            "cannot have multiple hex token types",
                        ));
                    }
                    hex_definition = Some(quote! {
                        Some(TokenDefinition::LiteralHex(#enum_name::#variant_name))
                    });
                } else if meta.path.is_ident("decimal") {
                    if dec_definition.is_some() {
                        return Err(syn::Error::new_spanned(
                            meta.path,
                            "cannot have multiple decimal token types",
                        ));
                    }
                    dec_definition = Some(quote! {
                        Some(TokenDefinition::LiteralDecimal(#enum_name::#variant_name))
                    });
                } else if meta.path.is_ident("identifier") {
                } else {
                    return Err(meta.error("unsupported token class"));
                }

                Ok(())
            })?;
        }
    }

    let delimiter_count = delimiter_defintions.len();
    let keyword_count = keyword_defintions.len();

    keyword_defintions.sort_by(|a, b| b.0.cmp(&a.0));
    let keyword_defintions = keyword_defintions.into_iter().map(|e| e.1);
    let string_definition = string_definition.unwrap_or(quote! { None });
    let hex_definition = hex_definition.unwrap_or(quote! { None });
    let dec_definition = dec_definition.unwrap_or(quote! { None });
    let id_definition = id_definition.unwrap_or(quote! { None });

    Ok(quote! {

        const DELIMITER_DEFINITIONS: [TokenDefinition<#enum_name>; #delimiter_count] = [
            #(#delimiter_defintions),*
        ];

        const KEYWORD_DEFINITIONS: [TokenDefinition<#enum_name>; #keyword_count] = [
            #(#keyword_defintions),*
        ];

        use ::simple_lexer::{Lex, Lexer, Tokenizer};

        impl<'a> Tokenizer<'a, #enum_name> for Lexer<'a, #enum_name> {

            fn next_token(&mut self) -> Result<TokenMatch<'a, #enum_name>, ::simple_lexer::Error> {
                // consume whitespaces
                while let Some(c) = self.peek_char()
                    && c.is_whitespace()
                {
                    self.next_char();
                }

                if self.peek_char().is_none() {
                    return Err(::simple_lexer::Error::EOF);
                }

                let tok = self.scan_token()?;
                self.advance(tok.slice.len());
                Ok(tok)
            }


            fn is_delimiter(c: char) -> bool {
                if c.is_whitespace() {
                    return true
                }

                DELIMITER_DEFINITIONS.iter().find(|delim| {
                    if let TokenDefinition::Delimiter(delim, _) = delim && c == *delim {
                        return true
                    }
                    false
                }).is_some()
            }

            fn scan_token(&mut self) -> Result<TokenMatch<'a, #enum_name>, ::simple_lexer::Error> {
                let string_definition: Option<TokenDefinition<#enum_name>> = #string_definition;
                let dec_def: Option<TokenDefinition<#enum_name>> = #dec_definition;
                let hex_def: Option<TokenDefinition<#enum_name>> = #hex_definition;
                let id_def: Option<TokenDefinition<#enum_name>> = #id_definition;

                // First let's rule out delimiters
                let token_match = DELIMITER_DEFINITIONS
                    .iter()
                    .find_map(|token_def| match token_def {
                        TokenDefinition::Delimiter(c, t) => {
                            if let Some(next) = self.peek_char()
                                && next == *c
                            {
                                Some(TokenMatch {
                                    token_type: *t,
                                    slice: self.peek_slice(1).unwrap(),
                                })
                            } else {
                                None
                            }
                        }
                        _ => None
                    });

                if token_match.is_some() {
                    return Ok(token_match.unwrap());
                }


                // Is it a string?
                if let Some(string_definition) = string_definition &&
                   let Some(c) = self.peek_char() && c == '"' &&
                   let TokenDefinition::LiteralString(string_type) = string_definition {

                    let mut str_token_len = 1;
                    while let Some(c) = self.peek_char_at(str_token_len) && c != '"' {
                        str_token_len += 1
                    }

                    let end = self.peek_char_at(str_token_len).ok_or(::simple_lexer::Error::UnterminatedStringLiteral)?;
                    if end != '"' {
                        return Err(::simple_lexer::Error::UnterminatedStringLiteral)
                    }

                    return Ok(TokenMatch {
                        token_type: string_type,
                        slice: self.peek_slice(str_token_len+1).unwrap(),
                    })
                }

                // Maybe a number
                if let Some(c) = self.peek_char() && c.is_digit(10) {
                    // let's check if it's a hexadecmial
                    if let Some(c) = self.peek_char_at(1) && c == 'x' &&
                       let Some(hex_def) = hex_def &&
                       let TokenDefinition::LiteralHex(hex_type) = hex_def {
                            let mut hex_len = 2;
                            while let Some(c) = self.peek_char_at(hex_len) && ! Self::is_delimiter(c) {
                                if !c.is_digit(16) {
                                    return Err(::simple_lexer::Error::InvalidHex)
                                }
                                hex_len += 1
                            }

                            return Ok(TokenMatch {
                                token_type: hex_type,
                                slice: self.peek_slice(hex_len).unwrap(),
                            });
                    }  else {
                         // maybe a decimal
                         if let Some(dec_def) = dec_def &&
                            let TokenDefinition::LiteralDecimal(dec_type) = dec_def {
                               let mut dec_len = 1;
                               while let Some(c) = self.peek_char_at(dec_len) && ! Self::is_delimiter(c) {
                                   if !c.is_digit(10) {
                                       return Err(::simple_lexer::Error::InvalidDecimal)
                                   }
                                   dec_len += 1
                               }

                               return Ok(TokenMatch {
                                   token_type: dec_type,
                                   slice: self.peek_slice(dec_len).unwrap(),
                               });
                         }
                    }
                }

                // It wasn't a delimiter nor literal string,let's scan ahead as much possible until we run into a
                // delimiter and test for keywords
                let mut id_token_len = 0;
                while let Some(c) = self.peek_char_at(id_token_len) && ! Self::is_delimiter(c) {
                    id_token_len += 1;
                }

                let token_match = KEYWORD_DEFINITIONS
                    .iter()
                    .filter(|def| {
                        if let TokenDefinition::Keyword(keyword, _) = def && keyword.len() == id_token_len {
                            return true;
                        }
                        false
                    })
                    .find_map(|token_def| match token_def {
                        TokenDefinition::Keyword(keyword, t) => {
                            if let Some(next_slice) = self.peek_slice(keyword.len())
                                && next_slice == *keyword
                            {
                                Some(TokenMatch {
                                    token_type: *t,
                                    slice: self.peek_slice(keyword.len()).unwrap(),
                                })
                            } else {
                                None
                            }
                        }
                        _ => None,
                    });

                if token_match.is_some() {
                    return Ok(token_match.unwrap())
                }


                // Must be an identiifer
                if let Some(id_def) = id_def && 
                    let TokenDefinition::Identifier(id_type) = id_def {
                    return Ok(TokenMatch {
                        token_type: id_type,
                        slice: self.peek_slice(id_token_len).unwrap(),
                    })
                }

                return Err(::simple_lexer::Error::NoMatch);
            }
        }

    })
}
