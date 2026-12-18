//! A carry that failed at its start step, asked after as one that
//! failed at its answer step is, and what wakes the asking between
//! two looks.
//!
//! A carry fails at its start step where a start it asked went to a
//! link and no answer proves that nothing began: the link dropped
//! before the other machine answered, as where either node is begun
//! again under it. Its session has ended here and may run there or
//! nowhere. Only that machine's node can say which, so it is asked
//! ([`crate::wire::Request::Unbegun`]), by the session alone, since
//! no hold was ever answered.
//!
//! A start that was asked may still be on its way when its carry
//! fails: the end of a link holds a start for a node that is away
//! and hands it on once that node is back, for as long as the
//! start's asker said it waits and no longer. A yes given before
//! that hand-on would be followed by the session beginning there.
//! So such a carry is asked after only once that wait
//! ([`START_ANSWERED_WITHIN`]) is over, counted from when the node
//! kept the failure, which is no earlier than the start was asked.
//! And the node asked says no while a start of the session is in
//! hand there ([`Shared::start_in_hand`]).
//!
//! A session that runs nowhere waits on each second, so the asking
//! is woken by what it waits on and not by the minute's look alone:
//! as that wait ends, and as a link takes the asks of a machine
//! that a carry was asked after with none to reach it. Woken, it
//! asks after the carries it was woken for and no other, one of a
//! machine, so a machine is asked no more than the looks ask it.
//!
//! It is woken too as this node keeps a carry failed at its answer
//! step whose own wait was told, by the machine it went to, that an
//! arrival began no session there ([`Shared::ask_unbegun_arisen`]).
//! That carry's failed line says the failure arose there, and its
//! session runs on neither machine, so the node asks that machine
//! after it then and not at its next look.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::Duration;

use super::super::Shared;
use super::Asking;
use crate::carry::{Arose, Step, kept, through};
use crate::link::starts::START_ANSWERED_WITHIN;
use crate::store::Store;

/// Whether a carry kept as failed at `step` is asked after: one
/// whose start was answered and whose session was never seen to
/// run, and one whose start went unanswered.
pub(super) fn asked_after(step: Option<&str>) -> bool {
    [Step::Answer, Step::Start]
        .iter()
        .any(|one| step == Some(one.name()))
}

/// Marks beside `session`'s done file in `handover` that the start
/// marked there began nothing on `to` ([`through::mark_unbegun`]),
/// for a carry that failed at `step`. A carry that failed at its
/// start step with no start marked there has a done file nothing
/// started from already, and is marked by nothing.
///
/// # Errors
///
/// As [`through::mark_unbegun`]'s.
pub(super) fn mark_unbegun(
    handover: &Path,
    (session, to): (&str, &str),
    step: &str,
) -> Result<(), String> {
    let unmarked = through::started_on(handover, session).is_none();
    if step == Step::Start.name() && unmarked {
        return Ok(());
    }
    through::mark_unbegun(handover, session, to)
}

/// What wakes the asking after carries between two looks, kept
/// while the node runs.
#[derive(Debug, Default)]
pub(super) struct Woken {
    /// The machine each carry asked after went to, by the carry's
    /// id, where no link reached that machine as it was asked.
    unlinked: Mutex<HashMap<String, String>>,
    /// When the wait of the start a carry failed at ends, by the
    /// carry's id, of each carry a look found waiting on one.
    ends: Mutex<HashMap<String, tokio::time::Instant>>,
    /// Told as an end is kept, so what sleeps on a later one reads
    /// it.
    sooner: tokio::sync::Notify,
    /// The carries the asking was woken for and hasn't asked after
    /// yet, by their ids.
    woke: Mutex<HashSet<String>>,
    /// What wakes it, begun once.
    watching: OnceLock<tokio::task::AbortHandle>,
}

impl Woken {
    /// Keeps that the wait of the start the carry `id` failed at
    /// ends `left` from now, where no end is kept of it.
    fn ends_in(&self, id: &str, left: Duration) {
        let mut ends = self.ends.lock().unwrap_or_else(PoisonError::into_inner);
        if !ends.contains_key(id) {
            ends.insert(id.to_owned(), tokio::time::Instant::now() + left);
            self.sooner.notify_one();
        }
    }

