//! The system daemon vouching for processes a user daemon can't read.
//!
//! A user daemon can't read the open files of root's processes, so it
//! would judge every candidate unknown and keep it. Once a scan, it asks
//! the system daemon which processes touch anything under its roots. The
//! answer vouches, by pid and start, for every process the system daemon
//! read, and tells of those touching the asker's own files, with only
//! what judging a use needs: those files, the name each was called by,
//! and the build variables pointing there. Nothing else of another
//! account's processes leaves the system daemon.

use crate::activity::Process;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Answer {
    /// Every process the system daemon read, by pid and start in ticks.
    pub vouched: Vec<(u32, u64)>,
    /// Those touching the asker's files beneath its roots, cut down to that.
    pub touching: Vec<Process>,
}

impl Answer {
    /// Whether every path it holds is UTF-8, and so reads the same to a
    /// guard from before paths crossed to the byte.
    pub fn plain(&self) -> bool {
        self.touching.iter().all(|process| {
            let paths = process.exe.iter().chain(&process.cwd);
            paths
                .chain(&process.files)
                .chain(&process.maps)
                .all(|path| path.to_str().is_some())
        })
    }
}

use crate::activity::BUILD_VARIABLES;
use crate::socket;
use std::time::Duration;

/// Why a system daemon from before wasn't asked of a root that isn't
/// UTF-8, as the pass's line says it.
pub const OLDER: &str = "it is an older build, which would misread a folder of this account's \
                         whose name isn't UTF-8";

/// How long to wait for the system daemon, which scans every process to
/// answer, one ask at a time. A scan of 1,900 processes took 1.8 s, and
/// more at background weight on a loaded machine, so at 2 s the ask failed
/// in spells: every process this account can't read then counted as maybe
/// using every target, and nothing short of critically full was freed.
/// On 14 November 27 targets were kept at nearly full for "process 1
/// can't be read" while one build filled cargo's filesystem.
pub(crate) const ASK_TIMEOUT: Duration = Duration::from_secs(10);

/// How long to go without asking a system daemon that didn't answer, so
/// one that hangs costs a pass its wait now and then, not every scan.
pub(crate) const ASK_AGAIN: Duration = Duration::from_secs(30);

/// How long the system daemon is waited on to empty what it's handed. A
/// trash it's still emptying after that is gone by the next pass.
const HAND_TIMEOUT: Duration = Duration::from_secs(60);

/// Asks again, once, what the daemon refused as too soon: another of the
/// account's askers, a plan beside the daemon, may have just asked, and
/// the daemon allows one ask of a kind in a moment.
fn patiently<T>(once: impl Fn() -> Result<T, String>) -> Result<T, String> {
    match once() {
        Err(why) if why == socket::TOO_SOON => {
            std::thread::sleep(socket::ASK_EVERY);
            once()
        }
        heard => heard,
    }
}

/// Hands the system daemon at `at` the trashes a pass left in `folder`,
/// this account's own, that hold what only root may remove, and waits for
/// them to be emptied. The folder is named with every link on the way to
/// it resolved, as a home that is one is, since the daemon follows none.
pub fn hand(at: &Path, folder: &Path) -> Result<(), String> {
    let request = socket::Request::Leftovers {
        path: std::fs::canonicalize(folder).unwrap_or_else(|_| folder.to_owned()),
    };
    patiently(|| match socket::ask(at, &request, HAND_TIMEOUT) {
        Ok(socket::Reply::Emptied) => Ok(()),
        Ok(other) => Err(format!("the system daemon answered {other:?}")),
        Err(error) => Err(error.to_string()),
    })
}

/// Asks the system daemon at `at` what the processes `pids` touch
/// beneath `roots`, waiting `timeout` for each answer: one, or as many
/// as three of a daemon from before with another's scan in hand.
///
/// A system daemon from before paths crossed to the byte, as a switch
/// leaves one for a moment, refuses the word saying this asker reads
/// such a path, before counting the ask. It is then asked as one from
/// before asked, though never with a root that isn't UTF-8: it would
/// read that as naming nothing, and vouch for a process as touching
/// none of the asker's files. One such root among others stops the ask,
/// as the daemon answers for them all at once.
pub fn ask(
    at: &Path,
    roots: &[PathBuf],
    pids: &[u32],
    timeout: Duration,
) -> Result<Answer, String> {
    let ask = |raw| {
        let request = socket::Request::Processes {
            roots: roots.to_vec(),
            pids: pids.to_vec(),
            raw,
        };
        let once = || match socket::ask(at, &request, timeout) {
            Ok(socket::Reply::Answer(answer)) => Ok(answer),
            Ok(other) => Err(format!("the system daemon answered {other:?}")),
            Err(error) => Err(error.to_string()),
        };
        patiently(once)
    };
    match ask(true) {
        Err(why) if why.starts_with(socket::WONT_READ) => {
            if roots.iter().all(|root| root.to_str().is_some()) {
                ask(false)
            } else {
                Err(OLDER.to_owned())
            }
        }
        heard => heard,
    }
}

