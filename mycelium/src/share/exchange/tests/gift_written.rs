//! The word that leaves a worker holding a hypha just given it:
//! written as it is heard, with all that was held back of that
//! ledger before it, since a share that waits for the worker to
//! hold the hypha is a process of its own and reads the ledger's
//! file.

use super::*;

/// How long a ledger stays unwritten in these cases, so none comes
/// due by the machine's clock, however slow.
pub(super) const HELD_BACK: Duration = Duration::from_secs(3600);

/// The attachments of a hypha given here.
const NOTES: [&str; 3] = [
    "attachments/first.md",
    "attachments/second.md",
    "attachments/third.md",
];

/// A hypha of more files than a link awaits beside [`QUEST`]'s.
const LARGE: &str = "QEST-20261218-LARGE1";

/// How many attachments [`LARGE`] holds: with its README, three
/// fewer files than a link awaits at the most.
const LARGE_NOTES: usize = 1020;

/// Tern, a worker `skiff` has given nothing, and each one's end of
/// their link, having talked once: what skiff's end says from here
/// on it says after a whole look of its own stood.
pub(super) fn opened_with(skiff: &Machine) -> (Machine, Exchange, Exchange) {
    let tern = Machine::new("tern");
    let mut near = skiff.exchange(&tern).for_worker();
    let mut far = tern.exchange(skiff);
    talk(&mut near, &mut far);
    crate::share::ledger::unwritten_for_here(HELD_BACK);
    (tern, near, far)
}

/// Whether `skiff` holds the ledger of hypha `id` back unwritten.
pub(super) fn held_back(skiff: &Machine, id: &str) -> bool {
    let unwritten = skiff.places.ledgers().unwritten_here();
    unwritten.iter().any(|held| held == id)
}

/// Shares [`QUEST`] on `skiff` with its README and [`NOTES`].
fn shared_with_notes(skiff: &Machine) {
    shared(skiff, QUEST, "# Given\n");
    for note in NOTES {
        skiff.write(note, "a note\n");
    }
}

/// Which of [`NOTES`] `tern` lacks.
fn lacked_by(tern: &Machine) -> Vec<&'static str> {
    let lacks = |note: &&str| tern.read(note).as_deref() != Some("a note\n");
    NOTES.into_iter().filter(lacks).collect()
}

// A session's move between two machines gave its hypha to the
// machine it lands on and waited for that machine to hold it: five
// files, every word of them crossed in under a twentieth of a
// second, and the wait answered after half a second, since the
// worker's last word stood unwritten until its ledger came due.
#[test]
fn the_word_that_leaves_a_worker_holding_a_hypha_just_given_it_is_written_as_it_is_heard() {
    let skiff = Machine::new("skiff");
    shared_with_notes(&skiff);
    let (tern, mut near, mut far) = opened_with(&skiff);
    let given = skiff.places.give_a_session("tern", QUEST);
    given.expect("a session given");
    talk(&mut near, &mut far);
    assert_eq!(
        lacked_by(&tern),
        Vec::<&str>::new(),
        "the control: tern holds each attachment of the hypha it was given"
    );
    assert!(
        !held_back(&skiff, QUEST),
        "tern said it holds the last file of a hypha just given it, and skiff's ledger \
         of that hypha stands unwritten: a share waiting in a process of its own reads \
         none of what tern holds until the ledger comes due"
    );
    skiff.places.ledgers().write_unwritten();
}

// The wait counts the README of each hypha above the one given,
// which the gift first brings the worker too: each is a ledger of
// its own, held back as the hypha's was.
#[test]
fn the_readme_above_a_hypha_just_given_is_written_as_the_worker_says_it_holds_it() {
    let skiff = Machine::new("skiff");
    let quests = &skiff.places.quests;
    put(quests, &format!("{TWO_ABOVE}/README.md"), TOP_README);
    let middle = format!("---\nrealm: work\nparent: {TWO_ABOVE}\n---\n# Middle\n");
    put(quests, &format!("{ONE_ABOVE}/README.md"), &middle);
    let readme = format!("---\nparent: {ONE_ABOVE}\n---\n# Given\n");
    put(quests, &format!("{QUEST}/README.md"), &readme);
    skiff.places.offer(QUEST, &[]).expect("shared");
    let (tern, mut near, mut far) = opened_with(&skiff);
    let offered = skiff.places.offer_to("tern", QUEST, &[]);
    offered.expect("shared with tern");
    let given = skiff.places.give_a_session("tern", QUEST);
    given.expect("a session given");
    talk(&mut near, &mut far);
    assert_eq!(
        there(&tern, TWO_ABOVE, "README.md").as_deref(),
        Some(TOP_README),
        "the control: tern holds the README of the hypha two above the one it was given"
    );
    let unwritten: Vec<&str> = [QUEST, ONE_ABOVE, TWO_ABOVE]
        .into_iter()
        .filter(|id| held_back(&skiff, id))
        .collect();
    assert!(
        unwritten.is_empty(),
        "tern said it holds the hypha just given it and the README of each above it, \
         and skiff's ledgers of these stand unwritten: {unwritten:?}"
    );
    skiff.places.ledgers().write_unwritten();
}

