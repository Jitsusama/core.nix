//! A watch that hears the records' store by one root, as a Mac's does:
//! what it asks of its watcher, what it lets go, and how it stands once
//! the root is gone or its stream stops.

use std::sync::atomic::Ordering;

use notify::EventKind;
use notify::event::{CreateKind, RemoveKind};

use super::super::covered::Wanted;
use super::*;

/// A record made once the root stands.
const LATER: &str = "QEST-20261013-9LATER";

/// How many records the system's own watcher is asked for at once.
const MANY: usize = 120;

/// Each of `ids` as a look names it, sharing no folder.
fn sharing_none(ids: &[&str]) -> Vec<(String, BTreeSet<String>)> {
    ids.iter()
        .map(|id| ((*id).to_owned(), BTreeSet::new()))
        .collect()
}

// A Mac's stream holds open each path it is given and every folder
// above it, so a watch there puts the store to its watcher once and no
// record of it: one made later is heard by the root that stands, and
// one forgotten gives nothing back.
#[test]
fn many_records_under_one_root_ask_the_watcher_for_one_path() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (scratch, records) = each_with_notes(dir.path(), &[QUEST, OTHER]);
    let (counting, starts) = Counting::made();
    let asks = counting.asks();
    let mut watch = Watch::counted_under_one_root(scratch, records.clone(), counting);
    watch.begin(&sharing_none(&[QUEST, OTHER]));
    assert_eq!(
        held_by(&watch),
        BTreeSet::from([records.clone()]),
        "the store alone is put to the watcher, and no record of it"
    );
    let asked = |asks: &std::sync::Arc<std::sync::atomic::AtomicUsize>| {
        (asks.load(Ordering::SeqCst), starts.load(Ordering::SeqCst))
    };
    assert_eq!(asked(&asks), (1, 1), "in one ask, which starts it once");
    for id in [QUEST, OTHER] {
        assert!(
            watch.record_heard_at(id).is_some(),
            "{id}'s record reads as watched"
        );
    }

    fs::create_dir_all(records.join(LATER)).expect("made");
    assert!(
        watch.record_to_walk(LATER),
        "a record made since is walked as it is first looked at"
    );
    assert!(
        !watch.record_to_walk(LATER),
        "and then only once it is heard to change"
    );
    assert_eq!(
        asked(&asks),
        (1, 1),
        "the root that stands hears it: nothing more is asked of the watcher"
    );
    watch
        .early
        .push(Heard::At(records.join(LATER).join("README.md")));
    assert!(
        watch.record_to_walk(LATER),
        "what the root hears of it has it walked"
    );

    watch.forget(OTHER);
    assert_eq!(
        held_by(&watch),
        BTreeSet::from([records]),
        "a record forgotten gives no path back, as the watcher holds none of it"
    );
    assert_eq!(asked(&asks), (1, 1), "and starts nothing again");
    assert!(
        watch.record_heard_at(OTHER).is_none(),
        "the one forgotten is watched no longer"
    );
    assert!(
        watch.record_heard_at(QUEST).is_some(),
        "and the one beside it is"
    );
}

// The system follows no link under a path it watches, so a record
// that is a link out of the store is unheard by the root: it is put to
// the watcher by its own path, and said, and given back as it is
// forgotten, where the root stays.
#[test]
fn a_record_that_is_a_link_out_of_the_store_is_watched_by_its_own_path() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (scratch, records) = each_with_notes(dir.path(), &[QUEST]);
    let outside = dir.path().join("outside");
    fs::create_dir(&outside).expect("made");
    std::os::unix::fs::symlink(&outside, records.join(OTHER)).expect("linked");
    let (counting, _) = Counting::made();
    let mut watch = Watch::counted_under_one_root(scratch, records.clone(), counting);
    watch.begin(&sharing_none(&[QUEST, OTHER]));
    assert_eq!(
        held_by(&watch),
        BTreeSet::from([records.clone(), records.join(OTHER)]),
        "the store, and the record the store's root can't hear"
    );
    let said = crate::lines::said_holding("is a link that leads out of");
    assert_eq!(said.len(), 1, "said once: {said:?}");
    assert!(said[0].contains(OTHER), "naming the record: {said:?}");

    watch.forget(OTHER);
    watch.forget(QUEST);
    assert_eq!(
        held_by(&watch),
        BTreeSet::from([records]),
        "the link's own path is given back, and the root stays"
    );
}

