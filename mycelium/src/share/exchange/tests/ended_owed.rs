//! A quest that ended on a machine, which stopped sharing it while
//! another machine of the person's own missed the end: linked again,
//! that machine names the quest live with a README that lacks a
//! change the one that ended it holds. The machine it ended on shares
//! it again, as ended and until that machine has taken the README
//! that ended it, so the end crosses and both stop; no other
//! machine's word stops that share first, over links made anew too;
//! each of two machines that missed the end takes it; quests named
//! so at once are shared again eight at a time; one a
//! person stopped sharing is shared again for no end; and a machine
//! let go is owed none.

use std::cell::RefCell;

use super::reopened_here::{ended_at_skiff_after, linked_anew, shares_another};
use super::*;

/// The README that ended the quest at skiff.
fn ended() -> String {
    let lines = "changed on kestrel\nended at skiff\n";
    reopened_here::readme("concluded", lines)
}

/// Whether `machine` shares quest `id`.
fn shares(machine: &Machine, id: &str) -> bool {
    machine.places.ledgers().shares(id)
}

/// The line skiff's log says as it shares quest `id` again for `other`.
fn said_owed(id: &str, other: &str) -> String {
    format!(
        "{id} has ended here, and {other} names it live with a README that lacks a change \
         the one that ended it holds, so it is shared again from here, as ended, until \
         {other} has taken that README: no other machine's word stops the share meanwhile"
    )
}

#[test]
fn an_end_a_machine_missed_reaches_it_once_it_names_the_quest_live() {
    let (skiff, kestrel, mut near, mut far) = ended_at_skiff_after(|_, _, _, _| {});
    for _ in 0..7 {
        talk(&mut near, &mut far);
    }
    assert_eq!(
        kestrel.read("README.md"),
        Some(ended()),
        "the README that ended the quest at skiff reaches kestrel"
    );
    assert_eq!(
        skiff.read("README.md"),
        Some(ended()),
        "and stands at skiff"
    );
    assert_eq!(
        (shares(&skiff, QUEST), shares(&kestrel, QUEST)),
        (false, false),
        "and neither shares the quest after"
    );
    assert_eq!(
        crate::lines::said_holding("is shared again from here, as ended"),
        [said_owed(QUEST, "kestrel")],
        "skiff's log says once that it shares the quest again, and for whom"
    );
}

/// Skiff, kestrel and osprey, the quest ended at skiff alone and
/// shared there no longer: kestrel has taken the end since, and
/// osprey, which took the quest from skiff before it ended, has just
/// named it live to skiff, which shares it again and has said so to
/// osprey. What osprey asks of skiff for that is answered as
/// `(skiff's link to osprey, osprey's, osprey's asks)`.
fn owed_to_osprey() -> (Machine, Machine, Machine, (Exchange, Exchange, Vec<Say>)) {
    let third = RefCell::new(None);
    let (skiff, kestrel, mut near, mut far) = ended_at_skiff_after(|skiff, _, _, _| {
        let osprey = Machine::new("osprey");
        let (mut here, mut there) = (skiff.exchange(&osprey), osprey.exchange(skiff));
        for _ in 0..3 {
            talk(&mut here, &mut there);
        }
        third.replace(Some(osprey));
    });
    for _ in 0..7 {
        talk(&mut near, &mut far);
    }
    let osprey = third.take().expect("osprey took the quest before it ended");
    let links = named_live_by(&skiff, &osprey);
    (skiff, kestrel, osprey, links)
}

/// Links skiff and `other` anew and has `other` say what it holds,
/// the quest live among it, then skiff look and say: answers
/// `(skiff's link to other, other's, what other asks of skiff)`, the
/// asks held back.
fn named_live_by(skiff: &Machine, other: &Machine) -> (Exchange, Exchange, Vec<Say>) {
    let (mut here, mut there) = (skiff.exchange(other), other.exchange(skiff));
    there.watch.hear_anything();
    for say in there.look().expect("the other machine looks") {
        let answered = here.hear(say).expect("skiff hears");
        assert_eq!(answered.len(), 0, "skiff asks it for nothing");
    }
    here.watch.hear_anything();
    let mut asks = Vec::new();
    for say in here.look().expect("skiff looks") {
        asks.extend(there.hear(say).expect("the other machine hears"));
    }
    (here, there, asks)
}

