//! Whether a session's ahead file landed on the worker it is bound
//! to, as the machine the session leaves reads it: the one word
//! that worker says back and of which file, which of those words
//! the machine the session leaves hears, where it keeps them and
//! for how long, and how what it kept reads against the mark as the
//! mark stands.

use super::*;
use crate::share::exchange::bound_ahead::begun_again;

/// Whether skiff reads its session's ahead file as landed on tern.
fn landed(skiff: &Machine) -> bool {
    skiff.places.ahead_landed("skiff", QUEST, "s1", "tern")
}

/// The ahead file's key in the hypha's ledger.
fn key() -> String {
    format!("scratch/{FILE}")
}

/// The word that a machine holds skiff's ahead file as skiff's own
/// ledger holds it now.
fn holds_as_skiff(skiff: &Machine) -> Say {
    let ledger = skiff.places.ledgers().look(QUEST);
    let ledger = ledger.expect("skiff's ledger is read");
    let held = ledger.files.get(&key());
    let held = held.expect("skiff's ledger holds the ahead file");
    Say::Holds {
        quest: QUEST.to_owned(),
        files: BTreeMap::from([(key(), held.state())]),
    }
}

/// The files of [`QUEST`] that `says` say their end holds.
fn held_in(says: &[Say]) -> BTreeSet<String> {
    let mut held = BTreeSet::new();
    for say in says {
        if let Say::Holds { quest, files } = say
            && quest == QUEST
        {
            held.extend(files.keys().cloned());
        }
    }
    held
}

/// All that tern says to skiff over two looks of their own link.
fn said_by_tern(ends: &mut (Exchange, Exchange)) -> Vec<Say> {
    let (_, mut by_tern) = talk_heard(&mut ends.0, &mut ends.1);
    by_tern.extend(talk_heard(&mut ends.0, &mut ends.1).1);
    by_tern
}

// The harm, as the hands that send a pass met it: the machine a
// session lands on takes a part only where it holds the pass's
// ahead file, and nothing told the machine the session leaves that
// it did, so a part was sent blind, refused, waited on and sent
// again. The worker the file is bound to says back that it took it,
// and the machine the session leaves reads that against its mark.
#[test]
fn an_ahead_file_reads_as_landed_once_the_worker_it_is_bound_to_took_it() {
    let (_osprey, skiff, tern) = tern_given_nothing();
    passed(&skiff, FIRST);
    bound(&skiff, "tern");
    let mut ends = beside(&skiff, &tern);
    talk_twice(&mut ends);
    assert!(
        !landed(&skiff) && in_scratch(&tern, QUEST, FILE).is_none(),
        "the control: said to a worker with no word to take it by, it landed nowhere"
    );

    let held = tern.places.hold_for_a_pass("skiff", QUEST);
    assert_eq!(held, Ok(()), "tern holds nothing of the hypha");
    talk_twice(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, FILE).as_deref(),
        Some(FIRST),
        "the control: the ahead file stands on tern"
    );
    assert!(
        landed(&skiff),
        "taken by tern, it reads as landed on skiff, their maker having said nothing"
    );
    assert!(
        !skiff.places.given("tern", QUEST),
        "and skiff gave tern nothing for it"
    );
}

// The worker says back only what it took. Of a file it was said
// and holds no word to take it says nothing; of one it took it says
// that file, and no other of the folder it lies in.
#[test]
fn the_worker_an_ahead_file_is_bound_to_says_back_only_the_file_it_took() {
    let (_osprey, skiff, tern) = tern_given_nothing();
    passed(&skiff, FIRST);
    left_in_scratch(&skiff, QUEST, TALK, b"its talk\n");
    bound(&skiff, "tern");
    let mut ends = beside(&skiff, &tern);
    assert_eq!(
        held_in(&said_by_tern(&mut ends)),
        BTreeSet::new(),
        "the control: tern, which was said the file and took none, says it holds none"
    );

    let held = tern.places.hold_for_a_pass("skiff", QUEST);
    assert_eq!(held, Ok(()), "tern holds nothing of the hypha");
    assert_eq!(
        held_in(&said_by_tern(&mut ends)),
        BTreeSet::from([key()]),
        "having taken it, tern says it holds that file, and no other of skiff's folder"
    );
}

