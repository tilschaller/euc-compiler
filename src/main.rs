use std::fs;

pub mod lexer;

fn main() {
    let content = fs::read_to_string("test.eu")
        .expect("Failed to read file: test.eu");

    let lexer = lexer::Lexer::new(&content);

    for tok in lexer {
        println!("{tok:?}");
    }
}
