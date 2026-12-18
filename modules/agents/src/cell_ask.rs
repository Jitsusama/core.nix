//! A cell's ask said whole: since when it has asked, the parts it says
//! apart, and that a line of his has reached it.
//!
//! A session puts a question to its person as a line, and its harness
//! says three things beside it in its want. `firstSince`: when it first
//! asked, where his own line ended a question and it asked the same
//! again, or its harness began again inside a call and it raised that
//! call's approval again; a row aged from the asking again read minutes
//! old on an ask he had left for hours. `parts`: what led to the question,
//! the options, the one it would choose and what it holds up, each one
//! line; the cell's drawer said its line and none of them, so he opened
//! the session to read what he was choosing between. `writtenTo`: when
//! a line of his own reached the session, on a question and on a run
//! that ended blocked, until its reply settles the ask; the cell still
//! read as needing him while it worked on what he had just said.
//!
//! A cell he wrote to that runs nothing, parked, paused or out of
//! reach, is no cell that needs him either: it stands as it does and
//! its row says he answered, when, and how its session stands. Held
//! to needing him there, an ask he had answered came back counted,
//! with nothing saying it asked again (DM2UB0's ruling, 2026-12-18).
//! That nobody runs his answer is said in the journal (wants/kept's
//! unrun.rs), to be counted and cured by a wake of that session.
//!
//! Each is read by the function For You's record of a want is made
//! with (`wants.rs`), so the daemon reads a key of a want one way. Two
//! readers still differ from the mycelium's places. The shell alone
//! knows of an answer of his put and not yet taken, so a cell he
//! answered from the launcher counts as needing him until its session
//! says his line came. And the rows of sessions the daemon made before
//! the mycelium's places (`Session::stands_to_joel`) know nothing of
//! `writtenTo`, so such a row still stands as needing him.
//!
//! A presence is its session's own writing, and `writtenTo` is believed
//! for as long as it is said, with no bound of the daemon's, as For You
//! believes it: one test, so his pile and his cells agree.

use serde_json::{Value, json};

use crate::realm::{Cell, Realm};
use crate::said::Said;
use crate::session::{Session, is_set};
use crate::standing::Standing;
use crate::{clock, drawer, joels, wants};

/// The parts an ask says apart, in the order a drawer says them, each
/// with the thing its fact is named by and whether it gives way to the
/// fold on a drawer of one asking at length.
const PARTS: [(&str, &str, bool); 4] = [
    ("ledTo", "ask-led-to", true),
    ("options", "ask-options", false),
    ("recommended", "ask-choice", false),
    ("holdsUp", "ask-holds-up", true),
];

/// The thing a drawer's fact of what a cell needs him for is named by.
const ASKS: &str = "wants";

/// What the session wants, where its presence says a want.
fn wanted(session: Session<'_>) -> Option<&Value> {
    session
        .presence()?
        .get("wants")
        .filter(|wants| is_set(wants))
}

/// Since when the session has asked what it asks, in milliseconds:
/// when it first asked where it says it asks the same again
/// (`wants::first_since`), else when this asking began. None where it
/// says neither.
#[must_use]
pub fn since(session: Session) -> Option<i64> {
    let wants = wanted(session)?;
    let first = wants::first_since(wants).map(|first| json!(first));
    let first = first.as_ref().and_then(clock::ms_of);
    first.or_else(|| wants.get("since").and_then(clock::ms_of))
}

/// Whether the session's record holds something where `since` reads
/// when it asked, a time or words that are none.
#[must_use]
pub fn says_since(session: Session) -> bool {
    wanted(session).is_some_and(|wants| wants.get("since").is_some_and(|at| !at.is_null()))
}

/// Whether what the session asks him waits on that session and not on
/// him: a line of his has reached it about the want it leads with and
/// its reply hasn't settled that yet (`wants::written_to`), and every
/// other want of his it lists beside (`wanting`) says the same. One he
/// hasn't written to about still waits on him, whatever the first
/// says. Whether the session runs to make that reply is not weighed
/// here: one that doesn't is noted so (`note`).
#[must_use]
pub fn awaits_reply(session: Session) -> bool {
    let written = |wants: &&Value| wants::written_to(wants).is_some();
    let Some(lead) = wanted(session).filter(written) else {
        return false;
    };
    let first = wants::want_id(lead);
    let listed = session.presence().and_then(|said| said.get("wanting"));
    let waits = |other: &Value| {
        wants::his_beside(other) && wants::want_id(other) != first && !written(&other)
    };
    !listed
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .any(waits)
}

