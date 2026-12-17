//! How an armed node cordons a machine its watch would empty, before
//! it empties it, and when the cordon comes off.
//!
//! A look says to empty a machine once one fewer has been held of it
//! for twenty minutes and it holds a session, whatever heavy runs it
//! has in hand ([`crate::balance::Would`]): runs are lent to
//! whichever machine has cores free, so one that waited to say none
//! for twenty minutes together would seldom be emptied. An armed
//! node that is the one to act, and that root's file says how to
//! empty, then cordons the machine and no more: new work goes there
//! last, by this node's own placing and by that of every node that
//! hears its machine's record say so
//! ([`crate::facts::StopsAndStarts::cordons`]). At a later look where
//! the machine says, in its own record said now, that it has no
//! heavy run in hand, the emptying is begun ([`super::empties`]). A
//! machine that doesn't say its runs, or isn't heard, waits.
//!
//! One machine is cordoned at a time: while one is, the node cordons
//! no other, whichever machine its watch names meanwhile, since
//! leaving one part emptied to begin on another moves sessions for
//! nothing.
//!
//! The cordon comes off where the verdict turns, the watch holding
//! one more or that the machines stay as they are
//! ([`super::Line::turned`]); where root's file names the machine no
//! more or arms the node no more; where the look's reading says the
//! machine is kept by its own word ([`super::Line::stays`]), such a
//! machine being none to empty or to stop; and once the machine is
//! stopped.
//! It stays through a watch that holds nothing, as one short of
//! readings does, through one fewer held of another machine, through
//! an emptying that ends badly and through a stop its provider or
//! what is on the machine refuses: a cordon lifted at each of those
//! gave the machine work again, to be moved off it twenty minutes
//! on.
//!
//! What this costs, known: the machine's own node reads no cordon of
//! itself, so a session on it still begins work there; and a run
//! laid on the machine between the record that said none in hand and
//! the emptying's first carry runs beside it, and keeps the machine
//! up at its stop.

use std::path::Path;
use std::time::Duration;

use jiff::Timestamp;
use serde_json::json;
use tokio::time::Instant;

use super::super::Shared;
use super::Line;
use super::acts::{self, OLD};
use super::armed::{ARMED, May, Outside};
use super::empties::{Asked, Hands, Moved, WHY, With, kept};
use crate::balance::Act;
use crate::store::Store;

/// What keeps a machine up that says it has a heavy run in hand, or
/// doesn't say that it has none: a machine no worker of this node's,
/// one it doesn't hear, a record said too long ago, runs in hand,
/// and no count of them, each by the name a stop weighs it under
/// ([`Shared::keeps_up`]).
const MAY_RUN: [&str; 5] = ["lasting", "unheard", OLD, "runs", "untold"];

/// How long a cordon stands on a machine before its stop is asked.
pub(super) const STANDS_FIRST: Duration = Duration::from_secs(180);

impl<S: Store> Shared<S> {
    /// Whether `machine` says, in its own record said now, that it
    /// has no heavy run in hand, running or waiting: judged as a
    /// stop judges it, so a machine read here as having none is not
    /// kept up by a run at its stop.
    pub(super) fn none_in_hand(&self, machine: &str) -> bool {
        let keeps = self.keeps_up(machine, Timestamp::now());
        !keeps.iter().any(|one| MAY_RUN.contains(&one.as_str()))
    }

    /// Stands in for the cordon a stop waits on: a machine a look
    /// would stop is asked at once, as before, unless it is held as
    /// cordoned to stop, which nothing does yet.
    pub(super) async fn stood_aside(
        &self,
        machine: &str,
        _outside: Option<Outside>,
        hands: &Hands,
        _at: (&Path, Instant),
    ) -> bool {
        !hands.aside.holds(machine)
    }

