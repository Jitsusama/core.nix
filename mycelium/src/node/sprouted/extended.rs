//! One session to a hypha: what refuses a new session asked onto a
//! hypha that a session this node holds extends.
//!
//! Two asks begin a new session on a hypha that stands: a sprout
//! that names the hypha its session works (`quest`), at either
//! socket, and a start at the node's own socket whose command opens
//! a new pi told which hypha to load ([`LOADS`]), as a harness's
//! held spawn asks one. Each is refused before anything starts
//! where a session this node holds extends that hypha
//! ([`extends`]), in one sentence that names that session and ends
//! on the way that works on every machine: a sprout that names no
//! hypha, whose session makes a hypha of its own.
//!
//! The node judges by the sessions it holds whole, and asks no
//! other machine. Home holds every session of its realm so. A
//! worker holds its own machine's, its asker's among them, and
//! hears of most others by a stub, which says no hypha: one
//! extended only on another machine is not seen there, and nothing
//! is refused for it.
//!
//! An ask again is no second session either. An asker that heard
//! no answer asks again under the name it gave its start, and the
//! session that start began is by then the one that extends the
//! hypha; so an ask under a name the node holds a start by is left
//! to that start's own join, which answers it the session that
//! began ([`Shared::name_held`]).
//!
//! A handover is no second session and is refused nothing here. A
//! carry's arrival, a regrow and a session the node itself brings
//! back each reopen the session they move and open no new pi; the
//! node's own start for a desk with no cell is judged by its
//! feeder; and a hypha whose session ended, or whose machine no
//! link reaches, is extended by nobody the node can say runs.
//!
//! A start the person asks himself is refused nothing either: the
//! way the refusal ends on is a sprout, which a cell takes and a
//! hand at a launcher can't, so one session to a hypha binds what
//! cells start. A sprout is held to it whoever asks.

use crate::link::hyphae::tagged::tag_of;
use crate::node::{Shared, once, starts};
use crate::record::{Session, State};
use crate::sprout::{self, RefusedAt};
use crate::store::Store;
use crate::wire::{Answer, Sprout, Start};

/// What a line of the log says in place of the refusal
/// ([`refused`]), which says a cell back.
const EXTENDED: &str = "the hypha it names is one a session extends";

/// The variable a harness's held spawn tells a new pi the hypha it
/// loads by.
const LOADS: &str = "QUEST_WORKFLOW_AUTOLOAD_ID";

/// The most letters of a session's address the refusal says, twice
/// an address's own, so it stays under 240 bytes between machines
/// named as long as a worker's is.
const ADDRESS_SHOWN: usize = 12;

/// Whether `session` extends `hypha`: it says it works on the hypha
/// that word names, by its id or its tag, and it runs, or it parked
/// where a hold still keeps it, so a wake begins it again on that
/// hypha. One that ended, and one whose machine no link reaches,
/// extends none: nothing says either runs.
fn extends(session: &Session, hypha: &str) -> bool {
    let works = session.quest.as_deref();
    if works.is_none_or(|works| tag_of(works) != tag_of(hypha)) {
        return false;
    }
    match session.state {
        State::Busy | State::Idle => true,
        State::Ended => {
            let parked = session.presence["state"] == "parked";
            parked && session.presence["ended"].is_null() && session.held.is_some()
        }
        State::Unreachable => false,
    }
}

/// What refuses a new session asked onto `hypha` by the node of the
/// machine `here`, where one of `sessions` extends it
/// ([`extends`]): the oldest of them by its id, named by its
/// address.
fn refused<'a>(
    hypha: &str,
    sessions: impl Iterator<Item = &'a Session>,
    here: &str,
) -> Option<String> {
    let extender = sessions
        .filter(|session| extends(session, hypha))
        .min_by(|one, other| one.id.cmp(&other.id))?;
    let address: String = extender.address.chars().take(ADDRESS_SHOWN).collect();
    Some(format!(
        "{here} starts no second session on hypha {hypha}, which {address} extends, so nothing \
         was started: a sprout that names no hypha starts a session that makes a hypha of \
         its own"
    ))
}

