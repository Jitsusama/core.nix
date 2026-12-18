//! The place of each hold: the session a hold is for, on a machine whose
//! sessions run as another account than its node.
//!
//! On such a machine every presence is said on the node's worker
//! socket, by some process of the one account its seats share, and a
//! program a hold runs says one of any id it likes. Until 8 December
//! 2026 the record of every end ([`super::every`]) believed each: a
//! session a held program only said stood here, so a line that it
//! left was forgotten; it was the one last seen in that hold, so the
//! hold's end was its end; and one said to be parked, with nothing
//! marking the park, ended with no hold over (our rounds 000011 F13
//! and 000012 F1, F17, F18). What reads that record purges trees.
//!
//! A first mend asked whether a session's id said it began in the
//! hold, and whether the book of starts named it. It lost the true
//! ends of the fleet's own roads, each read in the tree: a fork's id
//! is made by the node before its hold begins; a carry's arrival is
//! booked as carried only on the machine it left; and an agents' machine's
//! place started again after its machine was is booked as a plain start.
//!
//! What a held program can't say is which hold its process runs in,
//! which the node reads of the kernel and keeps as the presence's
//! wake file; what a hold's holder kept of the command it was
//! started by; and what this node's clock read as it first saw a
//! session. So a session is a hold's place where the node first saw it in
//! that hold within [`FRESH_WITHIN`] of when its id says it began, as one
//! pi begins there, or a fork the node made, is; or where the command the
//! hold was started by names it ([`names`]), as a place started again, a
//! fork and a carry's arrival each are. A session has one place, the
//! latest. A start that names it moves it, and nothing else does: no hold
//! older than a session is given it later. The record then takes an end, a
//! park and a return only of a session in its own place, and what else a
//! presence says moves nothing, but for what it holds back: a hold's end is
//! the end of no place the node itself sees in a hold that lives here, or
//! running here in no hold, and one kept as ended that it sees so is
//! forgotten. A place started again by a command that doesn't name it (`pi
//! --continue`) keeps its old place, and runs. Nor is a hold's end the end
//! of a conversation a host ran in it, which the record never took it as:
//! its host is started again and takes it up with no command naming it.
//!
//! The places are kept in a file of the realm's own beside the ends
//! (`seats-<realm>.jsonl`, read with the file by the name it is to have:
//! [`super::either_name`]), past the node's life, each for as long as its
//! hold lives or is kept as ended and [`KEPT_FOR`] after. A node that finds
//! neither is the first here to keep places: what stood before it looked is
//! nobody's to prove, so at its first look it takes each session it finds
//! in a hold as that hold's place where its id says it began no earlier
//! than the hold did.
//!
//! A hold's command is its program's own word once that program
//! named it: on such a machine a held program asks the node to name
//! the command its hold starts next (`AgainOwn`), any session's, and
//! the holder keeps it as the hold's command from its next start. So
//! the node marks a hold as it finds it for such an ask, before
//! anything of the naming is written ([`SessionsHeld::name`]), and no
//! command of a marked hold places a session: what was placed there before
//! stays, and nothing is moved there. A naming of the hold's own session
//! again, and nothing more, marks none: the session its command names
//! ([`names`]), or where that names none the place taken first there
//! ([`SessionsHeld::first_of`]). It is that session started again in place,
//! and moves nothing. A node whose places can't be read knows of no mark,
//! so it takes no hold's command as its starter's word and marks each hold
//! it sees.
//!
//! A session a marked hold was rightly started for thus keeps an
//! older place. So a session a living hold's command names, whose place is
//! another hold, is claimed by that hold: once its place's hold is over it
//! stands for the record while the claim does, as one seen living out of
//! its place stands, unless it is kept as having left, something says it
//! went on as that hold ended, or another machine says anything of it. A
//! command naming a session thus keeps an end back, and makes none.
//!
//! A hold may outlive the session it was for: the program goes,
//! carried to another machine, and the holder waits, the node
//! keeping the seat's presence standing past a hang-up while the
//! hold lives, or parked where its last word was that it parked, as
//! a session leaves on a carry. Until 8 December 2026 such a hold's
//! end was read as its seat saying something here then, so a seat
//! carried away whose hold ended later than one leaving could still
//! speak here was noted ended while it ran where it went (our round
//! 000016 F16). So the node keeps what each session last said in
//! its seat, its presence's own word and not the node's keeping of
//! it, and a hold's end is no word of its seat later than that
//! ([`SessionsHeld::spoke_of`]): one that said nothing there since it left
//! is kept as having left.
//!
//! What this does not close: a session of another machine that a
//! held program says within [`FRESH_WITHIN`] of its beginning, and a
//! start asked of this node that names a session and runs another
//! program than the one that session is. Each wants a start or a
//! session minutes old, where a presence alone did before.
//!
//! The node sees a session in a hold at each look, a minute apart,
//! and as it keeps a presence said on its worker socket
//! ([`at_presence`]), so one that names itself again inside its
//! first minute is its hold's own already.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};

