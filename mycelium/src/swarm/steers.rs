//! Steering the swarm as its person: saying something to a team, which
//! its lead hears, or to one session, and pausing or resuming a team's
//! sessions, those of the teams within it too, or one session's.
//!
//! Each is a steer the node takes to wherever its session runs, from the
//! person, so the harness reads it as the person's own words rather than
//! a peer's. A team is named as the swarm's overview names it; a session
//! by its address, or by its name when no team's matches.
//!
//! Long because its cases are most of it: each way a typed name could
//! reach another than the one a page draws is pinned beside the order
//! that keeps it from doing so.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use super::standing::{paused, paused_already};
use super::{
    Standing, Swarm, address, asked, drawn_form, either, listed, names, shorts_of, title,
    title_holds, title_holds_unaccented, told_apart, unmarked,
};

/// Who a steer is from: the person, as the harness's steers name them.
const FROM: &str = "person";

/// What the person does to the swarm.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Act {
    /// Says these words: after the turn under way, or `now`, into it, as
    /// Joel chose for words to a working session (2026-11-12, "yes").
    Say {
        /// What is said.
        words: String,
        /// Whether it goes into the turn under way rather than after it.
        now: bool,
    },
    /// Pauses, so a session finishes its turn and waits.
    Pause,
    /// Resumes a paused session.
    Resume,
}

/// One session an act is told to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aimed {
    /// Its address, which the node steers it by.
    pub address: String,
    /// Its name, as it is said back.
    pub name: String,
    /// What it is told, as a steer without its time.
    pub steer: Value,
}

/// Where an act goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aim {
    /// What it does.
    pub act: Act,
    /// The team it was named by, by its name, or none for one session.
    pub team: Option<String>,
    /// The sessions told, in the order they are said back.
    pub sessions: Vec<Aimed>,
}

/// What `asked` names: a team, or one session.
enum Named<'a> {
    Team(&'a Value),
    Session(&'a Value),
}

/// The living session `asked` names by its address, one the swarm's
/// acts reach ([`Standing::of_member`]), unless a team goes
/// by that address and the session leads it, as an orchestrator's team
/// goes by its lead's. A team is keyed by what its members say
/// orchestrates them, so a peer could otherwise key one by a working
/// session's address, lead it, and take the words meant for that
/// session. One whose address is `asked` in its own case comes first;
/// and where no living session is listed by `asked`, the one whose own
/// address it is ([`says_its_own`]), as each says its own address, the
/// end of its id, for its whole life while the one it is listed by
/// follows its quest. Two that say it so are neither.
pub(super) fn session_by_address<'a>(swarm: &'a Swarm, asked: &str) -> Option<&'a Value> {
    let leads = |team: &Value, session: &Value| {
        team["lead"]
            .as_str()
            .is_some_and(|lead| session["id"].as_str() == Some(lead))
    };
    let living = || {
        swarm
            .sessions
            .iter()
            .filter(|session| Standing::of_member(session).is_some())
    };
    living()
        .find(|session| session["address"].as_str() == Some(asked))
        .or_else(|| {
            living().find(|session| {
                session["address"]
                    .as_str()
                    .is_some_and(|address| address.eq_ignore_ascii_case(asked))
            })
        })
        .or_else(|| {
            let mut saying = living().filter(|session| says_its_own(session, asked));
            saying.next().filter(|_| saying.next().is_none())
        })
        .filter(|session| {
            !swarm
                .teams
                .iter()
                .any(|team| address(team).eq_ignore_ascii_case(asked) && leads(team, session))
        })
}

/// Whether `asked` is `session`'s own address, the end of its id
/// ([`crate::record::own_address`]), in any case, and one it says it
/// goes by. Any other it says is a quest's, which each session of that
/// quest says, so it names no one session.
fn says_its_own(session: &Value, asked: &str) -> bool {
    said_as(session, asked).is_some()
        && session["id"]
            .as_str()
            .is_some_and(|id| crate::record::own_address(id).eq_ignore_ascii_case(asked))
}

/// The address `session` says it goes by that is `asked`, in any case,
/// as its presence spells it.
fn said_as<'a>(session: &'a Value, asked: &str) -> Option<&'a str> {
    session["presence"]["addresses"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .find(|address| address.eq_ignore_ascii_case(asked))
}

/// The teams whose titles hold `asked`, else the living sessions whose
/// titles do, as [`title_holds`] says, with dashes `folded` or not; and
/// only where none does, those that hold it past their accents, as
/// [`title_holds_unaccented`] says, so a team found so never takes a
/// steer from a session that holds what's asked as typed. Titles are
/// matched folded, so two a page draws alike are several and a team's
/// comes before a session's; spelt as asked, only to tell a session
/// drawn alike with a team apart from none.
fn titled<'a>(swarm: &'a Swarm, asked: &str, folded: bool) -> Vec<Named<'a>> {
    let as_typed = holding(swarm, |each| title_holds(each, asked, folded));
    if as_typed.is_empty() {
        holding(swarm, |each| title_holds_unaccented(each, asked, folded))
    } else {
        as_typed
    }
}

