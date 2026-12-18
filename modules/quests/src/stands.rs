//! Where a hypha stands, as its own records say it, so its row answers
//! what Joel otherwise types to its cell (17 and 18 December 2026: "what
//! is stalling you", "what is the purpose of this cell?"): what its cell
//! is for and what ends it, its mission, and the three lines its session
//! keeps above its input, what last landed, what it does now and what it
//! waits on, each with when it was said.
//!
//! All of it is in the record of the session holding the hypha
//! (mycelium's `session` kind), which the rows already read for who
//! holds it: its `mission`, as the node judged and lists it, never its
//! presence's, which is the session's writing before the node judged it
//! (as Agents reads it, modules/agents/src/mission.rs); and its
//! presence's `strip` (the harness's `presence-strip.ts`). A mission is
//! read from the hypha's own record as well, where the harness's list
//! says one, so a hypha no session is on still says what it is for. No
//! cell writes any of it for the launcher, and nothing here judges it:
//! a line is its session's word, as old as when it was said, which is
//! why its time travels with it. Every word is held to one line and a
//! bound as it is read, whatever wrote it.

use ready_rows::time::{self, Form};
use serde_json::{Value, json};

use crate::quest;
use crate::words::Words;

/// What a hypha's cell is for and what ends it, or that it stands with
/// no end, as a keeper, an owner or a lead.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mission {
    pub purpose: String,
    /// What ends it, or nothing for one that stands.
    pub done_when: String,
    /// What it stands as, or nothing for one with an end.
    pub stands_as: String,
}

/// One line a session says above its input: its words, and when it said
/// them, in ms since 1970, where that reads as a time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub text: String,
    pub at: Option<i64>,
}

/// Where a hypha stands, as the session holding it says.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stands {
    pub mission: Option<Mission>,
    pub landed: Option<Line>,
    pub now: Option<Line>,
    pub waiting: Option<Line>,
}

/// The most letters of a mission's text or a strip's line a row says: a
/// mission is 240 bytes at the most as the harness and the node hold it,
/// and a line 200 letters, so only what neither wrote is ever cut.
const MOST: usize = 240;

/// Words as a row says them, or nothing where they say nothing: on one
/// line as the kit holds words from outside to one, each run of spaces
/// and breaks one space and nothing that hides or turns a line, and cut
/// at [`MOST`] letters with the mark of a cut. The harness holds each so
/// as it writes it; a record is still read as whatever wrote it left it.
fn plain(value: Option<&Value>) -> Option<String> {
    let whole = terminal_kit::layout::spaced(value?.as_str()?);
    if whole.chars().count() <= MOST {
        return (!whole.is_empty()).then_some(whole);
    }
    let kept: String = whole.chars().take(MOST).collect();
    Some(format!("{}\u{2026}", kept.trim_end()))
}

impl Mission {
    /// The mission a record says under its `mission`, a session's as its
    /// node lists it or a hypha's own: its purpose, and its end's `when`
    /// or `standing`. One with no purpose, or with neither end, is none,
    /// since a mission is said whole or not at all.
    pub fn of(record: &Value) -> Option<Self> {
        let said = record.get("mission")?;
        let purpose = plain(said.get("purpose"))?;
        let done_when = plain(said.pointer("/end/when")).unwrap_or_default();
        let stands_as = plain(said.pointer("/end/standing")).unwrap_or_default();
        (!(done_when.is_empty() && stands_as.is_empty())).then_some(Self {
            purpose,
            done_when,
            stands_as,
        })
    }
}

impl Line {
    fn of(said: Option<&Value>) -> Option<Self> {
        let said = said?;
        let text = plain(said.get("text"))?;
        let at = said
            .get("at")
            .and_then(Value::as_str)
            .and_then(quest::moment);
        Some(Self { text, at })
    }

    /// The line as a row holds it for its acts and facts.
    fn held(&self) -> Value {
        json!({"text": self.text, "at": self.at})
    }
}

impl Stands {
    /// Where a session's record says it stands: its mission, as its node
    /// lists it, and each line of its presence's strip that says anything.
    pub fn of(session: &Value) -> Self {
        let line = |part: &str| Line::of(session.pointer(&format!("/presence/strip/{part}")));
        Self {
            mission: Mission::of(session),
            landed: line("landed"),
            now: line("now"),
            waiting: line("waitingOn"),
        }
    }
}

