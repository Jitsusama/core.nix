//! The biddings the node keeps: what the person bid of a post in their
//! name on each change, across the node's restarts.
//!
//! One bidding stands for a change and a person. One bid here takes
//! the place of the one held and is stamped later than it, and a
//! decline is kept as any other, so it stands where the bidding it
//! took back stood. Each stands 30 days from when it was bid, and at
//! most 4096 stand, the one bid longest ago going first: a bidding
//! gone is a review held for the person, never one posted.
//!
//! A bid the file can't take is refused and what stood stands, so what
//! the node answers as kept is what its next start reads: a decline
//! held in memory alone would be lost with the node, and the post it
//! took back would stand again.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use jiff::{SignedDuration, Timestamp};
use serde_json::Value;
use tokio::sync::watch;

use super::super::own_file;
use crate::daemon;
use crate::record::bidding::Bidding;

/// The kind its records are listed and watched by.
pub const KIND: &str = "bidding";

/// How long a bidding stands from when it was bid.
pub const STANDS: SignedDuration = SignedDuration::from_hours(30 * 24);

/// The most biddings kept. Past it the one bid longest ago goes.
pub const MOST: usize = 4096;

/// How a refusal names the file a node keeps its biddings in.
const OWN_FILE: &str = "this node's file of biddings";

/// How the log names what that file holds.
const WORDS: own_file::Words = own_file::Words {
    one: "bidding",
    ask: "bid",
};

/// The change and the person a bidding is kept by.
type Key = (String, String);

/// The biddings standing, by change and person, as kept in their file.
pub struct Biddings {
    file: PathBuf,
    /// Whether `file` may be written: not where what stood there
    /// couldn't be read or moved aside, so it is left as it is and
    /// every bid is refused.
    keeps: bool,
    held: Mutex<BTreeMap<Key, Bidding>>,
    /// Told each time what stands changes.
    said: watch::Sender<u64>,
}

impl Biddings {
    /// What `realm`'s own file beside `file` says was bid, as
    /// [`Biddings::at`] reads it: one realm's node never reads another's.
    pub fn beside(file: &Path, realm: &str) -> Self {
        Self::at(file.with_file_name(format!("biddings-{realm}.json")))
    }

    /// What `file` says was bid, nothing where it doesn't exist yet. One
    /// that is no list is moved aside first, so what it held can still
    /// be seen once it is written anew; one that can't be opened, or
    /// moved aside, is left where it is and never written, and every
    /// bid is then refused. An entry that reads as no bidding is left
    /// out by itself, the log saying how many were.
    pub fn at(file: PathBuf) -> Self {
        let (said, keeps) = own_file::read(&file, &WORDS);
        let held = read(&file, said);
        Self {
            file,
            keeps,
            held: Mutex::new(held),
            said: watch::Sender::new(0),
        }
    }

    /// A watch told each time a bidding is kept or one goes.
    pub fn told(&self) -> watch::Receiver<u64> {
        self.said.subscribe()
    }

    /// Keeps `bid` as bid at this node at `now`, whatever instant it
    /// names, and answers it as kept, written to the file before this
    /// answers. Where the one held for its change says it was bid
    /// later, as one written by a clock ahead of this one may, it is
    /// stamped the instant past that one: the person bid here after
    /// this node held it, so theirs is the later wherever both are
    /// read.
    ///
    /// Refused, saying why in the words a refusal ends with, where
    /// [`MOST`] stand, each bid later, and where the file can't take
    /// it. What stood then stands, in memory as in the file, and no
    /// watch is told.
    pub fn bid_here(&self, mut bid: Bidding, now: Timestamp) -> Result<Bidding, String> {
        if !self.keeps {
            return Err(
                "this node couldn't read its file of biddings when it started and has left it \
                 as it is; its log says why, and it keeps a bid once the file is put right and \
                 it starts again"
                    .to_owned(),
            );
        }
        let key = (bid.change.clone(), bid.person.clone());
        let mut held = self.lock();
        let past = held
            .get(&key)
            .and_then(|held| held.at.checked_add(SignedDuration::from_millis(1)).ok());
        bid.at = past.map_or(now, |past| past.max(now));
        let mut next = held.clone();
        next.insert(key.clone(), bid.clone());
        bound(&mut next, now);
        if !next.contains_key(&key) {
            return Err(format!("{MOST} stand, each bid later than this one"));
        }
        let list: Vec<&Bidding> = next.values().collect();
        if let Err(error) = own_file::written(&self.file, &list, &WORDS) {
            said!(
                "{} can't be written ({error}); a bid is refused, and what stood there stands",
                self.file.display()
            );
            return Err(format!(
                "{OWN_FILE} couldn't be written ({error}), so what it held stands; ask again \
                 once it can be"
            ));
        }
        *held = next;
        drop(held);
        self.said.send_modify(|said| *said += 1);
        Ok(bid)
    }

