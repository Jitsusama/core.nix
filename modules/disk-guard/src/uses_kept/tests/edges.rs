//! Cases at the keeping's edges: what it says and how often, a whole
//! that lands between a reader's two reads, lines a guard from before
//! a rule left, and numbers no guard writes.

use super::*;
use std::io::Read as _;
use std::os::unix::fs::MetadataExt;
use std::sync::Arc;

/// Someone to tell, and what they were told.
fn heard() -> (Tells, Arc<Mutex<Vec<String>>>) {
    let said = Arc::new(Mutex::new(Vec::new()));
    let hears = Arc::clone(&said);
    let tells = Tells(Box::new(move |line| {
        hears.lock().unwrap().push(line.to_owned());
    }));
    (tells, said)
}

/// A guard's start over `state` that tells whoever `heard` gave.
fn started_heard(state: &Path) -> (Mutex<Uses>, Kept, Arc<Mutex<Vec<String>>>) {
    let (tells, said) = heard();
    let (uses, kept) = read_between(state, tells, || ());
    (Mutex::new(uses), kept, said)
}

// A refusal said at each change it lasts through puts megabytes'
// worth of lines in the log, and one never said ended leaves nothing
// to say when the wholes stopped.
#[test]
fn a_changes_file_that_cant_be_begun_is_said_once_and_so_is_its_end() {
    let dir = tempfile::tempdir().unwrap();
    let (uses, mut kept, said) = started_heard(dir.path());
    busy(&uses);
    let path = dir.path().join(CHANGED);
    fs::create_dir(&path).unwrap();
    let told = || said.lock().unwrap().clone();
    kept.save(&uses, 100.0).unwrap();
    opened(&uses, LIB0, 9.0);
    kept.save(&uses, 400.0).unwrap();
    let refused = told();
    assert_eq!(
        refused.len(),
        1,
        "a changes' file refused through two wholes wasn't said the once: {refused:?}"
    );
    assert!(
        refused[0].contains("each change is written whole until it can be"),
        "the refusal doesn't say what follows from it: {refused:?}"
    );
    fs::remove_dir(&path).unwrap();
    opened(&uses, LIB1, 9.5);
    kept.save(&uses, 700.0).unwrap();
    opened(&uses, LIB2, 9.7);
    assert_eq!(
        kept.save(&uses, 1_000.0).unwrap(),
        Saved::Changes,
        "no line was kept once the changes' file could be begun"
    );
    // A whole begun where none was refused says nothing.
    opened(&uses, LIB0, 9.9);
    assert_eq!(
        kept.save(&uses, 700.0 + WHOLE_EVERY).unwrap(),
        Saved::Whole,
        "a change that waited its hours wasn't written into the whole"
    );
    let ended = told();
    assert_eq!(
        ended.len(),
        2,
        "the refusal's end wasn't said the once: {ended:?}"
    );
    assert!(
        ended[1].contains("each change is kept as a line once more"),
        "the refusal's end doesn't say lines are kept again: {ended:?}"
    );
}

// A full disk that refuses the changes' file fails the next whole
// too, both being made in one folder: taken for the refusal's end,
// the failure left the end unsaid, or the refusal said again.
#[test]
fn a_whole_that_fails_within_a_refusal_neither_says_it_again_nor_hides_its_end() {
    let dir = tempfile::tempdir().unwrap();
    let (uses, mut kept, said) = started_heard(dir.path());
    busy(&uses);
    let path = dir.path().join(CHANGED);
    fs::create_dir(&path).unwrap();
    let told = || said.lock().unwrap().clone();
    kept.save(&uses, 100.0).unwrap();
    // A file stands where a whole is made before it is renamed in.
    let making = dir.path().join(".writing");
    let fails = |kept: &mut Kept, lib: &str, at: f64| {
        fs::remove_dir_all(&making).unwrap();
        fs::write(&making, "").unwrap();
        opened(&uses, lib, at);
        assert!(
            kept.save(&uses, at).is_err(),
            "a whole that can't be made was said written"
        );
        fs::remove_file(&making).unwrap();
    };
    fails(&mut kept, LIB0, 400.0);
    assert_eq!(
        kept.save(&uses, 405.0).unwrap(),
        Saved::Whole,
        "the whole that failed wasn't written at the next save"
    );
    let lasting = told();
    assert_eq!(
        lasting.len(),
        1,
        "a refusal that lasted through a whole that failed was said again: {lasting:?}"
    );
    fails(&mut kept, LIB1, 700.0);
    fs::remove_dir(&path).unwrap();
    assert_eq!(
        kept.save(&uses, 705.0).unwrap(),
        Saved::Whole,
        "the whole that failed wasn't written once the refusal ended"
    );
    let ended = told();
    assert_eq!(
        ended.len(),
        2,
        "a refusal ended after a whole that failed didn't say its end: {ended:?}"
    );
    assert!(
        ended[1].contains("each change is kept as a line once more"),
        "the refusal's end doesn't say lines are kept again: {ended:?}"
    );
}

