//! The arrangements the node keeps: what the person arranged with each
//! author for each repository of a host, across the node's restarts.
//!
//! One arrangement is kept for a person, a host, an author and a
//! repository. One made here takes the place of the one held and is
//! stamped later than it, and an ended one is kept as any other, so it
//! stands where the arrangement it ended stood. One that stands never
//! lapses. At most 1024 are kept, standing and ended together: a new
//! one past that takes the place of the one ended longest ago, and
//! where none is ended it is refused.
//!
//! An arrangement the file can't take is refused and what stood
//! stands, so what the node answers as kept is what its next start
//! reads: an ending held in memory alone would be lost with the node,
//! and the posts it ended would go again.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use jiff::{SignedDuration, Timestamp};
use serde_json::Value;
use serde_json::value::RawValue;
use tokio::sync::watch;

use super::super::own_file;
use crate::daemon;
use crate::record::arrangement::{Arrangement, Key, State};

/// The kind its records are listed and watched by.
pub const KIND: &str = "arrangement";

/// The fields of an arrangement that change while it is kept: all it
/// says but its person, since its names are kept as last said.
pub const LIVE: [&str; 9] = [
    "host",
    "author",
    "repository",
    "paths",
    "mode",
    "state",
    "by",
    "surface",
    "at",
];

/// The most arrangements kept, standing and ended together.
pub const MOST: usize = 1024;

/// How a refusal names the file a node keeps its arrangements in.
const OWN_FILE: &str = "this node's file of arrangements";

/// How the log names what that file holds.
const WORDS: own_file::Words = own_file::Words {
    one: "arrangement",
    ask: "arrangement",
};

/// The arrangements kept, by person, host, author and repository, as
/// they are in their file.
pub struct Arrangements {
    file: PathBuf,
    /// Whether `file` may be written: not where what stood there
    /// couldn't be read or moved aside, so it is left as it is and
    /// every arrangement is refused.
    keeps: bool,
    held: Mutex<BTreeMap<Key, Arrangement>>,
    /// Told each time what is kept changes.
    said: watch::Sender<u64>,
}

impl Arrangements {
    /// What `realm`'s own file beside `file` says was arranged, as
    /// [`Arrangements::at`] reads it: one realm's node never reads
    /// another's.
    pub fn beside(file: &Path, realm: &str) -> Self {
        Self::at(file.with_file_name(format!("arrangements-{realm}.json")))
    }

    /// What `file` says was arranged, nothing where it doesn't exist
    /// yet. One that is no list is moved aside first; one that can't be
    /// opened, or moved aside, is left where it is and never written,
    /// and every arrangement is then refused. An entry that reads as no
    /// arrangement is left out by itself, the log saying how many were.
    pub fn at(file: PathBuf) -> Self {
        let (said, keeps) = own_file::read::<Box<RawValue>>(&file, &WORDS);
        let held = read(&file, &said);
        Self {
            file,
            keeps,
            held: Mutex::new(held),
            said: watch::Sender::new(0),
        }
    }

    /// A watch told each time an arrangement is kept or one goes.
    pub fn told(&self) -> watch::Receiver<u64> {
        self.said.subscribe()
    }

