//! What a session this machine only hears of asks him. A node that
//! lends machines lists a session of one it links through another's
//! node where that session asks its person or shows them a look
//! (mycelium's protocol, The Socket), so a request raised on a
//! cloud machine is seen on the desk he sits at. It is listed and
//! no more: nothing here reaches that session, so a pick sent from
//! here would be told to nobody, and a choice drawn would be one he
//! could press to no end.
//!
//! Such a session is told by its presence, which says the machine
//! it was relayed from (`presence.relayedFrom`), and by nothing
//! else: a session of any other machine says `here` false too, and
//! its answers are taken here.
//!
//! So its question has no answers to go in to, a look of it offers
//! no pick and tells nobody he saw it, and what it asks is said to
//! be answered on its machine, by that machine's name as the node
//! says it. Return on its cell is the way to its window, by the
//! words the node gives to join it as any session elsewhere; where
//! the node gives none, nothing here opens it, and that is said.

use serde_json::Value;
use terminal_kit::layout::one_line;
use terminal_kit::{Exit, Failure};

use super::Look;
use crate::cells::{self, Asks, Cell};

/// The machine the session `session` runs on, where this machine
/// only hears of it: a word from outside, on one line. None for a
/// session whose presence says no such machine in words.
pub fn machine(session: &Value) -> Option<String> {
    let said = session["presence"]["relayedFrom"].as_str()?;
    Some(one_line(said).trim().to_owned()).filter(|on| !on.is_empty())
}

/// What is said of an ask that is answered on the machine `on`.
fn says(on: &str) -> String {
    format!("needs your answer \u{b7} on {on}")
}

/// The look `look` of the session `session` as it is listed: one
/// of a session only heard of here offers no pick, takes no words
/// and tells nobody he saw it, and where it asked any of him says
/// first where that is answered. It asks him still, so its cell
/// needs him. Any other session's is listed as it was read.
pub(super) fn listed(session: &Value, mut look: Look) -> Look {
    let Some(on) = machine(session) else {
        return look;
    };
    let offers = &mut look.offers;
    look.asks |= offers.words || !offers.choices.is_empty();
    (offers.choices, offers.words, offers.names) = (Vec::new(), false, None);
    if look.asks {
        offers.told.insert(0, says(&on));
    }
    look.answer = None;
    look
}

/// What the row of a cell that needs him says its session asks,
/// `asks` being the node's word of it: where `sessions`, as the
/// node last listed them, say the session of id `session` is only
/// heard of here, where it is answered, before what it asks.
pub fn asked(sessions: &[Value], session: &str, asks: String) -> String {
    let key = format!("session:{session}");
    let its = sessions.iter().find(|one| one["key"] == key.as_str());
    match its.and_then(machine) {
        Some(on) if asks.trim().is_empty() => says(&on),
        Some(on) => format!("{} \u{b7} {asks}", says(&on)),
        None => asks,
    }
}

