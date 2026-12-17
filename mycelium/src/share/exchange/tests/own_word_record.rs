//! A quest's record crossing with a session that a worker machine
//! carries to a worker machine beside it on its own word, the
//! machine that made both saying nothing of the two: what the
//! machine it lands on takes from the one it left and from no
//! other, its README as a first copy among it, what it holds back
//! from its maker, and what ends the crossing.

use super::*;

/// A file of the record these cases write.
const NOTES: &str = "attachments/notes.md";

/// What skiff's session left in skiff's own folder of the handover.
const HANDED: &str = "handover/skiff/session.jsonl";

/// The README osprey shares the quest with.
const AS_SHARED: &str = "# Carried\n";

/// Osprey and `worker`, a machine it made, talk over their link,
/// which a pinned key let in, until neither has more to say.
fn hears_its_maker(osprey: &Machine, worker: &Machine) {
    let mut far = worker.exchange(osprey).made(Made::ByTheOther, true);
    let mut home = osprey.exchange(worker).for_worker();
    home.made = Made::ByThisEnd;
    talk(&mut home, &mut far);
}

/// The carry's share step on `from`, which gives `to` [`QUEST`] to
/// write with its handover, as every carry to a worker beside does.
fn shares_for_a_carry(from: &Machine, to: &Machine) {
    let handed = format!("handover/{}/session.jsonl", from.name);
    left_in_scratch(from, QUEST, &handed, b"its talk\n");
    let places = &from.places;
    places.name_scratch(QUEST, HANDOVER).expect("its handover");
    let given = places.give_to_write_for_a_carry(to.name, QUEST, "carry-1");
    given.expect("given to write for the carry");
    let stands = places.carrys_gift_stands(to.name, QUEST);
    stands.expect("the carry shared the quest");
}

/// `to` lets a session's own arrival of [`QUEST`] from `from` on
/// that machine's own word, and makes the marks an arrival let so
/// makes.
fn lets_on_its_word(to: &Machine, from: &Machine) -> io::Result<()> {
    let marking = to.places.marking(from.name, QUEST, None, true);
    marking.on_its_word().make()
}

/// Osprey, which shares [`QUEST`], made skiff and tern and gave
/// skiff the quest to write; skiff, which holds its record and
/// wrote [`NOTES`]; and tern, which holds nothing of it. Each
/// worker has talked with osprey once, and osprey said nothing of
/// tern and the quest.
fn two_workers() -> (Machine, Machine, Machine) {
    let osprey = Machine::new("osprey");
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    shared(&osprey, QUEST, AS_SHARED);
    let given = osprey.places.give_to_write("skiff", QUEST);
    given.expect("given to skiff");
    hears_its_maker(&osprey, &skiff);
    hears_its_maker(&osprey, &tern);
    skiff.write(NOTES, "written on skiff\n");
    (osprey, skiff, tern)
}

/// The three of [`two_workers`], skiff having carried a session of
/// the quest to tern on its own word, as far as the marks of the
/// two.
fn carried() -> (Machine, Machine, Machine) {
    let (osprey, skiff, tern) = two_workers();
    shares_for_a_carry(&skiff, &tern);
    lets_on_its_word(&tern, &skiff).expect("tern holds nothing of it");
    (osprey, skiff, tern)
}

/// Two workers beside each other talk over their own link until
/// neither has more to say, twice, so what the first talk left
/// asked is answered.
fn talk_twice(ends: &mut (Exchange, Exchange)) {
    talk(&mut ends.0, &mut ends.1);
    talk(&mut ends.0, &mut ends.1);
}

/// The files of [`QUEST`]'s record that `machine` names, however
/// it does, at the first look of a link to `maker` begun now, which
/// says all it holds.
fn record_said_home(machine: &Machine, maker: &Machine) -> Vec<String> {
    let mut home = machine.exchange(maker).made(Made::ByTheOther, true);
    home.watch.hear_anything();
    let says = home.look().expect("the look stands");
    let named = files_named(&says).into_iter();
    named
        .filter(|(quest, file)| quest == QUEST && file.starts_with("record/"))
        .map(|(_, file)| file)
        .collect()
}

