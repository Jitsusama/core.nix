//! Says a pain of the account's own into the count the agents' harness
//! keeps of a machine's pains, as a program with no session in it must.
//!
//! The harness counts each call its sessions had refused or failed, and
//! tells a session when one recurs, so it is put to whoever can mend it
//! (`harness/extensions/own-pain-workflow/README.md`). What a program
//! meets is counted only where the program says it: until the guard
//! did, a disk past its bound was found by whoever read the guard's
//! journal. `harness/scripts/own-pain.ts` takes a program's pain as
//! `met failed NAME WORDS`, the words fixed ones of the program's own
//! and never output passed through, since a session is told them, and
//! keeps a line for it where the account's sessions keep theirs.
//!
//! The config's `pain` names that script in the account's own install
//! of the harness, and the node that runs it ([`By`]). Only the
//! account's guard may be given one: the machine's runs as root, which
//! the script keeps nothing for. Where the script is no file, as in an
//! account whose harness is from before it or is being put in place,
//! the guard says nothing, keeps nothing and nothing is wrong.
//!
//! No step of the guard's waits on the command, and none fails for it.
//! It runs on a thread of its own, by the guard's own runner
//! (`commands.rs`): in a group of its own, ended whole past [`WITHIN`]
//! and at the guard's stop. One is run at a time: a pain met while the
//! last is still being said is dropped, so a command that hangs can't
//! leave one of itself behind for each pain that follows. A thread or
//! a command that won't start is said in the guard's log and stops
//! nothing. What the command prints goes nowhere, since it says only
//! where the line was kept; what it says on standard error, why a line
//! was not kept, reaches the guard's log as its own words.
//!
//! Which disks are past their bound is kept between guards ([`Past`]),
//! so a guard started again, as each switch starts one, says nothing
//! of a disk the last guard said.

use crate::band::Band;
use crate::commands::{self, Job, Ran};
use crate::config::Scope;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;

/// The name the guard's pain is counted by.
pub const NAME: &str = "disk-bound";

/// What the guard would tell a person of it: fixed words, with no
/// number and no disk's name in them, since the count makes alike what
/// differs from one time to the next and tells a session the rest.
pub const WORDS: &str = "A disk past its bound";

/// The longest the command may run before it is ended. A node that
/// started, loaded the script and refused its words took 0.13 s on an
/// idle machine; ten seconds allows for a node read back from the
/// drive while memory is short, and is two of the guard's steps
/// of five seconds.
pub const WITHIN: Duration = Duration::from_secs(10);

/// The word node is given before the script, as the harness's own lines
/// run it: node warns of a package that names no module type each time
/// it strips a script of its types, and that warning is no pain's why.
const QUIET: &str = "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON";

/// How much of what the command says is kept, of which only what it
/// says on standard error is ever said on.
const KEPT: usize = 4096;

/// The file in the account's guard's state folder that keeps which
/// disks are past their bound.
pub const FILE: &str = "past-bound.json";

/// What the account's guard says a pain by, as its config gives it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct By {
    /// The harness's script that takes a program's pain, in the
    /// account's own install.
    pub script: PathBuf,
    /// The node that runs it, or what starts that node apart from the
    /// guard, as a machine with slices does.
    pub node: PathBuf,
}

/// Refuses what a config of `scope` is `told` to say a pain by where
/// it is the machine's guard's, or names a path that isn't plain and
/// absolute: a script looked for where none is says nothing, with
/// nothing to show it. A config told nothing is refused nothing.
pub fn told(told: Option<&By>, scope: Scope) -> Result<(), String> {
    let Some(by) = told else {
        return Ok(());
    };
    if scope == Scope::System {
        return Err("pain belongs to the user daemon".to_owned());
    }
    for path in [&by.script, &by.node] {
        if !crate::config::plain_absolute(path) {
            return Err(format!("{} is not a plain absolute path", path.display()));
        }
    }
    Ok(())
}

/// What a saying's thread runs.
pub type Saying = Box<dyn FnOnce() + Send>;

