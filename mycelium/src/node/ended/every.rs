//! Every session this node has seen end for good, a line each, kept
//! past the node's own life, so whoever holds something in a session's
//! name can be told that session is over.
//!
//! Long because the rules an end is judged by, the file that keeps
//! it and what is told of it are one record, read together.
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
//!
//! What reads this purges trees, so everything it can't know reads as
//! no end. The file says when it began, and a session that last
//! spoke before that is never noted: who left before then was kept
//! nowhere, so a file new, lost or unreadable knows nothing of the
//! sessions before it. None is told until this node has looked for
//! itself, nor after a look that couldn't read what says who is away
//! or parked, or a reading of the presences that came up short,
//! until one reads again; and one kept as ended is told only while
//! it still stands so as it is asked ([`Ends::ended`]). A node holds
//! one presence a session, so one kept as ended that another machine
//! then says anything of stands however that machine says, which
//! this node can't tell: it is kept as having left.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::{fs, io};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::forage;
use crate::record::Session;

pub mod how;

pub use how::Ending;

/// The kind of the records of sessions ended for good.
pub const KIND: &str = "end";

/// The fields of such a record that change while it lives: none.
pub const LIVE: [&str; 0] = [];

/// How long an end is kept: thirty days from when it was first seen,
/// and for as long after as its session is still seen ended here.
pub const KEPT_FOR: jiff::SignedDuration = jiff::SignedDuration::from_hours(30 * 24);

/// How long after a done file, a start's mark or another machine's
/// word of it a session may still say something here as it goes: a
/// quarter of an hour. One that says something later came back since.
pub const LEFT_WITHIN: jiff::SignedDuration = jiff::SignedDuration::from_mins(15);

/// How long after a carry was ordered its session may still say
/// something here before it leaves: an hour, as the record beside
/// this one takes a carry ([`super::CARRIED_WITHIN`]), since a carry
/// stands ordered while its session works on to where it can leave.
pub const CARRIED_WITHIN: jiff::SignedDuration =
    jiff::SignedDuration::from_millis(super::CARRIED_WITHIN);

/// The most the file of ends is read to, in bytes, and so the most
/// that is written of it.
const KEPT_MOST: u64 = 8 << 20;

/// `at` and `within` more, or the last time there is where that is
/// past it: a time no clock reaches says its session left, and stops
/// no look.
#[must_use]
pub fn by(at: jiff::Timestamp, within: jiff::SignedDuration) -> jiff::Timestamp {
    at.checked_add(within).unwrap_or(jiff::Timestamp::MAX)
}

/// The rules a node judges an end by, each by its word, as an end
/// keeps them once noted and the answer to how a session stands
/// says them ([`crate::wire::Stands::Ended`]). Where sessions run
/// as another account than the node: `seat`, a hold's end is the
/// end only of the session that hold is for, never of one a held
/// program said or named; and `spoke`, it is no word of that
/// session later than the session itself last said anything there.
pub const SEATED: [&str; 2] = ["seat", "spoke"];

/// Where sessions run as the node's own account, so a presence is
/// that account's own word: `own`, a hold's end is the end of the
/// session last seen running in it; and `seen`, it is no word of
/// that session later than this node last saw it running here
/// ([`super::Ran`]). An end that says `own` alone took it as one.
pub const OWN: [&str; 2] = ["own", "seen"];

/// Said after those two of an end judged of a session this node
/// watched: it saw the session running here, and each look since
/// read all it needed and kept what it saw of the session's leaving
/// ([`super::Ran`]), so the end was judged by every such look and
/// not by the last alone. An end without it was judged by what the
/// look that noted it could still read.
pub const LEAVING: &str = "leaving";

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
    /// What it last said in its place, as this node last read its presence
    /// there, or when this node last saw it running here where there are no
    /// places ([`super::Ran`]), where a hold's end says it went: a hold may
    /// outlive the session it ran.
    pub spoke: Option<jiff::Timestamp>,
    /// Why it counts ([`ENDED`], [`PARKED_UNWAKEABLE`]).
    pub why: &'static str,
}