// D5FPRH's known wrong (3) of core#13522: a session carried on its
// machine's own word landed with its handover and none of its
// quest's record. The machine that made both says nothing from
// before the carry until the record stands on tern.
#[test]
fn a_quests_record_crosses_with_a_session_carried_beside_on_its_machines_own_word() {
    let (_osprey, skiff, tern) = carried();
    let day = "attachments/journey/2026-12-17-from-skiff.md";
    let plan = "plans/PLAN-20261217-RECORD.md";
    skiff.write(day, "what its session did\n");
    skiff.write(plan, "# A plan\n");
    talk_twice(&mut beside(&skiff, &tern));
    assert_eq!(
        in_scratch(&tern, QUEST, HANDED).as_deref(),
        Some(&b"its talk\n"[..]),
        "the control: the handover crossed on skiff's word"
    );
    let held = [NOTES, day, plan].map(|path| tern.read(path));
    let left = [NOTES, day, plan].map(|path| skiff.read(path));
    assert!(left.iter().all(Option::is_some), "skiff holds each");
    assert_eq!(
        held, left,
        "tern holds each file of the record as skiff held it, taken from skiff alone"
    );
    assert_eq!(
        tern.read("README.md").as_deref(),
        Some(AS_SHARED),
        "and the quest's README, of which it held none"
    );
}

// Said on, the maker would be told the text as tern's own writing
// of a quest it never gave tern.
#[test]
fn what_is_taken_on_a_machines_own_word_is_not_said_to_the_maker_as_written_here() {
    let (osprey, skiff, tern) = carried();
    talk_twice(&mut beside(&skiff, &tern));
    assert!(
        tern.read(NOTES).is_some() && tern.read("README.md").is_some(),
        "the control: tern took skiff's file and its README"
    );
    let said = record_said_home(&tern, &osprey);
    assert!(
        said.is_empty(),
        "tern says nothing to osprey of a text skiff wrote, which osprey hasn't said: {said:?}"
    );
}

// The maker names back a quest a worker names that it knows and
// never gave it, and the worker's own share of it stops. The mark
// of skiff's word stands all the same, and what skiff writes next
// is taken by it.
#[test]
fn a_record_held_on_a_machines_own_word_crosses_on_once_the_maker_says_it_knows_the_quest() {
    let (osprey, skiff, tern) = carried();
    let mut ends = beside(&skiff, &tern);
    talk_twice(&mut ends);
    assert!(
        tern.read(NOTES).is_some(),
        "the control: tern took skiff's file"
    );

    hears_its_maker(&osprey, &tern);
    hears_its_maker(&osprey, &tern);
    assert_eq!(
        osprey.read(NOTES),
        None,
        "osprey takes nothing of a quest it never gave tern"
    );
    skiff.write("attachments/later.md", "written on skiff later\n");
    talk_twice(&mut ends);
    assert_eq!(
        tern.read("attachments/later.md").as_deref(),
        Some("written on skiff later\n"),
        "what skiff writes after still crosses, by the mark of its word"
    );
    talk_twice(&mut beside(&skiff, &tern));
    skiff.write("attachments/anew.md", "written for a link made anew\n");
    talk_twice(&mut beside(&skiff, &tern));
    assert_eq!(
        tern.read("attachments/anew.md").as_deref(),
        Some("written for a link made anew\n"),
        "and over a link made anew"
    );
}

