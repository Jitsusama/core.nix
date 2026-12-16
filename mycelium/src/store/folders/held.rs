//! The record of what was held back from a machine, as the claims
//! folder keeps it: read, and written.
//!
//! What a record says and why it is shaped so is
//! [`crate::store::held_back`]'s to say. Here are its two files, the
//! hour's and what is older, and what becomes of one that can't be
//! read. A file of what is older that can't be read is said by its
//! name and the hour's record is read without it. A record of no
//! shape is said and taken as empty. One whose hour's messages
//! can't be listed answers what could be, is said, and stands until
//! it is read: a keep reads it first and writes what it held with
//! what the link holds, and where its hour can't be listed yet
//! only names what the link holds beside it, so neither the hour
//! nor what a link came to hold since is lost, and no keep waits
//! on a fault to clear. One whose own file can't be opened, for a
//! cause that may pass, stands too, and there a keep writes
//! nothing, since it can't know what it would write over. Where
//! it is the file of what is older that can't be opened so, the
//! record stands as one unlisted does, and while it stands that
//! file is written over by none until a keep has read it, or
//! until keeps have found it shut for [`SHUT_FOR`]: a file that
//! never opens, as one of another owner or mode doesn't, is then
//! taken as none, said, and written over, so no record stands
//! for good.
//!
//! When a keep first found it shut, and when one last did, are
//! kept in a file beside it ([`HELD_SHUT`]), so the hour is one
//! by the clock whichever process keeps: a count of keeps was
//! none, since a link keeps only as what it holds moves and as it
//! ends, sixty links that redialled spent it in minutes, and a
//! node started again, or a link that is a process of its own,
//! began it anew (council 000145). A link whose holds don't move
//! makes no keep, and a node that isn't running makes none, so a
//! keep that finds the file shut more than that hour after the
//! last that did is the first again: none looked between, and
//! two wants of descriptors a start apart are not one that
//! lasted (council 000147). Keeps so far apart would stand it
//! for good, so it is given up too once keeps have found it
//! shut for [`SHUT_AT_MOST`], with none that read it between:
//! by then it names nothing a link would judge again (council
//! 000148).
//!
//! The hour's record is written whole only where a line of what
//! moved in it can't be added beside it ([`lines`]): a keep that
//! only names what its link holds beside a record that stands
//! writes it whole.

use std::collections::BTreeSet;
use std::fs;
use std::io;

use serde_json::Value;

use super::{Folders, HELD_LONG, fails_for_the_file, read_plain, safe, sent_since, write_whole};
use crate::store::held_back::{Hour, Late, Record};

mod lines;

/// How long a file of what is older may be found shut while its
/// record stands for it, in milliseconds, from the keep that first
/// found it so: an hour. A want of descriptors or a disk too busy
/// passes within that, and what doesn't is mended only by writing
/// the file again. It is also the longest that may pass between
/// two keeps that find it shut for the hour to run on.
const SHUT_FOR: i64 = 60 * 60 * 1000;

/// How long a file of what is older may be found shut at most,
/// in milliseconds, however far apart the keeps that find it so:
/// the mesh's own week. A link reaches no further back, so by then
/// every message the file names is one a keep lets go, and giving
/// it up loses nothing.
const SHUT_AT_MOST: i64 = 7 * 24 * SHUT_FOR;

/// What ends the name of the file that says when a machine's file
/// of what is older was found shut: three times in milliseconds
/// since the epoch, the first keep to find it so since it was last
/// read, the first of the keeps that came within [`SHUT_FOR`] of
/// one another since, and the last. It is there only while that
/// file's record stands for it.
const HELD_SHUT: &str = ".heldshut";

/// Why a record wasn't read whole.
enum Unread {
    /// Its file couldn't be opened or read, for the reason said,
    /// which may pass with nothing about the file changed.
    File(String),
    /// It reads as no record, for the reason said, or is no file a
    /// record is read from: only writing it again mends that.
    Record(String),
    /// The messages of its hour couldn't all be listed, for the
    /// reason said: what it names and what was listed of the rest,
    /// and the record as it stands.
    Hour(BTreeSet<String>, Hour, String),
    /// The file of what is older beside it couldn't be opened, for
    /// the reason said, which may pass: what the record says of its
    /// hour, and the record as it stands.
    Older(BTreeSet<String>, Hour, String),
}

