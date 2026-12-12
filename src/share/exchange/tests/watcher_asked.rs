//! What a link's looks ask of the watcher of its shared quests,
//! counted by a stand-in watcher: once a look for every quest new to
//! it, and for a quest it said before, as its quest is looked at.

use std::sync::atomic::Ordering::SeqCst;

use super::*;
use crate::watching::counting::Counting;

/// `count` quests shared on `machine`, each a README, and its end
/// of a talk with `other`, whose watch is the counting watcher
/// `counting`.
pub(super) fn watched_counting(
    machine: &Machine,
    other: &Machine,
    count: usize,
    counting: Counting,
) -> (Vec<String>, Exchange) {
    let quests: Vec<String> = (0..count)
        .map(|n| format!("QEST-20261101-WATCH{n}"))
        .collect();
    for id in &quests {
        shared(machine, id, "# A Quest\n");
    }
    let mut near = machine.exchange(other);
    let records = machine.places.quests.clone();
    near.watch = Watch::counted(machine.places.scratch.clone(), records, counting);
    (quests, near)
}

/// The quests `says` holds a README of.
pub(super) fn readmes_said(says: &[Say]) -> BTreeSet<String> {
    let readme = |say: &Say| match say {
        Say::Holds { quest, files } if files.contains_key(README) => Some(quest.clone()),
        _ => None,
    };
    says.iter().filter_map(readme).collect()
}

/// Whether `says` holds the note `a.md` of quest `id`'s folder
/// of scratch `notes`.
fn note_said(says: &[Say], id: &str) -> bool {
    let noted = |say: &Say| match say {
        Say::Holds { quest, files } => {
            quest == id && files.keys().any(|key| key.ends_with("notes/a.md"))
        }
        _ => false,
    };
    says.iter().any(noted)
}

// macOS's watcher starts its stream again at each change of what
// it watches, and whoever asked waits on each start. A first
// look that asked it for one quest at a time started it once a
// quest: on 11 December 2026 a Mac's end of a link started it
// 753 times at one first look, which took twenty-two minutes.
// A look asks for every quest new to it together, a folder of
// scratch among them, and a look that finds none new, nothing
// unwatched and nothing heard asks nothing and walks nothing.
// The stand-in watcher tells of nothing, so a look that says a
// change walked what it is in. A quest the link has said before
// is no batch's: one whose record is watched no longer is
// walked as it is looked at.
#[test]
fn a_first_look_of_many_quests_asks_the_watcher_once_and_the_next_look_not_at_all() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let (counting, starts) = Counting::made();
    let (quests, mut near) = watched_counting(&skiff, &tern, 6, counting);
    let notes = skiff.places.scratch.join(&quests[0]).join("notes");
    fs::create_dir_all(&notes).expect("made");
    fs::write(notes.join("a.md"), "a note\n").expect("written");
    let offered = skiff.places.offer(&quests[0], &["notes".to_owned()]);
    offered.expect("its notes shared");
    let all: BTreeSet<String> = quests.iter().cloned().collect();
    let change = |id: &str| {
        let readme = skiff.places.quests.join(id).join("README.md");
        fs::write(readme, "# A Quest, Changed\n").expect("written");
    };

    let said = near.look().expect("skiff looks");
    assert_eq!(readmes_said(&said), all, "the control: each is walked");
    assert!(
        note_said(&said, &quests[0]),
        "and so is the folder watched with them: {said:?}"
    );
    assert_eq!(starts.load(SeqCst), 1, "asked once for all six");
    change(&quests[3]);
    fs::write(notes.join("a.md"), "a note, changed\n").expect("written");
    let said = near.look().expect("skiff looks again");
    assert!(
        readmes_said(&said).is_empty() && !note_said(&said, &quests[0]),
        "a look that finds nothing new, unwatched or heard walks nothing: {said:?}"
    );
    assert_eq!(starts.load(SeqCst), 1, "and asks nothing");

    let more = "QEST-20261101-WATCH9";
    shared(&skiff, more, "# One More\n");
    let said = near.look().expect("skiff looks a third time");
    assert_eq!(
        (readmes_said(&said), starts.load(SeqCst)),
        (BTreeSet::from([more.to_owned()]), 2),
        "a quest shared since is walked, and asked for alone"
    );
    near.watch.forget(&quests[1]);
    change(&quests[1]);
    let said = near.look().expect("skiff looks a fourth time");
    assert_eq!(
        readmes_said(&said),
        BTreeSet::from([quests[1].clone()]),
        "a quest said before, its record watched no longer, is walked as it is looked at"
    );
}

