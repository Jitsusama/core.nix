//! What the tests that ask one line of a worker socket share: a
//! stand-in for the socket a worker machine's node names to a
//! process, which answers each connection and keeps what it was asked.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// A worker socket in `dir` whose node answers every connection's
/// first line `answer`, with each line as it was asked.
pub fn worker(dir: &Path, answer: impl Into<String>) -> (PathBuf, Arc<Mutex<Vec<String>>>) {
    let answer = answer.into();
    let path = dir.join("worker.sock");
    let listener = UnixListener::bind(&path).expect("a worker socket");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let heard = Arc::clone(&asked);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut line = String::new();
            let read = BufReader::new(&stream).read_line(&mut line);
            if read.is_ok_and(|read| read > 0) {
                heard.lock().expect("heard").push(line.trim().to_owned());
                let _ = stream.write_all(format!("{answer}\n").as_bytes());
            }
        }
    });
    (path, asked)
}
