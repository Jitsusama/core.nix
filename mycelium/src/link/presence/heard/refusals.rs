//! The sessions whose presence the store refused as not the other
//! end's to say, remembered so each refusal is told the log once,
//! and the few of those a link's log says whole in a while.

use crate::link::End;
use crate::link::presence::heard::past_few::{PastFew, past};
use crate::link::said_together::{Kind, say_beside};
use crate::store::{self, Store};
use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};
use tokio::time::Instant;

/// A link's two ends as its refusals are counted: the other end,
/// and the node this end runs beside, where it runs beside one.
pub(in crate::link) type Ends<'a> = (&'a str, Option<&'a Path>);

/// What a count says of the presences refused for the first time of
/// their sessions, past the few said whole.
const REFUSED: &str = "more presences that aren't its to say, each the first of its session";

/// What a count says of the sessions the other end told of as living
/// on machines it links, past the few said whole, each let go as one
/// this node holds ([`crate::link::shown::Told::held_as`]).
const HELD: &str = "as living on machines it links that this node holds or held itself, by id \
                    or by an address; none was taken";

/// The sessions whose presence the store refused as not the other end's
/// to say, and that the log was told of. The other end says a presence
/// again at each change of its session, so a refusal that stands would
/// otherwise be said at every change; each is said once, until its
/// presence is kept or the other end says the end of one this link
/// kept, by its own put or an earlier link's that its Have named
/// living. The end of one it never kept moves nothing it holds, and a
/// node tells a worker the end and the stub of a session that parks
/// and wakes by turns, so forgetting at each said the refusal at each.
/// It remembers [`Self::MOST`] sessions, as a link stands for days
/// and each refused once would else be held as long: at that many it
/// lets go of those whose presence it holds back to put again no
/// longer ([`Self::room_for`]), and where each still is, a refusal
/// of one more is left unsaid, since forgetting any told would say
/// it again at the next change in presence, when each held back is
/// put again. The presences it hears refused and leaves unsaid it
/// counts, and says how many as the link ends; one this link puts
/// again itself is none of them. A stub that waits
/// behind the word of the machine it names ([`store::waits_behind`]) is
/// never said: a node tells a machine of each session living through
/// its other links, whether or not that session's machine links this
/// one itself, so nothing is wrong. One that waited and is then refused
/// outright, its session come to be held under a third machine, is said
/// as any other is. A refusal said once a session is still a line
/// for each session a link's opening names, so of those told the
/// first few in a while are said whole and the rest counted
/// ([`PastFew`]), as are the words of sessions living on machines the
/// other end links that are let go as of sessions this node holds,
/// which a link says once a session too. Each line of a word let
/// go so, whole or a count, is said with those of the other links
/// of its node ([`say_beside`]), so a node whose every link hears
/// a few says one link's in a while and counts the rest behind it.
#[derive(Default)]
pub(in crate::link) struct Refusals {
    /// The sessions whose refusal the log was told of.
    told: HashSet<String>,
    /// The other end, once a refusal of its went unsaid.
    other: String,
    /// The node this link runs beside, where it runs beside one and
    /// a word of the other end's was let go.
    node: Option<PathBuf>,
    /// How many presences it said that were refused and left unsaid.
    unsaid: u64,
    /// Whether every session told was still held back when room was
    /// last looked for, so none is looked for again until one ends
    /// or is kept.
    full: bool,
    /// The refusals told lately, the first of their sessions, and
    /// those past the few said whole.
    first: PastFew,
    /// The words let go lately as of sessions this node holds, and
    /// those past the few said whole.
    held: PastFew,
}

impl Refusals {
    /// The most sessions remembered as told.
    const MOST: usize = 1024;

