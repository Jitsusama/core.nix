//! What a session's row says of its return after a boot.
//!
//! A node begins again the sessions the boot before it ended
//! ([`super::begins_again`]), and told what it keeps of them only to
//! its own account ([`super::kept_told`]). A session the boot ended
//! read `ended` on its row before the node began it, while it was
//! begun, and where it was refused or let go, as one that ended by
//! itself does: on 10 December 2026 the person, at a window on
//! another machine, could not tell which of his sessions were coming
//! back. So the row itself says it ([`Returning`]), and a window or
//! a join reads it where it reads the session.
//!
//! The node keeps a book of it, by session. It is read from the
//! lines the node keeps of its holds, first at the node's first
//! judgement of its sessions, so no row reads as only ended in
//! between; then as each line is asked, refused or let go, after
//! each look that begins sessions, and after each look that keeps
//! the lines. The judgement puts it on the row and makes a row
//! again where it moved, so one that watches the sessions is told
//! each change as that row's. A line let go is taken away, so that
//! word is kept in the book alone: a node started again in the same
//! boot has forgotten it, and the row then says nothing of a
//! return.
//!
//! It is the session's own machine's word alone: a link carries no
//! word of it, so a row of another machine's session says none.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use super::comes_back::{Again, Line};
use super::{Shared, kept_told};
use crate::carry::easing;
use crate::hold;
use crate::record::{Returning, Returns, Session};
use crate::store::Store;

/// The most bytes of the why a row says of a return: a sentence a
/// person reads cold, shown as it comes.
pub(super) const WHY_MOST: usize = 160;

/// The most bytes of the node's own sentence a row says beside it,
/// as the log has it, for a hand.
pub(super) const SAID_MOST: usize = 480;

/// Why a row says a session waits whose start was refused for a
/// cause that may pass.
const REFUSED: &str = "its start was refused for now, and it is asked again";

/// Why a row says a session waits that was begun again and never
/// ran: its tree wasn't entered, or its hold ended before it said
/// it was here.
const UNCUT: &str = "it was begun and never said it was here, so it is begun once more";

/// Why a row says a session's return failed.
const FAILED: &str = "its start was refused, and it isn't asked again until this machine restarts";

/// `text` as one line of at most `most` bytes: each control in it
/// escaped, and cut where a character ends.
///
/// What it gives: a word of a return reaches a terminal as it comes
/// and can move nothing there.
pub(super) fn one_line(text: &str, most: usize) -> String {
    let mut line = String::new();
    for letter in text.chars() {
        let before = line.len();
        if letter.is_control() {
            line.extend(letter.escape_default());
        } else {
            line.push(letter);
        }
        if line.len() > most {
            line.truncate(before);
            break;
        }
    }
    line
}

/// What this node says of the return of each session the boot
/// before this one ended, by session, as this file opens by saying.
#[derive(Debug, Default)]
pub(super) struct Book {
    /// What each session's row says.
    says: Mutex<HashMap<String, Returning>>,
    /// The folder whose lines were last read into it, where any
    /// were.
    read: Mutex<Option<String>>,
}

