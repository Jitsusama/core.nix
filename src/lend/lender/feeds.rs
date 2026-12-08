//! The tokens a lender feeds the workers it hands to, beside what it hands
//! them ([`crate::lend::Hands`]): each named in its feeds file with the
//! command that mints it here, such as a forge's token a worker's git
//! reads. A token is minted when none is held, or the one held runs out
//! within [`MINTED_AGAIN_WITHIN`], and is fed only while it stands, as its
//! own `exp` says. One saying no `exp` is fed only where its feed says
//! `every_s`, how often it is minted again, and then for twice that, never
//! for a time made up for it; one whose `exp` isn't whole seconds is
//! refused. Tokens are held in memory alone, never logged, and written on
//! a worker only by [`Folders::write`], which takes away each it wrote
//! once a take-back carries no token or its token runs out.
//!
//! Long because minting, holding and writing a token are one life: what
//! is written on a worker is taken away by the same record that minted it,
//! and splitting them would let one half forget what the other wrote.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write as _;
use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::Deserialize;
use serde_json::json;

use crate::lend::{Fed, Key};

/// How long before a token runs out one is minted in its place: time for
/// a few of the handings said every ten minutes to carry it, and for a
/// mint that fails to be tried again a while. A token lasting less than
/// twice this is minted again halfway through its life instead, so one
/// short-lived is never minted at every hand.
pub const MINTED_AGAIN_WITHIN: i64 = 2 * 60 * 60;

/// How little time left of a token has health say it runs out soon; a
/// quarter of its life for one lasting less than four times this.
pub const WARNED_WITHIN: i64 = 60 * 60;

/// How long a mint that failed waits before it is tried again, in seconds.
const TRIED_AGAIN_AFTER: i64 = 5 * 60;

/// How long a feed's name may be.
const NAME_AT_MOST: usize = 32;

/// The least `every_s` a feed may say, in seconds: how often a lender
/// hands its workers what it feeds, so a token minted again sooner is
/// never carried before the next takes its place.
const EVERY_AT_LEAST: i64 = crate::link::hands::EVERY.as_secs().cast_signed();

/// A feed as its file says it: the command that mints its token, from
/// its program named whole, printing the token alone, and how often one
/// saying no `exp` is minted again.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    command: Vec<String>,
    /// How often a token saying no `exp` of its own is minted again, in
    /// seconds.
    #[serde(default)]
    every_s: Option<i64>,
}

/// The tokens fed beside a lend, as a sealed feeds file names them, read
/// afresh each time they are asked for.
#[derive(Debug)]
pub struct Feeds {
    file: PathBuf,
    declarers: Vec<u32>,
    /// Held while tokens are minted, so two links never mint one twice.
    minting: tokio::sync::Mutex<()>,
    /// What is held of each feed, by its name.
    held: Mutex<BTreeMap<String, Held>>,
    /// Why the file was last not taken, so that is said once a change.
    unread: Mutex<Option<String>>,
}

/// What is held of one feed.
#[derive(Debug, Default)]
struct Held {
    /// Its token, while one was minted, and when it was, in seconds since
    /// the epoch.
    fed: Option<(Fed, i64)>,
    /// When its last mint failed, in seconds since the epoch, and why.
    failed: Option<(i64, String)>,
    /// How often its token is minted again, in seconds, where it said
    /// no `exp` and its feed says `every_s`.
    every: Option<i64>,
}

impl Held {
    /// How long the token held has left at `now`; none where none is held.
    fn left(&self, now: i64) -> Option<i64> {
        self.fed.as_ref().map(|(fed, _)| fed.until - now)
    }

    /// The token held's whole life, from its mint to its end.
    fn life(&self) -> Option<i64> {
        self.fed.as_ref().map(|(fed, minted)| fed.until - minted)
    }
}