/// Whether `uid` owns `path` or a directory it lies in, and so whether
/// it's theirs to hear of. A root-owned file a `sudo cargo` left in the
/// account's target is in what the account may delete, so a process
/// holding it has to count; a path that's gone is judged by what it lay in.
pub fn reached_by(path: &Path, uid: u32) -> bool {
    use std::os::unix::fs::MetadataExt;
    path.is_absolute()
        && path
            .ancestors()
            .any(|at| std::fs::symlink_metadata(at).is_ok_and(|meta| meta.uid() == uid))
}

/// What the system daemon tells an asker of `processes` beneath `roots`,
/// where `reaches` says whether a path is the asker's to hear of.
pub fn answer(processes: &[Process], roots: &[PathBuf], reaches: impl Fn(&Path) -> bool) -> Answer {
    let theirs = |path: &Path| {
        path.is_absolute() && roots.iter().any(|root| path.starts_with(root)) && reaches(path)
    };
    let mut told = Answer::default();
    for process in processes.iter().filter(|process| process.readable) {
        told.vouched.push((process.pid, process.start_ticks));
        let keep = |paths: &[PathBuf]| -> Vec<PathBuf> {
            paths.iter().filter(|path| theirs(path)).cloned().collect()
        };
        let cwd = process.cwd.clone().filter(|cwd| theirs(cwd));
        let files = keep(&process.files);
        let maps = keep(&process.maps);
        let env: Vec<(OsString, OsString)> = process
            .env
            .iter()
            .filter(|(name, value)| {
                let value = Path::new(value);
                // A variable naming the asker's target, something in it, or
                // a directory of the asker's its targets sit in.
                BUILD_VARIABLES.iter().any(|variable| name == variable)
                    && reaches(value)
                    && roots
                        .iter()
                        .any(|root| value.starts_with(root) || root.starts_with(value))
            })
            .cloned()
            .collect();
        let exe_here = process.exe.as_deref().is_some_and(theirs);
        if cwd.is_none() && files.is_empty() && maps.is_empty() && env.is_empty() && !exe_here {
            continue;
        }
        let exe = if exe_here {
            process.exe.clone()
        } else {
            process
                .exe
                .as_deref()
                .and_then(Path::file_name)
                .map(PathBuf::from)
        };
        let called = process
            .cmdline
            .first()
            .and_then(|word| Path::new(word).file_name())
            .map(OsString::from);
        let mode = process
            .cmdline
            .get(1)
            .filter(|word| *word == "proc-macro")
            .cloned();
        told.touching.push(Process {
            pid: process.pid,
            uid: process.uid,
            start_ticks: process.start_ticks,
            start_unread: false,
            name: process.name.clone(),
            exe,
            cwd,
            cmdline: called.into_iter().chain(mode).collect(),
            env,
            files,
            maps,
            readable: true,
            write_bytes: None,
            cgroup: None,
        });
    }
    told
}

/// The asker's scan with what the system daemon vouched for in place of
/// what it couldn't read. A process it never mentioned, or whose pid now
/// belongs to a process started since, stays unreadable. One whose start
/// the asker never read is the one the system daemon read under its pid
/// a moment later, and takes the start that one read.
pub fn merge(local: Vec<Process>, answer: &Answer) -> Vec<Process> {
    local
        .into_iter()
        .map(|process| {
            if process.readable {
                return process;
            }
            let same = |pid: u32, start_ticks: u64| {
                pid == process.pid && (process.start_unread || start_ticks == process.start_ticks)
            };
            let told = |seen: &&Process| same(seen.pid, seen.start_ticks);
            if let Some(seen) = answer.touching.iter().find(told) {
                return seen.clone();
            }
            let vouched = |&&(pid, start_ticks): &&(u32, u64)| same(pid, start_ticks);
            if let Some(&(_, start_ticks)) = answer.vouched.iter().find(vouched) {
                return Process {
                    pid: process.pid,
                    uid: process.uid,
                    start_ticks,
                    name: process.name,
                    readable: true,
                    ..Default::default()
                };
            }
            process
        })
        .collect()
}
