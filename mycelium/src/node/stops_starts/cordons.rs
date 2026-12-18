//! How an armed node cordons a machine its watch would empty or
//! stop, before it does either, and when the cordon comes off.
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
//! heavy run in hand, and that it takes this node as its emptier
//! ([`super::emptied_by`]), the emptying is begun
//! ([`super::empties`]). A machine that doesn't say its runs, names
//! another node or none, or isn't heard, waits.
//!
//! Which node cordons a machine to empty it is judged apart from
//! which stops one ([`super::ToEmpty`]), and such a cordon
//! asks nothing of how the machine is stopped: root's file naming
//! the machine is what arms an emptying, so a node that holds no
//! provider's sign-in empties what another node then stops.
//!
//! One machine is cordoned to be emptied at a time: while one is,
//! the node cordons no other so, whichever machine its watch names
//! meanwhile, since leaving one part emptied to begin on another
//! moves sessions for nothing.
//!
//! A machine a look would stop where it stands, nothing being on
//! it, is cordoned first too, beside any cordoned to be emptied,
//! and its stop is asked no sooner than [`STANDS_FIRST`] on
//! ([`Shared::stood_aside`]). A stop is judged by the machine's
//! record as this node last heard it, which trails what is laid on
//! the machine, so one asked at the look that first would stop it
//! cut a run a placer had laid there since that record. A placer
//! that reads the cordon sends new work there last, or none, and
//! the record the stop is then judged by is measured once the
//! cordon stands. Such a machine is not emptied, unless its watch
//! comes to say so.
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
//! itself, so a session on it still begins work there; a run
//! laid on the machine between the record that said none in hand and
//! the emptying's first carry runs beside it, and keeps the machine
//! up at its stop; a placer that reads no cordon still lays a run on
//! a machine cordoned to be stopped, which is cut where the record
//! doesn't say it yet; and a machine nothing is on is paid for
//! [`STANDS_FIRST`] longer before each stop.

use std::path::Path;
use std::time::Duration;

use jiff::Timestamp;
use serde_json::json;
use tokio::time::Instant;

use super::super::Shared;
use super::acts::{self, Ended, OLD};
use super::armed::{ARMED, May, Outside};
use super::empties::{Asked, Hands, Moved, WHY, With, kept};
use super::{LOOKS_EVERY, Line};
use crate::balance::Act;
use crate::store::Store;

/// What keeps a machine up that says it has a heavy run in hand, or
/// doesn't say that it has none: a machine no worker of this node's,
/// one it doesn't hear, a record said too long ago, runs in hand,
/// and no count of them, each by the name a stop weighs it under
/// ([`Shared::keeps_up`]).
const MAY_RUN: [&str; 5] = ["lasting", "unheard", OLD, "runs", "untold"];

/// How much under its minute a look may come and be that minute's
/// still: a look's instant trails its tick by what the look read
/// first, which differs look to look.
const COMES_EARLY: Duration = Duration::from_secs(5);

/// How long a cordon stands on a machine nothing is on before its
/// stop is asked: until the third look on, however little under
/// three minutes that look comes ([`COMES_EARLY`]), where one held
/// to the three whole waited a look more. It is near twice what a
/// record may be old as a stop is judged by it
/// ([`Shared::keeps_up`]), so that record was measured near half of
/// this after the cordon at the least, which is what a placer that
/// reads the cordon takes to hear of it and a run it laid before
/// takes to show.
pub(super) const STANDS_FIRST: Duration =
    Duration::from_secs(3 * LOOKS_EVERY.as_secs() - COMES_EARLY.as_secs());

impl<S: Store> Shared<S> {
    /// Whether `machine` says, in its own record said now, that it
    /// has no heavy run in hand, running or waiting: judged as a
    /// stop judges it, so a machine read here as having none is not
    /// kept up by a run at its stop.
    pub(super) fn none_in_hand(&self, machine: &str) -> bool {
        let keeps = self.keeps_up(machine, Timestamp::now());
        !keeps.iter().any(|one| MAY_RUN.contains(&one.as_str()))
    }

    /// Whether `machine` is cordoned to be stopped where it stands,
    /// as `hands` holds it and the node cordons it still.
    pub(super) fn aside(&self, machine: &str, hands: &Hands) -> bool {
        hands.aside.holds(machine) && self.demand.cordoned().iter().any(|one| one == machine)
    }

    /// Whether `machine`, which a look would stop where it stands,
    /// may be asked stopped as of `now`: its cordon has stood
    /// [`STANDS_FIRST`]. One not cordoned to be stopped is cordoned
    /// at this look, as one to empty is ([`Self::cordons`]), a line
    /// kept in `folder`, and asked nothing yet.
    pub(super) async fn stood_aside(
        &self,
        machine: &str,
        outside: Option<Outside>,
        hands: &Hands,
        (folder, now): (&Path, Instant),
    ) -> bool {
        if !self.aside(machine, hands) {
            let to = (Act::Stop, now);
            self.cordons(machine, outside, to, hands, folder).await;
        }
        hands.aside.kept_for(machine, STANDS_FIRST, now)
    }

