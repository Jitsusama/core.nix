//! Every session this node has seen end for good, a line each, kept
//! past the node's own life, so whoever holds something in a session's
//! name can be told that session is over.
//!
//! A tree is cut for a session, and until 8 December 2026 nothing said
//! when the session that claimed one was gone: the record beside this
//! one ([`super::ended`]) tells only an end whose quest goes on, names
//! an orchestrator and has nobody running on it, and forgets it in a
//! day. This one holds every end, whatever its quest, for
//! [`KEPT_FOR`].
//!
//! A session counts once this node has seen it ended, unparked or
//! parked with nothing left to wake it, for as long as the record
//! beside this one settles an end, counted from when it was first
//! seen so, which is kept with it: a node started again settles
//! nothing anew. One seen standing here again, running, parked to be
//! woken or waiting its turn, is forgotten, and ends afresh should it
//! end again.
//!
//! One that left for another machine is no end, however it stands
//! here: a carry ordered for it that it didn't refuse, a done file it
//! wrote as it left, the mark that the other machine started it, or
//! that machine's own word of it standing there. Which of those the
//! node saw is kept in its place, and where it went only where the
//! start was marked, since only then did the other end say it
//! started; so a handover cleared away later, or a machine out of
//! reach, never turns a session that went on into one that ended. It
//! stays so until the session stands here again, or says something
//! here later than it could have while leaving ([`LEFT_WITHIN`]),
//! which only one that came back does. So what is kept errs one way:
//! a session that left and ended elsewhere is never said ended here,
//! and one said ended had stopped here with nothing to say it went.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::{fs, io};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::forage;

/// The kind of the records of sessions ended for good.
pub const KIND: &str = "end";

/// The fields of such a record that change while it lives: none.
pub const LIVE: [&str; 0] = [];

/// How long an end is kept: thirty days, past which nothing is known
/// of the session here.
pub const KEPT_FOR: jiff::SignedDuration = jiff::SignedDuration::from_hours(30 * 24);

/// How long after what says a session left it may still say something
/// here as it goes: a quarter of an hour, which a session has to leave
/// for its carry. One that says something later came back since.
pub const LEFT_WITHIN: jiff::SignedDuration = jiff::SignedDuration::from_mins(15);

/// The most the file of ends is read to, in bytes.
const KEPT_MOST: u64 = 8 << 20;

/// Why a session counts as ended, as the record beside this one says.
pub const ENDED: &str = "ended";
pub const PARKED_UNWAKEABLE: &str = "parked-unwakeable";

/// A session this node sees ended here: unparked, or parked with
/// nothing left to wake it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gone {
    /// Its id.
    pub session: String,
    /// When it last said anything here, as its presence says, or when
    /// the hold it ran in ended, where the node keeps no presence of
    /// it.
    pub at: String,
    /// Why it counts ([`ENDED`], [`PARKED_UNWAKEABLE`]).
    pub why: &'static str,
}

/// What says a session left for another machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Left {
    /// When it says so.
    pub at: jiff::Timestamp,
    /// The machine it started on, only where its start there was
    /// marked.
    pub to: Option<String>,
}

/// What is seen of a session's leaving at one look.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Leaving {
    /// What says it left, where anything does.
    pub left: Option<Left>,
    /// When the carry it refused was ordered, where its newest carry
    /// is one it refused: seen now, or kept from an earlier look.
    pub refused: Option<jiff::Timestamp>,
}

/// A line of the file of ends: a session, when it was first seen as
/// the line says, and what it last said here. One that says `why`
/// ended; one that says `left` went on, `to` where its start there
/// was marked. `refused` is when a carry it refused was ordered, so
/// that carry says no leaving once its refusal is cleared away.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Line {
    session: String,
    since: jiff::Timestamp,
    at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    why: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    left: Option<jiff::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    refused: Option<jiff::Timestamp>,
}

impl Line {
    /// Whether what `one` last said here is later than a session
    /// leaving at `left` could have said it.
    fn said_since(one: &Gone, left: jiff::Timestamp) -> bool {
        (one.at.parse::<jiff::Timestamp>()).is_ok_and(|at| at.duration_since(left) > LEFT_WITHIN)
    }
}

/// The sessions this node has seen end for good, and those it saw
/// leave, by id; kept in a file where it names one.
#[derive(Debug, Default)]
pub struct Ends {
    lines: Mutex<HashMap<String, Line>>,
    kept: Option<PathBuf>,
}

impl Ends {
    /// None seen, and kept in `file` from here on where one is named.
    #[must_use]
    pub fn keeping_in(file: Option<PathBuf>) -> Self {
        Self {
            lines: Mutex::default(),
            kept: file,
        }
    }

