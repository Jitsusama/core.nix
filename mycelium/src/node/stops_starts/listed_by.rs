//! The placers whose lists an armed node believes: a file of
//! root's, at [`LISTED_BY_AT`], that names their machines, read
//! whole at each look of a node the arming file arms and kept by
//! none.
//!
//! A machine's record says the list its placer keeps
//! ([`crate::facts::RunsListed`]), and that word is its worker
//! account's: any session on any machine a link reaches could lay
//! one. A list keeps paid machines from a stop, lets a machine
//! started for the lists go as listed and sizes how many may be
//! started ([`super::listing`]). So a node believes a list only of
//! a machine this file names, its own among them, and only as far
//! as the line says ([`super::believes`]).
//!
//! It is taken as the arming file is ([`armed::text_of`]) and held
//! to its bytes. It reads [`LISTED_BY`] on its first line and then
//! a placer's machine a line, `NAME MOST` with one blank between:
//! the machine, and how many machines its list keeps from a stop
//! and counts as listed at the most, one to [`LISTS_MOST`], which
//! is as many as a list names and is still said. A machine named
//! twice is taken as its last line says, and [`PLACERS_MOST`]
//! machines are named at the most.
//!
//! No file names no placer: no list is believed, so none keeps a
//! machine up and none is started for one. A node built before the
//! file was read never reads it, so it may be laid before such a
//! node is replaced, and is to be: a node that reads it and finds
//! none believes no list from its first look. Anything else is a
//! file not taken, and the node then acts on nothing by its looks
//! ([`Armed::Unlisted`]): it can't tell which machines a placer
//! counts on, so it stops none, and starts none either.

use std::collections::BTreeMap;
use std::path::Path;

use super::super::demand::names_a_machine;
use super::armed::{self, Armed};

/// Where the file that names the placers lies.
pub(super) const LISTED_BY_AT: &str = "/etc/mycelium/listed-by";

/// The word its first line reads.
pub(super) const LISTED_BY: &str = "listed-by";

/// How many machines a placer's list keeps at the most, whatever
/// its line says: as many as a list names and is still said.
pub(super) const LISTS_MOST: usize = 256;

/// How many placers' machines the file names at the most.
pub(super) const PLACERS_MOST: usize = 8;

/// The placers' machines root's file names, each with how many
/// machines its list keeps from a stop and counts as listed at the
/// most.
pub(super) type Placers = BTreeMap<String, usize>;

/// What the file at [`LISTED_BY_AT`] says at a look.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum ListedBy {
    /// No file: it names no placer.
    Off,
    /// A file that isn't taken, or couldn't be read at this look,
    /// and why.
    Untaken(String),
    /// The placers' machines it names.
    On(Placers),
}

/// What the file at `file` says, taken only where the user `owner`
/// owns it and its folder, as the file that arms a node is
/// ([`armed::text_of`]): root, but for a test, which can lay nothing
/// as root.
pub(super) fn listed_by_as(file: &Path, owner: u32) -> ListedBy {
    match armed::text_of(file, owner) {
        Ok(None) => ListedBy::Off,
        Ok(Some(text)) => named(&text).map_or_else(ListedBy::Untaken, ListedBy::On),
        Err(why) => ListedBy::Untaken(why),
    }
}

/// The placers' machines `text` names, or why it isn't taken:
/// [`LISTED_BY`] on its first line, then a line a machine, the last
/// line ended or not: a name that could be a machine's, one blank,
/// and one word of digits, a count of one to [`LISTS_MOST`].
fn named(text: &str) -> Result<Placers, String> {
    let mut lines = text.strip_suffix('\n').unwrap_or(text).split('\n');
    if lines.next() != Some(LISTED_BY) {
        return Err(format!(
            "its first line reads another word than {LISTED_BY}"
        ));
    }
    let mut placers = Placers::new();
    for line in lines {
        let digits = |most: &str| !most.is_empty() && most.bytes().all(|one| one.is_ascii_digit());
        let said = line.split_once(' ');
        let said = said.filter(|(name, most)| names_a_machine(name) && digits(most));
        // A count too long to read is one past what a list keeps.
        let said = said.map(|(name, most)| (name, most.parse::<usize>().unwrap_or(usize::MAX)));
        let Some((name, most)) = said.filter(|(_, most)| *most > 0) else {
            return Err("a line of it names no placer and a count".to_owned());
        };
        if most > LISTS_MOST {
            return Err(format!(
                "a line of it lets a list keep more than {LISTS_MOST} machines"
            ));
        }
        placers.insert(name.to_owned(), most);
        if placers.len() > PLACERS_MOST {
            return Err(format!("it names more than {PLACERS_MOST} placers"));
        }
    }
    Ok(placers)
}

/// What the arming file and this one say together at a look:
/// `armed` as the arming file said it, with the placers `said`
/// names, none where it names none or the node isn't armed. Where
/// the node is armed and this file isn't taken, the node acts on
/// nothing, and why ([`Armed::Unlisted`]).
pub(super) fn taken(armed: Armed, said: ListedBy) -> (Armed, Placers) {
    match (armed, said) {
        (armed @ Armed::On(_), ListedBy::On(placers)) => (armed, placers),
        (Armed::On(_), ListedBy::Untaken(why)) => (Armed::Unlisted(why), Placers::new()),
        (armed, _) => (armed, Placers::new()),
    }
}

/// What the arming file, which said `armed`, and the file at
/// [`LISTED_BY_AT`] say together at a look ([`taken`]): the second
/// is read only where the first arms the node, and taken only as
/// root's.
pub(super) async fn read_with(armed: Armed) -> (Armed, Placers) {
    if !matches!(armed, Armed::On(_)) {
        return (armed, Placers::new());
    }
    let read = || listed_by_as(Path::new(LISTED_BY_AT), armed::ROOT);
    let said = tokio::task::spawn_blocking(read).await;
    taken(
        armed,
        said.unwrap_or_else(|error| ListedBy::Untaken(error.to_string())),
    )
}
