//! Runs one program to its end or to its time, whichever comes first.
//!
//! A host's program asks a network, and mycelium a socket, so either can
//! hang, and a round that waited on one would read nothing else. Each is
//! given a time: at it, the program's process group is told to end, and
//! two seconds on it is killed. A program that puts what it starts in a
//! group of its own, as one that guards a helper does, ends that itself
//! when told; whatever outlives the round goes with the reader's unit,
//! whose control group systemd ends.
//!
//! Its output is read as it comes, so a program that says more than a
//! pipe holds never waits on its reader, and is kept only up to a bound.
//! A program that ends while something it started still holds its
//! output open is listened to a quarter second more, and what was heard
//! by then is taken.

use std::io::{self, Read, Write};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use rustix::process::{Pid, Signal, kill_process_group};

/// The most of a program's output that is kept; what it says past this
/// is read and dropped, so it still ends.
const MOST_KEPT: usize = 8 * 1024 * 1024;

/// How long a program told to end has before it is killed.
const GRACE: Duration = Duration::from_secs(2);

/// How long after a program ends its output is still listened to.
const LINGER: Duration = Duration::from_millis(250);

/// The most of what a program said that is said on, in bytes.
const MOST_SAID_ON: usize = 200;

/// How a program's run ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ran {
    /// The code it ended with; none where a signal ended it.
    pub code: Option<i32>,
    /// Whether it was stopped at its time.
    pub stopped: bool,
    /// What it wrote to its output.
    pub said: Vec<u8>,
    /// What it wrote to its error output, where that was heard.
    pub erred: Vec<u8>,
}

/// What a program wrote to one stream, as far as it has been heard.
struct Heard {
    kept: Arc<Mutex<Vec<u8>>>,
    ended: Receiver<()>,
}

impl Heard {
    /// Listens to `stream` on a thread of its own until it closes.
    fn of(stream: Option<impl Read + Send + 'static>) -> Self {
        let kept = Arc::new(Mutex::new(Vec::new()));
        let (ends, ended) = mpsc::channel();
        if let Some(mut stream) = stream {
            let kept = Arc::clone(&kept);
            thread::spawn(move || {
                let mut some = [0; 8192];
                while let Ok(read @ 1..) = stream.read(&mut some) {
                    let mut kept = kept.lock().unwrap_or_else(PoisonError::into_inner);
                    let room = MOST_KEPT.saturating_sub(kept.len());
                    kept.extend_from_slice(&some[..read.min(room)]);
                }
                // Nobody is listening once the run has been taken.
                let _ = ends.send(());
            });
        }
        Self { kept, ended }
    }