impl Gone {
    /// When it last said anything here, where that reads as a time.
    fn said(&self) -> Option<jiff::Timestamp> {
        self.at.parse().ok()
    }

    /// The latest it could have said anything here: when it last
    /// said anything, and no later than [`Self::spoke`] where that
    /// is kept of it.
    fn last(&self) -> Option<jiff::Timestamp> {
        let said = self.said()?;
        Some(self.spoke.map_or(said, |spoke| spoke.min(said)))
    }
}

/// How the record keeps one session, as it is asked of it
/// ([`Ends::kept_of`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stood {
    /// Ended, and told as [`Ends::ended`] tells it, first seen so
    /// then, with the rules it was noted by ([`SEATED`], [`OWN`]):
    /// none where a node older than they are noted it.
    Ended(jiff::Timestamp, Vec<String>),
    /// Left for another machine: the one that started it, only where
    /// its start there was marked.
    Left(Option<String>),
}

/// What says a session left for another machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Left {
    /// The latest a session leaving by it could have said anything
    /// here: when it says so, and [`LEFT_WITHIN`] or
    /// [`CARRIED_WITHIN`] more.
    pub until: jiff::Timestamp,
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
    /// The latest of what says it left other than its newest
    /// carry's order: another machine's own word of it, the done
    /// file it wrote, the mark of its start elsewhere. Read only to
    /// keep with its seat ([`super::sessions_held::SessionsHeld::leaves`]), and by
    /// nothing that judges an end: a carry's order is kept with the
    /// carries, and a carry refused says no leaving, so what a
    /// refusal takes back is never kept beside it.
    pub beside: Option<Left>,
    /// Whether this node watched the session, where sessions have
    /// no places ([`super::Ran`]): an end judged of it then says
    /// [`LEAVING`].
    pub watched: bool,
    /// Whether something that could say it left went unread at
    /// this look ([`super::unread_at`]): the look didn't read all
    /// it needs of that session, which is watched no more.
    pub unread: bool,
}

impl Leaving {
    /// Whether what is seen says `one` went on: something says it
    /// left, and it said nothing here later than one leaving by that
    /// could have.
    #[must_use]
    pub fn went(&self, one: &Gone) -> bool {
        (self.left.as_ref()).is_some_and(|left| !Line::said_since(one, left.until))
    }
}

/// A line of the file of ends: a session, when it was first seen as
/// the line says, and what it last said here. One that says `why`
/// ended; one that says `until` went on, unless it says something
/// here after that, `to` where its start there was marked. `refused`
/// is when a carry it refused was ordered, so that carry says no
/// leaving once its refusal is cleared away. `left` is what a line
/// written before `until` said in its place, when what told of the
/// leaving said so, and is read as an hour before `until`; it is
/// written as `until` beside it, so a node taken back to the build
/// that reads `left` alone keeps each that left as having left.
/// `how`, `code`, `signal` and `how_from` say how the hold one that
/// ended did so in ended ([`Ending`]), where the node knew one; a node
/// taken back to a build from before them reads the line without
/// them and writes it so, and what reads a `how` that doesn't read
/// takes the line as saying none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Line {
    session: String,
    since: jiff::Timestamp,
    at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    why: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    until: Option<jiff::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    left: Option<jiff::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    refused: Option<jiff::Timestamp>,
    /// The rules the node that noted an end judged it by, as it
    /// noted it; none of one that left, nor of an end a node older
    /// than they are wrote.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    by: Vec<String>,
    #[serde(flatten)]
    how: Option<Ending>,
}

impl Line {
    /// The line as it is kept: one that says only `left` says `until`
    /// an hour on, and none that says neither that nor `why` is kept.
    fn read(mut self) -> Option<Self> {
        if let Some(left) = self.left.take() {
            self.until.get_or_insert(by(left, CARRIED_WITHIN));
        }
        (self.why.is_some() || self.until.is_some()).then_some(self)
    }