use super::every::{LEFT_WITHIN, Leaving, Left, by};

mod at_presence;

/// How long after a session's id says it began the node may first
/// see it in a hold and take it as begun there: a look comes each
/// minute, and a fork's id is made before its hold is, which may wait
/// for room.
pub const FRESH_WITHIN: jiff::SignedDuration = jiff::SignedDuration::from_mins(15);

/// How far ahead of this node's clock an id may say it began: its
/// maker read the same clock.
const AHEAD: jiff::SignedDuration = jiff::SignedDuration::from_secs(2);

/// How long a place is kept once its hold neither lives nor is kept as
/// ended: as long as an end is.
pub const KEPT_FOR: jiff::SignedDuration = super::every::KEPT_FOR;

/// How far behind the newest sight of its hold a place's kept sight may
/// fall before it is written again.
const SEEN_EVERY: jiff::SignedDuration = jiff::SignedDuration::from_hours(24);

/// The most bytes of the file read.
const KEPT_MOST: u64 = 8 * 1024 * 1024;

/// The words of a command that name the session it starts: pi's to
/// take up one that ran before, and to begin one by a given id.
const NAMING: [&str; 2] = ["--session", "--session-id"];

/// A session's place, as the file keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct SessionHeld {
    session: String,
    hold: String,
    /// When the node took it as that hold's.
    since: jiff::Timestamp,
    /// When the node last knew of its hold, living or kept as ended,
    /// to within [`SEEN_EVERY`].
    seen: jiff::Timestamp,
    /// Whether it last said, in its place, that it is a conversation a host
    /// runs: the hold's end is no end of such a one.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    hosted: bool,
    /// What it last said in its place, as its presence there said when the
    /// node last read it: kept at each look, and written once a look finds
    /// its presence there no more. None where no node read one since it
    /// kept this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    spoke: Option<jiff::Timestamp>,
    /// The leaving a look saw of it while it stood in its place, kept since
    /// what said so may be cleared away before its hold ends, and is found
    /// through its presence alone where no carry of it was kept here.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "went_or_none"
    )]
    left: Option<Went>,
}

/// The leaving a place's line keeps, or none where what it keeps under that
/// word reads as none: a place is its hold's whatever else its line says,
/// so a word of it that doesn't read costs that word and never the place.
fn went_or_none<'de, D: serde::Deserializer<'de>>(line: D) -> Result<Option<Went>, D::Error> {
    let said = serde_json::Value::deserialize(line)?;
    Ok(serde_json::from_value(said).ok())
}

/// A leaving kept with a seat: the latest its session could have
/// said anything here leaving by it, and the machine it started on
/// where its start there was marked ([`Left`]). Only what something
/// beside a carry's order said is ever kept so: a carry's order is
/// kept with the carries, and a refusal of it takes nothing here
/// back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Went {
    until: jiff::Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    to: Option<String>,
}

/// The longest name of a machine kept as where a place started, as long as
/// a mesh name gets.
const TO_MOST: usize = 64;

/// `to`, the machine a mark says a place started on, where it is a
/// machine's name and no longer than one: the mark is a file any program of
/// the place's account writes, so nothing else of it is kept.
pub(super) fn named(to: Option<&String>) -> Option<String> {
    to.filter(|to| to.len() <= TO_MOST && crate::store::folders::safe(to).is_ok())
        .cloned()
}

/// A hold whose program named the command it starts next, as the
/// file keeps it.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Named {
    named: String,
    /// When the node last knew of that hold, as a place's `seen`.
    seen: jiff::Timestamp,
}