/// A sentence's words with its stop, so the next reads apart from it.
fn sentence(words: &str) -> String {
    const ENDS: [char; 4] = ['.', '!', '?', '\u{2026}'];
    // A line that ends itself, filled into words that end with a stop.
    let ended = words.strip_suffix('.').filter(|rest| rest.ends_with(ENDS));
    match ended {
        Some(ended) => ended.to_owned(),
        None if words.ends_with(ENDS) => words.to_owned(),
        None => format!("{words}."),
    }
}

/// What a hypha's row reads below the rows: what it is for, then what it
/// waits on, what its session does now and what last landed, each named
/// as the session's own strip names it, in the order he asks them. A
/// hypha stating no mission reads its summary first, as every row did.
pub fn reads(
    mission: Option<&Mission>,
    stands: Option<&Stands>,
    summary: &str,
    words: &Words,
) -> String {
    let about = mission.map_or(summary, |mission| mission.purpose.as_str());
    let lines = stands.into_iter().flat_map(|stands| {
        [
            ("reads-waiting", &stands.waiting),
            ("reads-now", &stands.now),
            ("reads-landed", &stands.landed),
        ]
    });
    let said = lines.filter_map(|(key, line)| {
        let line = line.as_ref()?;
        let said = words.fill(key, &[("words", &line.text)]);
        (!said.is_empty()).then_some(said)
    });
    let about = (!about.is_empty()).then(|| about.to_owned());
    let all: Vec<String> = about
        .into_iter()
        .chain(said)
        .map(|one| sentence(&one))
        .collect();
    all.join(" ")
}

/// What a row's side says of where its hypha stands, only where its flow
/// is held: that it waits, and for how long, or that its session is
/// parked. One working says nothing more than its session's address.
pub fn side(stands: &Stands, parked: bool, words: &Words) -> Option<Value> {
    let said = |words: String| (!words.is_empty()).then(|| json!({ "said": words }));
    match &stands.waiting {
        Some(Line { at: Some(at), .. }) => {
            let waiting = words.fill("stands-waiting", &[]);
            (!waiting.is_empty()).then(|| time::said(*at, Form::Ago, &waiting))
        }
        Some(_) => said(words.fill("stands-waiting-undated", &[])),
        None if parked => said(words.fill("stands-parked", &[])),
        None => None,
    }
}

