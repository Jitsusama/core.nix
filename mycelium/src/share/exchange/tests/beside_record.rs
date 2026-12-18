//! A quest two workers of one maker were both given, crossing
//! between them over their own link: what the maker's word of who
//! writes it lets a worker take, with the maker silent, and what
//! never crosses so.

use super::*;

/// The key and the path of the file these cases write.
pub(super) const NOTES: &str = "attachments/notes.md";

/// The maker's end and a worker's of a link between them: osprey's
/// as of a worker it made, the worker's as made by it over a link a
/// pinned key proved.
pub(super) fn link_home(maker: &Machine, worker: &Machine) -> (Exchange, Exchange) {
    let mut near = maker.exchange(worker).for_worker();
    near.made = Made::ByThisEnd;
    (near, worker.exchange(maker).made(Made::ByTheOther, true))
}

/// The maker's end and a worker's, talking as a link begun now
/// would until neither has more to say.
pub(super) fn told_by(maker: &Machine, worker: &Machine) {
    let (mut near, mut far) = link_home(maker, worker);
    talk(&mut near, &mut far);
}

/// Osprey, which shares [`QUEST`] and made skiff and tern; skiff,
/// given the quest to write; and tern, given it to write too or
/// only to read, as `tern_writes` says. Each worker has talked with
/// osprey once, so each holds the quest and osprey's word of the
/// other, and osprey says nothing after.
pub(super) fn made_two(tern_writes: bool) -> (Machine, Machine, Machine) {
    let osprey = Machine::new("osprey");
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    shared(&osprey, QUEST, "# Shared\n");
    let places = &osprey.places;
    places
        .give_to_write("skiff", QUEST)
        .expect("given to skiff");
    let given = if tern_writes {
        places.give_to_write("tern", QUEST)
    } else {
        places.give("tern", QUEST)
    };
    given.expect("given to tern");
    told_by(&osprey, &skiff);
    told_by(&osprey, &tern);
    (osprey, skiff, tern)
}

/// Skiff and tern talk over their own link until neither has more
/// to say, on ends that live as long as the link would.
pub(super) fn talk_beside(ends: &mut (Exchange, Exchange)) {
    talk(&mut ends.0, &mut ends.1);
}

