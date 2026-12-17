//! Says a pain of the machine's into the count the agents' harness keeps
//! of them, as a program with no session in it must.
//!
//! The harness counts each call its sessions had refused or failed, and
//! tells a session when one recurs, so it is put to whoever can mend it
//! (`harness/extensions/own-pain-workflow/README.md`). What a program
//! meets is counted only where the program says it: until the sorter
//! did, a give-up of the kernel's reclaim was found only by whoever read
//! the sorter's journal. `harness/scripts/own-pain.ts` takes a program's
//! pain as `met failed NAME WORDS`, the words fixed ones of the program's
//! own and never output passed through, since a session is told them,
//! and keeps a line for it where the account's sessions keep theirs.
//!
//! `--pain SCRIPT=NODE` names that script in an account's own install of
//! the harness, and the node that runs it. The unit gives one for each
//! account that holds the harness (modules/slices/nixos.nix), and the
//! first whose script is a file is the one run: an account without the
//! harness, or a harness from before the script, has no file there, and
//! the sorter then says nothing and nothing is wrong. A harness whose
//! script is from before it took `met` refuses the words on standard
//! error, which is the sorter's journal, and counts nothing.
//!
//! No look of the sorter's waits on the command, and none fails for it.
//! It runs on a thread of its own, which is all that waits for it, and
//! is ended past [`WITHIN`]. One is run at a time: a pain said while the
//! last is still being said is dropped, so a command that hangs can't
//! leave one of itself behind for each pain that follows. A thread or a
//! command that won't start is said in the journal and stops nothing.
//! The command's own output goes nowhere, since it says only where the
//! line was kept; what it says on standard error, why a line was not
//! kept, reaches the journal as its own words.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// The longest the command may run before it is ended. A node that
/// started, loaded the script and refused its words took 0.13 s on an
/// idle machine; ten seconds allows for a node read back from the drive
/// while memory is short, and is far under the minute between two
/// sayings of the one pain said so far (`src/revive/watch.rs`).
pub const WITHIN: Duration = Duration::from_secs(10);

/// How often a running command is looked at for its end.
const LOOKED: Duration = Duration::from_millis(100);

/// The word node is given before the script, as the harness's own lines
/// run it: node warns of a package that names no module type each time
/// it strips a script of its types, and that warning is no pain's why.
const QUIET: &str = "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON";

/// How the sorter says a pain: by which scripts, each with its node.
pub struct Pain {
    /// Each account's script and the node that runs it, in the order
    /// given.
    by: Vec<(PathBuf, PathBuf)>,
    /// Whether a command is being run now.
    going: Arc<AtomicBool>,
}

impl Pain {
    /// A sayer of pains by the first of `by`, each a script and its node,
    /// whose script is a file. One given none says nothing.
    pub fn by(by: Vec<(PathBuf, PathBuf)>) -> Pain {
        Pain {
            by,
            going: Arc::new(AtomicBool::new(false)),
        }
    }

    /// The command that says the program `name` met a pain it would tell
    /// a person as `words`, or none where no script is a file.
    pub fn command(&self, name: &str, words: &str) -> Option<Command> {
        let (script, node) = self.by.iter().find(|(script, _)| script.is_file())?;
        let mut command = Command::new(node);
        command
            .arg(QUIET)
            .arg(script)
            .args(["met", "failed", name, words])
            .stdin(Stdio::null())
            .stdout(Stdio::null());
        Some(command)
    }

    /// Runs `command`, one of [`Pain::command`]'s, on a thread of its
    /// own, and gives that thread, which the sorter forgets and a case
    /// waits for. None where the last pain is still being said, or where
    /// no thread would start.
    pub fn run(&self, command: Command) -> Option<JoinHandle<()>> {
        if self.going.swap(true, Ordering::SeqCst) {
            return None;
        }
        let going = Arc::clone(&self.going);
        // A thread that won't start, as when memory is short, must not
        // panic the look that asked for it, which `thread::spawn` would.
        let said = thread::Builder::new().spawn(move || {
            if let Err(why) = ended_within(command, WITHIN) {
                eprintln!("jobs-sorter: a pain went unsaid: {why}.");
            }
            going.store(false, Ordering::SeqCst);
        });
        match said {
            Ok(said) => Some(said),
            Err(error) => {
                self.going.store(false, Ordering::SeqCst);
                eprintln!("jobs-sorter: a pain went unsaid: no thread would start: {error}.");
                None
            }
        }
    }
}

