use std::{env, path::PathBuf};

use crate::commands::{Command, Out};

pub fn parse(args: &[&str]) -> anyhow::Result<Command> {
    let path = args.first().unwrap_or(&"");
    Ok(Command::Cd(path.to_string()))
}

pub fn eval(path: String) -> Out {
    let home = match env::var("HOME") {
        Ok(h) => h,
        Err(_) => {
            return Out {
                msg: Some("cd: HOME environment variable not set".into()),
                code: 1,
                ..Out::default()
            }
        }
    };

    let resolved = if path.is_empty() || path == "~" {
        home.clone()
    } else if let Some(rest) = path.strip_prefix("~/") {
        format!("{}/{}", home, rest)
    } else {
        path.clone()
    };

    let the_path = PathBuf::from(&resolved);

    if !the_path.exists() {
        return Out {
            msg: Some(format!("cd: {path}: No such file or directory")),
            code: 1,
            ..Out::default()
        };
    }

    if !the_path.is_dir() {
        return Out {
            msg: Some(format!("cd: {path}: Not a directory")),
            code: 1,
            ..Out::default()
        };
    }

    if let Err(e) = env::set_current_dir(&the_path) {
        return Out {
            msg: Some(format!("cd: {path}: {}", e)),
            code: 1,
            ..Out::default()
        };
    }

    Out::default()
}