    /// What one look of an armed node does of cordons, by its `line`,
    /// on the machines it `may` stop, answering the emptying to
    /// begin, if any, and laying the machines it cordons now for its
    /// machine's record to say. A cordon comes off where root's file
    /// names its machine no more, its machine says it is kept, or
    /// the verdict has turned, whether or not the node is the one
    /// to act. Where it is, and `with`
    /// says how it empties, a machine its watch would empty is
    /// cordoned, while none is; and a machine cordoned at an earlier
    /// look, not emptied and waiting for its stop, is to be emptied
    /// onto the first of `lands` that is another once it says no
    /// heavy run in hand, one emptying at a time. What it does is
    /// kept as a line in `folder`.
    pub(super) async fn cordons_by(
        &self,
        line: &Line,
        may: &May,
        (lands, with): (&[String], Option<With>),
        hands: &Hands,
        folder: &Path,
    ) -> Option<Asked> {
        for machine in self.demand.cordoned() {
            let why = if !may.contains_key(&machine) {
                "root's file names it no more"
            } else if line.stays.contains(&machine) {
                "it is kept by its own word"
            } else if line.turned {
                "its watch holds one fewer no longer"
            } else {
                continue;
            };
            self.cordons_no_more(&machine, why, hands, folder).await;
        }
        let asked = match with.filter(|_| line.acts) {
            Some(with) => {
                self.cordons_or_empties(line, may, (lands, with), hands, folder)
                    .await
            }
            None => None,
        };
        self.stops_starts.cordon(self.demand.cordoned());
        asked
    }

    /// The emptying a look of the node that acts begins, by its
    /// `line`: none where no machine is cordoned, when the one its
    /// watch would empty is cordoned instead, and none while the
    /// machine cordoned waits for its stop, says a heavy run in
    /// hand or was emptied inside twenty minutes.
    async fn cordons_or_empties(
        &self,
        line: &Line,
        may: &May,
        (lands, with): (&[String], With),
        hands: &Hands,
        folder: &Path,
    ) -> Option<Asked> {
        let outside = |machine: &str| may.get(machine).cloned().flatten();
        let Some(machine) = self.demand.cordoned().into_iter().next() else {
            let machine = acts::due_to(line, may, Act::Empty)?;
            self.cordons(machine, outside(machine), hands, folder).await;
            return None;
        };
        let waits = hands.emptied.holds(&machine) || !self.none_in_hand(&machine);
        if waits || !hands.emptying.begin(&machine, Instant::now()) {
            return None;
        }
        said!("empties {machine}, which it cordons and which says no heavy run in hand");
        Some(Asked {
            outside: outside(&machine),
            with,
            to: lands.iter().find(|one| **one != machine).cloned(),
            machine,
        })
    }

    /// Cordons `machine`, which a look would empty, where it is this
    /// node's to stop, `outside` being what the arming file says of
    /// one its book doesn't hold, and keeps a line of it in
    /// `folder`. One that isn't the node's to stop is left as it is,
    /// a line kept of why, and judged again no sooner than an
    /// emptying is begun again. None is cordoned while an emptying
    /// is under way or inside twenty minutes of this machine's last.
    async fn cordons(&self, machine: &str, outside: Option<Outside>, hands: &Hands, folder: &Path) {
        if !hands.emptying.begin(machine, Instant::now()) {
            return;
        }
        let ours = self.how_to_stop(machine, outside.as_ref()).await;
        let at = Timestamp::now().to_string();
        let line = match ours {
            Ok(_) => {
                hands.emptying.let_go();
                self.demand.cordon(machine, WHY);
                said!(
                    "cordons {machine}, which its look would empty and root armed it for: new \
                     work goes there last from now, and it is emptied once it says no heavy \
                     run in hand"
                );
                json!({
                    "at": at, "machine": self.machine, "word": ARMED,
                    "cordon": machine, "began": true,
                })
            }
            Err(why) => {
                hands.emptying.end(machine, Instant::now());
                let ended = Moved::NotOurs(why);
                said!("{}", ended.said(machine));
                json!({
                    "at": at, "machine": self.machine, "word": ARMED,
                    "empty": machine, "ended": ended,
                })
            }
        };
        kept(folder.to_owned(), at, line).await;
    }

    /// Cordons `machine` no longer, for `why`: it takes work as any
    /// machine again, waits for no stop of this node's, and a line
    /// in `folder` says so. An emptying of it under way runs on to
    /// its end.
    async fn cordons_no_more(&self, machine: &str, why: &str, hands: &Hands, folder: &Path) {
        self.demand.uncordon(machine);
        hands.emptied.forget(machine);
        said!("cordons {machine} no longer, so it takes work as any machine again: {why}");
        let at = Timestamp::now().to_string();
        let line = json!({
            "at": at, "machine": self.machine, "word": ARMED,
            "cordon": machine, "ended": why,
        });
        kept(folder.to_owned(), at, line).await;
    }
}