/// What a row holds of where its hypha stands, for its drawer's facts:
/// the mission, a session's before the record's own, and each line said.
pub fn held(mission: Option<&Mission>, stands: Option<&Stands>) -> Value {
    let line = |line: Option<&Line>| line.map_or(Value::Null, Line::held);
    let of = |pick: fn(&Stands) -> Option<&Line>| line(stands.and_then(pick));
    let said = |pick: fn(&Mission) -> &str| mission.map(pick).filter(|word| !word.is_empty());
    json!({
        "purpose": said(|mission| &mission.purpose),
        "doneWhen": said(|mission| &mission.done_when),
        "standsAs": said(|mission| &mission.stands_as),
        "waiting": of(|stands| stands.waiting.as_ref()),
        "now": of(|stands| stands.now.as_ref()),
        "landed": of(|stands| stands.landed.as_ref()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words() -> Words {
        Words::of(&[
            ("reads-waiting", "Waiting on: {words}."),
            ("reads-now", "Now: {words}."),
            ("reads-landed", "Landed: {words}."),
            ("stands-waiting", "waiting {time}"),
            ("stands-waiting-undated", "waiting"),
            ("stands-parked", "parked"),
        ])
    }

    /// A session's record, its mission as the node lists it and its
    /// strip in its presence, which says a mission of its own too.
    fn presence() -> Value {
        json!({
            "mission": {
                "purpose": "He reads where each ask stands",
                "end": {"when": "a day with no ask"},
                "by": "cell", "at": "2026-12-18T05:03:00Z", "changes": 0
            },
            "presence": {
                "mission": {"purpose": "Unjudged", "end": {"when": "never read"}},
                "strip": {
                    "landed": {"text": "The count, merged", "at": "2026-12-18T04:00:00Z"},
                    "now": {
                        "text": "Reading the \u{202e}rows\n  again",
                        "at": "2026-12-18T05:10:00Z"
                    },
                    "waitingOn": {"text": "the gate's builder", "at": "2026-12-18T05:12:00.500Z"},
                }
            }
        })
    }

    #[test]
    fn a_presence_says_its_mission_and_each_line_of_its_strip_with_its_time() {
        let stands = Stands::of(&presence());
        let mission = stands.mission.as_ref().expect("it states a mission");
        assert_eq!(
            mission.purpose, "He reads where each ask stands",
            "as its node lists it, never as its presence writes it"
        );
        assert_eq!(mission.done_when, "a day with no ask");
        assert_eq!(mission.stands_as, "");
        let now = stands.now.as_ref().expect("it says what it does now");
        assert_eq!(
            now.text, "Reading the rows again",
            "on one line, nothing in it that turns one"
        );
        let long = json!({"presence": {"strip": {"now": {"text": "word ".repeat(100)}}}});
        let cut = Stands::of(&long)
            .now
            .expect("a long line is still said")
            .text;
        assert_eq!(cut.chars().count(), MOST, "cut at its bound, {cut}");
        assert!(
            cut.ends_with("word\u{2026}"),
            "with the mark of a cut, {cut}"
        );
        assert_eq!(now.at, quest::moment("2026-12-18T05:10:00Z"));
        assert_eq!(
            stands.waiting.as_ref().and_then(|line| line.at),
            quest::moment("2026-12-18T05:12:00.500Z")
        );
        assert_eq!(Stands::of(&json!({})), Stands::default(), "one saying none");
    }

    #[test]
    fn a_mission_is_said_whole_or_not_at_all() {
        let standing =
            json!({"mission": {"purpose": "Keeps the gate", "end": {"standing": "keeper"}}});
        let mission = Mission::of(&standing).expect("one that stands is whole");
        assert_eq!(
            (mission.done_when.as_str(), mission.stands_as.as_str()),
            ("", "keeper")
        );
        for half in [
            json!({"mission": {"purpose": "No end", "end": {}}}),
            json!({"mission": {"purpose": "  ", "end": {"when": "done"}}}),
            json!({"mission": {"end": {"when": "done"}}}),
            json!({"mission": "a sentence"}),
            json!({}),
        ] {
            assert_eq!(Mission::of(&half), None, "{half}");
        }
    }

    #[test]
    fn a_row_reads_what_it_is_for_then_where_it_stands_in_the_order_he_asks() {
        let stands = Stands::of(&presence());
        assert_eq!(
            reads(
                stands.mission.as_ref(),
                Some(&stands),
                "A long brief.",
                &words()
            ),
            "He reads where each ask stands. Waiting on: the gate's builder. \
             Now: Reading the rows again. Landed: The count, merged."
        );
        assert_eq!(
            reads(None, None, "A long brief.", &words()),
            "A long brief.",
            "its summary, as before, where nothing more is said"
        );
        let quiet = Stands {
            now: Some(Line {
                text: "Building it!".into(),
                at: None,
            }),
            ..Stands::default()
        };
        assert_eq!(
            reads(None, Some(&quiet), "", &words()),
            "Now: Building it!",
            "no stop after one, and nothing for what isn't said"
        );
        assert_eq!(
            reads(None, Some(&quiet), "", &Words::default()),
            "",
            "no word, no line"
        );
    }

    #[test]
    fn a_side_says_only_where_flow_is_held() {
        let stands = Stands::of(&presence());
        let at = quest::moment("2026-12-18T05:12:00.500Z").expect("a time");
        assert_eq!(
            side(&stands, true, &words()),
            Some(json!({"at": at, "as": "ago", "said": "waiting {time}"})),
            "what it waits on before that it's parked, its age for the shell to word"
        );
        let undated = Stands {
            waiting: Some(Line {
                text: "a merge".into(),
                at: None,
            }),
            ..Stands::default()
        };
        assert_eq!(
            side(&undated, false, &words()),
            Some(json!({"said": "waiting"}))
        );
        assert_eq!(
            side(&Stands::default(), true, &words()),
            Some(json!({"said": "parked"}))
        );
        assert_eq!(
            side(&Stands::default(), false, &words()),
            None,
            "one working"
        );
        assert_eq!(
            side(&stands, true, &Words::default()),
            None,
            "no word, no part"
        );
    }

    #[test]
    fn a_row_holds_each_fact_or_null() {
        let stands = Stands::of(&presence());
        let held = held(stands.mission.as_ref(), Some(&stands));
        assert_eq!(held["purpose"], "He reads where each ask stands");
        assert_eq!(held["doneWhen"], "a day with no ask");
        assert_eq!(held["standsAs"], Value::Null);
        assert_eq!(held["now"]["text"], "Reading the rows again");
        assert_eq!(
            held["now"]["at"],
            json!(quest::moment("2026-12-18T05:10:00Z"))
        );
        let none = super::held(None, None);
        for key in [
            "purpose", "doneWhen", "standsAs", "waiting", "now", "landed",
        ] {
            assert_eq!(none[key], Value::Null, "{key}");
        }
    }
}
