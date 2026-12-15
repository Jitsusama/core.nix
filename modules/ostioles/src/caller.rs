//! Who asked for a show, which is the person's own press alone.
//!
//! A show moves what a window of Joel's shows, and which cell that is is
//! his to choose: a row of his launcher, a key, a line he typed. The
//! daemon's socket takes any process of his account, a pi session's
//! command among them, and a window shows what the daemon passes it, so
//! the daemon asks who is at the other end before it passes anything.
//!
//! The kernel names that process, never a number the ask says. What a
//! session's command carries in its environment says whose it is, as the
//! portal reads of itself before it asks a window's door: the harness
//! sets one name for each command of a session's own and two more for all
//! a subagent runs, and everything such a command starts carries them
//! on. A command that unset them for what it started would pass, so the
//! processes that started the asker are read as well, for as far up as
//! they are his account's. A show is refused where the asker or one of
//! those carries a name, where the asker's own environment or its
//! starter can't be read, and where the kernel names no process at all.
//! The refusal and the journal name the process that carries the name,
//! so a person reading either knows which command to look at.
//!
//! This is a line of manners and no boundary: his launcher and his own
//! shell carry none of the names and pass, and a process that left its
//! starter behind before it asked passes too. It keeps a session's
//! command from moving his windows by habit or mistake, and the journal
//! says who asked each show, by the kernel's word, for whoever reads
//! back how a window came to move. What the ask or a window said is
//! written there between quotes, a quote in it escaped, so nothing said
//! reads as the journal's own words. A show that was passed on is a
//! line each time; refusals are paced by their code (journal.rs), since
//! a command of a session's can ask as often as it likes.
//!
//! The process is held by a descriptor of its own while it's read, and
//! must still be running after, so what was read was that process's and
//! not a later one's given its number. The number itself is the one the
//! kernel took as the connection was made (`SO_PEERCRED`), which every
//! kernel the machines and the builders run gives; a process that ended
//! and whose number was given out again before the daemon looked would
//! be read in its place, which a line of manners can bear.

use std::fs;
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::net::UnixStream;
use std::path::Path;

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::process::{Pid, PidfdFlags, getuid, pidfd_open};
use serde_json::Value;

use crate::show::refused;
use crate::socket;

/// What a command a pi session ran carries in its environment, as does
/// everything that command starts: the harness sets the first for each
/// command of a session's own and the others for all a subagent runs.
pub const A_SESSION_S: [&str; 3] = ["PI_BASH_CALL", "SUBAGENT_SUPERVISOR", "SUBAGENT_RUN_ID"];

/// The code a show is refused by where what asked is not known to be the
/// person's own press.
pub const NOT_THE_PERSONS: &str = "not-the-persons";

/// Where the kernel says what each process is.
pub const PROCESSES: &str = "/proc";

/// How many of the processes that started the asker are read at most,
/// which is well past how deep a login's run, so a reading that went
/// round, were a number given out again as it went, still ends.
const DEEPEST: usize = 64;

/// How much of a program's path the journal is told, in bytes, and how
/// much of a word an ask or a window said.
const PATH: usize = 256;
const WORD: usize = 64;

/// Why a show is refused for who asked it.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    /// The kernel names no process at the other end.
    Unnamed,
    /// The process that asked ended, or its environment can't be read.
    Unread(u32),
    /// The process that asked, or one that started it, carries this
    /// name: `carrier` is the one that does.
    ASessionS {
        asked: u32,
        mark: &'static str,
        carrier: u32,
    },
}

/// The process that asked, as the kernel names it.
#[derive(Debug, PartialEq, Eq)]
pub struct Caller {
    pub process: u32,
    /// Its program's path as the kernel gives it, written so it can't
    /// break a line, or none where it can't be read.
    pub program: Option<String>,
}

/// Who asked on a connection, and why its show is refused, if it is.
#[derive(Debug, PartialEq, Eq)]
pub struct Asker {
    /// None where the kernel names no process.
    pub caller: Option<Caller>,
    pub refused: Option<Refused>,
}