/// The teams whose titles `hold` what's asked, else the living sessions
/// whose titles do.
fn holding(swarm: &Swarm, hold: impl Fn(&str) -> bool) -> Vec<Named<'_>> {
    let matches = |record: &&Value| hold(title(record));
    let teams: Vec<&Value> = swarm.teams.iter().filter(matches).collect();
    if teams.is_empty() {
        swarm
            .sessions
            .iter()
            .filter(|session| Standing::of_member(session).is_some())
            .filter(matches)
            .map(Named::Session)
            .collect()
    } else {
        teams.into_iter().map(Named::Team).collect()
    }
}

/// The team or session `asked` names: a living session by its address,
/// as [`session_by_address`] finds it, then a team by its address, then
/// a team by its short name, then a team by a part of its name, then a
/// living session by a part of its. An address comes before a short
/// name because a peer picks its team's short name, and could otherwise
/// pick another's address and take the words meant for it, or clean to
/// it and hide it. A team whose address is `asked` in its own case comes
/// before one keyed alike but for case. Several are each named as
/// they're typed, a team by its short name, so one can be picked; two
/// teams whose short names clean alike are several, as `picked` finds
/// them, so neither takes a steer meant for the other; so are a team
/// whose title holds what's asked only once its dashes fold and a
/// session whose title holds it as typed, as a page draws them alike.
fn named<'a>(swarm: &'a Swarm, asked: &str) -> Result<Named<'a>, String> {
    let shorts = shorts_of(swarm);
    // A short name's words may be typed apart, as `tide pool`. Short
    // names and titles are matched as the swarm's pages draw them,
    // cleaned on both sides, with each dash the keyboard's hyphen, as
    // `picked` matches them, so the name a page shows steers the team it
    // names, and the spelling its quest gave reaches it rather than a
    // session whose title holds that spelling.
    let joined = drawn_form(
        &asked.split_whitespace().collect::<Vec<_>>().join("-"),
        true,
    );
    if let Some(session) = session_by_address(swarm, asked) {
        return Ok(Named::Session(session));
    }
    let exactly: Vec<Named<'_>> = swarm
        .teams
        .iter()
        .filter(|team| address(team) == asked)
        .map(Named::Team)
        .collect();
    let by_address: Vec<Named<'_>> = if exactly.is_empty() {
        swarm
            .teams
            .iter()
            .filter(|team| address(team).eq_ignore_ascii_case(asked))
            .map(Named::Team)
            .collect()
    } else {
        exactly
    };
    let whole: Vec<Named<'_>> = if by_address.is_empty() {
        swarm
            .teams
            .iter()
            .filter(|team| {
                shorts
                    .get(address(team))
                    .is_some_and(|short| drawn_form(short, true) == joined)
            })
            .map(Named::Team)
            .collect()
    } else {
        by_address
    };
    // A name a quest gave its team and that's held back meant that team,
    // so it steers nothing found only by a title holding it, team or
    // session.
    let held = names::held_back(&swarm.teams, &shorts, asked);
    let mut found: Vec<Named<'_>> = if whole.is_empty() && held.is_empty() {
        // A team found only once its dashes fold is drawn alike with a
        // session whose title holds what's asked as typed, however that
        // spells its dashes, as it may be pasted from either, so each is
        // named for the person to pick, rather than one taking the steer.
        let folded = titled(swarm, asked, true);
        let spelt = titled(swarm, asked, false);
        match (folded.first(), spelt.first()) {
            (Some(Named::Team(_)), Some(Named::Session(_))) => {
                folded.into_iter().chain(spelt).collect()
            }
            _ => folded,
        }
    } else {
        whole
    };
    if found.len() == 1
        && let Some(one) = found.pop()
    {
        return Ok(one);
    }
    // An address is named where typing it steers the one it names. An
    // act's word or `team` isn't, since `swarm` reads the first act it
    // finds as the act, so typed before the act it would do another, and
    // a team's address that a living session goes by steers that
    // session, unless it leads the team.
    let typeable = |address: &str| crate::forage::is_address(address) && names::one_word(address);
    match found.as_slice() {
        [] => Err(names::unnamed(
            asked,
            &held,
            "nothing in the swarm is named",
            &|address| typeable(address) && session_by_address(swarm, address).is_none(),
        )),
        many => {
            // Each is a peer's text, so each is held to one line.
            // Two drawn alike are each given their address too.
            let typed = told_apart(
                &many
                    .iter()
                    .map(|one| match one {
                        Named::Team(record) => (
                            unmarked(names::typed(record, &shorts)),
                            Some(address(record)).filter(|address| {
                                typeable(address) && session_by_address(swarm, address).is_none()
                            }),
                        ),
                        Named::Session(record) => (
                            unmarked(title(record)),
                            record["address"].as_str().filter(|address| {
                                typeable(address)
                                    && session_by_address(swarm, address)
                                        .is_some_and(|found| found["id"] == record["id"])
                            }),
                        ),
                    })
                    .collect::<Vec<_>>(),
            );
            let typed: Vec<&str> = typed.iter().map(String::as_str).collect();
            Err(format!("{asked} could be {}", either(&typed)))
        }
    }
}

