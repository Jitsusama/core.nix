//! The machines another node says it cordons, as this node believes
//! them: a node that stops and starts machines says in its own
//! machine's record which machines it means to empty
//! ([`facts::StopsAndStarts::cordons`]), and each node that hears it
//! gives those machines the cordon's mark beside what its own taints
//! file and cordons give ([`super::Demand::tainted_among`]), so new
//! work is turned from a machine by every node that places it and not
//! by the one that empties it alone.
//!
//! The word is advice, as the mark is, and is believed only where
//! three things hold. The machine named says in its own record that
//! the sayer made it, or names the sayer there as the node that
//! empties it ([`facts::Machine::emptied_by`]), so no node turns
//! work from a machine that calls the sayer neither. A link spoke of the sayer since this
//! node began, since a record outlives its node. And this node saw
//! the sayer's word of when it last looked change inside
//! [`HEARD_WITHIN`], by its own steady clock, so a node that looks no
//! more, or is gone, cordons nothing three minutes on. A machine that
//! declares nothing of itself is given no mark: one that says
//! something is read as the person's own by a carry.
//!
//! The mark only prefers not, as a node's own cordon does
//! ([`super::cordons`]).

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use jiff::Timestamp;
use tokio::time::Instant;

use super::Tainted;
use crate::declared::{Effect, Taint};
use crate::facts::{self, HEARD_WITHIN};
use crate::node::Shared;
use crate::placement::CORDONED;
use crate::store::{self, Store};

/// One node's word that it stops and starts machines, as this node
/// last saw it.
#[derive(Debug)]
struct Met {
    /// When it said it last looked.
    looked: Timestamp,
    /// When this node last saw that change, where it has.
    changed: Option<Instant>,
}

/// What this node has seen of each machine whose record says its
/// node stops and starts machines, by name, in memory alone: a node
/// that starts again meets each anew, and believes none until it
/// has seen its word change.
#[derive(Debug, Default)]
pub(super) struct Heard(Mutex<BTreeMap<String, Met>>);

impl Heard {
    /// Takes in `machines`, the others of the realm as this node's
    /// store holds them at `now`, and gives in `tainted` the cordon's
    /// mark, which only prefers not, to each of them that a node
    /// believed says it cordons, beside what it holds there: one
    /// whose own record says that node made it, or names it as its
    /// emptier, and that declares something of itself. A node is believed where `spoke` says a
    /// link spoke of it since this node began and its word of when
    /// it last looked was seen to change inside [`HEARD_WITHIN`]. A
    /// node that says the word no more, or whose record is held no
    /// more, is met anew when it says one again.
    pub(super) fn join(
        &self,
        machines: &[facts::Machine],
        spoke: impl Fn(&str) -> bool,
        now: Instant,
        tainted: &mut Tainted,
    ) {
        let mut met = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let mut before = std::mem::take(&mut *met);
        for sayer in machines {
            let Some(said) = &sayer.stops_and_starts else {
                continue;
            };
            let changed = match before.remove(&sayer.name) {
                Some(seen) if seen.looked == said.looked => seen.changed,
                Some(_) => Some(now),
                None => None,
            };
            let looked = said.looked;
            met.insert(sayer.name.clone(), Met { looked, changed });
            let looks = changed.is_some_and(|at| now.saturating_duration_since(at) < HEARD_WITHIN);
            if !looks || said.cordons.is_empty() || !spoke(&sayer.name) {
                continue;
            }
            let its = Some(sayer.name.as_str());
            let cordoned = |one: &&facts::Machine| {
                said.cordons.contains(&one.name)
                    && (one.made_by.as_deref() == its || one.emptied_by.as_deref() == its)
                    && one.declared.is_some()
            };
            for one in machines.iter().filter(cordoned) {
                let taints = tainted.entry(one.name.clone()).or_default();
                if !taints.iter().any(|taint| taint.key == CORDONED) {
                    let whose = if one.made_by.as_deref() == its {
                        "which made it"
                    } else {
                        "which it names as its emptier"
                    };
                    taints.push(Taint {
                        key: CORDONED.to_owned(),
                        effect: Effect::PreferNot,
                        why: format!("{}'s node, {whose}, empties it", sayer.name),
                    });
                }
            }
        }
    }
}

