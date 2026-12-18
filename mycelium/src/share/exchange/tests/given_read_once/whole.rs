//! Who was given what is read into one table for the node, which
//! every link looks its own hyphae up in: of a node with 47
//! links, 87 machines with marks and 1,541 marks, each link asked
//! every machine of each hypha it serves and laid every mark's
//! name in sets of its own, at each look that read the marks. The
//! table answers as the marks do for every machine and hypha, is
//! made once for all the links, and is made anew as a gift is
//! heard to move or the gifts are found moved at another time.

use super::super::super::super::moved::{Marks, Recalled, Whole, recalled_apart};
use super::super::super::gifts_moved::HELD_BY;
use super::super::super::given_kept::NAMED_ASKED;
use super::*;

/// A third hypha, which one machine alone is given.
const THIRD: &str = "QEST-20261218-WHOLE3";

/// A fourth, which no machine is given.
const NEITHER: &str = "QEST-20261218-WHOLE4";

/// A name among a machine's marks that is no hypha's.
const NOTES: &str = "notes.txt";

/// The machines beside tern that skiff's marks are laid for by
/// [`laid`], and one more that holds a link and no mark.
const MACHINES: [&str; 7] = [
    "gull", "heron", "kestrel", "osprey", "plover", "wren", "ibis",
];

/// Lays skiff's marks by hand, one machine of each kind: gull
/// holds two hyphae and writes one; heron holds one and has a
/// session on another that it alone is given; kestrel has a
/// folder with no mark in it; osprey's mark of the one hypha is a
/// folder, which stands and can't be read; wren's is a link to
/// nothing, which doesn't stand, beside a name that is no
/// hypha's; plover's folder of marks is a file, which can't be
/// listed; one by a name no worker keeps holds the one hypha; and
/// tern, a link's other end, holds it too.
fn laid(skiff: &Machine) {
    marked(skiff, "gull", QUEST, WRITES);
    marked(skiff, "gull", BESIDE, b"");
    marked(skiff, "heron", QUEST, ATTACHED);
    marked(skiff, "heron", THIRD, SESSION);
    fs::create_dir_all(marks_of(skiff, "kestrel")).expect("a folder with no mark");
    fs::create_dir_all(marks_of(skiff, "osprey").join(QUEST)).expect("a folder for a mark");
    marked(skiff, "wren", NOTES, b"");
    let nowhere = marks_of(skiff, "wren").join(BESIDE);
    std::os::unix::fs::symlink("nowhere", nowhere).expect("a link to nothing");
    fs::write(marks_of(skiff, "plover"), "").expect("a file for a folder");
    marked(skiff, "a.b", QUEST, WRITES);
    marked(skiff, "tern", QUEST, WRITES);
}

/// The hyphae a link asks of: the four, and the name that is none.
fn asked_of() -> BTreeSet<String> {
    let ids = [QUEST, BESIDE, THIRD, NEITHER, NOTES];
    ids.into_iter().map(str::to_owned).collect()
}

/// Skiff's end of a link with `other`, a worker a provider lent
/// that skiff made, whose looks go by `table`.
fn lent_by(skiff: &Machine, other: &Machine, table: &Arc<Moved>) -> Exchange {
    let mut near = skiff.exchange(other).for_worker();
    near.made = Made::ByThisEnd;
    near.rest.moved = Arc::clone(table);
    near.judged_by(noting_judge)
}

/// Has each of `links` name who was given `quests`, as its look
/// does, and says how many times a machine's marks were listed
/// for them all.
fn listed_for(links: &mut [Exchange], quests: &[&str]) -> u64 {
    let before = NAMED_ASKED.get();
    for near in links {
        let told = |id: &&str| ((*id).to_owned(), Told::default());
        let mut shares: BTreeMap<String, Told> = quests.iter().map(told).collect();
        near.name_given(&mut shares);
        near.told = shares;
    }
    NAMED_ASKED.get() - before
}

