//! A turn here given back once its run has evaluated, rather than when
//! the run ends.
//!
//! A turn here bounds memory. A gate's evaluations of its tree and its
//! base run outside the store's daemon, under no bound of its slice, and
//! held 25 to 68 GiB at their most on 16 December, so four at once are
//! what a machine of 377 GiB that sessions share can bear. What a gate
//! builds after is the daemon's work, bounded there, and the machine's
//! door bounds the cores. Held for the whole run, a turn kept a fifth
//! gate off a machine that was a fifth busy: of the time 183 gates on
//! one machine held their turns, 41% came after their last evaluation.
//! Not bounded once the turn is back: a check whose derivation the store
//! no longer holds is built from the flake, by an evaluator of the checks
//! it names alone, 1.4 to 4 GiB through a VM test.
//!
//! The run is told where to say it has evaluated, as [`NAMED`]: a pipe
//! in the run's own folder, which changed-checks writes a letter to. This
//! process holds the pipe open both ways, so a writer never waits for a
//! reader and the reading never ends by itself; it ends when the run
//! does ([`Back`] dropped), which writes a letter of its own. Only the
//! one letter gives the turn back early: any other is read past, and a
//! pipe that can't be read holds the turn to the run's end, as a
//! changed-checks that knows nothing of the pipe does by saying nothing.
//! The variable reaches whatever the run starts, and only a
//! changed-checks reads it. Opening a pipe both ways is Linux's and the
//! Mac's to allow, which POSIX leaves unsaid: where it is refused the
//! turn is held to the run's end, which is said.

use std::ffi::CString;
use std::fs;
use std::io::{self, Read, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// The variable naming the pipe a run here says it has evaluated on.
pub const NAMED: &str = "CHANGED_CHECKS_EVALUATED";

/// The pipe's name in the run's own folder.
const PIPE: &str = "evaluated";

/// The letter changed-checks writes once it has evaluated.
const EVALUATED: u8 = b'e';

/// The letter this writes once the run is done, which ends the watch.
const DONE: u8 = b'd';

/// A turn's files, which whoever empties them first gives back.
type Turn = Arc<Mutex<Vec<fs::File>>>;

/// A run's turn here, given back when the run says it has evaluated, or
/// when this is dropped, whichever is first.
pub struct Back {
    turn: Turn,
    watched: Option<Watched>,
}

/// The pipe a run says it has evaluated on, held open both ways, the
/// end this tells the watch the run is done on, and the thread reading.
struct Watched {
    pipe: PathBuf,
    _both: fs::File,
    done: fs::File,
    watch: JoinHandle<()>,
}

impl Back {
    /// `turn`, watched for the run's word on a pipe made in `folder`,
    /// the run's own. With no turn had there is nothing to give back and
    /// no pipe; where the pipe can't be made or nothing can be started
    /// to read it, the turn is held until this is dropped, which is
    /// said.
    pub fn watched(folder: &Path, turn: Vec<fs::File>) -> Self {
        let none = turn.is_empty();
        let turn = Arc::new(Mutex::new(turn));
        if none {
            return Self {
                turn,
                watched: None,
            };
        }
        let pipe = folder.join(PIPE);
        let watched = piped(&pipe)
            .and_then(|(both, done, reading)| {
                let held = Arc::clone(&turn);
                let watch = thread::Builder::new()
                    .name("turn-back".to_owned())
                    .spawn(move || watch(reading, &held))?;
                Ok(Watched {
                    pipe: pipe.clone(),
                    _both: both,
                    done,
                    watch,
                })
            })
            .map_err(|error| {
                eprintln!(
                    "nix-offload: couldn't watch the pipe this run says it has evaluated \
                     on, {}, so its turn is held until it ends: {error}",
                    pipe.display()
                );
                let _ = fs::remove_file(&pipe);
            })
            .ok();
        Self { turn, watched }
    }

    /// The pipe the run is to say it has evaluated on, for [`NAMED`], or
    /// none where nothing watches one.
    pub fn named(&self) -> Option<&Path> {
        self.watched.as_ref().map(|watched| watched.pipe.as_path())
    }
}

/// Reads `reading` a letter at a time until the run says it has
/// evaluated, when `turn` is given back, or its holder says the run is
/// done. A pipe that can't be read gives nothing back.
fn watch(mut reading: fs::File, turn: &Mutex<Vec<fs::File>>) {
    let mut letter = [0_u8; 1];
    while reading.read_exact(&mut letter).is_ok() {
        match letter[0] {
            EVALUATED => {
                given(turn);
                eprintln!(
                    "nix-offload: this run has evaluated, so its changed-checks turn here \
                     is given back while it builds"
                );
                return;
            }
            DONE => {
                eprintln!(
                    "nix-offload: this run never said it had evaluated, so it held its \
                     changed-checks turn here until it ended"
                );
                return;
            }
            _ => {}
        }
    }
}

/// Gives `turn` back, whoever held it last.
fn given(turn: &Mutex<Vec<fs::File>>) {
    match turn.lock() {
        Ok(mut held) => held.clear(),
        Err(poisoned) => poisoned.into_inner().clear(),
    }
}

impl Drop for Back {
    /// Gives the turn back, then ends the watch and waits for it. The
    /// watch is told on an end of the pipe that never waits: a run may
    /// have filled the pipe once the watch had its letter and went, and
    /// a letter written to wait for room there would never be written.
    fn drop(&mut self) {
        given(&self.turn);
        let Some(mut watched) = self.watched.take() else {
            return;
        };
        loop {
            if watched.watch.is_finished() {
                break;
            }
            match watched.done.write(&[DONE]) {
                Ok(_) => break,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    // Polls: the pipe is full of what the run wrote, which
                    // the watch is still reading past.
                    thread::sleep(Duration::from_millis(1));
                }
                Err(_) => {
                    // A watch that can't be told ends with this process.
                    let _ = fs::remove_file(&watched.pipe);
                    return;
                }
            }
        }
        let _ = watched.watch.join();
        let _ = fs::remove_file(&watched.pipe);
    }
}

