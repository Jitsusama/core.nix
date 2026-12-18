//! The order one link asks a quest's files in: one of its own.
//!
//! Every link that hears a quest named queues the same files, asks
//! a few at once ([`super::ASKED_AT_ONCE`]) and the next as each
//! lands. Asked by name, the same files were asked of every end
//! that named the quest, in the same order, and each end sent a
//! body of nearly every one: a quest six ends named to a machine
//! holding none of it crossed there some six times over. So each
//! link asks in an order no other link here shares. A file's place
//! in it is a hash of the other end's name, the quest's id and the
//! file's key ([`place_of`]), least first: a pure function of those
//! three, the same in every build, though no two machines need
//! agree on it, since an order is one link's own at the end that
//! asks.
//!
//! A file is then asked of two ends only where one link's turn
//! comes to it while another's ask for it is on its way: a few in
//! a hundred of a large quest's, and the last few of any, which
//! every link has left. One another link laid by its turn is passed
//! over ([`super::held_already::Turns`]). A file queued without
//! being named, as an ask that lapsed and waits again, has no place
//! in the order: it is asked behind those that have, by name, as
//! the few such always were.
//!
//! What stays as it was: the quest's README is asked first, since a
//! session that starts loads its quest by it. Its handover's files
//! are asked ahead of the rest, since a session carried here waits
//! on them, but hold no more than half the asks out at once
//! ([`super::HANDOVER_AT_ONCE`]): a handover is never swept, and
//! its backlog would else hold every turn of its quest. And the
//! asks one call gives out are said as they always were, the
//! handover's and the rest each by name in the turns their kind
//! took ([`said_in_order`]), so a quest with no more files waiting
//! than are asked at once is asked for them as it always was.
//!
//! What a link keeps of a quest's files that wait ([`Waits`]) is
//! a place and a hash for each, held to twice the files that wait,
//! or twice those asked at once where fewer wait, and to nothing
//! once none waits. A link lets it go too as it asks nothing more
//! of the quest ([`super::held_already::Left::forget`]), which no
//! case holds it to: a link that didn't would keep that much for
//! as long as it stands, and ask for every file all the same.

use std::collections::{BTreeMap, BTreeSet};

use super::{ASKED_AT_ONCE, HANDOVER, README, Say, in_handover};

/// Where file `key` of quest `id` stands in the order the link to
/// `other` asks that quest's files in: the first eight bytes of the
/// BLAKE3 hash of the three, as a number.
pub(super) fn place_of(other: &str, id: &str, key: &str) -> u64 {
    let hash = blake3::hash(format!("{other}/{id}/{key}").as_bytes());
    let first = hash.as_bytes().first_chunk::<8>();
    first.map_or(0, |first| u64::from_be_bytes(*first))
}

/// The keys every file of a quest's handover lies between: the
/// first that could be one, and the first past them all, as `0`
/// follows `/`.
fn handover_keys() -> (String, String) {
    let from = format!("scratch/{HANDOVER}/");
    (from, format!("scratch/{HANDOVER}0"))
}

/// The files of one quest that wait their turn on one link, in the
/// order that link asks them ([`place_of`]), its handover's apart
/// from the rest. A file takes its place as the other end names it
/// ([`Self::put`]). One queued any other way, as an ask that lapsed
/// and waits again, has none: it is asked once those in order have
/// all had their turn, by name among its like ([`Self::take`]), so
/// it waits behind them. One that left the queue unasked is let go
/// as its turn comes, and each such is once they are as many as
/// the files that wait ([`Self::put`]), so this holds a place for
/// no more than twice those, or than twice the few asked at once
/// where fewer wait.
#[derive(Debug, Default)]
struct Order {
    /// The handover's files, each under its place.
    carried: BTreeSet<(u64, String)>,
    /// Every other file but the README, each under its place.
    rest: BTreeSet<(u64, String)>,
}

impl Order {
    /// Puts file `key` at `place`, as it joins `queued`, the files
    /// of its quest that wait already. The README has no place: it
    /// is asked first. Where the order holds twice the files that
    /// wait, and twice those asked at once, half of it or more is
    /// of files that left the queue unasked, and each of those is
    /// let go.
    fn put(&mut self, place: u64, key: &str, queued: Option<&BTreeSet<String>>) {
        if key == README {
            return;
        }
        let waiting = queued.map_or(0, BTreeSet::len);
        if self.carried.len() + self.rest.len() >= 2 * waiting.max(ASKED_AT_ONCE) {
            let waits =
                |(_, key): &(u64, String)| queued.is_some_and(|queued| queued.contains(key));
            self.carried.retain(waits);
            self.rest.retain(waits);
        }
        let among = if in_handover(key) {
            &mut self.carried
        } else {
            &mut self.rest
        };
        among.insert((place, key.to_owned()));
    }

