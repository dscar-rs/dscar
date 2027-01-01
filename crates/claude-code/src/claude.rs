//! Running `claude`, which every type does, and why a run failed.

use std::io;
use std::process::Command;

/// Why running `claude` failed, as data, with each message wording only its
/// own part and leaving its cause to its source.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// No `claude` was found on PATH.
    #[error("couldn't find claude")]
    Missing { source: which::Error },
    /// `claude` couldn't be run.
    #[error("couldn't run claude")]
    Unrunnable { source: io::Error },
    /// `claude` run with `args` failed, after printing `printed` to its
    /// stderr.
    #[error("claude {} failed: {printed}", args.join(" "))]
    Failed { args: Vec<String>, printed: String },
}

/// Runs `claude` with `args` and returns what it printed, keeping it off this
/// process's stdout, which dsc reads as the result. `claude` is found through
/// PATH as `which` resolves it, so a `claude.exe` serves on Windows.
///
/// # Errors
///
/// When `claude` can't be found or run, or exits unsuccessfully.
pub fn run<S: AsRef<str>>(args: &[S]) -> Result<String, Error> {
    let program = which::which("claude").map_err(|source| Error::Missing { source })?;
    let mut command = Command::new(program);
    command.args(args.iter().map(AsRef::as_ref));
    /* On Android, `claude` can signal its whole process group as it exits,
     * which would take this process and dsc with it. */
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    let output = command
        .output()
        .map_err(|source| Error::Unrunnable { source })?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(Error::Failed {
            args: args.iter().map(|arg| arg.as_ref().to_owned()).collect(),
            printed: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Error;

    #[test]
    fn words_a_failed_run_with_its_arguments() {
        let error = Error::Failed {
            args: vec!["plugin".to_owned(), "list".to_owned()],
            printed: "not logged in".to_owned(),
        };
        assert_eq!(
            error.to_string(),
            "claude plugin list failed: not logged in"
        );
    }

    #[test]
    fn words_claude_that_could_not_run() {
        let error = Error::Unrunnable {
            source: std::io::Error::other("denied"),
        };
        assert_eq!(error.to_string(), "couldn't run claude");
    }
}
