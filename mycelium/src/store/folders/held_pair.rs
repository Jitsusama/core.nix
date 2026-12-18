//! A machine's record of what was held back and what is older
//! beside it, as a store that writes what moved in its claims
//! together keeps the two ([`super::together`]).
//!
//! A keep leaves both in memory. As the store writes out, each is
//! said by what moved in it since the whole this store last wrote
//! ([`crate::store::held_back::since`]), or written whole where
//! that can't be said: where this store wrote no whole of it, where
//! the record changed its form, or where what moved runs past
//! [`SINCE_AT_MOST`]. What is older is settled first, and written
//! whole whenever the hour's record is and it moved at all, so a
//! node killed between the two leaves a message named in both and
//! never one named in neither, as a keep that writes each whole
//! does.
//!
//! A record is written whole only where it doesn't lie so: a link
//! that ends and one that begins each settle both, and what is
//! older than the hour, some 70 KB for a machine of one laptop's
//! node, stands through most of them as it was.
//!
//! Once the file of what moved is written, either may be written
//! whole alone to bring that file within its bound
//! ([`Folders::rest_record`]): the file then holds what moved in the
//! other, so a node killed there leaves none named in neither.

use std::io;

use serde::Serialize;

use super::together::{Since, named};
use super::{Folders, HELD_LONG, read_plain, write_staged};
use crate::store::held_back::{Hour, Pair, since};

/// What the name of a record of what was held back ends with.
pub(super) const HELD: &str = ".held";

/// The most text said of one record since its whole before the
/// record is written whole in its place, whatever room the file of
/// what moved has under its own bound.
const SINCE_AT_MOST: usize = 16 * 1024;

/// How a record is written out.
enum Word {
    /// Nothing moved in it since its whole, so nothing is said.
    Nothing,
    /// What moved in it since its whole is said.
    Said(Since),
    /// It is written whole.
    Whole,
}

/// How a record whose whole goes by `named` is written out, `moved`
/// having moved in it since: nothing where `nothing` moved, and
/// whole where that can't be said within [`SINCE_AT_MOST`].
fn word<T: Serialize>(named: &str, moved: &T, nothing: bool) -> Word {
    if nothing {
        return Word::Nothing;
    }
    match serde_json::to_string(moved) {
        Ok(is) if is.len() <= SINCE_AT_MOST => {
            let follows = named.to_owned();
            let keeps = None;
            Word::Said(Since { follows, keeps, is })
        }
        _ => Word::Whole,
    }
}

impl Folders {
    /// Writes the record `file` whole as `text`, where it doesn't
    /// lie so: one that does is read the same either way, and
    /// written again would cost its drive a file made anew.
    fn whole_where_other(&self, file: &str, text: &[u8]) -> io::Result<()> {
        if read_plain(&self.claims.join(file)).is_ok_and(|lies| lies == text) {
            return Ok(());
        }
        write_staged(&self.claims, file, text, |_| Ok(()))
    }

    /// Holds `hour` and `older` as what a keep made of the record
    /// kept under `name`, to be written out with what else moved.
    pub(super) fn keep_pair(&self, name: &str, hour: Hour, older: Vec<String>) {
        self.held_keeps.made(name, hour, older);
        self.together.moved();
    }

    /// The bytes of `file` as a keep would write it whole now, where
    /// it is a record of what was held back, or of what is older
    /// beside one, that this store holds in memory.
    pub(super) fn pair_now(&self, file: &str) -> Option<io::Result<Vec<u8>>> {
        let (name, older) = match file.strip_suffix(HELD_LONG) {
            Some(name) => (name, true),
            None => (file.strip_suffix(HELD)?, false),
        };
        let pair = self.held_keeps.pair(name)?;
        let now = if older {
            since::written(&pair.older)
        } else {
            since::written(&pair.hour)
        };
        Some(now.map_err(io::Error::other))
    }

    /// Writes out each record of what was held back that a keep
    /// moved since it last was: said in the file of what moved, or
    /// whole. One that can't be written stays held, is written whole
    /// with the next write-out, and the first such failure is
    /// answered.
    pub(super) fn write_pairs(&self) -> io::Result<()> {
        let mut written = Ok(());
        for (name, pair) in self.held_keeps.unwritten() {
            let wrote = self.write_pair(&name, pair);
            if wrote.is_err() {
                self.held_keeps.doubted(&name);
            }
            written = written.and(wrote);
        }
        written
    }

