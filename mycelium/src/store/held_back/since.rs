//! What moved of a record of what was held back since it was last
//! written whole, kept as lines in a file beside it.
//!
//! A keep moves little of a record: on one laptop's node the
//! busiest machine's named 1,091 ids in 40 KB, and the minute
//! between two keeps moved 79 of them, yet each keep wrote the 40
//! KB, and the 34 records kept that quarter of an hour were 357 KB
//! between them (16 December 2026). So a keep writes what moved, as
//! one line added to the file of lines beside the record, and the
//! record is written whole only where a line can't hold the change
//! or is in doubt.
//!
//! The file of lines opens with the whole it follows, named by the
//! hash of that whole's bytes, `{"follows":HASH}`: the whole keeps
//! the shape a build from before this reads, so it names itself by
//! nothing. Each line after says when the hour was listed, where
//! that moved, and each id that came to be named among those not
//! held or among those held, `true`, or to be named there no more,
//! `false` ([`Moved`]). A read takes the whole and then each line of
//! a file that follows it ([`joined`]).
//!
//! Lines that follow another whole are passed over: the whole that
//! stands was written after them and holds what they held, or a
//! build from before this wrote it from the whole before without
//! them. A last line with no end is passed over too: it was never
//! whole on the disk. And a whole line that doesn't read as what
//! moved is passed over with every line after it, since each line
//! is what moved from the record the lines before it made.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use serde::{Deserialize, Serialize};

use super::Hour;

/// The ids that moved among those a record names one way: each that
/// came to be named, `true`, and each named no more, `false`.
type Ids = BTreeMap<String, bool>;

/// The first line of a file of lines: the whole they follow, by the
/// hash of its bytes.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Opens {
    follows: String,
}

/// One line: what moved in a record between two keeps.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::store) struct Moved {
    /// When the hour was listed, where that moved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    at: Option<i64>,
    /// What moved among the messages named as not held back.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    but: Ids,
    /// What moved among the messages named as held back.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    and: Ids,
}

/// What moved from the ids `was` to the ids `is`.
fn moved(was: &[String], is: &[String]) -> Ids {
    let (before, now): (HashSet<&String>, HashSet<&String>) =
        (was.iter().collect(), is.iter().collect());
    let came = is.iter().filter(|id| !before.contains(id));
    let went = was.iter().filter(|id| !now.contains(id));
    let came = came.map(|id| (id.clone(), true));
    came.chain(went.map(|id| (id.clone(), false))).collect()
}

/// Makes in `named` what `moved` says moved among them, in the
/// order of their ids, as a keep writes them.
fn lay(named: &mut Vec<String>, moved: Ids) {
    let mut ids: BTreeSet<String> = std::mem::take(named).into_iter().collect();
    for (id, stands) in moved {
        if stands {
            ids.insert(id);
        } else {
            ids.remove(&id);
        }
    }
    *named = ids.into_iter().collect();
}

impl Hour {
    /// What moved from this record to `is`, or nothing where a line
    /// can't hold it: one of the two is kept by what isn't held back
    /// and the other by what is.
    pub(in crate::store) fn moved_to(&self, is: &Self) -> Option<Moved> {
        let but = match (&self.but, &is.but) {
            (Some(was), Some(is)) => moved(was, is),
            (None, None) => Ids::new(),
            _ => return None,
        };
        Some(Moved {
            at: (self.at != is.at).then_some(is.at),
            but,
            and: moved(&self.and, &is.and),
        })
    }
}

impl Moved {
    /// Whether nothing moved.
    pub(in crate::store) fn is_nothing(&self) -> bool {
        *self == Self::default()
    }

    /// This line as the file of lines holds it, after the line that
    /// opens the file where `opens` names the whole it follows.
    pub(in crate::store) fn written(&self, opens: Option<&str>) -> serde_json::Result<Vec<u8>> {
        let mut text = Vec::new();
        if let Some(follows) = opens {
            let follows = follows.to_owned();
            serde_json::to_writer(&mut text, &Opens { follows })?;
            text.push(b'\n');
        }
        serde_json::to_writer(&mut text, self)?;
        text.push(b'\n');
        Ok(text)
    }

    /// Makes in `hour` what this line says moved, and answers whether
    /// it could: not where it names a message as not held back in a
    /// record kept by what is, which no keep writes.
    fn laid_on(self, hour: &mut Hour) -> bool {
        match &mut hour.but {
            Some(but) => lay(but, self.but),
            None if self.but.is_empty() => {}
            None => return false,
        }
        lay(&mut hour.and, self.and);
        hour.at = self.at.unwrap_or(hour.at);
        true
    }
}

/// What a read found of a file of lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::store) struct Read {
    /// Whether a line may be added to the file: it follows the whole
    /// beside it and each byte of it is of a line laid on that.
    pub(in crate::store) sound: bool,
    /// How many whole lines that follow the whole were passed over:
    /// one that doesn't read as what moved and each after it.
    pub(in crate::store) passed: usize,
}

/// Makes in `hour`, read from the whole that `named` names, what
/// each line of `text` says moved in it since, where they follow
/// that whole, up to the first that doesn't read.
pub(in crate::store) fn joined(hour: &mut Hour, named: &str, text: &[u8]) -> Read {
    let ends = text.iter().rposition(|byte| *byte == b'\n');
    let whole = text.get(..ends.map_or(0, |last| last + 1));
    let whole = whole.unwrap_or_default();
    let lines = whole.split(|byte| *byte == b'\n');
    let mut lines = lines.filter(|line| !line.is_empty());
    let opens = lines.next();
    let opens = opens.and_then(|first| serde_json::from_slice::<Opens>(first).ok());
    if opens.is_none_or(|opens| opens.follows != named) {
        return Read {
            sound: false,
            passed: 0,
        };
    }
    while let Some(line) = lines.next() {
        let moved = serde_json::from_slice::<Moved>(line).ok();
        if !moved.is_some_and(|moved| moved.laid_on(hour)) {
            return Read {
                sound: false,
                passed: 1 + lines.count(),
            };
        }
    }
    Read {
        sound: whole.len() == text.len(),
        passed: 0,
    }
}

/// What tells a whole's file from another without reading it: its
/// device, inode, length and change time.
pub(in crate::store) type Stamp = (u64, u64, u64, i64, i64);

/// What a store last found the disk to hold of a machine's record,
/// or wrote there.
#[derive(Debug)]
pub(in crate::store) struct Stood {
    /// What tells the whole's file from another.
    pub(in crate::store) whole: Stamp,
    /// The hash of the whole's bytes, which its lines name it by.
    pub(in crate::store) named: String,
    /// The inode and length of its file of lines, where it has one.
    pub(in crate::store) lines: Option<(u64, u64)>,
    /// Whether a line may be added to those lines ([`Read::sound`]).
    pub(in crate::store) sound: bool,
    /// The record the whole and its lines make.
    pub(in crate::store) hour: Hour,
}