// More than one machine can miss the same end. The ledger names the
// first to name the quest live; another that names it live while
// that share stands takes the end over it, unnamed.
#[test]
fn each_of_two_machines_that_missed_an_end_takes_it() {
    let third = RefCell::new(None);
    let (skiff, kestrel, near, far) = ended_at_skiff_after(|skiff, _, _, _| {
        let osprey = Machine::new("osprey");
        let (mut here, mut there) = (skiff.exchange(&osprey), osprey.exchange(skiff));
        for _ in 0..3 {
            talk(&mut here, &mut there);
        }
        third.replace(Some(osprey));
    });
    drop((near, far));
    let osprey = third.take().expect("osprey took the quest before it ended");
    let (mut here, mut there, asks) = named_live_by(&skiff, &kestrel);
    assert!(
        shares(&skiff, QUEST),
        "skiff shares the quest again as kestrel names it live"
    );
    let (mut beside, mut other) = (skiff.exchange(&osprey), osprey.exchange(&skiff));
    for _ in 0..4 {
        talk(&mut beside, &mut other);
    }
    assert_eq!(
        (osprey.read("README.md"), shares(&osprey, QUEST)),
        (Some(ended()), false),
        "osprey takes the README that ended the quest, and shares it no longer"
    );
    assert!(
        shares(&skiff, QUEST),
        "skiff shares it still, for kestrel, which has yet to take it"
    );
    for say in asks {
        for sent in here.hear(say).expect("skiff hears what kestrel asks") {
            there.hear(sent).expect("kestrel hears");
        }
    }
    for _ in 0..4 {
        talk(&mut here, &mut there);
    }
    assert_eq!(
        kestrel.read("README.md"),
        Some(ended()),
        "the README that ended the quest reaches kestrel"
    );
    assert_eq!(
        (shares(&skiff, QUEST), shares(&kestrel, QUEST)),
        (false, false),
        "and then neither shares it"
    );
    assert_eq!(
        crate::lines::said_holding("is shared again from here, as ended"),
        [said_owed(QUEST, "kestrel")],
        "skiff's log says once that it shares the quest again, for the first to name it"
    );
}

#[test]
fn a_quest_shared_again_as_ended_is_stopped_by_no_other_machines_word() {
    let (skiff, kestrel, osprey, (mut here, mut there, asks)) = owed_to_osprey();
    assert!(
        shares(&skiff, QUEST),
        "skiff shares the quest again as osprey names it live"
    );
    // Kestrel shares another quest, so it says what it shares, and
    // skiff hears that it names this one no more.
    shares_another(&kestrel);
    for _ in 0..2 {
        let (mut near, mut far) = linked_anew(&skiff, &kestrel);
        talk(&mut near, &mut far);
    }
    assert!(
        shares(&skiff, QUEST),
        "and still, though kestrel, which names it no more, linked and looked twice"
    );
    for say in asks {
        for sent in here.hear(say).expect("skiff hears what osprey asks") {
            there.hear(sent).expect("osprey hears");
        }
    }
    for _ in 0..4 {
        talk(&mut here, &mut there);
    }
    assert_eq!(
        osprey.read("README.md"),
        Some(ended()),
        "the README that ended the quest reaches osprey"
    );
    assert_eq!(
        (shares(&skiff, QUEST), shares(&osprey, QUEST)),
        (false, false),
        "and then neither shares it"
    );
}

