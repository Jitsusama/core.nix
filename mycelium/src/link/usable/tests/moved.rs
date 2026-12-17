//! The tests of what is known of where sessions live as one reading
//! of presence follows another on a thread: asked of each in turn, it
//! answers as what is built of that reading alone does.

use super::*;
use crate::link::millis;
use crate::link::presence::heard::names::HOLDS_NAMES_OUT_OF_REACH;

/// The far ends each case asks of: three that send sessions and one
/// that sends none.
const FAR: [&str; 4] = ["kestrel", "osprey", "tern", "wren"];

/// The addresses each case asks after, one of them listed nowhere.
const ADDRESSES: [&str; 6] = ["FIRST1", "KESTR1", "OSPRE1", "TERN01", "NEWONE", "NOBODY"];

/// The groups each case asks after: one listed, one under it, one a
/// session comes to list, and a peer's own.
const GROUPS: [&str; 4] = [
    "#quest/any",
    "#quest/any/under",
    "#quest/other",
    "#peer/KESTR1",
];

/// A presence `machine` sent of `session`, which lists `address`.
fn sent(session: &str, machine: &str, address: &str) -> Presence {
    presence(session, Some(machine), json!({"addresses": [address]}))
}

/// Every answer `known` gives a link, each under what was asked: of
/// each far end, a worker or not, whether it can use a message for
/// each address and group; and of each address, whether it is shown
/// off that far end, and whether a session off it holds it.
fn answers(known: &Arc<Known>) -> Vec<(String, bool)> {
    let mut all = Vec::new();
    for there in FAR {
        for worker in [false, true] {
            let lives = Lives::among(Arc::clone(known), there, worker);
            let peers = ADDRESSES.iter().map(|address| format!("@{address}"));
            for to in peers.chain(GROUPS.iter().map(|group| (*group).to_owned())) {
                let goes = lives.use_for(&json!({"to": [to]}), |_| None);
                all.push((format!("{to} goes to {there}, a worker {worker}"), goes));
            }
        }
        for address in ADDRESSES {
            let shown = known.shown_off(address, there);
            all.push((format!("{address} is shown off {there}"), shown));
            let held = known.held_elsewhere(address, there);
            all.push((format!("{address} is held off {there}"), held));
        }
    }
    all
}

/// The answer to `asked` among `answers`.
fn answer(answers: &[(String, bool)], asked: &str) -> bool {
    let found = answers.iter().find(|(what, _)| what == asked);
    found
        .unwrap_or_else(|| panic!("no case asks whether {asked}"))
        .1
}

/// Asks what is known of each of `readings` in turn on this thread,
/// each a reading named for what moved, its presences and when it is
/// asked, and holds every answer to what is built of that reading
/// alone. Gives back the answers to each, in turn.
fn asked_in_turn(readings: Vec<(&str, Vec<Presence>, i64)>) -> Vec<Vec<(String, bool)>> {
    let mut said = Vec::new();
    for (moved, presences, now) in readings {
        let alone = answers(&Arc::new(Known::of(&presences, now)));
        let in_turn = answers(&known(&Reading::new(presences), now));
        let apart: Vec<_> = (in_turn.iter().zip(&alone))
            .filter(|(turn, alone)| turn != alone)
            .collect();
        assert!(
            apart.is_empty(),
            "after {moved}, what is known answers apart from what is built of that reading \
             alone, (in turn, alone): {apart:?}"
        );
        said.push(in_turn);
    }
    said
}

/// The answers to the last of `said`, the readings asked in turn.
fn at_last(said: &[Vec<(String, bool)>]) -> &[(String, bool)] {
    said.last().expect("a case asks of one reading at least")
}

