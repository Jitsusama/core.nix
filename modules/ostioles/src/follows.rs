//! One window's own socket followed: a watch of its `window` record, held
//! open on a thread of its own for as long as the window lives, each
//! answer handed to the daemon's loop as it comes.
//!
//! A socket is on the disk a moment before its window answers on it, and
//! a window that starts again answers a moment after it hung up, so a
//! watch that can't be opened, or ends, is opened again: a few times at
//! once, each wait twice the last, then every two seconds, and no more
//! once half a minute has gone with no answer. It is given up at once
//! where the socket has gone, which is a window that ended, or where no
//! process of its name is left, which is one that was killed and left its
//! socket behind. Nothing is tried on a clock while a window answers.

use std::path::{Path, PathBuf};

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::thread;
use std::time::{Duration, Instant};

use daemon_serve::watch::Watch;

use crate::Heard;
use crate::interface::WINDOW;

/// The first wait before a watch is opened again, doubled at each try.
const FIRST: Duration = Duration::from_millis(10);

/// The longest wait between two tries.
const LONGEST: Duration = Duration::from_secs(2);

/// How long a window is tried with no answer before it's given up.
const PATIENCE: Duration = Duration::from_secs(30);

/// How long a watch stood before its end is taken as a window that was
/// answering, and tried afresh, rather than one hanging up on each watch.
const STOOD: Duration = Duration::from_secs(2);

/// Where the kernel keeps a folder for each process that lives, by its
/// number.
const PROCESSES: &str = "/proc";

/// One window to follow.
#[derive(Debug)]
pub struct Window {
    /// Its socket, named for its process.
    pub socket: PathBuf,
    pub process: u32,
    /// Which following of it this is, said with all it hears.
    pub turn: u64,
    /// Set once its socket went, so nothing more is tried.
    pub stop: Arc<AtomicBool>,
}

/// Follows `window` on a thread of its own, handing each answer of its
/// watch, and each end of it, to `to`, until the window is gone, given up
/// or the loop it hands to has ended.
pub fn follow(window: Window, to: Sender<Heard>) {
    thread::spawn(move || followed(&window, &to));
}

/// Follows `window` until it's gone or given up.
fn followed(window: &Window, to: &Sender<Heard>) {
    let (process, turn) = (window.process, window.turn);
    let mut wait = FIRST;
    let mut silent_since = Instant::now();
    loop {
        let opened = Instant::now();
        if let Ok(mut watch) = Watch::open(&window.socket, WINDOW) {
            while let Ok(answer) = watch.answer() {
                let said = Heard::Said {
                    process,
                    turn,
                    answer,
                };
                if to.send(said).is_err() {
                    return;
                }
                silent_since = Instant::now();
            }
        }
        if to.send(Heard::Ended { process, turn }).is_err() {
            return;
        }
        let lives = Path::new(PROCESSES).join(process.to_string()).exists();
        if window.stop.load(Ordering::Relaxed) || !window.socket.exists() || !lives {
            return;
        }
        if silent_since.elapsed() >= PATIENCE {
            eprintln!(
                "<4>ostioles: the window of process {process} left its socket and hasn't \
                 answered on it for {} s, so it's followed no longer",
                PATIENCE.as_secs()
            );
            return;
        }
        if opened.elapsed() >= STOOD {
            wait = FIRST;
        }
        thread::sleep(wait);
        wait = (wait * 2).min(LONGEST);
    }
}