// Nothing on disk carries what a guard said, so each says a refusal
// the once in its own life: one started while it lasts says it again,
// with what it couldn't read, and one started after its end, over a
// state that reads, says nothing of it.
#[test]
fn a_guard_started_within_a_refusal_says_it_again_and_one_after_its_end_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let (uses, mut kept) = kept_whole(dir.path());
    let path = dir.path().join(CHANGED);
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    opened(&uses, LIB0, 9.0);
    // A save that fails, its line having no file to go to: the disk
    // is left as a refusal leaves it, with nothing said of one.
    assert!(
        kept.save(&uses, 400.0).is_err(),
        "a line was kept in a folder"
    );
    let (next, mut kept, said) = started_heard(dir.path());
    let told = || said.lock().unwrap().clone();
    assert_eq!(told().len(), 1, "a start over a refusal: {:?}", told());
    assert!(
        told()[0].starts_with("reading what changed of what uses each source: "),
        "a changes' file that can't be read isn't said as that: {:?}",
        told()
    );
    opened(&next, LIB1, 9.5);
    assert_eq!(kept.save(&next, 700.0).unwrap(), Saved::Whole, "no whole");
    assert!(
        told().len() == 2 && told()[1].contains("written whole until it can be"),
        "a guard started within a refusal didn't say it the once: {:?}",
        told()
    );
    fs::remove_dir(&path).unwrap();
    opened(&next, LIB2, 9.7);
    assert_eq!(kept.save(&next, 1_000.0).unwrap(), Saved::Whole, "no whole");
    assert!(
        told().len() == 3 && told()[2].contains("kept as a line once more"),
        "the guard that said a refusal didn't say its end: {:?}",
        told()
    );
    let (_, _, after) = started_heard(dir.path());
    assert_eq!(
        *after.lock().unwrap(),
        Vec::<String>::new(),
        "a guard started after a refusal's end, over a state that reads, said something"
    );
}

// A refusal held to its first reason hid that the disk had filled
// behind a folder cleared by hand.
#[test]
fn a_refusal_whose_reason_changes_is_said_again() {
    let dir = tempfile::tempdir().unwrap();
    let (uses, mut kept, said) = started_heard(dir.path());
    busy(&uses);
    fs::create_dir(dir.path().join(CHANGED)).unwrap();
    // Refused first where the file is made beside its name, at a
    // link to nowhere, which the write that fails takes away: the
    // next is refused at the folder in its name's place.
    let making = dir.path().join(".writing");
    fs::create_dir(&making).unwrap();
    let beside = format!("{CHANGED}.{}.new", std::process::id());
    std::os::unix::fs::symlink("/nowhere/at/all", making.join(beside)).unwrap();
    kept.save(&uses, 100.0).unwrap();
    opened(&uses, LIB0, 9.0);
    assert_eq!(kept.save(&uses, 400.0).unwrap(), Saved::Whole, "no whole");
    let told = || said.lock().unwrap().clone();
    assert_eq!(told().len(), 2, "one line a reason: {:?}", told());
    assert_ne!(
        told()[0],
        told()[1],
        "the case's two refusals read the same"
    );
    // Held to its first reason still, the second was said at every
    // whole for as long as it lasted.
    opened(&uses, LIB1, 9.5);
    assert_eq!(kept.save(&uses, 700.0).unwrap(), Saved::Whole, "no whole");
    assert_eq!(told().len(), 2, "a reason said twice: {:?}", told());
    fs::remove_dir(dir.path().join(CHANGED)).unwrap();
    opened(&uses, LIB2, 9.7);
    assert_eq!(kept.save(&uses, 1_000.0).unwrap(), Saved::Whole, "no whole");
    assert!(
        told().len() == 3 && told()[2].contains("kept as a line once more"),
        "a refusal whose reason changed didn't say its end the once: {:?}",
        told()
    );
}

