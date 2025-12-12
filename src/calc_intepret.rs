use std::{
    fmt::Display,
    io::{self, Error},
    result,
};

#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    INTEGER,
    PLUS,
    SUB,
    EOF,
    
}

impl Display for TokenType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::INTEGER => write!(f, "INTEGER"),
            Self::PLUS => write!(f, "PLUS"),
            Self::EOF => write!(f, "EOF"),
            Self::SUB => write!(f, "SUB"),
        }
        
    }
}

#[derive(Debug, Clone)]
pub struct Token {
    token_val: Option<i32>,
    token_kind: TokenType,
}

#[derive(Debug, Clone)]
pub struct Lexer {
    input: Vec<char>,
    pos: usize,
}

pub struct Parser {
    lexer: Lexer,
    current_token: Token,
}

impl Token {
    pub fn new(token_kind: TokenType, token_val: Option<i32>) -> Self {
        Self {
            token_val,
            token_kind,
        }
    }
}

impl Lexer {
    pub fn new(text: String) -> Self {
        let input = text.chars().collect();
        Lexer { input, pos: 0 }
    }

    pub fn new_token(&mut self) -> Token {
        if self.pos >= self.input.len() {
            return Token {
                token_val: None,
                token_kind: TokenType::EOF,
            };
        }

        let mut ch = self.input[self.pos];
        if ch == ' ' {
            while self.pos < self.input.len() && self.input[self.pos] == ' ' {
                self.pos += 1;
            }
            ch = self.input[self.pos];
        }
        if ch == '+' {
            self.pos += 1;
            return Token {
                token_kind: TokenType::PLUS,
                token_val: None,
            };
        }
        if ch == '-' {
            self.pos += 1;
            return Token {
                token_kind: TokenType::SUB,
                token_val: None,
            };
        }

        if ch.is_ascii_digit() {
            let mut value = 0;
            while self.pos < self.input.len() && self.input[self.pos].is_ascii_digit() {
                let digit = self.input[self.pos].to_digit(10).unwrap() as i32;
                value = value * 10 + digit;
                self.pos += 1;
            }
            return Token {
                token_val: Some(value),
                token_kind: TokenType::INTEGER,
            };
        }

        panic!("invalid input")
    }
}

impl Parser {
    pub fn new(mut lexer: Lexer) -> Self {
        let first = lexer.new_token();
        Parser {
            lexer: lexer,
            current_token: first,
        }
    }

    pub fn eat(&mut self, expected: TokenType) {
        if self.current_token.token_kind == expected {
            self.current_token = self.lexer.new_token();
        } else {
            panic!("type missmatch")
        }
    }

    pub fn epxr(&mut self) -> i32 {
        let mut result = self.current_token.token_val.unwrap();
        self.eat(self.current_token.token_kind.clone());
        println!("{:?}", self.current_token.token_kind);
        while self.current_token.token_kind == TokenType::PLUS
            || self.current_token.token_kind == TokenType::SUB
        {
            let op = self.current_token.token_kind.clone();
            if op == TokenType::PLUS {
                self.eat(op);
                result += self.current_token.token_val.unwrap();
                self.eat(TokenType::INTEGER);
            } else {
                 self.eat(op);
                result -= self.current_token.token_val.unwrap();
                self.eat(TokenType::INTEGER);
            }
        }

        return result;
    }
}
