//! The cases that hold the biddings a node keeps to what `../kept.rs` says of them.

use std::fs;

use serde_json::json;

use super::*;
use crate::record::bidding::Mode;

const TIDE: &str = "https://harbour.example/tide/pull/12";
const OARS: &str = "https://harbour.example/oars/pull/7";

fn at(said: &str) -> Timestamp {
    said.parse().expect("an instant")
}

/// The person's bidding of `mode` on `change`, bid at `at`.
fn bid(change: &str, mode: Mode, at: Timestamp) -> Bidding {
    Bidding {
        change: change.to_owned(),
        person: "person".to_owned(),
        mode,
        by: "press".to_owned(),
        surface: "launcher".to_owned(),
        at,
    }
}

fn biddings(dir: &Path) -> Biddings {
    Biddings::at(dir.join("biddings.json"))
}

/// The biddings a node holds as it starts where `dir`'s file lists
/// `said`: how one bid at an instant of a case's choosing is held.
fn holding(dir: &Path, said: &[Bidding]) -> Biddings {
    let bytes = serde_json::to_vec(said).expect("it writes");
    fs::write(dir.join("biddings.json"), bytes).expect("a file");
    biddings(dir)
}

/// What `dir`'s file lists, as it is on the disk.
fn listed(dir: &Path) -> Vec<Value> {
    let bytes = fs::read(dir.join("biddings.json")).expect("the file reads");
    serde_json::from_slice(&bytes).expect("it is a list")
}

/// What `kept` says stands for `change` at `now`, as a reader of its
/// records finds it: by the change its fields say, the interface's
/// own three taken off.
fn of(kept: &Biddings, change: &str, now: Timestamp) -> Option<Bidding> {
    kept.records(now)
        .into_values()
        .filter_map(|record| {
            let mut fields = record.value();
            let said = fields.as_object_mut()?;
            said.retain(|name, _| !["key", "kind", "heard"].contains(&name.as_str()));
            serde_json::from_value::<Bidding>(fields).ok()
        })
        .find(|bid| bid.change == change)
}

#[test]
fn a_bidding_is_kept_across_a_restart_by_its_change() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:01Z");
    let kept = biddings(dir.path());
    assert_eq!(of(&kept, TIDE, now), None, "nothing is bid at first");
    let post = kept.bid_here(bid(TIDE, Mode::Post, now), now);
    let post = post.expect("it is kept");
    assert_eq!(of(&kept, TIDE, now), Some(post.clone()));
    assert_eq!(of(&kept, OARS, now), None, "he bid on another change");
    drop(kept);
    assert_eq!(
        of(&biddings(dir.path()), TIDE, now),
        Some(post),
        "a restart forgot what he bid"
    );
}

#[test]
fn a_decline_bid_here_stands_where_the_bidding_it_took_back_stood() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:01:00Z");
    let post = bid(TIDE, Mode::Post, at("2026-12-14T15:00:00Z"));
    let kept = holding(dir.path(), &[post]);
    let decline = kept.bid_here(bid(TIDE, Mode::Decline, now), now);
    let decline = decline.expect("it is kept");
    assert_eq!(listed(dir.path()).len(), 1, "one stands for a change");
    drop(kept);
    assert_eq!(
        of(&biddings(dir.path()), TIDE, now),
        Some(decline),
        "a decline didn't take the place of the bidding it took back, across a restart"
    );
}

#[test]
fn one_bid_here_is_stamped_by_this_node_and_is_later_than_the_one_held() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:00Z");
    let kept = biddings(dir.path());
    let said = bid(OARS, Mode::Post, at("2031-01-01T00:00:00Z"));
    let post = kept.bid_here(said, now).expect("it is kept");
    assert_eq!(post.at, now, "the node's clock stamps it, not its asker");
    drop(kept);
    // One written by a clock four minutes ahead of this node's.
    let ahead = bid(TIDE, Mode::Show, at("2026-12-14T15:04:00Z"));
    let kept = holding(dir.path(), &[ahead]);
    let decline = kept
        .bid_here(bid(TIDE, Mode::Decline, now), now)
        .expect("it is kept");
    assert_eq!(
        decline.at,
        at("2026-12-14T15:04:00.001Z"),
        "he bid here after the node held one from a clock ahead, so his is the later"
    );
    assert_eq!(of(&kept, TIDE, now), Some(decline.clone()));
    assert_eq!(
        of(&biddings(dir.path()), TIDE, now),
        Some(decline),
        "a restart forgot what he bid here"
    );
}

