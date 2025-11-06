use std::os::unix::fs::PermissionsExt;

use strum::IntoEnumIterator;
use walkdir::WalkDir;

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
    let path: &'static str = env!("PATH");
    let dirs = path.split(":").collect::<Vec<&str>>();

    for dir in dirs {
        for entry in WalkDir::new(dir).into_iter().filter_map(|e| e.ok()) {
            let path = entry.path();

            if path.is_file()
                && path.ends_with(&cmd)
                && path.metadata().unwrap().permissions().mode() & 0o111 != 0
            {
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