    /// Whether it has been kept for `settled_after` milliseconds at
    /// `now`.
    fn settled(&self, now: jiff::Timestamp, settled_after: i64) -> bool {
        now.as_millisecond() - self.since.as_millisecond() >= settled_after
    }

    /// Whether what `one` last said here is later than a session that
    /// left could have said by `until`.
    fn said_since(one: &Gone, until: jiff::Timestamp) -> bool {
        one.last().is_some_and(|at| at > until)
    }
}

/// The first line of the file: when it began, before which it knows
/// of no session.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Began {
    began: jiff::Timestamp,
}

/// What the record keeps, under its one lock.
#[derive(Debug)]
struct Kept {
    /// Each session's line, by its id.
    lines: HashMap<String, Line>,
    /// When the record began: nothing is known of a session that last
    /// said anything before it.
    began: jiff::Timestamp,
    /// Whether this node's last look read all it needed, so what is
    /// kept may be told.
    looked: bool,
    /// Whether what is kept is yet to be written.
    unwritten: bool,
    /// Whether the log was told that the file is at its most.
    full_said: bool,
}

/// The sessions this node has seen end for good, and those it saw
/// leave, by id; kept in a file where it names one.
#[derive(Debug)]
pub struct Ends {
    kept: Mutex<Kept>,
    /// Whether the node's last reading of the presences came up
    /// short, so that it says nothing of the sessions it left out.
    short: AtomicBool,
    /// Held while the file is written, so two writes never cross.
    writing: Mutex<()>,
    file: Option<PathBuf>,
}

impl Ends {
    /// None seen, beginning at `now`, and kept in `file` from here on
    /// where one is named.
    #[must_use]
    pub fn keeping_in(file: Option<PathBuf>, now: jiff::Timestamp) -> Self {
        Self::of(HashMap::new(), now, file)
    }

    fn of(lines: HashMap<String, Line>, began: jiff::Timestamp, file: Option<PathBuf>) -> Self {
        let kept = Kept {
            lines,
            began,
            looked: false,
            unwritten: true,
            full_said: false,
        };
        Self {
            kept: Mutex::new(kept),
            short: AtomicBool::new(false),
            writing: Mutex::default(),
            file,
        }
    }