/// A session found here at a look, by its presence.
#[derive(Debug, Clone, Copy)]
pub struct Found<'a> {
    /// Its id.
    pub session: &'a str,
    /// The hold its presence is in, by the node's own word.
    pub hold: &'a str,
    /// Whether it says it is a conversation a host runs.
    pub hosted: bool,
    /// Whether the record of every end keeps it as having left for
    /// another machine: the first look of all takes no such one.
    pub left: bool,
    /// When it last said anything, as its presence says, where that
    /// reads as a time.
    pub spoke: Option<jiff::Timestamp>,
}

/// A hold living here, as its holder keeps it.
#[derive(Debug, Clone, Copy)]
pub struct Hold<'a> {
    /// Its id.
    pub id: &'a str,
    /// The command it was started by.
    pub command: &'a [String],
    /// When it began, as an RFC 3339 time.
    pub since: &'a str,
}

#[derive(Debug)]
struct Kept {
    sessions_held: BTreeMap<String, SessionHeld>,
    /// The holds whose program named the command they start next,
    /// each with when the node last knew of it, living or kept as
    /// ended, to within [`SEEN_EVERY`]. A marked hold the holder's
    /// list leaves out for a while is marked still.
    named: BTreeMap<String, jiff::Timestamp>,
    /// The holds that lived here at the last look.
    live: BTreeSet<String>,
    /// Each session a living hold's command names whose place is another
    /// hold, with that living hold: kept while it lives and names the
    /// session, and while it is neither living nor kept as ended, as one
    /// the holder's list leaves out for a while.
    claims: BTreeMap<String, String>,
    /// The sessions whose presence the last look found in their
    /// places.
    present: BTreeSet<String>,
    /// Whether no node here kept places before this one looked.
    first: bool,
    /// Whether what was kept here couldn't be read, so which holds
    /// were marked isn't known: no hold's command is trusted then.
    blind: bool,
    unwritten: bool,
}

/// The places a node keeps.
#[derive(Debug)]
pub struct SessionsHeld {
    kept: Mutex<Kept>,
    file: Option<PathBuf>,
    /// Held while the file is written, so two writes never cross: a
    /// look and a marking come on different threads.
    writing: Mutex<()>,
}

/// When the session of `id` began, where its id is one pi makes: a
/// UUID version 7, whose first 48 bits are the milliseconds since
/// 1970 it was made at. None of any other id, which says nothing of
/// when its session began.
#[must_use]
pub fn begun(id: &str) -> Option<jiff::Timestamp> {
    let hex: String = id.chars().filter(|c| *c != '-').collect();
    let shaped = hex.len() == 32
        && hex.bytes().all(|c| c.is_ascii_hexdigit())
        && hex.as_bytes().get(12) == Some(&b'7');
    let millis = i64::from_str_radix(hex.get(..12).filter(|_| shaped)?, 16).ok()?;
    jiff::Timestamp::from_millisecond(millis).ok()
}

/// Whether `command`, as a hold's holder kept it, names `session` as
/// the one it starts: after one of pi's words for it, whatever runs
/// pi, or as the session a carry's arrival brings
/// ([`crate::carry::arrives`]).
#[must_use]
pub fn names(command: &[String], session: &str) -> bool {
    named_by(command).contains(&session)
}

/// Every session `command` names as the one it starts, each as
/// [`names`] reads it, and none that is no word at all: a sprout's,
/// whose pi makes its own id, names none.
#[must_use]
pub fn named_by(command: &[String]) -> Vec<&str> {
    let after = command
        .windows(2)
        .filter(|pair| NAMING.contains(&pair[0].as_str()))
        .map(|pair| pair[1].as_str());
    let joined = command.iter().filter_map(|word| {
        let (flag, named) = word.split_once('=')?;
        NAMING.contains(&flag).then_some(named)
    });
    let arrives = crate::carry::arrives(command).map(|one| one.session);
    (after.chain(joined).chain(arrives))
        .filter(|named| !named.is_empty())
        .collect()
}

impl SessionsHeld {
    /// None kept, and kept in `file` from here on where one is named;
    /// `first` where no node here kept places before.
    #[must_use]
    pub fn keeping_in(file: Option<PathBuf>, first: bool) -> Self {
        let kept = Kept {
            sessions_held: BTreeMap::new(),
            named: BTreeMap::new(),
            live: BTreeSet::new(),
            claims: BTreeMap::new(),
            present: BTreeSet::new(),
            first,
            blind: false,
            unwritten: false,
        };
        Self {
            kept: Mutex::new(kept),
            file,
            writing: Mutex::new(()),
        }
    }