/// Skiff, four machines given the one hypha by marks laid by
/// hand, gull to write it and kestrel a session on it, a table
/// told by hand, and skiff's links with three workers given
/// nothing.
fn three_links() -> (Machine, Arc<Moved>, Vec<Exchange>) {
    let skiff = Machine::new("skiff");
    marked(&skiff, "gull", QUEST, WRITES);
    marked(&skiff, "heron", QUEST, ATTACHED);
    marked(&skiff, "kestrel", QUEST, SESSION);
    marked(&skiff, "wren", QUEST, b"");
    let table = Moved::by_hand(&skiff.places.state);
    let others = ["tern", "osprey", "plover"].map(Machine::new);
    let links = others.iter().map(|other| lent_by(&skiff, other, &table));
    let links = links.collect();
    (skiff, table, links)
}

// The table is held to the marks themselves, read as each link
// read them, for every machine at a link's other end and every
// hypha asked of: a machine that holds one, one that writes it,
// one that holds none, one with no marks, a mark that can't be
// read, one that doesn't stand, and a folder that can't be listed.
#[test]
fn the_table_answers_as_the_marks_do_for_every_machine_and_hypha() {
    let skiff = Machine::new("skiff");
    laid(&skiff);
    let table = Moved::by_hand(&skiff.places.state);
    let _looking = table.looking();
    let quests = asked_of();
    for other in MACHINES.into_iter().chain(["tern"]).map(Machine::new) {
        let mut near = skiff.exchange(&other);
        given_asked_here();
        let given = near.given_beside(&quests);
        let asked = given_asked_here();
        let marks = skiff.places.given_beside(other.name, &quests);
        assert_eq!(given, marks, "who holds each beside {}", other.name);
        let each = near.given_each();
        let each = each
            .iter()
            .map(|(name, given)| (name.clone(), given.clone()));
        let each: BTreeMap<String, BTreeSet<String>> = each.collect();
        let marks = skiff.places.given_each(other.name);
        assert_eq!(each, marks, "what each holds beside {}", other.name);
        let unlisted = if other.name == "plover" {
            0
        } else {
            quests.len()
        };
        assert_eq!(
            asked.len(),
            unlisted,
            "and a mark is asked of one by one only of the machine whose marks can't be \
             listed, which is none beside itself: {asked:?}"
        );
    }
}

// Whoever reads the table for one machine and one hypha, as what
// judges a machine's reach does, is to tell a machine whose marks
// it read whole, of which it says each hypha held and no other,
// from one it says nothing of: a machine with a folder and no
// mark is the first, and one whose folder can't be listed, one
// by a name no worker keeps and one with no folder are the last.
#[test]
fn the_table_says_which_machines_marks_it_read_whole_and_holds_as_they_do() {
    let skiff = Machine::new("skiff");
    laid(&skiff);
    let table = Moved::by_hand(&skiff.places.state);
    let _looking = table.looking();
    let whole = skiff.places.given_whole();
    assert!(
        whole.is_some(),
        "a table is to be had of a state told by hand"
    );
    let Some(whole) = whole else {
        return;
    };
    let read = |machine: &str| whole.named.contains_key(machine) && !whole.unsure.contains(machine);
    let machines = MACHINES.into_iter().chain(["tern", "a.b"]);
    let whole_read: Vec<&str> = machines.clone().filter(|machine| read(machine)).collect();
    assert_eq!(
        whole_read,
        ["gull", "heron", "kestrel", "osprey", "wren", "tern"],
        "the machines whose marks were listed whole, one with no mark among them"
    );
    for machine in machines {
        for id in asked_of() {
            let held = whole.holds.get(&id);
            let held = held.is_some_and(|names| names.contains(machine));
            let marks = read(machine) && skiff.places.given(machine, &id);
            assert_eq!(held, marks, "whether {machine} holds {id}");
        }
    }
}

// L links and M machines listed the marks L times M at every look
// that read them: each link listed every machine's for itself.
#[test]
fn three_links_list_four_machines_marks_four_times_and_not_twelve() {
    let (_skiff, table, mut links) = three_links();
    let _looking = table.looking();
    assert_eq!(
        listed_for(&mut links, &[QUEST]),
        4,
        "the first link's look lists each machine's marks once, and the two after take \
         the table it made"
    );
    let told = &links[2].told[QUEST];
    let all = ["gull", "heron", "kestrel", "wren"].map(str::to_owned);
    assert_eq!(
        told.given,
        BTreeSet::from(all),
        "which names all four to the last"
    );
    let writers = ["gull", "kestrel"].map(str::to_owned);
    assert_eq!(
        told.writes,
        BTreeSet::from(writers),
        "and the two that write it, as their marks say"
    );
}

