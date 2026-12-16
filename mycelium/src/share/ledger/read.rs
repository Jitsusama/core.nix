//! How a ledger's whole is read for a look, a read or a hold: from
//! the copy this process keeps as read where the file is the one it
//! read, and from the file where it isn't.

use std::fs;
use std::io;
use std::ops::ControlFlow;
use std::path::Path;
use std::sync::Arc;

use super::{Ledger, Stamp, apart, numbered, read_as, read_before, since};

#[cfg(test)]
thread_local! {
    /// How many times this thread has opened a ledger's whole, or
    /// tried to, so a test can tell a read that opened the file from
    /// one that didn't.
    pub(super) static OPENED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The ledger at `path`, parsed only when its file isn't the one read
/// before, or `None` where there is none. The stamp is read from the file
/// opened, so what it stands for is what is read. It is the copy kept as
/// read, shared rather than copied: on 26 November copying and dropping
/// whole ledgers, of up to 7.3 MB, took a third of a node's time, as each
/// link's look took every shared quest's once a second. It answers
/// to read again where the ledger was written under the read of it
/// and of the file it names ([`apart::joined`]) or of its lines
/// ([`since::joined`]). One read before is the copy kept only while
/// no line was added beside it since, and is read on from its lines
/// alone where one was ([`since::read_on`]).
pub(super) fn once(path: &Path) -> io::Result<ControlFlow<Option<Arc<Ledger>>>> {
    #[cfg(test)]
    OPENED.with(|opened| opened.set(opened.get() + 1));
    let mut file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            read_before().remove(path);
            since::let_go(path);
            return Ok(ControlFlow::Break(None));
        }
        Err(error) => return Err(error),
    };
    let stamp = Stamp::of(&file.metadata()?);
    let before = read_before()
        .get(path)
        .filter(|(before, _)| *before == stamp)
        .map(|(_, ledger)| Arc::clone(ledger));
    if before.is_some() && since::stands(path, &stamp) {
        return Ok(ControlFlow::Break(before));
    }
    if let Some(ledger) = since::read_on(path, &stamp)? {
        return Ok(ControlFlow::Break(Some(read_as(path, stamp, ledger))));
    }
    let (number, ledger) = numbered(&mut file)?;
    let whole = (number, ledger.apart.is_some());
    let Some(ledger) = apart::joined(path, &file, &stamp, ledger)? else {
        return Ok(ControlFlow::Continue(()));
    };
    Ok(match since::joined(path, &stamp, whole, ledger)? {
        Some(ledger) => ControlFlow::Break(Some(read_as(path, stamp, ledger))),
        None => ControlFlow::Continue(()),
    })
}