    /// These, as kept by a node that couldn't read what was kept
    /// before it: no hold's command places a session, since a hold whose
    /// program named its command can't be told from another, and each hold
    /// it sees is marked so for those after it.
    #[must_use]
    pub fn trusting_none(self) -> Self {
        self.lock().blind = true;
        self
    }

    /// What `file` keeps with what the file by its other name does
    /// ([`super::either_name`]), and kept in `file` from here on;
    /// none, as the first node here to keep places, where nothing stands at
    /// either. A mark in either stands, and a session both keep is where it
    /// was taken later, or as `file` says where neither is later. A line
    /// that doesn't read as a place is passed over. Each is read where it
    /// is a plain file of [`KEPT_MOST`] bytes at most, never through a
    /// link.
    ///
    /// # Errors
    ///
    /// Where something stands at either that can't be read so, naming
    /// it: its caller keeps none, and is not the first, so it takes
    /// no session as a hold's that it does not see begin or named.
    pub fn kept_in(file: PathBuf) -> io::Result<Self> {
        let read = super::either_name::read(&file, KEPT_MOST).map_err(|unread| {
            let unread = unread.display();
            io::Error::other(format!(
                "{unread:?} is no plain file of eight mebibytes at most"
            ))
        })?;
        let Some(bytes) = read else {
            return Ok(Self::keeping_in(Some(file), true));
        };
        let lines = || bytes.split(|byte| *byte == b'\n');
        let mut sessions_held = BTreeMap::<String, SessionHeld>::new();
        for one in lines().filter_map(|line| serde_json::from_slice::<SessionHeld>(line).ok()) {
            if (sessions_held.get(&one.session)).is_none_or(|kept| kept.since <= one.since) {
                sessions_held.insert(one.session.clone(), one);
            }
        }
        let mut named = BTreeMap::<String, jiff::Timestamp>::new();
        for one in lines().filter_map(|line| serde_json::from_slice::<Named>(line).ok()) {
            let seen = named.entry(one.named).or_insert(one.seen);
            *seen = one.seen.max(*seen);
        }
        let kept = Kept {
            sessions_held,
            named,
            live: BTreeSet::new(),
            claims: BTreeMap::new(),
            present: BTreeSet::new(),
            first: false,
            blind: false,
            unwritten: false,
        };
        Ok(Self {
            kept: Mutex::new(kept),
            file: Some(file),
            writing: Mutex::new(()),
        })
    }