    /// Keeps `made` as made at this node at `now`, whatever instant it
    /// names, and answers it as kept, written to the file before this
    /// answers. Where the one held by its key says it was made later,
    /// as one written by a clock ahead of this one may, it is stamped
    /// the instant past that one: the person made this one after this
    /// node held that, so theirs is the later wherever both are read.
    ///
    /// Refused, saying why in the words a refusal ends with, where
    /// [`MOST`] are kept, or the more its file listed as it started,
    /// and none of the others is ended, and where the file can't take
    /// it: one that takes the place of one kept is never refused for
    /// the count. What stood then stands, in memory as in
    /// the file, and no watch is told.
    pub fn arranged_here(
        &self,
        mut made: Arrangement,
        now: Timestamp,
    ) -> Result<Arrangement, String> {
        if !self.keeps {
            return Err(
                "this node couldn't read its file of arrangements when it started and has left \
                 it as it is; its log says why, and it keeps an arrangement once the file is \
                 put right and it starts again"
                    .to_owned(),
            );
        }
        let key = made.key();
        let mut held = self.lock();
        let past = held
            .get(&key)
            .and_then(|held| held.at.checked_add(SignedDuration::from_millis(1)).ok());
        made.at = past.map_or(now, |past| past.max(now));
        let mut next = held.clone();
        next.insert(key.clone(), made.clone());
        let most = MOST.max(held.len());
        while next.len() > most {
            let Some(ended) = ended_longest_ago(&next, &key) else {
                return Err(format!(
                    "{most} are kept and none of them is ended; end one this node keeps, then \
                     ask again"
                ));
            };
            next.remove(&ended);
        }
        let list: Vec<&Arrangement> = next.values().collect();
        if let Err(error) = own_file::written(&self.file, &list, &WORDS) {
            said!(
                "{} can't be written ({error}); an arrangement is refused, and what stood \
                 there stands",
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
        Ok(made)
    }

    /// Each arrangement kept, ended ones among them, as the daemon
    /// interface holds it, heard when it was made. Its id is its key as
    /// one list's text, which no two share.
    pub fn records(&self) -> BTreeMap<String, daemon::Record> {
        self.lock()
            .iter()
            .filter_map(|((person, host, author, repository), one)| {
                let key = vec![
                    person.as_str(),
                    host.as_str(),
                    author.as_str(),
                    repository.as_str(),
                ];
                let id = Value::from(key).to_string();
                let fields = serde_json::to_value(one).ok()?;
                let heard = one.at.as_millisecond();
                Some((
                    daemon::key(KIND, &id),
                    daemon::Record::from(daemon::record(KIND, &id, heard, fields)),
                ))
            })
            .collect()
    }

    fn lock(&self) -> MutexGuard<'_, BTreeMap<Key, Arrangement>> {
        // A panic while holding it leaves what was kept as it was before
        // the arrangement that panicked, so carrying on with it is sound.
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The key of the arrangement in `kept` that ended longest ago, the
/// one by `new` apart: the one just made never gives up its own place.
fn ended_longest_ago(kept: &BTreeMap<Key, Arrangement>, new: &Key) -> Option<Key> {
    kept.iter()
        .filter(|(key, one)| *key != new && one.state == State::Ended)
        .min_by_key(|(_, one)| one.at)
        .map(|(key, _)| key.clone())
}

/// What `said`, the entries `file` lists, say was arranged. Each is
/// read from its own text, so one that says a field twice is none, as
/// the type reads any. Of two by one key the one that replaces the
/// other stands, and the other, which read, is counted among none that
/// didn't.
fn read(file: &Path, said: &[Box<RawValue>]) -> BTreeMap<Key, Arrangement> {
    let mut held = BTreeMap::new();
    let mut unread = 0_usize;
    for entry in said {
        let Ok(one) = serde_json::from_str::<Arrangement>(entry.get()) else {
            unread += 1;
            continue;
        };
        let key = one.key();
        if held.get(&key).is_none_or(|held| one.replaces(held)) {
            held.insert(key, one);
        }
    }
    if unread > 0 {
        said!(
            "{} holds {unread} entries that read as no arrangement with an author for a \
             repository of their own; each is left out, and it covers nothing",
            file.display()
        );
    }
    held
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    use serde_json::json;

    use super::*;
    use crate::record::arrangement::Mode;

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
            why.starts_with("this node's file of arrangements couldn't be written (")
                && why.ends_with("), so what it held stands; ask again once it can be"),
            "the refusal doesn't say the file and what stands: {why}"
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

    // A folder searched and written in but not read can't be opened to
    // be flushed, though the file in it is still written and renamed.
    #[test]
    fn an_arrangement_whose_folder_cant_be_flushed_is_kept_and_the_log_says_so() {
        let dir = tempfile::tempdir().expect("a folder");
        let now = at("2026-12-14T15:00:01Z");
        let kept = arrangements(dir.path());
        let shut = Moded::shut(dir.path(), 0o300);
        if fs::read_dir(dir.path()).is_ok() {
            eprintln!(
                "an_arrangement_whose_folder_cant_be_flushed_is_kept_and_the_log_says_so judged \
                 nothing: the folder's mode shuts nothing to this account"
            );
            return;
        }
        let asked = kept.arranged_here(arranged(TIDE, State::Stands, now), now);
        drop(shut);
        let made = asked.expect("one its file took was refused for the folder's flush");
        let logged = crate::lines::said_holding("folder can't be flushed to the disk");
        assert_eq!(
            logged.len(),
            1,
            "the log doesn't say the folder once: {logged:?}"
        );
        assert!(
            logged.first().is_some_and(|line| {
                line.contains("arrangements.json's folder")
                    && line.ends_with(
                        "; the arrangement is kept, and a power loss before the disk settles \
                         may bring back what stood there",
                    )
            }),
            "the log doesn't name the file and say what a power loss may do: {logged:?}"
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
        // that takes a field unknown, one that keeps the second of a field said twice.
        let oars = arranged(OARS, State::Stands, at("2026-12-14T15:00:00Z"));
        let more = serde_json::to_string(&oars).expect("it writes");
        let more = more.replacen('{', "{\"posts\":true,", 1);
        let open = whole.strip_suffix('}').expect("an object");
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
        assert!(
            all(&kept).is_empty(),
            "the node holds an arrangement no start of it would read"
        );
        assert!(
            dir.path().join("arrangements.json").is_dir(),
            "what stood there was moved"
        );
        assert!(
            !dir.path().join("arrangements.json.new").exists(),
            "something was written"
        );
    }

    #[test]
    fn of_two_entries_a_file_holds_by_one_key_the_one_that_replaces_stands() {
        let earlier = arranged(TIDE, State::Stands, at("2026-12-14T15:00:00Z"));
        let later = arranged(TIDE, State::Ended, at("2026-12-14T15:00:01Z"));
        for listed in [[&earlier, &later], [&later, &earlier]] {
            let dir = tempfile::tempdir().expect("a folder");
            let bytes = serde_json::to_vec(&listed).expect("it writes");
            fs::write(dir.path().join("arrangements.json"), bytes).expect("a file");
            assert_eq!(
                all(&arrangements(dir.path())),
                std::slice::from_ref(&later),
                "the later made isn't the one kept, wherever the file lists it"
            );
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
}
