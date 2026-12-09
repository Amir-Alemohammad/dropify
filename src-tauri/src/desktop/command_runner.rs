use std::io;
use std::process::{Command, Stdio};

/// Runs an external program with plain arguments (never a shell string).
pub trait CommandRunner: Send + Sync {
    /// Ok(true) when the program ran and exited successfully.
    fn run(&self, program: &str, args: &[String]) -> io::Result<bool>;
}

/// Starts the real program and waits for it to exit.
pub struct SystemCommandRunner;

impl CommandRunner for SystemCommandRunner {
    fn run(&self, program: &str, args: &[String]) -> io::Result<bool> {
        let status = Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()?;
        Ok(status.success())
    }
}
