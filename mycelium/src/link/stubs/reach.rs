//! Which machines one reading of presence says this machine links
//! itself, and which hold a session marked out of reach: what every
//! link of a node reads of a reading alike, walked once for it.
//!
//! A link told that presence changed asks which machines tell this
//! one their sessions themselves, to say them with its machine, and
//! which hold a session out of reach, to judge whether its node's
//! link with one stands. Neither answer turns on the link but for
//! the one machine at its other end, which is left out as it is
//! asked for. A node of 73 links walked every presence twice for
//! each of them at every change to any, a thirtieth of its links'
//! one thread at rest, to reach what one walk of the reading says
//! to them all.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::sync::Arc;

use super::{MOST, RELAYED_FROM};
use crate::store::{Presence, Reading};

/// The machines one reading's presences name as telling this machine
/// their sessions themselves, and as holding a session out of reach.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Reach {
    /// Each machine whose own word of a living session is held, in
    /// reach now: no stub another node told, which says nothing of a
    /// link here with the machine it names.
    said: BTreeSet<String>,
    /// Each machine a session of which is marked out of reach: a link
    /// that ends, or a node that stops with its links, marks each
    /// session held through it, and so does a link that stands for
    /// each its other end names as its node goes (`Away`), heard no
    /// more.
    lost: BTreeSet<String>,
}

impl Reach {
    /// What `presences` say of each machine, by one walk of them.
    #[must_use]
    pub fn of(presences: &[Presence]) -> Self {
        #[cfg(test)]
        super::super::built::one("reach");
        let (mut said, mut lost) = (BTreeSet::new(), BTreeSet::new());
        for presence in presences {
            let Some(machine) = presence.elsewhere.as_deref() else {
                continue;
            };
            if presence.unreachable_since.is_some() {
                lost.insert(machine);
            } else if presence.lives && presence.body.get(RELAYED_FROM).is_none() {
                said.insert(machine);
            }
        }
        let kept = |names: BTreeSet<&str>| names.into_iter().map(str::to_owned).collect();
        Self {
            said: kept(said),
            lost: kept(lost),
        }
    }

    /// The machines whose own word of a living session is held, in
    /// reach now, but `there`: those this machine links itself, which
    /// an end whose node tells no stubs says to `there` with its
    /// machine, [`MOST`] at most, in the order of their names.
    #[must_use]
    pub fn linked(&self, there: &str) -> Vec<String> {
        let others = self.said.iter().filter(|machine| machine.as_str() != there);
        others.take(MOST).cloned().collect()
    }

    /// Whether a session of `machine` is marked out of reach.
    #[must_use]
    pub fn lost(&self, machine: &str) -> bool {
        self.lost.contains(machine)
    }
}

thread_local! {
    /// What this thread last walked a reading for, and that reading's
    /// id. A node's links share one thread, so they share this; a
    /// link on a thread of its own walks its own, which costs it only
    /// the walk. A reading's id is never another's in its process.
    static WALKED: RefCell<Option<(u64, Arc<Reach>)>> = const { RefCell::new(None) };
}