    /// What `file` keeps, and kept there from here on; none where
    /// nothing stands there. A line that doesn't read as one is
    /// passed over. It is read where it is a plain file of
    /// [`KEPT_MOST`] bytes at most, never through a link.
    ///
    /// # Errors
    ///
    /// Where something stands at `file` that can't be read so, naming
    /// it: its caller keeps none, which says less of the sessions
    /// before it and never that one ended.
    pub fn kept_in(file: PathBuf) -> io::Result<Self> {
        let Some(bytes) = forage::read_at_most(&file, KEPT_MOST) else {
            return match fs::symlink_metadata(&file) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    Ok(Self::keeping_in(Some(file)))
                }
                _ => Err(io::Error::other(format!(
                    "{:?} is no plain file of eight mebibytes at most",
                    file.display()
                ))),
            };
        };
        let lines = bytes
            .split(|byte| *byte == b'\n')
            .filter_map(|line| serde_json::from_slice::<Line>(line).ok())
            .filter(|line| line.why.is_some() || line.left.is_some())
            .map(|line| (line.session.clone(), line))
            .collect();
        Ok(Self {
            lines: Mutex::new(lines),
            kept: Some(file),
        })
    }

    /// Takes in one look at the sessions here, at `now`: each of
    /// `stand`, which stands here, is forgotten; each of `gone` is
    /// kept as ended from now, or as having left where `left` says
    /// so of it and it said nothing here later than one leaving
    /// could; and what is older than [`KEPT_FOR`] and seen gone no
    /// more is let go. `left` is handed when the carry a session is
    /// kept as having refused was ordered. One kept as having left
    /// stays so though nothing says it any more, until it says
    /// something here later than that. Answers whether anything it
    /// keeps changed, having written its file where it did.
    ///
    /// # Errors
    ///
    /// Where the file can't be written, naming it: what was seen is
    /// kept for this node's life all the same.
    pub fn look(
        &self,
        stand: &HashSet<String>,
        gone: &[Gone],
        left: &dyn Fn(&Gone, Option<jiff::Timestamp>) -> Leaving,
        now: jiff::Timestamp,
    ) -> io::Result<bool> {
        let changed = {
            let mut lines = self.lines.lock().unwrap_or_else(PoisonError::into_inner);
            let before = lines.clone();
            // One still seen gone keeps its line however old: a line
            // that says it left must not lapse into an end.
            let seen_gone = |session: &String| gone.iter().any(|one| one.session == *session);
            lines.retain(|session, line| {
                !stand.contains(session)
                    && (now.duration_since(line.since) <= KEPT_FOR || seen_gone(session))
            });
            for one in gone.iter().filter(|one| !stand.contains(&one.session)) {
                let kept = lines.get(&one.session);
                let Leaving { left, refused } = left(one, kept.and_then(|line| line.refused));
                let went = left.filter(|left| !Line::said_since(one, left.at));
                let line = match (went, kept) {
                    (Some(went), kept) => Line {
                        session: one.session.clone(),
                        since: (kept.filter(|line| line.left.is_some()))
                            .map_or(now, |line| line.since),
                        at: one.at.clone(),
                        why: None,
                        left: Some(went.at),
                        to: went.to.or_else(|| kept.and_then(|line| line.to.clone())),
                        refused,
                    },
                    // It left, and nothing says so any more: it went
                    // on all the same, unless it came back since.
                    (None, Some(line))
                        if line.left.is_some_and(|left| !Line::said_since(one, left)) =>
                    {
                        Line {
                            at: one.at.clone(),
                            ..line.clone()
                        }
                    }
                    (None, Some(line)) if line.why.is_some() && line.at == one.at => Line {
                        refused,
                        ..line.clone()
                    },
                    (None, _) => Line {
                        session: one.session.clone(),
                        since: now,
                        at: one.at.clone(),
                        why: Some(one.why.to_owned()),
                        left: None,
                        to: None,
                        refused,
                    },
                };
                lines.insert(one.session.clone(), line);
            }
            *lines != before
        };
        if changed {
            self.write()?;
        }
        Ok(changed)
    }

    /// Each session kept as ended for `settled_after` milliseconds at
    /// `now`: its id, when the node first saw it ended, in
    /// milliseconds, and its fields.
    #[must_use]
    pub fn ended(&self, now: jiff::Timestamp, settled_after: i64) -> Vec<(String, i64, Value)> {
        let lines = self.lines.lock().unwrap_or_else(PoisonError::into_inner);
        let mut ended: Vec<(String, i64, Value)> = lines
            .values()
            .filter_map(|line| {
                let why = line.why.as_deref()?;
                let since = line.since.as_millisecond();
                (now.as_millisecond() - since >= settled_after).then(|| {
                    let fields = json!({
                        "session": line.session,
                        "since": line.since.to_string(),
                        "at": line.at,
                        "why": why,
                    });
                    (line.session.clone(), since, fields)
                })
            })
            .collect();
        ended.sort_by(|one, other| one.0.cmp(&other.0));
        ended
    }

    /// Writes all it keeps to its file, where it names one, whole and
    /// then in its place ([`crate::carry::settle::put_whole`]).
    fn write(&self) -> io::Result<()> {
        let Some(file) = &self.kept else {
            return Ok(());
        };
        let lines = self.lines.lock().unwrap_or_else(PoisonError::into_inner);
        let mut kept: Vec<&Line> = lines.values().collect();
        kept.sort_by(|one, other| one.session.cmp(&other.session));
        let mut said = String::new();
        for line in kept {
            said.push_str(&serde_json::to_string(line).map_err(io::Error::other)?);
            said.push('\n');
        }
        crate::carry::settle::put_whole(file, said.as_bytes())
            .map_err(|error| io::Error::other(format!("{:?}: {error}", file.display())))
    }
}

/// What `file` keeps of the sessions ended for good
/// ([`Ends::kept_in`]), or, where it can't be read, none, which the
/// log says.
#[must_use]
pub fn kept_in(file: &Path) -> Ends {
    Ends::kept_in(file.to_path_buf()).unwrap_or_else(|error| {
        said!(
            "the sessions this node saw end for good can't be read, so it knows of none \
             that ended before now: {error}"
        );
        Ends::keeping_in(Some(file.to_path_buf()))
    })
}

/// The records `ended` makes, by key.
#[must_use]
pub fn records(ended: Vec<(String, i64, Value)>) -> BTreeMap<String, Value> {
    ended
        .into_iter()
        .map(|(id, heard, fields)| {
            let record = crate::daemon::record(KIND, &id, heard, fields);
            (crate::daemon::key(KIND, &id), record)
        })
        .collect()
}