// A gift heard to move forgets the table, since any hypha's
// holders may have changed: the next look makes it anew, once.
#[test]
fn a_gift_heard_to_move_has_the_table_made_anew_once_for_three_links() {
    let (skiff, table, mut links) = three_links();
    let _looking = table.looking();
    listed_for(&mut links, &[QUEST]);
    let mark = marked(&skiff, "heron", BESIDE, b"");
    table.hear(&mark);
    assert_eq!(
        listed_for(&mut links, &[QUEST, BESIDE]),
        4,
        "one link lists the four machines' marks again, and the others take its table"
    );
    let given = &links[2].told[BESIDE].given;
    let heron = BTreeSet::from(["heron".to_owned()]);
    assert_eq!(given, &heron, "which holds the gift that moved");
}

// A table is kept by the time the gifts had last moved as it was
// made. A look that finds another time, as after a gift whose
// word the watch has yet to bring, takes nothing from that table.
#[test]
fn a_look_that_finds_the_gifts_moved_at_another_time_makes_the_table_anew() {
    let (skiff, table, mut links) = three_links();
    let _looking = table.looking();
    listed_for(&mut links, &[QUEST]);
    assert_eq!(
        listed_for(&mut links, &[QUEST]),
        0,
        "no look reads the marks where none moved and ten looks have not passed"
    );
    fs::write(skiff.places.state.join(HELD_BY), "").expect("the gifts' time moves");
    assert_eq!(
        listed_for(&mut links, &[QUEST]),
        4,
        "the first link to find the new time makes a table at it, and the two after, \
         which find that time too, take it"
    );
}

// Where the table of what moved can't say, nothing of the marks
// is kept, the table of who was given what among it: a look
// reads the marks as it always did, and the log says so once.
#[test]
fn a_look_with_no_table_to_be_had_reads_the_marks_itself_and_says_so_once() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    laid(&skiff);
    let mut near = skiff.exchange(&tern);
    let quests = asked_of();
    for _ in 0..3 {
        let given = near.given_beside(&quests);
        let marks = skiff.places.given_beside("tern", &quests);
        assert_eq!(given, marks, "who holds each, by the marks");
    }
    let said = crate::lines::said_holding("is read by tern's link itself");
    assert_eq!(said.len(), 1, "said once for the link: {said:?}");
}

// A node's ledgers move many times a second, and a table of every
// mark takes long enough to make that one moves meanwhile nearly
// each time: a table kept only where nothing moved would be made
// by every link in turn. A gift that moved meanwhile may be one
// the table read before it moved, so that one is not kept.
#[test]
fn a_table_made_while_a_ledger_moved_is_kept_and_one_made_while_a_gift_moved_is_not() {
    let skiff = Machine::new("skiff");
    let state = &skiff.places.state;
    let table = Moved::by_hand(state);
    let _looking = table.looking();
    let asked = || {
        let Recalled::Asked(asking) = recalled_apart(state, Marks::whole) else {
            panic!("no table is remembered, and one may be");
        };
        asking
    };
    let kept = || matches!(recalled_apart(state, Marks::whole), Recalled::Kept(_));
    let made = |marks: &mut Marks| marks.keep_whole(Arc::new(Whole::default()));

    let asking = asked();
    table.hear(&state.join("shared").join(format!("{QUEST}.json")));
    assert!(
        !kept(),
        "none is kept yet, and the memory is told of the ledger"
    );
    asking.keep_gifts(made);
    assert!(
        kept(),
        "a ledger that moved as it was made costs it nothing"
    );

    let gift = marks_of(&skiff, "gull").join(QUEST);
    table.hear(&gift);
    let asking = asked();
    table.hear(&gift);
    assert!(
        !kept(),
        "the gift forgot the table, and the memory is told of another"
    );
    asking.keep_gifts(made);
    assert!(!kept(), "a gift that moved as it was made leaves it unkept");
}
