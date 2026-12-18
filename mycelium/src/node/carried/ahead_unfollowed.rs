//! A pass ahead its session never followed, taken away by the node
//! that laid it once the next ask on this machine is answered.
//!
//! The node keeps each pass it lays ([`super::ahead_kept`]). As it
//! honours an ask to lay a pass or drop a landing, whoever's it is,
//! it reads that book for each session's passes no ask has named
//! for a day ([`super::ahead_kept::UNNAMED_FOR`]), the asking
//! session's own apart, and takes them away by the word the machine
//! that sent them would have dropped them by, run as that session's
//! account in its fence. No clock of the node's looks for them: a
//! machine nobody asks holds what it held.
//!
//! The asker waits on none of it. Its ask is answered first, and the
//! taking away runs after and apart, one at a time on a node: an ask
//! honoured while one runs begins no other. One taking takes away
//! [`TAKEN_AN_ASK`] at the most, so an ask sets no more than that
//! going, and the rest go by the asks after it. One that couldn't be
//! taken away is tried again an ask a day on.
//!
//! Never one a session arrived in. A session of that id that stands
//! here, or a start of it in hand, or one present here or carried
//! on from here since its first pass was laid, holds what was laid
//! as its own scratch: its passes are forgotten and nothing is taken
//! away, by the first taking that reads it so, however lately an ask
//! named them. Each is read again inside the session's turn, right
//! before the word runs, and what `pi-carry` holds of the folder
//! while it places or drops it keeps a start that comes after that
//! reading apart from the drop. This node keeps word of a session
//! that was here for thirty days ([`KEPT_FOR`]), so a pass first
//! laid longer ago is one it can say nothing of, and it leaves that
//! one as it stands: only a drop the machine that sent it asks takes
//! it away.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use super::super::Shared;
use super::super::ended::every::KEPT_FOR;
use super::ahead_kept::{Book, KEPT_MOST, Kept, Unkept};
use crate::carry::kept as carries_kept;
use crate::store::Store;
use crate::wire::{LaidAhead, LayAheadAsked, Reply, Response};

/// The most sessions' passes one taking away runs a word for.
const TAKEN_AN_ASK: usize = 4;

/// The nodes in this process, by their sockets, that have a taking
/// away in hand.
static TAKING: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

/// A node's taking away in hand, which is none once this is dropped.
struct Taking(PathBuf);

impl Taking {
    /// The taking away the node at the socket `node` begins, or
    /// nothing where it has one in hand.
    fn begun(node: &Path) -> Option<Self> {
        let mut taking = TAKING.lock().unwrap_or_else(PoisonError::into_inner);
        (taking.insert(node.to_owned())).then(|| Self(node.to_owned()))
    }
}

impl Drop for Taking {
    fn drop(&mut self) {
        let mut taking = TAKING.lock().unwrap_or_else(PoisonError::into_inner);
        taking.remove(&self.0);
    }
}

impl<S: Store> Shared<S> {
    /// This node's book of the passes laid ahead here.
    pub(super) fn ahead_book(&self) -> Book {
        Book::beside(&self.carries, &self.realm)
    }

    /// Writes down, before anything runs for it, that `asked`, which
    /// `from` asks, names its session's passes here, and whether
    /// this ask is the first to lay one for that session; or why no
    /// pass is laid, where it can't be written down. A lay of a
    /// session whose passes kept it arrived in and left begins them
    /// again as its first: what was laid before is that arrival's
    /// own. A drop is refused by nothing here: it only takes away.
    pub(super) fn ahead_named(&self, asked: &LayAheadAsked, from: &str) -> Result<bool, String> {
        let here = &self.machine;
        let fence = self.fence_here(&asked.session, asked.fence);
        let (book, now) = (self.ahead_book(), jiff::Timestamp::now());
        let kept = book.read();
        let held =
            (kept.as_ref().ok()).and_then(|kept| kept.iter().find(|one| one.is_of(asked, from)));
        let anew = !asked.drop && held.is_some_and(|one| self.arrived_in(one, now) == Ok(true));
        let first = !asked.drop && kept.is_ok() && (held.is_none() || anew);
        match book.named(asked, (from, fence), (now, anew)) {
            Ok(()) => Ok(first),
            Err(_) if asked.drop => Ok(false),
            Err(Unkept::Full) => Err(format!(
                "{here} keeps the passes laid ahead of {KEPT_MOST} sessions and lays no more \
                 until one is followed or dropped; drop a pass ahead no carry will follow, \
                 or send this one to another machine"
            )),
            Err(Unkept::Failed(why)) => Err(format!(
                "{here} lays no pass ahead, since it couldn't write down that it laid one \
                 and so could never take it away; ask for it again, or carry the session \
                 with no pass: {why}"
            )),
        }
    }

