//! Whether what a session of this machine wrote may leave it: the
//! one judge for a road that sends a session's words to another
//! machine. A node keeps sessions that are no work of the realm it
//! serves, since a session presents to its machine's first realm
//! unless it is told another, and what one wrote can't be taken
//! back once it is sent. So a session's words leave only where the
//! session is shown to be the realm's work by its quest: this
//! node's own record lists the session on a quest, that quest's
//! README names this node's own realm as its realm
//! ([`realm_named`]), and the quest is one whose documents this
//! node sends by name ([`super::kept_home`]). The realm is asked
//! as well as the mark because a store holds quests that say no
//! realm, a person's own among them, and few of those are marked
//! to stay: what isn't said to be this realm's is not shown to be.
//! Everything else stays, and what can't be read is read as
//! staying: a session on no quest, one the record doesn't list, a
//! quest that names no realm or another's, one that keeps its
//! documents home, and one whose README or store can't be read.
//! Nothing is asked of which machine would be sent them.
//!
//! The judge is asked by the road the words would leave by
//! ([`Road`]) and answers why they stay ([`Stays`]), and each
//! answer is kept by its day ([`super::judged`]) and said in the
//! log, once a day for each road, session and answer. A refusal
//! alone can't be counted to any use: a person's own session kept
//! back is the judge working, and the realm's work kept back for
//! want of a line in its quest is a fault to mend, and only the
//! reason tells the two apart. The reason is for this machine's
//! record and log; what a road says to the one it refuses is the
//! road's own, and should tell no asker which quest a session is
//! on or what to write in one.

use std::fs;
use std::io::Read as _;

use super::{README_READ, judged, opened};
use crate::node::Shared;
use crate::store::Store;

/// A road a session's words leave this machine by, as the judge
/// is asked and its record names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::node) enum Road {
    /// A session of another machine reading what one here wrote,
    /// over a link ([`crate::node::entries`]).
    Entries,
}

impl Road {
    /// Its name in the day's record.
    const fn name(self) -> &'static str {
        match self {
            Self::Entries => "entries",
        }
    }

    /// How the log says it.
    const fn said(self) -> &'static str {
        match self {
            Self::Entries => "a read across a link",
        }
    }
}

/// Why what a session wrote stays on this machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::node) enum Stays {
    /// This node's record shows the session on no quest, or lists
    /// no such session.
    NoQuest,
    /// This node keeps no store of quests to read one in.
    NoStore,
    /// The quest's README doesn't name this node's realm as its
    /// own, or can't be read to say so.
    NotShown,
    /// The quest names this node's realm and is marked to keep its
    /// documents home.
    KeptHome,
}

impl Stays {
    /// Its name in the day's record.
    const fn name(self) -> &'static str {
        match self {
            Self::NoQuest => "no-quest",
            Self::NoStore => "no-store",
            Self::NotShown => "not-shown",
            Self::KeptHome => "kept-home",
        }
    }

    /// How the log says it.
    const fn why(self) -> &'static str {
        match self {
            Self::NoQuest => "this node's record shows it on no quest",
            Self::NoStore => "this node keeps no store of quests to show it by",
            Self::NotShown => "its quest's README doesn't name this node's realm",
            Self::KeptHome => "its quest keeps its documents home",
        }
    }
}

impl<S: Store> Shared<S> {
    /// Whether `to` is one of the person's own lasting machines:
    /// none is held so yet.
    #[cfg(test)]
    pub(in crate::node) fn is_the_persons_own(&self, to: &str) -> bool {
        to.is_empty() && self.machine.is_empty()
    }

    /// Whether what `session` wrote may be sent to another machine
    /// by `road`: this node's record lists it on a quest whose
    /// README names this node's realm and whose documents this
    /// node sends by name. Why not, where that can't be shown. The
    /// answer is kept by its day and said in the log
    /// ([`Self::judged_once`]).
    ///
    /// # Errors
    ///
    /// Why the session's words stay on this machine.
    pub(in crate::node) fn words_may_leave(&self, road: Road, session: &str) -> Result<(), Stays> {
        let answered = self.shown_to_leave(session);
        self.judged_once(road, session, answered.err());
        answered
    }

