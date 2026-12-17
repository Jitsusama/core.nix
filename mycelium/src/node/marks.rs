//! The person's marks: what this node keeps, in its memory alone, of
//! each line a pi said the person typed at its own terminal and of
//! each steer it delivered for an asker it saw was the person's own
//! login, so whoever would treat words as the person's can ask the
//! node whether it holds their mark. The protocol's The Person's
//! Marks says what each proves and what it doesn't.
//!
//! A session's own files say a line was typed in it, and a steer's
//! file says who asked it, and any process of the person's account
//! writes either. A mark is laid only on what the node itself saw:
//! which process is at a connection's other end, and which login
//! asked a steer. No words reach it. A mark is named by the sum of
//! the words, and nothing here is written to a disk, so a node that
//! restarts holds none and says so of each as `null`.
//!
//! The store is bounded twice, so that nothing a process says often
//! grows the node: [`MOST`] marks in all, and [`SHARE_MOST`] of one
//! share ([`Share`]). Past a share's bound that share's oldest goes
//! first, so no session, hold or address spends another's; past the
//! whole bound the oldest of all goes. Nothing else ends a typed
//! line's mark, and no clock does; a steer's is dropped as it is
//! answered, so a file copied back under its name is vouched no
//! second time.

use std::collections::VecDeque;
use std::io;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::steer::Steer;
use crate::wire::Request;
use crate::wire::marked::{SteerMark, TypedMark};

mod own;
pub(super) use own::{named, within_the_clock};

/// The most marks a node keeps, of both kinds together.
pub(super) const MOST: usize = 4096;

/// The most marks of one share ([`Share`]).
pub(super) const SHARE_MOST: usize = 256;

/// What answers an ask of a mark that reached the node's plain
/// answers, which answer none of them.
pub(super) const ANSWERED_BY: &str = "a mark is answered by `of_a_mark`";

/// Whether `asked` is an ask to lay a mark or of one, each answered
/// at the node's own socket by [`super::Shared::of_a_mark`].
pub(super) const fn is_one(asked: &Request) -> bool {
    matches!(
        asked,
        Request::Typed(_)
            | Request::WasTyped(_)
            | Request::WasSteered(_)
            | Request::SteerCrossed(_)
    )
}

/// Whose bound a mark counts against: the typed lines of one session
/// said at the node's own socket, those said from one hold at a
/// worker socket, where a hold is what the node proves of an asker,
/// and the steers of one address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Share {
    /// The lines of the session of this id.
    Session(String),
    /// The lines said from the hold of this id.
    Hold(String),
    /// The steers delivered to this address, in capitals.
    Address(String),
}

/// What names a mark: a mark laid under a name one already has takes
/// its place.
#[derive(Debug, PartialEq, Eq)]
enum Name {
    /// A line of the sum `sha` typed in `session`.
    Line { sha: String, session: String },
    /// A steer written to `address`'s inbox as the file `name`, its
    /// bytes of the sum `sha`.
    Steer {
        address: String,
        name: String,
        sha: String,
    },
}

/// What a mark says, as it is answered.
#[derive(Debug)]
enum Says {
    /// Of a line said typed.
    Line(TypedMark),
    /// Of a steer delivered.
    Steer(SteerMark),
}

/// One mark kept.
#[derive(Debug)]
struct Mark {
    /// What it is asked of by.
    name: Name,
    /// Whose bound it counts against.
    share: Share,
    /// What it is answered as.
    says: Says,
}

/// The marks a node keeps, oldest first.
#[derive(Debug, Default)]
pub(super) struct Marks(Mutex<VecDeque<Mark>>);

