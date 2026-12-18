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

use std::fs;
use std::io;
use std::path::Path;

use crate::share::lock::QuestLock;
use crate::share::tree::{Quest, Shared};

/// The longest file that is read for the id, in bytes.
const LARGEST: u64 = 4 << 20;

/// How much of a record was rewritten.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Rewritten {
    /// How many times the older id stood in its files.
    pub mentions: usize,
    /// How many files held it.
    pub files: usize,
}

/// Rewrites `was` as `quest` wherever it stands whole in a file of
/// the record at `record`, kept by the account at `home`, holding
/// the hypha's lock from the first file read to the last written. A
/// record that isn't there holds no file.
///
/// # Errors
///
/// When the lock can't be taken, or a file can't be listed, read or
/// written: what was rewritten before it stays rewritten, and asking
/// again rewrites the rest.
pub(crate) fn rewrite(record: &Path, home: &Path, was: &str, quest: &str) -> io::Result<Rewritten> {
    if !record.is_dir() {
        return Ok(Rewritten::default());
    }
    let _lock = QuestLock::take(record)?;
    let carried = Quest::new(record.to_owned(), home.to_owned());
    let mut files = Vec::new();
    carried.each_file(&mut |shared| {
        files.push(shared);
        Ok(())
    })?;
    let mut rewritten = Rewritten::default();
    for shared in files {
        let mentions = rewrite_one(&carried, &shared, was, quest)?;
        if mentions > 0 {
            rewritten.mentions += mentions;
            rewritten.files += 1;
        }
    }
    Ok(rewritten)
}

/// Rewrites `was` as `quest` in the file `shared` of `carried`,
/// answering how many times it stood there.
fn rewrite_one(carried: &Quest, shared: &Shared, was: &str, quest: &str) -> io::Result<usize> {
    let large = match fs::symlink_metadata(carried.path_of(shared)?) {
        Ok(found) => found.len() > LARGEST,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(0),
        Err(error) => return Err(error),
    };
    if large {
        return Ok(0);
    }
    let Some(bytes) = carried.read(shared)? else {
        return Ok(0);
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return Ok(0);
    };
    let (text, mentions) = renamed_in(&text, was, quest);
    if mentions > 0 {
        carried.write(shared, Some(text.as_bytes()), None)?;
    }
    Ok(mentions)
}

/// `text` with `quest` wherever `was` stood whole, and how many
/// times it did.
pub(super) fn renamed_in(text: &str, was: &str, quest: &str) -> (String, usize) {
    let bytes = text.as_bytes();
    let part = |byte: Option<&u8>| byte.is_some_and(u8::is_ascii_alphanumeric);
    let mut out = String::with_capacity(text.len());
    let (mut from, mut mentions) = (0, 0);
    for (at, _) in text.match_indices(was) {
        let before = at.checked_sub(1).and_then(|before| bytes.get(before));
        if part(before) || part(bytes.get(at + was.len())) {
            continue;
        }
        out.push_str(&text[from..at]);
        out.push_str(quest);
        from = at + was.len();
        mentions += 1;
    }
    out.push_str(&text[from..]);
    (out, mentions)
}
