//! Running the tools the backup is built on: git, gitleaks, age and age's
//! plugins, found on the PATH the package's wrapper gives it.
//!
//! A tool given no input reads this process's own, and one asked to speak
//! at the terminal writes its errors there, so a plugin can ask for a PIN
//! and a touch. Otherwise what a tool says is kept, so a failure can say
//! why.
//!
//! A tool runs for as long as it takes, unless it is given a time
//! (`Tool::within`): one still running then is ended with everything it
//! started, and fails as a connection that dropped does, so whatever
//! asked for it tries again.

use std::ffi::{OsStr, OsString};
use std::io::{Read, Write};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use crate::error::{Error, Result};
use crate::system::{ending_with_this_process, stop_group};
use crate::text;

/// How tools are run: with this process's environment, less or plus what's
/// set here, which lets a test keep the machine's git settings out.
#[derive(Debug, Clone, Default)]
pub struct Tools {
    /// Variables set, or with None removed, for every tool.
    environment: Vec<(OsString, Option<OsString>)>,
    /// Every command run, by its arguments and after them what it was
    /// given to read, if anything, so a test can count them and see what
    /// each was handed.
    #[cfg(test)]
    pub(crate) runs: Option<std::sync::Arc<std::sync::Mutex<Vec<Vec<OsString>>>>>,
}

impl Tools {
    /// Tools with this process's environment as it is.
    pub fn inherited() -> Tools {
        Tools::default()
    }

    /// Tools with variables set, or with None removed, over this process's.
    #[cfg(test)]
    pub(crate) fn with_environment(environment: Vec<(OsString, Option<OsString>)>) -> Tools {
        Tools {
            environment,
            runs: None,
        }
    }

    /// These tools with one more variable set, as a run at another time or
    /// on another machine would have it.
    #[cfg(test)]
    pub(crate) fn with(&self, name: &str, value: &str) -> Tools {
        let mut tools = self.clone();
        tools.environment.push((name.into(), Some(value.into())));
        tools
    }

    /// A command running a tool, which runs when asked for its output.
    pub fn tool(&self, program: &str) -> Tool {
        let mut command = Command::new(program);
        for (name, value) in &self.environment {
            match value {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            };
        }
        if program == "git" {
            without_hooks(&mut command);
        }
        Tool {
            command,
            program: program.to_owned(),
            input: None,
            stdout: Stream::Kept,
            stderr: Stream::Kept,
            limit: None,
            #[cfg(test)]
            runs: self.runs.clone(),
        }
    }
}

/// Tell a git about to run that no hook is its to run, whatever its
/// repository's folder and settings hold.
///
/// The backup's repository sits in the account's home, where a command
/// kept in a fence may be able to write, and the hourly run is kept in
/// none: a hook laid there would run as the account, with its sign-in.
/// Said in the environment, after whatever settings it already counts,
/// since those outrank a repository's own file. That file's other
/// settings are obeyed still, so the folder is the fence's to keep.
fn without_hooks(command: &mut Command) {
    const COUNT: &str = "GIT_CONFIG_COUNT";
    let counted = command
        .get_envs()
        .find(|(name, _)| *name == COUNT)
        .map_or_else(
            || std::env::var_os(COUNT),
            |(_, value)| value.map(OsStr::to_owned),
        );
    let count = counted
        .and_then(|count| count.to_str()?.parse::<usize>().ok())
        .unwrap_or(0);
    command
        .env(format!("GIT_CONFIG_KEY_{count}"), "core.hooksPath")
        .env(format!("GIT_CONFIG_VALUE_{count}"), "/dev/null")
        .env(COUNT, (count + 1).to_string());
}

/// Where a tool's output goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stream {
    /// Kept, to be returned or to say why it failed.
    Kept,
    /// To this process's own, at the terminal.
    Shown,
}

