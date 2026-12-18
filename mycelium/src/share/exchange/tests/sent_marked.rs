//! The mark of a copy a worker was sent, which a node may hold back
//! unwritten: what writes one that stands alone, and what a node
//! that dies with it unwritten is left with as the worker's word of
//! that copy comes late.

use crate::share::ledger::{kept_here, unwritten_for_here};
use crate::stand_in::ledgers::{kept_by_another, on_disk};

use super::*;

/// Skiff with tern given the hypha and `notes` notes of it entered,
/// each an hour old, so the look that enters it finds its size and
/// time standing and no look after reads it again; tern, skiff's
/// end of its link to tern, and the notes' keys.
fn notes_entered(notes: usize) -> (Machine, Machine, Exchange, Vec<String>) {
    let (skiff, tern) = given_to_tern();
    let aged = std::time::SystemTime::now() - Duration::from_secs(3600);
    let mut keys = Vec::new();
    for nth in 0..notes {
        let path = format!("attachments/sent-{nth}.md");
        skiff.write(&path, "a note\n");
        let file = skiff.places.quests.join(QUEST).join(&path);
        let file = fs::File::options().write(true).open(file);
        let set = file.and_then(|file| file.set_modified(aged));
        set.expect("the note's time set");
        keys.push(format!("record/{path}"));
    }
    let mut near = skiff.exchange(&tern).for_worker();
    near.watch.hear_anything();
    near.look().expect("skiff looks, and enters each note");
    (skiff, tern, near, keys)
}

/// Has tern ask `near` for the note under `key`, which it is sent.
fn sent_on_asking(near: &mut Exchange, key: &str) {
    let want = Say::Want {
        quest: QUEST.to_owned(),
        file: key.to_owned(),
        at: None,
    };
    let sent = near.hear(want).expect("asked");
    assert!(!sent.is_empty(), "{key} is sent tern");
}

/// How many of `keys` the file of skiff's ledger marks as sent
/// tern, read as a second process reads it: from the disk alone.
fn marked_sent(skiff: &Machine, keys: &[String]) -> usize {
    let kept = on_disk(&skiff.places.state, QUEST);
    let sent = kept.sent.get("tern");
    let marked = |key: &&String| sent.is_some_and(|sent| sent.contains_key(key.as_str()));
    keys.iter().filter(marked).count()
}

/// How many lines the journal of skiff's node holds.
fn journal_lines_of(skiff: &Machine) -> usize {
    let journal = skiff.places.state.join("shared").join("ledgers.since");
    // A node that has yet to keep a line has no journal: none.
    let text = fs::read_to_string(journal).unwrap_or_default();
    text.lines().filter(|line| !line.is_empty()).count()
}

// A copy sent is read by the node that sent it alone, so a ledger
// holding back nothing else waits for its next line and takes none
// of its own: on a node in use two fifths of the lines its journal
// took said a copy sent and nothing more. A worker's word, which a
// share waiting in a process of its own reads the file for, is due
// here at once, as it is a quarter of a second on.
#[test]
fn a_copy_sent_that_stands_alone_waits_for_its_ledgers_next_line() {
    let (skiff, _tern, mut near, keys) = notes_entered(1);
    unwritten_for_here(Duration::ZERO);
    for key in &keys {
        sent_on_asking(&mut near, key);
    }
    // A look leaves a ledger it finds held to the next, so it looks
    // more than once.
    for _ in 0..20 {
        near.look().expect("skiff looks");
    }
    assert_eq!(
        marked_sent(&skiff, &keys),
        0,
        "a look wrote the copy tern was sent, which stood alone, as soon as a worker's \
         word is due"
    );
    let lines = journal_lines_of(&skiff);
    let holds = State {
        hash: Some(content(b"a note\n").hash),
        ..State::default()
    };
    for key in &keys {
        let files = BTreeMap::from([(key.clone(), holds.clone())]);
        let said = Say::Holds {
            quest: QUEST.to_owned(),
            files,
        };
        near.hear(said).expect("heard");
    }
    let kept = on_disk(&skiff.places.state, QUEST);
    let read = kept.read.get("tern");
    let held = |key: &String| read.is_some_and(|read| read.contains_key(key.as_str()));
    assert!(
        keys.iter().all(held) && marked_sent(&skiff, &keys) == 1,
        "tern's word that it holds the note is written as it comes, and the copy it was \
         sent with it"
    );
    assert_eq!(
        journal_lines_of(&skiff),
        lines + 1,
        "the two took more than one line of the journal between them"
    );
}

