//! What the judge of what leaves this machine answered
//! ([`super::leaves`]), kept by its day so it can be counted: three
//! changes in three hours reached a gate taking «this node lists the
//! session» for «the session is this realm's work», each caught by a
//! question and by no program, and a judge whose answers nobody can
//! read is taken on trust the same way. Each answer is one JSON line
//! of a day's file in the node's `leaves` folder, beside its carries:
//! when, the road, the session and the answer, `may-leave` or the
//! reason its words stayed, and for a line a message bears the
//! message's id. A day is the day at UTC, so a day's count reads
//! alike on every machine.
//!
//! A line names its session by id alone, never a quest, a folder or a
//! word of what was written, and its file is the node's account's
//! alone to read. It never leaves this machine by any road of the
//! node's. The judge asks for a line once a day for each road, session
//! and answer, and a day's file is held to [`DAY_MOST`] besides, so a
//! session that polls another's talk grows no file; the days past
//! [`crate::placements::KEPT_DAYS`] are let go as a new day's file
//! begins.

use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;

use serde::Serialize;

/// The folder of a node's state these are kept in.
pub(super) const FOLDER: &str = "leaves";

/// The answer kept of a session whose words may leave.
pub(super) const MAY_LEAVE: &str = "may-leave";

/// Why a session's words may leave, as the node's log says it: the
/// day's file says [`MAY_LEAVE`] of each alike.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Shown {
    /// Its quest's README names the node's realm, and the quest is
    /// one whose documents the node sends.
    ByQuest,
    /// Its presence says the person chose its realm as it started,
    /// and no quest of it says otherwise.
    Chosen,
    /// Asked of a read: the node keeps it, and no quest of it says
    /// another realm or keeps its documents home.
    OfTheRealm,
}

impl Shown {
    /// How the log says it.
    pub(super) const fn why(self) -> &'static str {
        match self {
            Self::ByQuest => "its quest names this node's realm and sends its documents",
            Self::Chosen => "its presence says its realm was chosen at its start",
            Self::OfTheRealm => {
                "this node keeps it and no quest of it says another realm or keeps home"
            }
        }
    }
}

/// The answer kept of a session the judge refused that was carried
/// all the same on the person's own word, each time it was.
pub(super) const PERSONS_WORD: &str = "persons-word";

/// The most bytes a day's file is let grow to before nothing more is
/// kept of that day: some eight thousand lines, where a machine's
/// sessions are tens.
pub(super) const DAY_MOST: u64 = 1 << 20;

/// One answer of the judge, as a day's file keeps it.
#[derive(Serialize)]
struct Line<'a> {
    /// When it was answered, to the second, at UTC.
    at: String,
    /// The road the session's words were asked to leave by.
    road: &'a str,
    /// The session, by its id.
    session: &'a str,
    /// [`MAY_LEAVE`], or why its words stayed.
    answer: &'a str,
    /// The message that bore the words, by its id, where one did.
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<&'a str>,
}

/// The day `at` falls in at UTC.
pub(super) fn day_of(at: jiff::Timestamp) -> jiff::civil::Date {
    at.to_zoned(jiff::tz::TimeZone::UTC).date()
}

/// Keeps what the judge answered at `at` of `session` on `road`, and
/// of the `message` that bore its words where one did, as a line of
/// that day's file in `folder`, which it makes its account's alone
/// to read, letting go of the days more
/// than [`crate::placements::KEPT_DAYS`] before it when that file is
/// new. Whether it was kept: not where the day's file already holds
/// [`DAY_MOST`] bytes. It blocks on the disk for one small write, as
/// the judge that calls it already does to read a README.
///
/// # Errors
///
/// When the folder can't be made or the file written.
pub(super) fn keep(
    folder: &Path,
    at: jiff::Timestamp,
    (road, session, answer): (&str, &str, &str),
    message: Option<&str>,
) -> io::Result<bool> {
    let day = day_of(at);
    fs::create_dir_all(folder)?;
    let file = folder.join(format!("{day}.jsonl"));
    match fs::metadata(&file) {
        Ok(kept) if kept.len() >= DAY_MOST => return Ok(false),
        Ok(_) => {}
        Err(_) => crate::placements::let_go_before(folder, day),
    }
    let said = Line {
        at: at.strftime("%Y-%m-%dT%H:%M:%SZ").to_string(),
        road,
        session,
        answer,
        message,
    };
    let mut line = serde_json::to_vec(&said)?;
    line.push(b'\n');
    // One write of the whole line, appended, so two answers kept at
    // once never interleave.
    OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .open(file)?
        .write_all(&line)?;
    Ok(true)
}
