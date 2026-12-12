//! The tokens a worker is fed by the machine it borrows from, written
//! where its programs read them: the folders it was given for them, one
//! for each feed named and one for every other, each token a file of its
//! feed's name put in place whole, and the record kept beside them of
//! what this node wrote, by which alone a token is taken away once a
//! take-back carries none, its feed goes into another folder or it runs
//! out.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write as _;
use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use crate::lend::Fed;

use super::feeds::{fits, stamp};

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
    let mut record: Record = match crate::plain_file::read(&file) {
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
        && crate::plain_file::read(&file).is_ok_and(|held| held == one.token.0.as_bytes());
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