// A worker given a hypha holds the README of each above it, and
// says nothing of that README again as it is given the hypha above
// whole: awaited with the rest of that hypha, it left the gift's
// last word held back as any word is.
#[test]
fn a_hypha_given_whole_to_a_worker_that_holds_its_readme_is_written_as_the_rest_is_held() {
    let (skiff, tern, mut near, mut far) = given_a_session_under_two();
    skiff.places.ledgers().write_unwritten();
    crate::share::ledger::unwritten_for_here(HELD_BACK);
    let offered = skiff.places.offer_to("tern", TWO_ABOVE, &[]);
    offered.expect("shared with tern");
    let given = skiff.places.give_a_session("tern", TWO_ABOVE);
    given.expect("a session given");
    talk(&mut near, &mut far);
    assert_eq!(
        there(&tern, TWO_ABOVE, "attachments/map.png").as_deref(),
        Some("a picture\n"),
        "the control: tern holds the whole record of the hypha it was given after"
    );
    assert!(
        !held_back(&skiff, TWO_ABOVE),
        "tern, which held the README of a hypha, said it holds the rest of that hypha \
         just given it whole, and skiff's ledger of the hypha stands unwritten: the \
         README tern held already was awaited of it again"
    );
    skiff.places.ledgers().write_unwritten();
}

// A worker may say a file once, as it takes it, and no more of
// one it held before the gift. Awaited of the gift all the same,
// that file would never leave it, and the gift's last word would
// be held back as any word is.
#[test]
fn a_file_a_worker_held_before_a_gift_and_says_no_more_of_is_not_awaited_of_it() {
    let (skiff, _tern, mut near, _far) = given_a_session_under_two();
    skiff.places.ledgers().write_unwritten();
    crate::share::ledger::unwritten_for_here(HELD_BACK);
    let offered = skiff.places.offer_to("tern", TWO_ABOVE, &[]);
    offered.expect("shared with tern");
    let given = skiff.places.give_a_session("tern", TWO_ABOVE);
    given.expect("a session given");
    // Said, and answered by hand: tern says what it took, alone.
    near.watch.hear_anything();
    let said = near.look().expect("skiff looks");
    let holds = said.into_iter().find_map(|say| match say {
        Say::Holds { quest, files } if quest == TWO_ABOVE => Some(files),
        _ => None,
    });
    let mut took = holds.expect("the control: skiff says what it holds of the hypha given whole");
    assert!(
        took.remove(README).is_some(),
        "the control: skiff says the README of the hypha, which tern holds already"
    );
    assert!(
        !took.is_empty(),
        "the control: skiff says files of the hypha that tern lacks"
    );
    let holds = Say::Holds {
        quest: TWO_ABOVE.to_owned(),
        files: took,
    };
    near.hear(holds).expect("skiff hears");
    assert!(
        !held_back(&skiff, TWO_ABOVE),
        "tern said it holds each file it lacked of a hypha just given it whole, and \
         skiff's ledger of the hypha stands unwritten: the README tern held before the \
         gift, and said no more of, was awaited of it"
    );
    skiff.places.ledgers().write_unwritten();
}

// A link awaits a thousand files and no more, and a worker that
// never says it holds every copy of one gift leaves that gift's
// files awaited: kept for as long as the link, they left a later
// gift nothing to be awaited in.
#[test]
fn a_gift_never_held_whole_is_let_go_for_the_gift_after_it() {
    let skiff = Machine::new("skiff");
    shared_with_notes(&skiff);
    shared(&skiff, LARGE, "# Large\n");
    let notes = skiff.places.quests.join(LARGE).join("attachments");
    fs::create_dir_all(&notes).expect("made");
    for note in 0..LARGE_NOTES {
        fs::write(notes.join(format!("{note}.md")), "a note\n").expect("written");
    }
    let (tern, mut near, mut far) = opened_with(&skiff);
    let given = skiff.places.give_a_session("tern", LARGE);
    given.expect("a session given on the large hypha");
    // Said, and never heard: tern takes none of it.
    near.watch.hear_anything();
    let said = near.look().expect("skiff looks");
    assert!(
        said.iter()
            .any(|say| matches!(say, Say::Holds { quest, .. } if quest == LARGE)),
        "the control: skiff says what it holds of the large hypha"
    );
    let given = skiff.places.give_a_session("tern", QUEST);
    given.expect("a session given");
    talk(&mut near, &mut far);
    assert_eq!(
        lacked_by(&tern),
        Vec::<&str>::new(),
        "the control: tern holds each attachment of the hypha it was given after"
    );
    assert!(
        !held_back(&skiff, QUEST),
        "tern said it holds the last file of a hypha given it after one it never took, \
         and skiff's ledger of that hypha stands unwritten: the files awaited of the \
         first gift left none to be awaited of the second"
    );
    skiff.places.ledgers().write_unwritten();
}