/// The names in the folder [`NOTES`] lies in, on `machine`.
pub(super) fn attached(machine: &Machine) -> Vec<String> {
    let folder = machine.places.quests.join(QUEST).join("attachments");
    let names = fs::read_dir(folder).expect("the folder").flatten();
    let mut names: Vec<String> = names
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

// KP0L6A's row 8e2ba492: no machine in the middle between two cloud
// machines. The machine that made both says nothing from before the
// file is written until the worker beside has it.
#[test]
fn a_file_a_worker_writes_reaches_the_worker_beside_it_with_their_maker_silent() {
    let (_osprey, skiff, tern) = made_two(false);
    skiff.write(NOTES, "written on skiff\n");
    talk_beside(&mut beside(&skiff, &tern));
    assert_eq!(
        tern.read(NOTES).as_deref(),
        Some("written on skiff\n"),
        "tern was given the quest and skiff writes it, by their maker's kept word"
    );
}

// The gap HMP0QA found on a machine's own word, by the maker's:
// skiff heard that tern was given the quest before tern heard that
// skiff writes it, and said what it wrote to a tern that took
// nothing from it yet. Tern let it go and skiff says nothing twice,
// so the file waited for their link to be made again.
#[test]
fn a_file_said_before_the_worker_beside_heard_who_writes_the_quest_crosses_once_it_hears() {
    let osprey = Machine::new("osprey");
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    shared(&osprey, QUEST, "# Shared\n");
    for worker in ["skiff", "tern"] {
        let given = osprey.places.give_to_write(worker, QUEST);
        given.expect("given to write");
    }
    told_by(&osprey, &skiff);
    skiff.write(NOTES, "written on skiff\n");
    let mut ends = beside(&skiff, &tern);
    talk_beside(&mut ends);
    assert_eq!(
        tern.read(NOTES),
        None,
        "the control: tern, told nothing yet, takes nothing skiff said"
    );

    told_by(&osprey, &tern);
    assert_eq!(
        (tern.read("README.md").as_deref(), tern.read(NOTES)),
        (Some("# Shared\n"), None),
        "the control: osprey gave tern the quest, and holds none of what skiff wrote"
    );
    talk_beside(&mut ends);
    talk_beside(&mut ends);
    assert_eq!(
        tern.read(NOTES).as_deref(),
        Some("written on skiff\n"),
        "what skiff said before tern heard that it writes the quest crosses once tern has"
    );
}

#[test]
fn a_change_by_a_worker_its_maker_never_said_writes_is_turned_away_and_said_once() {
    let (_osprey, skiff, tern) = made_two(false);
    skiff.write(NOTES, "written on skiff\n");
    let mut ends = beside(&skiff, &tern);
    talk_beside(&mut ends);
    assert!(
        tern.read(NOTES).is_some(),
        "the control: skiff's file crossed"
    );
    let turned = "which the machine that made both never said it writes";
    assert!(
        said_holding(turned).is_empty(),
        "what tern holds as skiff sent it is no change of tern's"
    );

    tern.write(NOTES, "written over on tern, which only reads the quest\n");
    talk_beside(&mut ends);
    talk_beside(&mut ends);
    assert_eq!(
        skiff.read(NOTES).as_deref(),
        Some("written on skiff\n"),
        "skiff takes nothing of a worker its maker never said writes the quest"
    );
    let said = said_holding(turned);
    assert_eq!(said.len(), 1, "said once a link for the quest: {said:?}");
    let line = said.first().map_or("", String::as_str);
    assert!(
        line.starts_with("tern, a worker beside this one, changed"),
        "the machine comes first: {line}"
    );
    assert!(
        line.ends_with("a share to write made on that machine does"),
        "it ends on what gives the quest to write: {line}"
    );
    assert!(line.len() < 240, "under 240 characters: {line}");
}

#[test]
fn what_two_workers_wrote_apart_waits_for_the_machine_that_made_them() {
    let (_osprey, skiff, tern) = made_two(true);
    skiff.write("attachments/only.md", "on skiff alone\n");
    skiff.write(NOTES, "skiff's text\n");
    tern.write(NOTES, "tern's text\n");
    let mut ends = beside(&skiff, &tern);
    talk_beside(&mut ends);
    talk_beside(&mut ends);
    assert_eq!(
        tern.read("attachments/only.md").as_deref(),
        Some("on skiff alone\n"),
        "the control: a file one of them wrote crosses"
    );
    let held = (skiff.read(NOTES), tern.read(NOTES));
    assert_eq!(
        held,
        (
            Some("skiff's text\n".to_owned()),
            Some("tern's text\n".to_owned())
        ),
        "each keeps its own text of the file both wrote"
    );
    let names = ["notes.md", "only.md"];
    assert_eq!(
        attached(&skiff),
        names,
        "and nothing is laid beside on skiff"
    );
    assert_eq!(attached(&tern), names, "nor on tern");
}

/// Whether `machine`, on a link to osprey begun now, says it holds
/// [`NOTES`] as its first look says all it holds.
fn says_notes_home(machine: &Machine, osprey: &Machine) -> bool {
    let mut home = machine.exchange(osprey).made(Made::ByTheOther, true);
    home.watch.hear_anything();
    let says = home.look().expect("the look stands");
    let key = format!("record/{NOTES}");
    says.iter().any(|say| match say {
        Say::Holds { quest, files } => quest == QUEST && files.contains_key(&key),
        _ => false,
    })
}

// Said on, the maker would ask for the file as tern's own writing,
// judge it against what tern last said it held, and lay it beside
// its own copy.
#[test]
fn a_text_taken_from_the_worker_beside_is_said_to_the_maker_only_once_the_maker_holds_it() {
    let (osprey, skiff, tern) = made_two(true);
    skiff.write(NOTES, "written on skiff\n");
    talk_beside(&mut beside(&skiff, &tern));
    assert!(
        tern.read(NOTES).is_some(),
        "the control: tern took skiff's file"
    );
    assert!(
        !says_notes_home(&tern, &osprey),
        "tern says nothing to osprey of a text skiff wrote, which osprey hasn't said"
    );

    told_by(&osprey, &skiff);
    told_by(&osprey, &tern);
    assert!(
        says_notes_home(&tern, &osprey),
        "osprey holds the text now and said so, so tern says it holds it too"
    );
    assert_eq!(
        attached(&osprey),
        ["notes.md"],
        "and osprey laid no copy beside"
    );
}

/// The files of [`QUEST`] osprey holds that tern, as osprey last
/// heard it, lacks at osprey's versions: what a wait on osprey for
/// the quest to reach tern reads and names as lacking.
pub(super) fn lacked_by_tern(osprey: &Machine) -> Vec<String> {
    let here = crate::share::reached::holds_here(&osprey.places, QUEST, "osprey")
        .expect("what osprey holds");
    let ledger = osprey.places.ledgers().read(QUEST).expect("its ledger");
    let (told, read) = (ledger.theirs.get("tern"), ledger.read.get("tern"));
    let there = told.or(read).cloned().unwrap_or_default();
    crate::share::reached::lacking(&here, &there)
}

/// What `machine`'s ledger holds of [`NOTES`].
pub(super) fn notes_held(machine: &Machine) -> State {
    let ledger = machine.places.ledgers().read(QUEST).expect("its ledger");
    ledger.state_of(&format!("record/{NOTES}"))
}

// Seen on two workers of one maker: one held a file the other wrote,
// the maker took the same text from the writer, and a wait on the
// maker for the quest to reach the first read it as lacking that
// file for as long as its link to that worker stood. The writer had
// said on, over the two workers' own link, the version the maker
// made of the text as it took it, before the maker's own word of it
// came. That word then changes nothing the worker holds, so no look
// of that link finds the file to say unless it is kept for one.
#[test]
fn a_text_held_beside_at_the_makers_version_is_said_once_the_maker_says_it() {
    let (osprey, skiff, tern) = made_two(true);
    let (mut near, mut far) = link_home(&osprey, &tern);
    talk(&mut near, &mut far);
    let mut ends = beside(&skiff, &tern);
    skiff.write(NOTES, "written on skiff\n");
    talk_beside(&mut ends);
    talk(&mut near, &mut far);
    assert_eq!(
        (tern.read(NOTES).is_some(), osprey.read(NOTES)),
        (true, None),
        "the control: tern took skiff's file and said nothing of it to osprey"
    );

    told_by(&osprey, &skiff);
    talk_beside(&mut ends);
    assert_eq!(
        (osprey.read(NOTES).is_some(), notes_held(&tern)),
        (true, notes_held(&osprey)),
        "the control: osprey took skiff's file, and skiff said on the version it made"
    );
    talk(&mut near, &mut far);
    talk(&mut near, &mut far);
    assert_eq!(
        lacked_by_tern(&osprey),
        Vec::<String>::new(),
        "osprey said the text on the link that stood, so tern says there it holds it"
    );
    let laid = attached(&osprey);
    assert_eq!(laid, ["notes.md"], "and osprey lays no copy beside its own");
}

#[test]
fn a_worker_the_maker_gives_a_quest_no_longer_is_said_and_taken_nothing_more() {
    let (osprey, skiff, tern) = made_two(true);
    tern.write(NOTES, "written on tern\n");
    let mut ends = beside(&skiff, &tern);
    talk_beside(&mut ends);
    assert!(
        skiff.read(NOTES).is_some(),
        "the control: skiff took tern's file"
    );

    osprey.places.take_back("tern", QUEST).expect("taken back");
    told_by(&osprey, &skiff);
    tern.write(
        "attachments/later.md",
        "written once the quest was taken back\n",
    );
    skiff.write("attachments/after.md", "written on skiff after\n");
    talk_beside(&mut ends);
    assert_eq!(
        skiff.read("attachments/later.md"),
        None,
        "skiff's maker names tern no longer, so skiff takes nothing more from it"
    );
    assert_eq!(
        tern.read("attachments/after.md"),
        None,
        "and says it nothing more of the quest"
    );
}

#[test]
fn no_deletion_and_no_harness_log_cross_between_two_workers() {
    let (_osprey, skiff, tern) = made_two(true);
    skiff.write(NOTES, "written on skiff\n");
    skiff.write("harness.log", "a line of skiff's harness\n");
    let mut ends = beside(&skiff, &tern);
    talk_beside(&mut ends);
    assert!(
        tern.read(NOTES).is_some(),
        "the control: skiff's file crossed"
    );
    assert_eq!(
        tern.read("harness.log"),
        None,
        "a harness log is no file a worker may write on another machine"
    );

    let notes = skiff.places.quests.join(QUEST).join(NOTES);
    fs::remove_file(notes).expect("deleted on skiff");
    talk_beside(&mut ends);
    talk_beside(&mut ends);
    assert_eq!(
        tern.read(NOTES).as_deref(),
        Some("written on skiff\n"),
        "a deletion on the worker beside is never taken"
    );
}

#[test]
fn a_file_cut_to_nothing_on_a_worker_is_not_taken_by_the_worker_beside_it() {
    let (_osprey, skiff, tern) = made_two(true);
    skiff.write(NOTES, "written on skiff\n");
    let mut ends = beside(&skiff, &tern);
    talk_beside(&mut ends);
    assert!(
        tern.read(NOTES).is_some(),
        "the control: skiff's file crossed"
    );

    skiff.write(NOTES, "");
    talk_beside(&mut ends);
    talk_beside(&mut ends);
    assert_eq!(
        tern.read(NOTES).as_deref(),
        Some("written on skiff\n"),
        "a copy that holds nothing loses what a deletion does, and is let be"
    );
}

#[test]
fn a_readme_a_secret_and_a_large_attachment_stay_from_the_worker_beside() {
    let (_osprey, skiff, tern) = made_two(true);
    let large = "x".repeat(usize::try_from(READER_LARGEST).expect("it fits") + 1);
    skiff.write(NOTES, "written on skiff\n");
    skiff.write("README.md", "# Shared\n\nChanged on skiff.\n");
    skiff.write("attachments/large.txt", &large);
    skiff.write("attachments/id_rsa", "a key held on skiff\n");
    let mut ends = beside(&skiff, &tern);
    talk_beside(&mut ends);
    talk_beside(&mut ends);
    assert!(
        tern.read(NOTES).is_some(),
        "the control: skiff's file crossed"
    );
    assert_eq!(
        tern.read("README.md").as_deref(),
        Some("# Shared\n"),
        "a README crosses by the maker alone, which keeps the rules of a quest's end"
    );
    assert_eq!(
        attached(&tern),
        ["notes.md"],
        "and what stays home from a worker that only reads stays from one beside"
    );
}

#[test]
fn the_makers_word_of_who_writes_is_kept_as_a_mark_and_taken_out_as_it_says() {
    let (osprey, skiff, _tern) = made_two(true);
    let pair = skiff.places.state.join("siblings/tern").join(QUEST);
    assert!(
        pair.join("given").is_file(),
        "osprey gave tern the quest, and skiff keeps that word"
    );
    assert!(
        pair.join("writes").is_file(),
        "osprey gave tern the quest to write, and skiff keeps that word too"
    );

    let places = &osprey.places;
    places.take_back("tern", QUEST).expect("taken back");
    places.give("tern", QUEST).expect("given to read");
    told_by(&osprey, &skiff);
    assert!(
        pair.join("given").is_file(),
        "given it only to read now, tern is kept as given the quest still"
    );
    assert!(
        !pair.join("writes").exists(),
        "given it only to read now, tern is kept as writing it no more"
    );
}

/// The file a session of skiff's packed for a carry, in skiff's own
/// folder of the handover.
const PACKED: &str = "handover/skiff/session.jsonl";

/// Skiff's session packs its file and skiff gives tern the quest, as
/// a carry gives it.
fn packed_and_given(skiff: &Machine) {
    left_in_scratch(skiff, QUEST, PACKED, b"its talk\n");
    skiff.places.name_scratch(QUEST, HANDOVER).expect("named");
    let given = skiff.places.give("tern", QUEST);
    given.expect("given, as a carry gives it");
}

// An emptying gives each hypha to the machine landed on before it
// carries the session there, so the two workers share the hypha's
// record first: the leaving one's link looks at the handover with
// the record and keeps it back. What stands there is said once the
// carry gives the hypha.
#[test]
fn a_handover_that_stood_before_the_carrys_gift_crosses_once_the_hypha_is_given() {
    let (_osprey, skiff, tern) = made_two(true);
    left_in_scratch(&skiff, QUEST, PACKED, b"its talk\n");
    skiff.places.name_scratch(QUEST, HANDOVER).expect("named");
    let mut ends = beside(&skiff, &tern);
    talk_beside(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, PACKED),
        None,
        "the control: given the quest for no carry, tern is said none of its handover"
    );

    packed_and_given(&skiff);
    let marked = tern.places.take_for_a_carry("skiff", QUEST);
    marked.expect("marked, as an arrival marks it");
    talk_beside(&mut ends);
    talk_beside(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, PACKED).as_deref(),
        Some(&b"its talk\n"[..]),
        "what stood in skiff's own folder of the handover before the gift lands on tern"
    );
    let (by_skiff, _) = talk_heard(&mut ends.0, &mut ends.1);
    assert_eq!(
        files_named(&by_skiff),
        BTreeSet::new(),
        "and it is said once: a look that finds nothing changed names no file again"
    );
}