// The store itself removed or renamed takes every record under it, and
// the stream that watched it by path hears nothing of one made in its
// place: each record is watched no longer and walked, and the root
// asked for again, once for them all.
#[test]
fn the_store_heard_gone_has_each_record_walked_and_the_root_asked_for_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (scratch, records) = each_with_notes(dir.path(), &[QUEST, OTHER]);
    let (counting, _) = Counting::made();
    let asks = counting.asks();
    let mut watch = Watch::counted_under_one_root(scratch, records.clone(), counting);
    let both = sharing_none(&[QUEST, OTHER]);
    watch.begin(&both);
    watch.early.push(Heard::At(records.clone()));
    for id in [QUEST, OTHER] {
        assert!(
            watch.record_heard_at(id).is_none(),
            "{id}'s record is watched no longer once the store is heard gone"
        );
        assert!(watch.to_begin(id), "so the next look's batch takes {id}");
    }
    watch.begin(&both);
    assert_eq!(
        asks.load(Ordering::SeqCst),
        2,
        "the root is asked for again, once for both"
    );
    assert_eq!(held_by(&watch), BTreeSet::from([records]));
    assert!(
        watch.record_to_walk(QUEST),
        "a record under the store heard gone is walked"
    );
    assert!(!watch.record_to_walk(QUEST), "once");
}

// Only the watcher says whether its stream runs. A stream that stops
// on a batch that named no record leaves the root held and unheard, so
// the quest that asks again asks for the root, and a watch whose
// stream still can't start stays deaf.
#[test]
fn a_stopped_stream_under_one_root_asks_for_the_root_again_and_stays_deaf() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (scratch, records) = each_with_notes(dir.path(), &[QUEST, OTHER]);
    let (counting, _) = Counting::holding_at_most(1);
    let asks = counting.asks();
    let mut watch = Watch::counted_under_one_root(scratch.clone(), records.clone(), counting);
    assert!(
        watch.record_to_walk(QUEST),
        "walked as it is first looked at"
    );
    assert!(
        watch.record_heard_at(QUEST).is_some(),
        "the root alone is within what the stream starts with"
    );
    watch.to_look_at(OTHER, &shared(&["notes"]));
    assert_eq!(
        held_by(&watch),
        BTreeSet::from([records, scratch.join(OTHER).join("notes")]),
        "a second path is one more than the stream starts with"
    );
    assert!(
        watch.record_heard_at(QUEST).is_none(),
        "so the watch is deaf, and no record reads as watched"
    );
    let before = asks.load(Ordering::SeqCst);
    assert!(
        watch.record_to_walk(QUEST),
        "a record not walked since the stream stopped is walked at once"
    );
    assert!(
        asks.load(Ordering::SeqCst) > before,
        "and its walk asks the watcher for the root again"
    );
    assert!(
        watch.record_heard_at(QUEST).is_none(),
        "a stream that still can't start leaves the watch deaf"
    );
}