#[test]
fn a_machine_let_go_is_owed_no_end() {
    let (skiff, kestrel, _osprey, links) = owed_to_osprey();
    drop(links);
    assert!(
        shares(&skiff, QUEST),
        "skiff shares the quest again as osprey names it live"
    );
    let gone = BTreeSet::from(["osprey".to_owned()]);
    let let_go = skiff.places.ledgers().let_go(&gone).expect("let go");
    assert_eq!(
        let_go.quests,
        [QUEST],
        "the quest's ledger named osprey, and lets it go"
    );
    // Kestrel shares another quest, so it says what it shares, and
    // skiff hears that it names this one no more.
    shares_another(&kestrel);
    let _linked = linked_anew(&skiff, &kestrel);
    assert!(
        !shares(&skiff, QUEST),
        "so the share stops at the word of kestrel, which names it no more"
    );
}

/// The id of the `n`th of the quests ended while kestrel was away.
fn nth(n: usize) -> String {
    format!("QEST-20261101-OWED{n:02}")
}

/// The README of quest `id`, saying `status`.
fn readme_of(id: &str, status: &str) -> String {
    format!("---\nid: {id}\nstatus: {status}\n---\n# Shared\n")
}

/// Skiff and kestrel, `count` quests shared by both and then ended
/// at skiff, which stopped sharing each while kestrel was away.
fn ended_while_kestrel_was_away(count: usize) -> (Machine, Machine) {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    for id in (0..count).map(nth) {
        written(&skiff, &id, &readme_of(&id, "active"));
        share(&skiff, &id);
    }
    let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
    for _ in 0..3 {
        talk(&mut near, &mut far);
    }
    for id in (0..count).map(nth) {
        written(&skiff, &id, &readme_of(&id, "concluded"));
    }
    for _ in 0..2 {
        near.watch.hear_anything();
        near.look().expect("skiff looks");
    }
    for id in (0..count).map(nth) {
        let ended = skiff.places.ledgers().end(&id);
        ended.expect("skiff stops sharing it");
    }
    (skiff, kestrel)
}

/// How many of the first `count` quests `machine` holds as ended.
fn ended_on(machine: &Machine, count: usize) -> usize {
    let ended = |id: &String| readme(machine, id) == Some(readme_of(id, "concluded"));
    (0..count).map(nth).filter(ended).count()
}

#[test]
fn quests_named_live_at_once_are_shared_again_eight_at_a_time() {
    let (skiff, kestrel) = ended_while_kestrel_was_away(10);
    let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
    for _ in 0..2 {
        talk(&mut near, &mut far);
    }
    let shared = (0..10).map(nth).filter(|id| shares(&skiff, id)).count();
    assert_eq!(
        shared, 8,
        "skiff shares eight of the ten again at once, the rest as those end"
    );
    for _ in 0..8 {
        talk(&mut near, &mut far);
    }
    assert_eq!(
        ended_on(&kestrel, 10),
        10,
        "and in the end the README that ended each reaches kestrel"
    );
    let shared = (0..10).map(nth).filter(|id| shares(&skiff, id)).count();
    assert_eq!(shared, 0, "and skiff shares none of them after");
}

#[test]
fn a_quest_a_person_stopped_sharing_is_shared_again_for_no_end() {
    let (skiff, kestrel) = ended_while_kestrel_was_away(2);
    let stopped = skiff.places.ledgers().stop(&nth(0));
    stopped.expect("a person stops skiff's share of the first");
    let _linked = linked_anew(&skiff, &kestrel);
    assert_eq!(
        readme(&kestrel, &nth(1)),
        Some(readme_of(&nth(1), "concluded")),
        "the end of the one no person stopped reaches kestrel"
    );
    assert_eq!(
        readme(&kestrel, &nth(0)),
        Some(readme_of(&nth(0), "active")),
        "while the one a person stopped sharing at skiff is shared again for no end"
    );
    assert!(
        !shares(&skiff, &nth(0)),
        "and skiff shares it no more than before"
    );
    assert_eq!(
        crate::lines::said_holding("is shared again from here, as ended"),
        [said_owed(&nth(1), "kestrel")],
        "and skiff's log says it shares again the one no person stopped, alone"
    );
}
