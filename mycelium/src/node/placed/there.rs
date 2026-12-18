//! A start begun on the machine placement chose, on the next where
//! that one hasn't the folder it names, or here.

use super::super::{
    AND_HERE, Admits, Counts, FOLDER_ASKED_OF_MOST, RELAYED_ANSWERED_LEAST, Screen, Shared, Sought,
    TREES_ALONE, held_here_already, held_there_already, here_where_it_lacks_its_folder,
    lacks_its_folder, placed_as, relayed_within, starts_in,
};
use crate::placement::{Miss, Need, Placement};
use crate::store::Store;
use crate::wire::{Reply, Start};
use crate::{hold, placement};

impl<S: Store> Shared<S> {
    /// Starts `asked`, asked at `at`, on `machine`, where placement chose
    /// it when `weighed`, in `fence` behind `screen`; or on the machine
    /// placement chooses next where that one hasn't its folder
    /// ([`Self::asked_where_its_folder_is`]); or here, where placement
    /// then chooses this machine, or at once for a strict start naming
    /// no need ([`here_where_it_lacks_its_folder`]), within the same
    /// start.
    pub(in crate::node) async fn started_where_placed(
        &self,
        placed: (String, jiff::Timestamp),
        asked: Start,
        ground: (i64, Option<crate::declared::Kind>, Screen, &Admits),
    ) -> Reply {
        let (at, fence, screen, admits) = ground;
        let (pinned, why) = match self.asked_where_its_folder_is(placed, &asked, ground).await {
            Sought::Answered(machine, weighed, reply) => {
                let chosen = (machine.as_str(), self.machine.as_str());
                let (pinned, why) = match here_where_it_lacks_its_folder(chosen, asked, reply) {
                    Ok(instead) => instead,
                    Err(reply) => return reply,
                };
                // Quoted, since the folder in it is one the asker chose.
                let said = why.escape_debug();
                said!("a start placed on {machine} is placed here instead, as {said}");
                // Nothing began there, so it weighs there no longer.
                self.lock().starts.unplaced(&machine, weighed);
                (pinned, why)
            }
            Sought::Lacked { why, here: false } => return Err(why),
            Sought::Lacked { why, here: true } => {
                let said = why.escape_debug();
                said!("a start no machine asked has the folder of is placed here, as {said}");
                let mut pinned = asked;
                let here = Need::Machine(self.machine.clone());
                pinned.work.needs.push(here);
                (pinned, why)
            }
        };
        self.placed_here((pinned, at), fence, screen, admits)
            .await
            .map_err(|again| format!("{why}{AND_HERE}{again}"))
    }

    /// Asks `asked`, asked at `at`, of `machine`, where placement chose it
    /// when `weighed`, and, each time the machine asked answers that it
    /// hasn't the folder the start names ([`lacks_its_folder`]), of the
    /// other machine placement chooses with each such machine refused:
    /// it began nothing there, so it weighs there no longer, and an agents'
    /// machine that hasn't a folder doesn't fail a start the next machine
    /// has it for. It asks no more than [`FOLDER_ASKED_OF_MOST`] machines
    /// so, and none once only [`RELAYED_ANSWERED_LEAST`] is left of the
    /// start's while, nor where placement would take it here, which is
    /// its caller's to place, or nowhere. However it stops, the start
    /// weighs on no machine that hadn't its folder.
    async fn asked_where_its_folder_is(
        &self,
        (mut machine, mut weighed): (String, jiff::Timestamp),
        asked: &Start,
        (at, fence, screen, admits): (i64, Option<crate::declared::Kind>, Screen, &Admits),
    ) -> Sought {
        let named = hold::turn::sessions_named(&asked.command);
        let mut lacking: Vec<Miss> = Vec::new();
        loop {
            let within = relayed_within(at, jiff::Timestamp::now().as_millisecond());
            let fenced = (starts_in(fence, screen), within);
            let reply = self.start_on(machine.clone(), asked.clone(), fenced).await;
            // Refused by its machine's own hold, alone or as a relay taken
            // as an agent's, it began nothing there, so it weighs there no
            // longer (followups 454 and 495). Nor do a carry's trees this
            // node asked of no link.
            if let Err(why) = &reply
                && (held_there_already(why, &machine, &named)
                    || self.asker_hung_up(why)
                    || why == TREES_ALONE)
            {
                self.lock().starts.unplaced(&machine, weighed);
            }
            let chosen = (machine.as_str(), self.machine.as_str());
            let lacked = lacks_its_folder(chosen, asked, &reply).zip(reply.as_ref().err().cloned());
            let Some((miss, why)) = lacked else {
                return Sought::Answered(machine, weighed, reply);
            };
            // It began nothing there, so it weighs there no longer,
            // whether or not another machine is asked.
            self.lock().starts.unplaced(&machine, weighed);
            let left = relayed_within(at, jiff::Timestamp::now().as_millisecond());
            if lacking.len() >= FOLDER_ASKED_OF_MOST || left <= RELAYED_ANSWERED_LEAST {
                return Sought::Lacked { why, here: false };
            }
            lacking.push(miss);
            let ground = (fence, screen, admits);
            let (decision, again) =
                self.decided_passing(&placed_as(asked), Counts::Always, ground, &lacking);
            match decision.placement {
                Placement::Placed { machine: next, .. } if next != self.machine => {
                    said!(
                        "a start placed on {machine}, which hasn't its folder, is asked of {next}"
                    );
                    (machine, weighed) = (next, again);
                }
                Placement::Placed { machine: here, .. } => {
                    // Its caller's to place here, counted then.
                    self.lock().starts.unplaced(&here, again);
                    return Sought::Lacked { why, here: true };
                }
                Placement::Pending { .. } | Placement::Refused { .. } => {
                    return Sought::Lacked { why, here: false };
                }
            }
        }
    }

    /// Starts `asked`, asked at `at`, here where placement takes it here,
    /// placing it in `fence` behind `screen` as [`Self::placed`] does, so
    /// a start that couldn't begin elsewhere is held here to the same
    /// ground as one placed here first. Refused by this machine's own
    /// hold ([`held_here_already`]), or placed elsewhere and so never
    /// asked, it began nothing, so it weighs where it was placed no
    /// longer (followup 493).
    pub(in crate::node) async fn placed_here(
        &self,
        (asked, at): (Start, i64),
        fence: Option<crate::declared::Kind>,
        screen: Screen,
        admits: &Admits,
    ) -> Reply {
        let within = relayed_within(at, jiff::Timestamp::now().as_millisecond());
        let (decision, weighed) = self.decided(&asked.work, Counts::Always, fence, screen, admits);
        match decision.placement {
            Placement::Placed { machine, .. } if machine == self.machine => {
                let named = hold::turn::sessions_named(&asked.command);
                let reply = self
                    .start_on(machine.clone(), asked, (starts_in(fence, screen), within))
                    .await;
                if let Err(why) = &reply
                    && (held_here_already(why, &machine, &named) || self.asker_hung_up(why))
                {
                    self.lock().starts.unplaced(&machine, weighed);
                }
                reply
            }
            Placement::Placed { machine, .. } => {
                self.lock().starts.unplaced(&machine, weighed);
                Err(format!("it would go to {machine}"))
            }
            Placement::Pending { misses } | Placement::Refused { misses } => Err(format!(
                "{} doesn't take it now: {}",
                self.machine,
                placement::said_to(&asked.work, &misses)
            )),
        }
    }
}