/// A pipe made at `pipe`, for this account alone: opened both ways, so
/// it has a reader and a writer for as long as this holds it; again for
/// writing without waiting; and again for reading.
fn piped(pipe: &Path) -> io::Result<(fs::File, fs::File, fs::File)> {
    let named = CString::new(pipe.as_os_str().as_bytes())?;
    // SAFETY: `named` is a string with its end, which is all mkfifo reads.
    if unsafe { libc::mkfifo(named.as_ptr(), 0o600) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let opened = || {
        let both = fs::OpenOptions::new().read(true).write(true).open(pipe)?;
        let done = fs::OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(pipe)?;
        let reading = fs::File::open(pipe)?;
        Ok((both, done, reading))
    };
    opened().inspect_err(|_| {
        let _ = fs::remove_file(pipe);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::soon;
    use crate::there::taken_elsewhere;

    /// Whether the turn `asked` reads is given back, or is soon.
    fn given_back(asked: &fs::File) -> bool {
        soon(|| !taken_elsewhere(asked))
    }

    /// Whether the turn `asked` reads stays held through a fifth of a
    /// second, asked every few milliseconds: a watch that let it go at
    /// once would have by then, and nothing says a watch never will.
    fn stays_held(asked: &fs::File) -> bool {
        for _ in 0..40 {
            if !taken_elsewhere(asked) {
                return false;
            }
            // Polls: a turn that is never given back has no event.
            thread::sleep(Duration::from_millis(5));
        }
        true
    }

    /// A turn held in `folder`, and the file a case asks whether it is
    /// still held by.
    fn turn(folder: &Path) -> (Vec<fs::File>, fs::File) {
        let at = folder.join("turn");
        let held = fs::File::create(&at).unwrap();
        held.try_lock().expect("a turn nobody holds yet");
        (vec![held], fs::File::open(&at).unwrap())
    }

    /// Writes `letters` to the pipe `back` names, as a run does.
    fn says(back: &Back, letters: &[u8]) {
        let pipe = back.named().expect("a pipe to say it on");
        let mut pipe = fs::OpenOptions::new().write(true).open(pipe).unwrap();
        pipe.write_all(letters).unwrap();
    }

    #[test]
    fn a_run_that_says_it_has_evaluated_gives_its_turn_back_while_it_goes_on() {
        let folder = tempfile::tempdir().unwrap();
        let (held, asked) = turn(folder.path());
        let back = Back::watched(folder.path(), held);
        assert!(stays_held(&asked), "given back before a word was said");
        says(&back, &[EVALUATED]);
        assert!(
            given_back(&asked),
            "still held once the run said it had evaluated"
        );
        assert!(back.named().is_some(), "the run's pipe went before the run");
    }

    #[test]
    fn a_run_that_says_nothing_holds_its_turn_until_it_ends() {
        let folder = tempfile::tempdir().unwrap();
        let (held, asked) = turn(folder.path());
        let back = Back::watched(folder.path(), held);
        let pipe = back.named().expect("a pipe").to_owned();
        assert!(stays_held(&asked), "given back while it runs");
        drop(back);
        assert!(given_back(&asked), "still held once the run ended");
        assert!(!pipe.exists(), "the pipe outlived its run");
    }

    #[test]
    fn only_the_one_letter_gives_a_turn_back_before_its_run_ends() {
        let folder = tempfile::tempdir().unwrap();
        let (held, asked) = turn(folder.path());
        let back = Back::watched(folder.path(), held);
        says(&back, b"xE\n");
        assert!(stays_held(&asked), "given back for a letter that isn't it");
        says(&back, &[EVALUATED]);
        assert!(given_back(&asked), "still held once the letter came");
    }

    #[test]
    fn a_run_that_fills_its_pipe_after_its_word_still_ends() {
        let folder = tempfile::tempdir().unwrap();
        let (held, asked) = turn(folder.path());
        let back = Back::watched(folder.path(), held);
        says(&back, &[EVALUATED]);
        assert!(given_back(&asked), "still held once the letter came");
        // More than a pipe holds, written without waiting, so the pipe
        // is as full as it gets and nothing reads it any more.
        let pipe = back.named().expect("a pipe").to_owned();
        let mut filling = fs::OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(&pipe)
            .unwrap();
        while filling.write(&[b'x'; 4096]).is_ok() {}
        // Dropped on a thread, so a drop that waits for room in the pipe
        // fails this case rather than holding it.
        let dropped = thread::spawn(move || drop(back));
        assert!(
            soon(|| dropped.is_finished()),
            "its end waited on a full pipe"
        );
        assert!(!pipe.exists(), "the pipe outlived its run");
    }

    #[test]
    fn a_turn_with_no_pipe_to_watch_is_held_until_its_run_ends() {
        let folder = tempfile::tempdir().unwrap();
        let (held, asked) = turn(folder.path());
        let back = Back::watched(&folder.path().join("gone"), held);
        assert_eq!(back.named(), None, "a pipe in a folder that isn't there");
        assert!(stays_held(&asked), "let go with nothing said");
        drop(back);
        assert!(given_back(&asked), "held past its run");
    }

    #[test]
    fn a_run_with_no_turn_is_given_no_pipe() {
        let folder = tempfile::tempdir().unwrap();
        let back = Back::watched(folder.path(), Vec::new());
        assert_eq!(back.named(), None);
        assert!(!folder.path().join(PIPE).exists(), "a pipe nobody reads");
    }
}
