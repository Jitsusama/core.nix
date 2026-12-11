//! Cases for how what uses each source is kept: what each save writes,
//! and what the guard started next reads of it.

use super::*;

mod edges;

fn opened(uses: &Mutex<Uses>, path: &str, at: f64) {
    uses.lock().unwrap().opened(Path::new(path), at);
}

/// A guard's start over `state`: what it read, behind the lock the
/// listener shares, and what it saves by.
fn started(state: &Path) -> (Mutex<Uses>, Kept) {
    let (uses, kept) = read(state);
    (Mutex::new(uses), kept)
}

/// The bytes of both files, which a save that writes nothing leaves
/// as they were, and the whole's inode, which every whole written
/// changes.
fn written(state: &Path) -> (Vec<u8>, Vec<u8>, u64) {
    use std::os::unix::fs::MetadataExt;
    let whole = state.join(WHOLE);
    (
        fs::read(&whole).unwrap(),
        fs::read(state.join(CHANGED)).unwrap(),
        fs::metadata(&whole).unwrap().ino(),
    )
}

/// Many opens, so the whole is large beside a line of one change.
fn busy(uses: &Mutex<Uses>) {
    for file in 0..200 {
        opened(uses, &format!("/t/target/debug/deps/lib{file}.rlib"), 5.0);
    }
}

#[test]
fn a_save_where_nothing_changed_writes_no_byte() {
    let dir = tempfile::tempdir().unwrap();
    let (uses, mut kept) = started(dir.path());
    busy(&uses);
    assert_eq!(
        kept.save(&uses, 100.0).unwrap(),
        Saved::Whole,
        "a guard's first save, with no changes' file to take a line, wrote no whole"
    );
    let before = written(dir.path());
    assert_eq!(
        kept.save(&uses, 400.0).unwrap(),
        Saved::Nothing,
        "a save with nothing changed said it wrote"
    );
    assert_eq!(
        written(dir.path()),
        before,
        "a save with nothing changed wrote to a file"
    );
    // Nor does one after hours with nothing waiting to be written
    // into the whole.
    assert_eq!(
        kept.save(&uses, 100.0 + 2.0 * WHOLE_EVERY).unwrap(),
        Saved::Nothing,
        "the whole was written again with no change since it"
    );
    assert_eq!(
        written(dir.path()),
        before,
        "a save hours on with nothing changed wrote to a file"
    );
}

#[test]
fn a_change_is_kept_as_a_line_and_read_by_the_guard_started_next() {
    let dir = tempfile::tempdir().unwrap();
    let (uses, mut kept) = started(dir.path());
    busy(&uses);
    uses.lock().unwrap().watching(Path::new("/t/old"), 1.0);
    uses.lock()
        .unwrap()
        .opened_scratch(Path::new("/q/tmp/lab"), 2.0);
    kept.save(&uses, 100.0).unwrap();
    let (whole, _, inode) = written(dir.path());
    opened(&uses, "/t/target/debug/deps/lib0.rlib", 9.0);
    opened(&uses, "/t/target/debug/deps/libnew.rlib", 8.0);
    uses.lock().unwrap().watching(Path::new("/t/new"), 3.0);
    uses.lock()
        .unwrap()
        .opened_scratch(Path::new("/q/tmp/lab"), 7.0);
    assert_eq!(
        kept.save(&uses, 400.0).unwrap(),
        Saved::Changes,
        "a few changes beside a large whole weren't kept as a line"
    );
    let after = written(dir.path());
    assert_eq!(
        (&after.0, after.2),
        (&whole, inode),
        "the whole was written for a few changes"
    );
    let lines = String::from_utf8(after.1).unwrap();
    assert_eq!(
        lines.lines().count(),
        2,
        "the changes' file holds other than its first line and one save's: {lines}"
    );
    assert!(
        !lines.contains("lib1.rlib"),
        "a line of changes names what didn't change: {lines}"
    );
    let (next, _) = read(dir.path());
    assert_eq!(
        next,
        *uses.lock().unwrap(),
        "the next guard read other than what the last held as it saved"
    );
}