/// A tool about to run.
#[derive(Debug)]
pub struct Tool {
    command: Command,
    program: String,
    input: Option<Vec<u8>>,
    stdout: Stream,
    stderr: Stream,
    /// How long it may run before it is ended, when it is given a time.
    limit: Option<Duration>,
    #[cfg(test)]
    runs: Option<std::sync::Arc<std::sync::Mutex<Vec<Vec<OsString>>>>>,
}

/// What a tool said and how it ended.
#[derive(Debug)]
pub struct Finished {
    pub status: ExitStatus,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    /// Whether it was ended for running past the time it was given.
    pub late: bool,
}

impl Finished {
    /// The failure of a tool that finished so.
    pub fn failure(self, program: &str) -> Failure {
        Failure {
            program: program.to_owned(),
            step: program.to_owned(),
            status: self.status,
            stderr: self.stderr,
            late: self.late,
        }
    }
}

// Each step of building a tool returns the tool, which does nothing until
// it's asked for its output.
impl Tool {
    #[must_use]
    pub fn arg(mut self, argument: impl AsRef<OsStr>) -> Tool {
        self.command.arg(argument);
        self
    }

    #[must_use]
    pub fn args<I, S>(mut self, arguments: I) -> Tool
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.command.args(arguments);
        self
    }

    #[must_use]
    pub fn env(mut self, name: &str, value: impl AsRef<OsStr>) -> Tool {
        self.command.env(name, value);
        self
    }

    /// Give the tool this to read, rather than this process's input.
    #[must_use]
    pub fn input(mut self, input: impl Into<Vec<u8>>) -> Tool {
        self.input = Some(input.into());
        self
    }

    /// Let what the tool prints go to this process's own output.
    #[must_use]
    pub fn showing_output(mut self) -> Tool {
        self.stdout = Stream::Shown;
        self
    }

    /// Let the tool's errors and prompts go to the terminal.
    #[must_use]
    pub fn showing_errors(mut self) -> Tool {
        self.stderr = Stream::Shown;
        self
    }

    /// End the tool once it has run this long, as one that hangs never
    /// ends by itself: it then fails saying so after whatever it had said,
    /// as a connection that dropped (`Failure::dropped`).
    ///
    /// It runs in a process group of its own, and the group is ended with
    /// it: a git that hangs over HTTPS is three processes, and the two git
    /// starts do the pushing, so ended alone git would leave them to land
    /// the push later, behind a run that had counted it dropped. What the
    /// tool leaves running when it ends by itself is ended too, once it
    /// keeps what the tool said from closing. A group of its own is out
    /// of reach of the terminal's Ctrl-C and of launchd, which ends a job
    /// by its group, so a signal that ends this process ends the group
    /// first (system.rs). A signal it can't catch doesn't: were launchd
    /// to kill what a stopped job leaves, the Mac's job being a shell
    /// that runs this program, a push under way would run on, to land
    /// behind the stopped run, which the next run reads off the remote,
    /// or, hung, to stay until the machine restarts. One such tool runs
    /// at a time. Nor can such a tool ask at the terminal, which stops a
    /// group that isn't its foreground one, so what asks through one says
    /// never to (publish's push).
    #[must_use]
    pub fn within(mut self, limit: Duration) -> Tool {
        self.limit = Some(limit);
        self
    }

    /// Run the tool, returning how it ended however that was.
    pub fn finish(mut self) -> Result<Finished> {
        #[cfg(test)]
        if let Some(runs) = &self.runs {
            let mut arguments = vec![self.command.get_program().to_owned()];
            arguments.extend(self.command.get_args().map(OsStr::to_owned));
            if let Some(input) = &self.input {
                use std::os::unix::ffi::OsStringExt;
                arguments.push(OsString::from_vec(input.clone()));
            }
            runs.lock()
                .expect("no test panics holding the log")
                .push(arguments);
        }
        let piped = |stream| match stream {
            Stream::Kept => Stdio::piped(),
            Stream::Shown => Stdio::inherit(),
        };
        self.command
            .stdin(if self.input.is_some() {
                Stdio::piped()
            } else {
                Stdio::inherit()
            })
            .stdout(piped(self.stdout))
            .stderr(piped(self.stderr));
        let unstartable = |source| Error::Unstartable {
            program: self.program.clone(),
            source,
        };
        if self.limit.is_some() {
            // In a group of its own, so it is ended with what it started.
            self.command.process_group(0);
        }
        let mut child = self.command.spawn().map_err(unstartable)?;
        // The input is written from a thread of its own, so a tool that
        // answers before it has read everything can't stall the two.
        let writer = match (self.input.take(), child.stdin.take()) {
            (Some(input), Some(mut stdin)) => Some(thread::spawn(move || stdin.write_all(&input))),
            _ => None,
        };
        let Some(limit) = self.limit else {
            let output = child.wait_with_output().map_err(unstartable)?;
            if let Some(writer) = writer {
                // A tool that exits without reading all of it closes the
                // pipe, which its exit status says more about than the
                // write does.
                let _ = writer.join();
            }
            return Ok(Finished {
                status: output.status,
                stdout: output.stdout,
                stderr: output.stderr,
                late: false,
            });
        };
        // Until it has ended, a signal that ends this process ends it too.
        let ending = ending_with_this_process(child.id());
        // Each stream is read from a thread of its own, so a tool that
        // fills one while the other is read can't stall, and what it said
        // can be taken while something it started still holds a stream.
        let stdout = Kept::of(child.stdout.take());
        let stderr = Kept::of(child.stderr.take());
        let ended = ended_within(&mut child, limit).map_err(unstartable)?;
        let status = if let Some(status) = ended {
            status
        } else {
            stop_group(child.id());
            let _ = child.kill();
            child.wait().map_err(unstartable)?
        };
        let late = was_ended_late(ended, status);
        // What it said is whole once its streams close. One still open is
        // held by something the tool started and left, which is ended
        // too; what is held after that is given up on. The group's leader
        // is gone by now, and a group keeps its number only while it has
        // a member: one that holds a stream from outside the group, as a
        // daemon does, leaves the number free for another group to take,
        // which takes the numbers coming round to it within these
        // seconds.
        if !(stdout.closes_within(STREAMS_CLOSE_WITHIN)
            && stderr.closes_within(STREAMS_CLOSE_WITHIN))
        {
            stop_group(child.id());
            let _ = stdout.closes_within(STREAMS_CLOSE_WITHIN)
                && stderr.closes_within(STREAMS_CLOSE_WITHIN);
        }
        drop(ending);
        let mut said = stderr.so_far();
        if late {
            if !said.is_empty() && !said.ends_with(b"\n") {
                said.push(b'\n');
            }
            said.extend(ended_late(limit));
        }
        Ok(Finished {
            status,
            stdout: stdout.so_far(),
            stderr: said,
            late,
        })
    }

    /// Run the tool, returning what it printed, or failing when it does.
    pub fn output(self) -> Result<Vec<u8>> {
        let program = self.program.clone();
        let step = self.step();
        let finished = self.finish()?;
        if finished.status.success() {
            Ok(finished.stdout)
        } else {
            Err(Error::Failed(Failure {
                program,
                step,
                status: finished.status,
                stderr: finished.stderr,
                late: finished.late,
            }))
        }
    }

    /// What a failure names this run by: git by its subcommand, the first
    /// argument that isn't an option, since a run makes a dozen kinds of
    /// git call; any other tool by its name.
    fn step(&self) -> String {
        let subcommand = (self.program == "git")
            .then(|| {
                self.command
                    .get_args()
                    .find(|argument| !argument.as_encoded_bytes().starts_with(b"-"))
            })
            .flatten();
        match subcommand {
            Some(subcommand) => format!("git {}", subcommand.to_string_lossy()),
            None => self.program.clone(),
        }
    }

    /// Run the tool, returning what it printed as text.
    pub fn text(self) -> Result<String> {
        let program = self.program.clone();
        String::from_utf8(self.output()?)
            .map_err(|_| Error::Unexpected(format!("{program} printed something that isn't UTF-8")))
    }
}