// A watcher whose stream doesn't start past a number of paths, as
// macOS's doesn't, leaves the watch deaf whether the paths came
// a quest at a time or together: every quest is still walked at
// that look, and a change after it is found at the fifteenth
// look since, as a deaf watch walks a quest. The watcher is
// asked twice at the first look, for its quests together and
// by the first quest walked deaf, where it was asked once a
// quest. A quest shared while it is deaf is walked and asks
// nothing, and the one quest that asks does so once in fifteen
// looks.
#[test]
fn a_first_look_past_what_the_watcher_holds_walks_every_quest_and_asks_twice() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let (counting, starts) = Counting::holding_at_most(3);
    let (quests, mut near) = watched_counting(&skiff, &tern, 5, counting);
    let all: BTreeSet<String> = quests.iter().cloned().collect();

    let said = near.look().expect("skiff looks");
    assert_eq!(
        readmes_said(&said),
        all,
        "each is walked though none is watched"
    );
    assert_eq!(starts.load(SeqCst), 2, "asked for together, and once deaf");
    let more = "QEST-20261101-WATCH9";
    shared(&skiff, more, "# One More\n");
    let last = skiff.places.quests.join(&quests[4]).join("README.md");
    fs::write(last, "# A Quest, Changed\n").expect("written");
    let mut found = BTreeSet::new();
    for _ in 2..=15 {
        found.extend(readmes_said(&near.look().expect("skiff looks on")));
    }
    assert_eq!(
        (found, starts.load(SeqCst)),
        (BTreeSet::from([more.to_owned()]), 2),
        "the quest shared since is walked, and no look's ask is made of a deaf watch"
    );
    let said = near.look().expect("skiff looks a sixteenth time");
    assert_eq!(
        (
            readmes_said(&said).contains(&quests[4]),
            starts.load(SeqCst)
        ),
        (true, 3),
        "at its fifteenth look since, a quest is walked again, its change found, and \
         the one quest that asks does so again"
    );
}

// A record the watcher refuses, as Linux's does out of watches,
// stops the look's one ask where it stands, and the rest go in a
// second: the quest refused is walked at each look for being
// unwatched, and the others wait on the watcher's word. It is
// asked for once a look as it was: by the look's ask at the
// first, not again as its quest is looked at then, and alone
// as its quest is looked at from the next on.
#[test]
fn a_record_the_watcher_refuses_costs_the_look_one_ask_more_and_is_walked_each_look() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let refused = skiff.places.quests.join("QEST-20261101-WATCH2");
    let (counting, starts) = Counting::refusing(refused);
    let asks = counting.asks();
    let (quests, mut near) = watched_counting(&skiff, &tern, 5, counting);
    let all: BTreeSet<String> = quests.iter().cloned().collect();

    let said = near.look().expect("skiff looks");
    assert_eq!(readmes_said(&said), all, "the control: each is walked");
    assert_eq!(
        (starts.load(SeqCst), asks.load(SeqCst)),
        (2, 2),
        "two before the one refused, two after, and the one refused not asked for alone"
    );
    for id in [&quests[2], &quests[3]] {
        let readme = skiff.places.quests.join(id).join("README.md");
        fs::write(readme, "# A Quest, Changed\n").expect("written");
    }
    let said = near.look().expect("skiff looks again");
    assert_eq!(
        (readmes_said(&said), starts.load(SeqCst)),
        (BTreeSet::from([quests[2].clone()]), 2),
        "the one refused is walked unwatched; the one watched waits to be heard"
    );
    assert_eq!(
        asks.load(SeqCst),
        3,
        "and the one refused is asked for once more, as its quest is looked at"
    );
}

// A folder the watcher refuses, of a quest whose record it
// takes, is asked for once a look as it was: by the look's ask
// at the first, which puts records before folders and so ends
// at it with every record taken, and alone as its quest is
// looked at from the next on. It is walked at each look for
// being unwatched.
#[test]
fn a_folder_the_watcher_refuses_is_asked_for_once_a_look_and_walked_each_look() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let notes = skiff.places.scratch.join("QEST-20261101-WATCH0/notes");
    let (counting, starts) = Counting::refusing(notes.clone());
    let asks = counting.asks();
    let (quests, mut near) = watched_counting(&skiff, &tern, 3, counting);
    fs::create_dir_all(&notes).expect("made");
    fs::write(notes.join("a.md"), "a note\n").expect("written");
    let offered = skiff.places.offer(&quests[0], &["notes".to_owned()]);
    offered.expect("its notes shared");

    let said = near.look().expect("skiff looks");
    assert!(
        note_said(&said, &quests[0]),
        "the control: the folder refused is walked: {said:?}"
    );
    assert_eq!(
        (starts.load(SeqCst), asks.load(SeqCst)),
        (1, 1),
        "the look's one ask takes the records and ends at the folder, which is \
         not asked for again as its quest is looked at"
    );
    fs::write(notes.join("a.md"), "a note, changed\n").expect("written");
    let said = near.look().expect("skiff looks again");
    assert!(
        note_said(&said, &quests[0]),
        "it is walked again, unwatched as it is: {said:?}"
    );
    assert_eq!(
        (starts.load(SeqCst), asks.load(SeqCst)),
        (1, 2),
        "and asked for once more, alone, as its quest is looked at"
    );
}

