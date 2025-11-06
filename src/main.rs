use std::{
    env,
    io::{self, stdin, Write},
    process::{exit, Command as SysCommand},
};

use anyhow::bail;

type ExitCode = i32;

#[derive(Debug, Eq, PartialEq)]
enum Command {
    NoOp,
    Exit(ExitCode),
    Echo(String),
}

#[derive(Debug, Default)]
struct Out {
    code: i32,
    msg: Option<String>,
    sig_term: bool,
}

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
                // should $? == 127; but not exit
            }
        }
    }
}

fn read() -> anyhow::Result<Command> {
    let mut cmd = String::new();
    stdin().read_line(&mut cmd).unwrap();

    parse(cmd.trim().to_string())
}

fn parse(cmd: String) -> anyhow::Result<Command> {
    let args: Vec<&str> = cmd.split_ascii_whitespace().collect();
    if args.is_empty() {
        return Ok(Command::NoOp);
    }

    match args[0] {
        "exit" => {
            let code = args
                .get(1)
                .map(|s| s.parse::<i32>().unwrap())
                .unwrap_or_default();

            Ok(Command::Exit(code))
        }
        "echo" => {
            let args_left = args[1..].join(" ");

            Ok(Command::Echo(args_left))
        }
        _ => bail!("{}: command not found", args[0]),
    }
}

fn eval(cmd: Command) -> Out {
    match cmd {
        Command::NoOp => Out::default(),
        Command::Exit(c) => Out {
            code: c,
            sig_term: true,
            ..Out::default()
        },
        Command::Echo(msg) => Out {
            msg: Some(msg),
            ..Out::default()
        },
    }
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
    if args.len() == 0 {
        let pwd = SysCommand::new("pwd").output().unwrap();

        print!("{}❯ ", String::from_utf8(pwd.stdout).unwrap())
    } else {
        print!("$ ");
    }
}
