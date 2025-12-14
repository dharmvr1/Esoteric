use crate::token::{Token, TokenType};

#[derive(Debug, Clone)]
pub struct Lexer {
    input: Vec<char>,
    pos: usize,
    current_char: char,
}

impl Lexer {
    pub fn new(text: String) -> Self {
        let input: Vec<char> = text.chars().collect();
        let first_char: char = if input.len() > 0 { input[0] } else { '\0' };
        Lexer {
            input,
            pos: 0,
            current_char: first_char,
        }
    }
    pub fn peek(&mut self) -> Option<char> {
        let peek_pos = self.pos + 1;
        if peek_pos < self.input.len() {
            return Some(self.input[peek_pos]);
        } else {
            None
        }
    }

    pub fn advance(&mut self) {
        self.pos += 1;
        if self.pos < self.input.len() {
            self.current_char = self.input[self.pos];
        } else {
            self.current_char = '\0';
        }
    }

    pub fn split_whitespace(&mut self) {
        while self.current_char != '\0' && self.current_char.is_whitespace() {
            self.advance();
        }
    }

    // fn current_char(&mut self) -> Option<char> {
    //     if self.pos < self.input.len() {
    //         Some(self.input[self.pos])
    //     } else {
    //         None
    //     }
    // }

    pub fn numebr(&mut self) -> Token {
        let mut number_str = String::new();

        while self.current_char != '\0' && self.current_char.is_ascii_digit() {
            // println!("{:?}", self.current_char);
            number_str.push_str(&self.current_char.to_string());
            self.advance();
        }

        if self.current_char == '.' {
            while self.current_char != '\0' && self.current_char.is_ascii_digit() {
                // println!("{:?}", self.current_char);
                number_str.push_str(&self.current_char.to_string());
                self.advance();
            }
            let digit_val: f64 = number_str.parse().unwrap();
            let token = Token {
                token_kind: TokenType::REAL,
                token_val: Some(digit_val),
            };
            return token;
        } else {
            let digit_val = number_str.parse().unwrap();
            let token = Token {
                token_kind: TokenType::INTEGER,
                token_val: Some(digit_val),
            };
            return token;
        }
    }

    pub fn _id(&mut self) -> Token {
        let mut result = String::new();

        while self.current_char.is_alphanumeric() && self.pos < self.input.len() {
            result.push(self.current_char);
            self.advance();
        }

        match result.as_str() {
            "let" => Token {
                token_kind: TokenType::LET,
                token_val: None,
            },
            "if" => Token {
                token_val: None,
                token_kind: TokenType::IF,
            },
            "while" => Token {
                token_val: None,
                token_kind: TokenType::WHILE,
            },
            "return" => Token {
                token_val: None,
                token_kind: TokenType::RETURN,
            },
            "BEGIN" => Token {
                token_val: None,
                token_kind: TokenType::BEGIN,
            },
            "END" => Token {
                token_val: None,
                token_kind: TokenType::END,
            },
            _ => Token {
                token_val: None,
                token_kind: TokenType::ID(result),
            },
        }
    }

    pub fn skip_comments(&mut self) {
        while self.current_char != '}' {
            self.advance();
        }
        self.advance();
    }

    pub fn new_token(&mut self) -> Token {
        if self.pos >= self.input.len() {
            return Token {
                token_val: None,
                token_kind: TokenType::EOF,
            };
        }

        if self.current_char == '{' {
            self.advance();
            self.skip_comments();
        }

        if self.current_char.is_whitespace() {
            self.split_whitespace();
        }
        if self.current_char.is_alphabetic() {
            return self._id();
        }

        if self.current_char == ':' && self.peek() == Some('=') {
            self.advance();
            self.advance();
            return Token {
                token_val: None,
                token_kind: TokenType::ASSIGN,
            };
        }
        if self.current_char == ';' {
            self.advance();
            return Token {
                token_val: None,
                token_kind: TokenType::SEMI,
            };
        }

        if self.current_char == '.' {
            self.advance();
            return Token {
                token_val: None,
                token_kind: TokenType::DOT,
            };
        }

        if self.current_char == '+' {
            self.advance();
            return Token {
                token_kind: TokenType::PLUS,
                token_val: None,
            };
        }
        if self.current_char == '-' {
            self.advance();
            return Token {
                token_kind: TokenType::SUB,
                token_val: None,
            };
        }
        if self.current_char == '*' {
            self.advance();
            return Token {
                token_kind: TokenType::MUL,
                token_val: None,
            };
        }
        if self.current_char == '/' {
            self.advance();
            return Token {
                token_kind: TokenType::DIV,
                token_val: None,
            };
        }
        if self.current_char == '(' {
            self.advance();
            return Token {
                token_kind: TokenType::LPAREN,
                token_val: None,
            };
        }
        if self.current_char == ')' {
            self.advance();
            return Token {
                token_kind: TokenType::RPAREN,
                token_val: None,
            };
        }

        if self.current_char.is_ascii_digit() {
            let value = self.numebr().token_val.unwrap();
            return Token {
                token_val: Some(value),
                token_kind: TokenType::INTEGER,
            };
        }

        return Token {
            token_val: None,
            token_kind: TokenType::EOF,
        };
    }
}