impl Book {
    /// What each session's row says now.
    pub(super) fn all(&self) -> HashMap<String, Returning> {
        let says = self.says.lock();
        says.unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Has the row of `session` say `returning`; whether that moved
    /// it.
    fn say(&self, session: &str, returning: Returning) -> bool {
        let says = self.says.lock();
        let mut says = says.unwrap_or_else(PoisonError::into_inner);
        let before = says.insert(session.to_owned(), returning);
        before.as_ref() != says.get(session)
    }

    /// Has the rows say `kept`, what the lines say now, and what
    /// they said of each session let go that `kept` holds no word
    /// of; whether that moved any.
    fn read(&self, mut kept: HashMap<String, Returning>) -> bool {
        let says = self.says.lock();
        let mut says = says.unwrap_or_else(PoisonError::into_inner);
        for (session, let_go) in says.iter() {
            if let_go.state == Returns::LetGo && !kept.contains_key(session) {
                kept.insert(session.clone(), let_go.clone());
            }
        }
        let moved = *says != kept;
        *says = kept;
        moved
    }

    /// Whether the lines kept in `folder` are yet to be read into
    /// it, which this notes as done: so of the folder a node keeps
    /// them in once, as it starts.
    fn unread(&self, folder: &str) -> bool {
        let read = self.read.lock();
        let mut read = read.unwrap_or_else(PoisonError::into_inner);
        let unread = read.as_deref() != Some(folder);
        *read = Some(folder.to_owned());
        unread
    }

    /// Whether no line an earlier boot left can move a row now:
    /// every word kept is of one let go.
    fn rests(&self) -> bool {
        let says = self.says.lock();
        let says = says.unwrap_or_else(PoisonError::into_inner);
        says.values().all(|one| one.state == Returns::LetGo)
    }
}

/// What the row of `session` says of its return by `book`, with
/// `held` the holds that lie on `machine`, this one: nothing of a
/// session of another machine or one the book holds no word of.
/// One asked, or let go, says the hold that resumes it now, where
/// exactly one here names it ([`kept_told::begun_in`]).
pub(super) fn on_row(
    book: &HashMap<String, Returning>,
    session: &Session,
    machine: &str,
    held: &[hold::Held],
) -> Option<Returning> {
    if session.machine != machine {
        return None;
    }
    let id = easing::id(session);
    let mut says = book.get(id)?.clone();
    if matches!(says.state, Returns::Asked | Returns::LetGo) {
        says.hold = kept_told::begun_in(id, held);
    }
    Some(says)
}

impl<S: Store> Shared<S> {
    /// What the row of the session of `line`, one a boot before
    /// `boot` left, says of its return: asked where this boot's ask
    /// says no why, failed where it says one and counts no wait,
    /// and else waiting, as [`kept_told`] tells a line; each with
    /// why but the asked one.
    fn returns_of(&self, line: &Line, boot: &str) -> Returning {
        let asked = line.again.as_ref().filter(|again| again.boot == boot);
        let (state, why, said) = match asked {
            Some(Again { why: None, .. }) => (Returns::Asked, None, None),
            Some(Again {
                waits: 0,
                why: Some(why),
                ..
            }) => (Returns::Failed, Some(FAILED), Some(why.clone())),
            Some(Again { why: Some(why), .. }) => {
                let short = if line.uncut.is_some() { UNCUT } else { REFUSED };
                (Returns::Waits, Some(short), Some(why.clone()))
            }
            None => {
                let (short, said) = self.waits_on(line);
                (Returns::Waits, Some(short), Some(said))
            }
        };
        Returning {
            state,
            was: line.id.clone(),
            hold: None,
            why: why.map(|why| one_line(why, WHY_MOST)),
            said: said.map(|said| one_line(&said, SAID_MOST)),
        }
    }

    /// What the lines an earlier boot left say of each session's
    /// return now, by session: none where this boot's id or the
    /// lines can't be read.
    fn returns_kept(&self) -> Option<HashMap<String, Returning>> {
        let boot = crate::store::folders::boot_id()?;
        let lines = self.kept_holds().lines().ok()?;
        let left = lines.iter().filter(|line| line.boot != boot);
        Some(
            left.map(|line| (line.session.clone(), self.returns_of(line, &boot)))
                .collect(),
        )
    }

    /// Reads the lines into the book where none were read yet: at
    /// the node's first judgement of its sessions, so a session a
    /// boot ended says it waits from the node's first answer.
    pub(super) fn returns_first(&self) {
        if !self.returns.unread(&self.kept_holds().name().to_string()) {
            return;
        }
        self.before_read();
        if let Some(kept) = self.returns_kept() {
            self.returns.read(kept);
        }
    }

    /// Reads the lines into the book anew after a look, and has the
    /// sessions judged again where a row moved. `kept` says the
    /// look only kept the lines: nothing is read then while no line
    /// an earlier boot left can move a row.
    pub(super) fn returns_read(&self, kept: bool) {
        if kept && self.returns.rests() {
            return;
        }
        let Some(lines) = self.returns_kept() else {
            return;
        };
        if self.returns.read(lines) {
            self.returns_moved();
        }
    }

    /// Has the row of the session of `line` say what `line`, as
    /// just asked in `boot`, says of its return.
    pub(super) fn returns_asked(&self, line: &Line, boot: &str) {
        if self.returns.say(&line.session, self.returns_of(line, boot)) {
            self.returns_moved();
        }
    }

    /// Has the row of the session of `line`, which is let go and
    /// its line taken away, say so for as long as this node runs:
    /// `why` for a person, and `said`, the node's own sentence.
    pub(super) fn returns_let_go(&self, line: &Line, why: &str, said: &str) {
        let returning = Returning {
            state: Returns::LetGo,
            was: line.id.clone(),
            hold: None,
            why: Some(one_line(why, WHY_MOST)),
            said: Some(one_line(said, SAID_MOST)),
        };
        if self.returns.say(&line.session, returning) {
            self.returns_moved();
        }
    }

    /// Has the sessions judged again, apart from the node's thread,
    /// so a row whose return moved is made again and one that
    /// watches is told; nothing where no runtime runs, as a later
    /// judgement reads the book all the same.
    fn returns_moved(&self) {
        if tokio::runtime::Handle::try_current().is_ok() {
            drop(self.judge_sessions_apart());
        }
    }
}