// Two writers of one README with no maker between them is the
// clash nothing settles, so the README crosses once.
#[test]
fn a_readme_crosses_on_a_machines_own_word_as_a_first_copy_and_never_over_one_that_stands() {
    let (_osprey, skiff, tern) = carried();
    let mut ends = beside(&skiff, &tern);
    talk_twice(&mut ends);
    assert_eq!(
        tern.read("README.md").as_deref(),
        Some(AS_SHARED),
        "the control: tern, which held none, took skiff's README"
    );

    skiff.write("README.md", "# Carried\n\nChanged on skiff after.\n");
    skiff.write("attachments/after.md", "written with it\n");
    talk_twice(&mut ends);
    assert_eq!(
        tern.read("attachments/after.md").as_deref(),
        Some("written with it\n"),
        "the control: the record crosses still"
    );
    assert_eq!(
        tern.read("README.md").as_deref(),
        Some(AS_SHARED),
        "a README that stands on tern is never written over on skiff's word"
    );

    tern.write("README.md", "# Carried\n\nChanged on tern.\n");
    talk_twice(&mut ends);
    assert_eq!(
        skiff.read("README.md").as_deref(),
        Some("# Carried\n\nChanged on skiff after.\n"),
        "and what tern writes in it goes to no other machine by this"
    );
}

/// What tern holds of the quest's README and of [`NOTES`], and the
/// lines the log says of a README not taken, once skiff, whose
/// README holds `readme`, carried to it and the two have talked.
fn carried_with_readme(readme: &[u8]) -> (Option<Vec<u8>>, Option<String>, Vec<String>) {
    let (_osprey, skiff, tern) = carried();
    let at = |machine: &Machine| machine.places.quests.join(QUEST).join("README.md");
    fs::write(at(&skiff), readme).expect("skiff's README written");
    talk_twice(&mut beside(&skiff, &tern));
    let said = said_holding("sent a README of");
    (fs::read(at(&tern)).ok(), tern.read(NOTES), said)
}

// A look reads a quest's end and what it names above in its
// README, so one that says nothing a look reads is held from a
// machine that holds none, as a worker's is from the machine that
// made it.
#[test]
fn a_readme_that_is_no_text_or_leaves_its_front_matter_open_is_not_taken_on_a_machines_own_word() {
    let open = format!("---\n{}", "title: never closed\n".repeat(1 << 14));
    assert!(open.len() > 1 << 18, "past what holds a front matter");
    for readme in [&b"\xff\xfe no text\n"[..], open.as_bytes()] {
        let (held, notes, said) = carried_with_readme(readme);
        assert_eq!(
            notes.as_deref(),
            Some("written on skiff\n"),
            "the control: the quest's other files cross as ever"
        );
        assert_eq!(held, None, "the README is not taken");
        let line = said.last().map_or("", String::as_str);
        assert_eq!(
            line,
            format!(
                "skiff, a worker beside this one, sent a README of {QUEST} that is no text \
                 or says nothing a look reads, so it isn't taken: this machine holds none, \
                 and that hypha's other files cross as ever"
            ),
            "the log says so, the machine first"
        );
    }
}

// A person's word on the machine left ends its side.
#[test]
fn a_quest_taken_back_on_the_machine_left_crosses_no_more_on_its_own_word() {
    let (_osprey, skiff, tern) = carried();
    let mut ends = beside(&skiff, &tern);
    talk_twice(&mut ends);
    assert!(
        tern.read(NOTES).is_some(),
        "the control: tern took skiff's file"
    );

    skiff.places.take_back("tern", QUEST).expect("taken back");
    skiff.write("attachments/later.md", "written once it was taken back\n");
    talk_twice(&mut ends);
    assert_eq!(
        tern.read("attachments/later.md"),
        None,
        "skiff says tern nothing more of a quest a person took back from it"
    );
}

// A person's word on the machine landed on ends its side.
#[test]
fn a_quest_taken_back_on_the_machine_landed_on_is_taken_no_more_on_the_other_machines_word() {
    let (_osprey, skiff, tern) = carried();
    let mut ends = beside(&skiff, &tern);
    talk_twice(&mut ends);
    assert!(
        tern.read(NOTES).is_some(),
        "the control: tern took skiff's file"
    );

    tern.places.take_back("skiff", QUEST).expect("taken back");
    skiff.write("attachments/later.md", "written once it was taken back\n");
    talk_twice(&mut ends);
    assert_eq!(
        tern.read("attachments/later.md"),
        None,
        "tern takes nothing more on a word a person took back"
    );
}