// The machine the session leaves hears that word only of a session
// its own node binds to that worker, under the hash its mark holds.
// The handover is a session's to write and the word is another
// machine's to say, so neither alone reads as landed.
#[test]
fn a_word_that_an_ahead_file_landed_is_heard_only_of_one_this_node_binds_so() {
    let (_osprey, skiff, tern) = tern_given_nothing();
    passed(&skiff, FIRST);
    bound(&skiff, "tern");
    let mut ends = beside(&skiff, &tern);
    talk_twice(&mut ends);
    let first = holds_as_skiff(&skiff);
    let unbound = skiff.places.unbind_ahead("skiff", QUEST, "s1");
    unbound.expect("unbound, the mark taken away");
    let lines = format!("s1\ntern\n{}\n", content(FIRST).hash);
    left_in_scratch(&skiff, QUEST, MARK, lines.as_bytes());
    let heard = ends.0.hear(first.clone());
    heard.expect("skiff hears the word");
    assert!(
        !landed(&skiff),
        "of a mark skiff's node didn't lay, the word is heard as nothing"
    );

    passed(&skiff, SECOND);
    bound(&skiff, "tern");
    talk_twice(&mut ends);
    let heard = ends.0.hear(first);
    heard.expect("skiff hears the word");
    assert!(
        !landed(&skiff),
        "bound under the second pass's hash, a word of the first's is heard as nothing"
    );

    let heard = ends.0.hear(holds_as_skiff(&skiff));
    heard.expect("skiff hears the word");
    assert!(
        landed(&skiff),
        "and the word of the file under the hash its mark holds is kept: it reads as landed"
    );
}

// What was kept is read against the mark as the mark stands: a
// later pass writes the file again and the node binds it again, and
// from then the word tern said of the first pass says nothing of
// the file the mark binds.
#[test]
fn an_ahead_file_bound_again_reads_as_not_landed_until_it_crosses_again() {
    let ((_osprey, skiff, tern), mut ends) = passed_ahead_to_tern();
    assert!(
        landed(&skiff),
        "taken by tern, the first pass's file reads as landed"
    );

    left_in_scratch(&skiff, QUEST, FILE, SECOND);
    bound(&skiff, "tern");
    assert!(
        !landed(&skiff),
        "written and bound again, its mark holds a hash tern never said it holds"
    );
    talk_twice(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, FILE).as_deref(),
        Some(SECOND),
        "the control: the second pass's file stands on tern"
    );
    assert!(landed(&skiff), "crossed again, it reads as landed again");

    let unbound = skiff.places.unbind_ahead("skiff", QUEST, "s1");
    unbound.expect("unbound, the mark taken away");
    assert!(
        !landed(&skiff),
        "and with no mark that binds it to tern, it reads as landed nowhere"
    );
}

// The word is the bound worker's to say, on the link between the
// two. A link to the machine that made both is not one between two
// workers, and hears what it did before this: the same word from
// that machine tells nothing of tern.
#[test]
fn a_word_that_an_ahead_file_landed_is_heard_from_the_bound_worker_alone() {
    let (osprey, skiff, tern) = tern_given_nothing();
    passed(&skiff, FIRST);
    bound(&skiff, "tern");
    let mut ends = beside(&skiff, &tern);
    talk_twice(&mut ends);
    let word = holds_as_skiff(&skiff);
    let (_near, mut far) = link_home(&osprey, &skiff);
    let heard = far.hear(word.clone());
    heard.expect("skiff hears the machine that made it");
    assert!(
        !landed(&skiff),
        "said by the machine that made both, the word tells nothing of tern"
    );
    let heard = ends.0.hear(word);
    heard.expect("skiff hears tern");
    assert!(
        landed(&skiff),
        "said by tern on the link between the two, it reads as landed"
    );
}

