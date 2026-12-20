use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Expr, parse_macro_input};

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
    let mut string_exists = false;
    let mut id_exists = false;
    let mut hex_exists = false;
    let mut number_exists = false;
    for variant in &data.variants {
        let token_attr = variant
            .attrs
            .iter()
            .find(|attr| attr.path().is_ident("token"));
        if let Some(attr) = token_attr {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("keyword") {
                    let keyword = meta.value()?.parse::<syn::LitStr>()?.value();
                    let variant_name = &variant.ident;
                    keyword_defintions.push((
                        keyword.len(),
                        quote! {
                            TokenDefinition::Keyword(#keyword, #enum_name::#variant_name)
                        },
                    ));
                } else if meta.path.is_ident("delimiter") {
                    let delimiter = meta.value()?.parse::<syn::LitChar>()?.value();
                    let variant_name = &variant.ident;
                    delimiter_defintions.push(quote! {
                        TokenDefinition::Delimiter(#delimiter, #enum_name::#variant_name)
                    });
                } else if meta.path.is_ident("string") {
                    if string_exists {
                        return Err(syn::Error::new_spanned(
                            meta.path,
                            "cannot have multiple string token types",
                        ));
                    }
                    string_exists = true;
                } else if meta.path.is_ident("identifier") {
                    if id_exists {
                        return Err(syn::Error::new_spanned(
                            meta.path,
                            "cannot have multiple identifier token types",
                        ));
                    }
                    id_exists = true;
                } else if meta.path.is_ident("hex") {
                    if hex_exists {
                        return Err(syn::Error::new_spanned(
                            meta.path,
                            "cannot have multiple hex token types",
                        ));
                    }
                    hex_exists = true;
                } else if meta.path.is_ident("number") {
                    if number_exists {
                        return Err(syn::Error::new_spanned(
                            meta.path,
                            "cannot have multiple identifier number token types",
                        ));
                    }
                    number_exists = true;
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

    Ok(quote! {

        const DELIMITER_DEFINITIONS: [TokenDefinition<#enum_name>; #delimiter_count] = [
            #(#delimiter_defintions),*
        ];

        const KEYWORD_DEFINITIONS: [TokenDefinition<#enum_name>; #keyword_count] = [
            #(#keyword_defintions),*
        ];

        pub struct Tokenizer;

        impl Tokenizer {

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

            pub fn scan_token<'a, T: lex_tokenizer::Lex<'a>>(lexer: &mut T) -> Option<TokenMatch<'a, #enum_name>> {


                // First let's rule out delimiters
                let token_match = DELIMITER_DEFINITIONS
                    .iter()
                    .find_map(|token_def| match token_def {
                        TokenDefinition::Delimiter(c, t) => {
                            if let Some(next) = lexer.peek_char()
                                && next == *c
                            {
                                Some(TokenMatch {
                                    token_type: *t,
                                    slice: lexer.peek_slice(1).unwrap(),
                                })
                            } else {
                                None
                            }
                        }
                        _ => None,
                    });

                if token_match.is_some() {
                    return token_match;
                }

                // It wasn't a delimiter,let's scan ahead as much possible until we run into a
                // delimiter
                let mut id_token_len = 0;
                while let Some(c) = lexer.peek_char_at(id_token_len) && !Tokenizer::is_delimiter(c) {
                    id_token_len += 1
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
                            if let Some(next_slice) = lexer.peek_slice(keyword.len())
                                && next_slice == *keyword
                            {
                                Some(TokenMatch {
                                    token_type: *t,
                                    slice: lexer.peek_slice(keyword.len()).unwrap(),
                                })
                            } else {
                                None
                            }
                        }
                        _ => None,
                    });

                token_match
            }
        }

    })
}
