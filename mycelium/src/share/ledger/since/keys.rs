//! What moved under the keys of one of a ledger's maps between two
//! keeps, and how a read makes it in the map again.

use std::collections::BTreeMap;

use super::super::part::{Columns, Part};
use super::super::stretches::Stretches;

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

/// What moved from the map `was` to the map `is`: what differs lies
/// in the stretches the two don't both hold ([`Stretches::apart`]),
/// and those are walked once together in their keys' order, so a
/// key is looked up in neither and a stretch both hold is passed by.
fn moved<V: Clone + PartialEq>(was: &Stretches<V>, is: &Stretches<V>) -> Keys<V> {
    #[cfg(test)]
    let walked = was.apart(is).count() + is.apart(was).count();
    #[cfg(test)]
    COMPARED.with(|compared| compared.set(compared.get() + walked));
    let mut moved = Keys::new();
    let mut before = was.apart(is).peekable();
    for (key, held) in is.apart(was) {
        while let Some((gone, _)) = before.next_if(|(gone, _)| *gone < key) {
            moved.insert(gone.clone(), None);
        }
        let stood = before.next_if(|(same, _)| *same == key);
        if stood.is_none_or(|(_, stood)| stood != held) {
            moved.insert(key.clone(), Some(held.clone()));
        }
    }
    for (gone, _) in before {
        moved.insert(gone.clone(), None);
    }
    moved
}

/// What moved from the part `was` to the part `is`: nothing where
/// the two are one in memory, as each part is that a ledger's holder
/// didn't change, so a keep compares only what its holder changed.
pub(super) fn moved_part<V: Clone + PartialEq>(
    was: &Part<Stretches<V>>,
    is: &Part<Stretches<V>>,
) -> Keys<V> {
    if was.same(is) {
        Keys::new()
    } else {
        moved(was, is)
    }
}

/// What moved from `was` to `is`, each kept by machine and then by
/// key. A machine that `was` never held is named even holding
/// nothing, since a ledger tells one so kept from one it never heard.
/// A map the two hold as one in memory moved nothing, nor did a
/// machine's column of it that they hold so.
pub(super) fn moved_deep<V: Clone + PartialEq>(was: &Columns<V>, is: &Columns<V>) -> Deep<V> {
    let mut deep = Deep::new();
    if was.same(is) {
        return deep;
    }
    let none = Stretches::new();
    for (machine, held) in is {
        if was.same_column(is, machine) {
            continue;
        }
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
fn lay<V: Clone>(map: &mut Stretches<V>, moved: Keys<V>) {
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
pub(super) fn lay_part<V: Clone>(part: &mut Part<Stretches<V>>, moved: Keys<V>) {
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