// A link's end has no later look of its own, and a link that is a
// process of its own takes what it held back with it: a copy sent
// that stood alone, which no look had yet found due, among it.
#[test]
fn a_copy_sent_that_stands_alone_is_written_as_its_link_ends() {
    let (skiff, _tern, mut near, keys) = notes_entered(1);
    unwritten_for_here(Duration::from_secs(3600));
    for key in &keys {
        sent_on_asking(&mut near, key);
    }
    assert_eq!(
        marked_sent(&skiff, &keys),
        0,
        "held back, so not yet in the file"
    );
    // What a link's end leaves of a ledger it finds held is a later
    // look's, and a lock let go a moment before may read as held
    // still, so it is ended until the file holds the mark.
    let until = Instant::now() + Duration::from_secs(10);
    while marked_sent(&skiff, &keys) == 0 && Instant::now() < until {
        skiff.places.ledgers().write_as_a_link_ends();
    }
    assert_eq!(
        marked_sent(&skiff, &keys),
        1,
        "the link's end writes the copy tern was sent, which stood alone"
    );
}

#[test]
fn a_copy_sent_that_stands_alone_is_written_as_its_node_stops() {
    let (skiff, _tern, mut near, keys) = notes_entered(1);
    unwritten_for_here(Duration::from_secs(3600));
    for key in &keys {
        sent_on_asking(&mut near, key);
    }
    assert_eq!(
        marked_sent(&skiff, &keys),
        0,
        "held back, so not yet in the file"
    );
    skiff.places.ledgers().write_unwritten();
    assert_eq!(
        marked_sent(&skiff, &keys),
        1,
        "the node's stop writes the copy tern was sent, which stood alone"
    );
}

// What makes each change held back again in another process's ledger
// is kept in memory, so a ledger holds back so many and no more,
// whatever they are: a worker that asks for a hypha's every file and
// says nothing of what it holds chooses no more than that.
#[test]
fn copies_sent_that_stand_alone_are_written_once_the_most_are_held_back() {
    let (skiff, _tern, mut near, keys) = notes_entered(1025);
    unwritten_for_here(Duration::from_secs(3600));
    let before = kept_here();
    let mut last = None;
    for key in &keys {
        if let Some(earlier) = last.replace(key) {
            sent_on_asking(&mut near, earlier);
        }
    }
    assert_eq!(
        (kept_here() - before, marked_sent(&skiff, &keys)),
        (0, 0),
        "1,024 copies sent are held back, and none written"
    );
    sent_on_asking(&mut near, last.expect("a last note"));
    assert_eq!(
        (kept_here() - before, marked_sent(&skiff, &keys)),
        (1, 1025),
        "and one more writes them all, once"
    );
}

// What a node that dies loses of the copies it sent: the mark is all
// that tells a worker's late word of such a copy from the worker's
// own writing, so without it that copy is asked for and kept beside
// this machine's, which stands. Nothing either end wrote is lost or
// laid over.
#[test]
fn a_copy_sent_and_lost_with_its_node_has_the_workers_late_word_of_it_kept_beside() {
    const NOTES: &str = "attachments/notes.md";
    let key = format!("record/{NOTES}");
    let (skiff, tern, mut near, mut far) = lent("tern", "# A Quest\n", &journey_of(&[]));
    skiff.write(NOTES, "one\n");
    for _ in 0..2 {
        talk(&mut near, &mut far);
    }
    assert_eq!(tern.read(NOTES).as_deref(), Some("one\n"), "tern holds it");

    // skiff adds at the file's top. tern takes that copy, and its
    // word that it holds it is on its way as skiff's node dies.
    skiff.write(NOTES, "two\none\n");
    let late = taken_unheard((&mut near, &mut far), &tern, NOTES, "two\none\n");
    skiff.places.ledgers().write_unwritten();
    assert_eq!(
        marked_sent(&skiff, std::slice::from_ref(&key)),
        1,
        "the copy tern took is marked as sent it"
    );
    // The ledger's file as a node that died with that mark unwritten
    // leaves it, and the link made again at both ends.
    kept_by_another(&skiff.places.state, QUEST, |ledger| {
        ledger.sent.remove("tern");
    });
    drop((near, far));
    let mut near = skiff.exchange(&tern).for_worker();
    let mut far = tern.exchange(&skiff);

    skiff.write(NOTES, "three\ntwo\none\n");
    near.watch.hear_anything();
    let mut to_far = near.look().expect("skiff looks");
    for say in late {
        to_far.extend(near.hear(say).expect("skiff hears"));
    }
    for _ in 0..20 {
        let mut to_near = Vec::new();
        for say in to_far.drain(..) {
            to_near.extend(far.hear(say).expect("tern hears"));
        }
        for say in to_near {
            to_far.extend(near.hear(say).expect("skiff hears"));
        }
    }
    for _ in 0..4 {
        talk(&mut near, &mut far);
    }
    assert_eq!(
        skiff.read(NOTES).as_deref(),
        Some("three\ntwo\none\n"),
        "skiff's copy stands"
    );
    assert_eq!(
        skiff.read(&theirs_beside(NOTES, "tern")).as_deref(),
        Some("two\none\n"),
        "and the copy tern held, skiff's own earlier one, is kept beside it as tern's"
    );
}
