//! What a start says of the file it read, and what the first write
//! after it keeps: the entries it left out are named by their place,
//! and the file as it stood is copied aside before a write drops
//! them; a file that lists more than the node keeps is said so, and
//! comes back to the most as ended ones go; and the arrangements
//! that stand to post are counted, with their authors.

use super::*;

/// Each copy of `dir`'s file kept aside before a write.
fn asides(dir: &Path) -> Vec<PathBuf> {
    let folder = fs::read_dir(dir).expect("the folder lists");
    let mut asides: Vec<PathBuf> = folder
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| {
            let name = path.file_name().and_then(|name| name.to_str());
            name.is_some_and(|name| name.starts_with("arrangements.json.left-out."))
        })
        .collect();
    asides.sort();
    asides
}

/// The one line of the log so far that holds `words`.
fn line(words: &str) -> String {
    let logged = crate::lines::said_holding(words);
    assert_eq!(
        logged.len(),
        1,
        "the log doesn't say «{words}» once: {logged:?}"
    );
    logged.into_iter().next().unwrap_or_default()
}

// The next write drops an entry a start couldn't read, so the log
// has to say which one it was: a count alone leaves whoever reads it
// to find the entry in a file that no longer holds it.
#[test]
fn a_start_names_each_entry_that_reads_as_no_arrangement_by_its_place_in_the_list() {
    let dir = tempfile::tempdir().expect("a folder");
    let good = arranged(TIDE, State::Stands, at("2026-12-14T15:00:00Z"));
    let whole = serde_json::to_string(&good).expect("it writes");
    let text = format!("[7,{{}},{whole},\"oars\"]");
    fs::write(dir.path().join("arrangements.json"), text).expect("a file");
    assert_eq!(all(&arrangements(dir.path())), [good], "what reads is kept");
    let said = line("read as no arrangement");
    assert!(
        said.ends_with("counted from one, the list's 1, 2, 4"),
        "the log doesn't name the three by their places: {said}"
    );
    let many = tempfile::tempdir().expect("a folder");
    let text = format!("[{}]", vec!["7"; 20].join(","));
    fs::write(many.path().join("arrangements.json"), text).expect("a file");
    drop(arrangements(many.path()));
    let logged = crate::lines::said_holding("holds 20 entries that read as no arrangement");
    let said = logged.first().map_or("", String::as_str);
    assert!(
        said.ends_with("13, 14, 15, 16 and 4 more"),
        "the log names more than sixteen places, or doesn't say how many more: {logged:?}"
    );
}

// An entry that shares its key with one that stands in its place is
// dropped by the next write as surely as one that doesn't read, and
// was dropped with no word at all.
#[test]
fn a_start_names_each_entry_another_by_its_key_stands_in_place_of() {
    let dir = tempfile::tempdir().expect("a folder");
    let first = arranged(TIDE, State::Stands, at("2026-12-14T15:00:00Z"));
    let later = arranged(TIDE, State::Ended, at("2026-12-14T15:00:02Z"));
    let between = arranged(TIDE, State::Stands, at("2026-12-14T15:00:01Z"));
    let oars = arranged(OARS, State::Stands, at("2026-12-14T15:00:00Z"));
    let kept = holding(dir.path(), &[first, oars.clone(), later.clone(), between]);
    assert_eq!(all(&kept), [oars, later], "the later made stands");
    let said = line("by the key of another it lists");
    assert!(
        said.contains("holds 2 entries") && said.ends_with("the list's 1, 4"),
        "the log doesn't count the two and name their places: {said}"
    );
}

// The write that follows a start drops what the start left out. The
// file as it stood is kept beside it first, once, so what an entry
// said can still be read after; a start that left nothing out keeps
// no copy.
#[test]
fn the_first_write_after_a_start_that_left_entries_out_keeps_the_file_as_it_stood_aside() {
    let now = at("2026-12-14T15:00:00Z");
    let clean = tempfile::tempdir().expect("a folder");
    let kept = holding(clean.path(), &[arranged(TIDE, State::Stands, now)]);
    let made = kept.arranged_here(arranged(OARS, State::Stands, now), now);
    assert!(
        made.is_ok(),
        "one is made beside a file read whole: {made:?}"
    );
    assert_eq!(
        asides(clean.path()),
        Vec::<PathBuf>::new(),
        "a start that left nothing out kept a copy aside"
    );
    let dir = tempfile::tempdir().expect("a folder");
    let whole = serde_json::to_string(&arranged(TIDE, State::Stands, now)).expect("it writes");
    let text = format!("[{{\"repository\":\"harbour/keel\"}},{whole}]");
    fs::write(dir.path().join("arrangements.json"), &text).expect("a file");
    let kept = arrangements(dir.path());
    assert_eq!(
        asides(dir.path()),
        Vec::<PathBuf>::new(),
        "a copy is kept aside before anything is written"
    );
    let made = kept.arranged_here(arranged(OARS, State::Stands, now), now);
    assert!(made.is_ok(), "one is made after such a start: {made:?}");
    let aside = asides(dir.path());
    assert_eq!(aside.len(), 1, "the copies kept aside: {aside:?}");
    let copied = aside.first().map(fs::read_to_string);
    assert_eq!(
        copied.and_then(Result::ok),
        Some(text),
        "the copy isn't the file as the start read it"
    );
    let said = line("before it is written");
    let name = aside.first().map(|aside| aside.display().to_string());
    assert!(
        name.is_some_and(|name| said.contains(&name)),
        "the log doesn't say where the copy is: {said}"
    );
    let again = kept.arranged_here(arranged("harbour/sail", State::Stands, now), now);
    assert!(again.is_ok(), "a second is made: {again:?}");
    drop(kept);
    let next = arrangements(dir.path()).arranged_here(arranged(TIDE, State::Ended, now), now);
    assert!(next.is_ok(), "one is made after the next start: {next:?}");
    assert_eq!(
        asides(dir.path()),
        aside,
        "a later write, or a start that left nothing out, kept another copy"
    );
}