// The maker, heard again, gives tern the quest: skiff's side goes
// by the maker's word from then, and nothing drops across the turn.
#[test]
fn a_record_crossing_on_a_machines_own_word_crosses_on_as_the_maker_gives_the_quest() {
    let (osprey, skiff, tern) = carried();
    let mut ends = beside(&skiff, &tern);
    talk_twice(&mut ends);
    assert!(
        tern.read(NOTES).is_some(),
        "the control: tern took skiff's file on skiff's word"
    );

    hears_its_maker(&osprey, &skiff);
    let given = osprey.places.give_to_write("tern", QUEST);
    given.expect("given to tern");
    hears_its_maker(&osprey, &skiff);
    hears_its_maker(&osprey, &tern);
    let said = skiff.places.sibling_given("tern", QUEST);
    assert!(
        said.expect("skiff's record of its maker's word reads"),
        "the control: skiff keeps its maker's word that tern was given the quest"
    );
    skiff.write("attachments/after.md", "written once the maker spoke\n");
    talk_twice(&mut ends);
    assert_eq!(
        tern.read("attachments/after.md").as_deref(),
        Some("written once the maker spoke\n"),
        "what skiff writes after crosses on, by the maker's word now"
    );
    assert_eq!(
        tern.read(NOTES).as_deref(),
        Some("written on skiff\n"),
        "and what crossed before stands"
    );
}

// Only the machine a session came from on its own word is taken
// from: another worker that holds a copy of the quest and gives it
// as a carry would brings none of its own, and no mark of its word
// is made for a quest some of which is held.
#[test]
fn a_third_workers_say_of_a_quest_held_on_a_machines_own_word_is_taken_by_nobody() {
    let (osprey, skiff, tern) = carried();
    talk_twice(&mut beside(&skiff, &tern));
    let wren = Machine::new("wren");
    hears_its_maker(&osprey, &wren);
    shared(&wren, QUEST, "# Carried, as wren says it\n");
    wren.write(NOTES, "written on wren\n");
    wren.write("attachments/wrens.md", "only on wren\n");
    for to in [&tern, &skiff] {
        shares_for_a_carry(&wren, to);
        talk_twice(&mut beside(&wren, to));
    }
    let on_wrens = tern.places.takes_on_its_word("wren", QUEST);
    assert!(
        matches!(on_wrens, Err(OnNoWord::Held(_))),
        "tern holds some of the quest, so it goes on no second machine's own word: {on_wrens:?}"
    );
    for machine in [&tern, &skiff] {
        let name = machine.name;
        assert_ne!(
            machine.read(NOTES).as_deref(),
            Some("written on wren\n"),
            "{name} takes no file of wren's over what it holds or lacks"
        );
        assert_eq!(
            machine.read("attachments/wrens.md"),
            None,
            "{name} takes no file only wren holds"
        );
        assert_ne!(
            machine.read("README.md").as_deref(),
            Some("# Carried, as wren says it\n"),
            "{name} takes no README of wren's"
        );
        assert_eq!(
            in_scratch(machine, QUEST, "handover/wren/session.jsonl"),
            None,
            "{name} takes none of wren's handover"
        );
    }
    assert_eq!(
        skiff.read(NOTES).as_deref(),
        Some("written on skiff\n"),
        "and skiff's own text stands"
    );
}

// The gift a carry's share step makes is one to write. A quest
// given only to read goes by no machine's own word.
#[test]
fn a_quest_given_only_to_read_brings_none_of_its_record_on_a_machines_own_word() {
    let (_osprey, skiff, tern) = two_workers();
    skiff.places.give("tern", QUEST).expect("given to read");
    lets_on_its_word(&tern, &skiff).expect("tern holds nothing of it");
    talk_twice(&mut beside(&skiff, &tern));
    assert_eq!(
        (tern.read(NOTES), tern.read("README.md")),
        (None, None),
        "skiff says none of the record of a quest it gave tern only to read"
    );
}