    /// Writes down what came of the run for `asked`, which `from`
    /// asked: the bytes a pass said it laid are added to its
    /// session's, a pass ahead dropped is forgotten, and so is a
    /// first pass whose word never ran (`ran` false, `first` true),
    /// which laid nothing. What can't be written down is said in the
    /// log.
    pub(super) fn ahead_came_to(
        &self,
        asked: &LayAheadAsked,
        from: &str,
        (ran, first): (bool, bool),
        reply: &Reply,
    ) {
        let book = self.ahead_book();
        let kept = match reply {
            Ok(Response::LaidAhead(LaidAhead { dropped: true, .. })) => {
                self.ahead_gone(asked, from)
            }
            Ok(Response::LaidAhead(LaidAhead {
                bytes: Some(bytes), ..
            })) => book.laid(asked, from, *bytes),
            _ if first && !ran => self.ahead_gone(asked, from),
            _ => Ok(()),
        };
        if let Err(why) = kept {
            said!(
                "what came of a pass ahead of {} couldn't be written down: {why}",
                asked.session.escape_debug()
            );
        }
    }

    /// Forgets the passes `asked` names, sent by `from`, which stand
    /// here as passes ahead no longer: the one place a landing's
    /// passes are gone by, dropped as the machine that sent them
    /// asked, taken away by this node, or their session's own.
    fn ahead_gone(&self, asked: &LayAheadAsked, from: &str) -> Result<(), String> {
        self.ahead_book().forget(asked, from)
    }

    /// Begins, the ask `asking` of the machine `from` being answered,
    /// the taking away of what no session followed
    /// ([`Self::take_unfollowed`]), apart from the ask, which waits
    /// on none of it. It begins none where this node has one in
    /// hand, or where nothing is here to run it on.
    pub(super) fn unfollowed_taken_after(&self, asking: &LayAheadAsked, from: &str) {
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let Some(taking) = Taking::begun(&self.node) else {
            return;
        };
        let (node, asking, from) = (self.clone(), asking.clone(), from.to_owned());
        runtime.spawn(async move {
            node.take_unfollowed(&asking, &from).await;
            drop(taking);
        });
    }

    /// Takes away the passes of each session, the one `asking` names
    /// for the machine `from` apart, that no ask has named for a day
    /// and no session arrived in, [`TAKEN_AN_ASK`] of them at the
    /// most, and forgets those a session is read here since,
    /// however lately they were named. A book that can't be read
    /// takes none away, and is said where a lay is refused for it.
    async fn take_unfollowed(&self, asking: &LayAheadAsked, from: &str) {
        let now = jiff::Timestamp::now();
        let Ok(kept) = self.ahead_book().read() else {
            return;
        };
        let mut taken = 0;
        for one in kept.iter().filter(|one| !one.is_of(asking, from)) {
            let due = taken < TAKEN_AN_ASK && one.unnamed_a_day(now);
            if (due || self.here_since(one)) && self.take_away(one, due).await {
                taken += 1;
            }
        }
    }

    /// Whether a session of the passes `one` keeps stands here or a
    /// start of it is in hand, or was present here since its first
    /// pass was laid: what this node holds of it with no file read.
    fn here_since(&self, one: &Kept) -> bool {
        self.stands_or_starts(&one.session, None).is_err()
            || self.present_since(&one.session, Some(one.first))
    }