/// What one mangling does to the two files in a guard's state.
type Mangled = fn(&Path);

// One line each, with the files left as a guard leaves them: a whole
// that won't read has changes beside it that then name another, and
// a line torn as it was written has no newline.
#[test]
fn what_a_start_leaves_unread_is_said_a_line_each() {
    let cases: [(&[&str], Mangled); 6] = [
        (
            &[
                "which starts afresh",
                "names whole 1 and the whole kept is 0",
            ],
            |state| fs::write(state.join(WHOLE), "{").unwrap(),
        ),
        (&["ends without its newline"], |state| {
            let text = fs::read(state.join(CHANGED)).unwrap();
            fs::write(state.join(CHANGED), &text[..text.len() - 1]).unwrap();
        }),
        (&["and the 0 after it are dropped"], |state| {
            let mut text = fs::read(state.join(CHANGED)).unwrap();
            text.extend(b"{\"opened\":");
            fs::write(state.join(CHANGED), text).unwrap();
        }),
        (&["names whole 7 and the whole kept is 1"], |state| {
            fs::write(state.join(CHANGED), "{\"of\":7}\n").unwrap();
        }),
        // A first line that won't read names none, which is said
        // though it is less than the whole kept.
        (&["names whole 0 and the whole kept is 1"], |state| {
            fs::write(state.join(CHANGED), "{\"of\":\n").unwrap();
        }),
        // Two such lines, as a guard from before the rule left one
        // for each folder it forgot or dated later, said the once.
        (&["stops a folder counting as watched"], |state| {
            let mut text = fs::read(state.join(CHANGED)).unwrap();
            text.extend(b"{\"watched\":{\"/t/a\":50.0}}\n");
            text.extend(b"{\"watched\":{\"/t/a\":null}}\n");
            fs::write(state.join(CHANGED), text).unwrap();
        }),
    ];
    for (says, mangled) in cases {
        let dir = tempfile::tempdir().unwrap();
        let (uses, mut kept) = started(dir.path());
        busy(&uses);
        uses.lock().unwrap().watching(Path::new("/t/a"), 1.0);
        kept.save(&uses, 100.0).unwrap();
        opened(&uses, LIB0, 9.0);
        assert_eq!(kept.save(&uses, 400.0).unwrap(), Saved::Changes, "no line");
        mangled(dir.path());
        let (_, _, said) = started_heard(dir.path());
        let said = said.lock().unwrap().clone();
        assert_eq!(said.len(), says.len(), "for what {says:?}: {said:?}");
        for (said, says) in said.iter().zip(says) {
            assert!(
                said.contains(says),
                "a line doesn't say what it leaves unread, {says}: {said}"
            );
        }
    }
}

// A command reads beside a running guard. Read whole first, a whole
// that guard wrote before the changes were read left the reader with
// the whole before it and changes naming the new one, unread: short
// of every change since the whole before.
#[test]
fn a_whole_landing_between_a_readers_two_reads_leaves_it_short_of_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let (uses, mut kept) = kept_whole(dir.path());
    opened(&uses, LIB0, 9.0);
    assert_eq!(kept.save(&uses, 400.0).unwrap(), Saved::Changes, "no line");
    let (tells, said) = heard();
    let (read, _) = read_between(dir.path(), tells, || {
        assert_eq!(
            kept.save(&uses, 100.0 + WHOLE_EVERY).unwrap(),
            Saved::Whole,
            "a change that waited its hours wasn't written into the whole"
        );
    });
    assert_eq!(
        read,
        *uses.lock().unwrap(),
        "a reader whose two reads a whole landed between read other than the guard holds"
    );
    // Said, it went to the standard error of a command run beside a
    // healthy guard, and read as damage where nothing is wrong.
    assert_eq!(
        *said.lock().unwrap(),
        Vec::<String>::new(),
        "changes that name the whole before the one kept, which holds them, were said"
    );
}