#[test]
fn a_presence_that_says_other_names_is_known_as_one_built_of_it_alone() {
    // Proves a session whose presence moves where it stands, to
    // another body or another mark, gives what is known its new
    // names and takes back the old: kept of the reading before and
    // not moved, kestrel's address would still go there once its
    // session lists another, and a session of this machine's that
    // ended would still show its address here.
    let listing = |addresses: &[&str], group: &str| {
        let body = json!({"addresses": addresses, "groups": [group]});
        presence("kestrel-1", Some("kestrel"), body)
    };
    let kestrel = listing(&["KESTR1"], "#quest/any");
    let renamed = listing(&["NEWONE"], "#quest/other");
    let osprey = sent("osprey-1", "osprey", "OSPRE1");
    let both = presence(
        "osprey-1",
        Some("osprey"),
        json!({"addresses": ["OSPRE1", "KESTR1"]}),
    );
    let own = presence("own-1", None, json!({"addresses": ["FIRST1"]}));
    let mut ended = own.clone();
    ended.lives = false;
    let said = asked_in_turn(vec![
        (
            "the first reading",
            vec![kestrel, osprey.clone(), own.clone()],
            NOW,
        ),
        (
            "kestrel's session listing another address and group",
            vec![renamed.clone(), osprey.clone(), own],
            NOW + 1,
        ),
        (
            "this machine's session ending",
            vec![renamed.clone(), osprey, ended.clone()],
            NOW + 2,
        ),
        (
            "osprey's session listing the address kestrel's left",
            vec![renamed, both, ended],
            NOW + 3,
        ),
    ]);
    let first = said.first().expect("four readings were asked");
    assert!(
        answer(first, "@KESTR1 goes to kestrel, a worker true")
            && answer(first, "FIRST1 is shown off kestrel"),
        "at first kestrel's address goes there and this machine's own is shown here"
    );
    let last = at_last(&said);
    assert!(
        !answer(last, "@KESTR1 goes to kestrel, a worker true")
            && answer(last, "@KESTR1 goes to osprey, a worker true")
            && answer(last, "@NEWONE goes to kestrel, a worker true")
            && answer(last, "#quest/other goes to kestrel, a worker true"),
        "the address goes where it is listed now, as the names kestrel's session came to list do"
    );
    assert!(
        !answer(last, "FIRST1 is shown off kestrel"),
        "a session of this machine's that ended shows its address here no more"
    );
}

#[test]
fn a_session_come_or_gone_is_known_as_one_built_of_what_is_left() {
    // Proves a session that comes or goes between two readings,
    // wherever among the others, gives or takes back its own names
    // and no other's: the readings below add one before, among and
    // after those that stood, drop one and then two side by side,
    // hold one twice, and turn the order about, each of which a walk
    // of one reading beside the last may lose its place at.
    let first = sent("kestrel-1", "kestrel", "KESTR1");
    let second = sent("osprey-1", "osprey", "OSPRE1");
    let third = sent("tern-1", "tern", "TERN01");
    let before = sent("kestrel-0", "kestrel", "NEWONE");
    let among = sent("osprey-0", "osprey", "FIRST1");
    let after = sent("tern-2", "tern", "KESTR1");
    let all = |these: &[&Presence]| these.iter().copied().cloned().collect::<Vec<_>>();
    let said = asked_in_turn(vec![
        ("the first reading", all(&[&first, &second, &third]), NOW),
        (
            "one come before the rest",
            all(&[&before, &first, &second, &third]),
            NOW,
        ),
        (
            "one come among them",
            all(&[&before, &first, &among, &second, &third]),
            NOW,
        ),
        (
            "one come after them",
            all(&[&before, &first, &among, &second, &third, &after]),
            NOW,
        ),
        (
            "the first gone",
            all(&[&first, &among, &second, &third, &after]),
            NOW,
        ),
        ("two gone side by side", all(&[&first, &third, &after]), NOW),
        (
            "one held twice",
            all(&[&first, &first, &third, &after]),
            NOW,
        ),
        (
            "the order turned about and one of the two gone",
            all(&[&after, &third, &first]),
            NOW,
        ),
        ("all but one gone", all(&[&third]), NOW),
        ("none left", Vec::new(), NOW),
        ("one come to none", all(&[&second]), NOW),
    ]);
    let twice = said.get(6).expect("eleven readings were asked");
    assert!(
        answer(twice, "@KESTR1 goes to kestrel, a worker true")
            && answer(twice, "KESTR1 is shown off kestrel"),
        "held twice, kestrel's session and tern's both list the address"
    );
    let turned = said.get(7).expect("eleven readings were asked");
    assert!(
        answer(turned, "@KESTR1 goes to kestrel, a worker true")
            && !answer(turned, "@OSPRE1 goes to osprey, a worker true"),
        "one of the two gone, kestrel still lists its address, and osprey, gone, lists none"
    );
    let last = at_last(&said);
    assert!(
        answer(last, "@OSPRE1 goes to osprey, a worker true")
            && !answer(last, "@TERN01 goes to tern, a worker true"),
        "at the last only osprey's session is known"
    );
}