/// What starts a saying's thread on its job. The guard's own names the
/// thread `pain`; a case hands a guard another, to run the saying where
/// it can wait for it, or to refuse a thread.
pub type Starts = Arc<dyn Fn(Saying) -> io::Result<JoinHandle<()>> + Send + Sync>;

/// Lowers the flag that a saying is going once dropped: as its command
/// ends, and where a thread wouldn't start or dropped the job unrun.
struct Lowers(Arc<AtomicBool>);

impl Drop for Lowers {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

/// How the guard says its pain: by which script, with which node.
pub struct Pain {
    by: By,
    /// Whether a command is being run now.
    going: Arc<AtomicBool>,
    /// What starts a saying's thread in place of the guard's own.
    starts: Option<Starts>,
}

impl Pain {
    /// A sayer of the guard's pain by `by`.
    #[must_use]
    pub fn by(by: By) -> Pain {
        Pain {
            by,
            going: Arc::new(AtomicBool::new(false)),
            starts: None,
        }
    }

    /// Has `starts` start each saying's thread in place of the guard's
    /// own.
    pub fn started_by(&mut self, starts: Starts) {
        self.starts = Some(starts);
    }

    /// Whether there is a script to say a pain by: a file, and not
    /// a folder of its name.
    #[must_use]
    pub fn can_say(&self) -> bool {
        self.by.script.is_file()
    }

    /// The command that says the guard met its pain, or none where the
    /// script is no file.
    #[must_use]
    pub fn job(&self) -> Option<Job> {
        if !self.can_say() {
            return None;
        }
        let argv = [
            self.by.node.as_os_str(),
            QUIET.as_ref(),
            self.by.script.as_os_str(),
            "met".as_ref(),
            "failed".as_ref(),
            NAME.as_ref(),
            WORDS.as_ref(),
        ];
        Some(Job {
            argv: argv.map(ToOwned::to_owned).to_vec(),
            cwd: None,
            env: Vec::new(),
            timeout: WITHIN,
            limit: KEPT,
            idle: false,
        })
    }

    /// Says the pain on a thread of its own, which the guard forgets,
    /// and whether one was started to: not where the script is no file,
    /// where the last pain is still being said, or where no thread
    /// would start, the last two said in the guard's log.
    #[must_use]
    pub fn say(&self) -> bool {
        let Some(job) = self.job() else {
            return false;
        };
        if self.going.swap(true, Ordering::SeqCst) {
            say!("disk-guard: a pain went unsaid: the last is still being said");
            return false;
        }
        let lowers = Lowers(Arc::clone(&self.going));
        let node = self.by.node.clone();
        let saying: Saying = Box::new(move || {
            let _lowers = lowers;
            if let Some(why) = unsaid(&node, commands::run(&job)) {
                say!("disk-guard: a pain went unsaid: {why}");
            }
        });
        // A thread that won't start, as when memory is short, must not
        // end the step that asked for it, which `thread::spawn` would.
        let started = match &self.starts {
            Some(starts) => starts(saying),
            None => std::thread::Builder::new()
                .name("pain".to_owned())
                .spawn(saying),
        };
        match started {
            Ok(_forgotten) => true,
            Err(error) => {
                say!("disk-guard: a pain went unsaid: no thread would start: {error}");
                false
            }
        }
    }
}

/// Why the command `node` ran as `ran` left the pain unsaid, as far as
/// the guard can tell, or none where it can't tell that it did: how
/// the script exits is its own to say, on its standard error, and a
/// command ended at the guard's stop has nobody to tell.
#[must_use]
pub fn unsaid(node: &Path, ran: io::Result<Ran>) -> Option<String> {
    let node = node.display();
    let output = match ran {
        Err(error) => return Some(format!("{node} wouldn't start: {error}")),
        Ok(Ran::TimedOut) => {
            let within = WITHIN.as_secs();
            return Some(format!("{node} was ended, not done within {within} s"));
        }
        Ok(Ran::Stopped) => return None,
        Ok(Ran::Finished(output)) => output,
    };
    let words = String::from_utf8_lossy(&output.stderr);
    // On one line, whatever the command wrote.
    let words = words.trim().escape_debug();
    match output.status {
        Some(0) if output.stderr.trim_ascii().is_empty() => None,
        Some(0) => Some(format!("the count says: {words}")),
        Some(code) => Some(format!("{node} ended with {code}: {words}")),
        None => Some(format!("{node} was ended by a signal: {words}")),
    }
}

/// One disk as a step read it, for [`Past::read`].
#[derive(Clone, Copy, Debug)]
pub struct Read<'a> {
    /// Where it is mounted, which the guard's memory keeps a disk by
    /// from one guard to the next; a device's number moves at a boot.
    pub path: &'a Path,
    /// The band the step found it in.
    pub band: Band,
    /// Whether its room is past where filling begins by the margin a
    /// band is left by (`band.rs`). A guard holds a band to that margin
    /// only from its own last look, so one started again reads as
    /// healthy a disk the last guard still held as filling.
    pub clear: bool,
}