    /// Each bidding standing at `now` as the daemon interface holds it,
    /// heard when it was bid. Its id is its change and its person as one
    /// list's text, which no two share.
    pub fn records(&self, now: Timestamp) -> BTreeMap<String, daemon::Record> {
        self.lock()
            .values()
            .filter(|bid| stands(bid, now))
            .filter_map(|bid| {
                let id = Value::from(vec![bid.change.as_str(), bid.person.as_str()]).to_string();
                let fields = serde_json::to_value(bid).ok()?;
                let heard = bid.at.as_millisecond();
                Some((
                    daemon::key(KIND, &id),
                    daemon::Record::from(daemon::record(KIND, &id, heard, fields)),
                ))
            })
            .collect()
    }

    fn lock(&self) -> MutexGuard<'_, BTreeMap<Key, Bidding>> {
        // A panic while holding it leaves what stood as it was before
        // the bidding that panicked, so carrying on with it is sound.
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Whether `bid` stands at `now`: bid less than [`STANDS`] before.
fn stands(bid: &Bidding, now: Timestamp) -> bool {
    now.duration_since(bid.at) < STANDS
}

/// Holds `held` to its bounds at `now`: none that lapsed, and no more
/// than [`MOST`], the one bid longest ago going first.
fn bound(held: &mut BTreeMap<Key, Bidding>, now: Timestamp) {
    held.retain(|_, bid| stands(bid, now));
    while held.len() > MOST {
        let oldest = held
            .iter()
            .min_by_key(|(_, bid)| bid.at)
            .map(|(key, _)| key.clone());
        let Some(oldest) = oldest else { return };
        held.remove(&oldest);
    }
}

/// What `said`, the entries `file` lists, say was bid.
fn read(file: &Path, said: Vec<Value>) -> BTreeMap<Key, Bidding> {
    let entries = said.len();
    let mut held = BTreeMap::new();
    for bid in said
        .into_iter()
        .filter_map(|one| serde_json::from_value::<Bidding>(one).ok())
    {
        let key = (bid.change.clone(), bid.person.clone());
        if held.get(&key).is_none_or(|held| bid.replaces(held)) {
            held.insert(key, bid);
        }
    }
    if held.len() < entries {
        said!(
            "{} holds {} entries that read as no bidding of a change and a person of their \
             own; each is left out, and the review it was for is held for the person",
            file.display(),
            entries - held.len()
        );
    }
    held
}

/// Why a bidding a link brought isn't kept. A stand-in: its cases
/// come first, and what each says with the code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unkept {
    /// It was bid [`STANDS`] ago or longer.
    Lapsed,
    /// It says it was bid too far past this node's clock.
    Ahead,
    /// [`MOST`] stand, each bid later than it.
    Crowded,
    /// The file can't take it, for the reason said.
    Unwritten(String),
}

impl std::fmt::Display for Unkept {
    fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!("what each says, laid with the code")
    }
}

impl Biddings {
    /// Keeps a bidding a link brought. A stand-in: its cases come first.
    pub fn bid(&self, _bid: Bidding, _now: Timestamp) -> Result<Bidding, Unkept> {
        todo!("kept where it was bid later than the one held")
    }
}

#[cfg(test)]
mod tests {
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
        assert_eq!(kept.bid(post.clone(), now), Ok(post.clone()), "the first");
        let told = kept.told();
        let before = bid(TIDE, Mode::Decline, now - SignedDuration::from_secs(1));
        assert_eq!(
            kept.bid(before, now),
            Ok(post.clone()),
            "one bid before the one held took its place"
        );
        assert_eq!(
            kept.bid(post.clone(), now),
            Ok(post.clone()),
            "the one held, told back, is answered as held"
        );
        assert!(
            !told.has_changed().expect("it stands"),
            "a watch was told of what changed nothing, so two nodes would tell it for ever"
        );
        let after = bid(TIDE, Mode::Decline, now + SignedDuration::from_secs(1));
        assert_eq!(kept.bid(after.clone(), now), Ok(after.clone()), "the later");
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
        let refused = kept.bid(ahead, now).expect_err("one bid 300.001 s ahead");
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
            kept.bid(within.clone(), now),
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
        assert_eq!(kept.bid(lapsed, now), Err(Unkept::Lapsed), "30 days on");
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
        let refused = kept.bid(older, now).expect_err("one older than each kept");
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
            .bid(bid(TIDE, Mode::Decline, now), now)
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
}