impl<S: Store> Shared<S> {
    /// `staying`, the other machines of the realm as this node's
    /// store holds them, and with them the taints this node gives
    /// each: what its taints file and its own cordons say, and the
    /// cordons of the nodes it believes ([`Heard::join`]), a node
    /// being one a link spoke of since this node began.
    pub(in crate::node) fn tainted(
        &self,
        staying: Vec<facts::Machine>,
    ) -> (Vec<facts::Machine>, Tainted) {
        let spoke = |name: &str| {
            store::last_linked(&self.store, name).is_some_and(|at| at >= self.run.began)
        };
        let tainted = self.demand.tainted_among(&staying, spoke, Instant::now());
        (staying, tainted)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::super::marked::said_nothing;
    use super::*;
    use crate::facts::{Sources, StopsAndStarts, measure};

    /// A minute, in which a node that looks looks again.
    const LOOKED_AGAIN: Duration = Duration::from_secs(60);

    /// Kestrel, whose node says it last looked `minute` minutes
    /// after three and cordons `cordons`.
    fn kestrel(minute: u8, cordons: &[&str]) -> facts::Machine {
        let looked = format!("2026-12-15T15:{minute:02}:00Z");
        let looked = looked.parse().expect("a time");
        let cordons = cordons.iter().map(|&one| one.to_owned()).collect();
        facts::Machine {
            stops_and_starts: Some(StopsAndStarts::cordoning(looked, cordons)),
            ..measure("kestrel", &Sources::nowhere())
        }
    }

    /// Harbour, which says something of itself and that `maker`
    /// made it.
    fn harbour(maker: Option<&str>) -> facts::Machine {
        facts::Machine {
            declared: Some(said_nothing()),
            made_by: maker.map(str::to_owned),
            ..measure("harbour", &Sources::nowhere())
        }
    }

    /// The taints `heard` gives harbour among `machines` at `now`,
    /// a link having spoken of each.
    fn given(heard: &Heard, machines: &[facts::Machine], now: Instant) -> Vec<Taint> {
        let mut tainted = Tainted::new();
        heard.join(machines, |_| true, now, &mut tainted);
        tainted.remove("harbour").unwrap_or_default()
    }

    // A record outlives its node, so a word met is no word that its
    // node looks: it is believed from the read at which when it
    // looked was seen to change, and for three minutes after the
    // last such read.
    #[test]
    fn a_cordon_is_believed_only_while_its_sayer_is_seen_to_look() {
        let heard = Heard::default();
        let began = Instant::now();
        let minute = LOOKED_AGAIN;
        let made = harbour(Some("kestrel"));
        let first = [kestrel(0, &["harbour"]), made.clone()];
        assert_eq!(
            given(&heard, &first, began),
            [],
            "a word met and not yet seen to change is believed"
        );
        let second = [kestrel(1, &["harbour"]), made];
        let cordon = given(&heard, &second, began + minute);
        assert_eq!(
            cordon,
            [Taint {
                key: CORDONED.to_owned(),
                effect: Effect::PreferNot,
                why: "kestrel's node, which made it, empties it".to_owned(),
            }],
            "harbour isn't given the cordon's mark, which only prefers not, once \
             kestrel's node is seen to look"
        );
        let within = began + minute + HEARD_WITHIN - Duration::from_secs(1);
        assert_eq!(
            given(&heard, &second, within).len(),
            1,
            "it lapsed inside three minutes of the last change seen"
        );
        assert_eq!(
            given(&heard, &second, began + minute + HEARD_WITHIN),
            [],
            "a word that stood unchanged for three minutes is believed still"
        );
    }

    // Our council on the change that let a node empty a machine it
    // didn't make (judge 000002, F33): such a node's cordon was
    // believed by no other node, so each went on placing work on
    // the machine it emptied.
    #[test]
    fn a_cordon_is_believed_of_a_machine_that_names_its_sayer_as_its_emptier() {
        let heard = Heard::default();
        let began = Instant::now();
        let named = facts::Machine {
            emptied_by: Some("kestrel".to_owned()),
            ..harbour(Some("osprey"))
        };
        let first = [kestrel(0, &["harbour"]), named.clone()];
        assert_eq!(
            given(&heard, &first, began),
            [],
            "a word met and not yet seen to change is believed"
        );
        let second = [kestrel(1, &["harbour"]), named];
        assert_eq!(
            given(&heard, &second, began + LOOKED_AGAIN),
            [Taint {
                key: CORDONED.to_owned(),
                effect: Effect::PreferNot,
                why: "kestrel's node, which it names as its emptier, empties it".to_owned(),
            }],
            "harbour, which osprey made, names kestrel's node as its emptier in its own \
             record, and isn't given the cordon's mark at kestrel's word"
        );
    }

    // The word is advice from the machine's maker and from no other:
    // it is believed only of a machine whose own record names the
    // sayer as its maker, only where a link spoke of the sayer since
    // this node began, and only of a machine that says something of
    // itself; and a machine cordoned already is given no second
    // mark.
    #[test]
    fn a_cordon_is_believed_only_of_a_machine_its_sayer_made_and_a_link_spoke_of() {
        let believed = |machine: facts::Machine, cordons: &[&str], spoke: bool| {
            let heard = Heard::default();
            let began = Instant::now();
            let mut tainted = Tainted::new();
            let first = [kestrel(0, cordons), machine.clone()];
            heard.join(&first, |_| spoke, began, &mut tainted);
            let second = [kestrel(1, cordons), machine];
            heard.join(&second, |_| spoke, began + LOOKED_AGAIN, &mut tainted);
            tainted.remove("harbour").unwrap_or_default().len()
        };
        let made = harbour(Some("kestrel"));
        assert_eq!(believed(made.clone(), &["harbour"], true), 1, "its maker");
        assert_eq!(
            believed(harbour(Some("osprey")), &["harbour"], true),
            0,
            "a machine another node made is cordoned by kestrel's word"
        );
        assert_eq!(
            believed(harbour(None), &["harbour"], true),
            0,
            "a machine that names no maker is cordoned by kestrel's word"
        );
        assert_eq!(
            believed(made.clone(), &["harbour"], false),
            0,
            "a record no link spoke of since this node began is believed"
        );
        assert_eq!(
            believed(made.clone(), &["tern"], true),
            0,
            "a machine kestrel doesn't name is cordoned"
        );
        let undeclared = facts::Machine {
            declared: None,
            ..made.clone()
        };
        assert_eq!(
            believed(undeclared, &["harbour"], true),
            0,
            "a machine that says nothing of itself is given a mark"
        );

        let heard = Heard::default();
        let began = Instant::now();
        let own = Taint {
            key: CORDONED.to_owned(),
            effect: Effect::PreferNot,
            why: "this node empties it".to_owned(),
        };
        let mut tainted = Tainted::from([("harbour".to_owned(), vec![own.clone()])]);
        let first = [kestrel(0, &["harbour"]), made.clone()];
        heard.join(&first, |_| true, began, &mut tainted);
        let second = [kestrel(1, &["harbour"]), made];
        heard.join(&second, |_| true, began + LOOKED_AGAIN, &mut tainted);
        assert_eq!(
            tainted.get("harbour"),
            Some(&vec![own]),
            "a machine this node cordons itself is given a second mark"
        );
    }
}
