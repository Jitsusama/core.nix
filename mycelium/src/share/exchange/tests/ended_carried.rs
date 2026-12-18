//! A session carried to a worker machine beside the one it rests
//! on, on that machine's own word, of a quest that ended there:
//! its handover crossing on the two machines' own link, what holds
//! the quest's end off on each of the two while it does, for how
//! long, and what that hold leaves as it was. A live quest carried
//! so is among them, since its share on the machine landed on was
//! ended by the same word of the machine that made both.

use super::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

mod landed_record;

/// What skiff's session left in skiff's own folder of the handover.
const HANDED: &str = "handover/skiff/session.jsonl";

/// A file of the same folder laid after the carry's first.
const LATER: &str = "handover/skiff/later.bundle";

/// A second quest osprey gave both workers, so each has heard what
/// its maker shares with it.
const OTHER: &str = "QEST-20261013-4UHC5R";

/// Past how long a carry's mark holds an end off.
const LONG_AGO: Duration = Duration::from_secs(7 * 60 * 60);

/// Osprey, which made skiff and tern; skiff, which carries a
/// session of [`QUEST`] to tern on its own word; and the three
/// links between them, which stand from before the carry.
struct Carried {
    osprey: Machine,
    skiff: Machine,
    tern: Machine,
    /// Osprey's end and skiff's of their link.
    with_skiff: (Exchange, Exchange),
    /// Osprey's end and tern's of their link.
    with_tern: (Exchange, Exchange),
    /// Skiff's end and tern's of the two workers' own link.
    beside: (Exchange, Exchange),
    /// Whether anything works in skiff's scratch, as a carry that
    /// holds its session's done file open does.
    works: Arc<AtomicBool>,
}

impl Carried {
    /// Skiff and osprey talk until neither has more to say.
    fn skiff_hears_its_maker(&mut self) {
        talk(&mut self.with_skiff.0, &mut self.with_skiff.1);
    }

    /// Tern and osprey talk until neither has more to say.
    fn tern_hears_its_maker(&mut self) {
        talk(&mut self.with_tern.0, &mut self.with_tern.1);
    }

    /// Skiff and tern talk until neither has more to say.
    fn the_two_talk(&mut self) {
        talk(&mut self.beside.0, &mut self.beside.1);
    }

    /// Each link talks once: skiff's to its maker, the two
    /// workers' own, then tern's to its maker.
    fn each_link_talks(&mut self) {
        self.skiff_hears_its_maker();
        self.the_two_talk();
        self.tern_hears_its_maker();
    }

    /// The carry started its session on tern, so nothing of it
    /// works in skiff's scratch any more.
    fn the_carry_lets_go(&self) {
        self.works.store(false, Ordering::SeqCst);
    }
}

/// Osprey's end and `worker`'s of the link between osprey and a
/// machine it made, which a pinned key let in.
fn maker_and(osprey: &Machine, worker: &Machine) -> (Exchange, Exchange) {
    let far = worker.exchange(osprey).made(Made::ByTheOther, true);
    let mut home = osprey.exchange(worker).for_worker();
    home.made = Made::ByThisEnd;
    (home, far)
}

/// The three of [`Carried`] as far as the marks of a carry of a
/// session from skiff to tern on skiff's own word. Osprey shared
/// [`QUEST`] and gave it to skiff to write, and said nothing of
/// tern and that quest. Where it `ends`, skiff's session then wrote
/// that the quest ended, and the links talked until osprey and
/// skiff each stopped sharing it, as a quest's end leaves them.
/// Then the session left its handover, and the carry shared the
/// quest with its handover, gave tern the quest to write and was
/// let by tern on skiff's own word. Something `works` in skiff's
/// scratch from then, or nothing does.
fn carried(ends: bool, works: bool) -> Carried {
    let osprey = Machine::new("osprey");
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    shared(&osprey, QUEST, &shared_readme("active"));
    shared(&osprey, OTHER, "# Other\n");
    for (worker, id) in [("skiff", QUEST), ("skiff", OTHER), ("tern", OTHER)] {
        let given = osprey.places.give_to_write(worker, id);
        given.expect("given to write");
    }
    let held = Arc::new(AtomicBool::new(false));
    let mut with_skiff = maker_and(&osprey, &skiff);
    with_skiff.1.users = Box::new(Working(held.clone()));
    let mut beside = beside(&skiff, &tern);
    beside.0.users = Box::new(Working(held.clone()));
    let with_tern = maker_and(&osprey, &tern);
    let mut all = Carried {
        osprey,
        skiff,
        tern,
        with_skiff,
        with_tern,
        beside,
        works: held,
    };
    all.each_link_talks();
    if ends {
        all.skiff.write("README.md", &shared_readme("concluded"));
        for _ in 0..4 {
            all.skiff_hears_its_maker();
        }
        all.each_link_talks();
        let shares = |machine: &Machine| machine.places.ledgers().shares(QUEST);
        assert!(
            !shares(&all.osprey) && !shares(&all.skiff),
            "the quest's end stopped its share on osprey and on skiff"
        );
    }
    all.works.store(works, Ordering::SeqCst);
    carries_on_its_word(&all);
    all
}