    /// Whether a session arrived in the passes `one` keeps, read at
    /// `now`: it stands here or a start of it is in hand, or it was
    /// present here, or carried on from here, since its first pass
    /// was laid.
    ///
    /// # Errors
    ///
    /// Where nothing says it arrived and that says nothing: this
    /// node's record of carries can't be read, or the first pass was
    /// laid longer ago than it keeps word of a session that was here
    /// ([`KEPT_FOR`]). What it says is the rest of the log's line.
    fn arrived_in(&self, one: &Kept, now: jiff::Timestamp) -> Result<bool, String> {
        if self.here_since(one) {
            return Ok(true);
        }
        let carries = carries_kept::read(&self.carries, one.first).map_err(|error| {
            format!(
                "its record of carries couldn't be read, so whether that session arrived \
                 isn't known, and an ask a day on reads again: {error}"
            )
        })?;
        let went_on = (carries.iter()).any(|carry| {
            carry.said("session") == one.session && carry.said("from") == self.machine
        });
        if !went_on && now.duration_since(one.first) > KEPT_FOR {
            return Err(format!(
                "it was first laid {}, longer ago than {} keeps word of a session that was \
                 here, so whether that session arrived can't be told; only a drop {}'s node \
                 asks takes it away",
                one.first, self.machine, one.from
            ));
        }
        Ok(went_on)
    }

    /// Takes away the passes `one` keeps where `due` says no ask
    /// named them for a day, and answers whether a word ran for
    /// them. It takes the session's turn first, so an ask of that
    /// session waits on it and one in hand is left alone, and reads
    /// again inside it that the book keeps them as they were read
    /// and whether a session arrived in them: where one did they
    /// are forgotten, due or not, and nothing runs.
    async fn take_away(&self, one: &Kept, due: bool) -> bool {
        let here = &self.machine;
        let asked = LayAheadAsked {
            quest: one.quest.clone(),
            session: one.session.clone(),
            fence: one.fence,
            drop: true,
            bind: false,
            from: Some(one.from.clone()),
        };
        // A run in hand for the session is an ask that names it.
        let Ok(running) = self.in_hand_or_begun(&asked) else {
            return false;
        };
        let book = self.ahead_book();
        if !(book.read()).is_ok_and(|kept| kept.contains(one)) {
            return false;
        }
        let of = format!(
            "the pass ahead of {} that {} sent, of hypha {}",
            one.session, one.from, one.quest
        );
        let now = jiff::Timestamp::now();
        match self.arrived_in(one, now) {
            Ok(false) if due => {}
            Ok(false) => return false,
            Ok(true) => {
                said!(
                    "{here} forgets {of}: that session arrived here, so what was laid is the \
                     session's and is not taken away"
                );
                if let Err(why) = self.ahead_gone(&asked, &one.from) {
                    said!("{here} couldn't forget {of}: {why}");
                }
                return false;
            }
            Err(why) => {
                said!(
                    "{here} leaves {of} as it stands, {} bytes as laid: {why}",
                    one.bytes
                );
                if let Err(why) = book.failed(&asked, &one.from, now) {
                    said!("{here} couldn't write down that it left {of} as it stands: {why}");
                }
                return false;
            }
        }
        let (_, reply) = self.ran_ahead(&asked, &one.from).await;
        let since = format!("since {}, over a day", one.named);
        let why = match &reply {
            Ok(Response::LaidAhead(LaidAhead { dropped: true, .. })) => None,
            Ok(Response::LaidAhead(LaidAhead { why: Some(why), .. })) | Err(why) => {
                Some(why.clone())
            }
            Ok(_) => Some("its pi-carry answered no drop".to_owned()),
        };
        let dropped = why.is_none();
        let kept = if let Some(why) = why {
            said!(
                "{here} couldn't take away {of}, {} bytes as laid, which that session didn't \
                 arrive in and no ask named {since}, so an ask a day on tries again: {why}",
                one.bytes
            );
            book.failed(&asked, &one.from, now)
        } else {
            said!(
                "{here} took away {of}, {} bytes as laid: that session didn't arrive here, \
                 and no ask named the pass {since}",
                one.bytes
            );
            self.ahead_gone(&asked, &one.from)
        };
        if let Err(why) = kept {
            said!("{here} couldn't write down what came of taking away {of}: {why}");
        }
        running.answered(&reply);
        if dropped {
            self.let_go_held_for(&one.quest, &one.from).await;
        }
        true
    }
}