/// What a keep finds of the record written before it.
enum Standing {
    /// A link read it whole, so what that link holds is all of it.
    Read,
    /// No link read it whole: what it held, to be written with what
    /// the link holds.
    Held(BTreeSet<String>),
    /// No link read it whole and its hour can't be listed still,
    /// or the file of what is older beside it can't be opened yet:
    /// the record, for what the link holds to be named beside.
    Unlisted(Hour),
}

impl Folders {
    /// Keeps `ids`, the messages held back from `machine`, less any
    /// sent before `since`, as of `now`: the hour's in the record,
    /// and what is older beside it where that moved
    /// ([`crate::store::held_back`]). What is older is written
    /// first, so a keep cut off between the two leaves one named in
    /// both and never one named in neither. A record a link found
    /// unlisted is read first, and what it held is written with
    /// `ids` until a link reads it whole. Where its hour can't be
    /// listed yet, `ids` are named beside it, with no listing, and
    /// where its file can't be opened nothing is written, which is
    /// an error.
    pub(super) fn keep_held_as_of(
        &self,
        machine: &str,
        ids: &BTreeSet<String>,
        since: i64,
        now: i64,
    ) -> io::Result<()> {
        let name = safe(machine)?;
        let with_late;
        let ids = match self.held_late(name, since, now)? {
            Standing::Read => ids,
            Standing::Held(late) => {
                with_late = ids.union(&late).cloned().collect();
                &with_late
            }
            Standing::Unlisted(stands) => {
                return self.keep_hour_whole(name, stands.naming(ids, since));
            }
        };
        // A listing that fails is given as none, so each held is
        // named: one short of a folder would name as held whatever
        // that folder holds that isn't. That costs a write of every
        // id each keep, so it is said, once until a keep lists.
        let mut made = None;
        let list = |from| match self.listed_since(from) {
            (listed, None) => {
                made = Some(Ok(()));
                listed
            }
            (_, Some(fault)) => {
                made = Some(Err(fault));
                Vec::new()
            }
        };
        let (at, listed) = self.held_keeps.hour(now, list);
        if let Some(made) = made
            && self.held_keeps.faulted(made.is_err())
            && let Err(why) = made
        {
            said!(
                "the messages of the last hour can't all be listed, so each keep of what was \
                 held back names every message it holds until they can: {why}"
            );
        }
        let (hour, older) = Hour::of(at, &listed, ids, since);
        if self.held_keeps.moved(name, &older, since) {
            let file = format!("{name}{HELD_LONG}");
            write_whole(&self.claims, &file, &Value::from(older.clone()))?;
            self.held_keeps.wrote(name, older);
        }
        self.keep_hour(name, hour)
    }

    /// What a keep finds of `name`'s record: read whole by a link,
    /// read by a keep since no link did, or standing unlisted still.
    /// One that stands for a file of what is older that can't be
    /// opened stands while a keep at `now` finds it standing shut
    /// ([`Self::stands_shut`]), and no longer.
    /// It is an error where the record's file can't be opened, which
    /// may pass, so the record stands as it is. One that has come to
    /// read as no record holds nothing to keep, which is said.
    fn held_late(&self, name: &str, since: i64, now: i64) -> io::Result<Standing> {
        match self.held_keeps.late(name) {
            None => Ok(Standing::Read),
            Some(Late::Held(held)) => Ok(Standing::Held(held)),
            Some(Late::Unread) => match self.held_record(name, since) {
                Ok(held) => {
                    self.shut_no_more(name);
                    self.held_keeps.read_late(name, Late::Held(held.clone()));
                    Ok(Standing::Held(held))
                }
                Err(Unread::Hour(_, stands, _)) => Ok(Standing::Unlisted(stands)),
                Err(Unread::Older(hours, stands, why)) => {
                    if self.stands_shut(name, now)? {
                        return Ok(Standing::Unlisted(stands));
                    }
                    // Shut too long to be passing: the hour's is
                    // read without it, and it is written anew.
                    said!(
                        "what was held back from {name} from before its hour, kept in \
                         {name}{HELD_LONG}, was found shut by each keep for an hour, none \
                         over an hour after the one before, or by each for a week, so it is \
                         taken as none, none of that is judged again, and it is written over: \
                         {why}"
                    );
                    self.held_keeps.unwrote(name);
                    self.shut_no_more(name);
                    self.held_keeps.read_late(name, Late::Held(hours.clone()));
                    Ok(Standing::Held(hours))
                }
                Err(Unread::Record(why)) => {
                    self.shut_no_more(name);
                    self.held_keeps.read_whole(name);
                    said!(
                        "the record of what was held back from {name}, which stood unread, \
                         reads as none any more, so it is written over and none of it is \
                         judged again: {why}"
                    );
                    Ok(Standing::Read)
                }
                Err(Unread::File(why)) => Err(io::Error::other(format!(
                    "the record kept before can't be opened, so it stands as it is: {why}"
                ))),
            },
        }
    }

