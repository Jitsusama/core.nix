//! What a look offers him beyond having been seen, and what its
//! session says of it: the answers he could pick from and what
//! follows each, whether it takes words of his own, what happened,
//! why that matters to him, and what opening it is called. A want
//! says them as any want does (`ask.choices`, `ask.allowOther`,
//! and the lines of `asked` over the one that says what opens); a
//! presence says them of each look that stands (`choices`, `words`,
//! `happened`, `matters`, `act`).
//!
//! They're read so the list says what a look asks of him and why,
//! and he need not go to its cell, or remember, to find out what
//! it was about. Nothing here answers one: a pick of his, and
//! words of his own to a question, are sent by what it's named by
//! here (answer.rs).

use serde_json::Value;
use terminal_kit::layout::one_line;

use super::answer::{self, Named};
use super::{Kind, Look};

/// The most answers a look offers, as the harness holds them and his
/// launcher lists them: a look that says more is read no further.
const MOST: usize = 4;

/// The most lines a session says of a look: what happened, and why
/// it matters to him.
const TOLD_MOST: usize = 2;

/// The one answer of a look that asks only to be seen, as the
/// harness says it: no pick of his. Its label is what opening the
/// look is called, and `Seen` where its session called it nothing.
const SEEN: &str = "seen";
const UNCALLED: &str = "Seen";

/// What the last line of a want's whole ask opens with: what the
/// look opens, which the look's own target says already.
const OPENS: &str = "Open: ";

/// One answer a look offers him.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    /// What its session is told where he picks it, letter for
    /// letter as the session said it.
    pub value: String,
    /// What it reads as, on one line.
    pub label: String,
    /// What follows once he picks it, where its session says.
    pub follows: Option<String>,
}

/// What the first row of a look's own list reads: what Return did
/// with the look before it listed its answers.
const OPEN_IT: &str = "Open it";

/// What it reads where the list is a session's own question's
/// (asked.rs) or a to-do's (todos.rs): nothing of one opens, and
/// Return there goes to the cell that asks or waits.
const GO_TO_IT: &str = "Go to its cell";

/// One row of a look's own list, a level in from the looks: what
/// Return does with the look there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    /// The look as it was when he went in to it, which is the one
    /// he read and the one a pick of his is of.
    pub look: Look,
    /// Which of its choices the row is; none on the row that opens
    /// it.
    pub pick: Option<usize>,
}

impl Offer {
    /// What the row reads: the choice's label, or that it opens the
    /// look, or goes to the cell of a question or a to-do.
    pub fn says(&self) -> &str {
        let choice = self.pick.and_then(|nth| self.look.offers.choices.get(nth));
        let first = match self.look.kind {
            Kind::Asked | Kind::ToDo => GO_TO_IT,
            _ => OPEN_IT,
        };
        choice.map_or(first, |choice| &choice.label)
    }
}

/// The rows of a look's own list that answer what's typed, whatever
/// the case: the row that opens it first, so a Return pressed twice
/// on its row in the list of looks answers nothing, and under it
/// each choice in the look's own order.
pub fn listed(look: &Look, typed: &str) -> Vec<Offer> {
    let picks = (0..look.offers.choices.len()).map(Some);
    let rows = std::iter::once(None).chain(picks).map(|pick| Offer {
        look: look.clone(),
        pick,
    });
    let answers = |row: &Offer| {
        let says = row.says().to_lowercase();
        let mut typed = typed.split_whitespace();
        typed.all(|word| says.contains(&word.to_lowercase()))
    };
    rows.filter(answers).collect()
}

/// What a look offers and what its session says of it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Offers {
    /// The answers he could pick from, in the look's own order;
    /// none where having been seen is all it offers.
    pub choices: Vec<Choice>,
    /// Whether it takes words of his own.
    pub words: bool,
    /// What its session calls opening it, where it calls it
    /// something.
    pub act: Option<String>,
    /// What its session says happened and why it matters to him, a
    /// line each, as far as it says them.
    pub told: Vec<String>,
    /// What an answer of his names it by to its session, and at
    /// which raising; none where nothing here names it.
    pub names: Option<Named>,
    /// How many lines of what it tells aren't here, its session
    /// having left them out or said more than is read; none where
    /// it is told whole.
    pub left: usize,
    /// What the window says of an answer of his that it is back
    /// after: said over what its session tells, and no word of its
    /// session's, so no part of what he read (answer.rs, `read`).
    pub back: Option<String>,
}