/// What [`FILE`] holds.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Kept {
    #[serde(default = "crate::state::version")]
    version: u32,
    /// Where each disk past its bound is mounted.
    #[serde(default, with = "crate::state::paths::each")]
    past: BTreeSet<PathBuf>,
    /// What a newer guard wrote that this one doesn't know.
    #[serde(flatten)]
    rest: serde_json::Map<String, serde_json::Value>,
}

/// The disks past their bound: each one a step read past healthy that
/// none has read healthy and clear since. Kept in the guard's state
/// as it changes, unflushed, so no step waits on the disk for it.
pub struct Past {
    file: PathBuf,
    kept: Kept,
    /// Why it last couldn't be kept, said once until it changes.
    refused: Option<String>,
}

impl Past {
    /// What the guard before kept in `state`, or none past its bound
    /// where it kept nothing. A file that won't read is said and read
    /// as none, so each disk past its bound is said once more.
    #[must_use]
    pub fn kept_in(state: &Path) -> Past {
        let file = state.join(FILE);
        let kept = crate::state::load(&file).unwrap_or_else(|error| {
            say!(
                "disk-guard: reading {}: {error}: a disk past its bound is said again",
                file.display()
            );
            None
        });
        Past {
            file,
            kept: kept.unwrap_or_default(),
            refused: None,
        }
    }

    /// Takes one step's `reads`, and gives the disk deepest past its
    /// bound of those that left healthy at it, with its band, or none
    /// where none did. A disk past healthy is past its bound until a
    /// step reads it healthy and clear, however deep it goes or eases
    /// meanwhile; one no step could read stays as it was. `can_say`
    /// is asked only where a disk left healthy: where it says no,
    /// none is taken as having left, so the first step it says yes
    /// at gives what is past its bound by then.
    pub fn read<'a>(
        &mut self,
        reads: impl IntoIterator<Item = Read<'a>>,
        can_say: impl FnOnce() -> bool,
    ) -> Option<(PathBuf, Band)> {
        let mut left = Vec::new();
        let mut changed = false;
        for read in reads {
            if read.band == Band::Healthy {
                changed |= read.clear && self.kept.past.remove(read.path);
            } else if !self.kept.past.contains(read.path) {
                left.push((read.path.to_owned(), read.band));
            }
        }
        if !left.is_empty() && can_say() {
            changed = true;
            self.kept
                .past
                .extend(left.iter().map(|(path, _)| path.clone()));
        } else {
            left.clear();
        }
        if changed {
            self.keep();
        }
        // The first of the deepest, as `max_by_key` gives the last.
        left.into_iter().rev().max_by_key(|(_, band)| *band)
    }

    /// Keeps the disks past their bound, saying a refusal once.
    fn keep(&mut self) {
        self.kept.version = crate::state::VERSION;
        let refused = crate::state::save_unflushed(&self.file, &self.kept)
            .err()
            .map(|error| format!("keeping {}: {error}", self.file.display()));
        if let Some(why) = refused
            .as_ref()
            .filter(|why| self.refused.as_ref() != Some(why))
        {
            say!("disk-guard: {why}: a guard started again may say a disk past its bound again");
        }
        self.refused = refused;
    }
}
