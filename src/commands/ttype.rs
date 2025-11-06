use std::env;

use is_executable::IsExecutable;
use strum::IntoEnumIterator;

use crate::commands::{Command, Out};

pub fn parse(args: &[&str]) -> anyhow::Result<Command> {
    // for now, I will just ignore anything after the first
    let cmd = args.first().unwrap_or(&"");

    Ok(Command::Type(cmd.to_string()))
}

pub fn eval(cmd: String) -> Out {
    if cmd.is_empty() {
        return Out::default();
    }

    if Command::iter()
        .map(|c| c.to_string())
        .collect::<Vec<String>>()
        .contains(&cmd)
    {
        return Out {
            msg: Some(format!("{cmd} is a shell builtin")),
            ..Out::default()
        };
    }

    // Check on path
    let os_path = env::var_os("PATH").unwrap();
    let dirs = env::split_paths(&os_path);

    for dir in dirs {
        for entry in dir.read_dir().unwrap().flatten() {
            let path = entry.path();
            if path.is_file() && path.ends_with(&cmd) && path.is_executable() {
                return Out {
                    msg: Some(format!("{cmd} is {}", path.display())),
                    ..Out::default()
                };
            }
        }
    }

    Out {
        msg: Some(format!("{cmd}: not found")),
        code: 127,
        ..Out::default()
    }
}