#[test]
fn the_whole_written_after_changes_says_what_the_whole_and_they_said() {
    let dir = tempfile::tempdir().unwrap();
    let (uses, mut kept) = started(dir.path());
    busy(&uses);
    kept.save(&uses, 100.0).unwrap();
    opened(&uses, "/t/target/debug/deps/lib0.rlib", 9.0);
    uses.lock()
        .unwrap()
        .opened
        .remove(Path::new("/t/target/debug/deps/lib1.rlib"));
    assert_eq!(kept.save(&uses, 400.0).unwrap(), Saved::Changes, "no line");
    let (said, _) = read(dir.path());
    assert_eq!(
        said,
        *uses.lock().unwrap(),
        "the whole and its line say other than what was held, one forgotten among them"
    );
    // The oldest change has waited its hours, and nothing more has
    // changed: the whole is written by that alone.
    assert_eq!(
        kept.save(&uses, 100.0 + WHOLE_EVERY).unwrap(),
        Saved::Whole,
        "a change that waited its hours wasn't written into the whole"
    );
    let (_, lines, _) = written(dir.path());
    assert_eq!(
        String::from_utf8(lines).unwrap().lines().count(),
        1,
        "the changes' file kept lines the whole now holds"
    );
    let whole: Uses = state::load(&dir.path().join(WHOLE)).unwrap().unwrap();
    assert_eq!(
        whole, said,
        "the whole says other than the whole before it and its changes did"
    );
    assert_eq!(
        read(dir.path()).0,
        said,
        "the next guard read other than the whole"
    );
}

#[test]
fn changes_grown_to_a_part_of_the_whole_are_written_into_it() {
    let dir = tempfile::tempdir().unwrap();
    let (uses, mut kept) = started(dir.path());
    busy(&uses);
    kept.save(&uses, 100.0).unwrap();
    // Half of them opened again: a line past a quarter of the whole.
    for file in 0..100 {
        opened(&uses, &format!("/t/target/debug/deps/lib{file}.rlib"), 6.0);
    }
    assert_eq!(
        kept.save(&uses, 400.0).unwrap(),
        Saved::Whole,
        "changes half the whole's size were kept as a line"
    );
    opened(&uses, "/t/target/debug/deps/lib0.rlib", 7.0);
    assert_eq!(
        kept.save(&uses, 700.0).unwrap(),
        Saved::Changes,
        "the count of changes wasn't begun again at the whole"
    );
}

#[test]
fn a_torn_last_line_is_dropped_and_the_lines_before_it_read() {
    let dir = tempfile::tempdir().unwrap();
    let (uses, mut kept) = started(dir.path());
    busy(&uses);
    kept.save(&uses, 100.0).unwrap();
    opened(&uses, "/t/target/debug/deps/lib0.rlib", 9.0);
    kept.save(&uses, 400.0).unwrap();
    let held = uses.lock().unwrap().clone();
    opened(&uses, "/t/target/debug/deps/lib1.rlib", 9.5);
    kept.save(&uses, 700.0).unwrap();
    // The last line loses its end, as a guard stopped mid-write
    // leaves it.
    let path = dir.path().join(CHANGED);
    let lines = fs::read(&path).unwrap();
    fs::write(&path, &lines[..lines.len() - 9]).unwrap();
    let (next, mut kept) = read(dir.path());
    assert_eq!(
        next, held,
        "a torn last line took the lines before it, or was read"
    );
    // Nothing is appended after a torn line: the whole is written.
    let next = Mutex::new(next);
    assert_eq!(
        kept.save(&next, 1_000.0).unwrap(),
        Saved::Whole,
        "a guard started over a torn line didn't write the whole"
    );
    assert_eq!(
        read(dir.path()).0,
        held,
        "the whole written over a torn line"
    );
}