impl Feeds {
    /// Feeds as `file` names them, taken only where it is sealed by
    /// `declarers`, as a lend file is, since it names commands this
    /// machine runs. Nothing is read until a token is asked for.
    #[must_use]
    pub fn new(file: PathBuf, declarers: Vec<u32>) -> Self {
        Self {
            file,
            declarers,
            minting: tokio::sync::Mutex::new(()),
            held: Mutex::new(BTreeMap::new()),
            unread: Mutex::new(None),
        }
    }

    /// The feeds file.
    #[must_use]
    pub fn file(&self) -> &Path {
        &self.file
    }

    /// What is fed at `now`, in seconds since the epoch: each feed the
    /// file names, minted first where none is held or the one held runs
    /// out within [`MINTED_AGAIN_WITHIN`], unless a mint failed within
    /// [`TRIED_AGAIN_AFTER`]. A token is fed only while it stands. A file
    /// that can't be taken, as one opened to others' writes a while, mints
    /// nothing and feeds only the tokens held still standing, and this
    /// lender's log says why once a change: so a worker keeps what it was
    /// fed till it runs out, unless none held stands and a take-back
    /// then carries none.
    pub async fn fed(&self, now: i64) -> Vec<Fed> {
        let written = match self.written() {
            Ok(written) => written,
            Err(why) => {
                let mut unread = self.unread.lock().unwrap_or_else(PoisonError::into_inner);
                if unread.as_ref() != Some(&why) {
                    said!(
                        "mycelium: the feeds in {} aren't taken, so none is minted and only \
                         what stands is fed: {why}",
                        self.file.display()
                    );
                }
                *unread = Some(why);
                return self.standing(now);
            }
        };
        self.unread
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let _minting = self.minting.lock().await;
        for (name, feed) in &written {
            if self.due(name, feed.every_s, now) {
                let minted = minted(name, &feed.command, feed.every_s, now).await;
                self.keep(name, minted, now);
            }
        }
        self.held
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|name, _| written.contains_key(name));
        self.standing(now)
    }

    /// Each token held still standing at `now`.
    fn standing(&self, now: i64) -> Vec<Fed> {
        let held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        held.values()
            .filter_map(|one| one.fed.as_ref().map(|(fed, _)| fed.clone()))
            .filter(|fed| fed.until > now)
            .collect()
    }

    /// How the feeds stand at `now`, as the daemon interface's `health`
    /// names a source, the file read afresh: `refused` with why while the
    /// file isn't taken, a token held runs out soon (within
    /// [`WARNED_WITHIN`], or a quarter of its life), or a mint failed with
    /// none standing, and `answering` otherwise, with when each token held
    /// runs out. A feed not minted yet, since no worker was handed one,
    /// stands as answering.
    #[must_use]
    pub fn health(&self, now: i64) -> serde_json::Value {
        let written = self.written();
        let mut why = written
            .as_ref()
            .err()
            .map(|why| format!("its file isn't taken: {why}"));
        let held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let mut said = serde_json::Map::new();
        let named = |name: &String| {
            written
                .as_ref()
                .is_ok_and(|written| written.contains_key(name))
        };
        for (name, one) in held.iter().filter(|(name, _)| named(name)) {
            let left = one.left(now);
            let warned = one
                .life()
                .map_or(WARNED_WITHIN, |life| WARNED_WITHIN.min(life / 4));
            let failing = one.failed.as_ref().map_or_else(String::new, |(_, failed)| {
                format!(", and its mint failed: {failed}")
            });
            match (left, &one.failed) {
                (Some(left), _) if left <= 0 => {
                    why.get_or_insert_with(|| format!("{name} has run out{failing}"));
                }
                (Some(left), _) if left < warned => {
                    why.get_or_insert_with(|| format!("{name} runs out within {left} s{failing}"));
                }
                (None, Some((_, failed))) => {
                    why.get_or_insert_with(|| format!("{name} can't be minted: {failed}"));
                }
                _ => {}
            }
            let until = one.fed.as_ref().map(|(fed, _)| fed.until);
            said.insert(name.clone(), json!({"until": until, "left_s": left}));
        }
        let file = self.file.display().to_string();
        match why {
            Some(why) => json!({
                "name": "feeds", "file": file, "state": "refused", "why": why, "feeds": said
            }),
            None => json!({"name": "feeds", "file": file, "state": "answering", "feeds": said}),
        }
    }

    /// Whether `name` is minted at `now`: none is held, or the one held
    /// runs out within [`MINTED_AGAIN_WITHIN`], or half its life where
    /// that is less, or was minted `every` ago, its feed's `every_s` as the
    /// file says it now, where it said no `exp`, and no mint failed within
    /// [`TRIED_AGAIN_AFTER`].
    fn due(&self, name: &str, every: Option<i64>, now: i64) -> bool {
        let held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(one) = held.get(name) else {
            return true;
        };
        let again = one.life().map_or(MINTED_AGAIN_WITHIN, |life| {
            MINTED_AGAIN_WITHIN.min(life / 2)
        });
        let runs_short = match (every.filter(|_| one.every.is_some()), &one.fed) {
            (Some(every), Some((_, minted))) => now - minted >= every,
            _ => one.left(now).is_none_or(|left| left < again),
        };
        let rested = one
            .failed
            .as_ref()
            .is_none_or(|(at, _)| now - at >= TRIED_AGAIN_AFTER);
        runs_short && rested
    }

    /// Keeps what minting `name` at `now` gave, saying in the log when a
    /// token is minted, and why a mint failed once a change, never the
    /// token. A failed mint leaves the token held standing.
    fn keep(&self, name: &str, minted: Result<(Fed, Option<i64>), String>, now: i64) {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let one = held.entry(name.to_owned()).or_default();
        match minted {
            Ok((fed, every)) => {
                said!(
                    "mycelium: minted the {name} feed, which runs out at {}",
                    stamp(fed.until)
                );
                one.fed = Some((fed, now));
                one.failed = None;
                one.every = every;
            }
            Err(why) => {
                if one.failed.as_ref().is_none_or(|(_, said)| *said != why) {
                    said!("mycelium: the {name} feed couldn't be minted: {why}");
                }
                one.failed = Some((now, why));
            }
        }
    }

    /// The feeds the file names, where it is sealed, a plain file, and
    /// names each feed as a file may be named, with a program named whole
    /// and any `every_s` at least [`EVERY_AT_LEAST`].
    fn written(&self) -> Result<BTreeMap<String, Written>, String> {
        crate::declared::sealed(&self.file, &self.declarers)?;
        let text = super::plain_file::read(&self.file).map_err(|error| error.to_string())?;
        let written: BTreeMap<String, Written> = serde_json::from_slice(&text)
            .map_err(|error| super::unparsed_as(&error, "a feeds file"))?;
        for (name, feed) in &written {
            if !fits(name) {
                return Err(format!("the feed {name:?} isn't named as a file may be"));
            }
            if let Some(every) = feed.every_s
                && every < EVERY_AT_LEAST
            {
                return Err(format!(
                    "the feed {name} says every_s {every}, below {EVERY_AT_LEAST}, how often \
                     a hand carries it"
                ));
            }
            let whole = feed
                .command
                .first()
                .is_some_and(|program| Path::new(program).is_absolute());
            if !whole {
                return Err(format!("the feed {name} names no program whole to mint it"));
            }
        }
        Ok(written)
    }
}

