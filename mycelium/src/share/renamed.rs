//! A hypha's record given its id under `HYPH` where it went by one
//! under `QEST`, on every machine that shares it, as one act.
//!
//! A record is shared by its id: its folder, its scratch, its ledger
//! and each mark of who was given it bear that id as their name. A
//! folder renamed on one machine alone reads at the other end of a
//! link as every file of the record deleted, so a hypha still shared
//! is renamed by the share itself. The act is asked on a machine no
//! machine made ([`asked`]), which moves what it keeps of the hypha
//! ([`super::exchange`]) and has each link say so ahead of the id it
//! now goes by; an end that hears it makes the same moves, and rewrites
//! nothing: what the record's files say of the id is rewritten where
//! the act was asked alone ([`mentions`]), and crosses as any change
//! does, so no two machines write one file apart.
//!
//! The id a hypha is given is the one it had with the word it opens
//! on changed, its day and tag kept ([`twin`]). So nothing keeps
//! which id became which, and an id under `QEST` that finds no
//! record is tried as its twin.

pub mod asked;
pub(super) mod marks;
pub(super) mod mentions;
pub mod named;
mod refused;

pub use mentions::Rewritten;

/// The id the hypha `was` is given: its own day and tag after the
/// word an id opens on now, or none where `was` is no hypha's id that
/// opens on the older word.
#[must_use]
pub fn twin(was: &str) -> Option<String> {
    todo!("the id {was} is given")
}

/// The id the hypha `quest` had before it was given this one
/// ([`twin`]), or none where `quest` is no hypha's id that opens on
/// the word one opens on now.
#[must_use]
pub fn was_of(quest: &str) -> Option<String> {
    todo!("the id {quest} had")
}

/// Whether `quest` is the id the hypha `was` is given, and no other.
#[must_use]
pub fn renames(was: &str, quest: &str) -> bool {
    todo!("whether {was} is given {quest}")
}

/// An id another end said, as a line says one that may be shaped as
/// no hypha's: its first letters, cut and then escaped, since
/// another end makes such an id as long as it likes.
pub(super) fn shown(id: &str) -> String {
    todo!("{} letters of an id as a line says them", id.len())
}

#[cfg(test)]
mod tests;
