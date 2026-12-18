//! The cases that hold the arrangements a node keeps to what `../kept.rs` says of them.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use serde_json::json;

use super::*;
use crate::record::arrangement::Mode;

mod brought;
mod declared;
mod started;

const TIDE: &str = "harbour/tide";
const OARS: &str = "harbour/oars";

fn at(said: &str) -> Timestamp {
    said.parse().expect("an instant")
}

/// The person's arrangement with wren for `repository`, in `state`,
/// made at `at`.
fn arranged(repository: &str, state: State, at: Timestamp) -> Arrangement {
    Arrangement {
        person: "person".to_owned(),
        host: "harbour.example".to_owned(),
        author: "wren".to_owned(),
        repository: repository.to_owned(),
        paths: Vec::new(),
        mode: Mode::Post,
        state,
        by: "press".to_owned(),
        surface: "launcher".to_owned(),
        at,
        from: None,
    }
}

fn arrangements(dir: &Path) -> Arrangements {
    Arrangements::at(dir.join("arrangements.json"))
}

/// The arrangements a node keeps as it starts where `dir`'s file
/// lists `said`: how one made at an instant of a case's choosing is
/// kept.
fn holding(dir: &Path, said: &[Arrangement]) -> Arrangements {
    let bytes = serde_json::to_vec(said).expect("it writes");
    fs::write(dir.join("arrangements.json"), bytes).expect("a file");
    arrangements(dir)
}

/// What `dir`'s file lists, as it is on the disk.
fn listed(dir: &Path) -> Vec<Value> {
    let bytes = fs::read(dir.join("arrangements.json")).expect("the file reads");
    serde_json::from_slice(&bytes).expect("it is a list")
}

/// Each arrangement `kept` lists, as a reader of its records finds
/// it: the interface's own three fields taken off.
fn all(kept: &Arrangements) -> Vec<Arrangement> {
    kept.records()
        .into_values()
        .filter_map(|record| {
            let mut fields = record.value();
            let said = fields.as_object_mut()?;
            said.retain(|name, _| !["key", "kind", "heard"].contains(&name.as_str()));
            serde_json::from_value::<Arrangement>(fields).ok()
        })
        .collect()
}

/// What `kept` lists for wren's `repository`, whatever its case.
fn of(kept: &Arrangements, repository: &str) -> Option<Arrangement> {
    all(kept)
        .into_iter()
        .find(|one| one.repository.eq_ignore_ascii_case(repository))
}

/// A folder moded so for as long as this is held, and the
/// account's own again once it drops, whatever a case does between.
struct Moded<'a>(&'a Path);

impl<'a> Moded<'a> {
    fn shut(folder: &'a Path, mode: u32) -> Self {
        fs::set_permissions(folder, fs::Permissions::from_mode(mode)).expect("moded");
        Self(folder)
    }
}

impl Drop for Moded<'_> {
    fn drop(&mut self) {
        let _ = fs::set_permissions(self.0, fs::Permissions::from_mode(0o700));
    }
}

#[test]
fn an_arrangement_is_kept_across_a_restart_by_its_author_and_repository() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:01Z");
    let kept = arrangements(dir.path());
    let made = kept.arranged_here(arranged(TIDE, State::Stands, now), now);
    let made = made.expect("it is kept");
    assert_eq!(
        of(&kept, TIDE),
        Some(made.clone()),
        "it isn't listed as made"
    );
    assert_eq!(of(&kept, OARS), None, "it covers one repository");
    drop(kept);
    assert_eq!(
        of(&arrangements(dir.path()), TIDE),
        Some(made),
        "a restart forgot what was arranged"
    );
}