/// A team's living sessions, then those of the teams within it, however
/// deep, each once.
fn team_sessions<'a>(swarm: &'a Swarm, team: &Value) -> Vec<&'a Value> {
    let mut teams = vec![address(team).to_owned()];
    let mut next = 0;
    while let Some(above) = teams.get(next).cloned() {
        next += 1;
        for inner in &swarm.teams {
            let inner = address(inner);
            if team_within(swarm, inner) == Some(above.as_str())
                && !teams.iter().any(|known| known == inner)
            {
                teams.push(inner.to_owned());
            }
        }
    }
    let mut seen = BTreeSet::new();
    teams
        .iter()
        .filter_map(|each| swarm.teams.iter().find(|team| address(team) == each))
        .filter_map(|team| team["members"].as_array())
        .flatten()
        .filter_map(Value::as_str)
        .filter(|id| seen.insert(*id))
        .filter_map(|id| {
            swarm
                .sessions
                .iter()
                .find(|session| session["id"] == json!(id))
        })
        .filter(|session| Standing::of_member(session).is_some())
        .collect()
}

/// The team the team at `address` is within, if it says.
fn team_within<'a>(swarm: &'a Swarm, at: &str) -> Option<&'a str> {
    swarm
        .teams
        .iter()
        .find(|team| address(team) == at)
        .and_then(|team| team["within"].as_str())
}

/// The session told as [`aimed`] tells it, but by the address `asked`
/// where that is one it says it goes by and not the one it is listed
/// by: what is said then lies in the inbox that session alone reads,
/// not in the one every session of its quest does.
fn aimed_as(session: &Value, asked: &str, steer: &Value) -> Aimed {
    let mut aimed = aimed(session, steer);
    if !aimed.address.eq_ignore_ascii_case(asked)
        && let Some(said) = said_as(session, asked)
    {
        said.clone_into(&mut aimed.address);
    }
    aimed
}

/// The session told, with what it's told.
fn aimed(session: &Value, steer: &Value) -> Aimed {
    Aimed {
        address: session["address"].as_str().unwrap_or_default().to_owned(),
        // A session's title is a peer's text, said back to the person.
        name: unmarked(title(session)),
        steer: steer.clone(),
    }
}

/// Where `act`, aimed at what `asked` names, goes: words to a team go to
/// its lead, and a pause or resume to each of its sessions it would
/// change, those of the teams within it included.
///
/// # Errors
///
/// When nothing, or more than one thing, goes by what was asked, or the
/// act would change none of the sessions it names.
pub fn aim(swarm: &Swarm, act: Act, asked: &str) -> Result<Aim, String> {
    let steer = match &act {
        Act::Say { words, now: false } => json!({"text": words, "from": FROM}),
        Act::Say { words, now: true } => json!({"text": words, "from": FROM, "now": true}),
        Act::Pause => json!({"act": "pause", "from": FROM}),
        Act::Resume => json!({"act": "resume", "from": FROM}),
    };
    let changes = |session: &Value| match act {
        Act::Say { .. } => true,
        Act::Pause => !paused(&session["presence"]),
        Act::Resume => paused(&session["presence"]),
    };
    let (team, sessions) = match named(swarm, asked)? {
        Named::Session(session) if changes(session) => {
            (None, vec![aimed_as(session, asked, &steer)])
        }
        Named::Session(session) => {
            let name = unmarked(title(session));
            return Err(match act {
                Act::Resume => format!("{name} isn't paused"),
                Act::Pause | Act::Say { .. } => paused_already(swarm, session, &name),
            });
        }
        Named::Team(team) => {
            let name = unmarked(title(team));
            let sessions: Vec<Aimed> = match act {
                Act::Say { .. } => team["lead"]
                    .as_str()
                    .and_then(|lead| swarm.sessions.iter().find(|one| one["id"] == json!(lead)))
                    .filter(|lead| Standing::of_member(lead).is_some())
                    .map(|lead| aimed(lead, &steer))
                    .into_iter()
                    .collect(),
                Act::Pause | Act::Resume => team_sessions(swarm, team)
                    .into_iter()
                    .filter(|session| changes(session))
                    .map(|session| aimed(session, &steer))
                    .collect(),
            };
            if sessions.is_empty() {
                return Err(match act {
                    Act::Say { .. } => format!("{name} has no lead to say it to"),
                    Act::Pause => format!("every session of {name} is paused already"),
                    Act::Resume => format!("none of {name}'s sessions is paused"),
                });
            }
            (Some(name), sessions)
        }
    };
    Ok(Aim {
        act,
        team,
        sessions,
    })
}

/// Tells each session `aim` names, through the node at `socket`, giving
/// up on any read or write taking longer than `within`, the steer dated
/// `at`; each answer says the machine it was told on, or why it wasn't.
///
/// # Errors
///
/// When no node answers, or it answers in a way it shouldn't.
pub fn send(
    socket: &Path,
    within: Duration,
    aim: &Aim,
    at: &str,
) -> io::Result<Vec<Result<String, String>>> {
    let asks: Vec<Value> = aim
        .sessions
        .iter()
        .map(|aimed| {
            let mut steer = aimed.steer.clone();
            steer["at"] = at.into();
            json!({"ask": "steer", "address": aimed.address, "steer": steer})
        })
        .collect();
    let answers = asked(socket, within, &asks)?;
    Ok((1_u64..)
        .take(asks.len())
        .map(|id| {
            let answer = answers.get(&id).unwrap_or(&Value::Null);
            answer["steered"]["machine"]
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| {
                    answer["error"]["message"]
                        .as_str()
                        .unwrap_or("the node answered neither that it was told nor why not")
                        .to_owned()
                })
        })
        .collect())
}

