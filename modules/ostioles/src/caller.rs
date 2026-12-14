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
//! those carries a name, where the asker's own environment can't be read,
//! and where the kernel names no process at all.
//!
//! This is a line of manners and no boundary: his launcher and his own
//! shell carry none of the names and pass, and a process that left its
//! starter behind before it asked passes too. It keeps a session's
//! command from moving his windows by habit or mistake, and the journal
//! says who asked each show, by the kernel's word, for whoever reads
//! back how a window came to move.
//!
//! The process is held by a descriptor of its own while it's read, and
//! must still be running after, so what was read was that process's and
//! not a later one's given its number. The number itself is the one the
//! kernel took as the connection was made (`SO_PEERCRED`), which every
//! kernel the machines and the builders run gives; a process that ended
//! and whose number was given out again before the daemon looked would
//! be read in its place, which a line of manners can bear.

use std::os::unix::net::UnixStream;
use std::path::Path;

use serde_json::Value;

/// What a command a pi session ran carries in its environment, as does
/// everything that command starts: the harness sets the first for each
/// command of a session's own and the others for all a subagent runs.
pub const A_SESSION_S: [&str; 3] = ["PI_BASH_CALL", "SUBAGENT_SUPERVISOR", "SUBAGENT_RUN_ID"];

/// The code a show is refused by where what asked is not known to be the
/// person's own press.
pub const NOT_THE_PERSONS: &str = "not-the-persons";

/// Where the kernel says what each process is.
pub const PROCESSES: &str = "/proc";

/// Why a show is refused for who asked it.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    /// The kernel names no process at the other end.
    Unnamed,
    /// The process that asked ended, or its environment can't be read.
    Unread(u32),
    /// The process that asked, or one that started it, carries this name.
    ASessionS { asked: u32, mark: &'static str },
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
pub fn asker(_stream: &UnixStream) -> Asker {
    Asker {
        caller: None,
        refused: None,
    }
}

/// The process at the other end of `stream`, as the kernel took it when
/// the connection was made, or none where it names none this daemon can
/// see.
#[must_use]
pub fn named(_stream: &UnixStream) -> Option<u32> {
    None
}

/// Whether a show the process `asked` asks is the person's own, by what
/// `processes` says of it and of those that started it, for as far up as
/// they run as `account`.
pub fn judged(_processes: &Path, _account: u32, _asked: u32) -> Result<(), Refused> {
    Ok(())
}

/// The path of the program the process `asked` runs, as `processes`
/// links it, written so that nothing in it breaks a line.
#[must_use]
pub fn program(_processes: &Path, _asked: u32) -> Option<String> {
    None
}

/// What the asker of a refused show is answered, with no id yet.
#[must_use]
pub fn refusal(_why: &Refused) -> Value {
    Value::Null
}

/// What the journal is told of one show: the cell `asked` names, who
/// asked it, and how it was answered, as `said` says.
#[must_use]
pub fn journalled(_caller: Option<&Caller>, _asked: &Value, _said: &Value) -> String {
    String::new()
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
            let folder = self.0.join(process.to_string());
            std::fs::create_dir_all(&folder).expect("the process's folder is made");
            let status = format!(
                "Name:\tsh\nUmask:\t0022\nState:\tS (sleeping)\nTgid:\t{process}\n\
                 Pid:\t{process}\nPPid:\t{parent}\nTracerPid:\t0\n\
                 Uid:\t{account}\t{account}\t{account}\t{account}\n\
                 Gid:\t100\t100\t100\t100\n"
            );
            std::fs::write(folder.join("status"), status).expect("its status is written");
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
                Err(Refused::ASessionS { asked: 4312, mark })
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
                mark: "PI_BASH_CALL"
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
                    Err(Refused::ASessionS { asked: 4312, mark }),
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
    fn one_that_started_it_and_cant_be_read_ends_the_reading() {
        let processes = Processes::new("starter-unread");
        processes.holds(4312, HIS, 900, &["HOME=/home/joel"]);
        processes.holds_unread(900, HIS, 700);
        processes.holds(700, HIS, 1, &["PI_BASH_CALL=1"]);

        assert_eq!(processes.judged(), Ok(()));
    }

    #[test]
    fn the_kernel_names_the_process_at_the_other_end() {
        let (ours, _theirs) = UnixStream::pair().expect("a pair of sockets is made");

        assert_eq!(named(&ours), Some(std::process::id()));
    }

    #[test]
    fn this_process_asking_is_read_by_the_kernels_own_word() {
        let (ours, _theirs) = UnixStream::pair().expect("a pair of sockets is made");

        let asker = asker(&ours);

        let caller = asker.caller.expect("the kernel names this process");
        assert_eq!(caller.process, std::process::id());
        let running = std::env::current_exe().expect("this test has a path");
        assert_eq!(
            caller.program.as_deref(),
            Some(running.to_string_lossy().as_ref())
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
        });

        let message = said["error"]["message"].as_str().unwrap_or_default();
        assert!(
            message.contains("process 4312") && message.contains("SUBAGENT_RUN_ID"),
            "{message}"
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
        let refused = refusal(&Refused::ASessionS {
            asked: 4312,
            mark: "PI_BASH_CALL",
        });

        assert_eq!(
            journalled(Some(&caller), &asked, &shown),
            "a show of K7QF2M asked by process 4312, \
             /nix/store/abc-quickshell/bin/quickshell, was shown in window:77"
        );
        assert_eq!(
            journalled(Some(&caller), &asked, &refused),
            "a show of K7QF2M asked by process 4312, \
             /nix/store/abc-quickshell/bin/quickshell, was refused as not-the-persons"
        );
        assert_eq!(
            journalled(None, &asked, &refusal(&Refused::Unnamed)),
            "a show of K7QF2M asked by no process the kernel names was refused as \
             not-the-persons"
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

        let line = journalled(Some(&caller), &asked, &said);

        assert!(
            !line.contains('\n') && !line.contains('\t'),
            "a line broken by what was said: {line:?}"
        );
        assert!(
            line.starts_with("a show of K7\\n<3>forged xxx") && line.chars().count() < 400,
            "{line}"
        );
        assert!(
            line.contains("asked by process 4312, a program that can't be read, was"),
            "{line}"
        );
    }
}