#[test]
fn a_bidding_stands_30_days_from_when_it_was_bid_and_is_none_after() {
    let dir = tempfile::tempdir().expect("a folder");
    let bidden = at("2026-12-14T15:00:00Z");
    let post = bid(TIDE, Mode::Post, bidden);
    let kept = holding(dir.path(), std::slice::from_ref(&post));
    let last = bidden + STANDS - SignedDuration::from_millis(1);
    assert_eq!(of(&kept, TIDE, last), Some(post), "a millisecond short");
    let lapsed = bidden + STANDS;
    assert!(
        kept.records(lapsed).is_empty(),
        "it still stands 30 days on"
    );
    let show = kept.bid_here(bid(OARS, Mode::Show, lapsed), lapsed);
    assert!(show.is_ok(), "one bid as another lapsed is kept");
    let changes: Vec<Value> = listed(dir.path())
        .iter()
        .map(|one| one["change"].clone())
        .collect();
    assert_eq!(changes, vec![json!(OARS)], "the file keeps one that lapsed");
}

/// A full file under `dir`: 4096 changes, the first bid at `first`
/// and each after it a second later, and how each is named.
fn full(dir: &Path, first: Timestamp) -> (Biddings, impl Fn(i64) -> String) {
    let change = |n: i64| format!("https://harbour.example/tide/pull/{n}");
    let full: Vec<Bidding> = (0..4096)
        .map(|n| bid(&change(n), Mode::Post, first + SignedDuration::from_secs(n)))
        .collect();
    (holding(dir, &full), change)
}

#[test]
fn past_4096_the_one_bid_longest_ago_goes() {
    let dir = tempfile::tempdir().expect("a folder");
    let first = at("2026-12-14T15:00:00Z");
    let (kept, change) = full(dir.path(), first);
    let now = first + SignedDuration::from_hours(2);
    assert_eq!(kept.records(now).len(), 4096, "a full file is held whole");
    let show = kept.bid_here(bid(OARS, Mode::Show, now), now);
    assert!(show.is_ok(), "one bid later than each kept");
    assert_eq!(
        of(&kept, &change(0), now),
        None,
        "the one bid longest ago stays"
    );
    assert!(of(&kept, &change(1), now).is_some(), "more than one went");
    assert_eq!(
        listed(dir.path()).len(),
        4096,
        "the file holds more than 4096"
    );
}

#[test]
fn one_bid_here_while_4096_stand_each_bid_later_is_not_kept() {
    let dir = tempfile::tempdir().expect("a folder");
    let first = at("2026-12-14T15:00:00Z");
    let (kept, change) = full(dir.path(), first);
    // A node whose clock reads behind each one its file holds.
    let now = first - SignedDuration::from_secs(1);
    assert_eq!(
        kept.bid_here(bid(OARS, Mode::Post, now), now),
        Err("4096 stand, each bid later than this one".to_owned()),
        "one older than each kept"
    );
    assert_eq!(of(&kept, OARS, now), None);
    assert!(
        of(&kept, &change(0), now).is_some(),
        "it cost the oldest its place"
    );
}

#[test]
fn a_bid_refused_while_4096_stand_tells_no_watch() {
    let dir = tempfile::tempdir().expect("a folder");
    let first = at("2026-12-14T15:00:00Z");
    let (kept, _) = full(dir.path(), first);
    let told = kept.told();
    let now = first - SignedDuration::from_secs(1);
    let refused = kept.bid_here(bid(OARS, Mode::Post, now), now);
    assert!(refused.is_err(), "one older than each kept");
    assert!(
        !told.has_changed().expect("it stands"),
        "a watch was told of a bid that changed nothing"
    );
}