impl Offers {
    /// What says how many lines of what it tells aren't here: last
    /// under what it tells, and before a pick of his on the row
    /// that says what Return does. Nothing where it is told whole.
    pub fn cut(&self) -> Option<String> {
        match self.left {
            0 => None,
            1 => Some("1 more line was cut from this".to_owned()),
            more => Some(format!("{more} more lines were cut from this")),
        }
    }
}

fn line(said: &Value) -> String {
    one_line(said.as_str().unwrap_or("")).trim().to_owned()
}

/// A line where it says something.
fn worded(said: &Value) -> Option<String> {
    Some(line(said)).filter(|said| !said.is_empty())
}

/// The answers a list of choices says, as far as the most offered.
/// A want's choice may say no label and a presence's no value: each
/// stands for the other, as his launcher has them, and one that
/// says neither is none.
fn choices(said: &Value) -> Vec<Choice> {
    let choice = |said: &Value| {
        let whole = |field: &str| said[field].as_str().filter(|said| !said.is_empty());
        let value = whole("value").or_else(|| whole("label"))?;
        let label = worded(&said["label"]);
        let label = label.unwrap_or_else(|| one_line(value).trim().to_owned());
        (!label.is_empty()).then(|| Choice {
            value: value.to_owned(),
            label,
            follows: worded(&said["description"]),
        })
    };
    let said = said.as_array().into_iter().flatten();
    said.take(MOST).filter_map(choice).collect()
}

/// What a session's want offers of its look. Having seen it is no
/// pick, so a want that offers that alone offers no choice.
pub(super) fn wanted(wants: &Value) -> Offers {
    let mut choices = choices(&wants["ask"]["choices"]);
    let mut act = None;
    if matches!(choices.as_slice(), [only] if only.value == SEEN) {
        act = choices.pop().map(|seen| seen.label);
    }
    let asked = wants["asked"].as_str().unwrap_or("");
    let mut lines: Vec<&str> = asked.lines().collect();
    // Only an ask that ends in what opens is a look's, laid as the
    // harness lays one: any other's lines aren't known to be these.
    let laid = lines.pop().is_some_and(|last| last.starts_with(OPENS));
    let lines = lines.into_iter().filter(|_| laid);
    let told = lines.map(|said| one_line(said).trim().to_owned());
    Offers {
        choices,
        words: wants["ask"]["allowOther"] == Value::Bool(true),
        act: act.filter(|act| act != UNCALLED),
        told: told
            .filter(|said| !said.is_empty())
            .take(TOLD_MOST)
            .collect(),
        names: answer::wanted(wants),
        left: 0,
        back: None,
    }
}

