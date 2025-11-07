use std::process::Command as SysCommand;

use anyhow::Ok;

use crate::commands::{Command, Out};

pub fn parse(args: &[&str]) -> anyhow::Result<Command> {
    let cmd = args.first().unwrap().to_string();
    let args: Vec<String> = args[1..].iter().map(|s| s.to_string()).collect();

    Ok(Command::External { cmd, args })
}

pub fn eval(cmd: String, args: Vec<String>) -> Out {
    let mut maybe_program = SysCommand::new(&cmd).args(&args).output();
    if args.is_empty() {
        maybe_program = SysCommand::new(&cmd).output();
    }

    match maybe_program {
        Result::Ok(output) => {
            let code = output.status.code().unwrap();
            let msg = Some(String::from_utf8_lossy(&output.stdout).trim().to_string());

            Out {
                code,
                msg,
                ..Default::default()
            }
        }
        Result::Err(_) => Out {
            code: 127,
            msg: Some(format!("{cmd}: command not found")),
            sig_term: false,
        },
    }
}