    /// What `file` keeps, and kept there from here on; none, begun at
    /// `now`, where nothing stands there. A line that doesn't read as
    /// one is passed over, as is one that says a session ended that
    /// last said anything before the file began, and a file that
    /// says no beginning begins at `now`. One that says it began
    /// later than `now` began then all the same: a clock that went
    /// back says nothing of what the file knows. It is read where it
    /// is a plain file of [`KEPT_MOST`] bytes at most, never through
    /// a link.
    ///
    /// # Errors
    ///
    /// Where something stands at `file` that can't be read so, naming
    /// it: its caller keeps none and begins at `now`, so it knows
    /// neither who ended nor who left before, and says ended of none
    /// of them.
    pub fn kept_in(file: PathBuf, now: jiff::Timestamp) -> io::Result<Self> {
        let Some(bytes) = forage::read_at_most(&file, KEPT_MOST) else {
            return match fs::symlink_metadata(&file) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    Ok(Self::keeping_in(Some(file), now))
                }
                _ => Err(io::Error::other(format!(
                    "{:?} is no plain file of eight mebibytes at most",
                    file.display()
                ))),
            };
        };
        let mut said = bytes.split(|byte| *byte == b'\n');
        let began = said
            .next()
            .and_then(|line| serde_json::from_slice::<Began>(line).ok());
        let Some(Began { began }) = began else {
            // No beginning, so nothing it holds says who left before
            // now: none of it is kept.
            return Ok(Self::keeping_in(Some(file), now));
        };
        let lines = said
            .filter_map(|line| serde_json::from_slice::<Line>(line).ok())
            .filter_map(Line::read)
            .filter(|line| line.why.is_none() || line.at.parse().is_ok_and(|at| began <= at))
            .map(|line| (line.session.clone(), line))
            .collect();
        let ends = Self::of(lines, began, Some(file));
        ends.lock().unwritten = false;
        Ok(ends)
    }

    fn lock(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Tells no end until a look reads all it needs again: this one
    /// couldn't, so who stands, is parked or is away isn't known.
    pub fn blind(&self) {
        self.lock().looked = false;
    }

    /// Takes in whether the node's last reading of the presences was
    /// `whole`: held every presence there was, with no file of one
    /// read as none. One that came up short, or left a file out,
    /// says nothing of the sessions it missed, each of which may
    /// stand as it did, so no end is told from it, nor until a look
    /// at a whole one.
    pub fn heard(&self, whole: bool) {
        let mut kept = self.lock();
        self.short.store(!whole, Ordering::SeqCst);
        kept.looked &= whole;
    }

    /// Whether the node's last reading of the presences came up
    /// short or left one out ([`Self::heard`]).
    #[must_use]
    pub fn short(&self) -> bool {
        self.short.load(Ordering::SeqCst)
    }

    /// When the record began.
    #[must_use]
    pub fn began(&self) -> jiff::Timestamp {
        self.lock().began
    }

    /// Takes in one look at the sessions here, at `now`: each of
    /// `stand`, which stands here, is forgotten; each of `gone` is
    /// kept as ended from now, or as having left where `left` says
    /// so of it and it said nothing here later than one leaving
    /// could; and what is older than [`KEPT_FOR`] and seen gone no
    /// more is let go. One that last said anything before the record
    /// began, or at no time that reads, is never noted: who left
    /// before then was kept nowhere. One kept as ended that `away`
    /// names, as a session another machine says anything of, is
    /// kept as having left instead, by the latest `away` says it
    /// could have said anything here: how it stands is that
    /// machine's to say from then on, whatever it says and though it
    /// forgets it. `left` is handed when the carry
    /// a session is kept as having refused was ordered, and is asked
    /// with nothing held, since it reads files. One kept as having
    /// left stays so though nothing says it any more, until it says
    /// something here later than that. Answers whether anything it
    /// keeps changed, having written its file where that, or an
    /// earlier write that failed, left it behind.
    ///
    /// # Errors
    ///
    /// Where the file can't be written, naming it: what was seen is
    /// kept for this node's life all the same, and written at the
    /// next look.
    pub fn look(
        &self,
        stand: &HashSet<String>,
        gone: &[Gone],
        away: &HashMap<String, jiff::Timestamp>,
        left: &dyn Fn(&Gone, Option<jiff::Timestamp>) -> Leaving,
        (now, rules): (jiff::Timestamp, &[&str]),
    ) -> io::Result<bool> {
        let gone: Vec<&Gone> = (gone.iter())
            .filter(|one| !stand.contains(&one.session))
            .collect();
        let refused: Vec<Option<jiff::Timestamp>> = {
            let kept = self.lock();
            (gone.iter())
                .map(|one| kept.lines.get(&one.session).and_then(|line| line.refused))
                .collect()
        };
        let seen: Vec<Leaving> = (gone.iter().zip(refused))
            .map(|(one, refused)| left(one, refused))
            .collect();
        let changed = {
            let mut kept = self.lock();
            let before = kept.lines.clone();
            let began = kept.began;
            // One still seen gone keeps its line however old: a line
            // that says it left must not lapse into an end.
            let seen_gone = |session: &String| gone.iter().any(|one| one.session == *session);
            kept.lines.retain(|session, line| {
                !stand.contains(session)
                    && (now.duration_since(line.since) <= KEPT_FOR || seen_gone(session))
            });
            for (one, seen) in gone.iter().zip(seen) {
                let was = kept.lines.get(&one.session);
                let line = Self::judged(one, seen, was, (began, now), rules);
                match line {
                    Some(line) => kept.lines.insert(one.session.clone(), line),
                    None => kept.lines.remove(&one.session),
                };
            }
            for (session, until) in away {
                if let Some(line) = kept.lines.get_mut(session)
                    && line.why.take().is_some()
                {
                    line.until = Some(*until);
                    line.by.clear();
                    line.how = None;
                }
            }
            kept.looked = true;
            let changed = kept.lines != before;
            kept.unwritten |= changed;
            changed
        };
        self.write()?;
        Ok(changed)
    }

    /// The line to keep of `one`, seen gone at `now` with `seen` of
    /// its leaving and `kept` of it before, or none where nothing is
    /// known of it: it last said anything before the record `began`.
    /// An end noted now is judged by this node's `rules`, which it
    /// keeps, and [`LEAVING`] after them where `seen` says the
    /// session was watched; one kept as it was keeps what it was
    /// noted by.
    fn judged(
        one: &Gone,
        seen: Leaving,
        kept: Option<&Line>,
        (began, now): (jiff::Timestamp, jiff::Timestamp),
        rules: &[&str],
    ) -> Option<Line> {
        let Leaving {
            left,
            refused,
            watched,
            ..
        } = seen;
        let went = left.filter(|left| !Line::said_since(one, left.until));
        // Nothing it said here moved since it was kept as having
        // left, so nothing seen now says more than was kept, but
        // where it started: another machine's word of it moves each
        // minute it works there, and is no cause to write.
        if let Some(line) = kept.filter(|line| line.until.is_some() && line.at == one.at) {
            let to = (went.and_then(|went| went.to)).or_else(|| line.to.clone());
            return Some(Line { to, ..line.clone() });
        }
        let stood = kept.filter(|line| line.until.is_some());
        if let Some(went) = went {
            return Some(Line {
                session: one.session.clone(),
                since: stood.map_or(now, |line| line.since),
                at: one.at.clone(),
                why: None,
                until: Some(went.until),
                left: None,
                to: went.to.or_else(|| kept.and_then(|line| line.to.clone())),
                refused,
                by: Vec::new(),
                how: None,
            });
        }
        // It left, and nothing says so any more: it went on all the
        // same, unless it came back since.
        if let Some(line) = stood
            && line
                .until
                .is_some_and(|until| !Line::said_since(one, until))
        {
            return Some(Line {
                at: one.at.clone(),
                ..line.clone()
            });
        }
        if let Some(line) = kept.filter(|line| line.why.is_some() && line.at == one.at) {
            return Some(Line {
                refused,
                ..line.clone()
            });
        }
        // Who left before the record began was kept nowhere.
        one.said().filter(|said| *said >= began)?;
        Some(Line {
            session: one.session.clone(),
            since: now,
            at: one.at.clone(),
            why: Some(one.why.to_owned()),
            until: None,
            left: None,
            to: None,
            refused,
            by: (rules.iter().copied())
                .chain(watched.then_some(LEAVING))
                .map(str::to_owned)
                .collect(),
            how: None,
        })
    }

    /// Each session kept as ended for `settled_after` milliseconds at
    /// `now`, that `still` says is ended yet as it was kept, by its
    /// id and what it last said here: its id, when the node first
    /// saw it ended, in milliseconds, and its fields. None before
    /// this node has looked for itself, nor after a look that
    /// couldn't read what it needed ([`Self::blind`]): a line kept
    /// says what was so at the last look, and its session may stand
    /// again since.
    #[must_use]
    pub fn ended(
        &self,
        now: jiff::Timestamp,
        settled_after: i64,
        still: &dyn Fn(&str, &str) -> bool,
    ) -> Vec<(String, i64, Value)> {
        let kept = self.lock();
        if !self.tells(&kept) {
            return Vec::new();
        }
        let mut ended: Vec<(String, i64, Value)> = (kept.lines.values())
            .filter_map(|line| {
                let why = line.why.as_deref()?;
                let since = line.since.as_millisecond();
                (line.settled(now, settled_after) && still(&line.session, &line.at)).then(|| {
                    let mut fields = json!({
                        "session": line.session,
                        "since": line.since.to_string(),
                        "at": line.at,
                        "why": why,
                    });
                    how::told(line.how.as_ref(), &mut fields);
                    (line.session.clone(), since, fields)
                })
            })
            .collect();
        ended.sort_by(|one, other| one.0.cmp(&other.0));
        ended
    }

    /// Whether what is kept as ended may be told at all: this node
    /// has looked for itself, at a reading of every presence.
    fn tells(&self, kept: &Kept) -> bool {
        kept.looked && !self.short()
    }

    /// What `session` last said here, where anything is kept of it:
    /// that it ended here for good, or left. It was present here then.
    #[must_use]
    pub fn last_said(&self, session: &str) -> Option<String> {
        (self.lock().lines.get(session)).map(|line| line.at.clone())
    }

    /// When the carry `session` is kept as having refused was
    /// ordered, as [`Self::look`] hands it to what asks of a leaving.
    #[must_use]
    pub fn refused_of(&self, session: &str) -> Option<jiff::Timestamp> {
        (self.lock().lines.get(session)).and_then(|line| line.refused)
    }

    /// How `session` is kept, as [`Self::ended`] would tell it at
    /// `now`: as having left, whatever the last look read, since
    /// that keeps what is held in its name; as ended only where
    /// [`Self::ended`] lists it, by the same `settled_after` and
    /// `still`; and not at all otherwise.
    #[must_use]
    pub fn kept_of(
        &self,
        session: &str,
        now: jiff::Timestamp,
        settled_after: i64,
        still: &dyn Fn(&str, &str) -> bool,
    ) -> Option<Stood> {
        let kept = self.lock();
        let line = kept.lines.get(session)?;
        if line.until.is_some() {
            return Some(Stood::Left(line.to.clone()));
        }
        line.why.as_ref()?;
        let told =
            self.tells(&kept) && line.settled(now, settled_after) && still(&line.session, &line.at);
        told.then(|| Stood::Ended(line.since, line.by.clone()))
    }

    /// Writes all it keeps to its file, where it names one and what
    /// is kept is yet to be written, whole and then in its place
    /// ([`crate::carry::settle::put_whole`]): when it began, each
    /// session that left, then each that ended, newest first, for as
    /// many of those as fit in what is read of it ([`KEPT_MOST`]).
    /// An end past that is kept for this node's life alone, which
    /// the log says once.
    fn write(&self) -> io::Result<()> {
        let Some(file) = &self.file else {
            return Ok(());
        };
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let (said, unkept) = {
            let mut kept = self.lock();
            if !kept.unwritten {
                return Ok(());
            }
            kept.unwritten = false;
            let mut lines: Vec<&Line> = kept.lines.values().collect();
            lines.sort_by(|one, other| {
                (one.why.is_some(), other.since, &one.session).cmp(&(
                    other.why.is_some(),
                    one.since,
                    &other.session,
                ))
            });
            let began = Began { began: kept.began };
            let mut said = serde_json::to_string(&began).map_err(io::Error::other)?;
            said.push('\n');
            let mut unkept = 0;
            let most = usize::try_from(KEPT_MOST).unwrap_or(usize::MAX);
            for line in lines {
                let line = Line {
                    left: line.until,
                    ..line.clone()
                };
                let text = serde_json::to_string(&line).map_err(io::Error::other)?;
                // One that left is written whatever the file's size:
                // left out, a node started again could take it for
                // one that ended.
                if line.why.is_none() || said.len() + text.len() < most {
                    said.push_str(&text);
                    said.push('\n');
                } else {
                    unkept += 1;
                }
            }
            let first = unkept > 0 && !std::mem::replace(&mut kept.full_said, true);
            (said, first.then_some(unkept))
        };
        if let Some(unkept) = unkept {
            said!(
                "the file of the sessions this node saw end for good is at its most, so \
                 {unkept} of the oldest are kept for this node's life alone"
            );
        }
        crate::carry::settle::put_whole(file, said.as_bytes()).map_err(|error| {
            self.lock().unwritten = true;
            io::Error::other(format!("{:?}: {error}", file.display()))
        })
    }
}