    /// [`Self::words_may_leave`], keeping nothing of its answer. A
    /// quest's realm is asked before its mark, so one that can't be
    /// read is not shown rather than kept home.
    fn shown_to_leave(&self, session: &str) -> Result<(), Stays> {
        let quest = (self.lock().state.each_session())
            .find(|one| one.id == session)
            .and_then(|one| one.quest.clone())
            .ok_or(Stays::NoQuest)?;
        let places = self.shares.as_deref().ok_or(Stays::NoStore)?;
        let named = opened(&places.quests, &quest)
            .ok()
            .and_then(|(_, readme)| realm_named(readme));
        if named.as_deref() != Some(self.realm.as_str()) {
            return Err(Stays::NotShown);
        }
        if super::kept_home(&places.quests, &quest) {
            return Err(Stays::KeptHome);
        }
        Ok(())
    }

    /// Keeps what the judge answered of `session` on `road` as a
    /// line of its day's record and says it in the log, once a day
    /// for each road, session and answer, so a session that asks
    /// every few seconds grows neither. Once goes by what this run
    /// of the node has said ([`crate::run::Untold`]), so a node
    /// started again, or one that has said many things since, keeps
    /// a second line of the same: a reader counts the sessions, not
    /// the lines. A record that can't be kept changes no answer.
    fn judged_once(&self, road: Road, session: &str, stays: Option<Stays>) {
        let now = jiff::Timestamp::now();
        let day = judged::day_of(now);
        let by = road.said();
        let line = match stays {
            None => format!(
                "leaves: what session {session} wrote may leave this machine by {by}: its \
                 quest names this node's realm and sends its documents"
            ),
            Some(stays) => format!(
                "leaves: what session {session} wrote stays on this machine, asked for by \
                 {by}: {}",
                stays.why()
            ),
        };
        if !self.untold.first(&format!("{day} {line}")) {
            return;
        }
        said!("{line}; said once a day");
        let folder = self.carries.with_file_name(judged::FOLDER);
        let answer = stays.map_or(judged::MAY_LEAVE, Stays::name);
        match judged::keep(&folder, now, (road.name(), session, answer)) {
            Ok(true) => {}
            Ok(false) => {
                let full = format!(
                    "leaves: the record of what was judged on {day} holds {} bytes, the most \
                     a day's does, so no more of that day is kept",
                    judged::DAY_MOST
                );
                if self.untold.first(&full) {
                    said!("{full}; said once");
                }
            }
            Err(error) => {
                said!("leaves: that wasn't kept in {}: {error}", folder.display());
            }
        }
    }
}

/// The realm `readme`, a quest's as [`opened`], names as the
/// quest's: what follows `realm:` on the one line of its front
/// matter that begins so, read to the letter. None where that
/// can't be told for sure: a README that isn't text, one with no
/// front matter on its first line or whose front matter doesn't
/// close within what is read, and one that says the key on no
/// line, on more than one, or with nothing after it. A word quoted
/// or followed by a note is no realm's name, so it names none this
/// node is.
fn realm_named(readme: fs::File) -> Option<String> {
    const KEY: &str = "realm:";
    let mut front = Vec::new();
    readme.take(README_READ).read_to_end(&mut front).ok()?;
    let text = std::str::from_utf8(&front).ok()?;
    let mut lines = text.split('\n');
    if text.contains('\0') || lines.next()?.trim_end() != "---" {
        return None;
    }
    let mut said = Vec::new();
    let closed = lines.any(|line| {
        let closes = line.trim_end() == "---";
        said.extend(line.strip_prefix(KEY).filter(|_| !closes));
        closes
    });
    match said[..] {
        [one] if closed && !one.trim().is_empty() => Some(one.trim().to_owned()),
        _ => None,
    }
}
