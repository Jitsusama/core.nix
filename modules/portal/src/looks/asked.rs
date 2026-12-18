//! The question a session asks him with answers to pick from, read
//! as a look is, so its answers are listed and one is picked by the
//! keys a look's own answers are (answer.rs, offers.rs): the float
//! is titled by the question, its first row goes to the cell that
//! asks and each answer stands under that in the session's order.
//!
//! A session's `ask` of one question raises a want of the kind
//! `question` that carries its choices (`ask.choices`), and takes
//! an answer handed it from outside its window as his launcher
//! hands one (read at core c1527751: harness/lib/internal/session/
//! wants.ts, `answerWant`, and harness/extensions/mesh-workflow/
//! steer.ts, `answerSteered`). An ask of several questions, and a
//! reply that ended on a question, raise the same kind with no
//! choices: each is answered in its cell, and is none here.
//!
//! An approval, a yes or a no that lets a session act, is read the
//! same way where it carries its choices, and its answer is named
//! apart (`Names::Approval`): it goes by the agents daemon where
//! one is there, which vouches the window it was keyed in to the
//! node (answer/keyed.rs). One that offers only that it was seen
//! shows him a look and asks nothing: it is the list of looks' to
//! take, and none here.
//!
//! A question that points at a look is none either, where the list
//! of looks takes it: it is listed there and answered there. A
//! node keeps the answers a want offers and never the look it
//! stands for, so such a want is known by its wording, and the
//! list of looks takes one so worded only where it opens on the
//! web or lies here (looks.rs, `pointed`). One it takes none of
//! is still a question here, or it would be listed nowhere.
//!
//! A session whose harness draws nothing has no panel of its own
//! to show what it asks in, and says that panel whole in its want
//! (`panel`): a title, where it has one, and its body a line each,
//! unwrapped, with how many lines it left out (`cut`). Those lines
//! are what is told of the question then, in the place of its
//! wording, an empty one kept as the break it is and how many
//! were left out said last, so nothing is picked over a body he
//! takes for whole. More lines than are read here are cut the
//! same way and counted with the session's own.
//!
//! It is no look and is listed among none: nothing here opens it,
//! and what it points at is its own cell, which the first row of
//! its list goes to.

use serde_json::Value;
use terminal_kit::layout::one_line;

use super::answer::Names;
use super::offers::Choice;
use super::{Kind, Look, Offers, answer};
use crate::cells;

/// The kind of want a session's own question is.
const QUESTION: &str = "question";

/// The kind of want a yes or a no that lets a session act is.
const APPROVAL: &str = "approval";

/// The most answers a question is taken to offer: one that says
/// more is answered in its cell, where all of them are drawn.
const MOST: usize = 16;

/// The most letters of a question's whole wording, as the harness
/// holds it: a want that says more is none the harness raised.
const ASKED_MOST: usize = 4_000;

/// The most lines of a panel's body that are told: one that says
/// more is cut there, and says by how many.
const BODY_MOST: usize = 2_000;

/// What marks the answer its session recommends, over what follows
/// it.
const RECOMMENDED: &str = "Recommended.";

/// What the first row of a question's list does, where a look's
/// opens it.
const GOES: &str = "go to its cell";

/// The key of the question a session asks: its session's own key
/// under a word no look's key begins with.
fn keyed(session: &str) -> String {
    format!("ask:{session}")
}

/// The answers a question offers, each with what follows it and the
/// one its session recommends said so; none where one of them says
/// no value, since a row that picks nothing would read as an
/// answer.
fn choices(ask: &Value) -> Option<Vec<Choice>> {
    let recommended = ask["recommended"].as_str().filter(|said| !said.is_empty());
    let line = |said: &Value| one_line(said.as_str().unwrap_or("")).trim().to_owned();
    let choice = |said: &Value| {
        let value = said["value"].as_str().filter(|value| !value.is_empty())?;
        let label = Some(line(&said["label"])).filter(|label| !label.is_empty());
        let follows = Some(line(&said["description"])).filter(|follows| !follows.is_empty());
        let follows = match (recommended == Some(value), follows) {
            (true, Some(follows)) => Some(format!("{RECOMMENDED} {follows}")),
            (true, None) => Some(RECOMMENDED.to_owned()),
            (false, follows) => follows,
        };
        Some(Choice {
            value: value.to_owned(),
            label: label.unwrap_or_else(|| one_line(value).trim().to_owned()),
            follows,
        })
    };
    let said = ask["choices"].as_array()?;
    let fits = (1..=MOST).contains(&said.len());
    let read: Option<Vec<Choice>> = said.iter().map(choice).collect();
    read.filter(|_| fits)
}

