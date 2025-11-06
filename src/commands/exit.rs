use crate::commands::{Command, ExitCode, Out};

pub fn parse(args: &[&str]) -> anyhow::Result<Command> {
    let code = args
        .first()
        .map(|s| s.parse::<i32>().unwrap())
        .unwrap_or_default();

    Ok(Command::Exit(code))
}

pub fn eval(code: ExitCode) -> Out {
    Out {
        code,
        sig_term: true,
        ..Out::default()
    }
}
