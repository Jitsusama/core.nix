//! How a session stands: the words it is counted, headed and said
//! by, and how a record of one is read as standing.

use serde_json::{Value, json};

use super::{FAINT, RED, Swarm, YELLOW, names, steers};
use crate::link::dial::quoted;

/// How a session stands, as a team counts it, worst first, and dormant
/// after them, as a cell is that parked to give back its memory, which a
/// team doesn't count. Last is out of reach, as a cell is whose machine
/// no link reaches: nothing says how it stands there, so it is kept and
/// said so rather than let fall out of what a person finds it by, and a
/// team doesn't count it either. Stuck is one that can't go on by
/// itself, which only a team says, of a session a hold parked while its
/// record still says it runs; paused is one its person, or a cell for
/// them, paused, which a resume ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Standing {
    NeedsYou,
    Stuck,
    Paused,
    Moving,
    Quiet,
    Dormant,
    Unreachable,
}

/// Whether `presence` says its session is paused: by its state while
/// the session is up, and by a word of its own beside the state of one
/// that parked since, which is paused still once woken.
pub(crate) fn paused(presence: &Value) -> bool {
    presence["state"] == json!("paused") || presence["paused"] == json!(true)
}

/// Why a pause of `session`, named `name` and paused already, is
/// refused, with the command that resumes it where its address is one
/// typed after `swarm` that reaches it and nothing else. The command
/// asks the node `swarm` was read of: it names the socket where that
/// isn't the realm's own ([`Swarm::asked_at`]), as a shell reads it
/// back whole.
pub(super) fn paused_already(swarm: &Swarm, session: &Value, name: &str) -> String {
    let reaches = |address: &&str| {
        let found = steers::session_by_address(swarm, address);
        crate::forage::is_address(address)
            && names::one_word(address)
            && found.is_some_and(|found| found["id"] == session["id"])
    };
    let at = (swarm.asked_at.as_deref()).map_or_else(String::new, |socket| {
        format!(" --socket {}", quoted(&socket.to_string_lossy()))
    });
    match session["address"].as_str().filter(reaches) {
        Some(address) => format!(
            "{name} is paused already: `mycelium --realm {}{at} swarm resume {address}` resumes \
             it",
            swarm.realm
        ),
        None => format!("{name} is paused already"),
    }
}

impl Standing {
    /// Each a team's table heads a column for, in its order. A paused
    /// session is counted and said, and has no column yet.
    pub(super) const EACH: [Self; 4] = [Self::NeedsYou, Self::Stuck, Self::Moving, Self::Quiet];

    /// Each a network's table heads a column for, in its order.
    pub(crate) const CELLS: [Self; 5] = [
        Self::NeedsYou,
        Self::Stuck,
        Self::Moving,
        Self::Quiet,
        Self::Dormant,
    ];

