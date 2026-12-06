//! What the receptors caught and still keep: the outside things that ask
//! something of Joel, each told to the shell as a record, so For You
//! shows a review asked of him without a session relaying it.
//!
//! A mycelium receptor keeps what it read in a file of its own in the
//! receptors' folder, `<source>.items.json`, written whole under a
//! staged name and renamed into place, the account's alone:
//! `{"source", "realm", "items": [...]}`. GitHub's keeps the changes
//! whose review is asked of him and Slack's the changes a message
//! waiting on him links to, each `{"repo", "number", "reason":
//! "review-asked", "since"}`, GitHub's with a `by` where its receptor
//! said the author; the reviews receptor keeps the changes whose review
//! is asked of him on another host, each as GitHub's and never with a
//! `by`; calls' keeps the calls a summary is written of, each
//! `{"event", "reason": "summary-written", "since"}`. Never a title,
//! so a row is worded from these alone.
//!
//! A file is read as the node reads it: never through a link, a plain
//! file only, of at most [`LARGEST_FILE`] bytes and [`MOST_ITEMS`]
//! items, each of the one shape its source may keep. One that is any
//! other is unsound, and what was last read of its source is kept
//! rather than cleared, since what it holds can't be known. An item is
//! left out once it was first read [`KEPT_FOR_DAYS`] whole days ago,
//! or ahead of the clock. An author is never told on: `by` is the
//! node's alone.
//!
//! A record is `caught:<source>:<repo>#<number>`, or
//! `caught:calls:<event>`: `source`; `item`, a `review`, a `slack-link`,
//! a `call`, or a `review-elsewhere` for the reviews receptor's, a word
//! of its own so a reader from before that receptor takes its record
//! for nothing and never for GitHub's; `repo` and `number`, or `event`;
//! `reason` and `since` as the file says them; `order`, its place with
//! the newest first; and `cell`, the cell the node fed it to, null
//! until the node says.
//!
//! An item never says a host, so where a change of the reviews
//! receptor's opens is this machine's to say ([`place`]): its record
//! holds it as `at`, and holds none where the machine said none, so
//! nothing opens it at a page that isn't its own. The same owner, name
//! and number in GitHub's file and the reviews receptor's are two
//! changes, each under its own source's key.
//!
//! The folder is heard, never read on a clock: a file renamed into
//! place wakes a reading, and so does the folder made, gone or made
//! again, which is watched for from the nearest folder above it that
//! is there.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::io::{self, Read};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use inotify::{EventMask, Inotify, WatchMask};
use jiff::Timestamp;
use serde::Deserialize;
use serde_json::{Value, json};

/// The most an items file may be, as the node holds it.
const LARGEST_FILE: u64 = 64 * 1024;

/// The most items a file may keep, as the node holds it.
const MOST_ITEMS: usize = 200;

/// How long an item is kept from when it was first read, in whole days.
const KEPT_FOR_DAYS: i64 = 30;

/// The longest an event's id may be, as the node holds it.
const LONGEST_EVENT: usize = 1024;

/// How long the folder is first waited on before it's watched again,
/// once it couldn't be; each wait after is twice the last, up to
/// [`LONGEST_RETRY`].
const FIRST_RETRY: Duration = Duration::from_secs(1);

/// The longest the folder is waited on before it's watched again.
const LONGEST_RETRY: Duration = Duration::from_secs(60);

/// A source whose receptor keeps items.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source {
    Github,
    Slack,
    Calls,
    Reviews,
}

impl Source {
    /// Every source that keeps items, in the order their files are read.
    const ALL: [Self; 4] = [Self::Github, Self::Slack, Self::Calls, Self::Reviews];

    /// Its name, as its file's and its record's say it.
    fn name(self) -> &'static str {
        match self {
            Self::Github => "github",
            Self::Slack => "slack",
            Self::Calls => "calls",
            Self::Reviews => "reviews",
        }
    }

    /// Its name as what owns its items, in a failing's words.
    fn whose(self) -> &'static str {
        match self {
            Self::Github => "github's",
            Self::Slack => "slack's",
            Self::Calls => "calls'",
            Self::Reviews => "reviews'",
        }
    }

    /// What an item of its is to Joel, in a word.
    fn item(self) -> &'static str {
        match self {
            Self::Github => "review",
            Self::Reviews => "review-elsewhere",
            Self::Slack => "slack-link",
            Self::Calls => "call",
        }
    }

    /// The one reason its items are kept for.
    fn reason(self) -> &'static str {
        match self {
            Self::Github | Self::Slack | Self::Reviews => "review-asked",
            Self::Calls => "summary-written",
        }
    }

    /// Its file in the receptors' `folder`.
    fn file(self, folder: &Path) -> PathBuf {
        folder.join(format!("{}.items.json", self.name()))
    }
}

