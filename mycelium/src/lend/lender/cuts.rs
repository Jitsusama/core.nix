//! The machines this machine's lend is cut off from: the cuts as their
//! folder keeps them, read at every ask, and made and lifted under a
//! lock so two changes at once both hold.

use std::fs;
use std::io;
use std::path::Path;

use crate::plain_file;

use super::refusal::{CUT_OFF, CUTS_UNREAD};
use super::written::unparsed_as;
use super::{EVERY, Lender, lock_file, write_whole};

/// The machines a lend is cut off from.
pub enum Cut {
    /// One, by its name.
    Machine(String),
    /// Every one.
    All,
}

/// The folder's `cuts.lock`, held while the cuts are changed, so two
/// cuts made at once both hold.
fn cutting(folder: &Path) -> io::Result<fs::File> {
    let lock = lock_file(folder, "cuts.lock")?;
    rustix::fs::flock(&lock, rustix::fs::FlockOperation::LockExclusive)?;
    Ok(lock)
}

/// Why `machine` is cut off by the cuts `folder` keeps, where it is, as
/// [`Lender::cut_off_why`] says it.
pub(super) fn cut_off_in(folder: &Path, machine: &str) -> Option<String> {
    match cuts(folder) {
        Ok(cuts) => cuts
            .iter()
            .any(|cut| cut == machine || cut == EVERY)
            .then(|| format!("{machine} {CUT_OFF}")),
        Err(error) => {
            said!(
                "mycelium: this machine's lend cuts, in {}, can't be read, so it lends \
                 nothing: {error}",
                folder.display()
            );
            Some(CUTS_UNREAD.to_owned())
        }
    }
}

/// The machines cut off, as `folder` keeps them; none where nothing was
/// ever cut. Where they don't parse, the error says only what kind of
/// fault and where, as [`unparsed`] does, never what was found. Only a
/// plain file is read, so a pipe put in its place can't hold a lend or
/// the node's health.
///
/// [`unparsed`]: super::written::unparsed
pub(super) fn cuts(folder: &Path) -> io::Result<Vec<String>> {
    match plain_file::read(&folder.join("cuts.json")) {
        Ok(text) => serde_json::from_slice(&text)
            .map_err(|error| io::Error::other(unparsed_as(&error, "a list of machines"))),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

/// Cuts `cut` off from the lend kept in `folder`, at once: each lend it
/// asks from now is refused, and each it is answered ends within a
/// second. Cutting every machine off overwrites cuts that can't be read.
/// Answers the machines cut off now.
///
/// # Errors
///
/// When the cuts can't be read, but for cutting every machine, or can't
/// be written.
pub fn cut(folder: &Path, cut: &Cut) -> io::Result<Vec<String>> {
    let _held = cutting(folder)?;
    let mut cuts = match (cuts(folder), cut) {
        (Err(_), Cut::All) => Vec::new(),
        (cuts, _) => cuts?,
    };
    let name = match cut {
        Cut::Machine(machine) => machine.as_str(),
        Cut::All => EVERY,
    };
    if !cuts.iter().any(|one| one == name) {
        cuts.push(name.to_owned());
    }
    write_whole(folder, &folder.join("cuts.json"), &cuts)?;
    Ok(cuts)
}

/// Lets `cut` borrow again from the lend kept in `folder`; [`Cut::All`]
/// lets every machine, each cut by name too, and overwrites cuts that
/// can't be read. Answers the machines still cut off.
///
/// # Errors
///
/// When the cuts can't be read, but for letting every machine back, or
/// can't be written; and when one machine is let back while every
/// machine is cut off, which would leave it cut off.
pub fn uncut(folder: &Path, cut: &Cut) -> io::Result<Vec<String>> {
    let _held = cutting(folder)?;
    let mut cuts = match (cuts(folder), cut) {
        (Err(_), Cut::All) => Vec::new(),
        (cuts, _) => cuts?,
    };
    match cut {
        Cut::Machine(machine) => {
            if cuts.iter().any(|one| one == EVERY) {
                return Err(io::Error::other(format!(
                    "every machine is cut off, so {machine} stays cut off; let every machine \
                     back first"
                )));
            }
            cuts.retain(|one| one != machine);
        }
        Cut::All => cuts.clear(),
    }
    write_whole(folder, &folder.join("cuts.json"), &cuts)?;
    Ok(cuts)
}

impl Lender {
    /// Why `machine` is cut off, as the cuts say now, where it is: cuts
    /// that can't be read say so, and cut every machine off, since a
    /// lend can't be told apart from one meant to have ended; why goes
    /// to this machine's log.
    pub(super) fn cut_off_why(&self, machine: &str) -> Option<String> {
        std::iter::once(&self.folder)
            .chain(&self.cut_beside)
            .find_map(|folder| cut_off_in(folder, machine))
    }
}
