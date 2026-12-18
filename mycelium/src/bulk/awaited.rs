//! What a session says it awaits from a machine: the word that
//! stands, for a file an act handed its asker, where a done file
//! stands for a session's parts.
//!
//! A handed file is no carry's, so no done file names it and no share
//! laid one. In its place the session that asked the act writes,
//! before it asks, a plain file of one line under its hypha's
//! scratch, `awaited/<machine>/<name>`: the most bytes it takes of
//! the file `<name>` from that machine. The landing end takes a
//! handed file only where that word is there, so no machine drops a
//! file here that no session of the hypha said it awaits, and none
//! longer than it said. The scratch is its sessions' to write, so
//! each piece of the path is opened by its bare name through no
//! link, as a part's is.

use std::io::Read as _;

use super::ground::Folder;

/// The folder of a quest's scratch its sessions write what they
/// await in, one folder a machine awaited from.
pub const AWAITED: &str = "awaited";

/// The most of an awaited file that is read: a number of bytes in
/// plain digits, and a newline.
const SAID_MOST: u64 = 24;

/// The most bytes a session of the scratch `quest` said it takes of
/// the file handed by `name` from the machine `from`; none where no
/// such plain file is there, a piece of its path is a link, or what
/// it holds is no whole number in plain digits.
pub(super) fn most(quest: &Folder, from: &str, name: &str) -> Option<u64> {
    let file = quest.within(AWAITED).ok()?.within(from).ok()?.file(name);
    let mut said = String::new();
    (file.ok()?.take(SAID_MOST + 1))
        .read_to_string(&mut said)
        .ok()?;
    let digits = said.strip_suffix('\n').unwrap_or(&said);
    let plain = !digits.is_empty() && digits.bytes().all(|digit| digit.is_ascii_digit());
    plain.then(|| digits.parse().ok()).flatten()
}