    fn lock(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Marks `hold`, at `now`, as one whose program named the
    /// command it starts next: from here on no command of it places a
    /// session. The mark is let go as a place is, [`KEPT_FOR`] after the
    /// node last knew of that hold.
    ///
    /// # Errors
    ///
    /// Where the file can't be written, naming it: the mark is kept
    /// for this node's life all the same, and written at the next
    /// look.
    pub fn name(&self, hold: &str, now: jiff::Timestamp) -> io::Result<()> {
        {
            let mut kept = self.lock();
            if !kept.named.contains_key(hold) {
                kept.named.insert(hold.to_owned(), now);
                kept.unwritten = true;
            }
        }
        self.write()
    }

    /// Whether `hold` is marked ([`Self::name`]): the node found
    /// it, an agent's fence about it, for a process below its
    /// program that asked to name the command the hold starts next,
    /// whatever became of the naming after, so what the
    /// node's book says of the hold's first start is no word of what
    /// runs there now. Every hold is, to a node that couldn't read
    /// what was kept before it ([`Self::trusting_none`]), from
    /// before its first look: it can't tell a marked hold from
    /// another.
    #[must_use]
    pub fn is_marked(&self, hold: &str) -> bool {
        let kept = self.lock();
        kept.blind || kept.named.contains_key(hold)
    }

    /// Each session a living hold's command names whose place is another
    /// hold, as the last look found: the end of the hold that is its place
    /// is no end of it meanwhile.
    #[must_use]
    pub fn claimed(&self) -> Vec<String> {
        self.lock().claims.keys().cloned().collect()
    }

    /// Whether the place of `session` is a hold that lived here at the last
    /// look.
    #[must_use]
    pub fn hold_lives(&self, session: &str) -> bool {
        let kept = self.lock();
        (kept.sessions_held.get(session)).is_some_and(|held_in| kept.live.contains(&held_in.hold))
    }

    /// Takes in one look, at `now`: each of `found`, a session with the
    /// hold its presence here is in by the node's own word, is given
    /// that hold as its place where it has none and is seen as it begins,
    /// or where the hold's command names it, whatever place it had, unless
    /// that hold's program named its command ([`Self::name`]); `live` are
    /// the holds living here, and `over` those kept as ended. One in its
    /// place is kept as a host's conversation or not as it says now. A
    /// place whose hold is neither living nor kept is let go [`KEPT_FOR`]
    /// after the node last knew of it.
    ///
    /// # Errors
    ///
    /// Where the file can't be written, naming it: what was seen is
    /// kept for this node's life all the same, and written at the
    /// next look.
    pub fn look(
        &self,
        found: &[Found<'_>],
        live: &[Hold<'_>],
        over: &[&str],
        now: jiff::Timestamp,
    ) -> io::Result<()> {
        {
            let mut kept = self.lock();
            let first = std::mem::replace(&mut kept.first, false);
            kept.unwritten |= first;
            let mut moved = false;
            if kept.blind {
                for hold in live {
                    if !kept.named.contains_key(hold.id) {
                        kept.named.insert(hold.id.to_owned(), now);
                        moved = true;
                    }
                }
            }
            // What each place last said is its presence's own word, read
            // wherever that presence is in its place, its hold living or
            // over, so no reading of one look takes another time for it.
            let mut present = BTreeSet::new();
            for one in found {
                let held_in = kept.sessions_held.get_mut(one.session);
                if let Some(held_in) = held_in.filter(|held_in| held_in.hold == one.hold) {
                    held_in.spoke = one.spoke.or(held_in.spoke);
                    present.insert(one.session.to_owned());
                }
            }
            // One seen there no more: what it last said is written.
            moved |= kept.present.difference(&present).next().is_some();
            kept.present = present;
            for one in found {
                let Some(hold) = live.iter().find(|hold| hold.id == one.hold) else {
                    continue;
                };
                let trusted = !kept.named.contains_key(hold.id);
                let held_in = kept.sessions_held.get_mut(one.session);
                let unheld = held_in.is_none();
                if let Some(held_in) = held_in.filter(|held_in| held_in.hold == hold.id) {
                    moved |= held_in.hosted != one.hosted;
                    held_in.hosted = one.hosted;
                    continue;
                }
                let found_first = first && !one.left && began_in(one.session, hold.since);
                let begins = unheld && (fresh(one.session, now) || found_first);
                if begins || (trusted && names(hold.command, one.session)) {
                    let held_in = SessionHeld {
                        session: one.session.to_owned(),
                        hold: hold.id.to_owned(),
                        since: now,
                        seen: now,
                        hosted: one.hosted,
                        spoke: one.spoke,
                        left: None,
                    };
                    kept.present.insert(held_in.session.clone());
                    kept.sessions_held.insert(held_in.session.clone(), held_in);
                    moved = true;
                }
            }
            let known = |hold: &str| live.iter().any(|one| one.id == hold) || over.contains(&hold);
            kept.live = live.iter().map(|one| one.id.to_owned()).collect();
            // Whether what was last known of `hold` at `seen` is kept:
            // while it is known, and for a while after.
            let mut keeps = |hold: &str, seen: &mut jiff::Timestamp| {
                if known(hold) {
                    if now.duration_since(*seen) > SEEN_EVERY {
                        *seen = now;
                        moved = true;
                    }
                    return true;
                }
                let keep = now.duration_since(*seen) <= KEPT_FOR;
                moved |= !keep;
                keep
            };
            kept.named.retain(|hold, seen| keeps(hold, seen));
            kept.sessions_held
                .retain(|_, held_in| keeps(&held_in.hold, &mut held_in.seen));
            kept.unwritten |= moved;
            kept.claim(live, over);
        }
        self.write()
    }

    /// What `session` last said in its place, as the node last read its
    /// presence there, or, where none kept that, when it was taken as its
    /// hold's; none of a session with no place. A hold's end is no word of
    /// its place later than this ([`super::every::Gone::spoke`]).
    #[must_use]
    pub fn spoke_of(&self, session: &str) -> Option<jiff::Timestamp> {
        (self.lock().sessions_held.get(session)).map(|one| one.spoke.unwrap_or(one.since))
    }

    /// Takes in what one look, at `now`, saw of the leaving of each
    /// session standing in its seat, as `seen` pairs them: of each,
    /// only what something beside its newest carry's order said
    /// ([`Leaving::beside`]). One that covers what the session last
    /// said there is kept with its seat, where what is kept doesn't
    /// cover that already: another machine's word moves each minute
    /// and is no cause to write. Where nothing seen covers it, what
    /// was kept stays until its session speaks on past it: what
    /// said a seat left may be cleared away while it stands. One is
    /// kept as no later than such a sign seen at `now` could say,
    /// [`LEFT_WITHIN`] on: what says a seat left may be a file
    /// timed as its writer likes.
    ///
    /// # Errors
    ///
    /// Where the file can't be written, as [`Self::look`].
    pub fn leaves(&self, seen: &[(&str, Leaving)], now: jiff::Timestamp) -> io::Result<()> {
        {
            let mut kept = self.lock();
            let mut moved = false;
            let most = by(now, LEFT_WITHIN);
            for (session, leaving) in seen {
                let Some(one) = kept.sessions_held.get_mut(*session) else {
                    continue;
                };
                let spoke = one.spoke.unwrap_or(one.since);
                let was = one.left.take();
                let stands = was.as_ref().is_some_and(|went| went.until >= spoke);
                let left = (leaving.beside.as_ref()).filter(|left| left.until >= spoke);
                one.left = match (left, &was) {
                    (Some(left), Some(went)) if stands => Some(Went {
                        until: went.until,
                        to: went.to.clone().or_else(|| named(left.to.as_ref())),
                    }),
                    (Some(left), _) => Some(Went {
                        until: left.until.min(most),
                        to: named(left.to.as_ref()),
                    }),
                    (None, Some(_)) if stands => was.clone(),
                    (None, _) => None,
                };
                moved |= one.left != was;
            }
            kept.unwritten |= moved;
        }
        self.write()
    }

    /// What `seen` says of the leaving of `session`, with the leaving
    /// kept with its seat ([`Self::leaves`]) where one is: the later
    /// of the two, and the machine it started on from whichever says
    /// one. What is kept is never a carry's order, so a carry `seen`
    /// says it refused takes nothing of it back.
    #[must_use]
    pub fn with_left(&self, session: &str, mut seen: Leaving) -> Leaving {
        let kept = self.lock();
        let Some(went) = (kept.sessions_held.get(session)).and_then(|one| one.left.as_ref()) else {
            return seen;
        };
        let said = seen.left.take();
        let until = said
            .as_ref()
            .map_or(went.until, |left| left.until.max(went.until));
        let to = said.and_then(|left| left.to).or_else(|| went.to.clone());
        seen.left = Some(Left { until, to });
        seen
    }

    /// Whether `hold` is the place of `session`.
    #[must_use]
    pub fn sits(&self, session: &str, hold: &str) -> bool {
        (self.lock().sessions_held.get(session)).is_some_and(|held_in| held_in.hold == hold)
    }

    /// The hold that is the place of `session`, and whether it last said
    /// there that it is a conversation a host runs.
    #[must_use]
    pub fn hold_of(&self, session: &str) -> Option<(String, bool)> {
        (self.lock().sessions_held.get(session))
            .map(|held_in| (held_in.hold.clone(), held_in.hosted))
    }

    /// Whether `hold` is the place of `session` and of no other session
    /// this record keeps, running there or not, whatever either says of a
    /// host: a book names one starter of a hold, and of two placed in one
    /// it can't say which it started.
    #[must_use]
    pub fn sits_alone(&self, session: &str, hold: &str) -> bool {
        let kept = self.lock();
        let mut its = (kept.sessions_held.values()).filter(|held_in| held_in.hold == hold);
        its.next().is_some_and(|one| one.session == session) && its.next().is_none()
    }

    /// The sessions whose place `hold` is, less each conversation a host
    /// runs: those `hold`'s end is the end of.
    #[must_use]
    pub fn of(&self, hold: &str) -> Vec<String> {
        let kept = self.lock();
        let its =
            (kept.sessions_held.values()).filter(|held_in| held_in.hold == hold && !held_in.hosted);
        its.map(|one| one.session.clone()).collect()
    }

    /// The session whose place `hold` was first, where the node took it
    /// alone: the one placed there before every other still placed there,
    /// at a look that placed no other there, and no conversation a host
    /// runs. None where a look first placed two there, since which of them
    /// the hold was started for is nobody's to tell, and none of a hold
    /// with no place. It rests on what presences said: a place is taken of
    /// one, and what a place says of a host is its presence's word at the
    /// last look.
    #[must_use]
    pub fn first_of(&self, hold: &str) -> Option<String> {
        let kept = self.lock();
        let mut its: Vec<&SessionHeld> = (kept.sessions_held.values())
            .filter(|held_in| held_in.hold == hold)
            .collect();
        its.sort_by_key(|one| one.since);
        let first = its.first()?;
        let alone = its.get(1).is_none_or(|next| next.since != first.since);
        (alone && !first.hosted).then(|| first.session.clone())
    }

    fn write(&self) -> io::Result<()> {
        let Some(file) = &self.file else {
            return Ok(());
        };
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let said = {
            let mut kept = self.lock();
            if !kept.unwritten {
                return Ok(());
            }
            kept.unwritten = false;
            let mut said = String::new();
            for one in kept.sessions_held.values() {
                said.push_str(&serde_json::to_string(one).map_err(io::Error::other)?);
                said.push('\n');
            }
            for (hold, seen) in &kept.named {
                let named = Named {
                    named: hold.clone(),
                    seen: *seen,
                };
                said.push_str(&serde_json::to_string(&named).map_err(io::Error::other)?);
                said.push('\n');
            }
            said
        };
        crate::carry::settle::put_whole(file, said.as_bytes()).map_err(|error| {
            self.lock().unwritten = true;
            io::Error::other(format!("{:?}: {error}", file.display()))
        })
    }
}

impl Kept {
    /// Takes in which sessions the holds `live` claim, those `over`
    /// being kept as ended: each placed session a living hold's command
    /// names whose place is another hold. A claim stands while its hold
    /// lives and names the session still, and while that hold is neither
    /// living nor kept as ended.
    fn claim(&mut self, live: &[Hold<'_>], over: &[&str]) {
        let sessions_held = &self.sessions_held;
        self.claims.retain(|session, hold| {
            let stands = match live.iter().find(|one| one.id == hold.as_str()) {
                Some(one) => names(one.command, session),
                None => !over.contains(&hold.as_str()),
            };
            stands
                && sessions_held
                    .get(session)
                    .is_some_and(|held_in| held_in.hold != *hold)
        });
        for held_in in self.sessions_held.values() {
            let claims = (live.iter())
                .find(|hold| hold.id != held_in.hold && names(hold.command, &held_in.session));
            if let Some(hold) = claims {
                (self.claims).insert(held_in.session.clone(), hold.id.to_owned());
            }
        }
    }
}

/// Whether the node, seeing the session of `id` for the first time at
/// `now`, sees it as it begins: its id says it began no longer ago
/// than [`FRESH_WITHIN`], and not after now.
fn fresh(id: &str, now: jiff::Timestamp) -> bool {
    begun(id).is_some_and(|began| {
        let ago = now.duration_since(began);
        -AHEAD <= ago && ago <= FRESH_WITHIN
    })
}

/// Whether the session of `id` began no earlier than a hold that
/// began at `since`, as its id says, to the millisecond an id keeps.
/// Not where either time can't be read.
fn began_in(id: &str, since: &str) -> bool {
    let hold = since.parse::<jiff::Timestamp>().ok();
    begun(id)
        .zip(hold)
        .is_some_and(|(session, hold)| session.as_millisecond() >= hold.as_millisecond())
}

/// What `file` keeps of the places ([`SessionsHeld::kept_in`]), or, where
/// it can't be read, none, not as the first here to keep them and trusting
/// no hold's command ([`SessionsHeld::trusting_none`]), which the log says.
#[must_use]
pub fn kept_in(file: &Path) -> SessionsHeld {
    SessionsHeld::kept_in(file.to_path_buf()).unwrap_or_else(|error| {
        said!(
            "the seats of the holds here can't be read, so this node takes a session as a \
             hold's only as it sees it begin there, and notes no end of any other: {error}"
        );
        SessionsHeld::keeping_in(Some(file.to_path_buf()), false).trusting_none()
    })
}
