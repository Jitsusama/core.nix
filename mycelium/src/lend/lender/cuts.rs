//! The machines this machine's lend is cut off from: the cuts as their
//! folder keeps them, read at every ask, and made and lifted under a
//! lock so two changes at once both hold.

use std::io;
use std::path::{Path, PathBuf};

use crate::plain_file;

use super::refusal::{CUT_OFF, CUTS_UNREAD};
use super::written::unparsed_as;
use super::{EVERY, Lender, Locked, lock_file, write_whole};

/// The machines a lend is cut off from.
pub enum Cut {
    /// One, by its name.
    Machine(String),
    /// Every one.
    All,
}

/// The folder's `cuts.lock`, held while the cuts are changed, so two
/// cuts made at once both hold.
fn cutting(folder: &Path) -> io::Result<Locked> {
    let lock = Locked(lock_file(folder, "cuts.lock")?);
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

    /// Tells it the realm of the node that holds it, which what it
    /// refuses a machine it lends to is counted for: the node, or the
    /// end of its link, says so before it asks a lend of it, and the
    /// first telling stands.
    pub fn counted_for(&self, realm: &str) {
        self.counted_for.get_or_init(|| realm.to_owned());
    }

    /// The file what it refuses a machine it lends to is counted in
    /// ([`crate::unlike::kept_in`]): its realm's, in mycelium's own
    /// folder, which the folder this machine's own cuts lie in is
    /// kept right in. None until it is told a realm, as a lender no
    /// node holds never is, which counts nothing.
    pub(super) fn counts_in(&self) -> Option<PathBuf> {
        let own = self.cut_beside.as_deref().unwrap_or(&self.folder);
        let (state, realm) = (own.parent()?, self.counted_for.get()?);
        Some(crate::unlike::kept_in(state, realm))
    }
}

#[cfg(test)]
mod tests {
    use std::os::fd::AsFd as _;
    use std::path::PathBuf;
    use std::sync::mpsc;
    use std::time::Duration;

    use super::*;

    /// How long a test waits on a cut before it fails.
    const PATIENCE: Duration = Duration::from_secs(10);

    /// How long no cut is heard for while another holds the cuts.
    const HELD_FOR: Duration = Duration::from_millis(200);

    /// Wren cut off from the lend kept in `folder`, on a thread of its
    /// own: where the machines cut off are heard once the cut is made.
    fn wren_cut_off(folder: PathBuf) -> mpsc::Receiver<Result<Vec<String>, String>> {
        let (said, heard) = mpsc::channel();
        std::thread::spawn(move || {
            let made = cut(&folder, &Cut::Machine("wren".to_owned()));
            let _ = said.send(made.map_err(|error| error.to_string()));
        });
        heard
    }

    // A lock on a file is the open file's, so a process started while
    // the cuts are changed holds a copy of that lock until it runs its
    // own program. A cut made is let go through every copy, so the next
    // cut is made at once and waits on no copy to close.
    #[test]
    fn a_machine_is_cut_off_while_a_copy_of_the_lock_a_cut_before_it_held_is_open() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let held = cutting(dir.path()).expect("the cuts are locked");
        let copy = held
            .as_fd()
            .try_clone_to_owned()
            .expect("a copy of the open lock, as a process started meanwhile holds");
        drop(held);

        let made = wren_cut_off(dir.path().to_owned()).recv_timeout(PATIENCE);

        assert_eq!(
            made,
            Ok(Ok(vec!["wren".to_owned()])),
            "wanted wren cut off while a copy of the lock before it is open"
        );
        drop(copy);
    }

    // Two cuts made at once both hold only where the second waits on
    // the first, so a cut is made at no time while another holds the
    // cuts, and once they are let go.
    #[test]
    fn a_cut_waits_while_another_holds_the_cuts_and_is_made_once_they_are_let_go() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let held = cutting(dir.path()).expect("the cuts are locked");

        let heard = wren_cut_off(dir.path().to_owned());

        assert_eq!(
            heard.recv_timeout(HELD_FOR),
            Err(mpsc::RecvTimeoutError::Timeout),
            "wanted no cut made while another holds the cuts"
        );
        drop(held);
        assert_eq!(
            heard.recv_timeout(PATIENCE),
            Ok(Ok(vec!["wren".to_owned()])),
            "wanted wren cut off once the cuts are let go"
        );
    }
}
