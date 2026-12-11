//! Who owns each root no kind names, told by the shape of its link's
//! path alone: the quest whose id the path names, else the tree it
//! lies under, else the link's own folder, at five parts of its path
//! at the most. So the roots nobody declared are said by a few owners
//! that can each be asked what they are for, where root by root an
//! owner of a thousand links that share their paths reads as a
//! thousand that keep nothing alone. A machine's guard knows no
//! account's quests, so whether an owner has ended is the account's to
//! say (`crate::cli::store`).

use super::{Holder, Store, larger, reach};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::ErrorKind;
use std::path::Path;

/// What a link's path says its owner is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    /// A quest, by its id: its scratch and what it built.
    Quest,
    /// A tree, by its folder: a checkout cut to work in.
    Tree,
    /// The folder the link lies in, cut where it lies deeper.
    Folder,
}

/// One owner of roots no kind names. Its holder's name is a quest's
/// id, a tree's folder or a folder's path; alone it keeps what no kind
/// and no other owner keeps.
#[derive(Clone, Debug, PartialEq)]
pub struct Owner {
    pub shape: Shape,
    pub held: Holder,
}

/// How many parts of a link's folder name its owner at the most: at
/// five, an account's own folders three deep are each an owner, as
/// `.local/state/NAME` under a home is, and a tool's links below that
/// are one owner's however it sorts them.
const PARTS: usize = 5;

/// The folder that holds every quest's scratch, by its name: straight
/// under it a quest's short id names it, where anywhere else six
/// letters and digits are any folder's name.
const WORKSPACES: &str = "quest-workspace";

/// Whether `part` is `count` of the digits and capitals an id is of.
fn of_an_id(part: &str, count: usize) -> bool {
    let letter = |letter: u8| letter.is_ascii_digit() || letter.is_ascii_uppercase();
    part.len() == count && part.bytes().all(letter)
}

/// Whether `part` is a quest's whole id, as `QEST-20261023-Y2YBTS`.
fn quest(part: &str) -> bool {
    let Some((day, short)) = part
        .strip_prefix("QEST-")
        .and_then(|rest| rest.split_once('-'))
    else {
        return false;
    };
    day.len() == 8 && day.bytes().all(|digit| digit.is_ascii_digit()) && of_an_id(short, 6)
}

/// The owner of the root at `link`, as its path alone says it: its
/// shape, and the quest's id, the tree's folder or the link's folder.
#[must_use]
pub fn owner(link: &str) -> (Shape, String) {
    let parts: Vec<&str> = link.split('/').filter(|part| !part.is_empty()).collect();
    let short = |at: usize| at > 0 && parts[at - 1] == WORKSPACES && of_an_id(parts[at], 6);
    if let Some(at) = (0..parts.len()).find(|&at| quest(parts[at]) || short(at)) {
        return (Shape::Quest, parts[at].to_owned());
    }
    // The link's own name is no folder's.
    let folders = &parts[..parts.len().saturating_sub(1)];
    let under = |parts: &[&str]| format!("/{}", parts.join("/"));
    // A tree is the folder straight under one named for trees, with
    // the link somewhere below it.
    let tree = folders.iter().position(|part| *part == "trees");
    if let Some(at) = tree.filter(|at| at + 1 < folders.len()) {
        return (Shape::Tree, under(&folders[..at + 2]));
    }
    (Shape::Folder, under(&folders[..folders.len().min(PARTS)]))
}

/// What each of `groups` keeps alone and in all: a group is the paths
/// its roots name and whether more than one root of its kind names
/// them, which leaves it nothing alone. Alone is what no kind keeps,
/// `holders` saying which kinds keep each path with `other` these
/// roots' own place among them, and no other group reaches. None once
/// `stop` says so, asked before each group's walk.
fn sums(
    store: &Store,
    groups: &[(Vec<u32>, bool)],
    holders: &[u64],
    other: usize,
    stop: &dyn Fn() -> bool,
) -> Option<Vec<(u64, u64)>> {
    // For each path: the last group that reached it, and whether more
    // than one did.
    let mut last = vec![usize::MAX; store.paths.len()];
    let mut many = vec![false; store.paths.len()];
    let mut whole = vec![0u64; groups.len()];
    for (group, (from, shared)) in groups.iter().enumerate() {
        if stop() {
            return None;
        }
        reach(store, from, |place| {
            let at = place as usize;
            if last[at] == group {
                return false;
            }
            many[at] = *shared || last[at] != usize::MAX;
            last[at] = group;
            whole[group] += store.paths[at].size.unwrap_or_default();
            true
        });
    }
    let mut alone = vec![0u64; groups.len()];
    for (at, path) in store.paths.iter().enumerate() {
        if last[at] != usize::MAX && !many[at] && holders[at] == 1u64 << other {
            alone[last[at]] += path.size.unwrap_or_default();
        }
    }
    Some(alone.into_iter().zip(whole).collect())
}