    /// Lets go of the end kept of the carry `id`, whose start's
    /// wait is over.
    fn waited(&self, id: &str) {
        let mut ends = self.ends.lock().unwrap_or_else(PoisonError::into_inner);
        ends.remove(id);
    }

    /// The soonest end kept.
    fn soonest(&self) -> Option<tokio::time::Instant> {
        let ends = self.ends.lock().unwrap_or_else(PoisonError::into_inner);
        ends.values().min().copied()
    }

    /// Has the asking woken for each carry whose end kept has
    /// passed, and lets that end go.
    fn over(&self) {
        let now = tokio::time::Instant::now();
        let mut ends = self.ends.lock().unwrap_or_else(PoisonError::into_inner);
        let mut woke = self.woke.lock().unwrap_or_else(PoisonError::into_inner);
        ends.retain(|id, at| {
            let waits = *at > now;
            if !waits {
                woke.insert(id.clone());
            }
            waits
        });
    }

    /// The carries the asking was woken for, each handed once.
    fn take(&self) -> HashSet<String> {
        std::mem::take(&mut *self.woke.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

impl Asking {
    /// Notes that the carry `id` was asked after with no link to
    /// reach `to`, the machine it went to: nothing was said to that
    /// machine, so the carry is asked after as a link takes its asks
    /// ([`Self::linked`]).
    pub(super) fn unlinked(&self, id: &str, to: &str) {
        let mut unlinked = (self.woken.unlinked.lock()).unwrap_or_else(PoisonError::into_inner);
        unlinked.insert(id.to_owned(), to.to_owned());
    }

    /// Has the asking woken for one carry of each machine among
    /// `reached`, the machines a link reaches now, that was asked
    /// after with no link to reach it, and answers whether there is
    /// any. Such a carry is due at once, and the wait that follows
    /// its next ask stays as long as it had grown. Another carry of
    /// the same machine waits for its look, so a link that comes
    /// back costs its machine one ask.
    fn linked(&self, reached: &[String]) -> bool {
        let mut freed = Vec::new();
        (self.woken.unlinked.lock())
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|id, to| {
                let stays = !reached.contains(to);
                if !stays {
                    freed.push((to.clone(), id.clone()));
                }
                stays
            });
        freed.sort();
        freed.dedup_by(|later, first| later.0 == first.0);
        let now = tokio::time::Instant::now();
        let mut next = self.next.lock().unwrap_or_else(PoisonError::into_inner);
        let mut woke = (self.woken.woke.lock()).unwrap_or_else(PoisonError::into_inner);
        for (_, id) in &freed {
            if let Some((at, _)) = next.get_mut(id) {
                *at = now;
            }
            woke.insert(id.clone());
        }
        !freed.is_empty()
    }

    /// Lets go of every carry not among `standing`
    /// ([`Self::keep_only`]).
    pub(super) fn keep_only_linked(&self, standing: &HashSet<&str>) {
        let woken = &self.woken;
        let mut unlinked = woken
            .unlinked
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        unlinked.retain(|id, _| standing.contains(id.as_str()));
        let mut ends = woken.ends.lock().unwrap_or_else(PoisonError::into_inner);
        ends.retain(|id, _| standing.contains(id.as_str()));
        let mut woke = woken.woke.lock().unwrap_or_else(PoisonError::into_inner);
        woke.retain(|id| standing.contains(id.as_str()));
    }
}

impl<S: Store> Shared<S> {
    /// Whether `carry` is asked after not yet: it failed at its
    /// start step and the wait that start was asked with
    /// ([`START_ANSWERED_WITHIN`]) isn't over, counted from when
    /// `said` says the node kept the failure, by the carry's id. The
    /// asking is woken as that wait ends ([`Self::unbegun_woken`]).
    /// One whose failure says no time that reads is asked after by
    /// none, since nothing says when its start's wait is over.
    pub(super) fn start_waited_on(
        &self,
        carry: &kept::Kept,
        said: &BTreeMap<String, kept::FailedSaid>,
    ) -> bool {
        if kept::failed_at(carry) != Some(Step::Start.name()) {
            return false;
        }
        let Some((failed, _)) = said.get(&carry.id) else {
            return true;
        };
        let left = jiff::SignedDuration::try_from(START_ANSWERED_WITHIN)
            .ok()
            .and_then(|wait| failed.checked_add(wait).ok())
            .map(|over| over.duration_since(jiff::Timestamp::now()));
        match left.map(Duration::try_from) {
            Some(Ok(left)) if !left.is_zero() => {
                self.unbegun.woken.ends_in(&carry.id, left);
                true
            }
            Some(_) => {
                self.unbegun.woken.waited(&carry.id);
                false
            }
            None => true,
        }
    }

    /// Whether a start that reopens `session` is in hand here: one
    /// handed to this node holds its session as being reopened from
    /// then until it is answered, by the session's id or by a word
    /// that begins it, and between the two no hold names the session
    /// yet.
    pub(super) fn start_in_hand(&self, session: &str) -> bool {
        let now = std::time::Instant::now();
        let inner = self.lock();
        let held = inner
            .reopening
            .held_now(now, &[])
            .any(|(held, _)| held == session);
        held || inner.reopening.begun_word(session, now, &[])
    }

    /// Begins, once, what wakes the asking after carries between
    /// two looks ([`Self::ask_unbegun`]): as the wait of a start
    /// ends that a carry failed at ([`Self::start_waited_on`]), and
    /// as a link takes the asks of a machine
    /// ([`crate::link::starts::Asks::taken_moved`]) that a carry was
    /// asked after with no link to reach ([`Asking::unlinked`]). It
    /// dials nothing and asks after no carry a look wouldn't: it
    /// only asks sooner, and of those carries alone.
    pub(super) fn unbegun_woken(&self) {
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        self.unbegun.woken.watching.get_or_init(|| {
            let (node, mut taken) = (self.clone(), self.asks.taken_moved());
            let watching = runtime.spawn(async move {
                loop {
                    let ends = node.unbegun.woken.soonest();
                    let over = async {
                        match ends {
                            Some(at) => tokio::time::sleep_until(at).await,
                            None => std::future::pending().await,
                        }
                    };
                    tokio::select! {
                        moved = taken.changed() => {
                            if moved.is_err() {
                                break;
                            }
                            if !node.unbegun.linked(&node.asks.reached()) {
                                continue;
                            }
                        }
                        () = node.unbegun.woken.sooner.notified() => continue,
                        () = over => node.unbegun.woken.over(),
                    }
                    node.ask_unbegun_woken();
                }
            });
            watching.abort_handle()
        });
    }

    /// Has the asking woken for each carry `kept` names, kept just
    /// now as failed at `step`, and asks after them
    /// ([`Self::ask_unbegun_woken`]), where `step` is the answer
    /// step and the carry's own failed line said the failure `arose`
    /// where it went: its wait was told by that machine's node that
    /// an arrival began no session, so a session of it runs on
    /// neither machine. What the carry heard starts nothing here:
    /// the node asks that machine itself, as a look would, and
    /// brings a session back on the yes it gives that ask alone
    /// ([`Self::asked_unbegun`]). A carry failed any other way waits
    /// for its look, as nothing says its session runs nowhere.
    pub(in crate::node) fn ask_unbegun_arisen(
        &self,
        kept: &[String],
        step: Option<&str>,
        arose: Option<Arose>,
    ) {
        if step != Some(Step::Answer.name()) || arose != Some(Arose::There) || kept.is_empty() {
            return;
        }
        self.unbegun_woken();
        (self.unbegun.woken.woke.lock())
            .unwrap_or_else(PoisonError::into_inner)
            .extend(kept.iter().cloned());
        self.ask_unbegun_woken();
    }

    /// Asks after the carries the asking was woken for, those of
    /// them that are due ([`Self::ask_unbegun_of`]): at once, or,
    /// where asks are out still, as those come in, when this is
    /// asked again.
    pub(super) fn ask_unbegun_woken(&self) {
        if self.unbegun.out.load(Ordering::SeqCst) {
            return;
        }
        let woke = self.unbegun.woken.take();
        if !woke.is_empty() {
            self.ask_unbegun_of(Some(&woke));
        }
    }
}