#[test]
fn a_bid_the_file_cant_take_is_refused_and_the_bidding_held_stands() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:01:00Z");
    let post = bid(TIDE, Mode::Post, at("2026-12-14T15:00:00Z"));
    let kept = holding(dir.path(), std::slice::from_ref(&post));
    let told = kept.told();
    // A folder where the file is first written beside itself: the write fails.
    fs::create_dir(dir.path().join("biddings.json.new")).expect("a folder in its way");
    let refused = kept
        .bid_here(bid(TIDE, Mode::Decline, now), now)
        .expect_err("a decline the file didn't take was answered as kept");
    assert!(
        refused.contains("couldn't be written") && refused.contains("what it held stands"),
        "the refusal doesn't say the file and what stands: {refused}"
    );
    assert_eq!(
        of(&kept, TIDE, now),
        Some(post.clone()),
        "the node holds a decline its next start won't read"
    );
    assert!(
        !told.has_changed().expect("it stands"),
        "a watch was told of a bid refused"
    );
    drop(kept);
    assert_eq!(
        of(&biddings(dir.path()), TIDE, now),
        Some(post),
        "the next start reads another bidding than the node held"
    );
}

#[test]
fn a_bid_that_cant_take_the_files_place_leaves_nothing_beside_it() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:01:00Z");
    let post = bid(TIDE, Mode::Post, at("2026-12-14T15:00:00Z"));
    let kept = holding(dir.path(), std::slice::from_ref(&post));
    let file = dir.path().join("biddings.json");
    // A folder where the file stood: what is written beside it can't take its place.
    fs::remove_file(&file).expect("the file goes");
    fs::create_dir(&file).expect("a folder in its place");
    let refused = kept
        .bid_here(bid(TIDE, Mode::Decline, now), now)
        .expect_err("a decline that never took the file's place was answered as kept");
    assert!(
        refused.contains("couldn't be written"),
        "the refusal doesn't say the file: {refused}"
    );
    assert_eq!(
        of(&kept, TIDE, now),
        Some(post),
        "the node holds a decline its next start won't read"
    );
    assert!(
        !dir.path().join("biddings.json.new").exists(),
        "a write that failed left its file beside the one it couldn't replace"
    );
    fs::remove_dir(&file).expect("the folder goes");
    let decline = kept
        .bid_here(bid(TIDE, Mode::Decline, now), now)
        .expect("asked again once the file can be written, the bid is refused");
    drop(kept);
    assert_eq!(
        of(&biddings(dir.path()), TIDE, now),
        Some(decline),
        "the next start doesn't read the bid asked again"
    );
}

// A folder searched and written in but not read can't be opened to
// be flushed, though the file in it is still written and renamed.
#[test]
fn a_bid_whose_folder_cant_be_flushed_is_kept_and_the_log_says_so() {
    use std::os::unix::fs::PermissionsExt;
    if rustix::process::geteuid().is_root() {
        eprintln!(
            "a_bid_whose_folder_cant_be_flushed_is_kept_and_the_log_says_so judged \
             nothing: this account is uid 0, which a folder's mode shuts nothing to"
        );
        return;
    }
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:01:00Z");
    let post = bid(TIDE, Mode::Post, at("2026-12-14T15:00:00Z"));
    let kept = holding(dir.path(), std::slice::from_ref(&post));
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o300)).expect("moded");
    let asked = kept.bid_here(bid(TIDE, Mode::Decline, now), now);
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).expect("its own again");
    let decline = asked.expect("a bid its file took was refused for the folder's flush");
    let logged = crate::lines::said_holding("folder can't be flushed to the disk");
    assert_eq!(
        logged.len(),
        1,
        "the log doesn't say the folder once: {logged:?}"
    );
    assert!(
        logged
            .first()
            .is_some_and(|line| line.contains("biddings.json's folder")),
        "the log doesn't name the file whose folder it is: {logged:?}"
    );
    assert!(
        logged.first().is_some_and(|line| line.ends_with(
            "; the bid is kept, and a power loss before the disk settles may bring back \
             what stood there"
        )),
        "the log doesn't say the bid is kept and what a power loss may do: {logged:?}"
    );
    assert_eq!(
        of(&kept, TIDE, now).as_ref(),
        Some(&decline),
        "the node holds other than the bid it answered as kept"
    );
    drop(kept);
    assert_eq!(
        of(&biddings(dir.path()), TIDE, now).as_ref(),
        Some(&decline),
        "the next start doesn't read the bid answered as kept"
    );
}

