//! A build its caller typed for here, on a machine that sends its builds
//! away: it runs here, says what it took of the machine as it ends, and
//! leaves a line the machine can count.
//!
//! `NIX_OFFLOAD_CARGO=here` is for a build that must touch the machine's
//! hardware, and only its caller says whether one does. From 04:30 to
//! 05:30 UTC on 18 December a session whose runs elsewhere all passed ran
//! clippy on the machine a person sits at all the same, since checking a
//! one-line change would have cost a second run of seven minutes
//! elsewhere. Its one line said that it ran here, to the session alone:
//! whoever read the machine's load could count neither how often the
//! way round was taken nor what it cost.
//!
//! So cargo is waited for rather than given this process's place, and
//! the run ends saying the processor seconds it took here and over how
//! long, and adds a line to `nix-offload/typed-here.jsonl` in the state
//! folder. The line keeps the subcommand and never the words after it,
//! which may hold what isn't ours to keep.
//!
//! Only a machine that sends its builds away counts one: on any other,
//! cargo takes this process's place as it always did.

use std::io::Write as _;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use terminal_kit::Failure;

use crate::ended;

/// The journal of builds typed for here, under the state folder.
pub const JOURNAL: &str = "nix-offload/typed-here.jsonl";

/// What a build typed for here took of the machine.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Took {
    /// The time its processes spent on the processors, all of them added.
    pub processors: Duration,
    /// How long it ran.
    pub wall: Duration,
}

impl Took {
    /// What `run`, such as `cargo build`, is said to have taken.
    pub fn said(&self, run: &str) -> String {
        format!(
            "{run} took {} processor seconds of this machine over {} s, as \
             NIX_OFFLOAD_CARGO=here asked",
            self.processors.as_secs(),
            self.wall.as_secs()
        )
    }
}

/// A build typed for here, as its line keeps it.
pub struct Noted<'a> {
    /// When it ended, in seconds since the epoch.
    pub at: u64,
    /// The folder it was asked in.
    pub folder: &'a Path,
    /// cargo's subcommand, with none of its words.
    pub subcommand: &'a str,
    /// The pi session that asked, where one did.
    pub session: Option<&'a str>,
    /// What it took of the machine.
    pub took: Took,
    /// How cargo ended; none where a signal ended it.
    pub status: Option<i32>,
}

/// Adds a line for a build typed for here to `journal`, in one write, so
/// two ending at once don't interleave. A journal that can't be written
/// is said and changes nothing of how the run ends.
pub fn note(journal: &Path, noted: &Noted) {
    let line = serde_json::json!({
        "at": noted.at,
        "folder": noted.folder.to_string_lossy(),
        "subcommand": noted.subcommand,
        "session": noted.session,
        "processor_seconds": noted.took.processors.as_secs(),
        "seconds": noted.took.wall.as_secs(),
        "status": noted.status,
    });
    let written = journal
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(journal)
        })
        .and_then(|mut file| file.write_all(format!("{line}\n").as_bytes()));
    if let Err(error) = written {
        eprintln!(
            "nix-offload: couldn't journal the build typed for here in {}: {error}",
            journal.display()
        );
    }
}

/// The time every process this one has waited for, and each they waited
/// for, spent on the processors: cargo's and its compilers', once cargo
/// has ended. Nothing where the kernel won't say.
fn waited_for() -> Duration {
    let of = |time: libc::timeval| {
        Duration::from_secs(u64::try_from(time.tv_sec).unwrap_or(0))
            + Duration::from_micros(u64::try_from(time.tv_usec).unwrap_or(0))
    };
    // SAFETY: getrusage writes only the one struct it's handed, which
    // is whole when zeroed, and reads nothing else of this process.
    let mut used: libc::rusage = unsafe { std::mem::zeroed() };
    // SAFETY: as above; `used` outlives the call.
    if unsafe { libc::getrusage(libc::RUSAGE_CHILDREN, &raw mut used) } != 0 {
        return Duration::ZERO;
    }
    of(used.ru_utime) + of(used.ru_stime)
}

/// cargo at `real` given `words`, whose subcommand is `subcommand`, run
/// here and waited for, on a machine that sends its builds away. It ends
/// with cargo's own code.
///
/// A signal that ends this process alone leaves cargo running, as it
/// does a shell's child; one sent to the group, as a terminal's and a
/// harness's stop are, ends both.
pub fn cargo(real: &str, words: &[String], subcommand: &str) -> Result<(), Failure> {
    let run = format!("cargo {subcommand}");
    let started = Instant::now();
    let before = waited_for();
    let status = Command::new(real)
        .args(words)
        .status()
        .map_err(|error| super::exited(&error))?;
    let took = Took {
        processors: waited_for().saturating_sub(before),
        wall: started.elapsed(),
    };
    eprintln!("nix-offload: {}", took.said(&run));
    let session = std::env::var("PI_SESSION_ID").ok();
    note(
        &crate::state().join(JOURNAL),
        &Noted {
            at: crate::now(),
            folder: &std::env::current_dir().unwrap_or_default(),
            subcommand,
            session: session.as_deref().filter(|session| !session.is_empty()),
            took,
            status: status.code(),
        },
    );
    match status.code() {
        Some(code) => ended::passed(code, || format!("{run} failed on this machine")),
        None => Err(Failure::passed(1, format!("{run} was ended here by a signal")).said_already()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_it_took_is_said_in_whole_seconds() {
        let took = Took {
            processors: Duration::from_millis(41_900),
            wall: Duration::from_millis(12_100),
        };
        assert_eq!(
            took.said("cargo clippy"),
            "cargo clippy took 41 processor seconds of this machine over 12 s, as \
             NIX_OFFLOAD_CARGO=here asked"
        );
    }

    #[test]
    fn a_build_typed_for_here_is_journalled_by_its_subcommand_alone() {
        let folder = tempfile::tempdir().expect("a folder");
        let journal = folder.path().join("state").join(JOURNAL);
        let took = Took {
            processors: Duration::from_secs(495),
            wall: Duration::from_secs(70),
        };
        for (session, status) in [(Some("0198-a"), Some(101)), (None, None)] {
            note(
                &journal,
                &Noted {
                    at: 100,
                    folder: Path::new("/home/one/tree"),
                    subcommand: "clippy",
                    session,
                    took,
                    status,
                },
            );
        }
        let kept = std::fs::read_to_string(&journal).expect("the journal");
        let lines: Vec<serde_json::Value> = kept
            .lines()
            .map(|line| serde_json::from_str(line).expect("a line of JSON"))
            .collect();
        assert_eq!(
            lines,
            [
                serde_json::json!({
                    "at": 100, "folder": "/home/one/tree", "subcommand": "clippy",
                    "session": "0198-a", "processor_seconds": 495, "seconds": 70,
                    "status": 101,
                }),
                serde_json::json!({
                    "at": 100, "folder": "/home/one/tree", "subcommand": "clippy",
                    "session": null, "processor_seconds": 495, "seconds": 70,
                    "status": null,
                }),
            ]
        );
    }

    #[test]
    fn the_processors_a_waited_child_took_are_counted() {
        let before = waited_for();
        // A shell that counts spends its time on a processor, where one
        // that sleeps spends none.
        let ran = Command::new("sh")
            .args(["-c", "i=0; while [ $i -lt 200000 ]; do i=$((i+1)); done"])
            .status()
            .expect("a shell runs");
        assert!(ran.success(), "the shell failed");
        assert!(
            waited_for() > before,
            "a child that counted to 200,000 took no processor time"
        );
    }
}
