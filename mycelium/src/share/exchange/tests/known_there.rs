//! A copy a worker machine keeps, with no ledger, of a quest the
//! machine that made it holds as its own and never gave it, as a
//! quests' folder that outlived its machine's state leaves each
//! quest in it: the maker names it among what it knows, and the
//! worker's node shares it from there no longer.

use super::*;

/// A quest skiff holds a record of and never gave tern.
const HELD: &str = "QEST-20261216-HELDBY";

/// What tern's log says of a quest its maker says it knows, past
/// its id.
const NOT_FROM_HERE: &str = "is kept here and skiff holds it as its own, so it is not shared \
                             from here";

/// What tern's log says of each quest its walk shares, past its id.
const WALKED: &str = "a quest made here that nothing had shared";

/// Skiff's end of a link to tern, a worker skiff made, and tern's
/// end of it, its walk of the quests made there due at its next
/// look.
fn linked_to_walk(skiff: &Machine, tern: &Machine) -> (Exchange, Exchange) {
    let mut near = skiff.exchange(tern).for_worker();
    near.made = Made::ByThisEnd;
    let mut far = tern.exchange(skiff);
    far.made = Made::ByTheOther;
    far.made_here.again = Some(Instant::now());
    (near, far)
}

/// The word of an end that shares `quests` and says it knows
/// `known`, as it crosses a link.
fn word(quests: &[&str], known: &[&str]) -> Say {
    let said = serde_json::json!({"Shares": {"quests": quests, "known": known}});
    serde_json::from_value(said).expect("a word of what an end shares")
}

/// Has the two ends talk until neither has more to say, three
/// times over: a walk, what the other end makes of it, and what
/// this end makes of that.
fn talked(near: &mut Exchange, far: &mut Exchange) {
    for _ in 0..3 {
        talk(near, far);
    }
}

// A walk judges by this machine's folders alone, and only the
// machine that made it can say a quest so found is one it holds.
#[test]
fn a_copy_a_worker_keeps_of_a_quest_its_maker_holds_and_never_gave_it_is_shared_there_no_longer() {
    const OWN: &str = "QEST-20261216-TERNSQ";
    let (skiff, tern, kestrel) = (
        Machine::new("skiff"),
        Machine::new("tern"),
        Machine::new("kestrel"),
    );
    written(&skiff, HELD, "# Skiff's own\n");
    written(&tern, HELD, "# A copy left on tern\n");
    // A quest tern shares, which a machine that didn't make tern
    // says it knows.
    written(&tern, OWN, "# Tern's own\n");
    let ledgers = tern.places.ledgers();
    let own = ledgers.hold(OWN).expect("its ledger held");
    own.keep().expect("and kept, so tern shares it");
    drop(own);
    let mut beside = tern.exchange(&kestrel);
    beside.hear(word(&[], &[OWN])).expect("tern hears kestrel");
    assert!(
        ledgers.shares(OWN),
        "a machine that didn't make tern is heeded in nothing it says it knows"
    );

    let (mut near, mut far) = linked_to_walk(&skiff, &tern);
    talked(&mut near, &mut far);
    assert!(
        !ledgers.shares(HELD),
        "tern stops its own share of a quest skiff says it knows"
    );
    assert_eq!(
        ledgers.never_shared(HELD).ok(),
        Some(false),
        "kept as shared once, so no walk of tern's comes to it again"
    );
    assert_eq!(
        crate::lines::said_holding(NOT_FROM_HERE),
        [format!("{HELD} {NOT_FROM_HERE}")],
        "and tern's log says so once"
    );
    far.made_here.again = Some(Instant::now());
    talked(&mut near, &mut far);
    let walked = crate::lines::said_holding(WALKED);
    let walked = walked.iter().filter(|line| line.contains(HELD)).count();
    assert_eq!(
        (
            ledgers.shares(HELD),
            walked,
            crate::lines::said_holding(NOT_FROM_HERE).len()
        ),
        (false, 1, 1),
        "a later walk shares it no more: the first shared it once, before skiff's word"
    );
    assert_eq!(
        (readme(&skiff, HELD), readme(&tern, HELD)),
        (
            Some("# Skiff's own\n".to_owned()),
            Some("# A copy left on tern\n".to_owned())
        ),
        "and neither copy is written over"
    );

    // Given to tern after all, it is shared there as skiff's, and
    // skiff's word that it knows it, said once on this link, ends
    // no share of a quest the same word shares.
    let given = skiff.places.offer_to("tern", HELD, &[]);
    given.expect("skiff shares it with tern");
    talked(&mut near, &mut far);
    talked(&mut near, &mut far);
    assert_eq!(
        (ledgers.shares(HELD), readme(&tern, HELD)),
        (true, Some("# Skiff's own\n".to_owned())),
        "a quest its maker gives it since is shared on tern as its maker's"
    );
}

#[test]
fn a_maker_names_to_a_worker_the_quests_it_named_that_the_maker_knows_and_never_gave_it() {
    const BEGAN: &str = "QEST-20261216-BEGAN1";
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    written(&skiff, HELD, "# Skiff's own\n");
    skiff.write("README.md", "# Given to tern\n");
    let given = skiff.places.offer_to("tern", QUEST, &[]);
    given.expect("skiff shares it with tern");
    let mut near = skiff.exchange(&tern).for_worker();
    near.made = Made::ByThisEnd;
    near.look().expect("skiff looks");
    // Tern names one skiff holds and never gave it, one skiff gave
    // it, and one tern began.
    let named = near.hear(word(&[HELD, QUEST, BEGAN], &[]));
    named.expect("skiff hears what tern shares");
    let known = |says: Vec<Say>| -> Vec<Option<serde_json::Value>> {
        let shares = says.iter().filter(|say| matches!(say, Say::Shares { .. }));
        shares
            .map(|say| {
                let said = serde_json::to_value(say).expect("a word that crosses a link");
                said.pointer("/Shares/known").cloned()
            })
            .collect()
    };
    assert_eq!(
        known(near.look().expect("skiff looks again")),
        [Some(serde_json::json!([HELD]))],
        "skiff says what it shares again, naming the one quest it knows and never gave tern"
    );
    assert_eq!(
        known(near.look().expect("skiff looks a third time")),
        Vec::<Option<serde_json::Value>>::new(),
        "and says it no more while tern names no other such quest"
    );
}