#[test]
fn a_file_that_is_no_list_is_kept_aside_before_anything_writes() {
    let dir = tempfile::tempdir().expect("a folder");
    let file = dir.path().join("biddings.json");
    let torn = br#"[{"change":"https://harbour.example/tide/pu"#;
    fs::write(&file, torn).expect("a torn file");
    let now = at("2026-12-14T15:00:00Z");
    let kept = biddings(dir.path());
    let post = kept.bid_here(bid(TIDE, Mode::Post, now), now);
    assert!(post.is_ok(), "one bid over a torn file is kept");
    let aside: Vec<Vec<u8>> = fs::read_dir(dir.path())
        .expect("it reads")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| path.to_string_lossy().contains("biddings.json.bad."))
        .map(|path| fs::read(path).expect("it reads"))
        .collect();
    assert_eq!(
        aside,
        vec![torn.to_vec()],
        "what was lost can still be seen"
    );
    assert!(
        of(&biddings(dir.path()), TIDE, now).is_some(),
        "and the file holds what was bid since"
    );
}

#[test]
fn a_biddings_file_that_cant_be_opened_is_left_where_it_is_and_nothing_is_bid() {
    let dir = tempfile::tempdir().expect("a folder");
    // A folder where the file belongs: the read fails, and not as a file missing.
    fs::create_dir(dir.path().join("biddings.json")).expect("a folder in its place");
    let now = at("2026-12-14T15:00:00Z");
    let kept = biddings(dir.path());
    let refused = kept
        .bid_here(bid(TIDE, Mode::Post, now), now)
        .expect_err("one bid beside a file that can't be read was answered as kept");
    assert!(
        refused.contains("couldn't read its file of biddings when it started"),
        "the refusal doesn't say the file wasn't read: {refused}"
    );
    assert_eq!(
        of(&kept, TIDE, now),
        None,
        "the node holds a bidding no start of it would read"
    );
    assert!(
        dir.path().join("biddings.json").is_dir(),
        "what stood there was moved"
    );
    assert!(
        !dir.path().join("biddings.json.new").exists(),
        "something was written"
    );
}

#[test]
fn an_entry_that_reads_as_no_bidding_is_left_out_and_the_rest_held() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:00Z");
    let good = serde_json::to_value(bid(TIDE, Mode::Show, now)).expect("it writes");
    let mut unproved = serde_json::to_value(bid(OARS, Mode::Post, now)).expect("it writes");
    unproved
        .as_object_mut()
        .expect("an object")
        .remove("surface");
    let earlier = bid(TIDE, Mode::Post, now - SignedDuration::from_secs(1));
    let said = json!([good, unproved, 7, earlier]);
    fs::write(dir.path().join("biddings.json"), said.to_string()).expect("a file");
    let kept = biddings(dir.path());
    assert_eq!(
        of(&kept, TIDE, now).map(|bid| bid.mode),
        Some(Mode::Show),
        "the later of two for one change and person is the one held"
    );
    assert_eq!(
        of(&kept, OARS, now),
        None,
        "one no surface was proved for was read from the file"
    );
    assert!(
        !dir.path().join("biddings.json.new").exists(),
        "reading a file wrote one"
    );
}

#[test]
fn a_watch_is_told_as_a_bidding_is_kept() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:00Z");
    let kept = biddings(dir.path());
    let told = kept.told();
    assert!(
        !told.has_changed().expect("it stands"),
        "a watch is told before anything is bid"
    );
    let post = kept.bid_here(bid(TIDE, Mode::Post, now), now);
    assert!(post.is_ok(), "it is kept");
    assert!(
        told.has_changed().expect("it stands"),
        "a bidding kept was not told"
    );
}

#[test]
fn each_bidding_standing_is_a_record_by_its_change_and_its_person() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:00Z");
    let kept = biddings(dir.path());
    let post = kept.bid_here(bid(TIDE, Mode::Post, now), now);
    assert!(post.is_ok(), "it is kept");
    let keys: Vec<String> = kept.records(now).into_keys().collect();
    assert_eq!(
        keys,
        vec![format!(r#"bidding:["{TIDE}","person"]"#)],
        "a record's key is its kind, then its change and person as one list"
    );
}

#[test]
fn each_realm_keeps_its_biddings_in_a_file_of_its_own() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:00Z");
    let work = Biddings::beside(&dir.path().join("carries.json"), "work");
    let post = work.bid_here(bid(TIDE, Mode::Post, now), now);
    assert!(post.is_ok(), "it is kept");
    assert!(
        dir.path().join("biddings-work.json").exists(),
        "work's file"
    );
    let home = Biddings::beside(&dir.path().join("carries.json"), "home");
    assert!(
        home.records(now).is_empty(),
        "home's node read work's biddings"
    );
}