/// What a panel's session left out of its body (`cut`), as a count
/// of lines: none where it says none, or no number of them.
fn left_out(panel: &Value) -> usize {
    let cut = panel["cut"].as_u64().unwrap_or(0);
    usize::try_from(cut).unwrap_or(usize::MAX)
}

/// The body of the panel a session says whole, a line each as it
/// was written, less what a terminal would act on and what trails
/// a line, with how many of its lines aren't here: those past the
/// most read and those its session cut. None where it says no body
/// of lines.
fn body(panel: &Value) -> Option<(Vec<String>, usize)> {
    let said = panel["body"].as_array()?;
    let line = |said: &Value| Some(one_line(said.as_str()?).trim_end().to_owned());
    let lines: Option<Vec<String>> = said.iter().map(line).collect();
    let mut lines = lines?;
    let unread = lines.len().saturating_sub(BODY_MOST);
    lines.truncate(BODY_MOST);
    Some((lines, unread.saturating_add(left_out(panel))))
}

/// Whether the approval that carries `ask` only shows him
/// something, as its session's harness tells one that does: it
/// offers the one answer that it was seen, and takes no words.
fn shows(ask: &Value) -> bool {
    let offered = ask["choices"].as_array().map(Vec::as_slice);
    let seen = matches!(offered, Some([only]) if only["value"] == answer::SEEN);
    seen && ask["allowOther"] != Value::Bool(true)
}

/// The question the session `session` asks him, where it is one
/// answered from here: a want of the kind a session's own question
/// is, or an approval that asks, carrying answers to pick from,
/// that the list of looks takes none of and something here names
/// to its session. `cell` is the
/// address and the name of that session's cell, and `now` is in
/// seconds since 1970. A session only heard of here asks none: no
/// answer of it is taken from here (elsewhere.rs).
fn of(session: &Value, now: i64, (address, by): (String, String)) -> Option<Look> {
    let wants = &session["wants"];
    let ask = &wants["ask"];
    let heard = super::elsewhere::machine(session).is_some();
    let approves = wants["kind"] == APPROVAL && !shows(ask);
    let asks = wants["kind"] == QUESTION || approves;
    if !asks || super::pointed(session).is_some() || heard {
        return None;
    }
    let choices = choices(ask)?;
    let names = match answer::wanted(wants)? {
        (Names::Want(want), raised) if approves => (Names::Approval(want), raised),
        named => named,
    };
    let panel = &wants["panel"];
    let titled = panel["title"]
        .as_str()
        .map(|title| one_line(title).trim().to_owned());
    let said = one_line(wants["said"].as_str()?).trim().to_owned();
    let title = titled.filter(|title| !title.is_empty()).unwrap_or(said);
    let asked = wants["asked"].as_str().unwrap_or("");
    let whole = asked.chars().count() <= ASKED_MOST;
    let lines = asked.lines().filter(|_| whole);
    let worded = lines.map(|said| one_line(said).trim().to_owned());
    let worded = worded.filter(|said| !said.is_empty() && *said != title);
    let (told, left) = body(panel).unwrap_or_else(|| (worded.collect(), 0));
    let mut offers = Offers {
        choices,
        words: ask["allowOther"] == Value::Bool(true),
        act: Some(GOES.to_owned()),
        told,
        names: Some(names),
        left,
        back: None,
    };
    // Said last under what it tells, so no answer is picked over a
    // body he takes for whole.
    offers.told.extend(offers.cut());
    let at = cells::instant(wants["since"].as_str().unwrap_or(""));
    let waited = at.as_deref().and_then(|at| cells::waited(at, now));
    (!title.is_empty()).then(|| Look {
        key: keyed(session["key"].as_str().unwrap_or(&address)),
        address: Some(address),
        by,
        kind: Kind::Asked,
        target: String::new(),
        whole: None,
        text: None,
        cut: false,
        asks: true,
        offers: Box::new(offers),
        answer: None,
        ago: waited.unwrap_or_default(),
        at,
        title,
    })
}

