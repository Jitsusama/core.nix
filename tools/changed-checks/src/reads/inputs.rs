//! Which flake inputs a change to `flake.lock` moved, so it reaches only
//! the checks that read one, rather than every check.
//!
//! A lock change reached every check, so on 30 November a bump of
//! mycelium alone had each gate and keep evaluate all 1,317 of core's
//! checks, and the keeper copied no check's reads forward. Counted by
//! closure, 72 to 141 of them hold a mycelium derivation. A trace sees each
//! input an evaluation reads by the store path its source sits at, since
//! using any of a flake reads its `flake.nix` there. An input that isn't
//! a flake (`flake = false`, as neovim-pi and qmk are) may be used only as
//! a path no evaluation opens, so a lock moving one reaches every check.
//! The lock gives each input's source by its NAR hash, and Nix puts a
//! source with that hash at one store path, which `nix-store
//! --print-fixed-path` says.
//!
//! A lock that moved anything but where inputs are locked (an input added
//! or removed, another followed, the root's inputs or its version) reaches
//! every check, as does one a side can't be read of. So does one whose
//! moved input names no NAR hash, whose store path can't be said. A trace
//! holding a source the lock doesn't name says its paths came otherwise
//! than from the lock, so that record trusts no input it read
//! ([`trusted`]). Nor does one whose evaluation opened Nix's fetcher
//! caches ([`fetched`]): an input not yet in the store may be read from
//! there, not from its source's store path, so the trace misses it.
//!
//! A check reading `flake.lock`'s bytes itself, as `builtins.readFile`,
//! isn't reached by a lock moving only inputs, since every evaluation
//! reads the lock and so its read says nothing. None does today: the one
//! such read, rules-here's default nixpkgs, is one its check overrides.

use std::collections::BTreeSet;

use serde_json::Value;

use super::touched::LOCK;

/// The name Nix gives a flake input's source in the store.
const NAMED: &str = "source";

/// Where the store is, as a path a trace names under it begins.
const STORE: &str = "/nix/store/";

/// The store's hashes are this long.
const HASH: usize = 32;

/// The store path of each input's source `line`, a line of a trace, names,
/// but `own`, the flake's own source.
pub fn sources_in<'a>(line: &'a str, own: &'a str) -> impl Iterator<Item = String> + 'a {
    line.match_indices(STORE).filter_map(move |(at, _)| {
        let rest = &line[at + STORE.len()..];
        let end = rest.find(['/', '"', '>']).unwrap_or(rest.len());
        let name = &rest[..end];
        let hashed = name.get(..HASH)?;
        let is_hash = hashed
            .chars()
            .all(|character| character.is_ascii_lowercase() || character.is_ascii_digit());
        let path = format!("{STORE}{name}");
        (is_hash && name.get(HASH..) == Some(&format!("-{NAMED}")[..]) && path != own)
            .then_some(path)
    })
}

/// The inputs a trace read, `read`, kept only when each is one the lock
/// names, `known` by its source's store path: one it doesn't name says the
/// paths were worked out otherwise than Nix does, so none can be trusted.
/// Nor can none read at all, since every check reads nixpkgs: Nix read them
/// by some other path than their sources', which the trace didn't follow.
pub fn trusted(
    read: BTreeSet<String>,
    known: Option<&BTreeSet<String>>,
) -> Option<BTreeSet<String>> {
    known
        .is_some_and(|known| !read.is_empty() && read.is_subset(known))
        .then_some(read)
}

/// Where Nix keeps what it fetched apart from the store: github and
/// tarball inputs in `tarball-cache`, git ones in `gitv3`. Matched by the
/// folder's own name, since the cache folder holding it may be
/// `$XDG_CACHE_HOME/nix` or `$NIX_CACHE_HOME`.
const FETCHED: [&str; 2] = ["/tarball-cache", "/gitv3/"];

/// Whether a trace's `line` opened one of Nix's fetcher caches, as an
/// evaluation fetching an input not yet in the store does.
pub fn fetched(line: &str) -> bool {
    FETCHED.iter().any(|cache| line.contains(cache))
}

/// What a change to the lock moved, from `before`'s text to `after`'s: the
/// store path of each moved input's source before it, or nothing when the
/// change reaches every check.
pub fn moved(
    before: &str,
    after: &str,
    stored: &dyn Fn(&str) -> Option<String>,
) -> Option<BTreeSet<String>> {
    let (before, after) = (nodes(before)?, nodes(after)?);
    if before.0 != after.0 || !before.1.keys().eq(after.1.keys()) {
        return None;
    }
    let mut moved = BTreeSet::new();
    for (name, was) in &before.1 {
        let now = &after.1[name];
        if without_locked(was) != without_locked(now) {
            return None;
        }
        if was.get("locked") != now.get("locked") {
            if !is_flake(was) {
                return None;
            }
            moved.insert(stored(narred(was)?)?);
        }
    }
    Some(moved)
}

