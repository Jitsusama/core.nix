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
//! nothing, since it can't know what it would write over.

use std::collections::BTreeSet;
use std::io;

use serde_json::Value;

use super::{Folders, HELD_LONG, fails_for_the_file, read_plain, safe, sent_since, write_whole};
use crate::store::held_back::{Hour, Late, Record};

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
}

/// What a keep finds of the record written before it.
enum Standing {
    /// A link read it whole, so what that link holds is all of it.
    Read,
    /// No link read it whole: what it held, to be written with what
    /// the link holds.
    Held(BTreeSet<String>),
    /// No link read it whole and its hour can't be listed still: the
    /// record, for what the link holds to be named beside.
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
        let ids = match self.held_late(name, since)? {
            Standing::Read => ids,
            Standing::Held(late) => {
                with_late = ids.union(&late).cloned().collect();
                &with_late
            }
            Standing::Unlisted(stands) => {
                let hour = serde_json::to_value(stands.naming(ids, since));
                let hour = hour.map_err(io::Error::other)?;
                return write_whole(&self.claims, &format!("{name}.held"), &hour);
            }
        };
        // A listing that fails is given as none, so each held is
        // named: one short of a folder would name as held whatever
        // that folder holds that isn't.
        let list = |from| match self.listed_since(from) {
            (listed, None) => listed,
            (_, Some(_)) => Vec::new(),
        };
        let (at, listed) = self.held_keeps.hour(now, list);
        let (hour, older) = Hour::of(at, &listed, ids, since);
        if self.held_keeps.moved(name, &older, since) {
            let file = format!("{name}{HELD_LONG}");
            write_whole(&self.claims, &file, &Value::from(older.clone()))?;
            self.held_keeps.wrote(name, older);
        }
        let hour = serde_json::to_value(hour).map_err(io::Error::other)?;
        write_whole(&self.claims, &format!("{name}.held"), &hour)
    }

    /// What a keep finds of `name`'s record: read whole by a link,
    /// read by a keep since no link did, or standing unlisted still.
    /// It is an error where the record's file can't be opened, which
    /// may pass, so the record stands as it is. One that has come to
    /// read as no record holds nothing to keep, which is said.
    fn held_late(&self, name: &str, since: i64) -> io::Result<Standing> {
        match self.held_keeps.late(name) {
            None => Ok(Standing::Read),
            Some(Late::Held(held)) => Ok(Standing::Held(held)),
            Some(Late::Unread) => match self.held_record(name, since) {
                Ok(held) => {
                    self.held_keeps.read_late(name, Late::Held(held.clone()));
                    Ok(Standing::Held(held))
                }
                Err(Unread::Hour(_, stands, _)) => Ok(Standing::Unlisted(stands)),
                Err(Unread::Record(why)) => {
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

    /// What `name`'s record holds from before its hour, or why it
    /// can't be read: none where none was written.
    fn held_before_its_hour(&self, name: &str) -> Result<Vec<String>, String> {
        match read_plain(&self.claims.join(format!("{name}{HELD_LONG}"))) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(error.to_string()),
            Ok(text) => serde_json::from_slice(&text)
                .map_err(|error| format!("it is no list of ids: {error}")),
        }
    }

    /// What `name`'s record says was held back of the messages sent
    /// since `since`, or why it wasn't read whole: none where none
    /// was written.
    fn held_record(&self, name: &str, since: i64) -> Result<BTreeSet<String>, Unread> {
        let text = match read_plain(&self.claims.join(format!("{name}.held"))) {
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
        // What is older lies in a file of its own, and one that
        // can't be read takes none of the hour with it.
        let older = self.held_before_its_hour(name).unwrap_or_else(|why| {
            said!(
                "what was held back from {name} from before its hour, kept in \
                 {name}{HELD_LONG}, can't be read, so none of that is judged again: {why}"
            );
            Vec::new()
        });
        let mut fault = None;
        let mut ids = hour.held(|from| {
            let (listed, failed) = self.listed_since(from.max(since));
            fault = failed;
            listed
        });
        ids.extend(older);
        match fault {
            None => Ok(within(ids)),
            Some(error) => Err(Unread::Hour(within(ids), hour, error.to_string())),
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
                self.held_keeps.read_whole(name);
                ids
            }
            Err(Unread::Record(why)) => {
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
