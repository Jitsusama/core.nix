//! A quest taken up as the other end shares it, and this machine's
//! own record of it: what refuses a share or a carry of a record that
//! waits to move aside for that end's copy.

use std::io;

use super::Ledger;

/// Refuses sharing `quest` from here while `ledger` says its record waits
/// for the copy of the machine it was heard from, naming it, since a
/// share or carry from here would be one of a record about to move aside.
pub(super) fn waits(quest: &str, ledger: &Ledger) -> io::Result<()> {
    if !ledger.aside {
        return Ok(());
    }
    let from = awaited(ledger);
    Err(io::Error::other(format!(
        "{quest} is shared from {from}, so the copy here moves aside as {from}'s comes, and \
         nothing shares or carries it from here until then: ask the same again once the \
         first file of {from}'s copy of its record is written here"
    )))
}

/// The machine whose copy `ledger`'s record waits for, as a refusal
/// names it.
pub(super) fn awaited(ledger: &Ledger) -> &str {
    ledger.waits_for.as_deref().unwrap_or("another machine")
}