/// Who is at the other end of `stream`, by the kernel's word, and whether
/// a show it asks is the person's own.
#[must_use]
pub fn asker(stream: &UnixStream) -> Asker {
    let Some(process) = socket::other_end(stream) else {
        return Asker {
            caller: None,
            refused: Some(Refused::Unnamed),
        };
    };
    let processes = Path::new(PROCESSES);
    // Held from before it's read until after, so what is read is one
    // process's throughout.
    let held = i32::try_from(process)
        .ok()
        .and_then(Pid::from_raw)
        .and_then(|process| pidfd_open(process, PidfdFlags::empty()).ok());
    let program = program(processes, process);
    let refused = match &held {
        None => Some(Refused::Unread(process)),
        Some(held) => judged(processes, getuid().as_raw(), process)
            .err()
            .or_else(|| ended(held).then_some(Refused::Unread(process))),
    };
    Asker {
        caller: Some(Caller { process, program }),
        refused,
    }
}

/// Whether the process `held` names has ended: a descriptor of a process
/// reads as ready once it has.
fn ended(held: &OwnedFd) -> bool {
    let mut asked = [PollFd::new(held, PollFlags::IN)];
    let at_once = Timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    !matches!(poll(&mut asked, Some(&at_once)), Ok(0))
}

/// What a process's status says of it that the reading turns on.
struct Stood {
    /// The account it runs as.
    account: u32,
    /// The process that started it, or the one it was left to.
    parent: u32,
}

/// How the process `process` stands, or none where it can't be read.
fn stood(processes: &Path, process: u32) -> Option<Stood> {
    // A status that can't be read is a process that ended, or one the
    // kernel won't show this account: it is said as none, and the reading
    // of who started the asker ends there.
    let status = fs::read(processes.join(process.to_string()).join("status")).ok()?;
    // A process names itself in any bytes it likes, and its name is a
    // line of its status: what isn't words there is read past.
    let status = String::from_utf8_lossy(&status);
    let first = |name: &str| -> Option<u32> {
        let said = status.lines().find_map(|line| line.strip_prefix(name))?;
        said.split_whitespace().next()?.parse().ok()
    };
    Some(Stood {
        account: first("Uid:")?,
        parent: first("PPid:")?,
    })
}