    /// What one look of an armed node does of cordons, by its `line`,
    /// on the machines it `may` stop, answering the emptying to
    /// begin, if any, and laying the machines it cordons now for its
    /// machine's record to say. A cordon comes off where root's file
    /// names its machine no more, its machine says it is kept, or
    /// the verdict has turned, whether or not the node is the one
    /// to act. Where it is the one to empty, and `with`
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
        let asked = match with.filter(|_| line.to_empty.empties) {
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
    /// `line`: none where no machine is cordoned to be emptied,
    /// when the one its watch would empty is cordoned instead, and
    /// none while the machine cordoned waits for its stop, says a
    /// heavy run in hand, doesn't name this node as its emptier in
    /// its own record said now, or was emptied inside twenty
    /// minutes. A
    /// machine cordoned to be stopped where it stands is one to
    /// empty only once its watch would empty it.
    async fn cordons_or_empties(
        &self,
        line: &Line,
        may: &May,
        (lands, with): (&[String], With),
        hands: &Hands,
        folder: &Path,
    ) -> Option<Asked> {
        let outside = |machine: &str| may.get(machine).cloned().flatten();
        let due = acts::due_to(line, may, Act::Empty);
        let empties = |one: &String| due == Some(one.as_str()) || !self.aside(one, hands);
        let Some(machine) = self.demand.cordoned().into_iter().find(empties) else {
            let to = (Act::Empty, Instant::now());
            self.cordons(due?, outside(due?), to, hands, folder).await;
            return None;
        };
        hands.aside.forget(&machine);
        let waits = hands.emptied.holds(&machine) || !self.none_in_hand(&machine);
        let unnamed = !self.names_this_node(&machine);
        if waits || unnamed || !hands.emptying.begin(&machine, Instant::now()) {
            return None;
        }
        said!("empties {machine}, which it cordons and which says no heavy run in hand");
        Some(Asked {
            with,
            to: lands.iter().find(|one| **one != machine).cloned(),
            machine,
        })
    }

    /// Cordons `machine`, which a look would empty or stop as `to`
    /// says, at its instant, and keeps a line of it in `folder`:
    /// one to stop where it is this node's to stop, `outside` being
    /// what the arming file says of one its book doesn't hold, and
    /// one to empty where the node may empty it
    /// ([`Self::empties_it`]). One that isn't is left as it is, a
    /// line kept of why, and judged again no sooner than such an
    /// act is begun again. None is cordoned while an act of its kind is under way
    /// or inside twenty minutes of this machine's last.
    async fn cordons(
        &self,
        machine: &str,
        outside: Option<Outside>,
        (to, now): (Act, Instant),
        hands: &Hands,
        folder: &Path,
    ) {
        let stops = to == Act::Stop;
        let acting = if stops {
            &hands.stopping
        } else {
            &hands.emptying
        };
        if !acting.begin(machine, now) {
            return;
        }
        let ours = if stops {
            (self.how_to_stop(machine, outside.as_ref()).await).map(|_| ())
        } else {
            self.empties_it(machine)
        };
        let at = Timestamp::now().to_string();
        let line = match ours {
            Ok(()) => {
                acting.let_go();
                self.demand.cordon(machine, WHY);
                let then = if stops {
                    hands.aside.add(machine, now);
                    "its stop is asked no sooner than the third look on, at a look that would \
                     stop it still"
                } else {
                    hands.aside.forget(machine);
                    "it is emptied once it says no heavy run in hand"
                };
                said!(
                    "cordons {machine}, which its look would {} and root armed it for: new \
                     work goes there last from now, and {then}",
                    if stops { "stop" } else { "empty" }
                );
                json!({
                    "at": at, "machine": self.machine, "word": ARMED,
                    "cordon": machine, "began": true,
                })
            }
            Err(why) => {
                acting.end(machine, now);
                let (act, said, ended) = if stops {
                    let ended = Ended::NotOurs(why);
                    ("stop", ended.said(machine), json!(ended))
                } else {
                    let ended = Moved::NotOurs(why);
                    ("empty", ended.said(machine), json!(ended))
                };
                said!("{said}");
                json!({
                    "at": at, "machine": self.machine, "word": ARMED,
                    act: machine, "ended": ended,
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
        hands.aside.forget(machine);
        said!("cordons {machine} no longer, so it takes work as any machine again: {why}");
        let at = Timestamp::now().to_string();
        let line = json!({
            "at": at, "machine": self.machine, "word": ARMED,
            "cordon": machine, "ended": why,
        });
        kept(folder.to_owned(), at, line).await;
    }
}