// Two nodes that tell each other what they hold: what one brings is
// kept only where it was bid later, so the same one told back changes
// nothing and is told no further.
#[test]
fn one_a_link_brought_is_kept_only_where_it_was_bid_later_than_the_one_held() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:01Z");
    let kept = biddings(dir.path());
    let post = bid(TIDE, Mode::Post, now);
    assert_eq!(
        kept.bid(post.clone(), "tern", now),
        Ok(post.clone()),
        "the first"
    );
    let told = kept.told();
    let before = bid(TIDE, Mode::Decline, now - SignedDuration::from_secs(1));
    assert_eq!(
        kept.bid(before, "tern", now),
        Ok(post.clone()),
        "one bid before the one held took its place"
    );
    assert_eq!(
        kept.bid(post.clone(), "tern", now),
        Ok(post.clone()),
        "the one held, told back, is answered as held"
    );
    assert!(
        !told.has_changed().expect("it stands"),
        "a watch was told of what changed nothing, so two nodes would tell it for ever"
    );
    let after = bid(TIDE, Mode::Decline, now + SignedDuration::from_secs(1));
    assert_eq!(
        kept.bid(after.clone(), "tern", now),
        Ok(after.clone()),
        "the later"
    );
    assert!(told.has_changed().expect("it stands"), "no watch was told");
    drop(kept);
    assert_eq!(
        of(&biddings(dir.path()), TIDE, now),
        Some(after),
        "a restart forgot what a link brought"
    );
}

// A clock far ahead at the machine it was bid at: kept, it would
// stand over every bid made after it where the clock is right.
#[test]
fn one_a_link_brought_from_more_than_300_seconds_ahead_is_not_kept() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:00Z");
    let kept = biddings(dir.path());
    let told = kept.told();
    let ahead = bid(TIDE, Mode::Post, now + SignedDuration::from_millis(300_001));
    let refused = kept
        .bid(ahead, "tern", now)
        .expect_err("one bid 300.001 s ahead");
    assert_eq!(refused, Unkept::Ahead);
    assert!(
        refused.to_string().contains("more than 300 seconds past"),
        "the refusal doesn't say how far ahead is too far: {refused}"
    );
    assert_eq!(of(&kept, TIDE, now), None, "it is held all the same");
    assert!(
        !told.has_changed().expect("it stands"),
        "a watch was told of one not kept"
    );
    let within = bid(TIDE, Mode::Post, now + SignedDuration::from_secs(300));
    assert_eq!(
        kept.bid(within.clone(), "tern", now),
        Ok(within),
        "one bid 300 s ahead, as far as two clocks may differ"
    );
}

#[test]
fn one_a_link_brought_that_lapsed_is_not_kept() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:00Z");
    let kept = biddings(dir.path());
    let lapsed = bid(TIDE, Mode::Post, now - STANDS);
    assert_eq!(
        kept.bid(lapsed, "tern", now),
        Err(Unkept::Lapsed),
        "30 days on"
    );
    assert_eq!(of(&kept, TIDE, now), None, "it is held all the same");
    assert!(listed_or_none(dir.path()).is_none(), "a file was written");
}

/// What `dir`'s file lists, where there is one.
fn listed_or_none(dir: &Path) -> Option<Vec<Value>> {
    dir.join("biddings.json").exists().then(|| listed(dir))
}

#[test]
fn one_a_link_brought_while_4096_stand_each_bid_later_is_not_kept() {
    let dir = tempfile::tempdir().expect("a folder");
    let first = at("2026-12-14T15:00:00Z");
    let (kept, change) = full(dir.path(), first);
    let now = first + SignedDuration::from_hours(2);
    let older = bid(OARS, Mode::Post, first - SignedDuration::from_secs(1));
    let refused = kept
        .bid(older, "tern", now)
        .expect_err("one older than each kept");
    assert_eq!(refused, Unkept::Crowded);
    assert_eq!(
        refused.to_string(),
        "4096 stand, each bid later than this one"
    );
    assert_eq!(of(&kept, OARS, now), None);
    assert!(
        of(&kept, &change(0), now).is_some(),
        "it cost the oldest its place"
    );
}

