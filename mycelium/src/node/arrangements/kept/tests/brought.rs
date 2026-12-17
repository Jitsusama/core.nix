//! The cases of an arrangement a link brought: kept with the machine
//! that told it only where it takes the place of the one held, never
//! from more than 300 seconds ahead, within the most as one made here
//! is, and handed to no link. They use `../tests.rs`'s helpers.

use std::sync::Mutex;

use super::*;

/// When each case's node reads its clock.
const NOW: &str = "2026-12-14T15:00:00Z";

/// `one` as the node keeps it once a link brought it from `machine`.
fn brought(one: &Arrangement, machine: &str) -> Arrangement {
    Arrangement {
        from: Some(machine.to_owned()),
        ..one.clone()
    }
}

/// `one` as the file lays it out.
fn laid(one: &Arrangement) -> Value {
    serde_json::to_value(one).expect("it writes")
}

/// What a node hands its links to tell, each handing in order.
type Handed = Arc<Mutex<Vec<Vec<Value>>>>;

/// `kept` as a node with links keeps it, with what it hands them.
fn handing(kept: Arrangements) -> (Arrangements, Handed) {
    let handed = Handed::default();
    let into = Arc::clone(&handed);
    let tell = move |made: Arc<Vec<Value>>| {
        let mut handed = into.lock().expect("no case panicked");
        handed.push(made.to_vec());
    };
    (kept.telling(tell), handed)
}

// A session that reads an arrangement is owed where the person made
// it: one a link brought is another machine's word, and its `at` that
// machine's clock. So it is kept as told with the machine that told
// it, in the file and in the record a reader lists, across a restart.
#[test]
fn one_a_link_brought_is_kept_as_told_with_the_machine_that_told_it() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at(NOW);
    let kept = arrangements(dir.path());
    let watch = kept.told();
    let told = arranged(TIDE, State::Stands, at("2026-12-14T14:00:00Z"));
    assert_eq!(
        kept.arranged(told.clone(), "tern", now),
        Ok(brought(&told, "tern")),
        "it is answered as told, the instant its own, with the machine that told it"
    );
    assert!(
        watch.has_changed().expect("the watch lives"),
        "no watch was told of one a link brought"
    );
    assert_eq!(
        of(&kept, TIDE),
        Some(brought(&told, "tern")),
        "its record says another machine, or none"
    );
    let mut with = laid(&told);
    with["from"] = json!("tern");
    assert_eq!(listed(dir.path()), [with], "the file says who told it");
    drop(kept);
    assert_eq!(
        of(&arrangements(dir.path()), TIDE),
        Some(brought(&told, "tern")),
        "the next start reads it otherwise"
    );
}

// Two nodes that tell each other what they hold would tell it for
// ever if each kept what it was told: one a link brought is kept only
// where it takes the place of the one held, and else the one held is
// answered and nothing is written. An ending made later does take its
// place, and one made here after that is stamped past it, the
// person's own again.
#[test]
fn one_a_link_brought_is_kept_only_where_it_takes_the_place_of_the_one_held() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at(NOW);
    let kept = arrangements(dir.path());
    let held = kept.arranged_here(arranged(TIDE, State::Stands, now), now);
    let held = held.expect("one made here");
    let before = fs::read(dir.path().join("arrangements.json")).expect("the file reads");
    let watch = kept.told();
    let second = SignedDuration::from_secs(1);
    let older = arranged(TIDE, State::Ended, now - second);
    assert_eq!(
        kept.arranged(older, "tern", now),
        Ok(held.clone()),
        "one made before the one held is answered the one held"
    );
    assert_eq!(
        kept.arranged(held.clone(), "tern", now),
        Ok(held.clone()),
        "the one held, told back, is answered as held, no machine's"
    );
    assert!(
        !watch.has_changed().expect("the watch lives"),
        "a watch was told of one that took no place"
    );
    let after = fs::read(dir.path().join("arrangements.json")).expect("the file reads");
    assert_eq!(after, before, "one that took no place wrote the file");
    let ending = arranged(TIDE, State::Ended, now + second);
    assert_eq!(
        kept.arranged(ending.clone(), "tern", now),
        Ok(brought(&ending, "tern")),
        "an ending made later takes the place of the one held"
    );
    assert_eq!(
        of(&kept, TIDE),
        Some(brought(&ending, "tern")),
        "it is held"
    );
    let again = kept.arranged_here(arranged(TIDE, State::Stands, now), now);
    let again = again.expect("one made here over one a link brought");
    assert_eq!(
        (again.at, again.from.clone()),
        (now + second + SignedDuration::from_millis(1), None),
        "one made here over one brought from ahead is stamped past it, no machine's"
    );
    assert_eq!(
        listed(dir.path()),
        [laid(&again)],
        "and the file says no machine told it"
    );
}

