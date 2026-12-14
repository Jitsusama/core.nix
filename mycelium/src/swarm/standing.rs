//! How a session stands: the words it is counted, headed and said
//! by, and how a record of one is read as standing.

use serde_json::{Value, json};

use super::{FAINT, RED, YELLOW};

/// How a session stands, as a team counts it, worst first, and dormant
/// after them, as a cell is that parked to give back its memory, which a
/// team doesn't count. Last is out of reach, as a cell is whose machine
/// no link reaches: nothing says how it stands there, so it is kept and
/// said so rather than let fall out of what a person finds it by, and a
/// team doesn't count it either.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Standing {
    NeedsYou,
    Stuck,
    Moving,
    Quiet,
    Dormant,
    Unreachable,
}

impl Standing {
    /// Each a team counts, in the order the header says them.
    pub(super) const EACH: [Self; 4] = [Self::NeedsYou, Self::Stuck, Self::Moving, Self::Quiet];

    /// Each a cell may stand as, in the order the header says them.
    pub(crate) const CELLS: [Self; 5] = [
        Self::NeedsYou,
        Self::Stuck,
        Self::Moving,
        Self::Quiet,
        Self::Dormant,
    ];

    /// Each a cell may stand as and a network counts: those the header
    /// says, then out of reach, which no header has a column for.
    pub(crate) const COUNTED: [Self; 6] = [
        Self::NeedsYou,
        Self::Stuck,
        Self::Moving,
        Self::Quiet,
        Self::Dormant,
        Self::Unreachable,
    ];