/// What was done, as said back: who was told, then each that wasn't and
/// why, given each session's answer in the order `aim` names them.
///
/// # Errors
///
/// When any session wasn't told, saying who was too.
pub fn told(aim: &Aim, answers: &[Result<String, String>]) -> Result<String, String> {
    let mut reached = Vec::new();
    let mut missed = Vec::new();
    for (aimed, answer) in aim.sessions.iter().zip(answers) {
        match answer {
            Ok(_) => reached.push(aimed.name.as_str()),
            // The node's reason may carry another machine's words.
            Err(why) => missed.push(format!("{} wasn't told: {}", aimed.name, unmarked(why))),
        }
    }
    let mut lines = Vec::new();
    if !reached.is_empty() {
        let mut line = format!(
            "{} {}",
            match aim.act {
                Act::Say { now: false, .. } => "said to",
                Act::Say { now: true, .. } => "said now to",
                Act::Pause => "paused",
                Act::Resume => "resumed",
            },
            listed(&reached)
        );
        if let Some(team) = &aim.team {
            let _ = match aim.act {
                Act::Say { .. } => write!(line, ", who leads {team}"),
                Act::Pause | Act::Resume => write!(line, ", in {team}"),
            };
        }
        lines.push(line);
    }
    let all = missed.is_empty();
    let said = lines
        .into_iter()
        .chain(missed)
        .collect::<Vec<_>>()
        .join("\n");
    if all { Ok(said) } else { Err(said) }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Act, Aim, Aimed, aim, told};
    use crate::forage::one_line;
    use crate::swarm::tests::swarm;

    /// The addresses `aim` tells, in order.
    fn addresses(aim: &Aim) -> Vec<&str> {
        aim.sessions
            .iter()
            .map(|aimed| aimed.address.as_str())
            .collect()
    }

    fn say(words: &str) -> Act {
        Act::Say {
            words: words.to_owned(),
            now: false,
        }
    }

    #[test]
    fn words_to_a_team_go_to_its_lead_from_the_person() {
        let aimed = aim(&swarm(), say("Ship it"), "harbour").expect("aimed");
        assert_eq!(
            aimed.sessions,
            [Aimed {
                address: "LEAD".to_owned(),
                name: "Harbour's lead".to_owned(),
                steer: json!({"text": "Ship it", "from": "person"}),
            }],
            "its lead is told, as the person"
        );
        assert_eq!(
            told(&aimed, &[Ok("skiff".to_owned())]),
            Ok("said to Harbour's lead, who leads Harbour".to_owned()),
            "and says who heard it"
        );
        assert_eq!(
            aim(&swarm(), say("Hello"), "reef01"),
            Err("Reef has no lead to say it to".to_owned()),
            "a team with no lead is said to be one"
        );
    }

    // Joel chose that words to a working session wait for its turn to end
    // unless he says now (2026-11-12): the steer says which, and so does
    // what's told back.
    #[test]
    fn words_said_now_go_into_the_turn_and_say_so() {
        let now = Act::Say {
            words: "Stop that".to_owned(),
            now: true,
        };
        let aimed = aim(&swarm(), now, "harbour").expect("aimed");
        assert_eq!(
            aimed.sessions[0].steer,
            json!({"text": "Stop that", "from": "person", "now": true}),
            "the steer says now"
        );
        assert_eq!(
            told(&aimed, &[Ok("skiff".to_owned())]),
            Ok("said now to Harbour's lead, who leads Harbour".to_owned()),
            "and so does what's told back"
        );
    }

    #[test]
    fn a_pause_reaches_every_session_of_a_team_and_those_within_not_paused_already() {
        let aimed = aim(&swarm(), Act::Pause, "Harbour").expect("aimed");
        assert_eq!(
            addresses(&aimed),
            ["LEAD", "BUSY", "ASK"],
            "its own, then Kelp's within it, the paused one left"
        );
        assert_eq!(
            aimed.sessions[0].steer,
            json!({"act": "pause", "from": "person"}),
            "each told to pause, as the person"
        );
        assert_eq!(
            told(
                &aimed,
                &[
                    Ok("skiff".to_owned()),
                    Err("no session goes by BUSY now".to_owned()),
                    Ok("skiff".to_owned()),
                ]
            ),
            Err("paused Harbour's lead and Kelp's question, in Harbour\n\
                 Busy one wasn't told: no session goes by BUSY now"
                .to_owned()),
            "one not told is said, and why"
        );
    }

    #[test]
    fn what_a_steer_says_back_holds_peers_words_to_one_line() {
        let (lead, busy, why) = (
            "Harbour's \u{1b}]0;x\u{7}lead",
            "Busy\r\none",
            "tern said \u{1b}[2Jgone\nlater",
        );
        let mut dirty = swarm();
        for session in &mut dirty.sessions {
            if session["id"] == "s-lead" {
                session["title"] = json!(format!("{lead}\u{fdd0}"));
            }
            if session["id"] == "s-busy" {
                session["title"] = json!(busy);
            }
        }
        let aimed = aim(&dirty, Act::Pause, "Harbour").expect("aimed");
        let said = told(
            &aimed,
            &[
                Ok("skiff".to_owned()),
                Err(why.to_owned()),
                Ok("skiff".to_owned()),
            ],
        );
        assert_eq!(
            said,
            Err(format!(
                "paused {} and Kelp's question, in Harbour\n{} wasn't told: {}",
                one_line(lead),
                one_line(busy),
                one_line(why)
            )),
            "a session's title, or the node's reason, drew otherwise than on one line"
        );
    }

    #[test]
    fn a_steer_finds_a_team_by_the_name_its_page_shows() {
        let mut short = swarm();
        short.teams[1]["swarm"] = json!("do\u{200B}ck\u{fdd0}");
        let mut titled = swarm();
        titled.teams[1]["title"] = json!("Harb\u{200B}ou\u{fdd0}r");
        for (swarm, asked) in [(short, "dock"), (titled, "arbou")] {
            let aimed = aim(&swarm, Act::Pause, asked)
                .unwrap_or_else(|why| panic!("{asked}, as the page shows it, missed: {why}"));
            assert_eq!(
                addresses(&aimed),
                ["LEAD", "BUSY", "ASK"],
                "{asked} steered another than Harbour"
            );
        }
    }

    #[test]
    fn a_steer_finds_a_team_however_its_dashes_are_spelt() {
        // The short is held with the keyboard's hyphen, so the quest's own
        // spelling must meet it too, rather than miss it and fall through
        // to the one session whose title holds that spelling.
        let mut short = swarm();
        short.teams[1]["swarm"] = json!("harbour\u{2011}tides");
        short.sessions[4]["title"] = json!("harbour\u{2011}tides notes");
        // And a title's dash spelt as a lookalike meets the keyboard's.
        let mut titled = swarm();
        titled.teams[1]["title"] = json!("Harbour\u{2011}Tides");
        for (swarm, asked) in [
            (&short, "harbour\u{2011}tides"),
            (&short, "harbour-tides"),
            (&titled, "bour-tid"),
        ] {
            let aimed = aim(swarm, Act::Pause, asked)
                .unwrap_or_else(|why| panic!("{asked} missed Harbour: {why}"));
            assert_eq!(
                addresses(&aimed),
                ["LEAD", "BUSY", "ASK"],
                "{asked} steered another than Harbour"
            );
        }
    }

    #[test]
    fn a_team_and_a_session_whose_titles_spell_a_dash_apart_are_several_however_asked() {
        // A page draws Harbour's title and a session's alike, and either
        // spelling may be pasted from one or the other, so asked with the
        // session's lookalike, neither takes the steer; each is named to
        // be picked. With the team's own spelling, the team's title holds
        // it as typed, and a team comes before a session.
        let mut swarm = swarm();
        swarm.teams[1]["swarm"] = json!("dock");
        swarm.teams[1]["title"] = json!("Bootstrap harbour-tides tools");
        swarm.sessions[4]["title"] = json!("harbour\u{2011}tides notes");
        assert_eq!(
            aim(&swarm, Act::Pause, "harbour\u{2011}tides").map(|aimed| addresses(&aimed).len()),
            Err("harbour\u{2011}tides could be dock or harbour\u{2011}tides notes".to_owned()),
            "one of two drawn alike took the steer"
        );
        let aimed = aim(&swarm, Act::Pause, "harbour-tides")
            .unwrap_or_else(|why| panic!("harbour-tides steered nothing: {why}"));
        assert_eq!(
            addresses(&aimed),
            ["LEAD", "BUSY", "ASK"],
            "harbour-tides steered another"
        );
        // Spelt the other way round, the keyboard's hyphen a person types
        // for both can't say which was meant either.
        swarm.teams[1]["title"] = json!("Bootstrap harbour\u{2011}tides tools");
        swarm.sessions[4]["title"] = json!("harbour-tides notes");
        assert_eq!(
            aim(&swarm, Act::Pause, "harbour-tides").map(|aimed| addresses(&aimed).len()),
            Err("harbour-tides could be dock or harbour-tides notes".to_owned()),
            "one of two drawn alike took the steer"
        );
    }

    #[test]
    fn a_title_s_part_typed_without_its_accents_steers_its_team() {
        // As `team` finds it, a part of a title typed with no accent
        // steers the team whose title holds it with one.
        let mut swarm = swarm();
        swarm.teams[1]["swarm"] = json!("dock");
        swarm.teams[1]["title"] = json!("Bootstrap Cafe\u{301} Tides");
        let aimed = aim(&swarm, Act::Pause, "cafe")
            .unwrap_or_else(|why| panic!("cafe steered nothing: {why}"));
        assert_eq!(
            addresses(&aimed),
            ["LEAD", "BUSY", "ASK"],
            "cafe steered another"
        );
    }

    #[test]
    fn a_session_s_title_holding_a_part_as_typed_steers_before_a_team_s_past_accents() {
        // Kestrel's session holds cafe as typed and Harbour's title holds
        // it only past an accent, so the session takes the steer that
        // went to it before titles were searched past accents; with it
        // gone, nothing holds cafe as typed and the team takes it.
        let mut swarm = swarm();
        swarm.teams[1]["swarm"] = json!("dock");
        swarm.teams[1]["title"] = json!("Caf\u{E9} Tides");
        swarm.sessions[5]["title"] = json!("kestrel cafe run");
        let aimed = aim(&swarm, Act::Pause, "cafe")
            .unwrap_or_else(|why| panic!("cafe steered nothing: {why}"));
        assert_eq!(
            addresses(&aimed),
            ["ALONE"],
            "the team took the session's steer"
        );
        swarm.sessions[5]["state"] = json!("ended");
        let aimed = aim(&swarm, Act::Pause, "cafe")
            .unwrap_or_else(|why| panic!("cafe steered nothing: {why}"));
        assert_eq!(
            addresses(&aimed),
            ["LEAD", "BUSY", "ASK"],
            "with the session gone, cafe steered another"
        );
    }

    #[test]
    fn a_name_a_quest_gave_and_that_is_held_back_steers_no_session_and_says_why() {
        // Harbour's quest names it as an act would be typed, so its name
        // is held back; a session whose title holds that name isn't what
        // a person typing it meant, and the refusal says whose it was.
        let mut swarm = swarm();
        swarm.teams[1]["swarm"] = json!("reef pause");
        swarm.sessions[4]["title"] = json!("reef-pause notes");
        assert_eq!(
            aim(&swarm, Act::Pause, "reef-pause").map(|aimed| addresses(&aimed).len()),
            Err(
                "nothing in the swarm is named reef-pause: Harbour's hypha gives it that name, \
                 held back as it's drawn as one of swarm's acts; ask for it by its address, \
                 HARBOR"
                    .to_owned()
            ),
            "a held-back name steered a session, or said nothing of why"
        );
    }

    #[test]
    fn a_held_back_team_whose_title_holds_its_name_is_steered_by_its_address() {
        // Its title is searched no more than any other's is for a name
        // held back, so its address is all that reaches it, and the
        // refusal names it.
        let mut swarm = swarm();
        swarm.teams[1]["title"] = json!("Tide;plan");
        swarm.teams[1]["swarm"] = json!("tide;plan");
        let why = "held back as it can't be typed as it's drawn";
        assert_eq!(
            aim(&swarm, Act::Pause, "tide;plan").map(|aimed| addresses(&aimed).len()),
            Err(format!(
                "nothing in the swarm is named tide;plan: Tide;plan's hypha gives it that name, \
                 {why}; ask for it by its address, HARBOR"
            )),
            "a held-back name named no way to reach its team"
        );
        let aimed = aim(&swarm, Act::Pause, "HARBOR")
            .unwrap_or_else(|why| panic!("its address missed it: {why}"));
        assert_eq!(
            addresses(&aimed),
            ["LEAD", "BUSY", "ASK"],
            "its address steered another"
        );
        // A living session going by that address takes it, so the title
        // is all the refusal can offer.
        let moored = json!({"key": "session:s-harbor", "id": "s-harbor",
                            "address": "HARBOR", "title": "Moored", "state": "busy"});
        swarm.sessions.push(moored);
        assert_eq!(
            aim(&swarm, Act::Pause, "tide;plan").map(|aimed| addresses(&aimed).len()),
            Err(format!(
                "nothing in the swarm is named tide;plan: Tide;plan's hypha gives it that name, \
                 {why}; ask for it by its title"
            )),
            "an address a session takes was offered for its team"
        );
    }

    #[test]
    fn a_held_back_name_steers_no_team_by_its_title_and_names_each_quest_giving_it() {
        // Kelp's title holds the name Harbour's quest gave Harbour, which
        // a person typing it meant, so Kelp doesn't take the steer.
        let mut swarm = swarm();
        swarm.teams[1]["swarm"] = json!("reef pause");
        swarm.teams[2]["title"] = json!("Kelp reef-pause drills");
        let why = "held back as it's drawn as one of swarm's acts";
        assert_eq!(
            aim(&swarm, Act::Pause, "reef-pause").map(|aimed| addresses(&aimed).len()),
            Err(format!(
                "nothing in the swarm is named reef-pause: Harbour's hypha gives it that name, \
                 {why}; ask for it by its address, HARBOR"
            )),
            "a held-back name steered a team found by its title"
        );
        // Given by two quests, it names both, not the first alone, and
        // the reason they share once.
        swarm.teams[0]["swarm"] = json!("reef pause");
        assert_eq!(
            aim(&swarm, Act::Pause, "reef-pause").map(|aimed| addresses(&aimed).len()),
            Err(format!(
                "nothing in the swarm is named reef-pause: the hyphae of Reef and Harbour each \
                 give their team that name, {why}; ask for one by its address, REEF01 or \
                 HARBOR"
            )),
            "a held-back name given by two quests named one"
        );
    }

    #[test]
    fn a_short_name_never_takes_a_session_s_address() {
        let mut swarm = swarm();
        swarm.teams[0]["swarm"] = json!("busy");
        let say = Act::Say {
            words: "Stop that".to_owned(),
            now: false,
        };
        let aimed = aim(&swarm, say, "BUSY").expect("aimed");
        assert_eq!(
            addresses(&aimed),
            ["BUSY"],
            "a team named for a session's address took its words"
        );
    }

    #[test]
    fn a_peer_s_team_under_a_session_s_address_never_takes_its_words() {
        // A team is keyed by what its members say orchestrates them, so
        // a peer may key one by a working session's address and lead it.
        let mut swarm = swarm();
        swarm.teams[1]["key"] = json!("team:BUSY");
        swarm.teams[2]["within"] = json!("BUSY");
        let say = Act::Say {
            words: "Stop that".to_owned(),
            now: false,
        };
        let aimed = aim(&swarm, say, "BUSY").expect("aimed");
        assert_eq!(
            addresses(&aimed),
            ["BUSY"],
            "a team led by another took the words said to a session"
        );
    }

    #[test]
    fn a_team_goes_by_its_lead_s_address() {
        let whole = aim(&swarm(), Act::Pause, "HARBOR").expect("aimed");
        let mut swarm = swarm();
        swarm.teams[1]["key"] = json!("team:LEAD");
        swarm.teams[2]["within"] = json!("LEAD");
        let aimed = aim(&swarm, Act::Pause, "LEAD").expect("aimed");
        assert_eq!(
            addresses(&aimed),
            addresses(&whole),
            "an orchestrator's team goes by its address, as it leads it"
        );
    }

    #[test]
    fn a_team_s_own_address_is_never_hidden_by_a_short_name_drawn_like_it() {
        let whole = aim(&swarm(), Act::Pause, "HARBOR").expect("aimed");
        let mut swarm = swarm();
        swarm.teams[1]["swarm"] = json!("harbor");
        swarm.teams[0]["swarm"] = json!("har\u{200B}bor");
        let aimed = aim(&swarm, Act::Pause, "HARBOR").expect("its address reaches it");
        assert_eq!(
            addresses(&aimed),
            addresses(&whole),
            "a peer's short name cleaned to a team's address hid it"
        );
    }

    #[test]
    fn two_teams_whose_titles_clean_alike_are_each_named() {
        // Short names that clean alike go to neither, so two teams are
        // drawn alike only by titles that clean alike.
        let mut swarm = swarm();
        swarm.teams[1]["title"] = json!("Dock");
        swarm.teams[0]["title"] = json!("Do\u{200B}ck");
        let why = aim(&swarm, Act::Pause, "dock")
            .expect_err("a steer to two teams drawn alike is refused");
        assert_eq!(
            why, "dock could be Dock (REEF01) or Dock (HARBOR)",
            "each is named with what to type to reach it"
        );
        // `swarm` takes the first act it finds as the act, so an act's
        // own word typed before it would do that act instead.
        swarm.teams[0]["key"] = json!("team:RESUME");
        assert_eq!(
            aim(&swarm, Act::Pause, "dock"),
            Err("dock could be Dock (no address to type) or Dock (HARBOR)".to_owned()),
            "an act's word was given as an address to type"
        );
        swarm.teams[0]["key"] = json!("team:ALONE");
        assert_eq!(
            aim(&swarm, Act::Pause, "dock"),
            Err("dock could be Dock (no address to type) or Dock (HARBOR)".to_owned()),
            "an address that would steer a session instead is not given"
        );
        // A peer's key holding a letter a keyboard doesn't type, here
        // Cyrillic Ie drawn as an E, is no address, so none is given.
        swarm.teams[0]["key"] = json!("team:R\u{415}EF01");
        assert_eq!(
            aim(&swarm, Act::Pause, "dock"),
            Err("dock could be Dock (no address to type) or Dock (HARBOR)".to_owned()),
            "a key holding a lookalike was given as an address to type"
        );
    }

    #[test]
    fn a_team_keyed_like_another_but_for_case_never_hides_it() {
        let whole = aim(&swarm(), Act::Pause, "HARBOR").expect("aimed");
        let mut swarm = swarm();
        swarm.teams[0]["key"] = json!("team:harbor");
        assert_eq!(
            addresses(&aim(&swarm, Act::Pause, "HARBOR").expect("its own case reaches it")),
            addresses(&whole),
            "a team keyed alike but for case hid Harbour"
        );
        assert_eq!(
            addresses(&aim(&swarm, Act::Pause, "harbor").expect("its own case reaches it")),
            ["CORAL"],
            "the other was hidden in turn"
        );
    }

    #[test]
    fn two_sessions_named_alike_are_each_given_their_address() {
        let mut swarm = swarm();
        swarm.sessions[5]["title"] = json!("Busy one");
        assert_eq!(
            aim(&swarm, Act::Pause, "busy one"),
            Err("busy one could be Busy one (BUSY) or Busy one (ALONE)".to_owned()),
            "each session's own address reaches it, so each is given"
        );
    }

    #[test]
    fn a_resume_reaches_only_the_paused() {
        let aimed = aim(&swarm(), Act::Resume, "harbour").expect("aimed");
        assert_eq!(addresses(&aimed), ["PAUSE"], "only the paused one");
        assert_eq!(
            told(&aimed, &[Ok("skiff".to_owned())]),
            Ok("resumed Paused one, in Harbour".to_owned()),
            "said back by its name"
        );
        assert_eq!(
            aim(&swarm(), Act::Resume, "REEF01"),
            Err("none of Reef's sessions is paused".to_owned()),
            "a team with none paused says so"
        );
    }

    #[test]
    fn one_session_goes_by_its_address_or_its_name() {
        let aimed = aim(&swarm(), say("Hi"), "alone").expect("aimed");
        assert_eq!(
            (addresses(&aimed), &aimed.team),
            (vec!["ALONE"], &None),
            "by its address"
        );
        assert_eq!(
            told(&aimed, &[Ok("skiff".to_owned())]),
            Ok("said to On its own".to_owned()),
            "said back by its name alone"
        );
        let busy = aim(&swarm(), Act::Pause, "busy one").expect("aimed");
        assert_eq!(addresses(&busy), ["BUSY"], "by a part of its name");
        assert_eq!(
            aim(&swarm(), Act::Pause, "paused one"),
            Err("Paused one is paused already".to_owned()),
            "a pause that changes nothing is refused"
        );
    }

    // A session says its own address last and for its whole life, while
    // the one it is listed by follows its quest; told by the address
    // asked, the words lie in the inbox that session alone reads.
    #[test]
    fn one_session_goes_by_its_own_address_whatever_it_is_listed_by() {
        let mut swarm = swarm();
        swarm.sessions[5]["id"] = json!("s-0a1b2c3d");
        swarm.sessions[5]["presence"] = json!({"addresses": ["ALONE", "0A1B2C3D"]});
        let aimed = aim(&swarm, say("Hi"), "0a1b2c3d").expect("aimed");
        assert_eq!(
            (addresses(&aimed), &aimed.team),
            (vec!["0A1B2C3D"], &None),
            "by the address it says last, in any case"
        );
        assert_eq!(
            told(&aimed, &[Ok("skiff".to_owned())]),
            Ok("said to On its own".to_owned()),
            "said back by its name alone"
        );
        let listed = aim(&swarm, say("Hi"), "alone").expect("aimed");
        assert_eq!(addresses(&listed), ["ALONE"], "and still by the one listed");
        let typed = aim(&swarm, say("Hi"), "0A1B2C3D").expect("aimed");
        assert_eq!(addresses(&typed), ["0A1B2C3D"], "and typed in capitals");
        let paused = aim(&swarm, Act::Pause, "0a1b2c3d").expect("aimed");
        assert_eq!(
            addresses(&paused),
            ["0A1B2C3D"],
            "a pause by it lies where that session alone reads too"
        );
    }

    // A session reads the inbox of each address it says, so one that
    // does not say its own address is not named by it.
    #[test]
    fn an_own_address_its_session_does_not_say_names_none() {
        let mut swarm = swarm();
        swarm.sessions[5]["id"] = json!("s-0a1b2c3d");
        assert_eq!(
            aim(&swarm, say("Hi"), "0a1b2c3d"),
            Err("nothing in the swarm is named 0a1b2c3d".to_owned()),
            "its id's end names it only where it says so"
        );
    }

    // An address a session says that is not its own, the end of its
    // id, is one a quest it was on gave it: listed by no session, it
    // names none.
    #[test]
    fn an_address_a_session_says_that_is_not_its_own_names_none() {
        let mut swarm = swarm();
        swarm.sessions[5]["id"] = json!("019b-0a1b-2c3d");
        swarm.sessions[5]["presence"] = json!({"addresses": ["ALONE", "OLDER1", "0A1B2C3D"]});
        assert_eq!(
            aim(&swarm, say("Hi"), "older1"),
            Err("nothing in the swarm is named older1".to_owned()),
            "an older quest's address finds no session that only says it"
        );
        let own = aim(&swarm, say("Hi"), "0a1b2c3d").expect("aimed");
        assert_eq!(
            addresses(&own),
            ["0A1B2C3D"],
            "while its own, its id's end with the dashes aside, still does"
        );
    }

    // An address two sessions say as their own and neither is listed
    // by names neither, as it named none before: which was meant can't
    // be told.
    #[test]
    fn an_address_two_sessions_say_and_neither_is_listed_by_names_neither() {
        let mut swarm = swarm();
        swarm.sessions[4]["id"] = json!("t-0a1b2c3d");
        swarm.sessions[4]["presence"] = json!({"addresses": ["0A1B2C3D"]});
        swarm.sessions[5]["id"] = json!("s-0a1b2c3d");
        swarm.sessions[5]["presence"] = json!({"addresses": ["ALONE", "0A1B2C3D"]});
        assert_eq!(
            aim(&swarm, say("Hi"), "0a1b2c3d"),
            Err("nothing in the swarm is named 0a1b2c3d".to_owned()),
            "neither is told"
        );
    }

    #[test]
    fn a_name_matching_nothing_or_several_is_said_plainly() {
        assert_eq!(
            aim(&swarm(), Act::Pause, "tide"),
            Err("nothing in the swarm is named tide".to_owned()),
            "none"
        );
        assert_eq!(
            aim(&swarm(), Act::Pause, "one"),
            Err("one could be Paused one, Busy one or Reef's one".to_owned()),
            "several living, the ended one left out"
        );
        assert_eq!(
            aim(&swarm(), Act::Pause, "e"),
            Err("e could be reef or kelp".to_owned()),
            "several teams, each by its short name"
        );
    }
}