/// Skiff's session leaves its handover, and the carry shares the
/// quest with its handover, gives tern the quest to write and is
/// let by tern on skiff's own word.
fn carries_on_its_word(all: &Carried) {
    left_in_scratch(&all.skiff, QUEST, HANDED, b"its talk\n");
    let places = &all.skiff.places;
    let offered = places.offer(QUEST, &[HANDOVER.to_owned()]);
    offered.expect("shared with its handover");
    let given = places.give_to_write_for_a_carry("tern", QUEST, "carry-1");
    given.expect("given to write for the carry");
    let stands = places.carrys_gift_stands("tern", QUEST);
    stands.expect("the carry shared the quest");
    let marking = all.tern.places.marking("skiff", QUEST, None, true);
    let let_there = marking.on_its_word().make();
    let_there.expect("tern holds nothing of it");
}

/// Whether `machine` shares [`QUEST`].
fn shares(machine: &Machine) -> bool {
    machine.places.ledgers().shares(QUEST)
}

/// Whether `machine` holds what skiff's session handed over.
fn holds_handed(machine: &Machine) -> bool {
    in_scratch(machine, QUEST, HANDED).as_deref() == Some(&b"its talk\n"[..])
}

/// Says tern's mark of skiff's own word was made [`LONG_AGO`].
fn word_made_long_ago(tern: &Machine) {
    let pair = tern.places.state.join("siblings/skiff").join(QUEST);
    let then = clock() - LONG_AGO.as_nanos();
    fs::write(pair.join("on-its-word"), format!("{then}\n")).expect("its mark dated");
}

/// Says skiff's gift of the quest to tern was written [`LONG_AGO`].
fn gift_made_long_ago(skiff: &Machine) {
    let mark = skiff.places.state.join("given/tern").join(QUEST);
    let opened = fs::File::options().write(true).open(mark);
    let timed = opened.and_then(|file| file.set_modified(SystemTime::now() - LONG_AGO));
    timed.expect("its gift dated");
}

// A session whose quest had ended on the machine it rested on
// could not be carried off it, so a machine holding one could not
// be emptied. An ended quest was carried with none of its scratch,
// the handover its session wrote after the end among it.
#[test]
fn an_ended_quests_handover_crosses_with_a_session_carried_beside_on_its_machines_own_word() {
    let mut all = carried(true, true);
    all.skiff_hears_its_maker();
    all.the_two_talk();
    assert_eq!(
        all.tern.read("README.md"),
        Some(shared_readme("concluded")),
        "the control: the quest's README crossed on skiff's word, saying it ended"
    );
    assert!(
        holds_handed(&all.tern),
        "tern holds what skiff's session handed over, though the quest ended on skiff"
    );
}

// The machine landed on holds a README that says the quest ended,
// and the machine that made it never named the quest to it, which
// reads as ended there too: the next look to its maker took the
// handover away a look after it came.
#[test]
fn the_machine_landed_on_keeps_an_ended_quests_handover_as_its_maker_looks() {
    let mut all = carried(true, true);
    all.skiff_hears_its_maker();
    all.the_two_talk();
    for _ in 0..2 {
        all.tern_hears_its_maker();
    }
    assert!(
        holds_handed(&all.tern),
        "tern's looks to osprey take away nothing of a handover a carry just brought"
    );
    assert!(
        shares(&all.tern),
        "and tern shares the quest still, so what skiff hands over next crosses too"
    );
}

