//! What a node reads of its file of arrangements as it starts, and
//! what its log then says of it: which entries it left out, by their
//! place in the list; that the file lists more than the node keeps;
//! and how many stand to post, for which authors, so one laid in the
//! file by no press shows in the log.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;
use std::path::Path;

use serde_json::value::RawValue;

use super::MOST;
use crate::record::arrangement::{Arrangement, Key};

/// The most places, or authors, one line of the log names.
const NAMED: usize = 16;

/// What `said`, the entries `file` lists, say was arranged, and
/// whether any of them was left out. Each is read from its own text,
/// so one that says a field twice is none, as the type reads any. Of
/// two by one key the one that replaces the other stands, and the
/// other, which read, isn't counted with those that didn't: the log
/// says each kind apart, by its place in the list.
pub(super) fn read(file: &Path, said: &[Box<RawValue>]) -> (BTreeMap<Key, Arrangement>, bool) {
    let mut held = BTreeMap::new();
    let mut places: BTreeMap<Key, usize> = BTreeMap::new();
    let (mut unread, mut shared) = (Vec::new(), Vec::new());
    for (place, entry) in (1_usize..).zip(said) {
        let Ok(one) = serde_json::from_str::<Arrangement>(entry.get()) else {
            unread.push(place);
            continue;
        };
        let key = one.key();
        if held.get(&key).is_some_and(|held| !one.replaces(held)) {
            shared.push(place);
            continue;
        }
        shared.extend(places.insert(key.clone(), place));
        held.insert(key, one);
    }
    shared.sort_unstable();
    let file = file.display();
    if !unread.is_empty() {
        said!(
            "{file} holds {} entries that read as no arrangement with an author for a \
             repository of their own; each is left out, and it covers nothing: counted \
             from one, the list's {}",
            unread.len(),
            named(&unread)
        );
    }
    if !shared.is_empty() {
        said!(
            "{file} holds {} entries by the key of another it lists, which stands in their \
             place; each is left out: counted from one, the list's {}",
            shared.len(),
            named(&shared)
        );
    }
    if held.len() > MOST {
        said!(
            "{file} lists {} arrangements, more than the {MOST} this node keeps; as each is \
             made, ended ones go until {MOST} are kept or none is ended",
            held.len()
        );
    }
    let posting = held.iter().filter(|(_, one)| one.posts());
    let authors: BTreeSet<String> = posting
        .clone()
        .map(|((_, host, author, _), _)| format!("{author} at {host}"))
        .collect();
    let posts = posting.count();
    if posts > 0 {
        let authors: Vec<String> = authors.into_iter().collect();
        said!(
            "{file} holds {posts} arrangements that stand to post, for {}",
            named(&authors)
        );
    }
    (held, !unread.is_empty() || !shared.is_empty())
}

/// The first [`NAMED`] of `all`, commas between them, and how many
/// more there are.
fn named<One: Display>(all: &[One]) -> String {
    let first: Vec<String> = all.iter().take(NAMED).map(One::to_string).collect();
    let named = first.join(", ");
    match all.len().saturating_sub(NAMED) {
        0 => named,
        more => format!("{named} and {more} more"),
    }
}