/// What `file` keeps of the sessions ended for good
/// ([`Ends::kept_in`]), or, where it can't be read, none, begun now,
/// which the log says.
#[must_use]
pub fn kept_in(file: &Path) -> Ends {
    let now = jiff::Timestamp::now();
    let ends = Ends::kept_in(file.to_path_buf(), now).unwrap_or_else(|error| {
        said!(
            "the sessions this node saw end for good can't be read, so it knows of none \
             that ended or left before now, and says ended of none of them: {error}"
        );
        Ends::keeping_in(Some(file.to_path_buf()), now)
    });
    let began = ends.began();
    if now < began {
        said!(
            "the record of the sessions this node saw end for good says it began at \
             {began}, later than this node's clock reads, so it notes no session as \
             ended until then"
        );
    }
    ends
}

/// The sessions of `sessions` that a machine other than `here` says
/// anything of, by its own word or one relayed, each with the latest
/// it could have said anything here: [`LEFT_WITHIN`] after that
/// machine last heard it, or after `now` where that reads as no
/// time. A node holds one presence a session, so each stands however
/// that machine says. A stub another machine relayed counts as that
/// machine's word on purpose: it keeps an end back and makes none.
#[must_use]
pub fn away(
    sessions: &[Session],
    here: &str,
    now: jiff::Timestamp,
) -> HashMap<String, jiff::Timestamp> {
    (sessions.iter())
        .filter(|one| one.machine != here)
        .map(|one| {
            let at = one.at.parse().unwrap_or(now);
            (one.id.clone(), by(at, LEFT_WITHIN))
        })
        .collect()
}