// An arrangement never lapses, so one stamped by a clock far ahead
// would outlast every ending made after it on a machine whose clock
// is right: one a link brought from more than 300 seconds past this
// node's clock is refused, and nothing is kept.
#[test]
fn one_a_link_brought_from_more_than_300_seconds_ahead_is_refused_and_nothing_is_kept() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at(NOW);
    let kept = arrangements(dir.path());
    let edge = arranged(OARS, State::Stands, now + SignedDuration::from_secs(300));
    assert_eq!(
        kept.arranged(edge.clone(), "tern", now),
        Ok(brought(&edge, "tern")),
        "one from 300 seconds ahead is kept"
    );
    let watch = kept.told();
    let ahead = arranged(TIDE, State::Stands, now + SignedDuration::from_secs(301));
    let refused = kept.arranged(ahead, "tern", now);
    assert_eq!(refused, Err(Unkept::Ahead), "of one from 301 seconds ahead");
    assert_eq!(
        Unkept::Ahead.to_string(),
        "it says it was made more than 300 seconds past this node's clock; set the clock of \
         the machine it was made at, or this one's, and it is kept when told again",
        "what its refusal ends with"
    );
    assert_eq!(of(&kept, TIDE), None, "one refused is kept");
    assert!(
        !watch.has_changed().expect("the watch lives"),
        "a watch was told of one refused"
    );
}

// One a link brought is held to the most as one made here is: it
// takes the place of the one ended longest ago, and where none is
// ended it is refused, the file and the watch left as they were.
#[test]
fn one_a_link_brought_past_the_most_takes_an_ended_ones_place_or_is_refused() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at(NOW);
    let ended = arranged("harbour/ended", State::Ended, at("2026-12-05T00:00:00Z"));
    let kept = full(dir.path(), at("2026-12-01T00:00:00Z"), &[ended]);
    let tide = arranged(TIDE, State::Stands, now);
    assert_eq!(
        kept.arranged(tide.clone(), "tern", now),
        Ok(brought(&tide, "tern")),
        "the one that is ended gives it its place"
    );
    assert_eq!(of(&kept, "harbour/ended"), None, "the ended one is kept");
    assert_eq!(all(&kept).len(), MOST, "it keeps other than the most");
    let before = fs::read(dir.path().join("arrangements.json")).expect("the file reads");
    let watch = kept.told();
    let refused = kept.arranged(arranged(OARS, State::Stands, now), "tern", now);
    assert_eq!(refused, Err(Unkept::Crowded(MOST)), "with none ended");
    assert_eq!(
        Unkept::Crowded(MOST).to_string(),
        "1024 are kept and none of them is ended; end one this node keeps, and it is kept \
         when told again",
        "what its refusal ends with"
    );
    assert_eq!(of(&kept, OARS), None, "one refused is kept");
    assert!(
        !watch.has_changed().expect("the watch lives"),
        "a watch was told of one refused"
    );
    let after = fs::read(dir.path().join("arrangements.json")).expect("the file reads");
    assert_eq!(after, before, "one refused wrote the file");
}