/// Runs `command` to its end, or ends it once it has run for `within`,
/// and says why where it didn't start or was ended. How it exits is its
/// own to say, on its standard error.
fn ended_within(mut command: Command, within: Duration) -> Result<(), String> {
    let program = Path::new(command.get_program()).display().to_string();
    let mut child = command
        .spawn()
        .map_err(|error| format!("{program} wouldn't start: {error}"))?;
    let deadline = Instant::now() + within;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => return Ok(()),
            Ok(None) if Instant::now() < deadline => thread::sleep(LOOKED),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "{program} was ended, not done within {} ms",
                    within.as_millis()
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::own_dir;
    use std::ffi::OsStr;
    use std::fs;

    /// The words every case says: a name and what it would tell a person.
    const NAME: &str = "some-program";
    const WORDS: &str = "Something of its own failed";

    /// Says the pain every case says through `pain`, as the sorter does.
    fn say(pain: &Pain) -> Option<JoinHandle<()>> {
        pain.command(NAME, WORDS)
            .and_then(|command| pain.run(command))
    }

    #[test]
    fn a_pain_is_said_by_the_first_script_that_is_a_file_with_the_words_it_is_given() {
        let own = own_dir("pain-command");
        let absent = own.0.join("absent.ts");
        let script = own.0.join("own-pain.ts");
        fs::write(&script, "").unwrap();
        let pain = Pain::by(vec![
            (absent, PathBuf::from("/a/node")),
            (script.clone(), PathBuf::from("/another/node")),
        ]);
        let command = pain
            .command(NAME, WORDS)
            .expect("a script that is a file is one to say a pain by");
        assert_eq!(
            command.get_program(),
            OsStr::new("/another/node"),
            "the node run is the one given with the script that is a file"
        );
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            [
                OsStr::new("--disable-warning=MODULE_TYPELESS_PACKAGE_JSON"),
                script.as_os_str(),
                OsStr::new("met"),
                OsStr::new("failed"),
                OsStr::new(NAME),
                OsStr::new(WORDS),
            ],
            "node is given the harness's own line: the script, then met failed, the name \
             and the words as one word"
        );
    }

    #[test]
    fn where_no_script_is_a_file_nothing_is_run() {
        let own = own_dir("pain-absent");
        // A folder of the script's name is no script either.
        let folder = own.0.join("own-pain.ts");
        fs::create_dir(&folder).unwrap();
        for by in [
            Vec::new(),
            vec![(own.0.join("absent.ts"), PathBuf::from("true"))],
            vec![(folder, PathBuf::from("true"))],
        ] {
            let pain = Pain::by(by);
            assert!(
                say(&pain).is_none(),
                "a pain with no script to say it by starts no thread"
            );
            assert!(
                !pain.going.load(Ordering::SeqCst),
                "and leaves nothing taken for going"
            );
        }
    }

    #[test]
    fn a_pain_said_while_the_last_is_still_being_said_is_dropped_and_the_next_is_said() {
        let own = own_dir("pain-going");
        let script = own.0.join("own-pain.ts");
        fs::write(&script, "").unwrap();
        // `true` stands in for node: it takes any words and ends at once.
        let pain = Pain::by(vec![(script, PathBuf::from("true"))]);
        pain.going.store(true, Ordering::SeqCst);
        assert!(
            say(&pain).is_none(),
            "a pain said while one is going starts no second command"
        );
        pain.going.store(false, Ordering::SeqCst);
        for nth in ["first", "second"] {
            let said =
                say(&pain).unwrap_or_else(|| panic!("the {nth} pain said with none going is run"));
            said.join().expect("the thread that says it ends cleanly");
            assert!(
                !pain.going.load(Ordering::SeqCst),
                "a command that ended leaves the next free to run, after the {nth}"
            );
        }
    }

    #[test]
    fn a_node_that_wont_start_stops_nothing_and_leaves_the_next_free() {
        let own = own_dir("pain-no-node");
        let script = own.0.join("own-pain.ts");
        fs::write(&script, "").unwrap();
        let pain = Pain::by(vec![(script, own.0.join("no-node"))]);
        for nth in ["first", "second"] {
            let said = say(&pain)
                .unwrap_or_else(|| panic!("the {nth} pain is tried though no node is there"));
            said.join()
                .expect("the thread ends cleanly where node won't start");
        }
        let why = ended_within(Command::new(own.0.join("no-node")), WITHIN)
            .expect_err("a program that isn't there doesn't start");
        assert!(
            why.contains("no-node wouldn't start: "),
            "the line names the program and says it wouldn't start, not: {why}"
        );
    }

    #[test]
    fn a_command_that_outlasts_its_time_is_ended_and_one_that_ends_is_left_to() {
        let mut long = Command::new("sleep");
        long.arg("600");
        let began = Instant::now();
        let why = ended_within(long, Duration::from_millis(300))
            .expect_err("a command still running past its time is ended");
        // Ten minutes is what it would have run for; a minute allows a
        // machine far busier than any that builds this.
        assert!(
            began.elapsed() < Duration::from_mins(1),
            "the command was waited on for {:?}, as if it were never ended",
            began.elapsed()
        );
        assert_eq!(
            why, "sleep was ended, not done within 300 ms",
            "the line names the program and the time it was given"
        );
        assert_eq!(
            ended_within(Command::new("true"), WITHIN),
            Ok(()),
            "a command that ends within its time is not ended"
        );
    }
}