/// What an item points at.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Named {
    /// A change, by its repository, as `owner/name`, and its number.
    Change(String, u64),
    /// A calendar event a call was held for, by its id.
    Event(String),
}

/// One thing a receptor keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Item {
    named: Named,
    /// When it was first read, as its file says it, and as a time.
    since: String,
    at: Timestamp,
}

/// An items file as written.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    source: String,
    #[serde(rename = "realm")]
    _realm: String,
    items: Vec<WrittenItem>,
}

/// An item as written: a change's or a call's, and nothing of both.
#[derive(Deserialize)]
#[serde(untagged)]
enum WrittenItem {
    Change(WrittenChange),
    Event(WrittenEvent),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenChange {
    repo: String,
    number: u64,
    reason: String,
    since: String,
    /// Its author's login, which is the node's alone and never kept here.
    #[serde(default)]
    by: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenEvent {
    event: String,
    reason: String,
    since: String,
}

/// The longest an owner's or a repository's name may be.
const LONGEST_NAME: usize = 100;

/// Whether `repo` is `owner/name`, each of letters, digits, `-`, `_`
/// and `.`, at most [`LONGEST_NAME`] of them and not dots alone, as the
/// node holds a change's repository: so neither half climbs out of a
/// change's own page, wherever that page is.
fn is_repo(repo: &str) -> bool {
    let part = |part: &str| {
        !part.is_empty()
            && part.len() <= LONGEST_NAME
            && part.chars().any(|c| c != '.')
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    repo.split_once('/')
        .is_some_and(|(owner, name)| part(owner) && part(name))
}

/// The item `written` is, where it is one `source` may keep, or why it
/// isn't, in words that say nothing it wrote.
fn item_of(source: Source, written: WrittenItem) -> Result<Item, &'static str> {
    let (named, reason, since) = match (source, written) {
        (Source::Github | Source::Slack | Source::Reviews, WrittenItem::Change(change)) => {
            if !is_repo(&change.repo) || change.number == 0 {
                return Err("it names a change that isn't owner/name and a number");
            }
            // The reviews receptor may say no author, as the node holds
            // it, so a file of its with one isn't its receptor's.
            if source == Source::Reviews && change.by.is_some() {
                return Err("it says an author, which its source never does");
            }
            (
                Named::Change(change.repo, change.number),
                change.reason,
                change.since,
            )
        }
        (Source::Calls, WrittenItem::Event(event)) => {
            let id = &event.event;
            if id.is_empty() || id.len() > LONGEST_EVENT || id.chars().any(char::is_control) {
                return Err("it names an event by what is no event's id");
            }
            (Named::Event(event.event), event.reason, event.since)
        }
        _ => return Err("it holds an item its source doesn't keep"),
    };
    if reason != source.reason() {
        return Err("it holds an item kept for a reason its source doesn't keep one for");
    }
    let at = since
        .parse::<Timestamp>()
        .map_err(|_| "it holds an item first read at what is no time")?;
    Ok(Item { named, since, at })
}

/// What `source`'s file in `folder` keeps: nothing where it isn't
/// there, as a receptor that never named an item has none.
///
/// # Errors
///
/// When the file is there and unsound, in words that say nothing of
/// what it holds.
fn items_in(folder: &Path, source: Source) -> Result<Vec<Item>, String> {
    let opened = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(source.file(folder));
    let file = match opened {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("it can't be opened: {}", error.kind())),
    };
    if !file.metadata().is_ok_and(|known| known.is_file()) {
        return Err("it is no plain file".to_owned());
    }
    let mut text = Vec::new();
    file.take(LARGEST_FILE + 1)
        .read_to_end(&mut text)
        .map_err(|error| format!("it can't be read: {}", error.kind()))?;
    if u64::try_from(text.len()).is_ok_and(|length| length > LARGEST_FILE) {
        return Err("it is larger than an items file may be".to_owned());
    }
    let Ok(written) = serde_json::from_slice::<Written>(&text) else {
        return Err("it isn't shaped as an items file is".to_owned());
    };
    if written.source != source.name() {
        return Err("it says it is another source's".to_owned());
    }
    if written.items.len() > MOST_ITEMS {
        return Err("it keeps more items than a file may".to_owned());
    }
    let items = written.items.into_iter();
    let items = items.map(|item| item_of(source, item).map_err(str::to_owned));
    items.collect()
}

/// Whether `item` is still kept at `now`: first read less than
/// [`KEPT_FOR_DAYS`] whole days before it, and not after it.
fn fresh(item: &Item, now: Timestamp) -> bool {
    let age = now.as_second() - item.at.as_second();
    (0..KEPT_FOR_DAYS * 86_400).contains(&age)
}

/// The longest a host's name may be.
const LONGEST_HOST: usize = 253;

/// `said` as a place changes open at, where it is one: `https://` and
/// a host's name of lowercase letters, digits, dots and dashes, opening
/// and closing with a letter or a digit, and nothing after it. So it
/// holds no login, port, path or query, and a change's owner, name and
/// number are all that follow it.
pub fn place(said: &str) -> Option<String> {
    let host = said.strip_prefix("https://")?;
    let edge = |c: Option<char>| c.is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
    let named = host.len() <= LONGEST_HOST
        && edge(host.chars().next())
        && edge(host.chars().last())
        && host
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '-'));
    named.then(|| said.to_owned())
}