// What the node answers as kept is what its next start reads: one a
// link brought that the file can't take is refused and what stood
// stands, and so is one brought to a node that couldn't read its file
// as it started.
#[test]
fn one_a_link_brought_that_the_file_cant_take_is_refused_and_what_stood_stands() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at(NOW);
    let kept = arrangements(dir.path());
    let stood = kept.arranged_here(arranged(TIDE, State::Stands, now), now);
    let stood = stood.expect("it is kept");
    // A folder where the file is first written beside itself.
    fs::create_dir(dir.path().join("arrangements.json.new")).expect("a folder in its way");
    let watch = kept.told();
    let ending = arranged(TIDE, State::Ended, now + SignedDuration::from_secs(1));
    let why = match kept.arranged(ending.clone(), "tern", now) {
        Err(Unkept::Unwritten(why)) => why,
        other => panic!("wanted it refused for the file: {other:?}"),
    };
    assert!(
        why.starts_with("this node's file of arrangements couldn't be written ("),
        "the refusal doesn't name the file: {why}"
    );
    assert_eq!(of(&kept, TIDE), Some(stood), "the node holds the ending");
    assert!(
        !watch.has_changed().expect("the watch lives"),
        "one refused told the watch"
    );
    let unread = tempfile::tempdir().expect("a folder");
    // A folder where the file belongs: the read fails, and not as a file missing.
    fs::create_dir(unread.path().join("arrangements.json")).expect("a folder in its place");
    let why = match arrangements(unread.path()).arranged(ending, "tern", now) {
        Err(Unkept::Unwritten(why)) => why,
        other => panic!("wanted it refused for the file unread: {other:?}"),
    };
    assert!(
        why.contains("couldn't read its file of arrangements when it started"),
        "the refusal doesn't say the file wasn't read: {why}"
    );
}

// A node tells the machines it reaches what the person arranged at
// it, an ending as any, since an ending untold would leave the posts
// going there; and never what a link brought, so no machine's word is
// passed on as another's. What is handed follows which were made
// here: one brought over one made here takes it out, and one made
// here over one brought puts it in.
#[test]
fn what_is_made_here_is_handed_to_the_links_endings_too_and_what_a_link_brought_to_none() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at(NOW);
    let tide = arranged(TIDE, State::Stands, at("2026-12-14T14:00:00Z"));
    let oars = arranged(OARS, State::Stands, at("2026-12-14T14:10:00Z"));
    let said = [tide.clone(), brought(&oars, "tern")];
    let (kept, handed) = handing(holding(dir.path(), &said));
    let read = || handed.lock().expect("no case panicked").clone();
    assert_eq!(
        read(),
        [vec![laid(&tide)]],
        "as the node starts: the one made here, and not the one a link brought"
    );
    let ended = kept.arranged_here(arranged(TIDE, State::Ended, now), now);
    let ended = ended.expect("an ending made here");
    assert_eq!(
        read().last(),
        Some(&vec![laid(&ended)]),
        "an ending made here is handed on as any"
    );
    let keel = arranged("harbour/keel", State::Stands, now);
    assert_eq!(
        kept.arranged(keel.clone(), "tern", now),
        Ok(brought(&keel, "tern")),
        "one a link brought"
    );
    assert_eq!(read().len(), 2, "which hands on nothing");
    let later = arranged(TIDE, State::Stands, now + SignedDuration::from_secs(2));
    assert_eq!(
        kept.arranged(later.clone(), "tern", now),
        Ok(brought(&later, "tern")),
        "one brought, made later than the one made here"
    );
    assert_eq!(
        read().last(),
        Some(&Vec::new()),
        "takes the one made here out of what is handed"
    );
    let here = kept.arranged_here(arranged(OARS, State::Ended, now), now);
    let here = here.expect("one made here over one a link brought");
    assert_eq!(
        read().last(),
        Some(&vec![laid(&here)]),
        "one made here over one brought is handed on, no machine's"
    );
    assert_eq!(
        read().len(),
        4,
        "each change of what was made here handed once"
    );
}