#[test]
fn changes_kept_since_another_whole_are_left_unread() {
    let dir = tempfile::tempdir().unwrap();
    let (uses, mut kept) = started(dir.path());
    busy(&uses);
    kept.save(&uses, 100.0).unwrap();
    opened(&uses, "/t/target/debug/deps/lib0.rlib", 9.0);
    kept.save(&uses, 400.0).unwrap();
    // A guard from before the changes were kept saves its whole
    // over this one's, with what it heard itself.
    let older = Mutex::new(Uses::default());
    busy(&older);
    opened(&older, "/t/target/debug/deps/lib0.rlib", 20.0);
    let older = older.into_inner().unwrap();
    state::save(&dir.path().join(WHOLE), &older).unwrap();
    let (next, mut kept) = read(dir.path());
    assert_eq!(
        next, older,
        "changes made since another whole were read onto this one"
    );
    let next = Mutex::new(next);
    assert_eq!(
        kept.save(&next, 1_000.0).unwrap(),
        Saved::Whole,
        "the stale changes weren't begun again"
    );
    // The whole written then is named by neither file as it stood,
    // so changes left by a write that failed halfway never match.
    opened(&next, "/t/target/debug/deps/lib0.rlib", 30.0);
    assert_eq!(
        kept.save(&next, 1_300.0).unwrap(),
        Saved::Changes,
        "no line"
    );
    let lines = fs::read_to_string(dir.path().join(CHANGED)).unwrap();
    assert!(
        lines.starts_with("{\"of\":2}\n"),
        "the whole took a count a file already named: {lines}"
    );
    assert_eq!(
        read(dir.path()).0,
        *next.lock().unwrap(),
        "the next guard's read"
    );
}

#[test]
fn a_save_refused_is_made_whole_at_the_next() {
    let dir = tempfile::tempdir().unwrap();
    let (uses, mut kept) = started(dir.path());
    busy(&uses);
    kept.save(&uses, 100.0).unwrap();
    // The changes' file is gone and a folder stands in its place.
    let path = dir.path().join(CHANGED);
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    opened(&uses, "/t/target/debug/deps/lib0.rlib", 9.0);
    assert!(
        kept.save(&uses, 400.0).is_err(),
        "a line that couldn't be written was said saved"
    );
    fs::remove_dir(&path).unwrap();
    // Nothing changed since, and the change that wasn't kept is.
    assert_eq!(
        kept.save(&uses, 700.0).unwrap(),
        Saved::Whole,
        "the save after a refused one wasn't whole"
    );
    assert_eq!(
        read(dir.path()).0,
        *uses.lock().unwrap(),
        "what a refused save held was lost"
    );
}

#[test]
fn a_line_is_never_kept_in_a_file_that_names_no_whole() {
    let dir = tempfile::tempdir().unwrap();
    let (uses, mut kept) = started(dir.path());
    busy(&uses);
    kept.save(&uses, 100.0).unwrap();
    // Gone by another hand: a file made anew for the line would
    // name no whole, and the next guard would leave it unread.
    fs::remove_file(dir.path().join(CHANGED)).unwrap();
    opened(&uses, "/t/target/debug/deps/lib0.rlib", 9.0);
    assert!(
        kept.save(&uses, 400.0).is_err(),
        "a line was kept where no file named its whole"
    );
    assert_eq!(
        kept.save(&uses, 700.0).unwrap(),
        Saved::Whole,
        "the save after wasn't whole"
    );
    assert_eq!(
        read(dir.path()).0,
        *uses.lock().unwrap(),
        "what the line held was lost"
    );
}

#[test]
fn paths_that_arent_utf8_are_kept_in_a_line_as_they_were() {
    use std::os::unix::ffi::OsStrExt;
    let dir = tempfile::tempdir().unwrap();
    let (uses, mut kept) = started(dir.path());
    busy(&uses);
    kept.save(&uses, 100.0).unwrap();
    let odd = Path::new(std::ffi::OsStr::from_bytes(b"/t/\xff/deps/liba.rlib"));
    uses.lock().unwrap().opened(odd, 6.0);
    assert_eq!(kept.save(&uses, 400.0).unwrap(), Saved::Changes, "no line");
    assert_eq!(
        read(dir.path()).0.opened.get(odd),
        Some(&6.0),
        "a path in another encoding came back other than it was kept"
    );
}

