//! What the cells a carry concerns are told once it ended, and the
//! carry each telling names.
//!
//! Every telling names the same four things of its carry, and each is
//! a string: handed in a row, two could trade places and still
//! compile, and a cell would read that a carry went to the machine it
//! left. [`Moved`] names each, so a place is given by its name and
//! not by where it stands in a row.

use super::{Carried, plural, said_whole, step_said};

/// What a carry moved and where, as a telling names it.
#[derive(Debug, Clone, Copy)]
pub struct Moved<'a> {
    /// The quest whose sessions the carry is of.
    pub quest: &'a str,
    /// Those sessions, as they are said to a cell.
    pub names: &'a str,
    /// The machine whose node carried them, or began to.
    pub here: &'a str,
    /// The machine they went to, or were to go to.
    pub to: &'a str,
}

/// What whoever ordered the carry `of` some sessions is told once
/// its node has carried it on and it `ended`: where it went through, how many started there and
/// which were passed over; where it failed, the step and that step's
/// own words, as [`super::failed_at`] read them, since they are the
/// only place the cause is said. Those words may quote another's, as
/// a refusal's are the session's own from a file any session here may
/// write, and the node says them in its own voice, so they are
/// escaped and cut ([`super::through::escaped_and_cut_between`]): one
/// line of so much, in which nothing a session wrote reads as the
/// node's.
#[must_use]
pub fn ended_said(of: Moved<'_>, ended: Result<&Carried, Option<&(String, String)>>) -> String {
    let (quest, names, to) = (of.quest, of.names, of.to);
    let carry = format!("The carry of {names} ({quest}) to {to} that you ordered");
    match ended {
        Ok(carried) => {
            let started = plural(carried.sessions.len(), "session");
            let passed = if carried.skipped.is_empty() {
                String::new()
            } else {
                format!(
                    "; passed over, each as it was: {}",
                    carried.skipped.join(", ")
                )
            };
            format!("{carry} went through: {started} started on {to}{passed}.")
        }
        Err(failed) => no_further(&carry, of.here, failed),
    }
}

/// What the cell that orchestrates the quest is told where the carry
/// `of` its sessions, which `by` ordered and it didn't, `failed` and left one closed where it was: the step and
/// that step's own words, escaped and cut as [`ended_said`] cuts
/// them. A session that asked its own carry, and one its node carried
/// to ease the machine, has nobody else that reads why it rests: the
/// first is told at an address it no longer reads, the second's
/// orderer is no address at all.
#[must_use]
pub fn orchestrator_said(of: Moved<'_>, by: &str, failed: Option<&(String, String)>) -> String {
    let (quest, names, to) = (of.quest, of.names, of.to);
    let carry =
        format!("The carry of {names} ({quest}, which you orchestrate) to {to}, ordered by {by},");
    no_further(&carry, of.here, failed)
}

/// What the cell that started the sessions a carry is `of` is told
/// where that carry, which `by` ordered and it didn't, `failed` and
/// left them closed where they were: that it hears as
/// the cell that started them, which says no more of whose they are
/// than that, then the step and that step's own words, escaped and
/// cut as [`ended_said`] cuts them. A cell that orchestrates a quest
/// from another machine is in no record of the carrying node's, and
/// is most often the cell that started the quest's sessions.
#[must_use]
pub fn starter_said(of: Moved<'_>, by: &str, failed: Option<&(String, String)>) -> String {
    let (quest, names, to) = (of.quest, of.names, of.to);
    let carry = format!(
        "You are told this as the cell that started {names}, whose carry ({quest}) to {to}, \
         ordered by {by},"
    );
    no_further(&carry, of.here, failed)
}

/// That what `carry` opens by naming `failed`, at the step and with
/// the step's own words where one said why, escaped and cut as
/// [`ended_said`] cuts them, and that the node of `here`, said by its
/// machine's name since whoever is told may be on another, carries it
/// no further.
fn no_further(carry: &str, here: &str, failed: Option<&(String, String)>) -> String {
    match failed {
        Some((step, said)) => format!(
            "{carry} failed at its {} step, and {here}'s node carries it no further: {}",
            step_said(step),
            said_whole(said)
        ),
        None => {
            format!("{carry} failed, and {here}'s node carries it no further; no step said why.")
        }
    }
}
