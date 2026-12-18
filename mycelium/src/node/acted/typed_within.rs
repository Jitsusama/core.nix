//! An act its machine holds to the person's line (`typed_within_s`,
//! [`acts::typed_within`]), judged where it is declared: it runs
//! only for the session this node itself saw the person write to,
//! within the seconds its row names.
//!
//! The acts held so open a page before the person or post in their
//! name, so what lets one run is proved on the machine
//! that declares it and is never its asker's word, nor the word of
//! the node its asker stands on. All that node says here is the
//! address of the session that asks. This node holds whether, and
//! when, it saw the person write to that session
//! ([`super::super::marks`]): in memory alone, so a node that
//! started again refuses until they next write.
//!
//! Known wrong, each said where the key is declared too. A key the
//! person types in a window joined to a session on another machine
//! is seen by one program of this machine's alone, the one that
//! hands it on, so it lets an act run only where that program says
//! so and the machine declares it (`../marks/keyed.rs`): else such
//! a session is vouched only by a line sent it from a surface this
//! machine proves. The proof of a surface, of a pi and of that
//! program holds against habit and mistake and not against a
//! process of the person's account that no fence holds. A line vouches for every act held
//! so that its session asks within the seconds, not for the one
//! thing the line asked for. And this node reads every ask of a
//! worker it dialled as a strictly fenced agent's, so such a
//! worker's strict holds are stopped at its own worker socket, which
//! lets none ask, and not here.

use serde_json::Value;

use super::super::{Shared, refused};
use crate::acts;
use crate::declared::Kind;
use crate::store::Store;
use crate::wire::By;

impl<S: Store> Shared<S> {
    /// Lets the act `name`, which this machine `declared`, run for
    /// who asks it, the session at `cell` asking as `by`, where its
    /// row names the seconds within which the person must have
    /// written to its asker ([`acts::typed_within`]): a session this
    /// node saw them write to no longer ago, by its address and by
    /// the machine its record `started` says it asked from or on,
    /// together, so a session elsewhere of the same address lets
    /// nothing. The person asking at this node's own socket, who is
    /// no session, is held to no line of their own. A row that names
    /// no seconds lets anyone. `dialled` is whether a worker this
    /// node dialled asks, whose every ask reads as strict here.
    ///
    /// # Errors
    ///
    /// Where the asker is strictly fenced, as this node judged it or
    /// as a machine it didn't dial said; where no session's address
    /// was proved for the ask; and where this node holds no line of
    /// the person's to that session, or none new enough, in the
    /// words [`acts::typed_within::held`] says. Each is said to the
    /// node's log as a run refused, once, here.
    pub(super) fn lets_its_line(
        &self,
        declared: &acts::Act,
        name: &str,
        (cell, by): (Option<&str>, By),
        (started, dialled): (&Value, bool),
    ) -> Result<(), String> {
        let Some(within) = declared.typed_within_s else {
            return Ok(());
        };
        let on = [&started["from"], &started["asked_on"]].map(Value::as_str);
        let here = on[0] == Some(self.machine.as_str());
        if cell.is_none() && by == By::Person && here {
            return Ok(());
        }
        let judged = || {
            if by == By::Agent(Kind::Strict) && !dialled {
                return Err(acts::typed_within::refuses_strict(&self.machine, name));
            }
            let Some(address) = cell else {
                return Err(acts::typed_within::refuses_unnamed(&self.machine, name));
            };
            let on: Vec<&str> = on.into_iter().flatten().collect();
            let age = self.marks.wrote_to_ago(address, &on);
            let clock = (self.marks.written_since(), jiff::Timestamp::now());
            acts::typed_within::held((&self.machine, name), within, address, age, clock)
        };
        judged().inspect_err(|why| refused(why))
    }
}
