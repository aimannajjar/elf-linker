use luxor::{Lexer, Luxor};

/// TokenType defines the actual list of tokens we are looking for during a scan
#[derive(Debug, Luxor, PartialEq, Eq, Clone, Copy, Hash)]
#[allow(dead_code)]
pub enum TokenType {
    /* Markers */
    #[token(eof)]
    EOF,

    /* Keywords */
    #[token(keyword = "OUTPUT_FORMAT")]
    OutputFormat,

    #[token(keyword = "OUTPUT_ARCH")]
    OutputArch,

    #[token(keyword = "ENTRY")]
    Entry,

    #[token(keyword = "SECTIONS")]
    Sections,

    #[token(keyword = "PROVIDE")]
    Provide,

    /* Functions that return values */
    #[token(keyword = "ALIGN")]
    Align,

    #[token(keyword = "SEGMENT_START")]
    SegmentStart,

    /* Constants */
    #[token(keyword = "SIZEOF_HEADERS")]
    SizeOfHeaders,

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

    #[token(delimiter = '(')]
    LeftParen,

    #[token(delimiter = ')')]
    RightParen,

    #[token(delimiter = ',')]
    Comma,

    #[token(delimiter = '+')]
    Plus,

    #[token(delimiter = '*')]
    Asterisk,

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