const LIB0: &str = "/t/target/debug/deps/lib0.rlib";
const LIB1: &str = "/t/target/debug/deps/lib1.rlib";
const LIB2: &str = "/t/target/debug/deps/lib2.rlib";

/// A guard's start over nothing, with a whole saved at 100 s.
fn kept_whole(state: &Path) -> (Mutex<Uses>, Kept) {
    let (uses, mut kept) = started(state);
    busy(&uses);
    assert_eq!(
        kept.save(&uses, 100.0).unwrap(),
        Saved::Whole,
        "a guard's first save wrote no whole"
    );
    (uses, kept)
}

/// What one change does to what uses each source.
type Change = fn(&mut Uses);

#[test]
fn what_stops_a_folder_counting_as_watched_waits_for_no_line() {
    let changes: [(&str, Change); 4] = [
        ("forgotten", |uses| {
            uses.watched.remove(Path::new("/t/a"));
        }),
        // As the marks' walk does under one lock: one such change
        // among others that are none is enough.
        ("forgotten as another is first watched", |uses| {
            uses.watched.remove(Path::new("/t/a"));
            uses.watching(Path::new("/t/c"), 3.0);
        }),
        ("watched from later, events lost,", |uses| uses.lost(50.0)),
        ("unwatched by a guard gone deaf", Uses::deaf),
    ];
    for (what, change) in changes {
        let dir = tempfile::tempdir().unwrap();
        let (uses, mut kept) = started(dir.path());
        busy(&uses);
        uses.lock().unwrap().watching(Path::new("/t/a"), 1.0);
        kept.save(&uses, 100.0).unwrap();
        // A folder newly watched is no such change: a guard that reads
        // the whole alone knows nothing of it, and dates nothing by it.
        uses.lock().unwrap().watching(Path::new("/t/b"), 2.0);
        assert_eq!(
            kept.save(&uses, 400.0).unwrap(),
            Saved::Changes,
            "a folder newly watched was written whole"
        );
        change(&mut uses.lock().unwrap());
        assert_eq!(
            kept.save(&uses, 700.0).unwrap(),
            Saved::Whole,
            "a folder {what} was kept as a line, so a guard that reads the whole alone \
             dates its builds by opens heard before"
        );
        let whole: Uses = state::load(&dir.path().join(WHOLE)).unwrap().unwrap();
        assert_eq!(
            whole.watched,
            uses.lock().unwrap().watched,
            "the whole alone says other than what is watched, a folder {what}"
        );
    }
}

#[test]
fn a_file_cut_before_a_newline_is_read_and_the_whole_written_next() {
    for lines in [0, 1] {
        let dir = tempfile::tempdir().unwrap();
        let (uses, mut kept) = kept_whole(dir.path());
        if lines == 1 {
            opened(&uses, LIB0, 9.0);
            kept.save(&uses, 400.0).unwrap();
        }
        let held = uses.lock().unwrap().clone();
        let path = dir.path().join(CHANGED);
        let text = fs::read(&path).unwrap();
        assert_eq!(text.last(), Some(&b'\n'), "the file ends in no newline");
        fs::write(&path, &text[..text.len() - 1]).unwrap();
        let (next, mut kept) = read(dir.path());
        assert_eq!(
            next, held,
            "with {lines} lines, a file whole but for its last newline wasn't read"
        );
        let next = Mutex::new(next);
        opened(&next, LIB1, 9.5);
        assert_eq!(
            kept.save(&next, 1_000.0).unwrap(),
            Saved::Whole,
            "with {lines} lines, a line was appended onto one that lost its newline, which \
             joins the two into one that won't read"
        );
        assert_eq!(
            read(dir.path()).0,
            *next.lock().unwrap(),
            "with {lines} lines, the guard after read other than was held"
        );
    }
}