/// What a look a presence says stands offers, as it is `given`
/// there.
pub(super) fn stood(given: &Value) -> Offers {
    let told = [&given["happened"], &given["matters"]].map(line);
    Offers {
        choices: choices(&given["choices"]),
        words: given["words"] == Value::Bool(true),
        act: worded(&given["act"]),
        told: told.into_iter().filter(|said| !said.is_empty()).collect(),
        names: answer::standing(given),
        left: 0,
        back: None,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn choice(value: &str, label: &str) -> Choice {
        Choice {
            value: value.to_owned(),
            label: label.to_owned(),
            follows: None,
        }
    }

    fn followed(value: &str, label: &str, follows: &str) -> Choice {
        Choice {
            follows: Some(follows.to_owned()),
            ..choice(value, label)
        }
    }

    #[test]
    fn a_want_offers_its_choices_in_order_and_says_what_happened_and_why() {
        let asked = "The bar keeps the branch at narrow widths.\n\nAt 76 columns it \
                     showed the folder alone.\nOpen: https://tern.example/bar";
        let wants = json!({"asked": asked, "ask": {"choices": [
            {"value": "Keep It", "label": "Keep It", "description": "It stays."},
            {"value": "roll-back"},
            {"label": "said by no value"},
            {"value": "", "label": ""},
        ]}});
        let offers = wanted(&wants);
        let picks = [
            followed("Keep It", "Keep It", "It stays."),
            choice("roll-back", "roll-back"),
            choice("said by no value", "said by no value"),
        ];
        assert_eq!(offers.choices, picks);
        assert!(!offers.words, "a want that says nothing of words took them");
        let told = [
            "The bar keeps the branch at narrow widths.",
            "At 76 columns it showed the folder alone.",
        ];
        assert_eq!(offers.told, told);
    }

    #[test]
    fn a_want_that_asks_only_to_be_seen_offers_no_choice() {
        let seen =
            |label: &str| wanted(&json!({"ask": {"choices": [{"value": "seen", "label": label}]}}));
        // Its label is what opening the look is called, where its
        // session called it something.
        let called = Offers {
            act: Some("Review It".to_owned()),
            ..Offers::default()
        };
        assert_eq!(seen("Review It"), called);
        assert_eq!(seen("Seen"), Offers::default());
        // Beside another answer it is one of them.
        let more = json!({"ask": {"allowOther": true, "choices": [
            {"value": "seen", "label": "Seen"}, {"value": "later", "label": "Later"}]}});
        let picks = [choice("seen", "Seen"), choice("later", "Later")];
        assert_eq!(wanted(&more).choices, picks);
        assert!(
            wanted(&more).words,
            "a want that takes his words didn't say so"
        );
    }

    #[test]
    fn no_more_than_the_most_offered_is_read_and_each_on_one_line() {
        let many: Vec<Value> = (1..=6)
            .map(|nth| json!({"label": format!("L{nth}")}))
            .collect();
        let labels = |offers: Offers| {
            let labels = offers.choices.into_iter().map(|choice| choice.label);
            labels.collect::<Vec<String>>()
        };
        let most = ["L1", "L2", "L3", "L4"];
        assert_eq!(labels(stood(&json!({"choices": many}))), most);
        assert_eq!(labels(wanted(&json!({"ask": {"choices": many}}))), most);
        // A label is drawn on one line; the value goes as it was said.
        let broken = json!({"choices": [{"value": "a\nb", "label": " Keep\nIt "}]});
        assert_eq!(stood(&broken).choices, [choice("a\nb", "Keep It")]);
        // Lines of an ask that doesn't end in what opens are no
        // look's, and no more than two are what happened and why.
        let unlaid = json!({"asked": "Which rooms?\nSay which."});
        assert_eq!(wanted(&unlaid).told, [""; 0]);
        let long = json!({"asked": "one\ntwo\nthree\nOpen: /work/plan.md"});
        assert_eq!(wanted(&long).told, ["one", "two"]);
    }

    #[test]
    fn a_presence_s_look_offers_its_choices_its_words_and_what_it_says_of_itself() {
        let given = json!({"happened": " The mirror\nrebuilt. ", "matters": "It was stale.",
            "words": true, "act": "Try the Bar",
            "choices": [{"label": "Keep It", "description": "It stays\nas it is."},
            {"value": "drop", "label": "Drop It"}]});
        let offers = stood(&given);
        let kept = followed("Keep It", "Keep It", "It stays as it is.");
        assert_eq!(offers.choices, [kept, choice("drop", "Drop It")]);
        assert!(offers.words, "a look that takes his words didn't say so");
        assert_eq!(offers.act.as_deref(), Some("Try the Bar"));
        assert_eq!(offers.told, ["The mirror rebuilt.", "It was stale."]);
        // One that says none of them offers nothing, whatever it
        // says in their place.
        let none = json!({"choices": "all", "words": "yes", "matters": 3, "act": ["x"]});
        assert_eq!(stood(&none), Offers::default());
        assert_eq!(stood(&json!({})), Offers::default());
    }
}
