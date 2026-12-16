//! A turn here given back once its run has evaluated, rather than when
//! the run ends.
//!
//! A turn here bounds memory. A gate's evaluations run outside the
//! store's daemon, under no bound of its slice, and held 25 to 68 GiB at
//! their most on 16 December, so four at once are what a machine of 377
//! GiB that sessions share can bear. What a gate builds after is the
//! daemon's work, bounded there, and the machine's door bounds the
//! cores. Held for the whole run, a turn kept a fifth gate off a machine
//! that was a fifth busy: of the time 183 gates on one machine held
//! their turns, 41% came after their last evaluation.
//!
//! The run is told where to say it has evaluated, as [`NAMED`]: a pipe
//! in the run's own folder, which changed-checks writes a letter to. This
//! process holds the pipe open both ways, so a writer never waits for a
//! reader and the reading never ends by itself; it ends when the run
//! does ([`Back`] dropped), which writes a letter of its own. A
//! changed-checks that knows nothing of the pipe says nothing, and its
//! turn is held until it ends. The variable reaches whatever the run
//! starts, and only a changed-checks reads it.

use std::ffi::CString;
use std::fs;
use std::io::{self, Read, Write};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::thread::{self, JoinHandle};

/// The variable naming the pipe a run here says it has evaluated on.
pub const NAMED: &str = "CHANGED_CHECKS_EVALUATED";

/// The pipe's name in the run's own folder.
const PIPE: &str = "evaluated";

/// The letter changed-checks writes once it has evaluated.
const EVALUATED: u8 = b'e';

/// The letter this writes once the run is done, which ends the watch.
const DONE: u8 = b'd';

/// A run's turn here, given back when the run says it has evaluated, or
/// when this is dropped, whichever is first.
pub struct Back {
    watched: Option<Watched>,
    /// The turn, where nothing watches for the run's word.
    held: Vec<fs::File>,
}

/// The pipe a run says it has evaluated on, open both ways, and the
/// thread reading it, which holds the turn.
struct Watched {
    pipe: PathBuf,
    both: fs::File,
    watch: JoinHandle<()>,
}

impl Back {
    /// `turn`, watched for the run's word on a pipe made in `folder`,
    /// the run's own. With no turn had there is nothing to give back and
    /// no pipe; where the pipe can't be made the turn is held until this
    /// is dropped, which is said.
    pub fn watched(folder: &Path, turn: Vec<fs::File>) -> Self {
        if turn.is_empty() {
            return Self::held(turn);
        }
        let pipe = folder.join(PIPE);
        match piped(&pipe) {
            Ok((both, mut reading)) => {
                let watch = thread::spawn(move || {
                    let mut letter = [0_u8; 1];
                    if reading.read_exact(&mut letter).is_ok() && letter[0] == EVALUATED {
                        eprintln!(
                            "nix-offload: this run has evaluated, so its changed-checks turn \
                             here is given back while it builds"
                        );
                    }
                    drop(turn);
                });
                Self {
                    watched: Some(Watched { pipe, both, watch }),
                    held: Vec::new(),
                }
            }
            Err(error) => {
                eprintln!(
                    "nix-offload: couldn't make the pipe this run says it has evaluated on, \
                     {}, so its turn is held until it ends: {error}",
                    pipe.display()
                );
                Self::held(turn)
            }
        }
    }

    /// `turn`, held until this is dropped.
    const fn held(turn: Vec<fs::File>) -> Self {
        Self {
            watched: None,
            held: turn,
        }
    }

    /// The pipe the run is to say it has evaluated on, for [`NAMED`], or
    /// none where nothing watches one.
    pub fn named(&self) -> Option<&Path> {
        self.watched.as_ref().map(|watched| watched.pipe.as_path())
    }
}

impl Drop for Back {
    /// Ends the watch and waits for it, so the turn is given back by the
    /// time this returns. A watch that can't be told is left to end with
    /// this process, which gives the turn back too.
    fn drop(&mut self) {
        self.held.clear();
        let Some(mut watched) = self.watched.take() else {
            return;
        };
        if watched.both.write_all(&[DONE]).is_ok() {
            let _ = watched.watch.join();
        }
        let _ = fs::remove_file(&watched.pipe);
    }
}

/// A pipe made at `pipe`, for this account alone, opened both ways and
/// again for reading.
fn piped(pipe: &Path) -> io::Result<(fs::File, fs::File)> {
    let named = CString::new(pipe.as_os_str().as_bytes())?;
    // SAFETY: `named` is a string with its end, which is all mkfifo reads.
    if unsafe { libc::mkfifo(named.as_ptr(), 0o600) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let both = fs::OpenOptions::new().read(true).write(true).open(pipe)?;
    let reading = both.try_clone()?;
    Ok((both, reading))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::soon;

    /// Whether the turn `asked` reads is given back, or is soon.
    fn given_back(asked: &fs::File) -> bool {
        soon(|| !crate::there::taken_elsewhere(asked))
    }

    /// A turn held in `folder`, and the file a case asks whether it is
    /// still held by.
    fn turn(folder: &Path) -> (Vec<fs::File>, fs::File) {
        let at = folder.join("turn");
        let held = fs::File::create(&at).unwrap();
        held.try_lock().expect("a turn nobody holds yet");
        (vec![held], fs::File::open(&at).unwrap())
    }

    /// Writes `letter` to the pipe `back` names, as a run does.
    fn says(back: &Back, letter: u8) {
        let pipe = back.named().expect("a pipe to say it on");
        let mut pipe = fs::OpenOptions::new().write(true).open(pipe).unwrap();
        pipe.write_all(&[letter]).unwrap();
    }

    /// Waits for `back`'s watch to end, leaving its pipe open.
    fn watch_ended(back: &mut Back) {
        let watched = back.watched.take().expect("a watch");
        watched.watch.join().expect("the watch ended whole");
    }

    #[test]
    fn a_run_that_says_it_has_evaluated_gives_its_turn_back_while_it_goes_on() {
        let folder = tempfile::tempdir().unwrap();
        let (held, asked) = turn(folder.path());
        let mut back = Back::watched(folder.path(), held);
        assert!(
            crate::there::taken_elsewhere(&asked),
            "held before a word is said"
        );
        says(&back, EVALUATED);
        watch_ended(&mut back);
        assert!(
            given_back(&asked),
            "still held once the run said it had evaluated"
        );
    }

    #[test]
    fn a_run_that_says_nothing_holds_its_turn_until_it_ends() {
        let folder = tempfile::tempdir().unwrap();
        let (held, asked) = turn(folder.path());
        let back = Back::watched(folder.path(), held);
        let pipe = back.named().expect("a pipe").to_owned();
        assert!(crate::there::taken_elsewhere(&asked), "held while it runs");
        drop(back);
        assert!(given_back(&asked), "still held once the run ended");
        assert!(!pipe.exists(), "the pipe outlived its run");
    }

    #[test]
    fn a_turn_with_no_pipe_to_watch_is_held_until_its_run_ends() {
        let folder = tempfile::tempdir().unwrap();
        let (held, asked) = turn(folder.path());
        let back = Back::watched(&folder.path().join("gone"), held);
        assert_eq!(back.named(), None, "a pipe in a folder that isn't there");
        assert!(
            crate::there::taken_elsewhere(&asked),
            "let go with nothing said"
        );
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