/// The questions the node's `sessions` ask him that are answered
/// from here, in the node's order: `cell` says the address and the
/// name of the cell of a session, by its id, and a session the
/// node holds no cell for asks none here, there being nobody to
/// tell.
pub fn among(
    sessions: &[Value],
    now: i64,
    cell: impl Fn(&str) -> Option<(String, String)>,
) -> Vec<Look> {
    let asked = |session: &Value| {
        let id = session["key"].as_str()?.strip_prefix("session:")?;
        of(session, now, cell(id)?)
    };
    sessions.iter().filter_map(asked).collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::looks::tests::cut_to;

    /// A session that asks one question, as the node lists one.
    fn asking(ask: &Value) -> Value {
        json!({"key": "session:s1", "wants": {"kind": "question",
            "since": "2026-12-14T01:00:00.250Z", "said": "Run it now?",
            "asked": "Run it now?\n\nThe build is green.\nIt takes ten minutes.", "ask": ask}})
    }

    fn cell() -> (String, String) {
        ("MIRROR".to_owned(), "The Mirror Builds".to_owned())
    }

    /// Half past 01:02 on 14 December 2026, in seconds since 1970.
    const NOW: i64 = 1_797_210_150;

    #[test]
    fn a_question_with_answers_is_read_with_each_in_order_and_named_to_its_session() {
        let ask = json!({"choices": [
            {"value": "yes", "label": "Yes", "description": "It runs at once."},
            {"value": "no", "label": "No"},
            {"value": "later"},
        ], "recommended": "no", "allowOther": true, "raised": 2});
        let look = of(&asking(&ask), NOW, cell()).expect("it asks a question");
        assert_eq!(look.title, "Run it now?", "what the float is titled by");
        assert_eq!(look.kind, Kind::Asked, "what it is");
        assert_eq!(look.key, "ask:session:s1", "what tells it from a look");
        assert_eq!(look.address.as_deref(), Some("MIRROR"), "whose it is");
        assert_eq!(look.by, "The Mirror Builds", "what its cell is called");
        assert_eq!(look.ago, "2 min", "how long it has waited");
        let read: Vec<_> = look.offers.choices.iter().collect();
        let said = |nth: usize| {
            let choice = read[nth];
            (
                choice.value.as_str(),
                choice.label.as_str(),
                choice.follows.as_deref(),
            )
        };
        assert_eq!(read.len(), 3, "each answer is a row");
        assert_eq!(
            said(0),
            ("yes", "Yes", Some("It runs at once.")),
            "the first"
        );
        assert_eq!(
            said(1),
            ("no", "No", Some("Recommended.")),
            "the one recommended"
        );
        assert_eq!(said(2), ("later", "later", None), "one that says no label");
        assert!(look.offers.words, "it takes his words too");
        let told = ["The build is green.", "It takes ten minutes."];
        assert_eq!(look.offers.told, told, "its whole wording, less its title");
        let names = Names::Want("question@2026-12-14T01:00:00.250Z".to_owned());
        assert_eq!(
            look.offers.names,
            Some((names, Some(2))),
            "what an answer names"
        );
        assert!(answer::offered(&look), "its answers are picked from here");
        let goes = look.offers.act.as_deref();
        assert_eq!(goes, Some("go to its cell"), "what its first row does");
        assert_eq!(look.answer, None, "having seen it answers nothing");
    }

    #[test]
    fn a_panel_its_session_says_whole_is_told_line_by_line_under_its_title() {
        let ask = json!({"choices": [{"value": "yes"}, {"value": "no"}]});
        let mut session = asking(&ask);
        let coloured = "\u{1b}[31mred";
        let body = [
            "The tree is clean.",
            "",
            "It takes ten minutes.  ",
            coloured,
        ];
        session["wants"]["panel"] = json!({"title": " Run the build? ", "body": body});
        let look = of(&session, NOW, cell()).expect("it asks a question");
        assert_eq!(look.title, "Run the build?", "the panel's own title");
        // Each line as it was written, an empty one kept as the
        // break it is; nothing a terminal would act on is kept.
        let told = ["The tree is clean.", "", "It takes ten minutes.", "[31mred"];
        assert_eq!(look.offers.told, told, "its body, a line each");
        // One cut short says by how much, after what it kept.
        session["wants"]["panel"]["cut"] = json!(3);
        let look = of(&session, NOW, cell()).expect("it asks a question");
        let last = look.offers.told.last().map(String::as_str);
        assert_eq!(last, Some("3 more lines were cut from this"), "how much");
        assert_eq!(look.offers.told.len(), 5, "what it kept, and that");
        // A panel that names no title is titled by what it asks, and
        // one that says no body of lines is the question as worded.
        session["wants"]["panel"] = json!({"body": ["The tree is clean."]});
        let look = of(&session, NOW, cell()).expect("it asks a question");
        assert_eq!(look.title, "Run it now?", "what it asks, no title said");
        assert_eq!(look.offers.told, ["The tree is clean."], "its one line");
        for unsaid in [json!({}), json!({"body": "The tree"}), json!({"body": [7]})] {
            session["wants"]["panel"] = unsaid;
            let look = of(&session, NOW, cell()).expect("it asks a question");
            let worded = ["The build is green.", "It takes ten minutes."];
            assert_eq!(look.offers.told, worded, "the question as worded");
        }
    }

    #[test]
    fn a_panel_cut_by_one_line_says_one_and_a_blank_title_is_what_it_asks() {
        let mut session = asking(&json!({"choices": [{"value": "yes"}]}));
        let body = ["The tree is clean."];
        session["wants"]["panel"] = json!({"title": " \n ", "body": body, "cut": 1});
        let look = of(&session, NOW, cell()).expect("it asks a question");
        assert_eq!(look.title, "Run it now?", "what it asks, its title blank");
        let told = ["The tree is clean.", "1 more line was cut from this"];
        assert_eq!(look.offers.told, told, "one line, said as one");
    }

    #[test]
    fn a_panel_s_body_past_what_is_read_is_cut_and_says_so() {
        let ask = json!({"choices": [{"value": "yes"}]});
        let mut session = asking(&ask);
        let lines: Vec<String> = (0..2_040).map(|nth| format!("line {nth}")).collect();
        session["wants"]["panel"] = json!({"body": lines, "cut": 2});
        let look = of(&session, NOW, cell()).expect("it asks a question");
        let told = &look.offers.told;
        assert_eq!(told.len(), 2_001, "the most lines, and how many more");
        assert_eq!(told[1_999], "line 1999", "the last kept");
        let last = told.last().map(String::as_str);
        let more = Some("42 more lines were cut from this");
        assert_eq!(last, more, "both cuts in one");
    }

    #[test]
    fn a_recommended_answer_that_says_what_follows_says_both() {
        let ask = json!({"choices": [{"value": "yes", "description": "It runs at once."}],
            "recommended": "yes"});
        let look = of(&asking(&ask), NOW, cell()).expect("it asks a question");
        let follows = look.offers.choices[0].follows.as_deref();
        assert_eq!(
            follows,
            Some("Recommended. It runs at once."),
            "what follows it"
        );
        assert!(!look.offers.words, "it takes no words unless it says so");
    }

    #[test]
    fn a_want_that_is_no_question_with_answers_to_pick_is_none() {
        let picks = json!({"choices": [{"value": "yes"}, {"value": "no"}]});
        let none = |session: &Value, why: &str| {
            assert_eq!(of(session, NOW, cell()), None, "{why}");
        };
        // A reply that ended on a question, and an ask of several:
        // the kind with no choices.
        none(&asking(&Value::Null), "a question that carries no ask");
        none(&asking(&json!({"choices": []})), "one that offers nothing");
        // An approval that offers only that it was seen shows a
        // look, and one with no choices is answered in its cell.
        let mut shown = asking(&json!({"choices": [{"value": "seen", "label": "Seen"}]}));
        shown["wants"]["kind"] = json!("approval");
        none(&shown, "an approval that only shows him something");
        let mut bare = asking(&Value::Null);
        bare["wants"]["kind"] = json!("approval");
        none(&bare, "an approval that carries no ask");
        let mut blocked = asking(&picks);
        blocked["wants"]["kind"] = json!("blocked");
        none(&blocked, "a session that is blocked");
        // A look is listed among the looks, and answered there.
        let look = json!({"title": "The plan", "target": "https://tern.example/plan"});
        let pointing = json!({"choices": [{"value": "yes"}], "look": look});
        none(&asking(&pointing), "a question that points at a look");
        // An answer that says no value picks nothing.
        let valueless = json!({"choices": [{"value": "yes"}, {"label": "No"}]});
        none(&asking(&valueless), "one with an answer that says no value");
        let many: Vec<Value> = (0..17)
            .map(|nth| json!({"value": format!("v{nth}")}))
            .collect();
        none(
            &asking(&json!({"choices": many})),
            "one that offers more than are listed",
        );
        // Nothing names it to its session.
        let mut unnamed = asking(&picks);
        unnamed["wants"]["since"] = json!("yesterday");
        none(&unnamed, "one whose start can't be read");
        let mut untitled = asking(&picks);
        untitled["wants"]["said"] = json!("  ");
        none(&untitled, "one that says nothing");
    }

    #[test]
    fn an_approval_with_answers_is_read_as_a_question_is_and_named_as_an_approval() {
        let ask = json!({"choices": [
            {"value": "yes-1f0c", "label": "Push It", "description": "It is done at once."},
            {"value": "no-1f0c", "label": "Leave It"},
        ], "raised": 4});
        let mut session = asking(&ask);
        session["wants"]["kind"] = json!("approval");
        session["wants"]["panel"] = json!({"title": "Allow bash?", "body": ["git push"]});
        let look = of(&session, NOW, cell()).expect("it asks for a yes or a no");
        assert_eq!(look.kind, Kind::Asked, "listed where a question is");
        assert_eq!(look.title, "Allow bash?", "its panel's title");
        assert_eq!(look.offers.told, ["git push"], "its panel's body");
        let labels: Vec<_> = look.offers.choices.iter().map(|one| &one.label).collect();
        assert_eq!(labels, ["Push It", "Leave It"], "each answer, in order");
        let names = Names::Approval("approval@2026-12-14T01:00:00.250Z".to_owned());
        assert_eq!(
            look.offers.names,
            Some((names, Some(4))),
            "what an answer names"
        );
        assert!(answer::offered(&look), "its answers are picked from here");
        // One that offers that it was seen among other answers, or
        // takes his words beside it, asks: only the harness's own
        // shape of a look shown is none.
        for asks in [
            json!({"choices": [{"value": "seen"}, {"value": "no"}]}),
            json!({"choices": [{"value": "seen"}], "allowOther": true}),
            json!({"choices": [{"value": "Seen"}]}),
        ] {
            session["wants"]["ask"] = asks.clone();
            assert!(of(&session, NOW, cell()).is_some(), "{asks} asks");
        }
    }

    #[test]
    fn a_question_worded_as_a_look_is_none_though_no_look_is_said_with_it() {
        // A node keeps the answers a want offers and never the look
        // it stands for, so its wording is all that says it is one.
        let picks = json!({"choices": [{"value": "yes"}, {"value": "no"}]});
        let worded = |said: &str, asked: &str| {
            let mut session = asking(&picks);
            session["wants"]["said"] = json!(said);
            session["wants"]["asked"] = json!(asked);
            of(&session, NOW, cell()).map(|look| look.title)
        };
        let opens = "It is drawn.\nOpen: https://tern.example/plan";
        assert_eq!(
            worded("Look: The plan", opens),
            None,
            "a question worded as a look"
        );
        // Either half alone words no look.
        assert_eq!(
            worded("Look: The plan", "It is drawn.").as_deref(),
            Some("Look: The plan"),
            "one that only opens as a look's line does"
        );
        assert_eq!(
            worded("Run it now?", opens).as_deref(),
            Some("Run it now?"),
            "one that only ends on what opens"
        );
    }

    #[test]
    fn a_question_worded_as_a_look_is_listed_once_by_the_list_that_takes_it() {
        let picks = json!({"choices": [{"value": "yes"}, {"value": "no"}]});
        let listed = |asked: &str| {
            let mut session = asking(&picks);
            session["wants"]["said"] = json!("Look: The plan");
            session["wants"]["asked"] = json!(asked);
            let looks = crate::looks::among(&[session.clone()], NOW, |_| Some(cell()));
            let asks = of(&session, NOW, cell());
            let titled = |look: &Look| look.title.clone();
            (
                looks.iter().map(titled).collect(),
                asks.map(|ask| ask.title),
            )
        };
        // One the list of looks takes stands there with its answers.
        let (looks, asks): (Vec<String>, _) = listed("Drawn.\nOpen: https://tern.example/plan");
        assert_eq!(
            (looks, asks),
            (vec!["The plan".to_owned()], None),
            "a question worded as a look on the web"
        );
        // One it takes none of is still a question, or it would be
        // listed nowhere: wording alone names a look on the web.
        let (looks, asks): (Vec<String>, _) = listed("Drawn.\nOpen: the plan on his desk");
        assert_eq!(
            (looks, asks.as_deref()),
            (vec![], Some("Look: The plan")),
            "a question worded as a look that opens nothing"
        );
    }

    #[test]
    fn a_question_whose_cell_is_gone_says_so_and_is_handed_to_no_opener() {
        let ask = json!({"choices": [{"value": "yes"}]});
        let look = of(&asking(&ask), NOW, cell()).expect("it asks a question");
        let gone = "nothing to go to: the cell that asks is gone";
        assert_eq!(crate::looks::said(&look), gone, "what the line says");
        assert_eq!(crate::looks::opens(&look), None, "what an opener is handed");
    }

    #[test]
    fn a_question_worded_at_more_length_than_the_harness_holds_says_its_title_alone() {
        let mut long = asking(&json!({"choices": [{"value": "yes"}]}));
        long["wants"]["asked"] = json!("a".repeat(4_001));
        let look = of(&long, NOW, cell()).expect("it asks a question");
        assert_eq!(
            look.offers.told, [""; 0],
            "none of a wording too long to be its"
        );
    }

    #[test]
    fn each_session_s_question_is_read_where_the_node_holds_its_cell() {
        let picks = json!({"choices": [{"value": "yes"}]});
        let mut other = asking(&picks);
        other["key"] = json!("session:s2");
        let unkeyed = json!({"wants": asking(&picks)["wants"]});
        let held = |id: &str| (id == "s1").then(cell);
        let read = among(&[other, asking(&picks), unkeyed], NOW, held);
        let keys: Vec<&str> = read.iter().map(|look| look.key.as_str()).collect();
        assert_eq!(keys, ["ask:session:s1"], "one, of the cell the node holds");
    }

    #[test]
    fn a_question_is_read_whole_from_the_fields_the_node_is_asked_for() {
        let ask = json!({"choices": [{"value": "yes", "label": "Yes", "description": "It runs."}],
            "recommended": "yes", "allowOther": true, "raised": 2});
        let whole = asking(&ask);
        let cut = cut_to(&whole, &crate::node::LINES);
        let read = of(&whole, NOW, cell());
        assert!(read.is_some(), "it asks a question");
        assert_eq!(
            of(&cut, NOW, cell()),
            read,
            "a field it reads isn't asked for"
        );
    }

    #[test]
    fn a_panel_is_read_whole_from_the_fields_the_node_is_asked_for() {
        let mut whole = asking(&json!({"choices": [{"value": "yes"}]}));
        let body = ["The tree is clean."];
        whole["wants"]["panel"] = json!({"title": "Run the build?", "body": body, "cut": 1});
        let cut = cut_to(&whole, &crate::node::LINES);
        let read = of(&cut, NOW, cell()).expect("it asks a question");
        assert_eq!(read.title, "Run the build?", "its title isn't asked for");
        assert_eq!(
            read.offers.told.len(),
            2,
            "its body and cut aren't asked for"
        );
    }

    #[test]
    fn a_panel_s_look_says_how_many_lines_aren_t_here() {
        let mut session = asking(&json!({"choices": [{"value": "yes"}]}));
        session["wants"]["panel"] = json!({"body": ["The tree is clean."]});
        let left = |session: &Value| {
            let look = of(session, NOW, cell()).expect("it asks a question");
            look.offers.left
        };
        assert_eq!(left(&session), 0, "told whole");
        session["wants"]["panel"]["cut"] = json!(3);
        assert_eq!(left(&session), 3, "what its session left out");
        let lines: Vec<String> = (0..2_040).map(|nth| format!("line {nth}")).collect();
        session["wants"]["panel"] = json!({"body": lines, "cut": 2});
        assert_eq!(left(&session), 42, "with what is past the most read");
        // A question that says no panel left nothing out.
        session["wants"]["panel"] = json!(null);
        assert_eq!(left(&session), 0, "no panel said");
    }
}