#[test]
fn changes_that_name_the_whole_before_a_numbered_one_are_left_unread() {
    let dir = tempfile::tempdir().unwrap();
    let (uses, mut kept) = kept_whole(dir.path());
    opened(&uses, LIB0, 9.0);
    assert_eq!(kept.save(&uses, 400.0).unwrap(), Saved::Changes, "no line");
    let path = dir.path().join(CHANGED);
    let stale = fs::read(&path).unwrap();
    // The whole is written again holding a later open of the same
    // file, and the guard stops before the changes' file is begun.
    opened(&uses, LIB0, 20.0);
    assert_eq!(
        kept.save(&uses, 100.0 + WHOLE_EVERY).unwrap(),
        Saved::Whole,
        "no second whole"
    );
    fs::write(&path, &stale).unwrap();
    let (next, mut kept) = read(dir.path());
    assert_eq!(
        next,
        *uses.lock().unwrap(),
        "changes that name the whole before were laid over the whole after, an older open \
         over a newer"
    );
    let next = Mutex::new(next);
    assert_eq!(
        kept.save(&next, 200.0 + WHOLE_EVERY).unwrap(),
        Saved::Whole,
        "the stale changes weren't begun again"
    );
    let lines = fs::read_to_string(&path).unwrap();
    assert_eq!(
        lines, "{\"of\":3}\n",
        "the changes begun again name another whole"
    );
}

#[test]
fn a_guard_started_over_sound_changes_goes_on_from_them() {
    let dir = tempfile::tempdir().unwrap();
    let (uses, mut kept) = kept_whole(dir.path());
    opened(&uses, LIB0, 9.0);
    assert_eq!(kept.save(&uses, 400.0).unwrap(), Saved::Changes, "no line");
    let (next, mut kept) = started(dir.path());
    opened(&next, LIB1, 9.5);
    assert_eq!(
        kept.save(&next, 700.0).unwrap(),
        Saved::Changes,
        "a guard started over a whole and sound changes wrote the whole again"
    );
    let lines = fs::read_to_string(dir.path().join(CHANGED)).unwrap();
    assert!(
        lines.starts_with("{\"of\":1}\n") && lines.lines().count() == 3,
        "its line wasn't appended under the whole both name: {lines}"
    );
    assert_eq!(
        read(dir.path()).0,
        *next.lock().unwrap(),
        "the guard after read other than was held"
    );
    // Started again with nothing changing after: the lines it read
    // have waited since the whole was written, which the whole says.
    let (next, mut kept) = started(dir.path());
    assert_eq!(
        kept.save(&next, 99.0 + WHOLE_EVERY).unwrap(),
        Saved::Nothing,
        "lines read at a start were written into the whole before their hours"
    );
    assert_eq!(
        kept.save(&next, 100.0 + WHOLE_EVERY).unwrap(),
        Saved::Whole,
        "lines a guard read at its start never went into the whole"
    );
}

#[test]
fn a_clock_set_back_writes_the_whole_rather_than_wait_out_the_step() {
    let dir = tempfile::tempdir().unwrap();
    let (uses, mut kept) = started(dir.path());
    busy(&uses);
    kept.save(&uses, 100.0 + WHOLE_EVERY).unwrap();
    opened(&uses, LIB0, 9.0);
    assert_eq!(
        kept.save(&uses, 400.0 + WHOLE_EVERY).unwrap(),
        Saved::Changes,
        "no line"
    );
    opened(&uses, LIB1, 9.5);
    // To a second before the whole was written: back by far less than a
    // line may wait, so only the direction says the clock can't be read.
    assert_eq!(
        kept.save(&uses, 99.0 + WHOLE_EVERY).unwrap(),
        Saved::Whole,
        "with the clock set back to before the whole was written, a line waits as long \
         again as it may"
    );
}