// A told carry's mark is made on the maker's word, which says who
// writes a quest itself, so it brings the handover and no record.
#[test]
fn a_told_carrys_mark_alone_brings_the_handover_and_none_of_the_record() {
    let (_osprey, skiff, tern) = two_workers();
    shares_for_a_carry(&skiff, &tern);
    let marked = tern.places.take_for_a_carry("skiff", QUEST);
    marked.expect("marked as a told carry is");
    talk_twice(&mut beside(&skiff, &tern));
    assert_eq!(
        in_scratch(&tern, QUEST, HANDED).as_deref(),
        Some(&b"its talk\n"[..]),
        "the control: the handover crossed on the carry's mark"
    );
    assert_eq!(
        (tern.read(NOTES), tern.read("README.md")),
        (None, None),
        "tern, which holds the quest on no word of skiff's own, takes none of its record"
    );
}

/// The second of `ends` looks three times, as the machine a session
/// lands on does once its mark is made, what it says and each
/// answer passing between the two until neither has more to say,
/// and answers each file of a record it named to the first, however
/// it did. The first never looks, so it says nothing again of what
/// it said before.
fn lands_looks(ends: &mut (Exchange, Exchange)) -> Vec<String> {
    let (left, landed) = ends;
    let mut named = BTreeSet::new();
    for _ in 0..3 {
        landed.watch.hear_anything();
        let mut says = landed.look().expect("the machine landed on looks");
        for _ in 0..20 {
            if says.is_empty() {
                break;
            }
            named.extend(files_named(&says));
            let mut answers = Vec::new();
            for say in says.drain(..) {
                answers.extend(left.hear(say).expect("the machine left hears"));
            }
            for say in answers {
                says.extend(landed.hear(say).expect("the machine landed on hears"));
            }
        }
        assert!(says.is_empty(), "the two ends never stopped talking");
    }
    let record = |(_, file): &(String, String)| file.starts_with("record/");
    let named = named.into_iter().filter(record);
    named.map(|(_, file)| file).collect()
}

// A told carry's mark is made on the maker's word, which says who
// writes a quest itself. What skiff said of the record before that
// mark is heard by it no more than what skiff says after, and tern
// names no file of it to skiff, which would say what tern lacks.
#[test]
fn a_record_said_before_a_told_carrys_mark_is_made_is_heard_by_that_mark_never() {
    let (_osprey, skiff, tern) = two_workers();
    shares_for_a_carry(&skiff, &tern);
    let mut ends = beside(&skiff, &tern);
    talk_twice(&mut ends);
    let marked = tern.places.take_for_a_carry("skiff", QUEST);
    marked.expect("marked as a told carry is");
    let named = lands_looks(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, HANDED).as_deref(),
        Some(&b"its talk\n"[..]),
        "the control: the handover skiff said before the mark crossed on it"
    );
    assert_eq!(
        (tern.read(NOTES), tern.read("README.md")),
        (None, None),
        "tern, which holds the quest on no word of skiff's own, takes none of its record"
    );
    assert!(
        named.is_empty(),
        "and names no file of that record to skiff: {named:?}"
    );
}