    /// What was heard by the stream's close, or by `LINGER` from now.
    fn taken(self) -> Vec<u8> {
        // Closed, or not within the time: what was heard is taken alike.
        let _ = self.ended.recv_timeout(LINGER);
        std::mem::take(&mut *self.kept.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

/// Runs `command` in a process group of its own, `input` on its input,
/// for at most `within`. Its error output is heard where `hears_errors`
/// says, and otherwise goes where the reader's own does.
pub fn run(
    command: &mut Command,
    input: Vec<u8>,
    within: Duration,
    hears_errors: bool,
) -> io::Result<Ran> {
    let errors = if hears_errors {
        Stdio::piped()
    } else {
        Stdio::inherit()
    };
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(errors)
        .process_group(0)
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        // A program that reads none of it closes the pipe, which is its
        // own affair: the write then ends, and its exit says the rest.
        thread::spawn(move || stdin.write_all(&input));
    }
    let said = Heard::of(child.stdout.take());
    let erred = Heard::of(child.stderr.take());
    let (status, stopped) = ended(child, within)?;
    Ok(Ran {
        code: status.code(),
        stopped,
        said: said.taken(),
        erred: erred.taken(),
    })
}

/// How `child` ended, and whether that was by being stopped at `within`.
fn ended(mut child: Child, within: Duration) -> io::Result<(ExitStatus, bool)> {
    let group = Pid::from_raw(i32::try_from(child.id()).unwrap_or_default());
    let (ends, ended) = mpsc::channel();
    thread::spawn(move || ends.send(child.wait()));
    let gone = || io::Error::other("the wait for the program was lost");
    if let Ok(status) = ended.recv_timeout(within) {
        return Ok((status?, false));
    }
    // The group may have gone since the time ran out; a signal to none
    // is no fault.
    let tell = |signal| group.map(|group| kill_process_group(group, signal));
    tell(Signal::TERM);
    if let Ok(status) = ended.recv_timeout(GRACE) {
        return Ok((status?, true));
    }
    tell(Signal::KILL);
    Ok((ended.recv().map_err(|_| gone())??, true))
}

/// Whether a run did all it was asked: it ended 0 and wasn't stopped.
pub fn ended_well(ran: &Ran) -> bool {
    ran.code == Some(0) && !ran.stopped
}

/// How a run that fell short ended, and what it said, as one plain
/// line: the first line of its output, where mycelium counts what it
/// took, then of its error output, where it gives its reason, each
/// without its control characters and cut short. Every reader's journal
/// says mycelium's words through here, so what reaches one is cut and
/// stripped in one place.
pub fn said_on(ran: &Ran) -> String {
    let ended = match ran.code {
        _ if ran.stopped => "it was stopped at its time".to_owned(),
        Some(code) => format!("it ended {code}"),
        None => "a signal ended it".to_owned(),
    };
    [&ran.said, &ran.erred]
        .into_iter()
        .filter_map(|said| first_line(said))
        .fold(ended, |all, line| format!("{all}: {line}"))
}

/// The first line of `said` that holds anything, without its control
/// characters and cut short.
fn first_line(said: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(said);
    let line = text.lines().map(str::trim).find(|line| !line.is_empty())?;
    let plain: String = line.chars().filter(|each| !each.is_control()).collect();
    let cut = plain
        .char_indices()
        .map(|(at, each)| at + each.len_utf8())
        .take_while(|&end| end <= MOST_SAID_ON)
        .last()
        .unwrap_or_default();
    Some(plain[..cut].to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How a shell script ran, given `input` and `within` to end.
    fn script(script: &str, input: &[u8], within: Duration) -> Ran {
        let mut shell = Command::new("sh");
        run(shell.args(["-c", script]), input.to_vec(), within, true).expect("sh runs")
    }

    const LONG: Duration = Duration::from_secs(600);

    #[test]
    fn a_program_reads_its_input_and_its_output_and_code_are_taken() {
        let ran = script("cat; echo heard >&2; exit 1", b"asked\n", LONG);
        assert_eq!(
            ran,
            Ran {
                code: Some(1),
                stopped: false,
                said: b"asked\n".to_vec(),
                erred: b"heard\n".to_vec(),
            }
        );
    }

    #[test]
    fn a_program_that_reads_no_input_and_says_more_than_a_pipe_holds_still_ends() {
        let input = vec![b'a'; 1024 * 1024];
        let ran = script("head -c 300000 /dev/zero", &input, LONG);
        assert_eq!((ran.code, ran.said.len()), (Some(0), 300_000));
    }

    #[test]
    fn a_program_past_its_time_is_stopped_with_what_it_started() {
        // Three seconds, since the script must have said which sleep it
        // started before its time is up, and a loaded machine starts a
        // shell late.
        let ran = script("sleep 600 & echo $!; wait", b"", Duration::from_secs(3));
        assert!(ran.stopped, "it ran past its time");
        assert_eq!(ran.code, None, "a signal ended it");
        let started = String::from_utf8_lossy(&ran.said).trim().to_owned();
        assert!(
            started.parse::<u32>().is_ok(),
            "it was stopped before it said which sleep it started: {started:?}"
        );
        // The sleep was signalled with the script, and ends a moment
        // after it: gone, or ended and not yet reaped, is ended.
        let ended = || {
            std::fs::read_to_string(format!("/proc/{started}/stat"))
                .map_or(true, |stat| stat.contains(") Z "))
        };
        for _ in 0..1000 {
            if ended() {
                break;
            }
            // Waits through the kernel delivering the sleep's signal.
            thread::sleep(Duration::from_millis(10));
        }
        assert!(ended(), "the sleep {started} it started outlived it");
    }

    #[test]
    fn a_program_that_ignores_being_told_to_end_is_killed() {
        // Three seconds, since the script must have said it is deaf
        // before its time is up, and a loaded machine starts a shell
        // late.
        let ran = script(
            "trap '' TERM; echo deaf; while :; do sleep 600; done",
            b"",
            Duration::from_secs(3),
        );
        assert!(ran.stopped, "it ran past its time");
        assert_eq!(ran.said, b"deaf\n");
    }

    #[test]
    fn output_held_open_past_the_program_s_end_is_taken_as_far_as_it_was_heard() {
        // The sleep outlives the script, which ends untold, and holds the
        // output it was given for twenty seconds more.
        let ran = script("echo said; sleep 20 & exit 0", b"", LONG);
        assert_eq!(
            (ran.code, ran.said.as_slice()),
            (Some(0), b"said\n".as_slice())
        );
    }

    #[test]
    fn a_program_that_isnt_there_is_said_not_run() {
        let failed = run(
            &mut Command::new("/nonexistent/program"),
            Vec::new(),
            LONG,
            false,
        );
        assert!(failed.is_err(), "nothing ran: {failed:?}");
    }
}