/// What `reading`'s presences say of each machine ([`Reach::of`]),
/// walked by the first on this thread to ask it of that reading and
/// shared with each that asks after, until the store reads presence
/// anew.
#[must_use]
pub fn reach(reading: &Reading) -> Arc<Reach> {
    WALKED.with_borrow_mut(|walked| {
        if let Some((id, reach)) = walked
            && *id == reading.id
        {
            return Arc::clone(reach);
        }
        let reach = Arc::new(Reach::of(&reading.presences));
        *walked = Some((reading.id, Arc::clone(&reach)));
        reach
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::super::built;
    use super::*;

    /// A presence of `session` as `machine` said it, living and in
    /// reach, or this machine's own where it names none.
    fn presence(session: &str, machine: Option<&str>) -> Presence {
        Presence {
            session: session.to_owned(),
            body: Arc::new(json!({ "session": session })),
            elsewhere: machine.map(str::to_owned),
            lives: true,
            unreachable_since: None,
        }
    }

    // Proves every link of a node shares one walk of a reading: each
    // asks for itself, with its own far end left out, and the
    // presences are walked for the first alone. The next reading is
    // walked for itself, so nothing said of one is said of another.
    #[test]
    fn a_reading_is_walked_once_for_every_link_that_asks_of_it() {
        let first = Reading::new(vec![
            presence("k1", Some("kestrel")),
            presence("w1", Some("wren")),
        ]);
        built::taken("reach");

        let to_tern = reach(&first).linked("tern");
        let to_wren = reach(&first).linked("wren");
        let walked = built::taken("reach");

        assert_eq!(
            walked, 1,
            "two links asked of one reading, whose presences were walked for the first alone"
        );
        assert_eq!(
            (to_tern, to_wren),
            (
                vec!["kestrel".to_owned(), "wren".to_owned()],
                vec!["kestrel".to_owned()]
            ),
            "each link is said every machine but the one at its own far end"
        );

        let next = Reading::new(vec![presence("k1", Some("kestrel"))]);
        let to_tern = reach(&next).linked("tern");
        assert_eq!(
            (to_tern, built::taken("reach")),
            (vec!["kestrel".to_owned()], 1),
            "the next reading is walked for itself, once, and says wren no more"
        );
    }

    // Proves a machine is linked once however many of its sessions
    // are held, in the order of the machines' names, and that this
    // machine's own sessions name none.
    #[test]
    fn a_machine_is_linked_once_whatever_sessions_of_it_are_held() {
        let reach = Reach::of(&[
            presence("w2", Some("wren")),
            presence("h1", None),
            presence("k1", Some("kestrel")),
            presence("w1", Some("wren")),
        ]);

        assert_eq!(
            reach.linked("tern"),
            ["kestrel", "wren"],
            "each machine once, by name, and none for the session living here"
        );
        assert_eq!(
            reach.linked("wren"),
            ["kestrel"],
            "the machine asked for is left out of what it is said"
        );
    }

    // Proves only a machine's own word of a living session in reach
    // links it: a stub another node told names no machine, nor does
    // a session that lives no more, and one marked out of reach marks
    // its machine lost, whatever the machine's other sessions say.
    #[test]
    fn only_a_machines_own_word_of_a_living_session_in_reach_links_it() {
        let mut told = presence("g1", Some("osprey"));
        Arc::make_mut(&mut told.body)[RELAYED_FROM] = json!("gull");
        let ended = Presence {
            lives: false,
            ..presence("s1", Some("skiff"))
        };
        let gone = Presence {
            unreachable_since: Some(1),
            ..presence("w1", Some("wren"))
        };
        let reach = Reach::of(&[
            told,
            ended,
            gone,
            presence("w2", Some("wren")),
            presence("k1", Some("kestrel")),
        ]);

        assert_eq!(
            reach.linked("tern"),
            ["kestrel", "wren"],
            "osprey only told of gull's session and skiff's lives no more, so neither is linked; \
             wren is, by its session still in reach"
        );
        assert_eq!(
            ["kestrel", "osprey", "skiff", "wren"].map(|machine| reach.lost(machine)),
            [false, false, false, true],
            "one session marked out of reach marks its machine, and no other is marked"
        );
    }

    // Proves no more machines are said than an end says it links,
    // the first by their names.
    #[test]
    fn no_more_machines_are_linked_than_an_end_says() {
        let held: Vec<Presence> = (0..MOST + 3)
            .map(|nth| presence(&format!("s{nth:03}"), Some(&format!("gull{nth:03}"))))
            .collect();
        let last = format!("gull{:03}", MOST - 1);

        let linked = Reach::of(&held).linked("tern");

        assert_eq!(
            (linked.len(), linked.first().map(String::as_str)),
            (MOST, Some("gull000")),
            "the first by name, to the most an end says"
        );
        assert_eq!(
            linked.last().map(String::as_str),
            Some(last.as_str()),
            "and none past it"
        );
    }
}