/// Each of `lone`, the roots no kind names, as a holder of its own:
/// alone it keeps what no kind and no other such root keeps. A path
/// many of them name is walked once, so the links an account makes to
/// one path cost one walk; none once `stop` says so.
pub(super) fn others(
    store: &Store,
    lone: &[(&str, u32)],
    holders: &[u64],
    other: usize,
    stop: &dyn Fn() -> bool,
) -> Option<Vec<Holder>> {
    // Each path these roots name, once, and whether many name it.
    let mut named: HashMap<u32, usize> = HashMap::new();
    let mut starts: Vec<(Vec<u32>, bool)> = Vec::new();
    for (_, place) in lone {
        let next = starts.len();
        let at = *named.entry(*place).or_insert(next);
        if at == next {
            starts.push((vec![*place], false));
        } else {
            starts[at].1 = true;
        }
    }
    let sums = sums(store, &starts, holders, other, stop)?;
    let mut held: Vec<Holder> = lone
        .iter()
        .map(|(link, place)| {
            let (alone, whole) = sums[named[place]];
            Holder {
                name: (*link).to_owned(),
                roots: 1,
                alone,
                shared: whole - alone,
            }
        })
        .collect();
    held.sort_by(larger);
    Some(held)
}

/// The owners of `lone`, the roots no kind names, each with all its
/// roots as one holder: alone it keeps what no kind and no other owner
/// keeps, so links that share their paths among themselves are said by
/// what they keep together. An owner is walked once; none once `stop`
/// says so.
pub(super) fn owners(
    store: &Store,
    lone: &[(&str, u32)],
    holders: &[u64],
    other: usize,
    stop: &dyn Fn() -> bool,
) -> Option<Vec<Owner>> {
    let mut named: HashMap<(Shape, String), usize> = HashMap::new();
    let mut found: Vec<(Shape, String)> = Vec::new();
    let mut groups: Vec<(Vec<u32>, bool)> = Vec::new();
    for (link, place) in lone {
        let of = owner(link);
        let at = *named.entry(of.clone()).or_insert(found.len());
        if at == found.len() {
            found.push(of);
            groups.push((Vec::new(), false));
        }
        groups[at].0.push(*place);
    }
    let sums = sums(store, &groups, holders, other, stop)?;
    let mut owners: Vec<Owner> = found
        .into_iter()
        .zip(&groups)
        .zip(sums)
        .map(|(((shape, name), (roots, _)), (alone, whole))| Owner {
            shape,
            held: Holder {
                name,
                roots: roots.len(),
                alone,
                shared: whole - alone,
            },
        })
        .collect();
    owners.sort_by(|one, other| larger(&one.held, &other.held));
    Some(owners)
}

/// How many of the links in `auto`, Nix's own to the roots made
/// anywhere, name a link that is gone: such a link keeps nothing, Nix
/// lists it among no roots, and a collection takes it.
#[must_use]
pub fn gone(auto: &Path) -> usize {
    // A folder that can't be listed has no link to tell of, as on a
    // machine whose Nix keeps none there.
    let Ok(links) = std::fs::read_dir(auto) else {
        return 0;
    };
    links
        .filter_map(Result::ok)
        .filter_map(|link| std::fs::read_link(link.path()).ok())
        .filter(|named| {
            // Gone as Nix finds one: not there, or under what is no
            // folder. One that can't be looked at for another reason,
            // as in a folder shut to this account, may be there.
            let gone = [ErrorKind::NotFound, ErrorKind::NotADirectory];
            std::fs::symlink_metadata(named).is_err_and(|error| gone.contains(&error.kind()))
        })
        .count()
}