// A guard from before a forgetting was written whole kept it as a
// line. Read as sound, the whole alone went on saying the folder was
// watched, or watched since the earlier date, for up to six hours.
#[test]
fn a_line_left_that_stops_a_folder_counting_as_watched_owes_the_whole() {
    let lines = [
        (
            "forgets a watched folder",
            "{\"watched\":{\"/t/a\":null}}",
            None,
        ),
        (
            "watches one from later",
            "{\"watched\":{\"/t/a\":50.0}}",
            Some(50.0),
        ),
    ];
    for (what, line, dated) in lines {
        let dir = tempfile::tempdir().unwrap();
        let (uses, mut kept) = started(dir.path());
        busy(&uses);
        uses.lock().unwrap().watching(Path::new("/t/a"), 1.0);
        kept.save(&uses, 100.0).unwrap();
        let path = dir.path().join(CHANGED);
        let mut text = fs::read(&path).unwrap();
        // With an open kept after it, as a guard goes on keeping them
        // until its next whole: the last line read owes nothing.
        let after = format!("{line}\n{{\"opened\":{{\"{LIB2}\":9.0}}}}\n");
        text.extend(after.as_bytes());
        fs::write(&path, text).unwrap();
        let (next, mut kept) = started(dir.path());
        assert_eq!(
            next.lock().unwrap().opened.get(Path::new(LIB2)),
            Some(&9.0),
            "the open kept after a line that {what} wasn't read"
        );
        let watched = |uses: &Uses| uses.watched.get(Path::new("/t/a")).copied();
        assert_eq!(
            watched(&next.lock().unwrap()),
            dated,
            "a line that {what} wasn't read"
        );
        assert_eq!(
            kept.save(&next, 400.0).unwrap(),
            Saved::Whole,
            "a line read that {what} left the whole saying the folder is watched as before"
        );
        let whole: Uses = state::load(&dir.path().join(WHOLE)).unwrap().unwrap();
        assert_eq!(
            watched(&whole),
            dated,
            "the whole alone says other than a line that {what}"
        );
    }
}

// A line that watches a folder newly stops nothing counting, and owes
// nothing as it is read.
#[test]
fn a_line_left_that_watches_a_folder_newly_owes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let (uses, mut kept) = kept_whole(dir.path());
    uses.lock().unwrap().watching(Path::new("/t/b"), 2.0);
    assert_eq!(kept.save(&uses, 400.0).unwrap(), Saved::Changes, "no line");
    let (next, mut kept, said) = started_heard(dir.path());
    assert_eq!(
        *said.lock().unwrap(),
        Vec::<String>::new(),
        "a line read that watches a folder newly was said as one that stops one counting"
    );
    assert_eq!(
        kept.save(&next, 700.0).unwrap(),
        Saved::Nothing,
        "a line read that watches a folder newly had the whole written"
    );
}

// Begun in place, a stop between the cut and the write left a file
// with no first line, and every line a guard appended to it unread.
#[test]
fn the_changes_file_is_begun_beside_itself_and_the_one_before_left_whole() {
    let dir = tempfile::tempdir().unwrap();
    let (uses, mut kept) = kept_whole(dir.path());
    opened(&uses, LIB0, 9.0);
    assert_eq!(kept.save(&uses, 400.0).unwrap(), Saved::Changes, "no line");
    let path = dir.path().join(CHANGED);
    let before = fs::read(&path).unwrap();
    let inode = fs::metadata(&path).unwrap().ino();
    let mut held = fs::File::open(&path).unwrap();
    assert_eq!(
        kept.save(&uses, 100.0 + WHOLE_EVERY).unwrap(),
        Saved::Whole,
        "a change that waited its hours wasn't written into the whole"
    );
    assert_ne!(
        fs::metadata(&path).unwrap().ino(),
        inode,
        "the changes' file was begun again in place"
    );
    let mut still = Vec::new();
    held.read_to_end(&mut still).unwrap();
    assert_eq!(
        still, before,
        "the file the lines were in was cut or written over as the next was begun"
    );
}

