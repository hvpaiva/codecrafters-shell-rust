use std::{
    env,
    io::{self, stdin, Write},
    process::{exit, Command as SysCommand},
};

use anyhow::bail;

enum Command {
    Exit(i32),
}

enum Output {
    Success(Option<String>),
    Error { msg: Option<String>, code: i32 },
}

fn main() {
    loop {
        let args: Vec<String> = env::args().collect();

        print!("{}", read_prompt(&args));
        io::stdout().flush().unwrap();

        let cmd = read();
        match cmd {
            Ok(c) => {
                let output = eval(c);

                let code = print(output);

                exit(code);
            }
            Err(msg) => {
                eprintln!("{msg}");
                // should print $status == 127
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

    match args[0] {
        "exit" => {
            let code = args
                .get(1)
                .map(|s| s.parse::<i32>().unwrap())
                .unwrap_or_default();

            Ok(Command::Exit(code))
        }
        _ => bail!("{}: command not found", args[0]),
    }
}

fn eval(cmd: Command) -> Output {
    match cmd {
        Command::Exit(c) => {
            if c == 0 {
                return Output::Success(None);
            }

            return Output::Error { msg: None, code: c };
        }
    }
}

fn print(output: Output) -> i32 {
    match output {
        Output::Success(msg) => {
            if let Some(text) = msg {
                println!("{text}");
            }

            return 0;
        }
        Output::Error { msg, code } => {
            if let Some(text) = msg {
                eprintln!("{text}");
            }

            return code;
        }
    }
}

fn read_prompt(args: &[String]) -> String {
    if args.len() == 1 {
        return "$ ".to_string();
    }

    let pwd = SysCommand::new("pwd").output().unwrap();

    format!("{}❯ ", String::from_utf8(pwd.stdout).unwrap())
}
