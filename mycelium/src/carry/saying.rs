//! Where a carry says its lines, one for each step as it stands, and
//! how long each step took by the time it says so.

use serde::Serialize;
use serde_json::{Value, json};

use super::{Arose, Arrived, Carried, Failed, Step, Stood};
use crate::timings::{Clock, Took, millis};

/// One line a carry says: a step, how it stands, and one plain line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Line {
    /// The step.
    pub step: Step,
    /// How it stands.
    pub state: Stood,
    /// What happened, in one plain line.
    pub said: String,
    /// How long the step took, in milliseconds, once it is done, skipped
    /// or failed: from the first line that said it was begun.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ms: Option<u64>,
    /// Where the failure arose, on a failed line whose step can tell
    /// ([`Arose`]); left out of every other line.
    #[serde(rename = "where", skip_serializing_if = "Option::is_none")]
    pub arose: Option<Arose>,
}

/// Where a carry says its lines, timing each step from the first line
/// that says it was begun to the one that says it finished, or, where no
/// line said it was begun, from when the step before it finished, or the
/// carry began, so every step that finishes or fails says how long.
pub(super) struct Saying<'a, F> {
    say: &'a mut F,
    clock: Clock,
    /// When the carry began here.
    began: std::time::Instant,
    /// When the last step finished, or the carry began.
    last: std::time::Instant,
    /// Each step begun and not yet finished, with when it began.
    open: Vec<(Step, std::time::Instant)>,
    /// Each session handed to its machine's node to carry on, by address.
    pub(super) handed: Vec<String>,
    /// How long each finished step took, in the order they finished.
    took: Vec<Took>,
}

impl<'a, F: FnMut(&Value)> Saying<'a, F> {
    /// Saying to `say`, reading the time from `clock`.
    pub(super) fn new(say: &'a mut F, mut clock: Clock) -> Self {
        let began = clock();
        Self {
            say,
            clock,
            began,
            last: began,
            open: Vec::new(),
            handed: Vec::new(),
            took: Vec::new(),
        }
    }

    /// Says how `step` stands, with how long it took once it finished.
    pub(super) fn line(&mut self, step: Step, state: Stood, said: String) {
        self.line_arisen(step, state, said, None);
    }

    /// As [`Self::line`], saying besides where a failure `arose`,
    /// where the step that failed can tell.
    pub(super) fn line_arisen(
        &mut self,
        step: Step,
        state: Stood,
        said: String,
        arose: Option<Arose>,
    ) {
        let now = (self.clock)();
        let opened = self.open.iter().position(|(open, _)| *open == step);
        let ms = match (state, opened) {
            (Stood::Doing, None) => {
                self.open.push((step, now));
                None
            }
            (Stood::Doing, Some(_)) => None,
            (Stood::Done | Stood::Skipped | Stood::Failed, opened) => {
                let since = opened.map_or(self.last, |at| self.open.remove(at).1);
                self.last = now;
                let ms = millis(now.saturating_duration_since(since));
                self.took.push(Took {
                    step: step.name().to_owned(),
                    ms,
                });
                Some(ms)
            }
        };
        (self.say)(&json!(Line {
            step,
            state,
            said,
            ms,
            arose
        }));
    }

    /// The last line of a carry that went through as `step` says, to
    /// `to`, with each session started there and those `skipped`, and how
    /// long it and each of its steps took.
    pub(super) fn carried(
        &mut self,
        step: &'static str,
        to: &str,
        sessions: Vec<Arrived>,
        skipped: Vec<String>,
    ) -> Carried {
        let now = (self.clock)();
        Carried {
            step,
            state: Stood::Done,
            machine: to.to_owned(),
            sessions,
            skipped,
            handed: self.handed.clone(),
            ms: millis(now.saturating_duration_since(self.began)),
            steps: self.took.clone(),
        }
    }

    /// What `done` answered, or, once it has failed, its step said failed
    /// with why, so the carry goes no further.
    pub(super) fn or_failed<T>(
        &mut self,
        step: Step,
        done: Result<T, String>,
    ) -> Result<T, Failed> {
        done.map_err(|why| {
            self.line(step, Stood::Failed, why);
            Failed { step }
        })
    }
}