/// The sessions parked here to be woken, read so that nothing unread
/// passes for no park: those the harness marked in `markers`, and
/// each a mark the node kept in `held` names, whatever is read of its
/// hold, since a hold whose record can't be read is in no list while
/// its holder may run. That is wider than what wakes a session
/// ([`crate::node::worker::stands`]), which counts a mark only where
/// a hold parked now lists it, on purpose: a mark that outlived its
/// hold keeps its session from reading ended, and makes no end.
///
/// # Errors
///
/// Where either folder is there and can't be listed, an entry of it
/// can't be read, or a mark in `held` is there and can't be read as
/// a small plain file: which session is parked can't be told then. A
/// mark that reads empty names none, as one its node is yet to
/// write.
pub fn parked(markers: &Path, held: &Path) -> io::Result<HashSet<String>> {
    let listed = |dir: &Path| -> io::Result<Vec<PathBuf>> {
        match fs::read_dir(dir) {
            Ok(entries) => entries
                .map(|entry| entry.map(|entry| entry.path()))
                .collect(),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(io::Error::other(format!("{:?}: {error}", dir.display()))),
        }
    };
    let named = |path: &Path, ext: &str| path.extension().is_some_and(|said| said == ext);
    let mut ids: HashSet<String> = (listed(markers)?.iter())
        .filter(|path| named(path, "json"))
        .filter_map(|path| Some(path.file_stem()?.to_str()?.to_owned()))
        .filter(|id| !id.starts_with('.'))
        .collect();
    for mark in listed(held)?.iter().filter(|path| named(path, "kept")) {
        let Some(said) = forage::read_at_most(mark, 4096) else {
            // Let go between the listing and the reading, it names
            // none; anything else there can't be told.
            let gone = fs::symlink_metadata(mark)
                .is_err_and(|error| error.kind() == io::ErrorKind::NotFound);
            if gone {
                continue;
            }
            return Err(io::Error::other(format!(
                "{:?} can't be read",
                mark.display()
            )));
        };
        let id = String::from_utf8_lossy(&said).trim().to_owned();
        if !id.is_empty() {
            ids.insert(id);
        }
    }
    Ok(ids)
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