/// Whether `name` may name a feed, and so the file a worker writes it to:
/// lower-case letters, digits and hyphens, at most [`NAME_AT_MOST`], and
/// beginning with a letter, so it never climbs out of its folder or hides.
#[must_use]
pub fn fits(name: &str) -> bool {
    let fitting = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
    name.len() <= NAME_AT_MOST
        && name.starts_with(|first: char| first.is_ascii_lowercase())
        && name.bytes().all(fitting)
}

/// The token `command` mints for `name` at `now`, standing until its own
/// `exp`, or for twice `every`, in seconds, where it says none, with that
/// `every` it is minted again by then; why not, saying nothing of what it
/// printed.
async fn minted(
    name: &str,
    command: &[String],
    every: Option<i64>,
    now: i64,
) -> Result<(Fed, Option<i64>), String> {
    let token = super::printed(command).await?;
    let (until, every) = match (runs_out(&token)?, every) {
        (Some(until), _) => (until, None),
        (None, Some(every)) => (now.saturating_add(every.saturating_mul(2)), Some(every)),
        (None, None) => return Err("its token says no exp, nor its feed every_s".to_owned()),
    };
    if until <= now {
        return Err(format!("its token ran out at {}", stamp(until)));
    }
    let fed = Fed {
        name: name.to_owned(),
        token: Key(token),
        until,
    };
    Ok((fed, every))
}