/// How often a tool given a time is looked at, at the longest: a tool
/// that ends is found within this, and one past its time ended within it.
const LOOKED_AT_EVERY: Duration = Duration::from_millis(250);

/// What a tool ended for running past its time is given to have said,
/// after whatever it did say.
const ENDED_LATE: &str = "ended, still running after";

/// Wait for a tool to end, for this long at most: how it ended, or None
/// when it is still running.
fn ended_within(child: &mut Child, limit: Duration) -> std::io::Result<Option<ExitStatus>> {
    let started = Instant::now();
    // Looked at often at first, so a tool that takes a moment costs the
    // run no more than it took.
    let mut pause = Duration::from_millis(1);
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status));
        }
        let Some(left) = limit.checked_sub(started.elapsed()) else {
            return Ok(None);
        };
        thread::sleep(pause.min(left));
        pause = (pause * 2).min(LOOKED_AT_EVERY);
    }
}

/// How long a tool's streams are given to close once it has ended: they
/// close as it does unless something it started holds them.
const STREAMS_CLOSE_WITHIN: Duration = Duration::from_secs(5);

/// What a tool says on one stream, read from a thread of its own.
struct Kept {
    said: Arc<Mutex<Vec<u8>>>,
    /// Hung up once the stream has closed, or at once for a stream the
    /// tool wasn't asked to keep.
    closed: mpsc::Receiver<()>,
}

