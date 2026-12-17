//! A record a worker machine keeps with no ledger, of a quest the
//! machine that made it shares with it, as their link looks: it
//! waits and moves aside for the maker's copy, and the worker's
//! node shares it as no quest made there.

use super::*;

/// Links tern, which keeps a record of [`QUEST`] and no ledger of
/// it, to skiff, which made it and shares that quest with it, given
/// to `write` or to read; and holds tern's record to moving aside
/// for skiff's copy.
fn moves_aside_for_the_makers_copy(write: bool) {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    skiff.write("README.md", "# Skiff's\n");
    tern.write("README.md", "# Tern's own\n");
    let given = skiff.places.offer_to("tern", QUEST, &[]);
    given.expect("skiff shares it with tern");
    if write {
        let given = skiff.places.give_to_write("tern", QUEST);
        given.expect("and gives it to tern to write");
    }
    let mut near = skiff.exchange(&tern).for_worker();
    near.made = Made::ByThisEnd;
    let mut far = tern.exchange(&skiff);
    far.made = Made::ByTheOther;
    talk(&mut near, &mut far);
    talk(&mut near, &mut far);
    assert_eq!(
        (skiff.read("README.md"), tern.read("README.md")),
        (
            Some("# Skiff's\n".to_owned()),
            Some("# Skiff's\n".to_owned())
        ),
        "skiff's copy stands on both"
    );
    assert_eq!(
        kept_aside(&tern, "README.md"),
        "# Tern's own\n",
        "and tern's own is kept aside"
    );
    assert_eq!(
        crate::lines::said_holding("a hypha made here that nothing had shared"),
        Vec::<String>::new(),
        "tern's node shares it as no quest made there"
    );
}

// A walk at the link's first look would share such a record as the
// worker's own before the maker's word of what it shares was heard:
// the maker takes nothing of a quest it gave to read, and the worker
// would keep its own copy for good.
#[test]
fn a_record_with_no_ledger_of_a_quest_the_maker_gives_to_read_moves_aside_for_its_copy() {
    moves_aside_for_the_makers_copy(false);
}

#[test]
fn a_record_with_no_ledger_of_a_quest_the_maker_gives_to_write_moves_aside_for_its_copy() {
    moves_aside_for_the_makers_copy(true);
}