    /// Writes the record kept under `name` and what is older beside
    /// it whole as they now say, what is older first and each only
    /// where it doesn't lie so, and holds nothing of either after.
    /// Where no keep made them, what the file says of each is laid
    /// into it. What a keep made that can't be written is lost, as
    /// a kill loses it: the records then say what was last written
    /// out.
    pub(super) fn settle_pair(&self, name: &str) -> io::Result<()> {
        let (held, long) = (format!("{name}{HELD}"), format!("{name}{HELD_LONG}"));
        let Some(pair) = self.held_keeps.pair(name) else {
            return self.lay(&long).and(self.lay(&held));
        };
        self.held_keeps.unmade(name);
        let moved = pair.unwritten || self.together.says(&held) || self.together.says(&long);
        if !moved {
            return Ok(());
        }
        let older = since::written(&pair.older).map_err(io::Error::other)?;
        self.whole_where_other(&long, &older)?;
        self.together.unsay(&long);
        let hour = since::written(&pair.hour).map_err(io::Error::other)?;
        self.whole_where_other(&held, &hour)?;
        self.together.unsay(&held);
        Ok(())
    }

    /// Writes whole, alone, the record kept under `name`, or what is
    /// `older` beside it, as the last keep made it, and says nothing
    /// of it after: where this store holds that machine's claim and
    /// what the keep made is written out, so the file of what moved
    /// holds, as it was last written, all that moved in the one
    /// left beside it. A record a keep moved since is left for the
    /// next write-out, and one that can't be written stays said.
    pub(super) fn rest_record(&self, name: &str, older: bool) -> io::Result<()> {
        if !self.under_claim(name) {
            return Ok(());
        }
        let Some(mut pair) = self.held_keeps.pair(name) else {
            return Ok(());
        };
        if pair.unwritten {
            return Ok(());
        }
        if older {
            let file = format!("{name}{HELD_LONG}");
            let text = since::written(&pair.older).map_err(io::Error::other)?;
            write_staged(&self.claims, &file, &text, |_| Ok(()))?;
            self.together.unsay(&file);
            pair.stood_older = Some((named(&text), pair.older.clone()));
        } else {
            let file = format!("{name}{HELD}");
            let text = since::written(&pair.hour).map_err(io::Error::other)?;
            write_staged(&self.claims, &file, &text, |_| Ok(()))?;
            self.together.unsay(&file);
            pair.stood = Some((named(&text), pair.hour.clone()));
        }
        self.held_keeps.wrote_out(name, pair);
        Ok(())
    }

    /// Writes out the record kept under `name` as `pair` holds it.
    fn write_pair(&self, name: &str, mut pair: Pair) -> io::Result<()> {
        let (held, long) = (format!("{name}{HELD}"), format!("{name}{HELD_LONG}"));
        let hour = (pair.stood.as_ref()).map_or(Word::Whole, |(named, was)| {
            let moved = was.moved_to(&pair.hour);
            moved.map_or(Word::Whole, |moved| word(named, &moved, moved.is_nothing()))
        });
        let older = (pair.stood_older.as_ref()).map_or(Word::Whole, |(named, was)| {
            let moved = since::moved(was, &pair.older);
            word(named, &moved, moved.is_empty())
        });
        // What is older first, and whole with the hour's record
        // where it moved at all.
        match older {
            Word::Nothing => self.together.unsay(&long),
            Word::Said(since) if !matches!(hour, Word::Whole) => {
                self.together.say(&long, since);
            }
            _ => {
                let text = since::written(&pair.older).map_err(io::Error::other)?;
                self.whole_where_other(&long, &text)?;
                self.together.unsay(&long);
                pair.stood_older = Some((named(&text), pair.older.clone()));
            }
        }
        match hour {
            Word::Nothing => self.together.unsay(&held),
            Word::Said(since) => {
                self.together.say(&held, since);
            }
            Word::Whole => {
                let text = since::written(&pair.hour).map_err(io::Error::other)?;
                self.whole_where_other(&held, &text)?;
                self.together.unsay(&held);
                pair.stood = Some((named(&text), pair.hour.clone()));
            }
        }
        self.held_keeps.wrote_out(name, pair);
        Ok(())
    }
}
