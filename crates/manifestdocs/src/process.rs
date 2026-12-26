//! Runs a child process to completion within a time limit, so a stalled `gh` or `git` can't
//! hang a command or CI. `gh.rs` and `git.rs` run their commands through it.

use std::io::{self, Read};
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use crate::report::plural;

/// The longest pause between checks on a child that has closed its output but not exited.
const LONGEST_PAUSE: Duration = Duration::from_millis(10);

/// Why a child didn't run to completion.
#[derive(Debug)]
pub enum RunError {
    /// It couldn't start, or its output couldn't be read.
    Io(io::Error),
    /// It was still running at the limit, so it was killed.
    TimedOut,
}

/// What a draining thread read from one of the child's pipes.
type Drained = Receiver<io::Result<Vec<u8>>>;

/// Runs `command` as `Command::output` does, with no input, but kills it once `limit` has
/// passed. The limit covers the child closing its output as well as exiting.
pub fn output_within(command: &mut Command, limit: Duration) -> Result<Output, RunError> {
    let deadline = Instant::now() + limit;
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(RunError::Io)?;
    let output = finish(&mut child, deadline);
    if output.is_err() {
        // Killing a child that has already exited fails harmlessly.
        let _ = child.kill();
        let _ = child.wait();
    }
    output
}

/// `limit` as people say it, such as `2 minutes` or `200 ms`.
pub fn spoken(limit: Duration) -> String {
    match limit.as_secs() as usize {
        0 => format!("{} ms", limit.as_millis()),
        secs if secs % 60 == 0 => plural(secs / 60, "minute"),
        secs => plural(secs, "second"),
    }
}

/// The child's output and exit status, once it has closed its output and exited.
fn finish(child: &mut Child, deadline: Instant) -> Result<Output, RunError> {
    let stdout = drain(child.stdout.take());
    let stderr = drain(child.stderr.take());
    Ok(Output {
        stdout: collect(&stdout, deadline)?,
        stderr: collect(&stderr, deadline)?,
        status: exited(child, deadline)?,
    })
}

/// Reads `pipe` to its end on a thread of its own, so a child that fills one pipe while the
/// other is read can't block, and the reads can be waited on with a deadline.
fn drain(pipe: Option<impl Read + Send + 'static>) -> Drained {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let read = pipe.map_or(Ok(0), |mut pipe| pipe.read_to_end(&mut bytes));
        // Nobody receives once the child has been given up on.
        let _ = sender.send(read.map(|_| bytes));
    });
    receiver
}

/// What a draining thread read, or `TimedOut` when the pipe is still open at `deadline`.
fn collect(drained: &Drained, deadline: Instant) -> Result<Vec<u8>, RunError> {
    match drained.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
        Ok(read) => read.map_err(RunError::Io),
        Err(RecvTimeoutError::Timeout) => Err(RunError::TimedOut),
        Err(RecvTimeoutError::Disconnected) => Err(RunError::Io(io::Error::other(
            "a thread reading the output stopped",
        ))),
    }
}

/// The child's exit status. A child exits just after it closes its output, so the first
/// checks come quickly, and later ones further apart, until `deadline`.
fn exited(child: &mut Child, deadline: Instant) -> Result<ExitStatus, RunError> {
    let mut pause = Duration::from_micros(100);
    loop {
        if let Some(status) = child.try_wait().map_err(RunError::Io)? {
            return Ok(status);
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(RunError::TimedOut);
        }
        thread::sleep(pause.min(left));
        pause = (pause * 2).min(LONGEST_PAUSE);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    /// For a command that must reach its limit.
    const SHORT: Duration = Duration::from_millis(200);
    /// For a command that must not, however busy the machine is.
    const GENEROUS: Duration = Duration::from_secs(60);

    fn sh(script: &str) -> Command {
        let mut command = Command::new("sh");
        command.args(["-c", script]);
        command
    }

    #[test]
    fn stops_a_command_that_runs_past_its_limit() {
        let start = Instant::now();

        let run = output_within(&mut sh("sleep 5"), SHORT);

        assert!(matches!(run, Err(RunError::TimedOut)), "{run:?}");
        assert!(start.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn stops_a_command_that_closes_its_output_but_keeps_running() {
        let start = Instant::now();

        let run = output_within(&mut sh("exec >&- 2>&-; sleep 5"), SHORT);

        assert!(matches!(run, Err(RunError::TimedOut)), "{run:?}");
        assert!(start.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn returns_the_output_of_a_command_that_finishes_in_time() {
        let run = output_within(&mut sh("printf out; printf err >&2; exit 3"), GENEROUS);

        let output = run.unwrap();
        assert_eq!(output.stdout, b"out");
        assert_eq!(output.stderr, b"err");
        assert_eq!(output.status.code(), Some(3));
    }

    #[test]
    fn speaks_a_limit_in_minutes_seconds_or_milliseconds() {
        assert_eq!(spoken(Duration::from_secs(600)), "10 minutes");
        assert_eq!(spoken(Duration::from_secs(60)), "1 minute");
        assert_eq!(spoken(Duration::from_secs(90)), "90 seconds");
        assert_eq!(spoken(SHORT), "200 ms");
    }

    #[test]
    fn fails_to_run_a_program_that_isnt_installed() {
        let run = output_within(&mut Command::new("mfd-no-such-program"), GENEROUS);

        assert!(
            matches!(&run, Err(RunError::Io(error)) if error.kind() == io::ErrorKind::NotFound),
            "{run:?}"
        );
    }
}