/// When `token`, a JSON web token, runs out, as its claims' `exp` says,
/// in whole seconds since the epoch; none where it isn't one or says no
/// `exp`. Its signature isn't checked, since only its maker reads it.
///
/// # Errors
///
/// Where it says an `exp` that isn't whole seconds, which is never taken
/// for none, so its feed's `every_s` never stands in for it.
fn runs_out(token: &str) -> Result<Option<i64>, String> {
    let mut parts = token.split('.');
    let (Some(_), Some(claims), Some(_), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Ok(None);
    };
    let Some(claimed) = URL_SAFE_NO_PAD
        .decode(claims.trim_end_matches('='))
        .ok()
        .and_then(|decoded| serde_json::from_slice::<serde_json::Value>(&decoded).ok())
    else {
        return Ok(None);
    };
    match claimed.get("exp") {
        None => Ok(None),
        Some(exp) => exp
            .as_i64()
            .map(Some)
            .ok_or_else(|| "its token's exp isn't whole seconds".to_owned()),
    }
}

/// `second` as a time, or the number itself where it is past any.
fn stamp(second: i64) -> String {
    jiff::Timestamp::from_second(second).map_or_else(|_| second.to_string(), |at| at.to_string())
}

/// The hidden file in each feeds folder that records what this node wrote
/// there, so it takes away only what it wrote.
pub const RECORD: &str = ".mycelium-feeds.json";

/// What a hand says of the feeds: those it feeds, a budget or a
/// take-back alike, or that the lend is taken back and none is fed,
/// which ends every one.
#[derive(Debug, Clone, Copy)]
pub enum Hand<'a> {
    /// The feeds the hand carries.
    Feeds(&'a [Fed]),
    /// The lend is taken back and nothing is fed, as a cut sends.
    TakenBack,
}

impl<'a> Hand<'a> {
    /// The feeds the hand carries, none where it is taken back.
    const fn fed(self) -> &'a [Fed] {
        match self {
            Self::Feeds(fed) => fed,
            Self::TakenBack => &[],
        }
    }
}

/// The folders a worker writes its feeds into: one for each feed named,
/// so a program let read one feed reads no other, and one for every other.
/// Each keeps a hidden [`RECORD`] of what this node wrote there, and only
/// what it records is ever taken away, so another's files beside its own,
/// or one there before it, are left as they are.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Folders {
    /// The folder for every feed not named.
    all: Option<PathBuf>,
    /// Each named feed's own folder.
    named: BTreeMap<String, PathBuf>,
}

impl From<PathBuf> for Folders {
    fn from(folder: PathBuf) -> Self {
        Self {
            all: Some(folder),
            named: BTreeMap::new(),
        }
    }
}

