use std::fmt::Display;

#[derive(Debug, Clone, PartialEq)]

pub enum TokenType {
    INTEGER,
    PLUS,
    SUB,
    MUL,
    DIV,
    EOF,
    LPAREN,
    RPAREN,
    ASSIGN,
    SEMI,
    DOT,
    IF,
    ID(String),
    WHILE,
    LET,
    PRINT,
    RETURN,
    BEGIN,
    END,
    PROGRAM,
    VAR,
    DIVINT,
    REAL,
}

// impl Display for TokenType {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         match self {
//             Self::INTEGER => write!(f, "INTEGER"),
//             Self::PLUS => write!(f, "PLUS"),
//             Self::EOF => write!(f, "EOF"),
//             Self::SUB => write!(f, "SUB"),
//             Self::DIV => write!(f, "MUL"),
//             Self::MUL => write!(f, "DIV"),
//             Self::LPAREN => write!(f, "("),
//             Self::RPAREN => write!(f, ")"),
//         }
//     }
// }

#[derive(Debug, Clone)]
pub struct Token {
    pub token_val: Option<f64>,
    pub token_kind: TokenType,
}

impl Token {
    pub fn new(token_kind: TokenType, token_val: Option<f64>) -> Self {
        Self {
            token_val,
            token_kind,
        }
    }
}
