//! What moved under the keys of one of a ledger's maps between two
//! keeps, and how a read makes it in the map again.

use std::collections::BTreeMap;

use super::super::part::{Columns, Part};

/// What moved under each key of one of a ledger's maps: what the key
/// now holds, or nothing where it went.
pub(super) type Keys<V> = BTreeMap<String, Option<V>>;

/// What moved in a map of a ledger kept by machine and then by key:
/// each key that moved under a machine, or nothing where the machine
/// went whole.
pub(super) type Deep<V> = BTreeMap<String, Option<Keys<V>>>;

#[cfg(test)]
thread_local! {
    /// How many keys this thread has had two maps compared by, so a
    /// test can tell a keep that compares a map from one that passes
    /// it by.
    static COMPARED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many keys this thread has had two maps compared by.
#[cfg(test)]
pub(in crate::share::ledger) fn compared_here() -> usize {
    COMPARED.with(std::cell::Cell::get)
}

/// What moved from the map `was` to the map `is`.
pub(super) fn moved<V: Clone + PartialEq>(
    was: &BTreeMap<String, V>,
    is: &BTreeMap<String, V>,
) -> Keys<V> {
    #[cfg(test)]
    COMPARED.with(|compared| compared.set(compared.get() + was.len() + is.len()));
    let mut moved = Keys::new();
    for (key, held) in is {
        if was.get(key) != Some(held) {
            moved.insert(key.clone(), Some(held.clone()));
        }
    }
    for key in was.keys() {
        if !is.contains_key(key) {
            moved.insert(key.clone(), None);
        }
    }
    moved
}

/// What moved from `was` to `is`, each kept by machine and then by
/// key. A machine that `was` never held is named even holding
/// nothing, since a ledger tells one so kept from one it never heard.
pub(super) fn moved_deep<V: Clone + PartialEq>(was: &Columns<V>, is: &Columns<V>) -> Deep<V> {
    let mut deep = Deep::new();
    let none = BTreeMap::new();
    for (machine, held) in is {
        let before = was.get(machine);
        let within = moved(before.unwrap_or(&none), held);
        if before.is_none() || !within.is_empty() {
            deep.insert(machine.clone(), Some(within));
        }
    }
    for machine in was.keys() {
        if !is.contains_key(machine) {
            deep.insert(machine.clone(), None);
        }
    }
    deep
}

/// Makes in `map` what `moved` says moved in it.
fn lay<V>(map: &mut BTreeMap<String, V>, moved: Keys<V>) {
    for (key, held) in moved {
        if let Some(held) = held {
            map.insert(key, held);
        } else {
            map.remove(&key);
        }
    }
}

/// Makes in `part` what `moved` says moved in it: one that nothing
/// moved in is left the part of every ledger that holds it.
pub(super) fn lay_part<V: Clone>(part: &mut Part<BTreeMap<String, V>>, moved: Keys<V>) {
    if !moved.is_empty() {
        lay(part, moved);
    }
}

/// Makes in `map`, kept by machine and then by key, what `moved`
/// says moved in it.
pub(super) fn lay_deep<V: Clone>(map: &mut Columns<V>, moved: Deep<V>) {
    for (machine, keys) in moved {
        if let Some(keys) = keys {
            lay(map.entry(machine).or_default(), keys);
        } else {
            map.remove(&machine);
        }
    }
}