// A write that would drop entries with no copy of them kept is not
// made: the arrangement is refused saying so, and the file stands.
#[test]
fn where_no_copy_can_be_kept_aside_the_arrangement_is_refused_and_the_file_stands() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:00Z");
    let file = dir.path().join("arrangements.json");
    fs::write(&file, "[7]").expect("a file");
    let kept = arrangements(dir.path());
    // A folder where the file stood: it opens, and reads as no file.
    fs::remove_file(&file).expect("the file goes");
    fs::create_dir(&file).expect("a folder in its place");
    let refused = kept.arranged_here(arranged(TIDE, State::Stands, now), now);
    let why = refused.expect_err("one whose file couldn't be copied aside was kept");
    assert!(
        why.starts_with("this node's file of arrangements couldn't be copied aside first ("),
        "the refusal doesn't say the copy failed: {why}"
    );
    assert!(
        why.ends_with("), so what it held stands; ask again once it can be"),
        "the refusal doesn't say what stands: {why}"
    );
    assert!(all(&kept).is_empty(), "the node holds the one refused");
    let left: Vec<_> = fs::read_dir(dir.path())
        .expect("the folder lists")
        .collect();
    assert_eq!(left.len(), 1, "something was left beside it: {left:?}");
    drop(line("can't be copied aside before a write drops them"));
}

// A node started on a file that lists more than it keeps never came
// back to its most: each one made let one ended go, so the count
// stood where the file put it, and nothing said the file was over.
#[test]
fn a_node_started_on_more_than_1024_says_so_and_comes_back_to_1024_as_ended_ones_go() {
    let dir = tempfile::tempdir().expect("a folder");
    let first = at("2026-12-01T00:00:00Z");
    let now = at("2026-12-14T15:00:00Z");
    let said: Vec<Arrangement> = (0..MOST + 6)
        .map(|nth| {
            let state = if nth < 10 {
                State::Ended
            } else {
                State::Stands
            };
            let seconds = i64::try_from(nth).expect("a small count");
            let made = first + SignedDuration::from_secs(seconds);
            arranged(&format!("harbour/{nth}"), state, made)
        })
        .collect();
    let kept = holding(dir.path(), &said);
    let over = line("more than the 1024 this node keeps");
    assert!(
        over.contains("lists 1030 arrangements"),
        "the log doesn't say how many the file lists: {over}"
    );
    let made = kept.arranged_here(arranged(TIDE, State::Stands, now), now);
    assert!(
        made.is_ok(),
        "one is made while ended ones can go: {made:?}"
    );
    let held = all(&kept);
    assert_eq!(held.len(), MOST, "what is kept once one is made");
    let mut ended: Vec<&str> = held
        .iter()
        .filter(|one| one.state == State::Ended)
        .map(|one| one.repository.as_str())
        .collect();
    ended.sort_unstable();
    assert_eq!(
        ended,
        ["harbour/7", "harbour/8", "harbour/9"],
        "the ended ones that stayed aren't those ended last"
    );
    drop(kept);
    assert_eq!(all(&arrangements(dir.path())).len(), MOST, "the next start");
    drop(line("more than the 1024 this node keeps"));
}

// What stands to post is what posts in the person's name, and a file
// can be given an arrangement by no press. A start says how many
// stand to post and for which authors, so one that came so shows in
// the log, and says nothing of it where none does.
#[test]
fn a_start_says_how_many_arrangements_stand_to_post_and_for_which_authors() {
    let dir = tempfile::tempdir().expect("a folder");
    let made = at("2026-12-14T15:00:00Z");
    let mut heron = arranged(TIDE, State::Stands, made);
    heron.author = "Heron".to_owned();
    let mut shown = arranged("harbour/sail", State::Stands, made);
    shown.mode = Mode::Show;
    let said = [
        arranged(TIDE, State::Stands, made),
        arranged(OARS, State::Stands, made),
        arranged("harbour/keel", State::Ended, made),
        shown.clone(),
        heron,
    ];
    drop(holding(dir.path(), &said));
    let posts = line("arrangements that stand to post");
    assert!(
        posts.ends_with(
            "holds 3 arrangements that stand to post, for heron at harbour.example, wren at \
             harbour.example"
        ),
        "the log doesn't count the three and name their two authors: {posts}"
    );
    let none = tempfile::tempdir().expect("a folder");
    drop(holding(none.path(), &[shown]));
    drop(line("arrangements that stand to post"));
}