#[test]
fn an_ending_made_here_is_kept_where_the_arrangement_it_ended_stood() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:01Z");
    let kept = arrangements(dir.path());
    let stood = kept.arranged_here(arranged(TIDE, State::Stands, now), now);
    let stood = stood.expect("it is kept");
    let ended = kept.arranged_here(arranged(TIDE, State::Ended, now), now);
    let ended = ended.expect("an ending is kept");
    assert!(
        ended.at > stood.at,
        "the ending is no later than what it ends"
    );
    assert_eq!(
        all(&kept),
        std::slice::from_ref(&ended),
        "one is kept, and it is ended"
    );
    let none_stood = kept.arranged_here(arranged(OARS, State::Ended, now), now);
    assert!(
        none_stood.is_ok(),
        "an ending where none stood is a record all the same: {none_stood:?}"
    );
    drop(kept);
    assert_eq!(
        of(&arrangements(dir.path()), TIDE),
        Some(ended),
        "a restart brought back what was ended"
    );
}

#[test]
fn an_arrangement_made_here_is_stamped_by_this_node_and_is_later_than_the_one_held() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:00Z");
    let ahead = at("2026-12-14T16:00:00Z");
    let kept = holding(dir.path(), &[arranged(TIDE, State::Stands, ahead)]);
    let said = arranged(TIDE, State::Ended, at("2020-01-01T00:00:00Z"));
    let ended = kept.arranged_here(said, now).expect("it is kept");
    assert_eq!(
        ended.at,
        at("2026-12-14T16:00:00.001Z"),
        "it is stamped the instant past the one held, which a clock ahead wrote"
    );
    let plain = kept.arranged_here(arranged(OARS, State::Stands, ahead), now);
    assert_eq!(
        plain.map(|one| one.at),
        Ok(now),
        "one that follows none is stamped by this node's clock, whatever it says"
    );
    let later = at("2026-12-14T15:30:00Z");
    let after = kept.arranged_here(arranged(OARS, State::Ended, ahead), later);
    assert_eq!(
        after.map(|one| one.at),
        Ok(later),
        "one that follows an older one isn't stamped by this node's clock"
    );
}

#[test]
fn an_arrangement_that_has_stood_for_years_stands_yet() {
    let dir = tempfile::tempdir().expect("a folder");
    let long_ago = at("2020-01-01T00:00:00Z");
    let old = arranged(TIDE, State::Stands, long_ago);
    let kept = holding(dir.path(), std::slice::from_ref(&old));
    assert_eq!(of(&kept, TIDE), Some(old.clone()), "one that stands lapsed");
    let now = at("2026-12-14T15:00:00Z");
    let other = kept.arranged_here(arranged(OARS, State::Stands, now), now);
    other.expect("another is kept");
    assert_eq!(
        of(&arrangements(dir.path()), TIDE),
        Some(old),
        "a write let one that stands go for its age"
    );
}

#[test]
fn names_that_differ_by_case_alone_are_one_arrangement_kept_as_last_said() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:01Z");
    let kept = arrangements(dir.path());
    let first = kept.arranged_here(arranged("Harbour/Tide", State::Stands, now), now);
    first.expect("it is kept");
    let mut small = arranged(TIDE, State::Ended, now);
    small.author = "WREN".to_owned();
    let last = kept.arranged_here(small, now).expect("it is kept");
    assert_eq!(all(&kept), [last], "two are kept where the names are one");
    assert_eq!(
        listed(dir.path()).len(),
        1,
        "the file lists one by each case"
    );
}

/// The node keeping 1024, `others` among them, each of the rest
/// standing and made a second after the one before, from `first`.
fn full(dir: &Path, first: Timestamp, others: &[Arrangement]) -> Arrangements {
    let standing = (0..MOST - others.len()).map(|nth| {
        let nth = i64::try_from(nth).expect("a small count");
        let made = first + SignedDuration::from_secs(nth);
        arranged(&format!("harbour/{nth}"), State::Stands, made)
    });
    let said: Vec<Arrangement> = standing.chain(others.iter().cloned()).collect();
    holding(dir, &said)
}

