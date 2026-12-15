//! A node slow to say a session, for the door's tests: it stands
//! between a portal and the node standing in, hands each line on
//! either way, counts each get it is asked and keeps it from the
//! node until the test gives them.

use std::io::{BufRead, BufReader, Write};
use std::net::Shutdown;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

use serde_json::Value;

use crate::support::Folder;

/// The gets asked: how many, and whether they are kept still, which
/// whoever waits on one is told the end of.
struct Gets {
    asked: AtomicUsize,
    kept: Mutex<bool>,
    given: Condvar,
}

pub struct Kept {
    pub socket: PathBuf,
    gets: Arc<Gets>,
    _folder: Folder,
}

impl Kept {
    /// Stands before the node at `node`, keeping each get it is
    /// asked until [`Self::gives`].
    pub fn before(node: &Path) -> Self {
        let folder = Folder::new();
        let socket = folder.0.join("node.sock");
        let listener = UnixListener::bind(&socket).expect("a socket to stand before a node on");
        let gets = Arc::new(Gets {
            asked: AtomicUsize::new(0),
            kept: Mutex::new(true),
            given: Condvar::new(),
        });
        let (node, counted) = (node.to_owned(), Arc::clone(&gets));
        thread::spawn(move || {
            for asker in listener.incoming().map_while(Result::ok) {
                let node = UnixStream::connect(&node).expect("the node stood before");
                let gets = Arc::clone(&counted);
                thread::spawn(move || passes(asker, node, &gets));
            }
        });
        Self {
            socket,
            gets,
            _folder: folder,
        }
    }

    /// How many gets it has been asked, handed on or kept.
    pub fn gets(&self) -> usize {
        self.gets.asked.load(Ordering::SeqCst)
    }

    /// Hands on the gets it kept, and each asked from here.
    pub fn gives(&self) {
        *self.gets.kept.lock().expect("whether gets are kept") = false;
        self.gets.given.notify_all();
    }
}

/// Hands each line of `asker` to `node`, a get only once the test
/// gives them, and all the node says back, until either hangs up.
fn passes(asker: UnixStream, mut node: UnixStream, gets: &Gets) {
    let mut back = asker.try_clone().expect("its other end");
    let mut answers = node.try_clone().expect("its other end");
    thread::spawn(move || {
        // A side that has gone ends the passing, which is no fault.
        let _ = std::io::copy(&mut answers, &mut back);
        let _ = back.shutdown(Shutdown::Both);
    });
    for line in BufReader::new(asker).lines().map_while(Result::ok) {
        let asked = serde_json::from_str::<Value>(&line);
        if asked.is_ok_and(|asked| asked["ask"] == "get") {
            gets.asked.fetch_add(1, Ordering::SeqCst);
            let kept = gets.kept.lock().expect("whether gets are kept");
            drop(gets.given.wait_while(kept, |kept| *kept));
        }
        if writeln!(node, "{line}").is_err() {
            break;
        }
    }
    let _ = node.shutdown(Shutdown::Both);
}