// The maker names back a quest a worker names that it knows and
// never gave it, which ended the share on the machine landed on
// a round after the session came: what the machine left handed
// over after that, as a carry's trees are, never crossed.
#[test]
fn a_live_quest_carried_on_a_machines_own_word_is_shared_on_once_the_maker_says_it_knows_it() {
    let mut all = carried(false, true);
    for _ in 0..2 {
        all.each_link_talks();
    }
    assert!(
        holds_handed(&all.tern),
        "the control: the handover crossed on skiff's word"
    );
    left_in_scratch(&all.skiff, QUEST, LATER, b"a tree's bundle\n");
    all.the_carry_lets_go();
    for _ in 0..2 {
        all.each_link_talks();
    }
    assert_eq!(
        in_scratch(&all.tern, QUEST, LATER).as_deref(),
        Some(&b"a tree's bundle\n"[..]),
        "what skiff hands over after osprey said it knows the quest crosses to tern"
    );
    assert!(
        shares(&all.tern),
        "since tern's share of the quest stands through that word"
    );
}

#[test]
fn an_ended_quest_carried_on_a_machines_own_word_is_shared_on_once_the_maker_says_it_knows_it() {
    let mut all = carried(true, true);
    for _ in 0..2 {
        all.each_link_talks();
    }
    left_in_scratch(&all.skiff, QUEST, LATER, b"a tree's bundle\n");
    all.the_carry_lets_go();
    for _ in 0..2 {
        all.each_link_talks();
    }
    assert!(
        holds_handed(&all.tern),
        "tern holds what skiff's session handed over through every look"
    );
    assert_eq!(
        in_scratch(&all.tern, QUEST, LATER).as_deref(),
        Some(&b"a tree's bundle\n"[..]),
        "and what skiff hands over after osprey said it knows the quest"
    );
    assert!(
        shares(&all.skiff) && shares(&all.tern),
        "since both machines of the carry share the quest still"
    );
}

// With nothing at work in the handover, the machine left stopped
// the ended quest's share at its next look to its maker: the
// handover was taken away and the gift taken back before the two
// workers' own link had carried either.
#[test]
fn the_machine_left_keeps_an_ended_quests_handover_and_gift_with_nothing_at_work_in_it() {
    let mut all = carried(true, false);
    for _ in 0..2 {
        all.skiff_hears_its_maker();
    }
    assert!(
        holds_handed(&all.skiff),
        "skiff's looks to osprey take away nothing of a handover its carry shares"
    );
    assert!(
        all.skiff.places.given_to_write("tern", QUEST) && shares(&all.skiff),
        "and tern is given the quest to write still, which skiff shares"
    );
    all.the_two_talk();
    assert!(
        holds_handed(&all.tern),
        "so the handover crosses as the two workers' link next talks"
    );
}

#[test]
fn the_machine_landed_on_takes_an_ended_quests_scratch_away_six_hours_from_the_carrys_mark() {
    let mut all = carried(true, true);
    all.skiff_hears_its_maker();
    all.the_two_talk();
    assert!(
        holds_handed(&all.tern),
        "the control: the handover crossed on skiff's word"
    );
    word_made_long_ago(&all.tern);
    all.tern_hears_its_maker();
    assert!(
        !all.tern.places.scratch.join(QUEST).exists(),
        "a mark made seven hours ago holds nothing off: the ended quest's scratch goes"
    );
    assert!(
        !shares(&all.tern),
        "and tern shares the quest no longer, as any quest that ended"
    );
}

#[test]
fn the_machine_left_stops_an_ended_quests_share_six_hours_from_its_gift() {
    let mut all = carried(true, false);
    gift_made_long_ago(&all.skiff);
    all.skiff_hears_its_maker();
    assert!(
        !all.skiff.places.scratch.join(QUEST).exists(),
        "a gift written seven hours ago holds nothing off: the ended quest's scratch goes"
    );
    assert!(
        !shares(&all.skiff) && !all.skiff.places.given_to_write("tern", QUEST),
        "and skiff shares the quest no longer, and takes it back from tern"
    );
}

#[test]
fn what_a_session_writes_where_it_landed_comes_home_though_its_maker_knew_the_quest_first() {
    let mut all = carried(false, true);
    all.skiff_hears_its_maker();
    all.the_two_talk();
    assert!(
        holds_handed(&all.tern),
        "the control: the handover crossed on skiff's word"
    );
    word_made_long_ago(&all.tern);
    for _ in 0..3 {
        all.tern_hears_its_maker();
    }
    let home = &all.osprey.places;
    let gave = home.give_as_carried_beside("skiff", "tern", QUEST);
    gave.expect("osprey, told of the carry, gives tern a session on the quest");
    for _ in 0..2 {
        all.each_link_talks();
    }
    let tern = &all.tern;
    tern.write("attachments/after.md", "written on tern after\n");
    for _ in 0..3 {
        all.each_link_talks();
    }
    assert_eq!(
        all.osprey.read("attachments/after.md").as_deref(),
        Some("written on tern after\n"),
        "what the session writes on tern reaches osprey, which gave tern the quest after \
         it said it knows it"
    );
}