#[test]
fn past_1024_the_arrangement_ended_longest_ago_goes() {
    let dir = tempfile::tempdir().expect("a folder");
    let first = at("2026-12-01T00:00:00Z");
    let now = at("2026-12-14T15:00:00Z");
    let long_ended = arranged(
        "harbour/long-ended",
        State::Ended,
        at("2026-12-05T00:00:00Z"),
    );
    let late_ended = arranged(
        "harbour/late-ended",
        State::Ended,
        at("2026-12-06T00:00:00Z"),
    );
    let kept = full(dir.path(), first, &[long_ended, late_ended.clone()]);
    let new = kept.arranged_here(arranged(TIDE, State::Stands, now), now);
    let new = new.expect("one that is ended gives it its place");
    assert_eq!(all(&kept).len(), MOST, "it keeps other than the most");
    assert_eq!(of(&kept, TIDE), Some(new), "the new one isn't kept");
    assert_eq!(
        of(&kept, "harbour/long-ended"),
        None,
        "the one ended longest ago is kept"
    );
    assert_eq!(
        of(&kept, "harbour/late-ended"),
        Some(late_ended),
        "one ended later went first"
    );
    assert_eq!(
        of(&kept, "harbour/0").map(|one| one.state),
        Some(State::Stands),
        "one that stands, the oldest kept, went for its age"
    );
    assert_eq!(listed(dir.path()).len(), MOST, "the file lists otherwise");
}

#[test]
fn an_arrangement_made_while_1024_stand_and_none_is_ended_is_refused_and_nothing_changes() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:00Z");
    let kept = full(dir.path(), at("2026-12-01T00:00:00Z"), &[]);
    let before = fs::read(dir.path().join("arrangements.json")).expect("the file reads");
    let told = kept.told();
    for state in [State::Stands, State::Ended] {
        let refused = kept.arranged_here(arranged(TIDE, state, now), now);
        assert_eq!(
            refused,
            Err(
                "1024 are kept and none of them is ended; end one this node keeps, then \
                 ask again"
                    .to_owned()
            ),
            "of one made {state:?}"
        );
    }
    assert_eq!(of(&kept, TIDE), None, "one refused is kept");
    assert_eq!(
        all(&kept).len(),
        MOST,
        "one that stood went for one refused"
    );
    assert!(
        !told.has_changed().expect("the watch lives"),
        "a watch was told of an arrangement refused"
    );
    let after = fs::read(dir.path().join("arrangements.json")).expect("the file reads");
    assert_eq!(after, before, "an arrangement refused wrote the file");
    let ending = kept.arranged_here(arranged("harbour/0", State::Ended, now), now);
    ending.expect("one of those kept is ended in its own place");
    let new = kept.arranged_here(arranged(TIDE, State::Stands, now), now);
    assert!(new.is_ok(), "one ended gave up no place: {new:?}");
}

#[test]
fn an_arrangement_the_file_cant_take_is_refused_and_the_one_held_stands() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:01Z");
    let kept = arrangements(dir.path());
    let stood = kept.arranged_here(arranged(TIDE, State::Stands, now), now);
    let stood = stood.expect("it is kept");
    // A folder where the file is first written beside itself.
    fs::create_dir(dir.path().join("arrangements.json.new")).expect("a folder in its way");
    let told = kept.told();
    let refused = kept.arranged_here(arranged(TIDE, State::Ended, now), now);
    let why = refused.expect_err("an ending the file didn't take was answered as kept");
    assert!(
        why.starts_with("this node's file of arrangements couldn't be written ("),
        "the refusal doesn't name the file: {why}"
    );
    assert!(
        why.ends_with("), so what it held stands; ask again once it can be"),
        "the refusal doesn't say what stands: {why}"
    );
    assert_eq!(
        of(&kept, TIDE),
        Some(stood.clone()),
        "the node holds the ending"
    );
    assert!(
        !told.has_changed().expect("the watch lives"),
        "a refused arrangement told the watch"
    );
    let logged = crate::lines::said_holding("an arrangement is refused");
    assert_eq!(logged.len(), 1, "the log doesn't say it once: {logged:?}");
    drop(kept);
    fs::remove_dir(dir.path().join("arrangements.json.new")).expect("the folder goes");
    assert_eq!(
        of(&arrangements(dir.path()), TIDE),
        Some(stood),
        "the next start reads the ending refused"
    );
}