// The drop is the root's whole cost: each change under the store is
// told on the watcher's own thread, and one of a record this end
// doesn't watch is let go there by the first name of its path, under
// the store as the watch names it or as the system does.
#[test]
fn one_root_lets_go_what_it_hears_of_a_record_not_watched() {
    let root = PathBuf::from("/store/records");
    let resolved = PathBuf::from("/private/store/records");
    let wanted = Wanted::holding(root.clone(), Some(resolved.clone()), &[QUEST]);
    let made = EventKind::Create(CreateKind::File);
    let gone = EventKind::Remove(RemoveKind::Folder);
    assert!(
        wanted.drops(&root.join(OTHER).join("README.md"), made),
        "a file of a record not watched is let go"
    );
    assert!(
        wanted.drops(&resolved.join(OTHER), gone),
        "and the record itself, as the system names it"
    );
    assert!(
        !wanted.drops(&root.join(QUEST).join("README.md"), made),
        "a file of a record watched is heard"
    );
    assert!(
        !wanted.drops(&resolved.join(QUEST), gone),
        "and the record itself gone"
    );
    assert!(
        !wanted.drops(Path::new("/scratch/a/notes/b.md"), made),
        "what lies outside the store is no record's, and is heard"
    );
    assert!(
        wanted.drops(&root, made),
        "the store's own folder gaining a record says nothing a look reads"
    );
    assert!(
        !wanted.drops(&resolved, gone),
        "the store itself gone is heard"
    );
}

/// How many descriptors this process holds open, for a Mac's count.
#[cfg(target_os = "macos")]
fn open_now() -> usize {
    fs::read_dir("/dev/fd").map_or(0, Iterator::count)
}

// The system's own watcher, asked as a Mac's watch asks it: the store
// is the one path it holds for a hundred and twenty records, a change
// in a record watched is heard, and one in a record beside it never
// reaches the watch. On a Mac the descriptors this process holds are
// counted round the ask, since a path a record held a dozen each; no
// other system's watcher holds a descriptor a path, which the case
// says past what a run holds back of one that passes.
#[test]
fn the_system_s_watcher_holds_one_path_for_many_records() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (scratch, records) = (dir.path().join("scratch"), dir.path().join("records"));
    let ids: Vec<String> = (0..MANY).map(|n| format!("QEST-20261013-{n:06}")).collect();
    for id in ids.iter().map(String::as_str).chain([OTHER]) {
        fs::create_dir_all(records.join(id)).expect("made");
    }
    fs::create_dir_all(&scratch).expect("made");
    #[cfg(target_os = "macos")]
    let before = open_now();
    let mut watch = Watch::under_one_root(scratch, records.clone());
    let named: Vec<&str> = ids.iter().map(String::as_str).collect();
    watch.begin(&sharing_none(&named));
    let held: Vec<PathBuf> = held_by(&watch).into_iter().collect();
    let resolved = |path: &Path| fs::canonicalize(path).expect("resolved");
    assert_eq!(held.len(), 1, "one path for {MANY} records: {held:?}");
    assert_eq!(resolved(&held[0]), resolved(&records), "the store");
    #[cfg(target_os = "macos")]
    {
        let rose = open_now().saturating_sub(before);
        assert!(
            rose < MANY,
            "wanted fewer descriptors opened than records watched, and {rose} were for {MANY}"
        );
    }
    #[cfg(not(target_os = "macos"))]
    {
        use std::io::Write as _;
        let case = "the_system_s_watcher_holds_one_path_for_many_records";
        let why = "of the descriptors a watch holds open, which only a Mac's watcher holds a path \
                   by; the one path asked for and what is heard of it are judged here";
        let said = format!("{case} judged nothing: {why}\n");
        std::io::stderr()
            .write_all(said.as_bytes())
            .expect("said aloud");
    }

    let beside = records.join(OTHER);
    fs::write(beside.join("README.md"), "beside").expect("written");
    let written = records.join(&ids[0]).join("README.md");
    fs::write(&written, "watched").expect("written");
    assert!(
        watch.wait_for(&written, HEARD_WITHIN),
        "a change in a record watched is heard"
    );
    let (beside, as_resolved) = (beside.clone(), resolved(&beside));
    let under = |at: &Path| at.starts_with(&beside) || at.starts_with(&as_resolved);
    let of_the_one_beside = |heard: &&Heard| matches!(heard, Heard::At(at) if under(at));
    let reached: Vec<&Heard> = watch.early.iter().filter(of_the_one_beside).collect();
    assert_eq!(
        reached.len(),
        0,
        "what was written before it in a record not watched never reaches the watch"
    );
}