#[test]
fn a_machine_out_of_reach_is_known_as_one_built_when_it_is_asked() {
    // Proves what is known is held to the moment it is asked as well
    // as to the reading: a machine out of reach counts where it was
    // until it has been so ten minutes, and a session there holds
    // its names until this node has seen it gone as long, whichever
    // reading is in hand when that moment comes. Kept past either
    // moment because nothing in the reading moved, a peer gone too
    // long would be judged as living there still.
    let held_for = millis(HOLDS_NAMES_OUT_OF_REACH);
    let mut tern = sent("tern-1", "tern", "TERN01");
    tern.unreachable_since = Some(NOW - UNREACHED_STILL_COUNTS + 5_000);
    let mut back = tern.clone();
    back.unreachable_since = None;
    let seen = NOW + 5_002 - held_for + 1_000;
    let mut lane = presence(
        "kestrel-1",
        Some("kestrel"),
        json!({"addresses": ["KESTR1"], "unreachableSeen": seen}),
    );
    lane.unreachable_since = Some(NOW + 5_002 - 2 * UNREACHED_STILL_COUNTS);
    let told = presence(
        "wren-1",
        Some("osprey"),
        json!({"addresses": ["KESTR1"], "relayedFrom": "wren"}),
    );
    let osprey = sent("osprey-1", "osprey", "OSPRE1");
    let renamed = sent("osprey-1", "osprey", "NEWONE");
    let said = asked_in_turn(vec![
        ("the first reading", vec![tern.clone(), osprey.clone()], NOW),
        (
            "osprey's session listing another address",
            vec![tern.clone(), renamed.clone()],
            NOW + 1,
        ),
        (
            "tern being out of reach ten minutes",
            vec![tern.clone(), renamed.clone()],
            NOW + 5_000,
        ),
        (
            "tern coming back in reach",
            vec![back.clone(), renamed.clone()],
            NOW + 5_001,
        ),
        (
            "a lane of kestrel's a second short of seen gone too long, beside a stub of wren's",
            vec![back.clone(), renamed.clone(), lane.clone(), told.clone()],
            NOW + 5_002,
        ),
        (
            "osprey's session listing its first address again",
            vec![back.clone(), osprey, lane.clone(), told.clone()],
            NOW + 5_500,
        ),
        (
            "kestrel's lane being seen gone ten minutes",
            vec![back, renamed, lane, told],
            NOW + 6_002,
        ),
    ]);
    let counted = said.get(1).expect("seven readings were asked");
    assert!(
        answer(counted, "@TERN01 goes to tern, a worker true")
            && !answer(counted, "@TERN01 goes to kestrel, a worker false"),
        "out of reach under ten minutes, tern's peer lives where it was"
    );
    let gone = said.get(2).expect("seven readings were asked");
    assert!(
        !answer(gone, "@TERN01 goes to tern, a worker true")
            && answer(gone, "@TERN01 goes to kestrel, a worker false")
            && answer(gone, "TERN01 is shown off kestrel"),
        "out of reach ten minutes, it is known nowhere and still shown as tern's"
    );
    let held = said.get(5).expect("seven readings were asked");
    assert!(
        answer(held, "KESTR1 is held off wren") && answer(held, "KESTR1 is held off kestrel"),
        "kestrel's lane and the session wren was told of each hold the address off the other"
    );
    let last = at_last(&said);
    assert!(
        !answer(last, "KESTR1 is held off wren") && answer(last, "KESTR1 is held off kestrel"),
        "seen gone ten minutes, kestrel's lane holds it no more, and wren's session still does"
    );
}

#[test]
fn a_reading_that_came_up_short_is_known_so_whatever_stood_before_it() {
    // Proves whether a reading came up short is taken from the
    // reading asked of and not from the one before it: the same
    // presences read whole, then short, then whole again, hold an
    // address off every machine only while the reading is short.
    // Taken from what was kept, a short reading that followed a
    // whole one would let an answer follow a name a session left
    // out of it may hold.
    let lane = sent("kestrel-1", "kestrel", "KESTR1");
    let held = |reading: &Reading| known(reading, NOW).held_elsewhere("KESTR1", "kestrel");
    assert!(
        !held(&Reading::new(vec![lane.clone()])),
        "read whole, no session off kestrel holds its lane's address"
    );
    assert!(
        held(&Reading::short(vec![lane.clone()])),
        "read short, a session left out may hold it"
    );
    assert!(
        !held(&Reading::new(vec![lane])),
        "read whole again, none does"
    );
}

