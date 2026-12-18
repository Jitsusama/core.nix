//! What a hypha's own record says of its id, rewritten as it is
//! renamed, on the machine the rename was asked on and no other.
//!
//! Each file of the record the share carries is read as it crosses
//! and written as a file that crossed is, under the hypha's lock, so
//! a file rewritten is a change this machine made as any other: its
//! version grows by one here, and each machine that shares the hypha
//! takes it as the newer copy. A machine that hears the rename writes
//! no file, so no two machines change one file apart.
//!
//! Only the id whole is rewritten: one with a letter or a digit hard
//! against it, before or after, is part of a longer word and is left.
//! A file past [`LARGEST`], one that is no text, and one reached
//! through a link are left as they are.

/// How much of a record was rewritten.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Rewritten {
    /// How many times the older id stood in its files.
    pub mentions: usize,
    /// How many files held it.
    pub files: usize,
}

/// `text` with `quest` wherever `was` stood whole, and how many
/// times it did.
pub(super) fn renamed_in(text: &str, was: &str, quest: &str) -> (String, usize) {
    todo!("{} bytes with {quest} where {was} stood whole", text.len())
}
