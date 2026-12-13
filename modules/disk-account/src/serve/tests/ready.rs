//! The one line it says as it starts, and when.

use super::*;

/// A log that asks the daemon's socket for its list as its first words
/// are written, and keeps how many records answered beside the words.
struct Asking<'a> {
    socket: &'a Path,
    answered: Option<usize>,
    said: Vec<u8>,
}

impl io::Write for Asking<'_> {
    fn write(&mut self, words: &[u8]) -> io::Result<usize> {
        if self.answered.is_none() {
            let answer = Client::connect(self.socket).ask(&json!({"id": 1, "ask": "list"}));
            self.answered = answer["records"].as_array().map(Vec::len);
        }
        self.said.extend_from_slice(words);
        Ok(words.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

// Health times a restart to the line a daemon says once it's ready
// (`ready`, then `in N ms`), and one that says none only to its start:
// fifteen restarts in a day of switches were so timed. The line is its
// only one, says how long the start took, and comes once an ask is
// answered, with no disk read whole for it.
#[test]
fn it_says_it_is_ready_once_its_socket_answers_and_nothing_where_it_cant_listen() {
    let daemon = Served::disks(&[]);
    let ready = "disk-account: ready in 1037 ms\n";
    assert_eq!(daemon.said, ready, "its one line as it started");
    assert_eq!(daemon.reads(), 0, "it read a disk whole before an ask");
    // A second one, whose log asks its socket as the line is written.
    let serves = || {
        let disks = vec![daemon.root.path().to_owned()];
        let set = Set::of_a_disk();
        locked(&set).mounts.clone_from(&disks);
        let (shared, ..) = serving(daemon.env.clone(), disks, reads(&set));
        shared
    };
    let socket = daemon.root.path().join("daemons/another.sock");
    let mut log = Asking {
        socket: &socket,
        answered: None,
        said: Vec::new(),
    };
    // Its clock asks the socket too: the time is taken once asks are
    // accepted, and not before.
    let took = || {
        Client::connect(&socket).ask(&json!({"id": 2, "ask": "health"}));
        TOOK
    };
    let started = listening(serves(), &socket, took, &mut log);
    assert_eq!(started, Ok(()), "a socket that can be bound starts");
    let said = String::from_utf8_lossy(&log.said).into_owned();
    assert_eq!(
        (said.as_str(), log.answered),
        (ready, Some(1)),
        "the socket answered as the line was written"
    );
    // A socket under a file can't be listened on: no line says ready.
    let under_a_file = daemon.root.path().join("config.json/disk-account.sock");
    std::fs::write(daemon.root.path().join("config.json"), "{}").expect("a file is written");
    let mut said = Vec::new();
    let failure = listening(serves(), &under_a_file, || TOOK, &mut said).err();
    assert_eq!(
        failure.map(|failure| failure.exit),
        Some(Exit::Failed),
        "a socket that can't be listened on fails the start"
    );
    assert_eq!(String::from_utf8_lossy(&said), "", "it said ready unserved");
}
