use strum::{Display, EnumIter};

mod cd;
mod echo;
mod exit;
mod external;
mod pwd;
mod ttype;

pub type ExitCode = i32;

#[derive(Debug, Eq, PartialEq, EnumIter, Display)]
pub enum Command {
    #[strum(to_string = "")]
    NoOp,
    #[strum(to_string = "exit")]
    Exit(ExitCode),
    #[strum(to_string = "echo")]
    Echo(String),
    #[strum(to_string = "type")]
    Type(String),
    #[strum(to_string = "pwd")]
    Pwd,
    #[strum(to_string = "cd")]
    Cd(String),
    #[strum(to_string = "")]
    External { cmd: String, args: Vec<String> },
}

#[derive(Debug, Default)]
pub struct Out {
    pub code: i32,
    pub msg: Option<String>,
    pub sig_term: bool,
}

impl Command {
    pub fn eval(self) -> Out {
        match self {
            Command::NoOp => Out::default(),
            Command::Exit(code) => exit::eval(code),
            Command::Echo(msg) => echo::eval(msg),
            Command::Type(cmd) => ttype::eval(cmd),
            Command::Pwd => pwd::eval(),
            Command::Cd(path) => cd::eval(path),
            Command::External { cmd, args } => external::eval(cmd, args),
        }
    }

    pub fn parse(args: &[&str]) -> anyhow::Result<Command> {
        if args.is_empty() {
            return Ok(Command::NoOp);
        }

        let cmd = args[0];
        let cmd_args = &args[1..];

        match cmd {
            "exit" => exit::parse(cmd_args),
            "echo" => echo::parse(cmd_args),
            "type" => ttype::parse(cmd_args),
            "pwd" => pwd::parse(),
            "cd" => cd::parse(cmd_args),
            _ => external::parse(args),
        }
    }
}
