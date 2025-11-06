use crate::commands::{Command, Out};

pub fn parse(args: &[&str]) -> anyhow::Result<Command> {
    let args_left = args[0..].join(" ");

    Ok(Command::Echo(args_left))
}

pub fn eval(msg: String) -> Out {
    Out {
        msg: Some(msg),
        ..Out::default()
    }
}