#[test]
fn one_a_link_brought_that_the_file_cant_take_is_refused_and_the_one_held_stands() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:01:00Z");
    let post = bid(TIDE, Mode::Post, at("2026-12-14T15:00:00Z"));
    let kept = holding(dir.path(), std::slice::from_ref(&post));
    let told = kept.told();
    // A folder where the file is first written beside itself: the write fails.
    fs::create_dir(dir.path().join("biddings.json.new")).expect("a folder in its way");
    let refused = kept
        .bid(bid(TIDE, Mode::Decline, now), "tern", now)
        .expect_err("a decline the file didn't take was answered as kept");
    assert!(
        matches!(&refused, Unkept::Unwritten(why) if why.contains("what it held stands")),
        "the refusal doesn't say the file and what stands: {refused}"
    );
    assert_eq!(
        of(&kept, TIDE, now),
        Some(post),
        "the node holds a decline its next start won't read"
    );
    assert!(
        !told.has_changed().expect("it stands"),
        "a watch was told of one refused"
    );
}

/// What `kept` hands on, each time it does, as a case reads it.
fn handed(kept: Biddings, now: Timestamp) -> (Biddings, Arc<Mutex<Vec<Vec<Value>>>>) {
    let handed = Arc::new(Mutex::new(Vec::new()));
    let to = Arc::clone(&handed);
    let tell = move |standing: Arc<Vec<Value>>| {
        to.lock().expect("no case panicked").push(standing.to_vec());
    };
    (kept.telling(now, tell), handed)
}

// What tells the node's links is handed every bidding that stands: as
// the node starts, so a link that opens tells what was bid before it,
// and each time one is kept, in the order of its change. One that
// lapsed is handed to nobody; one a link brought that isn't kept, and
// one refused, hand on nothing.
#[test]
fn every_bidding_that_stands_is_handed_on_as_the_node_starts_and_each_time_one_is_kept() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:00Z");
    let lapsed = bid(
        "https://harbour.example/keel/pull/1",
        Mode::Post,
        at("2026-11-01T00:00:00Z"),
    );
    let tide = bid(TIDE, Mode::Post, at("2026-12-14T14:00:00Z"));
    let (kept, handed) = handed(holding(dir.path(), &[lapsed, tide.clone()]), now);
    let as_laid = |bid: &Bidding| serde_json::to_value(bid).expect("it writes");
    let read = || handed.lock().expect("no case panicked").clone();
    assert_eq!(
        read(),
        [vec![as_laid(&tide)]],
        "what stood as the node started, the lapsed one left out"
    );
    let oars = kept
        .bid_here(bid(OARS, Mode::Decline, now), now)
        .expect("it is kept");
    assert_eq!(
        read().last(),
        Some(&vec![as_laid(&oars), as_laid(&tide)]),
        "every one that stands once another is kept, by its change"
    );
    let older = kept.bid(
        bid(TIDE, Mode::Decline, at("2026-12-14T13:00:00Z")),
        "tern",
        now,
    );
    assert_eq!(
        older,
        Ok(tide),
        "one a link brought, bid before the one held"
    );
    let ahead = kept.bid(
        bid(OARS, Mode::Post, at("2026-12-14T16:00:00Z")),
        "tern",
        now,
    );
    assert_eq!(ahead, Err(Unkept::Ahead), "one bid an hour past this clock");
    assert_eq!(read().len(), 2, "one not kept and one refused handed on");
}

/// `bid` as the file lays out one a link brought from `from`.
fn brought(bid: &Bidding, from: &str) -> Value {
    let mut laid = serde_json::to_value(bid).expect("it writes");
    laid["from"] = json!(from);
    laid
}

// One a link brought is another machine's word of what the person
// bid: it is kept and read here, with the machine that told it, and
// handed to no link, as it is kept and when the node starts again.
// So no node passes on what it was told.
#[test]
fn one_a_link_brought_is_kept_with_who_told_it_and_handed_to_no_link() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:00Z");
    let tide = bid(TIDE, Mode::Post, at("2026-12-14T14:00:00Z"));
    let (kept, first) = handed(holding(dir.path(), std::slice::from_ref(&tide)), now);
    let oars = bid(OARS, Mode::Show, at("2026-12-14T14:30:00Z"));
    assert_eq!(
        kept.bid(oars.clone(), "tern", now),
        Ok(oars.clone()),
        "one a link brought is kept"
    );
    assert_eq!(of(&kept, OARS, now), Some(oars.clone()), "and read here");
    let as_laid = |bid: &Bidding| serde_json::to_value(bid).expect("it writes");
    assert_eq!(
        listed(dir.path()),
        [brought(&oars, "tern"), as_laid(&tide)],
        "the file says who told the one brought, and no machine of the one bid here"
    );
    assert_eq!(
        *first.lock().expect("no case panicked"),
        [vec![as_laid(&tide)]],
        "what stood as the node started is all that was handed on"
    );
    drop(kept);
    let (again, second) = handed(biddings(dir.path()), now);
    assert_eq!(
        *second.lock().expect("no case panicked"),
        [vec![as_laid(&tide)]],
        "nor is the one brought handed on as the node starts again"
    );
    assert_eq!(of(&again, OARS, now), Some(oars), "where it still stands");
}