impl Folders {
    /// The folders `given` says, each `NAME=DIR`, the folder of the feed
    /// `NAME`, where `NAME` is named as a feed may be, else `DIR`, the one
    /// for every other.
    ///
    /// # Errors
    ///
    /// Where one is empty, names no folder or a feed as none may be named,
    /// two are for every other feed, two are for one feed, or one folder
    /// is given twice, since a program let read it would read both.
    pub fn parse(given: &[String]) -> Result<Self, String> {
        let mut folders = Self::default();
        for one in given {
            // A folder for every feed may hold `=` where a `/` comes first.
            match one.split_once('=').filter(|(name, _)| !name.contains('/')) {
                Some((name, _)) if !fits(name) => {
                    return Err(format!("{one} names a feed as none may be named"));
                }
                Some((name, "")) => return Err(format!("{one} gives the {name} feed no folder")),
                Some((name, folder)) => {
                    if folders
                        .named
                        .insert(name.to_owned(), PathBuf::from(folder))
                        .is_some()
                    {
                        return Err(format!("the {name} feed is given two folders"));
                    }
                }
                None if one.is_empty() => return Err("a feeds folder can't be empty".to_owned()),
                None => {
                    if folders.all.replace(PathBuf::from(one)).is_some() {
                        return Err("two folders are given for every feed not named".to_owned());
                    }
                }
            }
        }
        let mut seen = std::collections::BTreeSet::new();
        if let Some(twice) = folders.each().find(|folder| !seen.insert(*folder)) {
            return Err(format!(
                "{} is given for two feeds, so a program let read one would read the other",
                twice.display()
            ));
        }
        Ok(folders)
    }

    /// Each folder given, the one for every feed first.
    fn each(&self) -> impl Iterator<Item = &Path> {
        self.all
            .iter()
            .chain(self.named.values())
            .map(PathBuf::as_path)
    }

    /// The folder the feed `name` goes into, if any does.
    fn of(&self, name: &str) -> Option<&Path> {
        self.named
            .get(name)
            .or(self.all.as_ref())
            .map(PathBuf::as_path)
    }

    /// Writes each feed `hand` carries standing at `now` into its folder,
    /// as a file of its name readable by the folder's group, through a
    /// file beside it renamed into place, so a reader never meets half a
    /// token. Each is recorded before it is put in place, so nothing this
    /// node writes is out of its reach to take away, and none is written
    /// where it can't be recorded. A token already written for that group
    /// is left as it is. A feed named as no file may be, or one run out,
    /// is passed over. Then each feed recorded is taken away, with what a
    /// write left beside it, where the hand is taken back, the feed now
    /// goes into another folder, or its token ran out: a feed a hand
    /// lacks, as one from a lender whose file or mint failed, is left till
    /// then. A folder or a link never is. One that can't be written or
    /// taken away never stops the rest.
    #[must_use]
    pub fn write(&self, hand: Hand<'_>, now: i64) -> Wrote {
        let mut wrote = Wrote::default();
        let standing: Vec<&Fed> = hand
            .fed()
            .iter()
            .filter(|one| fits(&one.name) && one.until > now)
            .collect();
        let mut records = BTreeMap::new();
        for folder in self.each() {
            match record_of(folder) {
                Ok(record) => {
                    records.insert(folder.to_owned(), record);
                }
                Err(why) => wrote.failed.push(why),
            }
        }
        let read = records.clone();
        for one in &standing {
            if let Some(folder) = self.of(&one.name)
                && let Some(record) = records.get_mut(folder)
            {
                record.insert(one.name.clone(), one.until);
            }
        }
        recorded_where_changed(&mut records, &read, &mut wrote);
        for one in &standing {
            self.write_one(one, &records, &mut wrote);
        }
        let before = records.clone();
        let taken_back = matches!(hand, Hand::TakenBack);
        for (folder, record) in &mut records {
            record.retain(|name, until| {
                let ended = if taken_back {
                    Ended::TakenBack
                } else if standing.iter().any(|one| one.name == *name) {
                    if self.of(name) == Some(folder.as_path()) {
                        return true;
                    }
                    Ended::Moved
                } else if *until <= now {
                    Ended::RanOut
                } else {
                    return true;
                };
                match taken_away_with_beside(folder, name) {
                    Ok(was) => {
                        if was {
                            wrote.removed.push((name.clone(), folder.clone(), ended));
                        }
                        false
                    }
                    Err(why) => {
                        wrote.failed.push(why);
                        true
                    }
                }
            });
        }
        recorded_where_changed(&mut records, &before, &mut wrote);
        wrote
    }

