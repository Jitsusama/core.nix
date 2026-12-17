//! One run evaluating on this machine at a time.
//!
//! Runs are sent elsewhere, so the machine queue lets several start at
//! once, each light while it waits on a builder. When the lent builder
//! goes, they all fall back to evaluating here together: at 00:11 on 6
//! November six whole-flake evaluations began within one second, each
//! several gigabytes across its chunks, faster than the memory stall each
//! reads before an evaluation (`pressure.rs`) could rise, and a session
//! was killed for memory at 00:26. So a run evaluating here takes a turn,
//! a lock every run on the machine shares, and the rest wait for it.
//!
//! A machine that builds for itself gives the far side's run one of its
//! four turns instead, which nix-offload holds for it (its
//! `changed/turns/back.rs` says why four). That turn bounds the memory
//! of evaluating, so the run says when it has evaluated ([`evaluated`])
//! and builds with the turn given back to the next gate.

use std::fs::{File, OpenOptions, TryLockError};
use std::io::Write;
use std::path::Path;

/// The variable naming the pipe a run says it has evaluated on, as
/// nix-offload sets it where it holds a turn for the run.
const EVALUATED: &str = "CHANGED_CHECKS_EVALUATED";

/// Says this run has evaluated, where it was told a pipe to say so on,
/// so whoever holds a turn for it gives the turn back while it builds.
pub fn evaluated() {
    // A name of nothing is a starter's way of naming none.
    if let Some(pipe) = std::env::var_os(EVALUATED).filter(|pipe| !pipe.is_empty())
        && let Err(error) = told(Path::new(&pipe))
    {
        // The two a starter brings about, in plain words, since the
        // system's own for them name neither a reader nor a link; its
        // own follow, since each number has a rarer cause the plain
        // words would get wrong (a socket by that name; a folder on
        // the way that links round).
        let why = match error.raw_os_error() {
            Some(libc::ENXIO) => format!("nobody reads it: {error}"),
            Some(libc::ELOOP) => format!("it is a link: {error}"),
            _ => error.to_string(),
        };
        eprintln!(
            "changed-checks: couldn't say it had evaluated on {}, so a turn held for \
             this run stays held until it ends: {why}",
            Path::new(&pipe).display()
        );
    }
}

/// Writes the letter that says a run has evaluated to the pipe at
/// `pipe`, which is opened as it is found and never made. Its reader
/// made it and holds it open while it lives, yet the name comes from
/// this run's starter, which may be gone or may be no nix-offload at
/// all. So it is opened without waiting, without following a link and
/// without taking a terminal as its own, and only what was opened is
/// asked whether it is a pipe, which is less than nix-offload asks of a
/// turn's file (`open_turn`: its owner and its one name besides): a pipe nobody reads is refused
/// at once where a plain open would wait for a reader for good, with
/// the lock every run here shares still held, and a name swapped
/// between a look and an open has no file written (council 000004 of
/// #12668, F40 and F46). What is there and is no pipe is left
/// unwritten, since a file its starter names is not this run's to
/// change. A pipe that can't be written costs the run nothing but its
/// turn held to its end, which its caller says.
fn told(pipe: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::{FileTypeExt, OpenOptionsExt};
    OpenOptions::new()
        .write(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_NOCTTY)
        .open(pipe)
        .and_then(|opened| {
            if opened.metadata()?.file_type().is_fifo() {
                Ok(opened)
            } else {
                Err(std::io::Error::other("it is no pipe"))
            }
        })
        .and_then(|mut pipe| pipe.write_all(b"e"))
}