// A folder searched and written in but not read can't be opened, as
// a flush of it would open it. The file in it is written, renamed
// and flushed under its own name, which opens no folder: a folder
// flushed would empty each file another writer renamed into it
// unflushed, where the machine stops before its disk settles.
#[test]
fn an_arrangement_is_kept_in_a_folder_that_cant_be_read_and_the_log_says_nothing_of_a_flush() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:01Z");
    let kept = arrangements(dir.path());
    let shut = Moded::shut(dir.path(), 0o300);
    if fs::read_dir(dir.path()).is_ok() {
        eprintln!(
            "an_arrangement_is_kept_in_a_folder_that_cant_be_read_and_the_log_says_nothing_of_\
             a_flush judged nothing: the folder's mode shuts nothing to this account"
        );
        return;
    }
    let asked = kept.arranged_here(arranged(TIDE, State::Stands, now), now);
    drop(shut);
    let made = asked.expect("one its file took was refused in a folder that can't be read");
    let logged = crate::lines::said_holding("can't be flushed to the disk");
    assert!(
        logged.is_empty(),
        "the folder was opened to be flushed, or the file wasn't flushed: {logged:?}"
    );
    drop(kept);
    assert_eq!(
        of(&arrangements(dir.path()), TIDE),
        Some(made),
        "the next start doesn't read the one answered as kept"
    );
}

// A name left beside the file links to one this account may write
// and not read: the list is written through it and the link renamed
// into place, so the file can't be opened under its name to be
// flushed there, though it holds what was asked.
#[test]
fn an_arrangement_whose_file_cant_be_flushed_under_its_name_is_kept_and_the_log_says_so() {
    if rustix::process::geteuid().is_root() {
        eprintln!(
            "an_arrangement_whose_file_cant_be_flushed_under_its_name_is_kept_and_the_log_says_so \
             judged nothing: this account is uid 0, which a file's mode shuts nothing to"
        );
        return;
    }
    let dir = tempfile::tempdir().expect("a folder");
    let apart = tempfile::tempdir().expect("a folder apart");
    let now = at("2026-12-14T15:00:01Z");
    let kept = arrangements(dir.path());
    let unread = apart.path().join("unread");
    fs::write(&unread, b"").expect("a file apart");
    fs::set_permissions(&unread, fs::Permissions::from_mode(0o200)).expect("moded");
    std::os::unix::fs::symlink(&unread, dir.path().join("arrangements.json.new"))
        .expect("a link beside the file");
    let asked = kept.arranged_here(arranged(TIDE, State::Stands, now), now);
    fs::set_permissions(&unread, fs::Permissions::from_mode(0o600)).expect("its own again");
    let made = asked.expect("one its file took was refused for the file's flush");
    let logged = crate::lines::said_holding("can't be flushed to the disk");
    assert_eq!(
        logged.len(),
        1,
        "the log doesn't say the flush once: {logged:?}"
    );
    let line = logged.first().map_or("", String::as_str);
    assert!(
        line.contains("arrangements.json can't be flushed to the disk under its name ("),
        "the log doesn't name the file: {logged:?}"
    );
    assert!(
        line.ends_with(
            "; the arrangement is kept, and a power loss before the disk settles may bring \
             back what stood there",
        ),
        "the log doesn't say what a power loss may do: {logged:?}"
    );
    drop(kept);
    assert_eq!(
        of(&arrangements(dir.path()), TIDE),
        Some(made),
        "the next start doesn't read the one answered as kept"
    );
}

