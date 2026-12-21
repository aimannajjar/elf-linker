# simple-lexer

A simple, easy-to-use lexer generator that can parse generic syntax into token stream:


```rust
use simple_lexer::{TokenDefinition, TokenMatch};
use simple_lexer_macros::Tokenize;

// --------- Define your language tokens ------
#[derive(Tokenize, Debug, Clone, Copy)]
pub enum TokenType {
    /* Keywords */
    #[token(keyword = "import")]
    Import,

    /* Delimiters */
    #[token(delimiter = '{')]
    LeftBrace,

    #[token(delimiter = '}')]
    RightBrace,

    #[token(delimiter = '=')]
    Equals,

    #[token(delimiter = ':')]
    Colon,

    #[token(delimiter = ';')]
    Semicolon,

    #[token(delimiter = ',')]
    Comma,

    /* Literals */
    #[token(string)]
    String,

    #[token(hex)]
    Hex,

    #[token(decimal)]
    Decimal,

    #[token(identifier)]
    Identifier,
}

// ----------- Using the Lexer ------------
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let src = "
            import utils;
            MyDoc = { 
                Field1: \"This is a string literal\", 
                Field2: 0xDEADBEEF,
            };
        ";
    let mut lexer = Lexer::from_source(src);
    loop {
        match lexer.next_token() {
            Ok(token) => println!("Token: {:?} = {:?} ", token.token_type, token.slice),
            Err(e) if e == simple_lexer::Error::EOF => break,
            Err(e) => {
                println!("Error: {}", e);
                return Err(e.into());
            }
        }
    }

    /* OUTPUT:
     * -------
     * Token: Import = "import"
     * Token: Identifier = "utils"
     * Token: Semicolon = ";"
     * Token: Identifier = "MyDoc"
     * Token: Equals = "="
     * Token: LeftBrace = "{"
     * Token: Identifier = "Field1"
     * Token: Colon = ":"
     * Token: String = "\"This is a string literal\""
     * Token: Comma = ","
     * Token: Identifier = "Field2"
     * Token: Colon = ":"
     * Token: Hex = "0xDEADBEEF"
     * Token: Comma = ","
     * Token: RightBrace = "}"
     * Token: Semicolon = ";"
     ***/

    Ok(())
}

```