    /// Whether `put`, of `session`'s presence, is one to tell the log of:
    /// any refusal but a stub's that waits, which never is, and one as
    /// not the other end's to say, which is told only the first time.
    pub(in crate::link) fn first(&mut self, session: &str, put: &io::Result<()>) -> bool {
        match put {
            Err(error) if store::waits_behind(error) => false,
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                let room = self.told.len() < Self::MOST || self.told.contains(session);
                room && self.told.insert(session.to_owned())
            }
            _ => true,
        }
    }

    /// Makes room to tell of `session`'s refusal where
    /// [`Self::MOST`] are told and it is none of them: each told that
    /// `stands` says is held back no longer is let go, its session
    /// ended since or its presence dropped.
    pub(in crate::link) fn room_for(&mut self, session: &str, stands: impl Fn(&str) -> bool) {
        if self.told.len() >= Self::MOST && !self.full && !self.told.contains(session) {
            self.told.retain(|told| stands(told));
            self.full = self.told.len() >= Self::MOST;
        }
    }

    /// Counts a presence `other` said that was refused as one told
    /// before, and so left unsaid.
    pub(in crate::link) fn unsaid(&mut self, other: &str) {
        self.named(other);
        self.unsaid += 1;
    }

    /// Keeps `other`, the other end, to name in what is counted.
    fn named(&mut self, other: &str) {
        if self.other.is_empty() {
            other.clone_into(&mut self.other);
        }
    }

    /// Keeps the link's `ends` to name in what is counted, and to
    /// say it beside, as the link ends.
    fn between(&mut self, (other, node): Ends<'_>) {
        self.named(other);
        if self.node.is_none() {
            self.node = node.map(Path::to_owned);
        }
    }

    /// Whether the refusal of `session`'s presence, the first told of
    /// it, is said whole at `now`, or counted as past the few `other`'s
    /// link says whole in a while.
    pub(in crate::link) fn whole(&mut self, other: &str, session: &str, now: Instant) -> bool {
        self.named(other);
        self.first.whole(session, now)
    }

    /// Whether the other end's word of `session`, let go as of a
    /// session this node holds, is said whole at `now`, or counted as
    /// past the few the link between `ends` says whole in a while.
    pub(in crate::link) fn held_whole(
        &mut self,
        ends: Ends<'_>,
        session: &str,
        now: Instant,
    ) -> bool {
        self.between(ends);
        self.held.whole(session, now)
    }

    /// The lines the log is owed at `now` of those counted, one of
    /// each kind whose time is up: of the presences refused, and of
    /// the words let go with how many sessions it counts.
    pub(in crate::link) fn owed(&mut self, now: Instant) -> (Option<String>, Option<Counted>) {
        let other = &self.other;
        let refused = self.first.owed(now).map(|unsaid| {
            let (many, span) = (unsaid.many, unsaid.span);
            format!("{other} said {many} {REFUSED}, {span}, {}", past())
        });
        let held = self.held.owed(now).map(|unsaid| {
            let (many, span) = (unsaid.many, unsaid.span);
            let line = format!(
                "{other} told of {many} more sessions {HELD}; {span}, {}",
                past()
            );
            (counted(many), line)
        });
        (refused, held)
    }

    /// Forgets that `session` was refused, as its presence was kept or
    /// has ended, so a later refusal is told again.
    pub(in crate::link) fn forget(&mut self, session: &str) {
        self.told.remove(session);
        self.full = false;
    }

    /// Marks that a session ended, so one told may be held back no
    /// longer and room is looked for again.
    pub(in crate::link) fn ended(&mut self) {
        self.full = false;
    }
}

impl Drop for Refusals {
    /// A link that ends with refusals unsaid says how many, so none
    /// goes uncounted.
    fn drop(&mut self) {
        if self.unsaid > 0 {
            said!(
                "{}'s link ended having said {} more presences that were refused as not its \
                 to say, each of a session whose refusal was said before or past the {} \
                 it remembers",
                self.other,
                self.unsaid,
                Self::MOST
            );
        }
        let (other, node) = (self.other.as_str(), self.node.as_deref());
        if let Some(unsaid) = self.first.left() {
            let (many, span) = (unsaid.many, unsaid.span);
            said!(
                "{other}'s link ended with {many} {REFUSED}, {span}, {}",
                past()
            );
        }
        if let Some(unsaid) = self.held.left() {
            let (many, span) = (unsaid.many, unsaid.span);
            let line = format!(
                "{other}'s link ended with {many} more sessions it told of {HELD}; {span}, {}",
                past()
            );
            say_beside(node, Kind::Held, (other, counted(many)), line);
        }
    }
}

/// A count line of words let go: how many sessions it counts, and
/// the line.
pub(in crate::link) type Counted = (usize, String);

/// `many` sessions as a line said together counts them.
fn counted(many: u64) -> usize {
    usize::try_from(many).unwrap_or(usize::MAX)
}

impl<S: Store> End<S> {
    /// Tells the log what became of putting `session`'s presence, as
    /// [`End::kept`] does, but for a refusal as not the other end's
    /// to say past the few this link says whole in a while, which is
    /// counted. What was counted before and is owed by the clock is
    /// said ahead of it.
    pub(in crate::link) fn kept_or_counted(&mut self, session: &str, put: io::Result<()>) {
        let anothers = |error: &io::Error| error.kind() == io::ErrorKind::PermissionDenied;
        if put.as_ref().is_err_and(anothers) {
            let now = Instant::now();
            self.say_refusals_owed(now);
            if !self.refusals.whole(&self.other, session, now) {
                return;
            }
        }
        self.kept(session, put);
    }

    /// Says each count of refusals and of words let go that the log
    /// is owed at `now`, that of the words let go with the other
    /// links of this end's node.
    pub(in crate::link) fn say_refusals_owed(&mut self, now: Instant) {
        let (refused, held) = self.refusals.owed(now);
        if let Some(line) = refused {
            said!("{line}");
        }
        if let Some((many, line)) = held {
            self.say_together(Kind::Held, many, line);
        }
    }
}