/// The store path of every input's source the lock at `text` names, or
/// nothing when one can't be said.
pub fn known(text: &str, stored: &dyn Fn(&str) -> Option<String>) -> Option<BTreeSet<String>> {
    let (_, nodes) = nodes(text)?;
    nodes
        .values()
        .filter(|node| node.get("locked").is_some())
        .map(|node| stored(narred(node)?))
        .collect()
}

/// The store path of every input's source the lock in `source`, a flake's
/// own source, names, or nothing when one can't be said.
pub fn known_at(source: &str) -> Option<BTreeSet<String>> {
    // A lock that can't be read knows no input, so none read is trusted.
    let placed = std::fs::read_to_string(std::path::Path::new(source).join(LOCK))
        .ok()
        .and_then(|text| known(&text, &stored));
    // Each record then keeps no inputs, and every lock bump costs every
    // check again, which nothing else would say.
    if placed.is_none() {
        eprintln!(
            "changed-checks: couldn't place every input {source}/{LOCK} names, so no record \
             keeps the inputs it read, and a lock moving any reaches every check"
        );
    }
    placed
}

/// Why a trace's inputs, `read` of the `known`, weren't trusted, when
/// they weren't and the lock was read, as [`trusted`] judges.
pub fn distrusted(
    read: &BTreeSet<String>,
    known: Option<&BTreeSet<String>>,
    fetched: bool,
) -> Option<&'static str> {
    let known = known?;
    if fetched {
        Some("its evaluation opened Nix's fetcher caches")
    } else if read.is_empty() {
        Some("its evaluation read no input's source")
    } else {
        (!read.is_subset(known)).then_some("it read a source the lock doesn't name")
    }
}

/// Say, once a run, why a record keeps no inputs, since every record
/// losing them makes every lock bump reach each check again unseen, and a
/// line for each of 1,317 checks would bury the rest.
pub fn say_distrusted(why: &str) {
    static SAID: std::sync::Once = std::sync::Once::new();
    SAID.call_once(|| {
        eprintln!(
            "changed-checks: a record keeps no inputs, since {why}, so a lock moving any \
             reaches it (said for the first such record alone)"
        );
    });
}

/// What the change from `base` to `to`, a commit or, when none, the
/// working tree at `root`, moved in the lock, as [`moved`] says.
pub fn moved_since(root: &str, base: &str, to: Option<&str>) -> Option<BTreeSet<String>> {
    let at = |commit: &str| {
        let named = format!("{commit}:{LOCK}");
        crate::run("git", &["-C", root, "show", &named]).ok()
    };
    let after = match to {
        Some(to) => at(to)?,
        // A lock gone or unreadable says nothing moved alone, so the
        // change reaches every check.
        None => std::fs::read_to_string(std::path::Path::new(root).join(LOCK)).ok()?,
    };
    moved(&at(base)?, &after, &stored)
}

/// Where Nix puts a source whose NAR hash is `hash`, as `nix-store` says.
pub fn stored(hash: &str) -> Option<String> {
    let asked = ["--print-fixed-path", "--recursive", "sha256", hash, NAMED];
    crate::run("nix-store", &asked)
        .ok()
        .filter(|path| path.starts_with(STORE))
}

/// A lock's root and version, and its nodes by name.
type Nodes = ((Value, Value), serde_json::Map<String, Value>);

/// What the lock at `text` holds, or nothing when it can't be read.
fn nodes(text: &str) -> Option<Nodes> {
    let lock: Value = serde_json::from_str(text).ok()?;
    let nodes = lock.get("nodes")?.as_object()?.clone();
    Some((
        (lock.get("root")?.clone(), lock.get("version")?.clone()),
        nodes,
    ))
}

/// A node less where it's locked: what it follows, how it's named and
/// where it was asked for from. A changed `original` alone reaches every
/// check, since Nix locks such an input afresh, to wherever it now says.
fn without_locked(node: &Value) -> Value {
    let mut node = node.clone();
    if let Some(node) = node.as_object_mut() {
        node.remove("locked");
    }
    node
}

/// Whether a node is a flake, which a lock says otherwise of as
/// `"flake": false`.
fn is_flake(node: &Value) -> bool {
    node.get("flake") != Some(&Value::Bool(false))
}

/// The NAR hash a node is locked to.
fn narred(node: &Value) -> Option<&str> {
    node.get("locked")?.get("narHash")?.as_str()
}

#[cfg(test)]
mod tests;