/// What a process carries of a session's names.
enum Carries {
    /// Its environment can't be read.
    Unread,
    Nothing,
    This(&'static str),
}

/// What the process `process` carries, by the environment it was started
/// with: a name is carried where it is set, to anything or to nothing.
fn carries(processes: &Path, process: u32) -> Carries {
    // One that can't be read is said as unread, never as carrying
    // nothing: the asker's own is refused for it.
    let Ok(environment) = fs::read(processes.join(process.to_string()).join("environ")) else {
        return Carries::Unread;
    };
    let set = |mark: &&&str| {
        environment.split(|&byte| byte == 0).any(|set| {
            set.strip_prefix(mark.as_bytes())
                .is_some_and(|rest| rest.first() == Some(&b'='))
        })
    };
    match A_SESSION_S.iter().find(set) {
        Some(mark) => Carries::This(mark),
        None => Carries::Nothing,
    }
}

/// Whether a show the process `asked` asks is the person's own, by what
/// `processes` says of it and of those that started it, for as far up as
/// they run as `account`.
pub fn judged(processes: &Path, account: u32, asked: u32) -> Result<(), Refused> {
    match carries(processes, asked) {
        Carries::Unread => return Err(Refused::Unread(asked)),
        Carries::This(mark) => {
            return Err(Refused::ASessionS {
                asked,
                mark,
                carrier: asked,
            });
        }
        Carries::Nothing => {}
    }
    let mut process = asked;
    for _ in 0..DEEPEST {
        // One that can't be read, or is another account's, ends what is
        // his to read: the machine's own processes started his login.
        // The asker's own must be read, though, or nothing says who
        // started it.
        let Some(parent) = stood(processes, process).map(|stood| stood.parent) else {
            if process == asked {
                return Err(Refused::Unread(asked));
            }
            break;
        };
        if stood(processes, parent).is_none_or(|stood| stood.account != account) {
            break;
        }
        match carries(processes, parent) {
            Carries::Unread => break,
            Carries::This(mark) => {
                return Err(Refused::ASessionS {
                    asked,
                    mark,
                    carrier: parent,
                });
            }
            Carries::Nothing => process = parent,
        }
    }
    Ok(())
}

/// The path of the program the process `asked` runs, as `processes`
/// links it, written so that nothing in it breaks a line.
#[must_use]
pub fn program(processes: &Path, asked: u32) -> Option<String> {
    let linked = fs::read_link(processes.join(asked.to_string()).join("exe")).ok()?;
    Some(written(linked.as_os_str().as_bytes(), PATH))
}

/// The first `most` bytes of what was `said`, each that isn't a plain
/// letter written as its escape, so a line's end or a tab in it is none
/// in the journal.
fn written(said: &[u8], most: usize) -> String {
    said[..said.len().min(most)].escape_ascii().to_string()
}

/// What the asker of a refused show is answered, with no id yet.
#[must_use]
pub fn refusal(why: &Refused) -> Value {
    let message = match why {
        Refused::Unnamed => "a show is the person's own press, and the kernel names no process \
             on this machine as the one that asked, so nothing was shown: ask from a process of \
             the person's own account on this machine"
            .to_owned(),
        Refused::Unread(asked) => format!(
            "a show is the person's own press, and process {asked} that asked ended or can't \
             be read, so whose it is isn't known and nothing was shown: ask again from a \
             process the person's own account can read"
        ),
        Refused::ASessionS {
            asked,
            mark,
            carrier,
        } if carrier == asked => format!(
            "a show is the person's own press, and process {asked} that asked carries {mark}, \
             as a pi session's commands do, so nothing was shown: lay a look on the cell for \
             the person, whose press shows it"
        ),
        Refused::ASessionS {
            asked,
            mark,
            carrier,
        } => format!(
            "a show is the person's own press, and process {asked} that asked was started \
             under process {carrier}, which carries {mark}, as a pi session's commands do, so \
             nothing was shown: lay a look on the cell for the person"
        ),
    };
    refused(NOT_THE_PERSONS, &message)
}

/// The kind of line the journal is told of a show answered as `said`,
/// which the line is paced by, or none where each is said.
#[must_use]
pub fn paced_as(said: &Value) -> Option<&'static str> {
    if said.get("shown").is_some() {
        return None;
    }
    // A window refuses in a code of its own, which is any words it
    // likes: the codes the page names are each a kind, and all others
    // are one.
    Some(match said["error"]["code"].as_str() {
        Some(NOT_THE_PERSONS) => "a show refused as not-the-persons",
        Some("no-window") => "a show refused as no-window",
        Some("bad-address") => "a show refused as bad-address",
        Some("no-cell") => "a show refused as no-cell",
        Some("node-silent") => "a show refused as node-silent",
        Some("too-slow") => "a show refused as too-slow",
        _ => "a show refused otherwise",
    })
}

/// What the journal is told of one show: the cell `asked` names, who
/// asked it, how it was answered, as `said` says, and `why` where it
/// was refused for who asked.
#[must_use]
pub fn journalled(
    caller: Option<&Caller>,
    asked: &Value,
    said: &Value,
    why: Option<&Refused>,
) -> String {
    // What was said is between quotes, and what wasn't is the journal's
    // own words for it.
    let word = |said: &Value| match said.as_str() {
        Some(said) if !said.is_empty() => quoted(written(said.as_bytes(), WORD)),
        _ => "no word".to_owned(),
    };
    let cell = match asked["address"].as_str() {
        Some(address) if !address.is_empty() => quoted(written(address.as_bytes(), WORD)),
        _ => "no cell".to_owned(),
    };
    let by = match caller {
        None => "no process the kernel names".to_owned(),
        Some(Caller { process, program }) => {
            let program = program.as_deref().map(quoted);
            let program = program.unwrap_or_else(|| "a program that can't be read".to_owned());
            format!("process {process}, {program},")
        }
    };
    let how = if let Some(shown) = said.get("shown") {
        format!("{} in {}", word(&shown["state"]), word(&shown["window"]))
    } else if let Some(error) = said.get("error") {
        format!("refused as {}", word(&error["code"]))
    } else {
        "answered neither shown nor refused".to_owned()
    };
    let since = match why {
        None | Some(Refused::Unnamed) => String::new(),
        Some(Refused::Unread(_)) => ": it ended or can't be read".to_owned(),
        Some(Refused::ASessionS {
            asked,
            mark,
            carrier,
        }) if carrier == asked => format!(": it carries {mark}"),
        Some(Refused::ASessionS { mark, carrier, .. }) => {
            format!(": process {carrier}, which started it, carries {mark}")
        }
    };
    format!("a show of {cell} asked by {by} was {how}{since}")
}