/// What the receptors keep, as last read, and how reading it stands.
#[derive(Debug)]
pub struct Caught {
    kept: BTreeMap<Source, Vec<Item>>,
    standing: Value,
    /// Where a change of the reviews receptor's opens, as this machine
    /// says, or none where it says none.
    reviews_at: Option<String>,
    /// Whether the folder can't be watched now, as [`follow`] says, so
    /// nothing landing in it is heard while it lasts.
    deaf: Arc<AtomicBool>,
}

impl Default for Caught {
    fn default() -> Self {
        Self {
            kept: BTreeMap::new(),
            standing: json!({"state": "absent"}),
            reviews_at: None,
            deaf: Arc::new(AtomicBool::new(false)),
        }
    }
}

impl Caught {
    /// The same, each change of the reviews receptor's told as opening
    /// at `place`, one [`place`] gave.
    #[must_use]
    pub fn opening_reviews_at(mut self, place: Option<String>) -> Self {
        self.reviews_at = place;
        self
    }

    /// Reads each source's file in the receptors' `folder` again. A
    /// folder not there keeps nothing; one that is no folder, a link
    /// among them, and a file unsound, keep what was last read and say
    /// the source is failing, on the journal too.
    pub fn read(&mut self, folder: &Path) {
        match fs::symlink_metadata(folder) {
            Ok(known) if known.is_dir() => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                self.kept.clear();
                self.standing = json!({"state": "absent"});
                return;
            }
            _ => {
                self.failing("the receptors' folder is no folder");
                return;
            }
        }
        let mut unsound = Vec::new();
        for source in Source::ALL {
            match items_in(folder, source) {
                Ok(items) => {
                    self.kept.insert(source, items);
                }
                Err(why) => unsound.push(format!("{} items aren't read: {why}", source.whose())),
            }
        }
        if self.deaf.load(Ordering::Relaxed) {
            unsound.push("the receptors' folder can't be watched".to_owned());
        }
        if unsound.is_empty() {
            self.standing = json!({"state": "answering"});
        } else {
            self.failing(&unsound.join("; "));
        }
    }

    /// Says reading stands failing for `reason`, on the journal too.
    fn failing(&mut self, reason: &str) {
        eprintln!("<4>{reason}, so what was last read is kept");
        self.standing = json!({"state": "failing", "reason": reason});
    }

    /// What [`follow`] sets while the folder can't be watched, so each
    /// reading says the source is failing rather than answering.
    pub fn deafness(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.deaf)
    }

    /// How reading the receptors' folder stands, as a source of the
    /// daemon's.
    pub fn standing(&self) -> Value {
        self.standing.clone()
    }

    /// A record for each item still kept at `now`, the newest first.
    pub fn records(&self, now: Timestamp) -> Vec<Value> {
        let mut kept: Vec<(Source, &Item)> = self
            .kept
            .iter()
            .flat_map(|(source, items)| items.iter().map(|item| (*source, item)))
            .filter(|(_, item)| fresh(item, now))
            .collect();
        // Sorted stably, so items first read together stay as their
        // files list them, GitHub's first.
        kept.sort_by_key(|(_, item)| std::cmp::Reverse(item.at));
        let records = kept.into_iter().enumerate();
        records
            .map(|(order, (source, item))| {
                let mut record = json!({
                    "kind": "caught", "source": source.name(), "item": source.item(),
                    "reason": source.reason(), "since": item.since, "order": order,
                    "cell": null,
                });
                if let (Source::Reviews, Some(place)) = (source, &self.reviews_at) {
                    record["at"] = json!(place);
                }
                let named = match &item.named {
                    Named::Change(repo, number) => {
                        record["repo"] = json!(repo);
                        record["number"] = json!(number);
                        format!("{repo}#{number}")
                    }
                    Named::Event(event) => {
                        record["event"] = json!(event);
                        event.clone()
                    }
                };
                record["key"] = json!(format!("caught:{}:{named}", source.name()));
                record
            })
            .collect()
    }
}