// The word is of one file of a pass, and a column a ledger keeps
// for a worker means that worker spoke of the hypha: a wait for the
// hypha to reach it reads that column, and so does the count of
// what a carry to it has yet to send. A carry to the bound worker
// is what a pass is sent ahead of, so the word is kept out of the
// ledger, and both read tern as a worker that said nothing.
#[test]
fn a_word_that_an_ahead_file_landed_is_kept_in_no_column_a_wait_reads() {
    let ((_osprey, skiff, _tern), _ends) = passed_ahead_to_tern();
    assert!(
        landed(&skiff),
        "the control: tern's word that it took the file is heard and kept"
    );

    let ledger = skiff.places.ledgers().look(QUEST);
    let ledger = ledger.expect("skiff's ledger is read");
    assert!(
        ledger.read.get("tern").is_none() && ledger.theirs.get("tern").is_none(),
        "skiff's ledger keeps no column for tern, which it gave nothing"
    );
    let owed = crate::share::crossing::owed(&skiff.places, QUEST, "tern");
    assert_eq!(
        owed.expect("skiff's ledger is read").map(|owed| owed.files),
        None,
        "and a carry to tern counts nothing owed it until tern says it holds the hypha"
    );
}

// A worker that lets the hypha go with a dropped pass says nothing
// of it, so what it said before is no word of what it holds after.
// Each bind forgets the word kept for that session: the bind has
// the file said again, and a worker that holds it answers again.
#[test]
fn each_bind_forgets_the_word_that_the_ahead_file_landed_until_it_is_said_again() {
    let ((_osprey, skiff, tern), mut ends) = passed_ahead_to_tern();
    assert!(landed(&skiff), "taken by tern, the file reads as landed");

    bound(&skiff, "tern");
    assert!(
        !landed(&skiff),
        "bound again with the same bytes, it reads as not landed until tern says so again"
    );
    talk_twice(&mut ends);
    assert!(
        landed(&skiff),
        "said again to tern, which holds it, it is answered and reads as landed"
    );

    let let_go = tern.places.let_go_of_a_pass("skiff", QUEST);
    assert_eq!(let_go, Ok(true), "the pass dropped, tern lets the hypha go");
    talk_twice(&mut ends);
    let held = tern.places.hold_for_a_pass("skiff", QUEST);
    assert_eq!(held, Ok(()), "tern holds nothing of the hypha again");
    bound(&skiff, "tern");
    assert!(
        !landed(&skiff),
        "bound for a pass after the one tern let go, the same bytes read as not landed"
    );
    talk_twice(&mut ends);
    assert!(
        in_scratch(&tern, QUEST, FILE).as_deref() == Some(FIRST) && landed(&skiff),
        "and as landed once the file stands on tern again and tern says so"
    );
}

// The word is kept where the binding is, in the node's memory, so a
// node begun again holds neither: it reads no file as landed until
// its hands bind the pass anew, which has the file said and
// answered again.
#[test]
fn a_node_begun_again_reads_no_ahead_file_as_landed_until_it_binds_anew() {
    let ((_osprey, skiff, _tern), mut ends) = passed_ahead_to_tern();
    assert!(landed(&skiff), "taken by tern, the file reads as landed");

    begun_again(&skiff.places);
    talk_twice(&mut ends);
    assert!(
        !landed(&skiff),
        "begun again, skiff's node keeps no word of tern's, whatever its mark holds"
    );
    bound(&skiff, "tern");
    talk_twice(&mut ends);
    assert!(
        landed(&skiff),
        "bound anew, the file is said again, tern answers, and it reads as landed"
    );
}
