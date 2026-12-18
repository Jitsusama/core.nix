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
//! which may hold what isn't ours to keep. It is written before the cost
//! is said, so a caller that stopped reading loses neither.
//!
//! A stop sent to this process is passed on to cargo (`waited.rs`), so
//! it is cargo that ends, and a build its caller gave up on is counted
//! as any other: waited for with no more, a stop to this process alone
//! would have left cargo compiling, and one to the group would have
//! ended both with nothing said or kept.
//!
//! What is counted is cargo and every process it waited for, its
//! compilers among them. A compile handed to a server that outlives the
//! build, as a compiler cache's is, is the server's and isn't counted.
//!
//! Only a machine that sends its builds away counts one: on any other,
//! cargo takes this process's place as it always did.

use std::io::Write as _;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use terminal_kit::{Exit, Failure};

use super::waited::{self, Ended};
use crate::ended;

/// The journal of builds typed for here, under the state folder.
pub const JOURNAL: &str = "nix-offload/typed-here.jsonl";

/// The most letters of a subcommand or a session a line keeps: both are
/// the caller's own words, and a line is written whole in one write.
const KEPT: usize = 64;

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
    /// How cargo ended; none where a signal ended it, or where how it
    /// ended is unknown here: unread, or a cargo that goes on.
    pub status: Option<i32>,
}

/// Adds a line for a build typed for here to `journal`, in one write, so
/// two ending at once don't interleave. A journal that can't be written
/// is said and changes nothing of how the run ends: one whose name is a
/// link is such a one, since the line would go wherever the link's maker
/// pointed it.
pub fn note(journal: &Path, noted: &Noted) {
    let kept = |words: &str| words.chars().take(KEPT).collect::<String>();
    let line = serde_json::json!({
        "at": noted.at,
        "folder": noted.folder.to_string_lossy(),
        "subcommand": kept(noted.subcommand),
        "session": noted.session.map(kept),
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
                .custom_flags(libc::O_NOFOLLOW)
                .open(journal)
        })
        .and_then(|mut file| file.write_all(format!("{line}\n").as_bytes()));
    if let Err(error) = written {
        let _ = writeln!(
            std::io::stderr(),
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
/// A stop that can't be heard, as a kill is, still ends this process
/// alone and leaves cargo running, uncounted.
pub fn cargo(real: &str, words: &[String], subcommand: &str) -> Result<(), Failure> {
    let run = format!("cargo {subcommand}");
    let started = Instant::now();
    let before = waited_for();
    // No time is named, so cargo is never ended from here: it has each
    // stop passed on, and ends only as cargo does.
    let how =
        waited::waited(Command::new(real).args(words)).map_err(|error| super::exited(&error))?;
    let status = how.status();
    let took = Took {
        processors: waited_for().saturating_sub(before),
        wall: started.elapsed(),
    };
    let session = std::env::var("PI_SESSION_ID").ok();
    note(
        &crate::state().join(JOURNAL),
        &Noted {
            at: crate::now(),
            folder: &std::env::current_dir().unwrap_or_default(),
            subcommand,
            session: session.as_deref().filter(|session| !session.is_empty()),
            took,
            status: status.and_then(|status| status.code()),
        },
    );
    // Written, not printed: a caller that stopped reading would end this
    // process there, with cargo's code lost.
    let _ = writeln!(std::io::stderr(), "nix-offload: {}", took.said(&run));
    ends(&run, how)
}

/// How `run` ends here, by `how` the cargo waited for ended: with
/// cargo's own code where it has one.
fn ends(run: &str, how: Ended) -> Result<(), Failure> {
    match (how.status().and_then(|status| status.code()), how) {
        (Some(code), _) => ended::passed(code, || format!("{run} failed on this machine")),
        // It ran, and was journalled: said as a cargo that couldn't
        // start, a build that compiled in full left no line.
        (None, Ended::Unread(error)) => Err(Failure::new(
            Exit::Unavailable,
            format!("{run} ran on this machine, and how it ended couldn't be read"),
        )
        .because(error.to_string())),
        // A stop that couldn't be sent on to cargo: said as a signal's
        // end, a cargo that goes on read as one that had ended.
        (None, Ended::Held { .. }) => Err(Failure::new(
            Exit::Unavailable,
            format!("{run} couldn't be stopped from here, and goes on"),
        )),
        (None, _) => {
            Err(Failure::passed(1, format!("{run} was ended here by a signal")).said_already())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Each was said as cargo's own end, or as a cargo that never
    // started, of a build that ran.
    #[test]
    fn a_cargo_whose_end_is_unknown_isnt_said_as_ended_by_a_signal() {
        let unread = ends(
            "cargo build",
            Ended::Unread(std::io::Error::other("no child")),
        )
        .expect_err("an end nobody read is no pass");
        assert_eq!(
            (unread.code(), unread.what.as_str(), unread.why.as_deref()),
            (
                69,
                "cargo build ran on this machine, and how it ended couldn't be read",
                Some("no child")
            )
        );
        let held = ends("cargo build", Ended::Held { outlasted: false })
            .expect_err("a cargo that goes on is no pass");
        assert_eq!(
            (held.code(), held.what.as_str()),
            (69, "cargo build couldn't be stopped from here, and goes on")
        );
    }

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
    fn a_journal_whose_name_is_a_link_is_left_alone() {
        let folder = tempfile::tempdir().expect("a folder");
        let journal = folder.path().join(JOURNAL);
        let elsewhere = folder.path().join("elsewhere");
        std::fs::create_dir_all(journal.parent().expect("its folder")).expect("the folder");
        std::fs::write(&elsewhere, "").expect("a file elsewhere");
        std::os::unix::fs::symlink(&elsewhere, &journal).expect("a link");
        note(
            &journal,
            &Noted {
                at: 100,
                folder: Path::new("/home/one/tree"),
                subcommand: "clippy",
                session: None,
                took: Took {
                    processors: Duration::ZERO,
                    wall: Duration::ZERO,
                },
                status: Some(0),
            },
        );
        assert_eq!(
            std::fs::read_to_string(&elsewhere).expect("the file elsewhere"),
            "",
            "a line went through a link at the journal's name"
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