/// What says a file landed or went, or the folder watched did.
fn mask() -> WatchMask {
    WatchMask::CLOSE_WRITE
        | WatchMask::MOVED_TO
        | WatchMask::MOVED_FROM
        | WatchMask::DELETE
        | WatchMask::CREATE
        | WatchMask::DELETE_SELF
        | WatchMask::MOVE_SELF
}

/// `folder`, or the nearest folder above it that is there.
fn nearest(folder: &Path) -> PathBuf {
    let there = folder.ancestors().find(|above| above.is_dir());
    there.map_or_else(|| PathBuf::from("/"), Path::to_owned)
}

/// Whether `name` is a file a source keeps its items in: never a staged
/// one, which opens with a dot.
fn is_items(name: &OsStr) -> bool {
    Source::ALL
        .iter()
        .any(|source| name == OsStr::new(&format!("{}.items.json", source.name())))
}

/// Hears the receptors' `folder` on a thread of its own, calling `wake`
/// as it starts, as a source's file lands or goes, and as the folder is
/// made, goes or is made again, until `wake` says nobody listens. While
/// the folder isn't there, the nearest above it that is, is watched for
/// it, so receptors started later are heard.
///
/// A folder that can't be watched, or whose watch can't be read, never
/// ends the hearing: `deaf` says so and `wake` is called, so the source
/// stands failing, and it's watched again after a wait, each twice the
/// last.
///
/// # Errors
///
/// When the kernel gives no inotify.
pub fn follow(
    folder: PathBuf,
    deaf: Arc<AtomicBool>,
    wake: impl Fn() -> bool + Send + 'static,
) -> io::Result<()> {
    let mut inotify = Inotify::init()?;
    thread::spawn(move || {
        let mut buffer = [0; 4096];
        let mut waited = Duration::ZERO;
        // Said once on the journal while it lasts, never at each try.
        let unheard = |why: io::ErrorKind| {
            if !deaf.swap(true, Ordering::Relaxed) {
                eprintln!("<4>the receptors' folder isn't watched ({why}), so it's tried again");
            }
            wake()
        };
        loop {
            if !waited.is_zero() {
                thread::sleep(waited);
            }
            let aimed = nearest(&folder);
            let watch = match inotify.watches().add(&aimed, mask()) {
                Ok(watch) => watch,
                Err(error) => {
                    if !unheard(error.kind()) {
                        return;
                    }
                    waited = (waited * 2).clamp(FIRST_RETRY, LONGEST_RETRY);
                    continue;
                }
            };
            deaf.store(false, Ordering::Relaxed);
            // A folder made while the watch was laid said nothing to
            // it, so it is looked for again before anything is waited
            // on; and what landed before the watch is read now.
            let mut moved = nearest(&folder) != aimed;
            if !wake() {
                return;
            }
            while !moved {
                let events = match inotify.read_events_blocking(&mut buffer) {
                    Ok(events) => events,
                    // A stop and a go of the daemon break a read off.
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(error) => {
                        if !unheard(error.kind()) {
                            return;
                        }
                        waited = (waited * 2).clamp(FIRST_RETRY, LONGEST_RETRY);
                        break;
                    }
                };
                // Heard again, so a later failing waits the least first.
                waited = Duration::ZERO;
                let mut landed = false;
                // A watch let go before says so late, by another watch's
                // word, which isn't this one's.
                for event in events.filter(|event| event.wd == watch) {
                    let gone = EventMask::IGNORED | EventMask::DELETE_SELF | EventMask::MOVE_SELF;
                    if event.mask.intersects(gone) {
                        moved = true;
                    } else if aimed == folder {
                        landed |= event.name.is_some_and(is_items);
                    } else {
                        moved |= nearest(&folder) != aimed;
                    }
                }
                if landed && !moved && !wake() {
                    return;
                }
            }
            // Gone already where the kernel let it go itself.
            let _ = inotify.watches().remove(watch);
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests;