#[test]
fn a_file_of_arrangements_that_is_no_list_is_kept_aside_before_anything_writes() {
    let dir = tempfile::tempdir().expect("a folder");
    let file = dir.path().join("arrangements.json");
    fs::write(&file, "{\"not\": \"a list\"").expect("a file");
    let kept = arrangements(dir.path());
    assert!(all(&kept).is_empty(), "one is read from no list");
    let aside: Vec<_> = fs::read_dir(dir.path())
        .expect("the folder reads")
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("arrangements.json.bad."))
        .collect();
    assert_eq!(aside.len(), 1, "what it held isn't kept aside: {aside:?}");
    let logged = crate::lines::said_holding("no arrangement is held from it");
    assert_eq!(logged.len(), 1, "the log doesn't say so once: {logged:?}");
    let now = at("2026-12-14T15:00:01Z");
    let made = kept.arranged_here(arranged(TIDE, State::Stands, now), now);
    assert!(made.is_ok(), "nothing is kept after it: {made:?}");
}

#[test]
fn an_entry_that_reads_as_no_arrangement_is_left_out_and_the_rest_kept() {
    let dir = tempfile::tempdir().expect("a folder");
    let good = arranged(TIDE, State::Stands, at("2026-12-14T15:00:00Z"));
    let whole = serde_json::to_string(&good).expect("it writes");
    // Each names another repository to a reader that lets it through: one
    // that takes a field unknown, one that keeps either of a field said twice.
    let oars = arranged(OARS, State::Stands, at("2026-12-14T15:00:00Z"));
    let more = serde_json::to_string(&oars).expect("it writes");
    let more = more.replacen('{', "{\"posts\":true,", 1);
    let keel = arranged("harbour/keel", State::Stands, at("2026-12-14T15:00:00Z"));
    let keel = serde_json::to_string(&keel).expect("it writes");
    let open = keel.strip_suffix('}').expect("an object");
    let twice = format!("{open},\"repository\":\"harbour/sail\"}}");
    let text = format!("[7,{more},{twice},{whole}]");
    fs::write(dir.path().join("arrangements.json"), text).expect("a file");
    let kept = arrangements(dir.path());
    assert_eq!(all(&kept), [good], "what reads isn't all that is kept");
    let logged = crate::lines::said_holding("read as no arrangement");
    assert_eq!(logged.len(), 1, "the log doesn't say so once: {logged:?}");
    assert!(
        logged
            .first()
            .is_some_and(|line| line.contains("holds 3 entries")),
        "the log doesn't count the three left out: {logged:?}"
    );
}

#[test]
fn an_arrangements_file_that_cant_be_opened_is_left_where_it_is_and_nothing_is_kept() {
    let dir = tempfile::tempdir().expect("a folder");
    // A folder where the file belongs: the read fails, and not as a file missing.
    fs::create_dir(dir.path().join("arrangements.json")).expect("a folder in its place");
    let now = at("2026-12-14T15:00:00Z");
    let kept = arrangements(dir.path());
    let refused = kept
        .arranged_here(arranged(TIDE, State::Stands, now), now)
        .expect_err("one made beside a file that can't be read was answered as kept");
    assert!(
        refused.contains("couldn't read its file of arrangements when it started"),
        "the refusal doesn't say the file wasn't read: {refused}"
    );
    let logged = crate::lines::said_holding("no arrangement is held from it");
    assert_eq!(logged.len(), 1, "the log doesn't say so once: {logged:?}");
    let line = logged.first().map_or("", String::as_str);
    let file = dir.path().join("arrangements.json");
    assert!(
        line.starts_with(&format!("{} can't be read (", file.display())),
        "the log doesn't name the file and why it wasn't read: {line}"
    );
    assert!(
        line.ends_with("no arrangement is kept until it is put right and the node starts again"),
        "the log doesn't say what follows: {line}"
    );
    assert!(
        all(&kept).is_empty(),
        "the node holds an arrangement no start of it would read"
    );
    assert!(
        dir.path().join("arrangements.json").is_dir(),
        "what stood there was moved"
    );
    let beside: Vec<_> = fs::read_dir(dir.path())
        .expect("the folder lists")
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    assert_eq!(
        beside,
        ["arrangements.json"],
        "something was written beside what stood there"
    );
    let inside = fs::read_dir(&file).expect("what stood there lists").count();
    assert_eq!(inside, 0, "something was written into what stood there");
}

