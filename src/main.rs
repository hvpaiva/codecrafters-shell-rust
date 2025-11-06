use std::{
    env,
    io::{self, stdin, Write},
    process::{exit, Command as SysCommand},
};

use crate::commands::{Command, Out};

mod commands;

fn main() {
    loop {
        let args: Vec<String> = env::args().collect();
        draw_prompt(&args);

        io::stdout().flush().unwrap();

        let cmd = read();
        match cmd {
            Ok(command) => {
                let output = eval(command);

                print(&output);

                if output.sig_term {
                    exit(output.code);
                }
            }
            Err(msg) => {
                eprintln!("{msg}");
            }
        }
    }
}

fn read() -> anyhow::Result<Command> {
    let mut cmd = String::new();
    stdin().read_line(&mut cmd)?;

    parse(cmd.trim().to_string())
}

fn parse(cmd: String) -> anyhow::Result<Command> {
    let args: Vec<&str> = cmd.split_ascii_whitespace().collect();
    Command::parse(&args)
}

fn eval(cmd: Command) -> Out {
    cmd.eval()
}

fn print(output: &Out) {
    if let Some(msg) = &output.msg {
        if output.code == 0 {
            println!("{msg}");
        } else {
            eprintln!("{msg}");
        }
    }
}

fn draw_prompt(args: &[String]) {
    if args.is_empty() {
        let pwd = SysCommand::new("pwd").output().unwrap();

        print!("{}❯ ", String::from_utf8(pwd.stdout).unwrap())
    } else {
        print!("$ ");
    }
}