impl Marks {
    fn kept(&self) -> MutexGuard<'_, VecDeque<Mark>> {
        // Each change is whole under the lock, whatever a thread that
        // held it did after.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps `mark` as the newest, in place of any of its name, and
    /// lets go what the bounds say: its share's oldest where the
    /// share is past [`SHARE_MOST`], then the oldest of all where
    /// all are past [`MOST`].
    fn lay(&self, mark: Mark) {
        let mut kept = self.kept();
        kept.retain(|one| one.name != mark.name);
        let shared = kept.iter().filter(|one| one.share == mark.share).count();
        if shared >= SHARE_MOST
            && let Some(oldest) = kept.iter().position(|one| one.share == mark.share)
        {
            kept.remove(oldest);
        }
        kept.push_back(mark);
        while kept.len() > MOST {
            kept.pop_front();
        }
    }

    /// Marks the line of the sum `sha` as typed, as `mark` says it,
    /// counted against `share`.
    pub(super) fn typed(&self, share: Share, sha: String, mark: TypedMark) {
        let session = mark.session.clone();
        self.lay(Mark {
            name: Name::Line { sha, session },
            share,
            says: Says::Line(mark),
        });
    }

    /// The mark of the line of the sum `sha`: `session`'s alone where
    /// one is named, since two sessions may be typed the same words,
    /// and else the newest. None where none is kept.
    pub(super) fn was_typed(&self, sha: &str, session: Option<&str>) -> Option<TypedMark> {
        let kept = self.kept();
        let named = |one: &&Mark| {
            matches!(&one.name, Name::Line { sha: its, session: of }
                if its == sha && session.is_none_or(|session| session == of))
        };
        match &kept.iter().rev().find(named)?.says {
            Says::Line(mark) => Some(mark.clone()),
            Says::Steer(_) => None,
        }
    }

    /// Marks the steer written to `address`'s inbox as the file
    /// `name`, its bytes of the sum `sha`, as `mark` says it. The
    /// door every writer of an inbox in this node's own process lays
    /// its mark through, before it names the file in.
    pub(super) fn steered(&self, address: &str, name: &str, sha: &str, mark: SteerMark) {
        let address = address.to_ascii_uppercase();
        self.lay(Mark {
            name: Name::Steer {
                address: address.clone(),
                name: name.to_owned(),
                sha: sha.to_owned(),
            },
            share: Share::Address(address),
            says: Says::Steer(mark),
        });
    }

    /// The mark of the steer so named, which is kept no longer: it is
    /// answered once. None where none is kept.
    pub(super) fn was_steered(&self, address: &str, name: &str, sha: &str) -> Option<SteerMark> {
        let mut kept = self.kept();
        let named = |one: &Mark| {
            matches!(&one.name, Name::Steer { address: to, name: file, sha: sum }
                if to.eq_ignore_ascii_case(address) && file == name && sum == sha)
        };
        let at = kept.iter().position(named)?;
        match kept.remove(at)?.says {
            Says::Steer(mark) => Some(mark),
            Says::Line(_) => None,
        }
    }

    /// Writes `steer` into `inboxes` as [`Steer::deliver`] does and
    /// answers the name it was given, marking it first where the node
    /// saw the person's own login ask it (`steer.checked`): by the
    /// surface it proved asked and whether the line says the person
    /// typed it, as the steer's own line bears them, on the node's
    /// clock. The mark is laid once the file's bytes are written and
    /// before the file is named in, so a session that reads the file
    /// finds its mark; one whose file is then never named is let go.
    ///
    /// # Errors
    ///
    /// When the inbox refuses the file, as [`Steer::deliver`] says.
    pub(super) fn delivered(&self, steer: &Steer, inboxes: &Path) -> io::Result<String> {
        let written = steer.written(inboxes)?;
        if !steer.checked {
            return written.named_in();
        }
        let (surface, typed) = steer.asked_as();
        let at = jiff::Timestamp::now().as_millisecond();
        let mark = SteerMark { surface, at, typed };
        let (name, sum) = (written.name().to_owned(), written.sum().to_owned());
        self.steered(&steer.address, &name, &sum, mark);
        let named = written.named_in();
        if named.is_err() {
            self.was_steered(&steer.address, &name, &sum);
        }
        named
    }
}