    /// Writes `one` into its folder, where `records` holds that folder's
    /// record, saying in `wrote` what it did.
    fn write_one(&self, one: &Fed, records: &BTreeMap<PathBuf, Record>, wrote: &mut Wrote) {
        let Some(folder) = self.of(&one.name) else {
            wrote
                .failed
                .push(format!("no --feeds-dir takes the {} feed", one.name));
            return;
        };
        if !records.contains_key(folder) {
            wrote.failed.push(format!(
                "the {} feed isn't written into {}, as what this node writes there can't be \
                 recorded",
                one.name,
                folder.display()
            ));
            return;
        }
        match group_of(folder).and_then(|group| written_one(folder, group, one)) {
            Ok(true) => wrote
                .written
                .push((one.name.clone(), folder.to_owned(), one.until)),
            Ok(false) => {}
            Err(why) => wrote.failed.push(why),
        }
    }
}

/// What this node wrote into one folder: each feed's name, and when the
/// token written for it runs out, in seconds since the epoch.
type Record = BTreeMap<String, i64>;

/// Why a feed written was taken away.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    /// A take-back carried no token, as where the lender cut this
    /// machine off, names it in no lend, names it whole while its name
    /// is only said, feeds nothing or holds no token standing, or
    /// where the link it came by feeds this end nothing. One that
    /// carries a token ends none.
    TakenBack,
    /// It goes into another folder now.
    Moved,
    /// Its token ran out.
    RanOut,
}

/// What `folder`'s [`RECORD`] says this node wrote there, none where it
/// has none; a name no feed may have is passed over, so a record never
/// reaches out of its folder.
fn record_of(folder: &Path) -> Result<Record, String> {
    let file = folder.join(RECORD);
    let mut record: Record = match super::plain_file::read(&file) {
        Ok(text) => serde_json::from_slice(&text)
            .map_err(|error| format!("{} can't be read: {error}", file.display()))?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Record::new(),
        Err(error) => return Err(format!("{} can't be read: {error}", file.display())),
    };
    record.retain(|name, _| fits(name));
    Ok(record)
}

/// Writes `record` as `folder`'s, readable by this node alone, through a
/// file beside it renamed into place, so it is never half written; takes
/// it away where it names nothing.
fn recorded(folder: &Path, record: &Record) -> Result<(), String> {
    let file = folder.join(RECORD);
    if record.is_empty() {
        taken_away(&file)?;
        return Ok(());
    }
    let beside = folder.join(format!("{RECORD}.new"));
    let text = serde_json::to_vec(record).map_err(|error| error.to_string())?;
    let _ = fs::remove_file(&beside);
    let written = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&beside)
        .and_then(|mut opened| opened.write_all(&text).and_then(|()| opened.sync_all()))
        .and_then(|()| fs::rename(&beside, &file));
    written.map_err(|error| {
        let _ = fs::remove_file(&beside);
        format!("{} can't be written: {error}", file.display())
    })
}

/// Writes each of `records` that isn't as it was `read`, letting go of
/// each that can't be written, so nothing is put where it isn't recorded.
fn recorded_where_changed(
    records: &mut BTreeMap<PathBuf, Record>,
    read: &BTreeMap<PathBuf, Record>,
    wrote: &mut Wrote,
) {
    records.retain(|folder, record| {
        if read.get(folder) == Some(record) {
            return true;
        }
        match recorded(folder, record) {
            Ok(()) => true,
            Err(why) => {
                wrote.failed.push(why);
                false
            }
        }
    });
}

/// Takes away the feed `name` in `folder`, and what a write of it left
/// beside it; whether either was there.
fn taken_away_with_beside(folder: &Path, name: &str) -> Result<bool, String> {
    let was = taken_away(&folder.join(name))?;
    Ok(taken_away(&folder.join(format!(".{name}.new")))? || was)
}