    /// The word a team record counts it by.
    pub(crate) const fn counted(self) -> &'static str {
        match self {
            Self::NeedsYou => "needs-you",
            Self::Stuck => "stuck",
            Self::Moving => "moving",
            Self::Quiet => "quiet",
            Self::Dormant => "dormant",
            Self::Unreachable => "unreachable",
        }
    }

    /// Its column's header, which is its column's width too.
    pub(super) const fn header(self) -> &'static str {
        match self {
            Self::NeedsYou => "need you",
            Self::Stuck => "stuck",
            Self::Moving => "moving",
            Self::Quiet => "quiet",
            Self::Dormant => "dormant",
            Self::Unreachable => "out of reach",
        }
    }

    /// The word a session's line says it with.
    pub(crate) const fn said(self) -> &'static str {
        match self {
            Self::NeedsYou => "needs you",
            Self::Stuck => "stuck",
            Self::Moving => "moving",
            Self::Quiet => "quiet",
            Self::Dormant => "dormant",
            Self::Unreachable => "out of reach",
        }
    }

    pub(super) fn from_counted(word: &str) -> Option<Self> {
        Self::EACH.into_iter().find(|each| each.counted() == word)
    }

    /// How a session record stands as a cell: dormant where it parked,
    /// whether its process has ended yet or not, else as a team counts it,
    /// and none for one that has ended otherwise. Once the process of a
    /// session the node says runs `here` has ended, it's parked only as
    /// the node judges it, with something left to wake it; once nothing
    /// is, it has ended, whatever its presence still says. Of any other,
    /// its presence's word is all the node has, as it is of a record from
    /// a node that says no `here`. Whether its machine is out of reach is
    /// read before this, of its record's state
    /// ([`crate::networks::OutOfReach`]).
    pub(crate) fn of_cell(session: &Value) -> Option<Self> {
        let parked = json!("parked");
        let judged = session["here"] == json!(true) && session["standing"] != json!("running");
        if session["standing"] == parked || !judged && session["presence"]["state"] == parked {
            return Some(Self::Dormant);
        }
        Self::of(session)
    }

    /// What a session standing so is doing, or asks, where it says.
    pub(crate) fn doing(self, session: &Value) -> Option<&str> {
        match self {
            Self::NeedsYou => session["wants"]["said"].as_str(),
            Self::Stuck => Some("paused"),
            Self::Moving | Self::Quiet => session["step"].as_str(),
            Self::Dormant | Self::Unreachable => None,
        }
    }

    /// How a session record stands, or none for one that has ended.
    pub(crate) fn of(session: &Value) -> Option<Self> {
        let state = session["state"].as_str()?;
        if !matches!(state, "busy" | "idle") {
            return None;
        }
        if !session["wants"].is_null() {
            Some(Self::NeedsYou)
        } else if session["presence"]["paused"].as_bool() == Some(true) {
            Some(Self::Stuck)
        } else if state == "busy" {
            Some(Self::Moving)
        } else {
            Some(Self::Quiet)
        }
    }

    /// The colour a terminal says it in: needing you in yellow, stuck in
    /// red, quiet faint, so what to look at stands out before it's read.
    pub(crate) const fn colour(self) -> &'static str {
        match self {
            Self::NeedsYou => YELLOW,
            Self::Stuck => RED,
            Self::Moving => "",
            Self::Quiet | Self::Dormant | Self::Unreachable => FAINT,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::swarm::Swarm;
    use crate::swarm::steers::{Act, aim};
    use crate::swarm::tests::swarm;

    /// The harbour's swarm with one more session, which parked: addressed
    /// `address`, titled `title`, a member of Harbour, and paused as it
    /// parked where `paused` says.
    fn with_a_park(address: &str, title: &str, paused: bool) -> Swarm {
        let mut swarm = swarm();
        let id = format!("s-{}", address.to_lowercase());
        let mut presence = json!({"state": "parked"});
        if paused {
            presence["paused"] = json!(true);
        }
        swarm.sessions.push(json!({
            "key": format!("session:{id}"), "id": id, "address": address,
            "title": title, "state": "ended", "presence": presence,
        }));
        if let Some(members) = swarm.teams[1]["members"].as_array_mut() {
            members.push(json!(id));
        }
        swarm
    }

    /// The addresses `act`, aimed at what `asked` names, reaches, or why
    /// it reaches none.
    fn reached(swarm: &Swarm, act: Act, asked: &str) -> Result<Vec<String>, String> {
        let aimed = aim(swarm, act, asked)?;
        Ok((aimed.sessions.into_iter())
            .map(|each| each.address)
            .collect())
    }

    // A refused pause hands over no command that would resume another:
    // an address two sessions are listed by finds the first of them.
    // Both are listed by TIDE, since PAUSE is an act's word, which no
    // call is named by whoever it finds.
    #[test]
    fn a_pause_of_one_paused_already_names_no_call_that_reaches_another() {
        let mut swarm = swarm();
        let other = json!({"key": "session:s-other", "id": "s-other", "address": "TIDE",
                           "title": "Listed first", "state": "idle"});
        swarm.sessions.insert(0, other);
        for one in &mut swarm.sessions {
            if one["id"] == "s-pause" {
                one["address"] = json!("TIDE");
            }
        }
        assert_eq!(
            reached(&swarm, Act::Pause, "paused one"),
            Err("Paused one is paused already".to_owned()),
            "its address finds the other first, so the refusal names no call"
        );
    }

    // No wake reaches a machine out of reach, so no act names a session
    // there, whatever its presence said last of a park or a pause.
    #[test]
    fn a_session_out_of_reach_that_parked_paused_is_named_by_no_act() {
        let mut swarm = with_a_park("NAPS", "Napping one", true);
        if let Some(far) = swarm.sessions.last_mut() {
            far["state"] = json!("unreachable");
        }
        assert_eq!(
            reached(&swarm, Act::Resume, "NAPS"),
            Err("nothing in the swarm is named NAPS".to_owned()),
            "one out of reach is not found by its address"
        );
        assert_eq!(
            reached(&swarm, Act::Resume, "harbour"),
            Ok(vec!["PAUSE".to_owned()]),
            "and a resume of its team passes it by"
        );
    }

    // The swarm's acts name the sessions that run. One that parked gave
    // its memory back and waits to be woken, and is named by none.
    #[test]
    fn a_session_that_parked_and_is_not_paused_is_named_by_no_act() {
        let swarm = with_a_park("DOZE", "Dozing one", false);
        assert_eq!(
            reached(&swarm, Act::Resume, "DOZE"),
            Err("nothing in the swarm is named DOZE".to_owned()),
            "one that parked unpaused is not found by its address"
        );
        assert_eq!(
            reached(&swarm, Act::Pause, "harbour"),
            Ok(["LEAD", "BUSY", "ASK"].map(str::to_owned).to_vec()),
            "and a pause of its team passes it by"
        );
    }
}
