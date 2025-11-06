use std::io::{self, stdin, Write};

fn main() {
    print!("$ ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    stdin().read_line(&mut input).unwrap();
    eprintln!("{}: command not found", input.trim());
}
