use std::{
    env,
    io::{self, stdin, Write},
    process::Command,
};

fn main() {
    loop {
        let args: Vec<String> = env::args().collect();

        if args.contains(&"-p".to_string()) {
            print!("{}", prompt_format());
        } else {
            print!("$ ");
        }
        io::stdout().flush().unwrap();

        let mut input = String::new();
        stdin().read_line(&mut input).unwrap();
        eprintln!("{}: command not found", input.trim());
    }
}

fn prompt_format() -> String {
    let pwd = Command::new("pwd").output().unwrap();

    format!("{}❯ ", String::from_utf8(pwd.stdout).unwrap())
}