    /// Takes the next of `queued` to ask of the other end: the
    /// quest's README; then, where `handover` says fewer of its
    /// handover's files are asked than go ahead of the rest, the
    /// next of its handover ([`in_handover`]) and, with none, the
    /// next of the rest; otherwise the next of the rest and, with
    /// none, the handover's, so no turn stands free while a file
    /// waits. The next of either is the one at the least place
    /// ([`Self::put`]) that `queued` still holds, and where none in
    /// order is left, the first of them by name.
    fn take(&mut self, queued: &mut BTreeSet<String>, handover: bool) -> Option<String> {
        if queued.remove(README) {
            return Some(README.to_owned());
        }
        let key = if handover {
            let carried = self.next_carried(queued);
            carried.or_else(|| self.next_of_rest(queued))
        } else {
            let other = self.next_of_rest(queued);
            other.or_else(|| self.next_carried(queued))
        }?;
        queued.remove(&key);
        Some(key)
    }

    /// The next of the handover's files that `queued` holds: the
    /// one at the least place and, with none in order, the first
    /// by name.
    fn next_carried(&mut self, queued: &BTreeSet<String>) -> Option<String> {
        least_of(&mut self.carried, queued).or_else(|| {
            let (from, past) = handover_keys();
            queued.range(from..past).next().cloned()
        })
    }

    /// The next of the files that are none of the handover's that
    /// `queued` holds: the one at the least place and, with none
    /// in order, the first by name.
    fn next_of_rest(&mut self, queued: &BTreeSet<String>) -> Option<String> {
        least_of(&mut self.rest, queued).or_else(|| {
            let (from, past) = handover_keys();
            let mut unplaced = queued.range(..from).chain(queued.range(past..));
            unplaced.next().cloned()
        })
    }
}

/// Takes from `order` the file at its least place that `queued`
/// still holds, and each before it, which waits no longer.
fn least_of(order: &mut BTreeSet<(u64, String)>, queued: &BTreeSet<String>) -> Option<String> {
    while let Some((_, key)) = order.pop_first() {
        if queued.contains(&key) {
            return Some(key);
        }
    }
    None
}

/// What a link keeps of one quest's files that wait their turn to
/// be asked for.
#[derive(Debug, Default)]
pub(super) struct Waits {
    /// The hash the other end named each under as it was queued
    /// ([`super::Exchange::named_as`]), by its key, until its turn
    /// comes ([`Self::take`]). This machine's ledger keeps no end's
    /// word of a file this end lacks, so nothing else says, once
    /// another link has brought the file, whether it is the text
    /// that end holds.
    named: BTreeMap<String, String>,
    /// The order this link asks them in.
    order: Order,
}

impl Waits {
    /// Keeps that the other end named file `key` under `hash`, at
    /// `place` in this link's order, as it joins `queued`, the
    /// files of its quest that wait already. A hash kept of a file
    /// that left the queue unasked is let go once as many are kept
    /// as twice the files that wait, as its place is
    /// ([`Order::put`]), so neither grows past that.
    pub(super) fn put(
        &mut self,
        (place, key): (u64, &str),
        hash: Option<&String>,
        queued: Option<&BTreeSet<String>>,
    ) {
        let waiting = queued.map_or(0, BTreeSet::len);
        if self.named.len() >= 2 * waiting.max(ASKED_AT_ONCE) {
            let waits = |key: &String| queued.is_some_and(|queued| queued.contains(key));
            self.named.retain(|key, _| waits(key));
        }
        self.order.put(place, key, queued);
        if let Some(hash) = hash {
            self.named.insert(key.to_owned(), hash.clone());
        }
    }

    /// Takes the next of `queued` to ask of the other end, in this
    /// link's order ([`Order::take`]), the handover's first where
    /// `handover` says so, with the hash the other end named it
    /// under. Once none of `queued` is left, nothing is kept of
    /// the quest's files that waited.
    pub(super) fn take(
        &mut self,
        queued: &mut BTreeSet<String>,
        handover: bool,
    ) -> Option<(String, Option<String>)> {
        let next = self.order.take(queued, handover);
        let named = next.as_ref().and_then(|key| self.named.remove(key));
        if queued.is_empty() {
            *self = Self::default();
        }
        Some((next?, named))
    }
}

/// Whether `say` asks for a file of a handover or for one of the
/// rest, where it asks for a file that is not the README.
fn asks_carried(say: &Say) -> Option<bool> {
    match say {
        Say::Want { file, .. } if file != README => Some(in_handover(file)),
        // The README keeps its turn, the first, and no other word
        // is an ask.
        _ => None,
    }
}

/// The file `say` asks for.
fn file_of(say: &Say) -> &str {
    match say {
        Say::Want { file, .. } => file,
        _ => "",
    }
}

/// Puts `wants`, the asks one call gives out, in the order they
/// were always said in: each turn stays its kind's, the handover's
/// or the rest's, and the files of a kind are said by name in the
/// turns that kind took. Which files a call asks for is the link's
/// own order's to say ([`Waits::take`]); how they are said is not,
/// so the other end reads its disk by name within a call, and a
/// quest asked whole in one call is asked as before.
pub(super) fn said_in_order(wants: &mut [Say]) {
    for carried in [true, false] {
        let of_kind = |say: &Say| asks_carried(say) == Some(carried);
        let mut by_name: Vec<Say> = wants.iter().filter(|say| of_kind(say)).cloned().collect();
        by_name.sort_by(|one, two| file_of(one).cmp(file_of(two)));
        let turns = wants.iter_mut().filter(|say| of_kind(say));
        for (turn, say) in turns.zip(by_name) {
            *turn = say;
        }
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