#[test]
fn of_two_entries_a_file_holds_by_one_key_the_one_that_replaces_stands() {
    for (first, second) in [(State::Stands, State::Ended), (State::Ended, State::Stands)] {
        let earlier = arranged(TIDE, first, at("2026-12-14T15:00:00Z"));
        let later = arranged(TIDE, second, at("2026-12-14T15:00:01Z"));
        for listed in [[&earlier, &later], [&later, &earlier]] {
            let dir = tempfile::tempdir().expect("a folder");
            let bytes = serde_json::to_vec(&listed).expect("it writes");
            fs::write(dir.path().join("arrangements.json"), bytes).expect("a file");
            assert_eq!(
                all(&arrangements(dir.path())),
                std::slice::from_ref(&later),
                "the later made isn't the one kept, wherever the file lists it and \
                 whichever of the two is ended"
            );
        }
    }
}

#[test]
fn an_entry_a_later_one_replaces_is_not_counted_as_one_that_doesnt_read() {
    let dir = tempfile::tempdir().expect("a folder");
    let earlier = arranged(TIDE, State::Stands, at("2026-12-14T15:00:00Z"));
    let later = arranged(TIDE, State::Ended, at("2026-12-14T15:00:01Z"));
    let kept = holding(dir.path(), &[earlier, later.clone()]);
    assert_eq!(all(&kept), [later], "the later isn't the one kept");
    let logged = crate::lines::said_holding("read as no arrangement");
    assert!(
        logged.is_empty(),
        "two that read were said as unread: {logged:?}"
    );
}

#[test]
fn the_log_counts_the_entry_that_doesnt_read_and_not_the_one_replaced_beside_it() {
    let dir = tempfile::tempdir().expect("a folder");
    let earlier = arranged(TIDE, State::Stands, at("2026-12-14T15:00:00Z"));
    let later = arranged(TIDE, State::Ended, at("2026-12-14T15:00:01Z"));
    let first = serde_json::to_string(&earlier).expect("it writes");
    let second = serde_json::to_string(&later).expect("it writes");
    let text = format!("[{first},7,{second}]");
    fs::write(dir.path().join("arrangements.json"), text).expect("a file");
    let kept = arrangements(dir.path());
    assert_eq!(all(&kept), [later], "the later isn't the one kept");
    let logged = crate::lines::said_holding("read as no arrangement");
    assert_eq!(logged.len(), 1, "the log doesn't say so once: {logged:?}");
    let line = logged.first().map_or("", String::as_str);
    assert!(
        line.contains("holds 1 entries"),
        "the log counts other than the one that doesn't read: {logged:?}"
    );
}

#[test]
fn where_a_file_lists_more_than_1024_one_of_them_is_ended_all_the_same() {
    let dir = tempfile::tempdir().expect("a folder");
    let first = at("2026-12-01T00:00:00Z");
    let now = at("2026-12-14T15:00:00Z");
    let said: Vec<Arrangement> = (0..=MOST)
        .map(|nth| arranged(&format!("harbour/{nth}"), State::Stands, first))
        .collect();
    let kept = holding(dir.path(), &said);
    let ended = kept.arranged_here(arranged("harbour/0", State::Ended, now), now);
    assert!(
        ended.is_ok(),
        "an ending of one kept is refused for the count: {ended:?}"
    );
    let new = kept.arranged_here(arranged(TIDE, State::Stands, now), now);
    assert!(new.is_ok(), "one ended gave up no place: {new:?}");
    assert_eq!(
        kept.arranged_here(arranged(OARS, State::Stands, now), now),
        Err(
            "1025 are kept and none of them is ended; end one this node keeps, then ask \
             again"
                .to_owned()
        ),
        "one more than the file listed is kept"
    );
}