/// Take the turn the lock at `path` gives, calling `waiting` once first
/// when another run holds it. The turn lasts until what's given is
/// dropped, or the run ends.
pub fn taken(path: &Path, waiting: impl FnOnce()) -> Result<File, String> {
    let unreadable = |error: &dyn std::fmt::Display| format!("{}: {error}", path.display());
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(|error| unreadable(&error))?;
    }
    let lock = File::create(path).map_err(|error| unreadable(&error))?;
    match lock.try_lock() {
        Ok(()) => return Ok(lock),
        Err(TryLockError::WouldBlock) => waiting(),
        Err(TryLockError::Error(error)) => return Err(unreadable(&error)),
    }
    lock.lock().map_err(|error| unreadable(&error))?;
    Ok(lock)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::{Scratch, a_while, soon};
    use std::os::unix::fs::OpenOptionsExt;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn a_turn_free_is_taken_at_once_without_waiting() {
        let scratch = Scratch::new("turn-free");
        let path = scratch.join("turns/here.lock");
        let mut waited = false;
        let _turn = taken(&path, || waited = true).unwrap();
        assert!(!waited, "a free turn was waited for");
    }

    #[test]
    fn a_turn_held_is_waited_for_and_taken_once_given_back() {
        let scratch = Scratch::new("turn-held");
        let path = scratch.join("here.lock");
        let held = taken(&path, || panic!("free at first")).unwrap();
        let (told, heard) = mpsc::channel();
        let other = path.clone();
        let waiter = std::thread::spawn(move || {
            let waiting = told.clone();
            let _turn = taken(&other, move || waiting.send("waiting").unwrap()).unwrap();
            told.send("taken").unwrap();
        });
        assert_eq!(heard.recv_timeout(Duration::from_secs(5)), Ok("waiting"));
        assert!(
            heard.recv_timeout(Duration::from_millis(300)).is_err(),
            "not taken while held"
        );
        drop(held);
        assert_eq!(heard.recv_timeout(Duration::from_secs(5)), Ok("taken"));
        waiter.join().unwrap();
    }

    #[test]
    fn a_run_that_has_evaluated_says_so_where_it_was_told_to_and_makes_nothing() {
        let scratch = Scratch::new("turn-evaluated");
        std::fs::create_dir_all(&scratch).unwrap();
        let pipe = scratch.join("evaluated");
        // What it was refused with, the system's number where it has
        // one, or none where the letter was written.
        let refused = |pipe: &Path| told(pipe).err().map(|error| error.raw_os_error());
        assert_eq!(refused(&pipe), Some(Some(libc::ENOENT)), "a name not there");
        assert!(!pipe.exists(), "it made what it was to say so on");
        // A plain file by that name is none of its own to write.
        std::fs::write(&pipe, "").unwrap();
        assert_eq!(refused(&pipe), Some(None), "a plain file is no pipe");
        assert_eq!(std::fs::read(&pipe).unwrap(), b"", "it wrote a file");
        std::fs::remove_file(&pipe).unwrap();
        // A pipe its reader holds open both ways, as nix-offload does:
        // the opening and the letter wait on nobody, and the reader
        // finds the one letter there.
        let made = std::process::Command::new("mkfifo")
            .arg(&*pipe)
            .status()
            .unwrap();
        assert!(made.success(), "the reader's pipe");
        let mut reader = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&pipe)
            .unwrap();
        told(&pipe).expect("a pipe its reader holds");
        let mut letter = [0_u8; 1];
        std::io::Read::read_exact(&mut reader, &mut letter).unwrap();
        assert_eq!(&letter, b"e", "the letter its reader takes");
        // A pipe whose reader has gone: the opening returns, where a
        // plain open would wait for a reader that never comes, and the
        // case with it. It is refused as a pipe with no reader is, so
        // an opening that waited and was let go by some reader is told
        // from one that never waited (council 000007 of #12763, F3).
        drop(reader);
        // Asked on a thread of its own and waited for a while, as the
        // held turn above is: an opening that lost its `O_NONBLOCK`
        // waits for a reader for good, and the case would stand with
        // it, where this says so by name (council 000008, F26, F33).
        let (answered, answer) = mpsc::channel();
        let asked = pipe.clone();
        std::thread::spawn(move || answered.send(told(&asked).is_err()));
        if answer.recv_timeout(a_while()).is_err() {
            // Lets the opening go, so no thread is left in it, itself
            // waiting on nobody.
            let _reader = OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_NONBLOCK)
                .open(&pipe);
            panic!("the opening of a pipe nobody reads waited for a reader");
        }
        // A child another case started holds this reader's end until it
        // becomes its program, and no event says so: `soon` asks again
        // for as long as a busy host is allowed (F32, F41).
        assert!(
            soon(|| refused(&pipe) == Some(Some(libc::ENXIO))),
            "a pipe nobody reads: {:?}",
            refused(&pipe)
        );
        // A link by that name isn't followed, though it leads to a
        // pipe a reader holds: followed, the letter would be written
        // there, where a link to a plain file is refused either way
        // (F6).
        let theirs = scratch.join("theirs");
        std::fs::rename(&pipe, &theirs).unwrap();
        let mut reader = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(&theirs)
            .unwrap();
        // Emptied of any letter written while such a child held it.
        while std::io::Read::read(&mut reader, &mut letter).is_ok() {}
        std::os::unix::fs::symlink(&theirs, &pipe).unwrap();
        assert_eq!(refused(&pipe), Some(Some(libc::ELOOP)), "a link to a pipe");
        let none = std::io::Read::read(&mut reader, &mut letter).unwrap_err();
        assert_eq!(
            none.kind(),
            std::io::ErrorKind::WouldBlock,
            "it wrote through a link"
        );
    }
}
