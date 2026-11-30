//! The tokens a lender feeds the workers it hands to, beside what it hands
//! them ([`crate::lend::Hands`]): each named in its feeds file with the
//! command that mints it here, such as a forge's token a worker's git
//! reads. A token is minted when none is held, or the one held runs out
//! within [`MINTED_AGAIN_WITHIN`], and is fed only while it stands, as its
//! own `exp` says. One whose `exp` can't be read is never fed, since a time
//! made up for it would have health say it stands when it doesn't.
//! Tokens are held in memory alone, never logged, and written on a worker
//! only by [`write`].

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
/// mint that fails to be tried again a while.
pub const MINTED_AGAIN_WITHIN: i64 = 2 * 60 * 60;

/// How little time left of a token has health say it runs out soon.
pub const WARNED_WITHIN: i64 = 60 * 60;

/// How long a mint that failed waits before it is tried again, in seconds.
const TRIED_AGAIN_AFTER: i64 = 5 * 60;

/// How long a feed's name may be.
const NAME_AT_MOST: usize = 32;

/// A feed as its file says it: the command that mints its token, from
/// its program named whole, printing the token alone.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    command: Vec<String>,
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
    /// Its token, while one was minted.
    fed: Option<Fed>,
    /// When its last mint failed, in seconds since the epoch, and why.
    failed: Option<(i64, String)>,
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
    /// that can't be taken feeds nothing, as a worker's written tokens run
    /// out on their own, and says why in the log once a change.
    pub async fn fed(&self, now: i64) -> Vec<Fed> {
        let written = match self.written() {
            Ok(written) => written,
            Err(why) => {
                let mut unread = self.unread.lock().unwrap_or_else(PoisonError::into_inner);
                if unread.as_ref() != Some(&why) {
                    eprintln!(
                        "mycelium: the feeds in {} aren't taken, so none is fed: {why}",
                        self.file.display()
                    );
                }
                *unread = Some(why);
                return Vec::new();
            }
        };
        self.unread
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let _minting = self.minting.lock().await;
        for (name, feed) in &written {
            if self.due(name, now) {
                let minted = minted(name, &feed.command, now).await;
                self.keep(name, minted, now);
            }
        }
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        held.retain(|name, _| written.contains_key(name));
        held.values()
            .filter_map(|one| one.fed.clone())
            .filter(|fed| fed.until > now)
            .collect()
    }

    /// How the feeds stand at `now`, as the daemon interface's `health`
    /// names a source: `refused` with why while the file wasn't taken
    /// when last read, a token held runs out within [`WARNED_WITHIN`], or
    /// a mint failed with none standing, and `answering` otherwise, with
    /// when each token held runs out. Only what was last read is told: a
    /// feed not minted yet, since no worker was handed one, stands as
    /// answering.
    #[must_use]
    pub fn health(&self, now: i64) -> serde_json::Value {
        let mut why = self
            .unread
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .map(|why| format!("its file isn't taken: {why}"));
        let held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let mut said = serde_json::Map::new();
        for (name, one) in held.iter() {
            let left = one.fed.as_ref().map(|fed| fed.until - now);
            match (left, &one.failed) {
                (Some(left), _) if left <= 0 => {
                    why.get_or_insert_with(|| format!("{name} has run out"));
                }
                (Some(left), _) if left < WARNED_WITHIN => {
                    why.get_or_insert_with(|| format!("{name} runs out within the hour"));
                }
                (None, Some((_, failed))) => {
                    why.get_or_insert_with(|| format!("{name} can't be minted: {failed}"));
                }
                _ => {}
            }
            let until = one.fed.as_ref().map(|fed| fed.until);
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
    /// runs out within [`MINTED_AGAIN_WITHIN`], and no mint failed within
    /// [`TRIED_AGAIN_AFTER`].
    fn due(&self, name: &str, now: i64) -> bool {
        let held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(one) = held.get(name) else {
            return true;
        };
        let runs_short = one
            .fed
            .as_ref()
            .is_none_or(|fed| fed.until - now < MINTED_AGAIN_WITHIN);
        let rested = one
            .failed
            .as_ref()
            .is_none_or(|(at, _)| now - at >= TRIED_AGAIN_AFTER);
        runs_short && rested
    }

    /// Keeps what minting `name` at `now` gave, saying in the log when a
    /// token is minted, and why a mint failed once a change, never the
    /// token. A failed mint leaves the token held standing.
    fn keep(&self, name: &str, minted: Result<Fed, String>, now: i64) {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let one = held.entry(name.to_owned()).or_default();
        match minted {
            Ok(fed) => {
                eprintln!(
                    "mycelium: minted the {name} feed, which runs out at {}",
                    stamp(fed.until)
                );
                one.fed = Some(fed);
                one.failed = None;
            }
            Err(why) => {
                if one.failed.as_ref().is_none_or(|(_, said)| *said != why) {
                    eprintln!("mycelium: the {name} feed couldn't be minted: {why}");
                }
                one.failed = Some((now, why));
            }
        }
    }

    /// The feeds the file names, where it is sealed, a plain file, and
    /// names each feed as a file may be named and with a program named
    /// whole.
    fn written(&self) -> Result<BTreeMap<String, Written>, String> {
        crate::declared::sealed(&self.file, &self.declarers)?;
        let text = super::plain_file::read(&self.file).map_err(|error| error.to_string())?;
        let written: BTreeMap<String, Written> = serde_json::from_slice(&text)
            .map_err(|error| super::unparsed_as(&error, "a feeds file"))?;
        for (name, feed) in &written {
            if !fits(name) {
                return Err(format!("the feed {name:?} isn't named as a file may be"));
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
/// `exp`; why not, saying nothing of what it printed.
async fn minted(name: &str, command: &[String], now: i64) -> Result<Fed, String> {
    let token = super::printed(command)
        .await
        .ok_or_else(|| "its command printed no token in time".to_owned())?;
    let until = runs_out(&token).ok_or_else(|| "its token says no exp".to_owned())?;
    if until <= now {
        return Err(format!("its token ran out at {}", stamp(until)));
    }
    Ok(Fed {
        name: name.to_owned(),
        token: Key(token),
        until,
    })
}

/// When `token`, a JSON web token, runs out, as its claims' `exp` says,
/// in whole seconds since the epoch; none where it isn't one or says no
/// `exp`. Its signature isn't checked, since only its maker reads it.
fn runs_out(token: &str) -> Option<i64> {
    let mut parts = token.split('.');
    let (Some(_), Some(claims), Some(_), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return None;
    };
    let decoded = URL_SAFE_NO_PAD.decode(claims.trim_end_matches('=')).ok()?;
    serde_json::from_slice::<serde_json::Value>(&decoded)
        .ok()?
        .get("exp")?
        .as_i64()
}

/// `second` as a time, or the number itself where it is past any.
fn stamp(second: i64) -> String {
    jiff::Timestamp::from_second(second).map_or_else(|_| second.to_string(), |at| at.to_string())
}

/// Where a worker writes the tokens the machine it borrows from feeds it,
/// saying in the log why they can't be written once a change.
#[derive(Debug)]
pub struct Writing {
    folder: PathBuf,
    /// Why the last tokens fed weren't written, if they weren't.
    unwritten: Mutex<Option<String>>,
}

impl Writing {
    /// Writing into `folder`, which the node never makes, since only its
    /// maker can give it the group its readers share.
    #[must_use]
    pub fn to(folder: PathBuf) -> Self {
        Self {
            folder,
            unwritten: Mutex::new(None),
        }
    }

    /// Writes what is `fed` at `now`, as [`write`] does. Nothing fed
    /// writes nothing, as from a maker feeding none, and leaves what was
    /// written to run out.
    pub fn take(&self, fed: &[Fed], now: i64) {
        if fed.is_empty() {
            return;
        }
        let why = write(&self.folder, fed, now).err();
        let mut unwritten = self
            .unwritten
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        match (&why, unwritten.as_ref()) {
            (Some(why), said) if said != Some(why) => {
                eprintln!("mycelium: what this machine is fed isn't written: {why}");
            }
            (None, Some(_)) => eprintln!("mycelium: what this machine is fed is written again"),
            _ => {}
        }
        *unwritten = why;
    }
}

/// Writes each of `fed` standing at `now` into `folder`, as a file of its
/// name readable by the folder's group, through a file beside it renamed
/// into place, so a reader never meets half a token. A token already
/// written is left as it is. A feed named as no file may be, or one run
/// out, is passed over, and one fed no more is left to run out.
///
/// # Errors
///
/// When a token can't be written, or is written to a group other than
/// the folder's, so the folder's readers can't read it: the folder needs
/// its set-group bit for that, as `2750` gives it.
pub fn write(folder: &Path, fed: &[Fed], now: i64) -> Result<(), String> {
    let group = fs::metadata(folder)
        .map_err(|error| format!("{} can't be looked at: {error}", folder.display()))?
        .gid();
    for one in fed.iter().filter(|one| fits(&one.name) && one.until > now) {
        let file = folder.join(&one.name);
        if fs::read(&file).is_ok_and(|held| held == one.token.0.as_bytes()) {
            continue;
        }
        let beside = folder.join(format!("{}.new", one.name));
        let written = written_beside(&beside, one.token.0.as_bytes())
            .and_then(|()| fs::rename(&beside, &file));
        written.map_err(|error| format!("{} can't be written: {error}", file.display()))?;
        let mine = fs::metadata(&file)
            .map_err(|error| error.to_string())?
            .gid();
        if mine != group {
            return Err(format!(
                "{} is written to the group {mine}, not its folder's, {group}, so the folder's \
                 readers can't read it; give the folder its set-group bit",
                file.display()
            ));
        }
    }
    Ok(())
}

/// Writes `token` alone to `file`, made anew, readable by its owner and
/// group alone.
fn written_beside(file: &Path, token: &[u8]) -> std::io::Result<()> {
    let _ = fs::remove_file(file);
    let mut opened = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o640)
        .open(file)?;
    // Set after opening, since the process's mask may have taken the
    // group's read away.
    opened.set_permissions(fs::Permissions::from_mode(0o640))?;
    opened.write_all(token)?;
    opened.sync_all()
}