#[test]
fn small_changes_are_written_into_the_whole_once_they_sum_to_a_part_of_it() {
    let dir = tempfile::tempdir().unwrap();
    let (mut uses, mut kept) = kept_whole(dir.path());
    let size = |name: &str| fs::metadata(dir.path().join(name)).unwrap().len();
    let (whole, first) = (size(WHOLE), size(CHANGED));
    let mut lines = Vec::new();
    loop {
        let before = size(CHANGED) - first;
        let file = format!("/t/target/debug/deps/libx{:04}.rlib", lines.len());
        opened(&uses, &file, 6.0);
        let saved = kept.save(&uses, 400.0).unwrap();
        if saved == Saved::Whole {
            // Each line is as long as the first, the paths being so.
            let line: u64 = lines[0];
            assert!(
                (before + line) * PART > whole,
                "the whole was written with the lines at {before} bytes and one of {line} \
                 more, short of a part of the whole's {whole}"
            );
            break;
        }
        assert_eq!(saved, Saved::Changes, "an open wrote nothing");
        let after = size(CHANGED) - first;
        assert!(
            after * PART <= whole,
            "a line was appended that took the lines to {after} bytes, past a part of the \
             whole's {whole}"
        );
        lines.push(after - before);
        // A guard started over the lines counts them as the one before.
        if lines.len() == 3 {
            (uses, kept) = started(dir.path());
            assert_eq!(
                kept.changed_bytes, after,
                "a guard started over three lines counts other than their bytes"
            );
        }
    }
    assert!(
        lines.len() > 3,
        "one line alone passed the part, so no sum was tried: {lines:?}"
    );
}

#[test]
fn a_line_that_wont_read_takes_those_after_it() {
    let dir = tempfile::tempdir().unwrap();
    let (uses, mut kept) = kept_whole(dir.path());
    opened(&uses, LIB0, 9.0);
    kept.save(&uses, 400.0).unwrap();
    let held = uses.lock().unwrap().clone();
    opened(&uses, LIB1, 9.5);
    kept.save(&uses, 700.0).unwrap();
    opened(&uses, LIB2, 9.7);
    kept.save(&uses, 1_000.0).unwrap();
    let path = dir.path().join(CHANGED);
    let text = fs::read_to_string(&path).unwrap();
    let mut lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines.len(),
        4,
        "not the first line and three saves': {text}"
    );
    lines[2] = &lines[2][..lines[2].len() - 9];
    fs::write(&path, lines.join("\n") + "\n").unwrap();
    assert_eq!(
        read(dir.path()).0,
        held,
        "a line after one that won't read was laid over a record short of what it was made \
         from, or a line before it was dropped"
    );
}

#[test]
fn changes_beside_a_whole_that_wont_read_are_left_unread() {
    let dir = tempfile::tempdir().unwrap();
    let (uses, mut kept) = kept_whole(dir.path());
    opened(&uses, LIB0, 9.0);
    kept.save(&uses, 400.0).unwrap();
    fs::write(dir.path().join(WHOLE), "{ not what was kept").unwrap();
    let (next, mut kept) = read(dir.path());
    assert_eq!(
        next,
        Uses::default(),
        "changes were laid over nothing where the whole won't read"
    );
    let next = Mutex::new(next);
    opened(&next, LIB0, 30.0);
    assert_eq!(
        kept.save(&next, 1_000.0).unwrap(),
        Saved::Whole,
        "a line was kept beside a whole that won't read"
    );
    let lines = fs::read_to_string(dir.path().join(CHANGED)).unwrap();
    assert_eq!(
        lines, "{\"of\":2}\n",
        "the whole took a count the changes named"
    );
    assert_eq!(
        read(dir.path()).0,
        *next.lock().unwrap(),
        "the guard after read other than was held"
    );
}