/// What writing a hand's feeds did, by each feed's name and folder.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Wrote {
    /// Each feed written anew, with when its token runs out.
    pub written: Vec<(String, PathBuf, i64)>,
    /// Each feed's file taken away, and why.
    pub removed: Vec<(String, PathBuf, Ended)>,
    /// Why each that isn't written or taken away isn't.
    pub failed: Vec<String>,
}

impl Wrote {
    /// The log's line for each feed written or taken away, by its name
    /// and folder, never its token.
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        let written = self.written.iter().map(|(name, folder, until)| {
            format!(
                "mycelium: the {name} feed is written into {}, standing until {}",
                folder.display(),
                stamp(*until)
            )
        });
        let removed = self.removed.iter().map(|(name, folder, ended)| {
            let why = match ended {
                Ended::TakenBack => "a take-back fed this machine nothing",
                Ended::Moved => "it goes into a folder of its own now",
                Ended::RanOut => "its token ran out",
            };
            format!(
                "mycelium: the {name} feed is taken away from {}, as {why}",
                folder.display()
            )
        });
        written.chain(removed).collect()
    }
}

/// Where a worker writes the tokens the machine it borrows from feeds it,
/// saying in the log why they can't be written once a change.
#[derive(Debug)]
pub struct Writing {
    /// The folders, where the node was given any.
    folders: Option<Folders>,
    /// Why the last tokens fed weren't written, if they weren't; held
    /// while they are written, so two hands never write at once.
    unwritten: Mutex<Option<String>>,
}

impl Writing {
    /// Writing into `folders`, which the node never makes, since only
    /// their maker can give each the group its readers share.
    #[must_use]
    pub fn to(folders: impl Into<Folders>) -> Self {
        Self {
            folders: Some(folders.into()),
            unwritten: Mutex::new(None),
        }
    }

    /// Writing nowhere, for a node given no folder, which says so in its
    /// log once it is fed, rather than dropping what it is fed unsaid.
    #[must_use]
    pub fn nowhere() -> Self {
        Self {
            folders: None,
            unwritten: Mutex::new(None),
        }
    }

    /// Writes what `hand` feeds at `now`, as [`Folders::write`] does,
    /// saying each feed written or taken away in the log. So a take-back
    /// that feeds nothing, as one to a machine cut off, takes away every
    /// feed written, and a hand lacking a feed leaves it till its token
    /// runs out.
    pub fn take(&self, hand: Hand<'_>, now: i64) {
        let mut unwritten = self
            .unwritten
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let why = match &self.folders {
            Some(folders) => written_saying(folders, hand, now),
            None if hand.fed().is_empty() => return,
            None => Some("this node was given no --feeds-dir".to_owned()),
        };
        match (&why, unwritten.as_ref()) {
            (Some(why), said) if said != Some(why) => {
                said!("mycelium: what this machine is fed isn't all written or taken away: {why}");
            }
            (None, Some(_)) => said!("mycelium: what this machine is fed is written again"),
            _ => {}
        }
        *unwritten = why;
    }

    /// Takes away each feed written whose token ran out by `now`, as a
    /// worker does each minute, so one its lender no longer reaches keeps
    /// no token past its end. Why it can't is said once a change, as for
    /// a hand, and a lapse never says what a hand failed to write is
    /// written again.
    pub fn lapse(&self, now: i64) {
        let Some(folders) = &self.folders else {
            return;
        };
        let mut unwritten = self
            .unwritten
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(why) = written_saying(folders, Hand::Feeds(&[]), now)
            && unwritten.as_ref() != Some(&why)
        {
            said!("mycelium: what this machine was fed isn't taken away: {why}");
            *unwritten = Some(why);
        }
    }
}

