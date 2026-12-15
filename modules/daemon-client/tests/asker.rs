//! An asker standing in, as the cases that use one count on it: it asks
//! what its case hands it and says the answer back, from a process that
//! is what the case said it is. His own press carries none of a
//! session's names and was left by what started it; a session's command
//! carries the name; what such a command started carries none while the
//! one that started it carries it and stays. Read from the kernel's
//! account of each process, as what answers a show reads it.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};

use daemon_client::asker::{self, A_SESSION_S, Asker, Whose};
use serde_json::{Value, json};

/// The asker standing in, run only as a case starts it: as a case of
/// its own it does nothing.
#[test]
#[ignore = "an asker standing in, run only as a case starts it"]
fn an_asker_standing_in() {
    asker::stands_in();
}

/// A folder of a case's own, with a socket in it that answers each ask
/// with what it heard, under the ask's id.
struct Asked {
    folder: PathBuf,
    socket: PathBuf,
}

impl Asked {
    fn new(case: &str) -> Asked {
        let named = format!("daemon-client-asker-{case}-{}", std::process::id());
        let folder = std::env::temp_dir().join(named);
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("the folder is made");
        let socket = folder.join("asked.sock");
        let listener = UnixListener::bind(&socket).expect("the socket is bound");
        // Left running to the test program's end: it holds nothing.
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let mut says = stream.try_clone().expect("the socket is cloned");
                for line in BufReader::new(stream).lines().map_while(Result::ok) {
                    let heard: Value = serde_json::from_str(&line).expect("an ask is JSON");
                    let said = json!({"id": heard["id"], "heard": heard});
                    writeln!(says, "{said}").expect("the answer is sent");
                }
            }
        });
        Asked { folder, socket }
    }

    /// An asker of this socket, which is `whose`.
    fn by(&self, whose: &Whose) -> Asker {
        Asker::started(&self.socket, &self.folder, whose)
    }

    /// Each process that was started to ask this socket and still runs,
    /// by its number: the process that started it, and which of a
    /// session's names its environment sets. One is known by the
    /// folder its environment names, which no other process is told.
    /// The rest of what it carries is kept nowhere: an asker is this
    /// program run again, so it carries what whoever runs these cases
    /// does, and a case that fails would print that whole.
    fn askers(&self) -> Vec<(u32, u32, Vec<&'static str>)> {
        let folder = self.folder.display().to_string();
        let processes = std::fs::read_dir("/proc").expect("the kernel lists its processes");
        let numbered = processes.flatten().filter_map(|entry| {
            let process: u32 = entry.file_name().to_str()?.parse().ok()?;
            let environment = read(&entry.path().join("environ"))?;
            let status = std::fs::read_to_string(entry.path().join("status")).ok()?;
            let started_by = status.lines().find_map(|line| line.strip_prefix("PPid:"))?;
            let started_by = started_by.trim().parse().ok()?;
            environment
                .contains(&folder)
                .then(|| (process, started_by, marks(&environment)))
        });
        numbered.collect()
    }
}

impl Drop for Asked {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// What the file `environ` of a process holds, as the kernel gives
/// it, each name and its value ended by a NUL, or none where the
/// kernel won't give it.
fn read(environ: &Path) -> Option<String> {
    let environment = std::fs::read(environ).ok()?;
    Some(String::from_utf8_lossy(&environment).into_owned())
}

/// Each of a session's names that `environment` sets, read as what
/// answers a show reads it: by its entries, each ended by a NUL,
/// so a value that holds a line break is no name of its own.
fn marks(environment: &str) -> Vec<&'static str> {
    let sets = |mark: &&str| {
        let set = format!("{mark}=");
        environment.split('\0').any(|entry| entry.starts_with(&set))
    };
    A_SESSION_S.into_iter().filter(sets).collect()
}

/// Whether `carried`, the names a process sets, holds `mark`.
fn carries(carried: &[&str], mark: &str) -> bool {
    carried.contains(&mark)
}

/// Whether the process `process` is one the kernel still holds.
fn runs(process: u32) -> bool {
    Path::new(&format!("/proc/{process}")).exists()
}

#[test]
fn a_session_s_names_are_read_by_entries_and_never_out_of_a_value() {
    let set = "HOME=/home/joel\0SUBAGENT_RUN_ID=7\0PI_BASH_CALL=1\0";
    let read = marks(set);
    assert_eq!(
        read,
        ["PI_BASH_CALL", "SUBAGENT_RUN_ID"],
        "what {set:?} sets"
    );
    // A value that holds a line break sets no name of its own, and
    // a name that only ends as one of theirs is none of them.
    let within = "NOTE=first\nPI_BASH_CALL=1\0MY_PI_BASH_CALL=1\0";
    let read = marks(within);
    assert!(read.is_empty(), "{within:?} was read as setting {read:?}");
}

