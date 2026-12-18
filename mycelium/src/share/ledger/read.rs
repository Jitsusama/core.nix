//! How a ledger's whole is read for a look, a read or a hold: from
//! the copy this process keeps as read where the file is the one it
//! read, and from the file where it isn't.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::ops::ControlFlow;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use super::{Ledger, Stamp, apart, numbered, read_as, read_before, since};

#[cfg(test)]
thread_local! {
    /// How many times this thread has opened a ledger's whole, or
    /// tried to, so a test can tell a read that opened the file from
    /// one that didn't.
    pub(super) static OPENED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The ledger at `path`, or `None` where there is none. Its file is
/// asked of by its path first and opened only where that finds no
/// copy to answer ([`kept_at`]): each link's look asks this of every
/// quest it shares once a second, and where nothing moved it opens
/// nothing. A file that is opened is parsed and stamped as opened,
/// so what its stamp stands for is what is read. The copy kept as
/// read is shared rather than copied: copying and dropping whole
/// ledgers, of up to 7.3 MB, once took a third of a node's time. It
/// holds no text of the ledger's journey, which is left in the file
/// ([`super::journey`]). It answers to read again where the ledger
/// was written under the read of it and of the file it names
/// ([`apart::joined`]) or of its lines ([`since::joined`]).
pub(super) fn once(path: &Path) -> io::Result<ControlFlow<Option<Arc<Ledger>>>> {
    let asked = match fs::metadata(path) {
        Ok(found) => Stamp::of(&found),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let_go(path);
            return Ok(ControlFlow::Break(None));
        }
        Err(error) => return Err(error),
    };
    if let Some(kept) = kept_at(path, &asked)? {
        return Ok(ControlFlow::Break(Some(kept)));
    }
    #[cfg(test)]
    OPENED.with(|opened| opened.set(opened.get() + 1));
    let mut file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let_go(path);
            return Ok(ControlFlow::Break(None));
        }
        Err(error) => return Err(error),
    };
    // The file opened may be one written since its path was asked of.
    let stamp = Stamp::of(&file.metadata()?);
    let (number, ledger) = numbered(&mut file)?;
    let whole = (number, ledger.apart.is_some());
    let Some(mut ledger) = apart::joined(path, &file, &stamp, ledger)? else {
        return Ok(ControlFlow::Continue(()));
    };
    ledger.journey.leave_in(path);
    Ok(match since::joined(path, &stamp, whole, ledger)? {
        Some(ledger) => ControlFlow::Break(Some(read_as(path, stamp, ledger))),
        None => ControlFlow::Continue(()),
    })
}

/// Lets go of what this process keeps of the ledger at `path`, which
/// is there no longer.
fn let_go(path: &Path) {
    read_before().remove(path);
    since::let_go(path);
}

/// The ledger at `path` as this process keeps it, where its whole
/// stands at `stamp`, with no file of the whole opened: the copy
/// kept as read while no line was added beside it since, and that
/// copy read on from its lines alone where one was
/// ([`since::read_on`]). `None` where the whole is to be parsed.
fn kept_at(path: &Path, stamp: &Stamp) -> io::Result<Option<Arc<Ledger>>> {
    let before = read_before()
        .get(path)
        .filter(|(before, _)| before == stamp)
        .map(|(_, ledger)| Arc::clone(ledger));
    if before.is_some() && since::stands(path, stamp) {
        return Ok(before);
    }
    let read = since::read_on(path, stamp)?;
    Ok(read.map(|ledger| read_as(path, *stamp, ledger)))
}

impl super::Ledgers {
    /// The quests whose ledgers kept here are held back unwritten
    /// by this process ([`super::Held::keep_soon`]): the disk then
    /// says less of each than a look would find. One whose file
    /// names no quest is left out. The table of them is let go
    /// before any is asked after, since the asking may read the
    /// disk.
    pub(in crate::share) fn unwritten_here(&self) -> Vec<String> {
        let unwritten = super::unwritten();
        let mut quests = Vec::new();
        for path in unwritten.keys() {
            let named = path.file_stem().and_then(OsStr::to_str);
            let here = path.starts_with(&self.folder);
            quests.extend(named.filter(|_| here).map(str::to_owned));
        }
        quests
    }

    /// When the first of the ledgers kept here that this process
    /// first held back unwritten no sooner than `began` is due to be
    /// written ([`Self::write_due`]): none where none was held back
    /// since. One held back before then is another act's to wait
    /// for.
    pub(in crate::share) fn due_since(&self, began: Instant) -> Option<Instant> {
        let wait = super::unwritten_for();
        let unwritten = super::unwritten();
        let here = unwritten.iter();
        let here = here.filter(|(path, _)| path.starts_with(&self.folder));
        let since = here.map(|(_, (since, _, _))| *since);
        let first = since.filter(|since| *since >= began).min();
        first.map(|since| since + wait)
    }
}