    /// Whether `name`'s file of what is older, found shut by a keep
    /// at `now`, stands shut still. The file beside it
    /// ([`HELD_SHUT`]) says when a keep first found it shut, when
    /// the first of the keeps no further than [`SHUT_FOR`] apart
    /// did, and when one last did, and each keep that finds it shut
    /// writes its own time there as the last: so the hour is
    /// counted through a node's starts and by every process that
    /// keeps for this machine. It stands no more once the first of
    /// those close keeps is [`SHUT_FOR`] past, or the first of all
    /// is [`SHUT_AT_MOST`] past. Where the last is more than
    /// [`SHUT_FOR`] past, so that none looked between and it may
    /// have opened since, this keep is the first of those close
    /// again, and where no file says it is the first of all. Times
    /// that read as none (no three times in their order, or a
    /// first later than `now`), and a file of them refused for
    /// what it is or for want of leave, are taken as none, which
    /// is said once this keep is written as the first: they are
    /// never a reason to stand longer than an hour of keeps from
    /// this one. Where the file can't be read for a cause that may
    /// pass, it stands and nothing is written or said. It is an
    /// error where the times can't be written, and the record
    /// stands as it is.
    fn stands_shut(&self, name: &str, now: i64) -> io::Result<bool> {
        let file = format!("{name}{HELD_SHUT}");
        let kept = match read_plain(&self.claims.join(&file)) {
            Ok(text) => (serde_json::from_slice::<(i64, i64, i64)>(&text).ok())
                .filter(|(ever, first, last)| ever <= first && first <= last && *first <= now)
                .ok_or_else(|| "it says no three times up to now".to_owned()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok((now, now, now)),
            Err(error)
                if fails_for_the_file(&error)
                    || error.kind() == io::ErrorKind::PermissionDenied =>
            {
                Err(error.to_string())
            }
            Err(_) => return Ok(true),
        };
        let (ever, first) = match &kept {
            Ok((ever, first, last)) => {
                let close = now.saturating_sub(*last) <= SHUT_FOR;
                if now.saturating_sub(*ever) >= SHUT_AT_MOST
                    || close && now.saturating_sub(*first) >= SHUT_FOR
                {
                    return Ok(false);
                }
                (*ever, if close { *first } else { now })
            }
            Err(_) => (now, now),
        };
        write_whole(&self.claims, &file, &Value::from(vec![ever, first, now]))?;
        if let Err(why) = kept {
            said!(
                "when {name}{HELD_LONG} was first found shut, kept in {file}, is taken as \
                 none, so the hour it stands shut begins now: {why}"
            );
        }
        Ok(true)
    }

    /// Notes that `name`'s file of what is older is found shut no
    /// more: read, taken as none, or its record written anew. The
    /// next time it is found shut its hour begins again.
    fn shut_no_more(&self, name: &str) {
        // One that was never there is the usual case, and one that
        // can't be taken away only ends the next standing sooner.
        let _ = fs::remove_file(self.claims.join(format!("{name}{HELD_SHUT}")));
    }

    /// What `name`'s record holds from before its hour, or why it
    /// can't be read: none where none was written. One that is no
    /// list of ids fails as a file refused for what it is does
    /// ([`fails_for_the_file`]), since only writing it again mends
    /// either.
    fn held_before_its_hour(&self, name: &str) -> io::Result<Vec<String>> {
        match read_plain(&self.claims.join(format!("{name}{HELD_LONG}"))) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(error),
            Ok(text) => serde_json::from_slice(&text).map_err(|error| {
                let why = format!("it is no list of ids: {error}");
                io::Error::new(io::ErrorKind::InvalidData, why)
            }),
        }
    }