/// The words that join `cell`'s session, read from its record as
/// `cells::joining` reads them.
///
/// # Errors
///
/// What `cells::joining` fails with; and unavailable, 69, for a
/// session only heard of here that runs still and comes with no
/// words to join it, said as on its machine: it is no session that
/// nothing keeps, and nothing he can type here opens it.
pub fn joining(session: &Value, asks: Asks, cell: &Cell) -> Result<Vec<String>, Failure> {
    let wordless = session.get("attach").is_none_or(Value::is_null);
    let runs = session["state"] != "ended";
    let unopened = |failure| match machine(session).filter(|_| wordless && runs) {
        Some(on) => {
            let what = format!("{}'s session is on {on}", cell.address);
            let why = "this machine only hears of it, and nothing here opens its window";
            Failure::new(Exit::Unavailable, what).because(why)
        }
        None => failure,
    };
    cells::joining(session, asks, cell).map_err(unopened)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};
    use terminal_kit::Exit;

    use super::joining;
    use crate::cells::{Asks, Cell, Standing};
    use crate::looks::tests::cut_to;
    use crate::looks::{self, Look, asked};

    /// Half past 01:02 on 14 December 2026, in seconds since 1970.
    const NOW: i64 = 1_797_210_150;

    /// What the row of such an ask says in place of its answers.
    const SAYS: &str = "needs your answer \u{b7} on kestrel";

    /// The cell of every session listed in these cases.
    fn cell() -> impl Fn(&str) -> Option<(String, String)> {
        |_| Some(("HERON1".to_owned(), "Sounding the Bar".to_owned()))
    }

    /// A session of kestrel's as a node lists it, cut to what the
    /// portal asks of one: `relayed` is what its presence says it
    /// was relayed from, and `looks` the looks that presence says
    /// stand.
    fn listed(wants: &Value, relayed: &Value, looks: &Value) -> Value {
        let whole = json!({"key": "session:s1", "kind": "session", "here": false,
            "machine": "kestrel", "wants": wants,
            "presence": {"relayedFrom": relayed, "looks": looks}});
        cut_to(&whole, &crate::node::LINES)
    }

    /// A want that asks whether to run it, with two answers, which
    /// takes his words too.
    fn question() -> Value {
        let choices = json!([{"value": "yes", "label": "Yes"}, {"value": "no"}]);
        json!({"kind": "question", "since": "2026-12-14T01:00:00.250Z",
            "said": "Run it now?", "asked": "Run it now?",
            "ask": {"choices": choices, "raised": 2, "allowOther": true}})
    }

    /// A want that is a look at a page, offering `choices`.
    fn page(choices: &Value) -> Value {
        let look = json!({"title": "The tracker", "target": "https://tern.example/plan"});
        json!({"kind": "look", "since": "2026-12-14T01:00:00.250Z",
            "said": "Look: The tracker", "asked": "Open: https://tern.example/plan",
            "ask": {"look": look, "choices": choices, "allowOther": true}})
    }

    fn pointed(session: Value) -> Vec<Look> {
        looks::among(&[session], NOW, cell())
    }

    #[test]
    fn a_question_of_a_session_only_heard_of_here_has_no_answers_to_go_in_to() {
        let kestrel = json!("kestrel");
        let heard = listed(&question(), &kestrel, &Value::Null);
        let asks = asked::among(&[heard], NOW, cell());
        assert!(asks.is_empty(), "its answers are picked from here");
        // Any other session of another machine is answered here, as
        // is one whose presence says no machine it can be read by.
        for relayed in [Value::Null, json!(7), json!(" \n ")] {
            let reached = listed(&question(), &relayed, &Value::Null);
            let asks = asked::among(&[reached], NOW, cell());
            assert_eq!(asks.len(), 1, "one relayed from {relayed} asks nothing");
        }
    }

    #[test]
    fn a_look_of_a_session_only_heard_of_here_offers_no_pick_and_says_where_it_is_answered() {
        let picks = json!([{"value": "keep"}, {"value": "drop"}]);
        let stands = json!([{"id": "L2", "title": "Its notes", "kind": "page",
            "target": "https://tern.example/notes", "at": "2026-12-14T00:30:00Z",
            "asks": true, "choices": picks, "words": true}]);
        let heard = pointed(listed(&page(&picks), &json!("kestrel"), &stands));
        let titles: Vec<&str> = heard.iter().map(|look| &*look.title).collect();
        assert_eq!(titles, ["The tracker", "Its notes"], "each is listed");
        for look in &heard {
            let (title, offers) = (&look.title, &look.offers);
            assert!(offers.choices.is_empty(), "{title} draws a choice");
            assert!(!offers.words, "{title} takes his words from here");
            assert_eq!(offers.names, None, "{title} is named to its session");
            assert_eq!(look.answer, None, "{title}'s session is told he saw it");
            // Its cell needs him still: the ask is his, on its machine.
            assert!(look.asks, "{title} asks nothing of him");
            let told = offers.told.first().map(String::as_str);
            assert_eq!(told, Some(SAYS), "{title} doesn't say where");
        }
        // The same looks of a session whose answers are taken here.
        let reached = pointed(listed(&page(&picks), &Value::Null, &stands));
        for look in &reached {
            let title = &look.title;
            assert_eq!(look.offers.choices.len(), 2, "{title} lost its choices");
            assert!(!look.offers.told.iter().any(|told| told == SAYS), "{title}");
        }
    }

    #[test]
    fn a_look_that_asks_only_to_be_seen_is_told_nothing_where_its_session_is_only_heard_of() {
        let seen = json!([{"value": "seen", "label": "Seen"}]);
        let mut wants = page(&seen);
        wants["ask"]["allowOther"] = json!(false);
        let reached = pointed(listed(&wants, &Value::Null, &Value::Null));
        assert!(reached[0].answer.is_some(), "one reached isn't told");
        let heard = pointed(listed(&wants, &json!("kestrel"), &Value::Null));
        assert_eq!(heard[0].answer, None, "a session nothing reaches is told");
        // It asks him nothing, so nothing is said to need his answer.
        assert!(!heard[0].asks, "having been seen is asked of him");
        assert_eq!(heard[0].offers.told, [""; 0], "it says it needs him");
        // One that takes his words beside that asks them of him,
        // and they are given on its machine.
        let worded = pointed(listed(&page(&seen), &json!("kestrel"), &Value::Null));
        assert!(worded[0].asks, "his words are asked of him nowhere");
        let told = worded[0].offers.told.first().map(String::as_str);
        assert_eq!(told, Some(SAYS), "it doesn't say where");
    }

    #[test]
    fn a_row_whose_session_says_nothing_it_asks_says_where_it_is_answered_and_no_more() {
        let heard = [listed(&question(), &json!("kestrel"), &Value::Null)];
        for blank in ["", " \n "] {
            let row = super::asked(&heard, "s1", blank.to_owned());
            assert_eq!(row, SAYS, "a row of {blank:?}");
        }
    }

    /// The cell of the session listed in these cases, needing him.
    fn heron() -> Cell {
        Cell {
            address: "HERON1".to_owned(),
            name: "Sounding the Bar".to_owned(),
            session: "s1".to_owned(),
            standing: Standing::NeedsYou,
            quest: String::new(),
        }
    }

    /// A node's answer that it holds one session, only heard of
    /// here, with no words to join it.
    const HEARD: &str = concat!(
        r#"{"id":2,"records":[{"here":false,"machine":"kestrel","state":"idle","#,
        r#""presence":{"relayedFrom":"kestrel"}}]}"#
    );

    #[test]
    fn a_join_asked_of_the_node_says_one_only_heard_of_is_on_its_machine() {
        // Each asks a node standing in that answers once: the join
        // of one cell, and the join of one of several asked in a row.
        let reach = |test: &str| {
            let (folder, _asked) = crate::node::keyed::tests::node(test, Some(HEARD));
            let socket = folder.0.join("node");
            let node = crate::node::Node {
                socket,
                realm: None,
            };
            (folder, crate::reach::Reach { node, socket: None })
        };
        let on = "HERON1's session is on kestrel";
        let (_kept, alone) = reach("elsewhere-words");
        let unopened = alone.words(&heron()).expect_err("nothing joins it");
        assert_eq!(unopened.what, on, "the join of one cell");
        let (_kept, several) = reach("elsewhere-joins");
        let answered = several.joins(&heron()).expect("the node answered");
        let unopened = answered.expect_err("nothing joins it");
        assert_eq!(unopened.what, on, "the join of one of several");
    }

    #[test]
    fn one_only_heard_of_that_comes_with_no_words_is_said_to_be_on_its_machine() {
        let cell = heron();
        let joined = |session: &Value| joining(session, Asks::default(), &cell);
        let heard = json!({"here": false, "machine": "kestrel", "state": "idle",
            "presence": {"relayedFrom": "kestrel"}});
        let unopened = joined(&heard).expect_err("nothing joins it");
        assert_eq!(unopened.exit, Exit::Unavailable, "it is said gone");
        assert_eq!(unopened.what, "HERON1's session is on kestrel");
        let why = "this machine only hears of it, and nothing here opens its window";
        assert_eq!(unopened.why.as_deref(), Some(why));
        assert_eq!(unopened.then, None, "he is handed something to type");
        // With the node's words it is joined by them, as any
        // session elsewhere is.
        let words = ["ssh", "kestrel", "mycelium", "attach", "h1"];
        let mut worded = heard.clone();
        worded["attach"] = json!(words);
        assert_eq!(joined(&worded), Ok(words.map(str::to_owned).to_vec()));
        // One that has ended is said ended, wherever it ran.
        let mut ended = heard.clone();
        ended["state"] = json!("ended");
        let gone = joined(&ended).expect_err("nothing joins it");
        assert_eq!(gone.what, "HERON1 has nothing to join");
        // And a session this node reaches is said as it was.
        let mut reached = heard;
        reached["presence"] = json!({});
        let unkept = joined(&reached).expect_err("nothing joins it");
        assert_eq!(unkept.what, "HERON1 has nothing to join");
    }

    #[test]
    fn a_machine_s_name_is_said_on_one_line_as_a_word_from_outside() {
        let named = json!("kestrel\u{7}\nthe second");
        let keep = json!([{"value": "keep"}]);
        let heard = pointed(listed(&page(&keep), &named, &Value::Null));
        let told = heard[0].offers.told.first().map(String::as_str);
        assert_eq!(told, Some("needs your answer \u{b7} on kestrel the second"));
    }
}