#[test]
fn a_changes_file_that_cant_be_begun_has_each_change_written_whole() {
    use std::os::unix::fs::MetadataExt;
    let dir = tempfile::tempdir().unwrap();
    let (uses, mut kept) = started(dir.path());
    busy(&uses);
    // A folder stands where the changes' file goes, which no rename
    // replaces.
    let path = dir.path().join(CHANGED);
    fs::create_dir(&path).unwrap();
    assert_eq!(
        kept.save(&uses, 100.0).unwrap(),
        Saved::Whole,
        "a whole that landed was said failed, which has it written again at every step"
    );
    let inode = || fs::metadata(dir.path().join(WHOLE)).unwrap().ino();
    let before = inode();
    assert_eq!(
        kept.save(&uses, 105.0).unwrap(),
        Saved::Nothing,
        "the whole was written again with nothing changed"
    );
    assert_eq!(inode(), before, "a save that said nothing wrote the whole");
    opened(&uses, LIB0, 9.0);
    assert_eq!(
        kept.save(&uses, 400.0).unwrap(),
        Saved::Whole,
        "a change wasn't written whole where no line can be kept"
    );
    assert_eq!(
        read(dir.path()).0,
        *uses.lock().unwrap(),
        "the whole alone says other than was held"
    );
    fs::remove_dir(&path).unwrap();
    opened(&uses, LIB1, 9.5);
    assert_eq!(
        kept.save(&uses, 700.0).unwrap(),
        Saved::Whole,
        "the first change after the folder went wasn't written whole"
    );
    opened(&uses, LIB2, 9.7);
    assert_eq!(
        kept.save(&uses, 1_000.0).unwrap(),
        Saved::Changes,
        "no line was kept once the changes' file could be begun"
    );
    assert_eq!(
        read(dir.path()).0,
        *uses.lock().unwrap(),
        "the guard after read other than was held"
    );
}

// Owed with the changes' file refused, the whole is written again
// only by a change, since the one that landed holds everything. Read
// so of a whole that didn't land, the step after its failure said
// nothing to write, with the change on no disk until the next came.
#[test]
fn a_whole_that_fails_while_the_changes_file_is_refused_is_written_at_the_next_save() {
    let dir = tempfile::tempdir().unwrap();
    let (uses, mut kept) = started(dir.path());
    busy(&uses);
    fs::create_dir(dir.path().join(CHANGED)).unwrap();
    assert_eq!(
        kept.save(&uses, 100.0).unwrap(),
        Saved::Whole,
        "a whole that landed was said failed"
    );
    // A file stands where a whole is made before it is renamed in.
    let making = dir.path().join(".writing");
    fs::remove_dir_all(&making).unwrap();
    fs::write(&making, "").unwrap();
    opened(&uses, LIB0, 9.0);
    assert!(
        kept.save(&uses, 400.0).is_err(),
        "a whole that can't be made was said written"
    );
    fs::remove_file(&making).unwrap();
    assert_eq!(
        kept.save(&uses, 405.0).unwrap(),
        Saved::Whole,
        "the whole that failed wasn't written at the next save, nothing having changed since"
    );
    assert_eq!(
        read(dir.path()).0,
        *uses.lock().unwrap(),
        "the whole alone says other than was held"
    );
    assert_eq!(
        kept.save(&uses, 410.0).unwrap(),
        Saved::Nothing,
        "the whole was written again with nothing changed, once it had landed"
    );
}

#[test]
fn a_moment_that_is_no_number_is_never_kept_as_a_line() {
    let dir = tempfile::tempdir().unwrap();
    let (uses, mut kept) = kept_whole(dir.path());
    for (file, at) in [
        (LIB0, f64::NAN),
        ("/t/target/debug/deps/libn.rlib", f64::INFINITY),
    ] {
        uses.lock().unwrap().opened.insert(PathBuf::from(file), at);
    }
    let before = written(dir.path());
    assert_eq!(
        kept.save(&uses, 400.0).unwrap(),
        Saved::Nothing,
        "a moment that is no number was kept, which a line writes as its path forgotten"
    );
    assert_eq!(
        written(dir.path()),
        before,
        "a save that said nothing wrote"
    );
}