    /// What `name`'s record says was held back of the messages sent
    /// since `since`, or why it wasn't read whole: none where none
    /// was written.
    fn held_record(&self, name: &str, since: i64) -> Result<BTreeSet<String>, Unread> {
        let whole = self.claims.join(format!("{name}.held"));
        let before = fs::metadata(&whole).ok().map(|found| lines::stamp(&found));
        let text = match read_plain(&whole) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(BTreeSet::new()),
            Err(error) if fails_for_the_file(&error) => {
                return Err(Unread::Record(error.to_string()));
            }
            Err(error) => return Err(Unread::File(error.to_string())),
            Ok(text) => text,
        };
        let record = Record::read(&text).map_err(|error| {
            Unread::Record(format!("it is no record of what was held back: {error}"))
        })?;
        let within = |ids: BTreeSet<String>| -> BTreeSet<String> {
            (ids.into_iter())
                .filter(|id| sent_since(id, since))
                .collect()
        };
        // The hour's is read against the hour it was listed in, which
        // it says, with the messages as the store holds them now: one
        // an older build wrote is the whole of it.
        let hour = match record {
            Record::Whole(ids) => return Ok(within(ids)),
            Record::Hour(hour) => hour,
        };
        // What moved in it since it was written whole lies in lines
        // beside it, which may open yet where they can't be opened.
        let hour = (self.held_joined(name, &text, hour, before))
            .map_err(|error| Unread::File(error.to_string()))?;
        // What is older lies in a file of its own, and one that
        // can't be read takes none of the hour with it. One that is
        // no such file is none for good, and said; one that can't
        // be opened may open yet, so the record stands for it.
        let older = match self.held_before_its_hour(name) {
            Ok(older) => Ok(older),
            Err(why) if fails_for_the_file(&why) => {
                said!(
                    "what was held back from {name} from before its hour, kept in \
                     {name}{HELD_LONG}, can't be read, so none of that is judged again: {why}"
                );
                Ok(Vec::new())
            }
            Err(why) => Err(why.to_string()),
        };
        let mut fault = None;
        let mut ids = hour.held(|from| {
            let (listed, failed) = self.listed_since(from.max(since));
            fault = failed;
            listed
        });
        match (fault, older) {
            (None, Ok(older)) => {
                ids.extend(older);
                Ok(within(ids))
            }
            (None, Err(why)) => Err(Unread::Older(within(ids), hour, why)),
            (Some(error), older) => {
                ids.extend(older.unwrap_or_default());
                Err(Unread::Hour(within(ids), hour, error.to_string()))
            }
        }
    }

    /// What the record says was held back from `machine` of the
    /// messages sent since `since`, as [`crate::store::Store`] asks
    /// it for a link that opens.
    pub(super) fn held_back_from(&self, machine: &str, since: i64) -> BTreeSet<String> {
        let Ok(name) = safe(machine) else {
            return BTreeSet::new();
        };
        // One never written holds none and says nothing. One that
        // can't be read holds none either, and says so: the link that
        // opens on it judges again nothing the last one held back.
        match self.held_record(name, since) {
            Ok(ids) => {
                self.shut_no_more(name);
                self.held_keeps.read_whole(name);
                ids
            }
            Err(Unread::Record(why)) => {
                self.shut_no_more(name);
                said!(
                    "the record of what was held back from {name} can't be read, so it is \
                     taken as empty and none of it is judged again: {why}"
                );
                BTreeSet::new()
            }
            // One whose file can't be opened may open yet, so it
            // stands for the keep that can read it.
            Err(Unread::File(why)) => {
                self.held_keeps.read_late(name, Late::Unread);
                said!(
                    "the record of what was held back from {name} can't be opened, so none \
                     of it is judged again yet, and it stands, written over by none, until \
                     it is read: {why}"
                );
                BTreeSet::new()
            }
            // One read without what is older, which may open yet,
            // stands for the keep that can read both.
            Err(Unread::Older(ids, _, why)) => {
                self.held_keeps.read_late(name, Late::Unread);
                said!(
                    "what was held back from {name} from before its hour, kept in \
                     {name}{HELD_LONG}, can't be opened, so what is older is judged again by \
                     none yet, and its record stands until that is read, a keep before then \
                     only naming beside it what its link holds: {why}"
                );
                ids
            }
            // One read short of its hour's messages stands, unread,
            // for the keep that can list them.
            Err(Unread::Hour(ids, _, why)) => {
                self.held_keeps.read_late(name, Late::Unread);
                said!(
                    "the messages of the hour the record of what was held back from {name} \
                     was kept against can't all be listed, so the {} of it that are named or \
                     were listed are judged again, and it stands until it is read, a keep \
                     before then only naming beside it what its link holds: {why}",
                    ids.len()
                );
                ids
            }
        }
    }
}