// One bid here takes the place of one a link brought and is the
// person's word at this node, so it is handed on. One a link brought
// later than one bid here takes it out of what is handed, once: this
// node holds the person's own word on that change no more.
#[test]
fn what_is_handed_on_follows_which_biddings_were_bid_here() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:00Z");
    let (kept, handed) = handed(biddings(dir.path()), now);
    let read = || handed.lock().expect("no case panicked").clone();
    let as_laid = |bid: &Bidding| serde_json::to_value(bid).expect("it writes");
    let told = bid(TIDE, Mode::Post, at("2026-12-14T14:00:00Z"));
    assert_eq!(kept.bid(told.clone(), "tern", now), Ok(told), "one brought");
    assert_eq!(read(), [Vec::<Value>::new()], "which is handed to no link");
    let here = kept
        .bid_here(bid(TIDE, Mode::Decline, now), now)
        .expect("it is kept");
    assert_eq!(
        read().last(),
        Some(&vec![as_laid(&here)]),
        "one bid here over it is handed on"
    );
    assert_eq!(
        listed(dir.path()),
        [as_laid(&here)],
        "and the file says no machine told it"
    );
    let later = bid(TIDE, Mode::Show, at("2026-12-14T15:01:00Z"));
    assert_eq!(
        kept.bid(later.clone(), "tern", now),
        Ok(later),
        "one brought, bid later than the one bid here"
    );
    assert_eq!(
        read().last(),
        Some(&Vec::new()),
        "takes the one bid here out of what is handed"
    );
    assert_eq!(read().len(), 3, "in one handing");
    let latest = bid(TIDE, Mode::Post, at("2026-12-14T15:02:00Z"));
    assert_eq!(
        kept.bid(latest.clone(), "skiff", now),
        Ok(latest),
        "one brought over one brought"
    );
    assert_eq!(read().len(), 3, "hands on nothing");
}

// An entry's `from` is a machine's name or isn't there: one that says
// anything else reads as no bidding, and is left out by itself.
#[test]
fn an_entry_whose_from_is_no_text_is_left_out_and_the_rest_held() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:00Z");
    let tide = bid(TIDE, Mode::Post, at("2026-12-14T14:00:00Z"));
    let oars = bid(OARS, Mode::Show, at("2026-12-14T14:30:00Z"));
    let mut odd = serde_json::to_value(&oars).expect("it writes");
    odd["from"] = json!(7);
    let said = json!([brought(&tide, "tern"), odd]);
    fs::write(dir.path().join("biddings.json"), said.to_string()).expect("a file");
    let kept = biddings(dir.path());
    assert_eq!(
        of(&kept, TIDE, now),
        Some(tide),
        "one a machine told is held"
    );
    assert_eq!(of(&kept, OARS, now), None, "one whose from is a number");
}

// The node hands its links what it keeps, so one bid at its socket
// reaches what each link tells.
#[test]
fn the_biddings_a_node_keeps_are_handed_to_its_links() {
    let dir = tempfile::tempdir().expect("a folder");
    let links = crate::link::starts::Asks::default();
    let kept = super::super::kept_beside(&dir.path().join("carries.json"), "work", &links);
    assert_eq!(
        links.biddings_handed().as_deref(),
        Some(&Vec::new()),
        "a node that keeps none hands its links none as it starts"
    );
    let now = Timestamp::now();
    let tide = kept
        .bid_here(bid(TIDE, Mode::Post, now), now)
        .expect("it is kept");
    assert_eq!(
        links.biddings_handed().as_deref(),
        Some(&vec![serde_json::to_value(&tide).expect("it writes")]),
        "what its links are handed once one is bid"
    );
}