impl Kept {
    /// Start reading a stream, when the tool was asked to keep it.
    fn of<S>(stream: Option<S>) -> Kept
    where
        S: Read + Send + 'static,
    {
        let said = Arc::new(Mutex::new(Vec::new()));
        let (closing, closed) = mpsc::channel();
        if let Some(mut stream) = stream {
            let said = Arc::clone(&said);
            thread::spawn(move || {
                let mut read = [0; 8192];
                loop {
                    match stream.read(&mut read) {
                        Ok(length @ 1..) => said
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .extend_from_slice(&read[..length]),
                        Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                        // The stream's end, or a read that failed: what
                        // was read before it is still what the tool said.
                        Ok(0) | Err(_) => break,
                    }
                }
                drop(closing);
            });
        }
        Kept { said, closed }
    }

    /// Whether the stream closes within this long.
    fn closes_within(&self, time: Duration) -> bool {
        // Nothing is ever sent: the reader hangs up as the stream closes.
        matches!(
            self.closed.recv_timeout(time),
            Err(mpsc::RecvTimeoutError::Disconnected)
        )
    }

    /// What the tool has said on the stream so far.
    fn so_far(&self) -> Vec<u8> {
        self.said
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

/// Whether a tool was ended for running past its time: it hadn't ended
/// within it, and didn't then end by itself before it could be ended, as
/// one does that exits as its time runs out, with a status of its own.
fn was_ended_late(within: Option<ExitStatus>, status: ExitStatus) -> bool {
    within.is_none() && status.code().is_none()
}

/// The line a tool ended after this long is given to have said last.
fn ended_late(limit: Duration) -> Vec<u8> {
    let seconds = limit.as_secs();
    let time = if seconds < 120 {
        format!("{seconds} s")
    } else {
        format!("{} min", seconds / 60)
    };
    format!("{ENDED_LATE} {time}\n").into_bytes()
}

/// A tool that ran and failed.
#[derive(Debug)]
pub struct Failure {
    program: String,
    step: String,
    status: ExitStatus,
    stderr: Vec<u8>,
    /// Whether the tool was ended for running past the time it was given.
    late: bool,
}

impl Failure {
    /// A failure of the tool, ended as it did, saying what it said.
    pub fn new(program: &str, status: ExitStatus, stderr: Vec<u8>) -> Failure {
        Failure {
            program: program.to_owned(),
            step: program.to_owned(),
            status,
            stderr,
            late: false,
        }
    }

    /// The step that failed: a git call by its subcommand, any other tool
    /// by its name.
    pub fn step(&self) -> &str {
        &self.step
    }

    /// The last thing the tool said. It leaves out the line age ends every
    /// error with, which asks for reports rather than saying what broke.
    pub fn last_line(&self) -> String {
        let said = String::from_utf8_lossy(&self.stderr);
        text::lines(text::strip(&said))
            .into_iter()
            .rfind(|line| !line.starts_with("age: report "))
            .map_or_else(
                || format!("{} exited {}", self.program, exit_code(self.status)),
                str::to_owned,
            )
    }

    /// Whether the connection dropped partway rather than the remote turning
    /// the call down: git says the remote hung up, or curl that the stream
    /// broke, and nothing says the server answered with a refusal. On 9
    /// November three of a machine's 20 hourly runs ended so over Wi-Fi, the
    /// last pushing about 100 KiB, and that push went through 17 minutes
    /// later. A server that timed out or asked to slow down answered too,
    /// but trying again later is what it asks for: on 14 November a push of
    /// 10 MB over a full uplink hung up 11 minutes in, and the next hour's
    /// went through.
    ///
    /// A tool ended for running past its time dropped whatever it had
    /// said by then: on 8 December 2026 the remote's push service was killed
    /// partway through its answers, and git, sent a banner and then
    /// nothing, waited for the rest for good. So did one a signal ended,
    /// as a hung git ended by hand, or one the kernel ended for memory:
    /// neither was turned down.
    pub fn dropped(&self) -> bool {
        use std::os::unix::process::ExitStatusExt;
        if self.late || self.status.signal().is_some() {
            return true;
        }
        let said = String::from_utf8_lossy(&self.stderr);
        DROPPED.iter().any(|drop| said.contains(drop))
            && (SLOWED.iter().any(|slowed| said.contains(slowed))
                || !TURNED_DOWN.iter().any(|refusal| said.contains(refusal)))
    }

    /// What broke first and the tool's last word, as curl's own error
    /// before git's "hung up", or the last line alone when nothing came
    /// before it.
    pub fn cause(&self) -> String {
        let last = self.last_line();
        let said = String::from_utf8_lossy(&self.stderr);
        match text::lines(text::strip(&said))
            .into_iter()
            .find(|line| line.starts_with("error: "))
        {
            Some(first) if first != last => format!("{first}; {last}"),
            _ => last,
        }
    }
}

/// What git and curl say when a connection drops partway, or when git
/// gives one up that stopped moving (publish's push).
const DROPPED: [&str; 11] = [
    "Operation too slow",
    "the remote end hung up unexpectedly",
    "unexpected disconnect",
    "early EOF",
    "Connection reset",
    "Connection timed out",
    "Operation timed out",
    "was not closed cleanly",
    "Send failure",
    "Recv failure",
    "Empty reply from server",
];

/// What curl says when the server timed out waiting for a slow upload, or
/// asked for fewer calls: answers that look like refusals, but that a later
/// try gets past.
const SLOWED: [&str; 2] = ["returned error: 408", "returned error: 429"];

/// What git and curl say when the server answered and turned a call down,
/// which trying again won't change.
const TURNED_DOWN: [&str; 6] = [
    "[remote rejected]",
    "[rejected]",
    "returned error: 4",
    "HTTP 4",
    "denied",
    "Authentication failed",
];

/// How a process ended, as a number: its exit code, or the signal that
/// ended it, negated.
fn exit_code(status: ExitStatus) -> i32 {
    use std::os::unix::process::ExitStatusExt;
    status
        .code()
        .or_else(|| status.signal().map(|signal| -signal))
        .unwrap_or(-1)
}

#[cfg(test)]
mod tests;
