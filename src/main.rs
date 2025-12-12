mod calc_intepret;
use calc_intepret::{Lexer, Parser, Token, TokenType};

fn main() {
    let text = "5+1+3+3-3".to_string();
    let lexer = Lexer::new(text);
    let mut parser = Parser::new(lexer);
    let result = parser.epxr();
    println!("{:?}", result);
}