// A live quest's share on the machine landed on was ended by its
// maker's word that it knows the quest once the carry's mark was
// six hours old, with the session carried there writing on: what
// the machine left handed over after never crossed, and nothing
// said so to the session.
#[test]
fn a_live_quest_held_on_a_machines_own_word_is_shared_on_however_old_its_mark() {
    let mut all = carried(false, true);
    all.skiff_hears_its_maker();
    all.the_two_talk();
    assert!(
        holds_handed(&all.tern),
        "the control: the handover crossed on skiff's word"
    );
    word_made_long_ago(&all.tern);
    for _ in 0..3 {
        all.tern_hears_its_maker();
    }
    assert!(
        shares(&all.tern),
        "osprey's word that it knows the quest leaves tern's share of it, which tern \
         holds on skiff's own word by a mark made seven hours ago"
    );
    left_in_scratch(&all.skiff, QUEST, LATER, b"a tree's bundle\n");
    all.the_carry_lets_go();
    for _ in 0..2 {
        all.each_link_talks();
    }
    assert_eq!(
        in_scratch(&all.tern, QUEST, LATER).as_deref(),
        Some(&b"a tree's bundle\n"[..]),
        "so what skiff hands over seven hours on crosses to tern"
    );
}

// The machine that made both named the quest back before it heard
// of the carry and gave the machine landed on the quest: the share
// had ended there, so the gift found a record that wasn't shared
// and moved it aside, with what the session had written in it.
#[test]
fn what_a_session_wrote_where_it_landed_before_their_maker_gave_the_quest_comes_home() {
    let mut all = carried(false, true);
    all.skiff_hears_its_maker();
    all.the_two_talk();
    assert!(
        holds_handed(&all.tern),
        "the control: the handover crossed on skiff's word"
    );
    let tern = &all.tern;
    tern.write("attachments/before.md", "written on tern before\n");
    word_made_long_ago(&all.tern);
    for _ in 0..3 {
        all.tern_hears_its_maker();
    }
    let home = &all.osprey.places;
    let gave = home.give_as_carried_beside("skiff", "tern", QUEST);
    gave.expect("osprey, told of the carry, gives tern a session on the quest");
    for _ in 0..3 {
        all.each_link_talks();
    }
    assert_eq!(
        all.osprey.read("attachments/before.md").as_deref(),
        Some("written on tern before\n"),
        "what the session wrote on tern while osprey had given it nothing reaches osprey \
         once osprey gives tern the quest"
    );
    assert_eq!(
        all.tern.read("attachments/before.md").as_deref(),
        Some("written on tern before\n"),
        "and stands in tern's record of the quest, moved nowhere"
    );
}

#[test]
fn a_live_quest_taken_back_from_the_machine_left_has_its_share_ended_on_its_makers_word() {
    let mut all = carried(false, true);
    all.skiff_hears_its_maker();
    all.the_two_talk();
    assert!(
        holds_handed(&all.tern),
        "the control: the handover crossed on skiff's word"
    );
    let back = all.tern.places.take_back("skiff", QUEST);
    back.expect("taken back from skiff on tern");
    for _ in 0..3 {
        all.tern_hears_its_maker();
    }
    assert!(
        !shares(&all.tern),
        "a person's taking back took the mark of skiff's own word away, so osprey's word \
         that it knows the quest ends tern's share of it"
    );
}

#[test]
fn an_ended_quest_carried_beside_crosses_with_its_handover_alone_and_on_that_link_alone() {
    let mut all = carried(true, true);
    left_in_scratch(&all.skiff, QUEST, "notes/plan.md", b"notes\n");
    let named = all.skiff.places.name_scratch(QUEST, "notes");
    named.expect("its notes named");
    for _ in 0..2 {
        all.each_link_talks();
    }
    assert_eq!(
        in_scratch(&all.tern, QUEST, "notes/plan.md"),
        None,
        "nothing else of an ended quest's scratch crosses to tern"
    );
    assert_eq!(
        in_scratch(&all.osprey, QUEST, HANDED),
        None,
        "and its handover crosses to no machine but the one the session is carried to"
    );
}