// A count at its last number wrapped to zero, the number that means
// none: every line kept after that whole was left unread.
#[test]
fn a_count_at_its_last_number_begins_again_at_one() {
    let dir = tempfile::tempdir().unwrap();
    let (uses, _) = kept_whole(dir.path());
    let whole = dir.path().join(WHOLE);
    let mut kept: serde_json::Value = state::load(&whole).unwrap().unwrap();
    kept["whole"] = u64::MAX.into();
    state::save(&whole, &kept).unwrap();
    fs::write(
        dir.path().join(CHANGED),
        format!("{{\"of\":{}}}\n", u64::MAX),
    )
    .unwrap();
    let (next, mut kept) = started(dir.path());
    assert_eq!(
        *next.lock().unwrap(),
        *uses.lock().unwrap(),
        "a whole and changes that name the last number weren't read"
    );
    opened(&next, LIB0, 9.0);
    assert_eq!(kept.save(&next, 400.0).unwrap(), Saved::Changes, "no line");
    opened(&next, LIB1, 9.5);
    assert_eq!(
        kept.save(&next, 100.0 + WHOLE_EVERY).unwrap(),
        Saved::Whole,
        "a change that waited its hours wasn't written into the whole"
    );
    let numbered: serde_json::Value = state::load(&whole).unwrap().unwrap();
    assert_eq!(
        numbered["whole"].as_u64(),
        Some(1),
        "the whole after the last number isn't numbered one"
    );
    opened(&next, LIB2, 9.7);
    assert_eq!(
        kept.save(&next, 100.0 + WHOLE_EVERY + 300.0).unwrap(),
        Saved::Changes,
        "no line"
    );
    assert_eq!(
        read(dir.path()).0,
        *next.lock().unwrap(),
        "a line kept after the whole that follows the last number was left unread"
    );
}

// The count reaches its last number from the changes' first line
// alone, beside an ordinary whole: the next whole is numbered one,
// as the one before it was, and the lines after it are read.
#[test]
fn changes_that_name_the_last_number_are_left_unread_and_the_next_whole_is_one() {
    let dir = tempfile::tempdir().unwrap();
    let (uses, _) = kept_whole(dir.path());
    let last = format!("{{\"of\":{}}}\n", u64::MAX);
    fs::write(dir.path().join(CHANGED), last).unwrap();
    let (next, mut kept, said) = started_heard(dir.path());
    let said = said.lock().unwrap().clone();
    assert!(
        said.len() == 1 && said[0].contains("names whole 18446744073709551615"),
        "changes that name a later whole than the one kept weren't said: {said:?}"
    );
    assert_eq!(
        *next.lock().unwrap(),
        *uses.lock().unwrap(),
        "the whole beside changes that name the last number wasn't read"
    );
    opened(&next, LIB0, 9.0);
    assert_eq!(kept.save(&next, 400.0).unwrap(), Saved::Whole, "no whole");
    let whole = dir.path().join(WHOLE);
    let numbered: serde_json::Value = state::load(&whole).unwrap().unwrap();
    assert_eq!(
        numbered["whole"].as_u64(),
        Some(1),
        "the whole after the last number isn't numbered one"
    );
    opened(&next, LIB1, 9.5);
    assert_eq!(kept.save(&next, 700.0).unwrap(), Saved::Changes, "no line");
    assert_eq!(
        read(dir.path()).0,
        *next.lock().unwrap(),
        "a line kept after the whole that follows the last number was left unread"
    );
}

// Skipped as an open dated by no number is, the folder's earlier date
// stood on disk: the side that trusts opens heard before it.
#[test]
fn a_watched_folder_dated_by_no_number_is_kept_as_forgotten() {
    for never in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let dir = tempfile::tempdir().unwrap();
        let (uses, mut kept) = started(dir.path());
        busy(&uses);
        uses.lock().unwrap().watching(Path::new("/t/a"), 1.0);
        kept.save(&uses, 100.0).unwrap();
        uses.lock()
            .unwrap()
            .watched
            .insert(PathBuf::from("/t/a"), never);
        assert_eq!(
            kept.save(&uses, 400.0).unwrap(),
            Saved::Whole,
            "a folder watched since {never} left its earlier date standing"
        );
        let whole: Uses = state::load(&dir.path().join(WHOLE)).unwrap().unwrap();
        assert_eq!(
            whole.watched.get(Path::new("/t/a")),
            None,
            "the whole says a folder watched since {never} is watched"
        );
        assert_eq!(
            kept.save(&uses, 700.0).unwrap(),
            Saved::Nothing,
            "a folder watched since {never} is a change at every save"
        );
    }
}