/// What refuses a sprout at the own socket of the node on `here`
/// that asks a gift of the hypha it names: a gift is a worker
/// machine's to make for a lane it begins beside it, on its own
/// word, and this socket makes none, so it starts nothing where
/// one was asked. It ends on the ask that starts here.
pub(super) fn gives_none(here: &str) -> String {
    format!(
        "{here} gives no hypha on a sprout at its own socket, so nothing was started: ask \
         again without `give`, and its session is told the hypha all the same"
    )
}

/// The hypha the new pi that `command` opens is told to load, where
/// it is a harness's held spawn and no sprout's own command, and
/// the word is one a hypha's id is written as.
fn loads(command: &[String]) -> Option<&str> {
    if sprout::is_a_sprouts(command) || !starts::opens_a_new_pi(command) {
        return None;
    }
    let told = command.iter().find_map(|word| word.strip_prefix(LOADS));
    sprout::origin_cell(told?.strip_prefix('=')?).ok()
}

impl<S: Store> Shared<S> {
    /// What refuses a new session asked onto `hypha` under the name
    /// `once`, where its asker gave it one, by the sessions this
    /// node holds ([`refused`]); nothing of an ask again
    /// ([`Self::name_held`]).
    fn extended(&self, hypha: &str, once: Option<&str>) -> Option<String> {
        let why = refused(hypha, self.lock().state.each_session(), &self.machine)?;
        (!self.name_held(once)).then_some(why)
    }

    /// Whether an ask under the name `under` may be one asked again:
    /// the node holds a start by that word, landing, landed or
    /// unanswered ([`once::Onces::holds`]), or its book, read back
    /// by a node started again, keeps one that landed under it
    /// within the hour. It is judged by the word alone, before who
    /// asks is read, so another asker's ask under the same word is
    /// left to the start too, which begins it.
    pub(in crate::node) fn name_held(&self, under: Option<&str>) -> bool {
        let Some(said) = under else {
            return false;
        };
        let at = jiff::Timestamp::now().as_millisecond();
        let landed = |line: &starts::Kept| once::Onces::landed_under(line, said, at);
        self.onces.holds(said, at) || self.starts.newest(usize::MAX).iter().any(landed)
    }

    /// What refuses the sprout `asked` at the node's own socket for
    /// the hypha it names ([`Self::extended`]), its line said in the
    /// node's log first; nothing of one that names none, or that
    /// the node asks itself for a desk (`fed`).
    pub(super) fn sprout_extended(&self, asked: &Sprout, fed: bool) -> Option<Answer> {
        let hypha = asked.quest.as_deref().filter(|_| !fed)?;
        let why = self.extended(hypha, asked.once.as_deref())?;
        self.logs(|log| RefusedAt::Node.tell(EXTENDED, log));
        Some(Answer::Err(why))
    }

    /// Holds a sprout at a worker socket that names `hypha`, asked
    /// under the name `once` where it has one, to the same
    /// ([`Self::extended`]), before its asker's hold is read.
    ///
    /// # Errors
    ///
    /// In the words its asker hears, where a session this node
    /// holds extends that hypha, its line said in the log.
    pub(in crate::node) fn lane_extended(
        &self,
        hypha: Option<&str>,
        once: Option<&str>,
    ) -> Result<(), String> {
        let Some(why) = hypha.and_then(|hypha| self.extended(hypha, once)) else {
            return Ok(());
        };
        RefusedAt::Worker.say(EXTENDED);
        Err(why)
    }

    /// What refuses the start `asked` at the node's own socket,
    /// where it opens a new pi told to load a hypha ([`loads`])
    /// that a session this node holds extends
    /// ([`Self::extended`]); its caller refuses none the person
    /// asks himself.
    pub(in crate::node) fn loads_extended(&self, asked: &Start) -> Option<String> {
        self.extended(loads(&asked.command)?, asked.once.as_deref())
    }
}