// The most a node keeps past 1024 is how many it held as it started,
// never how many entries its file listed: two by one key are one
// held, so a file of 1025 with two such holds 1024, and the next is
// refused there.
#[test]
fn the_most_kept_follows_what_a_start_held_and_not_how_many_entries_its_file_listed() {
    let dir = tempfile::tempdir().expect("a folder");
    let first = at("2026-12-01T00:00:00Z");
    let now = at("2026-12-14T15:00:00Z");
    let mut said: Vec<Arrangement> = (0..MOST)
        .map(|nth| arranged(&format!("harbour/{nth}"), State::Stands, first))
        .collect();
    said.push(arranged("harbour/0", State::Stands, now));
    let kept = holding(dir.path(), &said);
    assert_eq!(
        all(&kept).len(),
        MOST,
        "what 1025 entries, two by one key, hold"
    );
    assert_eq!(
        kept.arranged_here(arranged(TIDE, State::Stands, now), now),
        Err(
            "1024 are kept and none of them is ended; end one this node keeps, then ask \
             again"
                .to_owned()
        ),
        "one more than the node held is kept, as many as its file listed"
    );
}

#[test]
fn a_watch_is_told_as_an_arrangement_is_kept() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:01Z");
    let kept = arrangements(dir.path());
    let told = kept.told();
    let made = kept.arranged_here(arranged(TIDE, State::Stands, now), now);
    made.expect("it is kept");
    assert!(
        told.has_changed().expect("the watch lives"),
        "no watch was told of an arrangement kept"
    );
}

#[test]
fn each_arrangement_kept_is_a_record_by_its_names_made_small_ended_ones_among_them() {
    let dir = tempfile::tempdir().expect("a folder");
    let made = at("2026-12-14T15:00:00Z");
    let stands = arranged("Harbour/Tide", State::Stands, made);
    let ended = arranged(OARS, State::Ended, made);
    let kept = holding(dir.path(), &[stands, ended]);
    let records = kept.records();
    let ids: Vec<&String> = records.keys().collect();
    let id = |repository: &str| {
        let key = json!(["person", "harbour.example", "wren", repository]);
        format!("arrangement:{key}")
    };
    assert_eq!(ids, [&id(OARS), &id(TIDE)], "each is listed by its key");
    let first = records.get(&id(TIDE)).expect("it is listed").value();
    assert_eq!(
        first["repository"],
        json!("Harbour/Tide"),
        "its names as said"
    );
    assert_eq!(
        first["heard"],
        json!(made.as_millisecond()),
        "heard when made"
    );
    let second = records.get(&id(OARS)).expect("it is listed").value();
    assert_eq!(second["state"], json!("ended"), "an ended one says so");
}

#[test]
fn each_realm_keeps_its_arrangements_in_a_file_of_its_own() {
    let dir = tempfile::tempdir().expect("a folder");
    let carries = dir.path().join("carries.jsonl");
    let now = at("2026-12-14T15:00:01Z");
    let work = Arrangements::beside(&carries, "work");
    let made = work.arranged_here(arranged(TIDE, State::Stands, now), now);
    made.expect("it is kept");
    assert!(
        dir.path().join("arrangements-work.json").exists(),
        "the realm's file isn't beside the carries"
    );
    let home = Arrangements::beside(&carries, "home");
    assert!(all(&home).is_empty(), "one realm's node reads another's");
}