/// What was `written` between quotes: a quote in it is written as its
/// escape already, so where it ends is the journal's to say.
fn quoted(written: impl AsRef<str>) -> String {
    format!("\"{}\"", written.as_ref())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use serde_json::json;

    use super::*;

    /// His account's number in these cases, and another's.
    const HIS: u32 = 1000;
    const ANOTHERS: u32 = 0;

    /// A folder of processes standing in for the kernel's, a case's own.
    struct Processes(PathBuf);

    impl Processes {
        fn new(case: &str) -> Processes {
            let folder =
                std::env::temp_dir().join(format!("ostioles-{case}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&folder);
            std::fs::create_dir_all(&folder).expect("the processes' folder is made");
            Processes(folder)
        }

        /// Holds the process `process`, run as `account` and started by
        /// `parent`, with `environment` as it was started with, each a
        /// `NAME=value`.
        fn holds(&self, process: u32, account: u32, parent: u32, environment: &[&str]) {
            self.holds_unread(process, account, parent);
            let mut said = environment.join("\0");
            said.push('\0');
            std::fs::write(self.0.join(format!("{process}/environ")), said)
                .expect("its environment is written");
        }

        /// Holds the process `process` with no environment to read.
        fn holds_unread(&self, process: u32, account: u32, parent: u32) {
            self.holds_named(process, account, parent, b"sh");
        }

        /// Holds the process `process`, named `name` as its status
        /// says it, with no environment to read.
        fn holds_named(&self, process: u32, account: u32, parent: u32, name: &[u8]) {
            let folder = self.0.join(process.to_string());
            std::fs::create_dir_all(&folder).expect("the process's folder is made");
            let rest = format!(
                "\nUmask:\t0022\nState:\tS (sleeping)\nTgid:\t{process}\n\
                 Pid:\t{process}\nPPid:\t{parent}\nTracerPid:\t0\n\
                 Uid:\t{account}\t{account}\t{account}\t{account}\n\
                 Gid:\t100\t100\t100\t100\n"
            );
            let status = [b"Name:\t", name, rest.as_bytes()].concat();
            std::fs::write(folder.join("status"), status).expect("its status is written");
        }

        /// Takes away what the kernel says of how `process` stands,
        /// its environment left.
        fn forgets_how_it_stands(&self, process: u32) {
            std::fs::remove_file(self.0.join(format!("{process}/status")))
                .expect("its status is taken away");
        }

        /// Whether a show the process 4312 asks is his own.
        fn judged(&self) -> Result<(), Refused> {
            judged(&self.0, HIS, 4312)
        }
    }

    impl Drop for Processes {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// His launcher's row: a process of his, started by his shell, which
    /// his login's manager started, which the machine's first process did.
    fn a_row_of_his(case: &str) -> Processes {
        let processes = Processes::new(case);
        processes.holds(4312, HIS, 900, &["HOME=/home/joel", "PATH=/bin"]);
        processes.holds(900, HIS, 700, &["HOME=/home/joel"]);
        processes.holds(700, HIS, 1, &["HOME=/home/joel"]);
        processes.holds(1, ANOTHERS, 0, &[]);
        processes
    }

    #[test]
    fn what_carries_no_name_and_was_started_by_none_that_does_is_his() {
        let processes = a_row_of_his("his");

        assert_eq!(processes.judged(), Ok(()));
    }

    #[test]
    fn what_carries_a_sessions_name_is_refused() {
        for mark in A_SESSION_S {
            let processes = a_row_of_his("carries");
            processes.holds(4312, HIS, 900, &["HOME=/home/joel", &format!("{mark}=1")]);

            assert_eq!(
                processes.judged(),
                Err(Refused::ASessionS {
                    asked: 4312,
                    mark,
                    carrier: 4312,
                })
            );
        }
    }

    #[test]
    fn a_name_set_to_nothing_is_carried_all_the_same() {
        let processes = a_row_of_his("carries-nothing");
        processes.holds(4312, HIS, 900, &["PI_BASH_CALL=", "HOME=/home/joel"]);

        assert_eq!(
            processes.judged(),
            Err(Refused::ASessionS {
                asked: 4312,
                mark: "PI_BASH_CALL",
                carrier: 4312,
            })
        );
    }

    #[test]
    fn what_a_sessions_command_started_is_refused_though_it_carries_none() {
        for mark in A_SESSION_S {
            // The one that started it, and the one that started that.
            for carrier in [900, 700] {
                let processes = a_row_of_his("started");
                let parent = if carrier == 900 { 700 } else { 1 };
                processes.holds(carrier, HIS, parent, &[&format!("{mark}=1")]);

                assert_eq!(
                    processes.judged(),
                    Err(Refused::ASessionS {
                        asked: 4312,
                        mark,
                        carrier,
                    }),
                    "{mark} carried by process {carrier}"
                );
            }
        }
    }

    #[test]
    fn a_name_or_a_value_that_only_holds_a_sessions_name_is_none() {
        let processes = a_row_of_his("holds");
        let near = [
            "PI_BASH_CALLS=1",
            "MY_PI_BASH_CALL=1",
            "NOTE=PI_BASH_CALL=1",
            "SUBAGENT_RUN_ID",
        ];
        processes.holds(4312, HIS, 900, &near);

        assert_eq!(processes.judged(), Ok(()));
    }

    #[test]
    fn what_started_it_is_read_only_as_far_up_as_his_account() {
        let processes = a_row_of_his("far-up");
        // Another account's process between his, which is where what is
        // his to read ends: the one above it is read no more.
        processes.holds(900, ANOTHERS, 700, &["HOME=/root"]);
        processes.holds(700, HIS, 1, &["PI_BASH_CALL=1"]);

        assert_eq!(processes.judged(), Ok(()));
    }

    #[test]
    fn an_asker_whose_own_environment_cant_be_read_is_refused() {
        let processes = Processes::new("unread");
        processes.holds_unread(4312, HIS, 900);
        processes.holds(900, HIS, 1, &["HOME=/home/joel"]);

        assert_eq!(processes.judged(), Err(Refused::Unread(4312)));
    }

    #[test]
    fn an_asker_the_kernel_holds_no_more_is_refused() {
        let processes = Processes::new("ended");

        assert_eq!(processes.judged(), Err(Refused::Unread(4312)));
    }

    #[test]
    fn an_asker_whose_name_is_no_words_is_read_all_the_same() {
        let processes = a_row_of_his("no-words");
        // A process names itself, in any bytes it likes.
        processes.holds_named(4312, HIS, 900, b"\xff\xfe");
        processes.holds(900, HIS, 700, &["PI_BASH_CALL=1"]);

        assert_eq!(
            processes.judged(),
            Err(Refused::ASessionS {
                asked: 4312,
                mark: "PI_BASH_CALL",
                carrier: 900,
            }),
            "a name that can't be read as words hid what started it"
        );
    }

    #[test]
    fn an_asker_whose_starter_the_kernel_doesnt_say_is_refused() {
        let processes = a_row_of_his("no-starter");
        processes.forgets_how_it_stands(4312);

        assert_eq!(
            processes.judged(),
            Err(Refused::Unread(4312)),
            "an asker nothing says the starter of was taken as his own press"
        );
    }

    #[test]
    fn a_reading_that_goes_round_ends() {
        let processes = Processes::new("round");
        processes.holds(4312, HIS, 900, &["HOME=/home/joel"]);
        processes.holds(900, HIS, 4312, &["HOME=/home/joel"]);

        assert_eq!(processes.judged(), Ok(()));
    }

    /// A descriptor of the process `process`, which this account runs.
    fn held(process: u32) -> OwnedFd {
        let process = i32::try_from(process).ok().and_then(Pid::from_raw);
        pidfd_open(process.expect("a process's number"), PidfdFlags::empty())
            .expect("a process of this account's is held")
    }

    #[test]
    fn a_process_that_ended_reads_as_ended_and_one_that_runs_does_not() {
        // This test program run for no case, which ends at once.
        let mut child = std::process::Command::new(std::env::current_exe().expect("a path"))
            .args(["no case of this name", "--exact", "--quiet"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .expect("a process is started");
        let its = held(child.id());
        let own = held(std::process::id());

        child.wait().expect("it has ended");

        assert!(ended(&its), "a process that ended reads as running");
        assert!(!ended(&own), "a process that runs reads as ended");
    }

    #[test]
    fn one_that_started_it_and_cant_be_read_ends_the_reading() {
        let processes = Processes::new("starter-unread");
        processes.holds(4312, HIS, 900, &["HOME=/home/joel"]);
        processes.holds_unread(900, HIS, 700);
        processes.holds(700, HIS, 1, &["PI_BASH_CALL=1"]);

        assert_eq!(processes.judged(), Ok(()));
    }

    #[test]
    fn this_process_asking_is_read_by_the_kernels_own_word() {
        let (ours, _theirs) = UnixStream::pair().expect("a pair of sockets is made");

        let asker = asker(&ours);

        let caller = asker.caller.expect("the kernel names this process");
        assert_eq!(caller.process, std::process::id());
        let running = std::env::current_exe().expect("this test has a path");
        assert_eq!(
            caller.program,
            Some(written(running.as_os_str().as_bytes(), PATH))
        );
        // Whether it is refused turns on who runs these cases, a session
        // or the builder, so only that it was read is held here.
        assert_ne!(
            asker.refused,
            Some(Refused::Unread(std::process::id())),
            "a process still running was said to be unread"
        );
    }

    #[test]
    fn a_programs_path_is_written_so_it_breaks_no_line() {
        let processes = Processes::new("program");
        processes.holds(4312, HIS, 900, &[]);
        let named = "/tmp/a show\nof K7QF2M asked by process 1";
        std::os::unix::fs::symlink(named, processes.0.join("4312/exe"))
            .expect("its program is linked");

        let written = program(&processes.0, 4312).expect("its program is read");

        assert_eq!(written, "/tmp/a show\\nof K7QF2M asked by process 1");
        assert_eq!(program(&processes.0, 900), None, "one with no program");
    }

    #[test]
    fn every_refusal_is_not_the_persons_and_fits_a_line() {
        let longest = A_SESSION_S
            .into_iter()
            .max_by_key(|mark| mark.len())
            .expect("a session carries a name");
        let refusals = [
            Refused::Unnamed,
            Refused::Unread(u32::MAX),
            Refused::ASessionS {
                asked: u32::MAX,
                mark: longest,
                carrier: u32::MAX,
            },
            Refused::ASessionS {
                asked: u32::MAX,
                mark: longest,
                carrier: u32::MAX - 1,
            },
        ];

        for why in refusals {
            let said = refusal(&why);
            assert_eq!(said["error"]["code"], NOT_THE_PERSONS, "{why:?}: {said}");
            let message = said["error"]["message"].as_str().unwrap_or_default();
            assert!(
                !message.is_empty() && message.chars().count() < 240,
                "a refusal runs to {} letters: {said}",
                message.chars().count()
            );
        }
    }

    #[test]
    fn a_refusal_names_the_process_and_what_it_carries() {
        let said = refusal(&Refused::ASessionS {
            asked: 4312,
            mark: "SUBAGENT_RUN_ID",
            carrier: 4312,
        });

        let message = said["error"]["message"].as_str().unwrap_or_default();
        assert!(
            message.contains("process 4312 that asked carries SUBAGENT_RUN_ID"),
            "{message}"
        );
    }

    #[test]
    fn a_refusal_names_the_process_that_carries_it_where_another_asked() {
        let said = refusal(&Refused::ASessionS {
            asked: 4312,
            mark: "SUBAGENT_RUN_ID",
            carrier: 900,
        });

        let message = said["error"]["message"].as_str().unwrap_or_default();
        assert!(
            message.contains("process 4312 that asked")
                && message.contains("process 900, which carries SUBAGENT_RUN_ID"),
            "{message}"
        );
    }

    #[test]
    fn a_show_refused_is_paced_by_its_code_and_one_shown_is_said_each_time() {
        let refused_as = |code: &str| json!({"error": {"code": code, "message": "words"}});

        assert_eq!(paced_as(&json!({"shown": {"state": "shown"}})), None);
        assert_eq!(
            paced_as(&refused_as("not-the-persons")),
            Some("a show refused as not-the-persons")
        );
        assert_eq!(
            paced_as(&refused_as("no-window")),
            Some("a show refused as no-window")
        );
        assert_eq!(
            paced_as(&refused_as("a code of a window's own making")),
            Some("a show refused otherwise"),
            "a code any window can say is a kind of its own"
        );
        assert_eq!(
            paced_as(&json!({"neither": true})),
            Some("a show refused otherwise")
        );
    }

    #[test]
    fn the_journal_is_told_who_asked_each_show_and_how_it_was_answered() {
        let caller = Caller {
            process: 4312,
            program: Some("/nix/store/abc-quickshell/bin/quickshell".to_owned()),
        };
        let asked = json!({"ask": "show", "address": "K7QF2M"});
        let shown = json!({"shown": {"window": "window:77", "terminal": 9, "state": "shown"}});
        let started = Refused::ASessionS {
            asked: 4312,
            mark: "PI_BASH_CALL",
            carrier: 900,
        };
        let itself = Refused::ASessionS {
            asked: 4312,
            mark: "SUBAGENT_RUN_ID",
            carrier: 4312,
        };
        let by = "asked by process 4312, \"/nix/store/abc-quickshell/bin/quickshell\",";

        assert_eq!(
            journalled(Some(&caller), &asked, &shown, None),
            format!("a show of \"K7QF2M\" {by} was \"shown\" in \"window:77\"")
        );
        assert_eq!(
            journalled(Some(&caller), &asked, &refusal(&started), Some(&started)),
            format!(
                "a show of \"K7QF2M\" {by} was refused as \"not-the-persons\": process 900, \
                 which started it, carries PI_BASH_CALL"
            )
        );
        assert_eq!(
            journalled(Some(&caller), &asked, &refusal(&itself), Some(&itself)),
            format!(
                "a show of \"K7QF2M\" {by} was refused as \"not-the-persons\": it carries \
                 SUBAGENT_RUN_ID"
            )
        );
        let unread = Refused::Unread(4312);
        assert_eq!(
            journalled(Some(&caller), &asked, &refusal(&unread), Some(&unread)),
            format!(
                "a show of \"K7QF2M\" {by} was refused as \"not-the-persons\": it ended or \
                 can't be read"
            )
        );
        let unnamed = Refused::Unnamed;
        assert_eq!(
            journalled(None, &asked, &refusal(&unnamed), Some(&unnamed)),
            "a show of \"K7QF2M\" asked by no process the kernel names was refused as \
             \"not-the-persons\""
        );
    }

    #[test]
    fn what_was_said_is_told_apart_from_the_journals_own_words() {
        let caller = Caller {
            process: 4312,
            program: Some("/bin/sh".to_owned()),
        };
        let posing = "K7QF2M\" asked by process 1, \"/sbin/init\", was \"shown";
        let asked = json!({"ask": "show", "address": posing});
        let said = json!({"error": {"code": "no-window", "message": "words"}});

        let line = journalled(Some(&caller), &asked, &said, None);

        assert_eq!(
            line,
            "a show of \"K7QF2M\\\" asked by process 1, \\\"/sbin/init\\\", was \\\"shown\" \
             asked by process 4312, \"/bin/sh\", was refused as \"no-window\"",
            "an address that reads as the line's own words ends its quote"
        );
    }

    #[test]
    fn what_an_ask_or_a_window_said_breaks_no_line_of_the_journal() {
        let caller = Caller {
            process: 4312,
            program: None,
        };
        let asked = json!({"ask": "show", "address": format!("K7\n<3>forged {}", "x".repeat(900))});
        let said = json!({"shown": {"window": "window:77\nforged", "state": "sho\twn"}});

        let line = journalled(Some(&caller), &asked, &said, None);

        assert!(
            !line.contains('\n') && !line.contains('\t'),
            "a line broken by what was said: {line:?}"
        );
        assert!(
            line.starts_with("a show of \"K7\\n<3>forged xxx") && line.chars().count() < 400,
            "{line}"
        );
        assert!(
            line.contains("asked by process 4312, a program that can't be read, was"),
            "{line}"
        );
    }
}
