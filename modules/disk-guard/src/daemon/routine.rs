//! Routine work and the power it waits for: upkeep and the night's
//! count wait for the charger, which the status says from the first
//! step off it, and go on a battery over half once the machine has
//! been three days without a spare moment on one.

use super::{Guard, Senses};
use crate::clock::Tick;
use crate::decide::{CHARGER_BOUND, charged, powered, spare, waited_out, waits_for};
use serde::Serialize;

/// What the status says of routine work the power keeps waiting.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Waits {
    /// What it waits for: the charger, or on one, power saving's end.
    pub waits_for: &'static str,
    /// Since when, in wall seconds, upkeep and the count go on a
    /// battery over half all the same, each once it has itself waited
    /// three days: from three days after the machine's last spare
    /// moment on the charger, and none before then or on a charger.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bound_since: Option<f64>,
}

/// What a step's power lets routine work do.
#[derive(Clone, Copy)]
pub(super) struct Moment {
    /// On the charger, not saving power, awake ten minutes and not
    /// overloaded: routine work goes.
    pub(super) spare: bool,
    /// On a battery over half otherwise as spare: what can't wait for
    /// the charger goes.
    pub(super) charged: bool,
    /// Charged, and three days without a spare moment: routine work
    /// that has itself waited three days goes.
    pub(super) bound: bool,
}

impl Guard {
    /// What the power `senses` reads lets routine work do at `tick`,
    /// on a machine `overloaded` or not, keeping when it was last
    /// spare and what the status says is waited for. Three days are
    /// counted from the last spare moment, or where none is remembered
    /// or one is dated ahead of the clock, from this look: a laptop
    /// opened only off the charger would otherwise have no upkeep and
    /// no count for as long as it was, where a day off it loses
    /// nothing by waiting.
    pub(super) fn power_moment(
        &mut self,
        senses: &Senses,
        tick: &Tick,
        overloaded: bool,
    ) -> Moment {
        let (power, saver, now) = (senses.power, senses.saver, tick.wall);
        let spare = spare(power, saver, &self.memory.awake, now) && !overloaded;
        let charged = charged(power, saver, &self.memory.awake, now) && !overloaded;
        if spare || self.memory.spare_at.is_none_or(|at| at > now) {
            self.memory.spare_at = Some(now);
        }
        let bound_since = (self.memory.spare_at)
            .map(|at| at + CHARGER_BOUND)
            .filter(|since| *since <= now && !power.on_charger);
        self.memory.waits = waits_for(power, saver).map(|waits_for| Waits {
            waits_for,
            bound_since,
        });
        Moment {
            spare,
            charged,
            bound: charged && bound_since.is_some(),
        }
    }

    /// Whether the power can spare upkeep at `now`: at a spare moment;
    /// on a battery over half where a disk is `pressing`, its bands
    /// letting it past 70% used; or by the three days' bound, where
    /// none has run for three days or none is remembered.
    pub(super) fn upkeep_goes(&self, moment: Moment, pressing: bool, now: f64) -> bool {
        let waited = moment.bound && waited_out(self.memory.upkept, now);
        moment.spare || (moment.charged && pressing) || waited
    }

    /// Whether the night's count has the power to begin or go on at
    /// `now`: on the charger and not saving power, or by the three
    /// days' bound, no count having run to its end for three days.
    pub(super) fn count_powered(&self, senses: &Senses, moment: Moment, now: f64) -> bool {
        #[cfg(target_os = "linux")]
        let waited = {
            let (looked, last) = self.count_last_ended();
            looked && waited_out(last, now)
        };
        // Anywhere but Linux no disk keeps trees a count could read.
        #[cfg(not(target_os = "linux"))]
        let (waited, _) = (false, now);
        powered(senses.power, senses.saver) || (moment.bound && waited)
    }
}