// Only the machine a session came from on its own word is taken
// from. Wren said its copy of the record to tern before tern held
// the quest on any word; tern then holds it on skiff's. What wren
// said is heard by that mark never, and tern tells wren nothing of
// what it holds or lacks.
#[test]
fn what_a_third_worker_said_of_a_record_before_another_machines_mark_is_heard_by_no_mark() {
    let (osprey, skiff, tern) = two_workers();
    let wren = Machine::new("wren");
    hears_its_maker(&osprey, &wren);
    shared(&wren, QUEST, "# Carried, as wren says it\n");
    wren.write(NOTES, "written on wren\n");
    wren.write("attachments/wrens.md", "only on wren\n");
    shares_for_a_carry(&wren, &tern);
    let mut wrens = beside(&wren, &tern);
    talk_twice(&mut wrens);

    shares_for_a_carry(&skiff, &tern);
    lets_on_its_word(&tern, &skiff).expect("tern holds nothing of it");
    let mut named = lands_looks(&mut wrens);
    talk_twice(&mut beside(&skiff, &tern));
    named.extend(lands_looks(&mut wrens));
    let took = [NOTES, "README.md"].map(|path| tern.read(path));
    assert_eq!(
        took.each_ref().map(Option::as_deref),
        [Some("written on skiff\n"), Some(AS_SHARED)],
        "the control: tern took skiff's record, on skiff's word"
    );
    assert_eq!(
        tern.read("attachments/wrens.md"),
        None,
        "tern takes no file only wren holds"
    );
    assert_eq!(
        in_scratch(&tern, QUEST, "handover/wren/session.jsonl"),
        None,
        "nor any of wren's handover"
    );
    assert!(
        named.is_empty(),
        "and names no file of the record to wren: {named:?}"
    );
}

// The README crosses as a first copy and no more. One tern came to
// hold between its mark and the look that finds the mark stands
// over what skiff said of its own before the mark.
#[test]
fn a_readme_said_before_the_mark_is_written_over_none_that_stands_once_the_mark_is_found() {
    let (_osprey, skiff, tern) = two_workers();
    shares_for_a_carry(&skiff, &tern);
    let mut ends = beside(&skiff, &tern);
    talk_twice(&mut ends);
    lets_on_its_word(&tern, &skiff).expect("tern holds nothing of it");
    tern.write("README.md", "# Carried, as tern began it\n");
    lands_looks(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, HANDED).as_deref(),
        Some(&b"its talk\n"[..]),
        "the control: the handover skiff said before the mark crossed on it"
    );
    assert_eq!(
        tern.read("README.md").as_deref(),
        Some("# Carried, as tern began it\n"),
        "a README that stands on tern is never written over on skiff's word"
    );
}

// No person gave tern the quest by a word tern can read, so a file
// whose name says it holds a secret crosses by the maker alone,
// whenever a worker beside names it: before the mark as after.
#[test]
fn a_file_named_as_a_secret_said_before_the_mark_is_asked_for_and_taken_never() {
    let (_osprey, skiff, tern) = two_workers();
    skiff.write("attachments/id_rsa", "a key held on skiff\n");
    shares_for_a_carry(&skiff, &tern);
    let mut ends = beside(&skiff, &tern);
    talk_twice(&mut ends);
    let key = "record/attachments/id_rsa";
    let said = Say::Holds {
        quest: QUEST.to_owned(),
        files: BTreeMap::from([(key.to_owned(), held_as(b"a key held on skiff\n"))]),
    };
    let answered = ends.1.hear(said).expect("tern hears");
    assert!(
        answered.is_empty(),
        "unmarked, tern answers nothing of it: {answered:?}"
    );
    lets_on_its_word(&tern, &skiff).expect("tern holds nothing of it");
    let named = lands_looks(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, HANDED).as_deref(),
        Some(&b"its talk\n"[..]),
        "the control: the handover skiff said before the mark crossed on it"
    );
    assert_eq!(
        named.iter().filter(|file| *file == key).count(),
        0,
        "tern asks for no file whose name says it holds a secret: {named:?}"
    );
    assert_eq!(tern.read("attachments/id_rsa"), None, "and takes none");
}

