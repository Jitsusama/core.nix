//! What the tests of a command that says one line to this machine's
//! node share: the folder the node keeps its socket in, a stand-in
//! for the node that answers each line it is asked, and the command
//! run within a bound, with what it printed.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use crate::process::made;

/// How long the stand-in node has to be made and to hear a line,
/// and the command to end.
pub const PATIENCE: Duration = Duration::from_secs(30);

/// The folder under `home` this machine's node keeps its socket in,
/// made as the node makes it.
pub fn runtime(home: &Path) -> PathBuf {
    let runtime = home.join("r").join("mycelium");
    let mut its_own = std::fs::DirBuilder::new();
    its_own.recursive(true).mode(0o700);
    its_own.create(&runtime).expect("its runtime folder");
    runtime
}

/// A stand-in for this machine's node under `home`, answering each
/// line it is asked by what `answers` makes of it, and each line it
/// was asked, in order.
pub fn node_answering(home: &Path, answers: fn(&str) -> String) -> mpsc::Receiver<String> {
    let socket = runtime(home).join("work.sock");
    let node = UnixListener::bind(&socket).expect("a node's socket");
    let (heard, asked) = mpsc::channel();
    std::thread::spawn(move || {
        for mut stream in node.incoming().flatten() {
            let mut line = String::new();
            let read = BufReader::new(&stream).read_line(&mut line);
            let answer = format!("{}\n", answers(&line));
            let told = read.is_ok() && heard.send(line).is_ok();
            if !told || stream.write_all(answer.as_bytes()).is_err() {
                return;
            }
        }
    });
    made(&home.join("r"), &socket, PATIENCE);
    asked
}

/// What `command` printed, what it said on its error output, and the
/// code it ended with; `named` is what it is called where it runs
/// past its bound.
pub fn ended(mut command: Command, named: &str) -> (String, String, Option<i32>) {
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut running = command.spawn().expect("the command runs");
    let deadline = Instant::now() + PATIENCE;
    while running.try_wait().expect("it is looked at").is_none() {
        if Instant::now() >= deadline {
            running.kill().expect("it is ended");
            panic!("`{named}` bounds itself, and ran past {PATIENCE:?}");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let ended = running.wait_with_output().expect("what it said is read");
    let printed = String::from_utf8_lossy(&ended.stdout).into_owned();
    let failed = String::from_utf8_lossy(&ended.stderr).into_owned();
    (printed, failed, ended.status.code())
}