// A quest stays new to a link until a look that stands has said
// it, so while looks fail a quest whose record the watcher
// refuses is put to each look's batch. The folders an earlier
// batch had watched are left be by the next: the record alone
// is asked for again, once a look.
#[test]
fn a_look_that_fails_asks_again_only_for_what_no_batch_before_it_had_watched() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let refused = skiff.places.quests.join("QEST-20261101-WATCH2");
    let (counting, _) = Counting::refusing(refused);
    let asks = counting.asks();
    let (quests, mut near) = watched_counting(&skiff, &tern, 3, counting);
    let scratch = skiff.places.scratch.join(&quests[2]);
    let notes = scratch.join("notes");
    fs::create_dir_all(&notes).expect("made");
    put(&scratch, "logs/first.txt", "first\n");
    let named = ["logs".to_owned(), "notes".to_owned()];
    let offered = skiff.places.offer(&quests[2], &named);
    offered.expect("its folders shared");
    fs::remove_dir(&notes).expect("removed");
    fs::write(&notes, "no folder\n").expect("written");

    assert!(
        near.look().is_err(),
        "the control: a look that can't walk a folder fails"
    );
    assert_eq!(
        asks.load(SeqCst),
        2,
        "the records, ending at the one refused, and then the folders"
    );
    assert!(near.look().is_err(), "and so does the look after it");
    assert_eq!(
        asks.load(SeqCst),
        3,
        "which asks for the record refused and no folder: each is watched"
    );
    fs::remove_file(&notes).expect("removed");
    put(&scratch, "notes/a.md", "a note\n");
    let said = near.look().expect("skiff looks, the folder a folder again");
    assert!(
        note_said(&said, &quests[2]),
        "a look that stands walks the quest whole: {said:?}"
    );
    assert_eq!(asks.load(SeqCst), 4, "at one ask more, for its record");
}

// A quest shared only for the one under it is withheld from an
// end the quests above are withheld from: a look passes it over
// and puts nothing of it to the watcher, at its first look or
// after. Once those above are withheld no longer, the ones
// passed over until then are asked for together, as quests new
// to the look are.
#[test]
fn quests_withheld_are_put_to_no_watcher_and_asked_for_together_once_they_are_not() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let tops = ["QEST-20261007-WCJQSG", "QEST-20261008-TOPTWO"];
    let under = ["QEST-20261115-5XF89V", "QEST-20261116-UNDER2"];
    under_top(&skiff, tops[0], under[0]);
    under_top(&skiff, tops[1], under[1]);
    let (counting, starts) = Counting::made();
    let mut near = skiff.exchange(&tern);
    let records = skiff.places.quests.clone();
    near.watch = Watch::counted(skiff.places.scratch.clone(), records, counting);
    near.withhold_above(true);
    let watched = |near: &mut Exchange, ids: [&str; 2]| {
        ids.map(|id| near.watch.record_heard_at(id).is_some())
    };

    near.look().expect("skiff looks");
    assert_eq!(
        starts.load(SeqCst),
        1,
        "the two under them are asked for together"
    );
    assert_eq!(
        (watched(&mut near, under), watched(&mut near, tops)),
        ([true, true], [false, false]),
        "each quest under one is watched, the control, and neither withheld is"
    );
    near.look().expect("skiff looks again");
    assert_eq!(
        (starts.load(SeqCst), watched(&mut near, tops)),
        (1, [false, false]),
        "nor at a look after, which asks nothing"
    );
    near.withhold_above(false);
    near.look().expect("skiff looks, withholding none");
    assert_eq!(
        (starts.load(SeqCst), watched(&mut near, tops)),
        (2, [true, true]),
        "those passed over until now are asked for together"
    );
}