// HMP0QA's finding of core#13961: skiff's link looked between the
// gift its carry made and the mark tern's arrival makes, so skiff
// said the record to a tern that took nothing from it yet. Tern let
// it go, skiff says nothing twice, and the session landed with its
// handover and no README, no notes. Skiff never looks again here,
// and its link stands, so nothing is said a second time.
#[test]
fn a_record_said_before_the_mark_of_a_machines_own_word_crosses_once_the_mark_is_made() {
    let (_osprey, skiff, tern) = two_workers();
    let day = "attachments/journey/2026-12-17-from-skiff.md";
    let plan = "plans/PLAN-20261217-RECORD.md";
    skiff.write(day, "what its session did\n");
    skiff.write(plan, "# A plan\n");
    shares_for_a_carry(&skiff, &tern);
    let mut ends = beside(&skiff, &tern);
    talk_twice(&mut ends);
    assert_eq!(
        (tern.read(NOTES), in_scratch(&tern, QUEST, HANDED)),
        (None, None),
        "the control: tern, which holds the quest on no word, takes nothing skiff said"
    );

    lets_on_its_word(&tern, &skiff).expect("tern holds nothing of it");
    lands_looks(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, HANDED).as_deref(),
        Some(&b"its talk\n"[..]),
        "the control: the handover skiff said before the mark crossed on it"
    );
    let held = [NOTES, day, plan].map(|path| tern.read(path));
    let left = [NOTES, day, plan].map(|path| skiff.read(path));
    assert!(left.iter().all(Option::is_some), "skiff holds each");
    assert_eq!(
        held, left,
        "tern holds each file of the record skiff said before the mark, as skiff held it"
    );
    assert_eq!(
        tern.read("README.md").as_deref(),
        Some(AS_SHARED),
        "and the quest's README, of which it held none"
    );
}

// A lane a session sprouts on the worker beside it is given the
// quest before its start is asked, as a carry's session is, and
// brings no handover: no mark of one is made for a look to find,
// and what skiff said in between was let go the same way.
#[test]
fn a_record_said_before_the_mark_of_a_start_that_brings_no_handover_crosses_once_it_is_made() {
    let (_osprey, skiff, tern) = two_workers();
    let given = (skiff.places).give_to_write_for_a_carry("tern", QUEST, "sprout-1");
    given.expect("given to write for the lane");
    let mut ends = beside(&skiff, &tern);
    talk_twice(&mut ends);
    assert_eq!(
        tern.read(NOTES),
        None,
        "the control: tern, which holds the quest on no word, takes nothing skiff said"
    );

    let marking = tern.places.marking("skiff", QUEST, None, true);
    let marked = marking.on_its_word_alone().make();
    marked.expect("tern holds nothing of it");
    lands_looks(&mut ends);
    assert_eq!(
        tern.read(NOTES).as_deref(),
        Some("written on skiff\n"),
        "tern holds the file of the record skiff said before the mark"
    );
    assert_eq!(
        tern.read("README.md").as_deref(),
        Some(AS_SHARED),
        "and the quest's README, of which it held none"
    );
}

// The quests a worker beside names are its own to choose, so what
// it said of one goes from tern's memory as its shares name the
// quest no more, as what it said of a handover does: it parks
// nothing on tern by naming a quest tern takes nothing of. Named
// again and marked after, nothing said before is heard. With the
// quest named throughout, this is the case of a machine's own word
// above, where each file crosses.
#[test]
fn a_record_said_before_its_shares_named_the_quest_no_more_is_heard_by_no_mark_after() {
    let (_osprey, skiff, tern) = two_workers();
    shares_for_a_carry(&skiff, &tern);
    let mut ends = beside(&skiff, &tern);
    talk_twice(&mut ends);
    let no_more = handovers_named(Vec::new(), BTreeMap::new());
    for shares in [no_more, handover_alone(QUEST)] {
        ends.1.hear(shares).expect("tern hears skiff's shares");
    }
    lets_on_its_word(&tern, &skiff).expect("tern holds nothing of it");
    let named = lands_looks(&mut ends);
    let held = tern.places.held_on_its_word("skiff", QUEST);
    assert!(
        held.expect("the mark is looked for"),
        "the control: tern holds the quest on skiff's own word"
    );
    assert_eq!(
        (tern.read(NOTES), tern.read("README.md")),
        (None, None),
        "tern takes nothing skiff said of the record before it named the quest no more"
    );
    assert!(
        named.is_empty(),
        "and names no file of that record to skiff: {named:?}"
    );
}