#[test]
fn a_link_judging_by_one_reading_is_not_moved_by_the_next() {
    // Proves what a link took of one reading stays that reading's
    // while it holds it: a link judges a batch of messages by what
    // the first of them took, across each send, and another link may
    // ask of a newer reading meanwhile. Moved under it, the rest of
    // a batch would be judged by where sessions came to live after.
    let to_kestrel = |known: Arc<Known>| Lives::among(known, "kestrel", true);
    let goes = |lives: &Lives| lives.use_for(&json!({"to": ["@KESTR1"]}), |_| None);
    let first = Reading::new(vec![sent("kestrel-1", "kestrel", "KESTR1")]);
    let held = to_kestrel(known(&first, NOW));
    assert!(goes(&held), "kestrel's session lists the address");
    let second = Reading::new(vec![sent("kestrel-1", "kestrel", "NEWONE")]);
    let after = to_kestrel(known(&second, NOW));
    assert!(
        !goes(&after),
        "by the reading after, it lists the address no more"
    );
    assert!(
        goes(&held),
        "what was taken of the first reading still judges by that reading"
    );
}

/// How often what is known was worked out for a reading on this
/// thread, and how many presences were read for it, since either
/// was last asked.
fn worked_out() -> [usize; 2] {
    crate::link::built::taken_each(["lives", "lives read"])
}

#[test]
fn a_reading_that_differs_in_one_presence_reads_that_one_alone() {
    // Proves what is known of a reading that follows another on a
    // thread costs what moved between the two. Every presence's
    // names were read again for each reading, so a node holding
    // thousands of sessions read them all each time one of them
    // said its presence again, and that for each link that judged a
    // message by it. A presence that stands is the one read before,
    // marked as it was, and is not read again.
    let kestrel = sent("kestrel-1", "kestrel", "KESTR1");
    let tern = sent("tern-1", "tern", "TERN01");
    let goes = |reading: &Reading, to: &str| {
        let lives = Lives::among(known(reading, NOW), "osprey", true);
        lives.use_for(&json!({"to": [to]}), |_| None)
    };
    let osprey = sent("osprey-1", "osprey", "OSPRE1");
    let first = Reading::new(vec![kestrel.clone(), osprey, tern.clone()]);
    assert!(
        goes(&first, "@OSPRE1"),
        "osprey's session lists the address"
    );
    worked_out();
    let renamed = sent("osprey-1", "osprey", "NEWONE");
    let second = Reading::new(vec![kestrel, renamed, tern]);
    assert!(
        goes(&second, "@NEWONE") && !goes(&second, "@OSPRE1"),
        "by the reading after, it lists another"
    );
    assert_eq!(
        worked_out(),
        [1, 1],
        "one presence of three moved between two readings, and only it is read: \
         [times worked out, presences read]"
    );
}

#[test]
fn a_session_come_or_gone_has_no_presence_that_stood_read_again() {
    // Proves a session that begins or ends costs its own presence
    // and no other's: it moves the place of every presence after it
    // in a reading, and a walk that took each of those for another
    // session's would read them all again, as often as any session
    // of thousands begins or ends.
    let kestrel = sent("kestrel-1", "kestrel", "KESTR1");
    let osprey = sent("osprey-1", "osprey", "OSPRE1");
    let tern = sent("tern-1", "tern", "TERN01");
    let come = sent("kestrel-0", "kestrel", "NEWONE");
    let asked = |presences: Vec<Presence>| {
        let reading = Reading::new(presences);
        let shown = known(&reading, NOW).shown_off("NEWONE", "osprey");
        (shown, worked_out())
    };
    assert!(
        !asked(vec![kestrel.clone(), osprey.clone(), tern.clone()]).0,
        "no session lists the address yet"
    );
    assert_eq!(
        asked(vec![come.clone(), kestrel.clone(), osprey, tern.clone()]),
        (true, [1, 1]),
        "one session came before three that stood, and only its presence is read: \
         (the address shown, [times worked out, presences read])"
    );
    assert_eq!(
        asked(vec![come, kestrel, tern]),
        (true, [1, 0]),
        "one session went from among three that stood, and no presence is read for it: \
         (the address shown, [times worked out, presences read])"
    );
}