// A carry gives the hypha and then asks the arrival, so the landing
// hears of the handover before its mark is made, and may look
// between the two. The two workers sharing the hypha's record
// already, what it kept of the handover waits for the mark.
#[test]
fn a_handover_said_before_its_mark_lands_though_the_landing_looked_between() {
    let (_osprey, skiff, tern) = made_two(true);
    let mut ends = beside(&skiff, &tern);
    talk_beside(&mut ends);
    packed_and_given(&skiff);
    talk_beside(&mut ends);
    let looked = ends.1.look().expect("tern looks before its mark is made");
    carry(looked, &mut ends.1, &mut ends.0);
    assert_eq!(
        in_scratch(&tern, QUEST, PACKED),
        None,
        "the control: unmarked, tern takes none of what skiff said of its handover"
    );

    let marked = tern.places.take_for_a_carry("skiff", QUEST);
    marked.expect("marked, as an arrival marks it");
    talk_beside(&mut ends);
    talk_beside(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, PACKED).as_deref(),
        Some(&b"its talk\n"[..]),
        "what skiff said before the mark lands once tern is marked as taking it"
    );
    let later = "handover/skiff/session.started";
    left_in_scratch(&skiff, QUEST, later, b"started\n");
    talk_beside(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, later).as_deref(),
        Some(&b"started\n"[..]),
        "and so does a file skiff's session wrote there after"
    );
}

// A handover named and given before anything is packed in it: the
// landing hears that the leaving worker shares it before the mark
// is made, with nothing of it to keep. Marked, it takes the
// handover up, so what is packed after lands.
#[test]
fn a_handover_packed_after_its_mark_lands_where_it_was_shared_before_the_mark() {
    let (_osprey, skiff, tern) = made_two(true);
    let mut ends = beside(&skiff, &tern);
    talk_beside(&mut ends);
    let own = skiff.places.scratch.join(QUEST).join("handover/skiff");
    fs::create_dir_all(own).expect("skiff's own folder of the handover");
    skiff.places.name_scratch(QUEST, HANDOVER).expect("named");
    let given = skiff.places.give("tern", QUEST);
    given.expect("given, as a carry gives it");
    talk_beside(&mut ends);
    let marked = tern.places.take_for_a_carry("skiff", QUEST);
    marked.expect("marked, as an arrival marks it");
    talk_beside(&mut ends);

    left_in_scratch(&skiff, QUEST, PACKED, b"its talk\n");
    talk_beside(&mut ends);
    talk_beside(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, PACKED).as_deref(),
        Some(&b"its talk\n"[..]),
        "what skiff packed after tern was marked lands, the handover taken up at the mark"
    );
}