/// Writes what `hand` feeds at `now` into `folders`, saying each feed
/// written or taken away in the log; why any wasn't, if any wasn't.
fn written_saying(folders: &Folders, hand: Hand<'_>, now: i64) -> Option<String> {
    let wrote = folders.write(hand, now);
    for line in wrote.lines() {
        crate::lines::say(&line);
    }
    Some(wrote.failed.join("; ")).filter(|why| !why.is_empty())
}

/// Writes what `hand` feeds at `now` with `folder` the one for every feed, as
/// [`Folders::write`] does. A token that can't be written, or would take
/// a group other than the folder's, so the folder's readers couldn't read
/// it, is said in what it returns: the folder needs its set-group bit, as
/// `2750` gives it, and without it nothing is put in place.
#[must_use]
pub fn write(folder: &Path, hand: Hand<'_>, now: i64) -> Wrote {
    Folders::from(folder.to_owned()).write(hand, now)
}

/// Writes each of `fed` standing at `now` into `folder` for the readers
/// of `group`, taking nothing away: the tests' way to name a group other
/// than the folder's, which [`Folders::write`] never does.
#[cfg(test)]
pub(super) fn write_for(folder: &Path, group: u32, fed: &[Fed], now: i64) -> Wrote {
    let failed: Vec<String> = fed
        .iter()
        .filter(|one| fits(&one.name) && one.until > now)
        .filter_map(|one| written_one(folder, group, one).err())
        .collect();
    Wrote {
        failed,
        ..Wrote::default()
    }
}

/// The group `folder` gives what is made in it.
fn group_of(folder: &Path) -> Result<u32, String> {
    fs::metadata(folder)
        .map(|metadata| metadata.gid())
        .map_err(|error| format!("{} can't be looked at: {error}", folder.display()))
}

/// Takes away `file` where it is a plain file; whether it was there.
fn taken_away(file: &Path) -> Result<bool, String> {
    let gone = match fs::symlink_metadata(file) {
        Ok(found) if found.is_file() => fs::remove_file(file),
        Ok(_) => return Ok(false),
        Err(error) => Err(error),
    };
    match gone {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("{} can't be taken away: {error}", file.display())),
    }
}

/// Writes `one` into `folder` for the readers of `group`, leaving nothing
/// beside it where it can't; whether it wrote it, rather than finding it
/// written.
fn written_one(folder: &Path, group: u32, one: &Fed) -> Result<bool, String> {
    let file = folder.join(&one.name);
    let held = fs::metadata(&file).is_ok_and(|held| held.gid() == group)
        && super::plain_file::read(&file).is_ok_and(|held| held == one.token.0.as_bytes());
    if held {
        return Ok(false);
    }
    // Hidden, as no feed's name is, so it never takes a feed's place.
    let beside = folder.join(format!(".{}.new", one.name));
    let written = written_beside(&beside, one.token.0.as_bytes()).and_then(|mine| {
        if mine == group {
            fs::rename(&beside, &file)
                .map(|()| true)
                .map_err(|error| error.to_string())
        } else {
            Err(format!(
                "it would take the group {mine}, not its folder's, {group}, so the folder's \
                 readers couldn't read it; give the folder its set-group bit"
            ))
        }
    });
    written.map_err(|why| {
        let _ = fs::remove_file(&beside);
        format!("{} can't be written: {why}", file.display())
    })
}

/// Writes `token` alone to `file`, made anew, readable by its owner and
/// group alone; the group it took.
fn written_beside(file: &Path, token: &[u8]) -> Result<u32, String> {
    let _ = fs::remove_file(file);
    let mut opened = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o640)
        .open(file)
        .map_err(|error| error.to_string())?;
    // Set after opening, since the process's mask may have taken the
    // group's read away.
    opened
        .set_permissions(fs::Permissions::from_mode(0o640))
        .and_then(|()| opened.write_all(token))
        .and_then(|()| opened.sync_all())
        .map_err(|error| error.to_string())?;
    opened
        .metadata()
        .map(|made| made.gid())
        .map_err(|error| error.to_string())
}
