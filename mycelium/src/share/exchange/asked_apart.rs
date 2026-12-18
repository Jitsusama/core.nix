//! What one link keeps of a quest's files that wait their turn to
//! be asked for: a place for each, and the hash the other end named
//! it under. A stand-in, which keeps every one put and lets none
//! go, for the cases of what a link lets go to stand on.

use std::collections::{BTreeMap, BTreeSet};

use super::in_handover;

/// The files of one quest that wait, each under its place, its
/// handover's apart from the rest.
#[derive(Debug, Default)]
struct Order {
    /// The handover's files, each under its place.
    carried: BTreeSet<(u64, String)>,
    /// Every other file, each under its place.
    rest: BTreeSet<(u64, String)>,
}

/// What a link keeps of one quest's files that wait their turn to
/// be asked for.
#[derive(Debug, Default)]
pub(super) struct Waits {
    /// The hash the other end named each under, by its key.
    named: BTreeMap<String, String>,
    /// The place of each.
    order: Order,
}

impl Waits {
    /// Keeps that the other end named file `key` under `hash`, at
    /// `place`.
    pub(super) fn put(
        &mut self,
        (place, key): (u64, &str),
        hash: Option<&String>,
        _queued: Option<&BTreeSet<String>>,
    ) {
        let among = if in_handover(key) {
            &mut self.order.carried
        } else {
            &mut self.order.rest
        };
        among.insert((place, key.to_owned()));
        if let Some(hash) = hash {
            self.named.insert(key.to_owned(), hash.clone());
        }
    }

    /// Takes the next of `queued` to ask of the other end, the first
    /// by name, with the hash the other end named it under.
    pub(super) fn take(
        &mut self,
        queued: &mut BTreeSet<String>,
        _handover: bool,
    ) -> Option<(String, Option<String>)> {
        let key = queued.pop_first()?;
        let named = self.named.get(&key).cloned();
        Some((key, named))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::super::{ASKED_AT_ONCE, HANDOVER};
    use super::Waits;

    /// The keys of twice `count` files, named by twos: a text of a
    /// quest's record, then a file of its handover.
    fn keys(count: usize) -> Vec<String> {
        let pair = |nth: usize| {
            let text = format!("record/attachments/text-{nth:03}.md");
            [text, format!("scratch/{HANDOVER}/note-{nth:03}.md")]
        };
        (0..count).flat_map(pair).collect()
    }

    /// The files `waits` keeps a place of, the handover's first.
    fn placed_in(waits: &Waits) -> Vec<&String> {
        let order = &waits.order;
        let places = order.carried.iter().chain(&order.rest);
        places.map(|(_, key)| key).collect()
    }

    // What a link keeps of a quest's files that wait stands for as
    // long as the link does, and a node holds as much for each quest
    // each of its links waits on: a place and a hash kept of every
    // file ever named would grow with each that left the queue
    // unasked, in a node that is held to a bound on its memory.
    #[test]
    fn a_link_keeps_of_no_more_files_than_twice_those_that_wait_or_twice_those_asked_at_once() {
        let (mut waits, mut queued) = (Waits::default(), BTreeSet::new());
        let hash = "named".to_owned();
        let keys = keys(20 * ASKED_AT_ONCE);
        for (place, named) in (0_u64..).zip(keys.chunks(ASKED_AT_ONCE)) {
            for (nth, key) in named.iter().enumerate() {
                let most = 2 * queued.len().max(ASKED_AT_ONCE);
                waits.put((place, key.as_str()), Some(&hash), Some(&queued));
                let kept = (placed_in(&waits).len(), waits.named.len());
                assert!(
                    kept.0 <= most && kept.1 <= most,
                    "with {} waiting, {kept:?} places and hashes are kept: more than {most}",
                    queued.len()
                );
                // Of each eight named, a text and a file of the
                // handover wait on, and six leave the queue unasked.
                if nth < 2 {
                    queued.insert(key.clone());
                }
            }
        }
    }

    #[test]
    fn a_file_that_left_the_queue_unasked_is_let_go_once_such_are_twice_those_asked_at_once() {
        let (mut waits, queued) = (Waits::default(), BTreeSet::new());
        let hash = "named".to_owned();
        for key in keys(ASKED_AT_ONCE) {
            waits.put((0, key.as_str()), Some(&hash), Some(&queued));
        }
        let last = "record/attachments/last.md";
        waits.put((0, last), Some(&hash), Some(&queued));
        assert_eq!(
            placed_in(&waits),
            [last],
            "a place is kept of the file named last alone"
        );
        assert_eq!(
            waits.named.keys().collect::<Vec<_>>(),
            [last],
            "and the hash it was named under alone"
        );
    }

    // A quest whose files were all asked or left its queue has none
    // that wait, and its link asks more of it only as the other end
    // names a file again.
    #[test]
    fn a_link_keeps_nothing_of_a_quests_files_once_none_of_them_waits() {
        let (mut waits, mut queued) = (Waits::default(), BTreeSet::new());
        let hash = "named".to_owned();
        // Of each two named, the text waits and the handover's file
        // leaves the queue unasked.
        for named in keys(ASKED_AT_ONCE / 2).chunks(2) {
            for key in named {
                waits.put((0, key.as_str()), Some(&hash), Some(&queued));
            }
            queued.extend(named.first().cloned());
        }
        let mut asked = 0;
        while waits.take(&mut queued, false).is_some() {
            asked += 1;
        }
        assert_eq!(
            asked,
            ASKED_AT_ONCE / 2,
            "the control: each text that waits is asked"
        );
        assert!(
            placed_in(&waits).is_empty() && waits.named.is_empty(),
            "nothing is kept of a quest none of whose files waits: {waits:?}"
        );
    }
}