    /// Each a session is counted as, by a team or a network, worst
    /// first: those the headers say, with paused and out of reach,
    /// which no header has a column for.
    pub(crate) const COUNTED: [Self; 7] = [
        Self::NeedsYou,
        Self::Stuck,
        Self::Paused,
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
            Self::Paused => "paused",
            Self::Moving => "moving",
            Self::Quiet => "quiet",
            Self::Dormant => "dormant",
            Self::Unreachable => "unreachable",
        }
    }

    /// Its column's header, in capitals as a table's head is, which is
    /// its column's width too.
    pub(super) const fn header(self) -> &'static str {
        match self {
            Self::NeedsYou => "NEED YOU",
            Self::Stuck => "STUCK",
            Self::Paused => "PAUSED",
            Self::Moving => "MOVING",
            Self::Quiet => "QUIET",
            Self::Dormant => "DORMANT",
            Self::Unreachable => "OUT OF REACH",
        }
    }

    /// The word a session's line says it with.
    pub(crate) const fn said(self) -> &'static str {
        match self {
            Self::NeedsYou => "needs you",
            Self::Stuck => "stuck",
            Self::Paused => "paused",
            Self::Moving => "moving",
            Self::Quiet => "quiet",
            Self::Dormant => "dormant",
            Self::Unreachable => "out of reach",
        }
    }

    pub(super) fn from_counted(word: &str) -> Option<Self> {
        (Self::COUNTED.into_iter()).find(|each| each.counted() == word)
    }

    /// Whether a session record parked, its process ended yet or not.
    /// Once the process of a session the node says runs `here` has
    /// ended, it's parked only as the node judges it, with something
    /// left to wake it; once nothing is, it has ended, whatever its
    /// presence still says. Of any other, its presence's word is all the
    /// node has, as it is of a record from a node that says no `here`.
    pub(crate) fn parked(session: &Value) -> bool {
        let parked = json!("parked");
        let judged = session["here"] == json!(true) && session["standing"] != json!("running");
        session["standing"] == parked || !judged && session["presence"]["state"] == parked
    }

    /// How a session record stands as a cell: where it parked
    /// ([`Self::parked`]), paused if it parked so and else dormant; else
    /// as [`Self::of`] says of one that runs, and none for one that has
    /// ended otherwise. Whether its machine is out of reach is read
    /// before this, of its record's state
    /// ([`crate::networks::OutOfReach`]).
    pub(crate) fn of_cell(session: &Value) -> Option<Self> {
        if Self::parked(session) {
            let paused = paused(&session["presence"]);
            return Some(if paused { Self::Paused } else { Self::Dormant });
        }
        Self::of(session)
    }

    /// How a session record stands among its team's sessions and to the
    /// swarm's acts: as [`Self::of`] says of one that runs, and paused of
    /// one that parked while paused, which a resume reaches as it wakes
    /// it. None for any other that parked, or ended, or is out of reach,
    /// where no wake reaches it.
    pub(crate) fn of_member(session: &Value) -> Option<Self> {
        let parked = || session["state"] == json!("ended");
        let paused = || Self::of_cell(session) == Some(Self::Paused);
        Self::of(session).or_else(|| (parked() && paused()).then_some(Self::Paused))
    }

    /// What a session standing so is doing, or asks, where it says. A
    /// paused one says what it was at.
    pub(crate) fn doing(self, session: &Value) -> Option<&str> {
        match self {
            Self::NeedsYou => session["wants"]["said"].as_str(),
            Self::Paused | Self::Moving | Self::Quiet => session["step"].as_str(),
            Self::Stuck | Self::Dormant | Self::Unreachable => None,
        }
    }

    /// How a session record that runs stands, or none for one that has
    /// ended. What it asks its person is said before its pause, but
    /// for a rehearsal's want, which no list of the person's counts
    /// ([`crate::record::shown_want`]).
    pub(crate) fn of(session: &Value) -> Option<Self> {
        let state = session["state"].as_str()?;
        if !matches!(state, "busy" | "idle") {
            return None;
        }
        if !crate::record::shown_want(session).is_null() {
            Some(Self::NeedsYou)
        } else if paused(&session["presence"]) {
            Some(Self::Paused)
        } else if state == "busy" {
            Some(Self::Moving)
        } else {
            Some(Self::Quiet)
        }
    }

    /// The colour a terminal says it in: needing you in yellow, stuck in
    /// red, quiet faint, so what to look at stands out before it's read.
    /// Paused takes none, as its person's own doing.
    pub(crate) const fn colour(self) -> &'static str {
        match self {
            Self::NeedsYou => YELLOW,
            Self::Stuck => RED,
            Self::Paused | Self::Moving => "",
            Self::Quiet | Self::Dormant | Self::Unreachable => FAINT,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::swarm::steers::{Act, aim};
    use crate::swarm::tests::{look, swarm, team_of};
    use crate::swarm::{Swarm, overview, team};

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

    /// The harbour's swarm, its busy session paused as a presence's
    /// state says it.
    fn with_busy_paused() -> Swarm {
        let mut swarm = swarm();
        swarm.sessions[2]["presence"] = json!({"state": "paused"});
        swarm
    }

    /// The line of the team view of Harbour in `swarm` that names
    /// `title`, or the whole view where none does.
    fn line_of(swarm: &Swarm, title: &str) -> Result<String, String> {
        let shown = team(swarm, "harb", &look())?;
        let line = shown.lines().find(|line| line.contains(title));
        line.map(str::to_owned).ok_or(shown)
    }

    // Woken, one that parked while paused is paused still. A resume of
    // its team that passed it by would leave it so with nothing said.
    #[test]
    fn a_teams_resume_reaches_a_session_that_parked_paused() {
        let swarm = with_a_park("NAPS", "Napping one", true);
        assert_eq!(
            reached(&swarm, Act::Resume, "harbour"),
            Ok(["PAUSE", "NAPS"].map(str::to_owned).to_vec()),
            "the paused one that runs, then the one that parked paused"
        );
    }

    #[test]
    fn a_resume_and_words_by_its_address_reach_a_session_that_parked_paused() {
        let swarm = with_a_park("NAPS", "Napping one", true);
        let words = Act::Say {
            words: "Hi".to_owned(),
            now: false,
        };
        for (act, asked) in [(Act::Resume, "NAPS"), (words, "naps")] {
            assert_eq!(
                reached(&swarm, act, asked),
                Ok(vec!["NAPS".to_owned()]),
                "one that parked paused is found by its address, typed as {asked}"
            );
        }
    }

    // A pause that changes nothing is refused, and a person who meant
    // the other is handed it, whole, to copy.
    #[test]
    fn a_pause_of_one_paused_already_says_how_to_resume_it() {
        assert_eq!(
            reached(&with_busy_paused(), Act::Pause, "BUSY"),
            Err("Busy one is paused already: \
                 `mycelium --realm work swarm resume BUSY` resumes it"
                .to_owned()),
            "of one that runs"
        );
        assert_eq!(
            reached(
                &with_a_park("NAPS", "Napping one", true),
                Act::Pause,
                "NAPS"
            ),
            Err("Napping one is paused already: \
                 `mycelium --realm work swarm resume NAPS` resumes it"
                .to_owned()),
            "and of one that parked paused"
        );
    }

    #[test]
    fn a_team_lists_a_session_that_parked_paused_as_paused() {
        let line = line_of(&with_a_park("NAPS", "Napping one", true), "Napping one");
        assert_eq!(
            line.as_ref().map(|line| line.starts_with("paused")),
            Ok(true),
            "it is listed among its team's sessions, and said paused: {line:?}"
        );
    }

    #[test]
    fn a_session_paused_by_its_presences_state_is_listed_paused_with_what_it_was_at() {
        let line = line_of(&with_busy_paused(), "Busy one");
        assert_eq!(
            line.as_ref().map(|line| (
                line.starts_with("paused"),
                line.ends_with("running the tests")
            )),
            Ok((true, true)),
            "it is said paused, and what it was at is said still: {line:?}"
        );
    }

    // Colour says what to look at before it is read. A pause is its
    // person's own doing, so the count of the paused takes none.
    #[test]
    fn colour_marks_what_needs_you_and_what_is_stuck_and_not_what_is_paused() {
        let mut swarm = swarm();
        swarm.teams[0]["counts"]["stuck"] = json!(1);
        let look = crate::swarm::Look {
            colour: true,
            ..look()
        };
        let shown = overview(&swarm, &look);
        assert!(
            shown.contains("\x1b[33m1 needs you\x1b[0m"),
            "how many need you in yellow: {shown:?}"
        );
        assert!(
            shown.contains("\x1b[31m    1\x1b[0m"),
            "a count of the stuck in red: {shown:?}"
        );
        assert!(
            shown.contains("\x1b[0m · 1 paused\x1b[0m\n"),
            "the paused said after them, in the head's own weight alone: {shown:?}"
        );
    }

    /// The titles of the teams an overview of `teams` lists, in its
    /// order.
    fn listed(teams: &[(&str, &str, serde_json::Value)]) -> Vec<String> {
        let swarm = Swarm {
            realm: "work".to_owned(),
            teams: (teams.iter())
                .map(|(address, title, fields)| team_of(address, title, None, fields))
                .collect(),
            ..Swarm::default()
        };
        let shown = overview(&swarm, &look());
        (shown.lines())
            .filter_map(|line| line.split_whitespace().next())
            .filter(|first| teams.iter().any(|(_, title, _)| *title == *first))
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn the_overview_lists_a_team_whose_worst_is_paused_ahead_of_one_moving() {
        let moving = json!({"worst": "moving", "counts": {"moving": 5}});
        let paused = json!({"worst": "paused", "counts": {"paused": 1}});
        assert_eq!(
            listed(&[("ANCHOR", "Anchor", moving), ("BUOY01", "Buoy", paused)]),
            ["Buoy", "Anchor"],
            "a paused session waits on its person, so its team is read first"
        );
    }

    #[test]
    fn the_overview_counts_a_teams_paused_sessions_in_its_size() {
        let one = json!({"worst": "paused", "counts": {"paused": 1}});
        let two = json!({"worst": "paused", "counts": {"paused": 2}});
        assert_eq!(
            listed(&[("ANCHOR", "Anchor", one), ("BUOY01", "Buoy", two)]),
            ["Buoy", "Anchor"],
            "of two that stand alike the larger is first, its paused counted"
        );
    }
}
