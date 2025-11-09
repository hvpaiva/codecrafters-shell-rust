use std::env;

use crate::commands::{Command, Out};

pub fn parse() -> anyhow::Result<Command> {
    Ok(Command::Pwd)
}

pub fn eval() -> Out {
    let path = env::current_dir().unwrap();
    let path_display = format!("{}", path.display());

    Out {
        msg: Some(path_display),
        ..Out::default()
    }
}