/// What the row of a cell he has written to about the want it leads
/// with notes: that he wrote and when, a moment the shell words as its
/// session said it. Of a cell moving or quiet, that it waits for its
/// reply; of one that runs nothing, that he answered and how its
/// session stands, dormant as parked, paused, or out of reach, so no
/// row reads as if something ran.
/// None for a cell that needs him, for another want of his beside the
/// first; for one stuck, whose row says why; and for one ended, which
/// asks nothing. None for one whose ask he put off, whose row keeps
/// the ask.
#[must_use]
pub fn note(realm: &Realm, cell: &Cell) -> Option<Vec<Value>> {
    let word = match cell.stands {
        Standing::Moving | Standing::Quiet => "writtenTo",
        Standing::Dormant => "writtenToParked",
        Standing::Paused => "writtenToPaused",
        Standing::Unreachable => "writtenToUnreached",
        Standing::Needs | Standing::Stuck | Standing::Ended => return None,
    };
    if realm.put_off(cell) {
        return None;
    }
    let came = json!(wants::written_to(wanted(cell.session)?)?);
    let at = clock::ms_of(&came)?;
    let said = realm.inputs.words.cells.word(word);
    Some(vec![json!({"said": said, "at": at, "as": "moment"})])
}

/// Lays the parts the session's ask says apart in the drawer `drawn`,
/// a cell's as the mycelium's places say one: each a fact of its own
/// words, straight after what the cell needs him for, and first where
/// the drawer says no such fact. A part the ask doesn't say has no
/// fact. An ask for a secret says none here, as it says no line.
///
/// A drawer of one asking at length keeps what it needs him for over
/// its ask so that what he is asked is on the glass (`drawer.rs`). The
/// parts are that, said better than the prose, so they stay in such a
/// glance too: but only the options and the session's choice, what he
/// chooses between, while what led to it and what it holds up lead the
/// fold, since four parts at their longest stand the prose off the
/// glass (B3QV1X, 2026-12-16).
pub fn laid(drawn: &mut Value, session: Session, names: &Said) {
    let asked = wanted(session).filter(|wants| !joels::asks_a_secret(wants));
    let Some(parts) = asked.and_then(wants::parts::parts) else {
        return;
    };
    let at_length = drawer::at_length(drawn);
    let said = |folds: bool| -> Vec<Value> {
        let part = |(part, named, gives_way): &(&str, &str, bool)| {
            let said = parts[part].as_str()?;
            let name = names.word(named);
            if (*gives_way && at_length) != folds {
                None
            } else if folds {
                Some(json!({"name": name, "said": said}))
            } else {
                Some(json!({"name": name, "said": said, "words": true}))
            }
        };
        PARTS.iter().filter_map(part).collect()
    };
    if let Some(facts) = drawn["facts"].as_array_mut() {
        let asks = names.word(ASKS);
        let asks = facts.iter().position(|fact| fact["name"] == asks);
        let after = asks.map_or(0, |at| at + 1);
        facts.splice(after..after, said(false));
    }
    let folded = said(true);
    if folded.is_empty() {
        return;
    }
    if let Some(fold) = drawn["nerd"].as_array_mut() {
        fold.splice(0..0, folded);
    } else {
        // A drawer with nothing folded says no fold at all.
        drawn["nerd"] = json!(folded);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract;
    use crate::inputs::Inputs;

    /// The contract's realm, the presence of its cell REEF01 changed: it
    /// waits, asking him a question since 11:29, half an hour before noon.
    fn with(change: impl FnOnce(&mut Value)) -> Inputs {
        contract::inputs_but(|realm| change(&mut realm["session"]["s-reef01"]["presence"]))
    }

    /// The same, its want alone changed.
    fn asking(change: impl FnOnce(&mut Value)) -> Inputs {
        with(|presence| change(&mut presence["wants"]))
    }

    /// What `inputs` make of REEF01: its page's Standing row, its row
    /// on the page of the cell it talks with, and its drawer.
    fn made(inputs: &Inputs) -> [Value; 3] {
        let drawer = "drawer:cell:REEF01";
        let page = contract::made_of(inputs, "cell/REEF01", &[drawer]);
        let beside = contract::made_of(inputs, "cell/TIDE01", &[]);
        [
            page["row:cell/REEF01:standing"]["row"].clone(),
            beside["row:cell/TIDE01:cell:REEF01"]["row"].clone(),
            page[drawer]["drawer"].clone(),
        ]
    }

    /// The moment `text` says, in milliseconds.
    fn ms(text: &str) -> i64 {
        clock::ms_of(&json!(text)).expect("a time")
    }

    /// Since when a row's side says it has stood as it does.
    fn lasted(row: &Value) -> Option<i64> {
        let side = row["side"].as_array()?;
        let lasted = side.iter().find(|item| item["as"] == "lasted")?;
        lasted["at"].as_i64()
    }

    #[test]
    fn an_ask_asked_again_ages_from_when_it_was_first_asked_on_every_row() {
        let (began, first) = ("2026-12-14T11:29:00.000Z", "2026-12-14T08:05:00.000Z");
        let ages = |inputs: &Inputs| {
            let [standing, row, _] = made(inputs);
            (lasted(&standing), lasted(&row))
        };
        assert_eq!(
            ages(&asking(|wants| wants["firstSince"] = json!(first))),
            (Some(ms(first)), Some(ms(first))),
            "its page's Standing row and its row beside another cell, both from the first asking"
        );
        let plain = [
            ages(&contract::inputs()),
            ages(&asking(|wants| {
                wants["firstSince"] = json!("2026-12-14T11:40:00.000Z");
            })),
            ages(&asking(|wants| wants["firstSince"] = json!("this morning"))),
            ages(&asking(|wants| {
                wants["firstSince"] = json!(first);
                wants["kind"] = json!("blocked");
            })),
        ];
        assert_eq!(
            plain,
            [(Some(ms(began)), Some(ms(began))); 4],
            "none said, one later than this asking, words that are no time, and one on a \
             want that is no question or approval each age from this asking"
        );
        let approval = ages(&asking(|wants| {
            wants["firstSince"] = json!(first);
            wants["kind"] = json!("approval");
        }));
        assert_eq!(
            approval,
            (Some(ms(first)), Some(ms(first))),
            "an approval said again, as (its page's Standing row, its row beside another cell)"
        );
    }

    /// The names of the facts a drawer says under `part`.
    fn names(drawer: &Value, part: &str) -> Vec<String> {
        let facts = drawer[part].as_array();
        let name = |fact: &Value| fact["name"].as_str().unwrap_or_default().to_owned();
        facts.into_iter().flatten().map(name).collect()
    }

    /// The four parts an ask may say, the options longer than are held.
    fn parts() -> Value {
        json!({"ledTo": "The gauge reads a foot over the almanac.",
            "options": "Tonight lands on the ebb. ".repeat(40),
            "recommended": "Tonight.", "holdsUp": "The neap tides' table."})
    }

    #[test]
    fn a_drawer_says_each_part_of_an_ask_on_its_own_line_after_what_it_asks() {
        let parts = parts();
        let [_, _, whole] = made(&asking(|wants| wants["parts"] = parts.clone()));
        let options = whole["facts"][2]["said"].as_str().unwrap_or_default();
        assert_eq!(
            (
                options.encode_utf16().count(),
                options.ends_with('\u{2026}')
            ),
            (600, true),
            "a part is held to its length as For You's record holds it: {options}"
        );
        assert_eq!(
            whole["facts"].as_array().map(|facts| &facts[..5]),
            Some(
                &[
                    json!({"name": "Needs You For",
                        "said": "land the survey tonight, or wait for the tide"}),
                    json!({"name": "Led to It", "said": parts["ledTo"], "words": true}),
                    json!({"name": "Options", "said": options, "words": true}),
                    json!({"name": "Its Choice", "said": parts["recommended"], "words": true}),
                    json!({"name": "Holds Up", "said": parts["holdsUp"], "words": true}),
                ][..]
            ),
            "the four in the order a session says them, each its own words"
        );
        let said = ["Led to It", "Options", "Its Choice", "Holds Up"];
        let apart = |inputs: &Inputs| -> Vec<String> {
            let [_, _, drawer] = made(inputs);
            let (mut all, fold) = (names(&drawer, "facts"), names(&drawer, "nerd"));
            all.extend(fold);
            all.retain(|name| said.contains(&name.as_str()));
            all
        };
        let some = asking(|wants| {
            wants["parts"] = json!({"holdsUp": "The table.", "ledTo": 4, "options": " "});
        });
        let secret = asking(|wants| {
            wants["parts"] = parts.clone();
            wants["kind"] = json!("secret-ask");
        });
        assert_eq!(
            (apart(&some), apart(&contract::inputs()), apart(&secret)),
            (vec!["Holds Up".to_owned()], Vec::new(), Vec::new()),
            "only a part that says something has a fact; an ask that says none, and one for a \
             secret, say none anywhere"
        );
    }

    #[test]
    fn a_drawer_of_one_asking_at_length_keeps_what_he_chooses_between_in_its_glance() {
        let asked = "Left past the bar, or right past the light?\n\nThe bar is silted.";
        let [_, _, drawer] = made(&asking(|wants| {
            wants["asked"] = json!(asked);
            wants["parts"] = parts();
        }));
        let (glance, fold) = (names(&drawer, "facts"), names(&drawer, "nerd"));
        assert_eq!(
            (glance, &fold[..2]),
            (
                ["Needs You For", "Options", "Its Choice"]
                    .map(str::to_owned)
                    .to_vec(),
                &["Led to It", "Holds Up"].map(str::to_owned)[..]
            ),
            "what led to it and what it holds up lead the fold, where four would stand its ask \
             off the glass"
        );
        assert_eq!(
            drawer["nerd"][0],
            json!({"name": "Led to It", "said": "The gauge reads a foot over the almanac."}),
            "a folded part is its name and its words alone, as every folded bit is"
        );
        let mut unfolded = json!({"prose": true, "facts": []});
        let mut record = contract::realm()["session"]["s-reef01"].clone();
        record["presence"]["wants"]["parts"] = json!({"holdsUp": "The table."});
        let inputs = contract::inputs();
        laid(&mut unfolded, Session(&record), &inputs.words.names);
        assert_eq!(
            unfolded,
            json!({"prose": true, "facts": [],
                "nerd": [{"name": "Holds Up", "said": "The table."}]}),
            "a drawer that folded nothing gains a fold for the part that gives way"
        );
    }

    #[test]
    fn where_a_drawer_says_nothing_he_is_needed_for_the_parts_lead_its_facts() {
        let inputs = contract::inputs();
        let names = &inputs.words.names;
        let mut record = contract::realm()["session"]["s-reef01"].clone();
        record["presence"]["wants"]["parts"] = json!({"recommended": "Tonight."});
        let choice = json!({"name": "Its Choice", "said": "Tonight.", "words": true});
        let doing = json!({"name": "Doing", "said": "thinking"});
        let mut drawn = json!({"facts": [doing]});
        laid(&mut drawn, Session(&record), names);
        assert_eq!(
            drawn,
            json!({"facts": [choice, doing]}),
            "ahead of what else it says, with no fact of what it needs him for to follow, and \
             no fold made where no part gives way"
        );
    }

    /// When his line is said to have come, in the cases below.
    const CAME: &str = "2026-12-14T11:50:00.000Z";

    /// How a row's side says its cell stands.
    fn stands(row: &Value) -> &str {
        row["side"][0]["said"].as_str().unwrap_or_default()
    }

    /// The note of a row of a cell that waits on its reply to him.
    fn wrote() -> Value {
        json!([{"said": "written to {time} \u{b7} waiting for its reply",
            "at": ms(CAME), "as": "moment"}])
    }

    #[test]
    fn a_cell_he_has_written_to_needs_him_no_longer_and_its_rows_say_he_wrote() {
        let written = asking(|wants| wants["writtenTo"] = json!(CAME));
        let [standing, row, _] = made(&written);
        assert_eq!(
            (&standing["note"], &row["note"]),
            (&wrote(), &wrote()),
            "its page's Standing row and its row beside another cell note when his line came"
        );
        assert_eq!(
            (stands(&standing), stands(&row)),
            ("quiet", "quiet"),
            "it waits on its own reply, so it stands as a cell that asks nothing"
        );
        let working = with(|presence| {
            presence["wants"]["writtenTo"] = json!(CAME);
            presence["state"] = json!("busy");
            presence["busy"] = json!(true);
        });
        let [standing, row, _] = made(&working);
        assert_eq!(
            (stands(&standing), &row["note"]),
            ("moving", &wrote()),
            "in the turn his line began it moves, and its row says what it works on"
        );
        let cells = |inputs: &Inputs| {
            let top = contract::made_of(inputs, "mycelium", &[]);
            top["row:mycelium:cells"]["row"]["side"][0]["said"].clone()
        };
        assert_eq!(
            (cells(&contract::inputs()), cells(&written)),
            (json!("2 need you"), json!("1 needs you")),
            "and the mycelium counts one fewer that needs him"
        );
        let ahead = asking(|wants| wants["writtenTo"] = json!("2026-12-14T12:30:00.000Z"));
        assert_eq!(
            made(&ahead)[0]["note"][0]["at"],
            json!(ms("2026-12-14T12:30:00.000Z")),
            "a time ahead of the clock is said as its session said it, the same at every making"
        );
    }

    /// REEF01 resting on a run that ended blocked, on what its question
    /// asked, its want changed after.
    fn blocked(change: impl FnOnce(&mut Value)) -> Inputs {
        asking(|wants| {
            wants["kind"] = json!("blocked");
            change(wants);
        })
    }

    /// A line of his to a session that rests blocked ends no block: its
    /// harness marks the block as written to, as it marks a question,
    /// and the run his line starts settles it. The mark was read on a
    /// question alone, so a blocked cell he had just typed to was
    /// counted as needing him until that run ended (PN2VZC's,
    /// 2026-12-18, 17:27:00Z to 17:27:32Z).
    #[test]
    fn a_blocked_cell_he_has_written_to_needs_him_no_longer_as_one_asking_does() {
        let unwritten = blocked(|_| {});
        let written = blocked(|wants| wants["writtenTo"] = json!(CAME));
        let rows = |inputs: &Inputs| {
            let [standing, row, _] = made(inputs);
            let said = [stands(&standing), stands(&row)].map(str::to_owned);
            (said, standing.get("note").cloned(), row["note"].clone())
        };
        let asks = json!([{"said": "land the survey tonight, or wait for the tide"}]);
        assert_eq!(
            (rows(&unwritten), rows(&written)),
            (
                (["needs you", "needs you"].map(str::to_owned), None, asks),
                (
                    ["quiet", "quiet"].map(str::to_owned),
                    Some(wrote()),
                    wrote()
                ),
            ),
            "a blocked cell needs him and notes what holds it; written to, it waits on its own \
             reply and both rows note when his line came, as (how each stands, its page's \
             Standing row's note, its row's note beside another cell)"
        );
        let cells = |inputs: &Inputs| {
            let top = contract::made_of(inputs, "mycelium", &[]);
            top["row:mycelium:cells"]["row"]["side"][0]["said"].clone()
        };
        assert_eq!(
            (cells(&unwritten), cells(&written)),
            (json!("2 need you"), json!("1 needs you")),
            "and the mycelium counts one fewer that needs him"
        );
        let no_time = [json!("just now"), json!(true), json!(""), Value::Null]
            .map(|mark| rows(&blocked(|wants| wants["writtenTo"] = mark)));
        assert_eq!(
            no_time,
            [(); 4].map(|()| rows(&unwritten)),
            "a block whose mark is words that are no time, no text, empty or null still needs \
             him, as one that says no mark"
        );
    }

    /// A session holds one want of a kind, so a block and a question of
    /// his can stand together, either one leading.
    #[test]
    fn a_block_beside_a_question_keeps_the_cell_needing_him_until_he_wrote_to_both() {
        let (began, since) = ("2026-12-14T11:29:00.000Z", "2026-12-14T11:35:00.000Z");
        let standing = |lead: &str, other: &str, mark: Value| {
            let beside = with(|presence| {
                presence["wants"]["kind"] = json!(lead);
                presence["wants"]["writtenTo"] = json!(CAME);
                let mut second = json!({"kind": other, "since": since, "forPerson": true});
                if !mark.is_null() {
                    second["writtenTo"] = mark;
                }
                presence["wanting"] =
                    json!([{"kind": lead, "since": began, "forPerson": true}, second]);
            });
            stands(&made(&beside)[0]).to_owned()
        };
        assert_eq!(
            [
                standing("question", "blocked", Value::Null),
                standing("blocked", "question", Value::Null),
                standing("question", "blocked", json!("just now")),
                standing("blocked", "question", json!(true)),
            ],
            [(); 4].map(|()| "needs you".to_owned()),
            "a block beside a question he wrote to, a question beside a block he wrote to, and \
             either with a mark that is no time each still wait on him"
        );
        assert_eq!(
            [
                standing("question", "blocked", json!(CAME)),
                standing("blocked", "question", json!(CAME)),
            ],
            [(); 2].map(|()| "quiet".to_owned()),
            "written to both, whichever leads, the cell waits on its own reply"
        );
    }

    #[test]
    fn only_a_question_or_a_block_that_says_a_time_he_wrote_at_is_taken_as_written_to() {
        let asks = json!([{"said": "land the survey tonight, or wait for the tide"}]);
        let needs = |inputs: &Inputs| {
            let [standing, row, _] = made(inputs);
            (
                stands(&standing).to_owned(),
                standing.get("note").cloned(),
                row["note"].clone(),
            )
        };
        let unwritten = [
            needs(&contract::inputs()),
            needs(&asking(|wants| wants["writtenTo"] = json!("just now"))),
            needs(&asking(|wants| wants["writtenTo"] = json!(true))),
            needs(&asking(|wants| {
                wants["writtenTo"] = json!(CAME);
                wants["kind"] = json!("approval");
            })),
        ];
        assert_eq!(
            unwritten,
            [(); 4].map(|()| ("needs you".to_owned(), None, asks.clone())),
            "none said, words that are no time, no text, and a want that is neither a question \
             nor a block each still need him, their rows noting what they ask"
        );
    }

    #[test]
    fn another_ask_of_his_beside_one_he_wrote_to_keeps_the_cell_needing_him() {
        let beside = |other: Value| {
            with(|presence| {
                presence["wants"]["writtenTo"] = json!(CAME);
                presence["wanting"] = json!([
                    {"kind": "question", "since": "2026-12-14T11:29:00.000Z", "forPerson": true},
                    other
                ]);
            })
        };
        let since = "2026-12-14T11:35:00.000Z";
        let standing = |other: Value| stands(&made(&beside(other))[0]).to_owned();
        assert_eq!(
            standing(json!({"kind": "approval", "since": since, "forPerson": true})),
            "needs you",
            "an approval he hasn't answered waits on him, whatever its question says"
        );
        let waits_on_itself = [
            json!({"kind": "approval", "since": since, "forPerson": false}),
            json!({"kind": "action", "since": since, "forPerson": true}),
            json!({"kind": "secret-ask", "since": since, "forPerson": true}),
            json!({"kind": "question", "since": since, "forPerson": true, "writtenTo": CAME}),
        ];
        assert_eq!(
            waits_on_itself.map(standing),
            [(); 4].map(|()| "quiet".to_owned()),
            "a want put to another, an action, an ask for a secret and a second question he \
             wrote to too are none of them his to answer now; nor is the lead listed again"
        );
    }

    /// A cell he wrote to that parks or is paused runs nothing to reply
    /// with. It stood as needing him there, so an ask he had answered
    /// was counted again the moment its session parked, and nothing
    /// said it asked a second time (DM2UB0's ruling, 2026-12-18).
    #[test]
    fn a_cell_he_wrote_to_that_runs_nothing_says_he_answered_and_how_it_stands() {
        let resting = |state: &str| {
            with(|presence| {
                presence["wants"]["writtenTo"] = json!(CAME);
                presence["state"] = json!(state);
            })
        };
        let answered = |said: &str| json!([{"said": said, "at": ms(CAME), "as": "moment"}]);
        for (state, how, said) in [
            (
                "parked",
                "dormant",
                "answered {time} \u{b7} its session is parked",
            ),
            (
                "paused",
                "paused",
                "answered {time} \u{b7} its session is paused",
            ),
        ] {
            let [standing, row, _] = made(&resting(state));
            assert_eq!(
                (stands(&standing), standing.get("note"), &row["note"]),
                (how, Some(&answered(said)), &answered(said)),
                "one {state} he wrote to stands as it does, both rows saying he answered"
            );
        }
        let cells = |inputs: &Inputs| {
            let top = contract::made_of(inputs, "mycelium", &[]);
            top["row:mycelium:cells"]["row"]["side"][0]["said"].clone()
        };
        let unwritten = with(|presence| presence["state"] = json!("parked"));
        assert_eq!(
            (cells(&unwritten), cells(&resting("parked"))),
            (json!("2 need you"), json!("1 needs you")),
            "a parked cell that asks is counted as needing him, and not once he wrote to it"
        );
        let beside = with(|presence| {
            presence["wants"]["writtenTo"] = json!(CAME);
            presence["state"] = json!("parked");
            presence["wanting"] = json!([
                {"kind": "question", "since": "2026-12-14T11:29:00.000Z", "forPerson": true},
                {"kind": "approval", "since": "2026-12-14T11:35:00.000Z", "forPerson": true}
            ]);
        });
        let [standing, row, _] = made(&beside);
        assert_eq!(
            (
                stands(&standing),
                standing.get("note"),
                &row["note"][0]["said"]
            ),
            (
                "needs you",
                None,
                &json!("land the survey tonight, or wait for the tide")
            ),
            "parked with another ask of his beside the first, unwritten to, it needs him"
        );
    }

    #[test]
    fn a_cell_stuck_or_put_off_notes_no_line_of_his() {
        let stuck = with(|presence| {
            presence["wants"]["writtenTo"] = json!(CAME);
            presence["waits"] = json!([{"job": "j7", "label": "cargo test",
                "until": "2026-12-14T11:53:00.000Z"}]);
        });
        let [standing, row, _] = made(&stuck);
        assert_eq!(
            (stands(&standing), standing.get("note"), &row["note"][0]),
            ("stuck", None, &json!({"said": "past its time"})),
            "what holds a stuck cell is noted, and nothing of a reply it isn't making"
        );
        let mut put_off = asking(|wants| wants["writtenTo"] = json!(CAME));
        let now = u128::try_from(contract::now_ms()).expect("a moment after 1970");
        let _ = (put_off.put_off).put("REEF01 question 2026-12-14T11:29:00.000Z", "", now);
        let [standing, row, _] = made(&put_off);
        assert_eq!(
            (stands(&standing), standing.get("note"), &row["note"]),
            (
                "quiet",
                None,
                &json!([{"said": "land the survey tonight, or wait for the tide"}])
            ),
            "an ask he put off stays on its row, where typing the cell's name finds it"
        );
    }

    #[test]
    fn a_cell_out_of_reach_says_he_answered_and_one_ended_notes_no_line_of_his() {
        let gone = contract::inputs_but(|realm| {
            for id in ["s-dory01", "s-oldc01"] {
                realm["session"][id]["presence"]["wants"] = json!({"kind": "question",
                    "said": "which way?", "since": "2026-12-14T09:00:00.000Z",
                    "writtenTo": "2026-12-14T09:30:00.000Z"});
            }
        });
        let noted = |address: &str| {
            let place = format!("cell/{address}");
            let page = contract::made_of(&gone, &place, &[]);
            let standing = &page[&format!("row:{place}:standing")]["row"];
            (stands(standing).to_owned(), standing.get("note").cloned())
        };
        let answered = json!([{"said": "answered {time} \u{b7} its session is out of reach",
            "at": ms("2026-12-14T09:30:00.000Z"), "as": "moment"}]);
        assert_eq!(
            (noted("DORY01"), noted("OLDC01")),
            (
                ("out of reach".to_owned(), Some(answered)),
                ("ended".to_owned(), None)
            ),
            "one out of reach he wrote to says he answered and that nothing reaches its \
             session; one ended asks nothing, so its page says nothing of his line"
        );
    }
}