#[test]
fn an_asker_asks_what_its_case_hands_it_and_says_the_answer_back() {
    let socket = Asked::new("says");
    let mut asker = socket.by(&Whose::His);
    for id in [1, 2] {
        let ask = json!({"id": id, "ask": "show", "address": "GATE01"});
        assert_eq!(
            asker.asks(&ask),
            json!({"id": id, "heard": ask}),
            "ask {id} wasn't asked, or its answer wasn't said back"
        );
    }
}

#[test]
fn his_own_press_carries_no_name_of_a_sessions_and_was_left_by_what_started_it() {
    let socket = Asked::new("his");
    let asker = socket.by(&Whose::His);
    let askers = socket.askers();
    // What started it has ended, so the asker is all that is left.
    assert_eq!(askers.len(), 1, "who was started to ask: {askers:?}");
    let (process, started_by, carried) = &askers[0];
    assert_ne!(
        *process,
        asker.started_as(),
        "the asker is the process the case started, which carries what the case does"
    );
    assert_ne!(
        *started_by,
        asker.started_as(),
        "the asker asks while the process that started it is still its starter"
    );
    for mark in A_SESSION_S {
        assert!(
            !carries(carried, mark),
            "his own press carries {mark}: it sets {carried:?}"
        );
    }
    // What reads who asked reads the process the asker was left to
    // as well, where that is his account's: a host that leaves it
    // to one carrying a session's name, as a fence whose first
    // process a session started would, can stand in for no press
    // of his, and says so here rather than as a show refused in
    // another crate's case. It reads that one process and none
    // above it, where the reading itself goes on up: a host whose
    // mark sits higher still is told only by the case it refuses.
    let left_to = read(Path::new(&format!("/proc/{started_by}/environ")));
    let left_to = marks(&left_to.unwrap_or_default());
    for mark in A_SESSION_S {
        assert!(
            !carries(&left_to, mark),
            "process {started_by}, which this host leaves an asker to, carries {mark}"
        );
    }
}

#[test]
fn a_sessions_command_carries_the_name_itself() {
    let socket = Asked::new("session");
    for mark in A_SESSION_S {
        let asker = socket.by(&Whose::ASessionS(mark));
        let askers = socket.askers();
        assert_eq!(askers.len(), 1, "who was started to ask: {askers:?}");
        let (process, _, carried) = &askers[0];
        assert_eq!(
            *process,
            asker.started_as(),
            "the asker isn't the process the case started"
        );
        assert!(
            carries(carried, mark),
            "a session's command carries no {mark}: it sets {carried:?}"
        );
        // And no other of a session's names, which the program that
        // runs these cases carries where a session runs them.
        for other in A_SESSION_S.into_iter().filter(|other| *other != mark) {
            assert!(
                !carries(carried, other),
                "a session's command told to carry {mark} carries {other} too"
            );
        }
    }
}

#[test]
fn what_a_sessions_command_started_carries_none_while_its_starter_carries_it_and_stays() {
    let socket = Asked::new("started");
    let mark = "SUBAGENT_RUN_ID";
    let asker = socket.by(&Whose::StartedByASessionS(mark));
    let askers = socket.askers();
    let starter = askers
        .iter()
        .find(|(process, ..)| *process == asker.started_as());
    let (_, _, carried) = starter.expect("the process that started the asker stays");
    assert!(carries(carried, mark), "its starter carries no {mark}");
    let children: Vec<_> = askers
        .iter()
        .filter(|(_, started_by, _)| *started_by == asker.started_as())
        .collect();
    assert_eq!(children.len(), 1, "what the starter started: {askers:?}");
    for mark in A_SESSION_S {
        assert!(
            !carries(&children[0].2, mark),
            "what a session's command started carries {mark}"
        );
    }
}

/// Of an asker the case started itself. One his press stands in for
/// was left by what the case started, so the case can wait on none
/// of it: hung up on, it ends by itself a moment after.
#[test]
fn an_asker_the_case_started_has_ended_once_dropped() {
    let socket = Asked::new("dropped");
    let asker = socket.by(&Whose::ASessionS("PI_BASH_CALL"));
    let process = asker.started_as();
    assert!(runs(process), "the asker never ran");

    drop(asker);

    assert!(!runs(process), "the asker outlived the case that held it");
}
