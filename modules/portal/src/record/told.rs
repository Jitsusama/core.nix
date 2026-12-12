//! What peers told a session over the mesh, as the page says it: a
//! row for each message, of when it was said, who said it, as what
//! and its first words. The harness hands the model each message
//! under a sentence of its own, «Mesh message [id] (fyi) from WHO to
//! each it went to at 19:38:», and those it carried from another
//! machine begin by naming the machine. Said whole on one row, that
//! is the row: a run of them was a wall of ids and addresses, and
//! none said what its peer had said.
//!
//! One delivery may hold several messages, each under its own
//! sentence, and ends with what their kinds ask of the model that
//! reads them. Each message is a row here, and what is asked of the
//! model is none: it was never said to him.
//!
//! The sentence is the harness's to word (its mesh-workflow's
//! delivery.ts, `noted`), and nothing holds these words to it. A
//! delivery worded another way is told as nothing here, and the
//! page says it whole on one row, as it did every one before.

/// What begins the sentence a message is handed over under.
const BEGINS: &str = "Mesh message [";

/// What ends a message's id in that sentence, before its kind.
const KIND: &str = "] (";

/// What ends its kind, before who said it.
const FROM: &str = ") from ";

/// What begins each it went to, after who said it.
const TO: &str = " to ";

/// What begins when it was said.
const AT: &str = " at ";

/// What begins the name of the machine a message was carried from,
/// before its words.
const CARRIED: &str = "[said on ";

/// How what each kind of message asks of the model begins: said
/// once under a delivery's messages, for the kinds among them.
const ASKS: [&str; 5] = [
    "A hold: ",
    "A question: ",
    "A finding: ",
    "An fyi: ",
    "A pivot: ",
];

/// The rows of what the mesh delivered as `words`, a row for each
/// message: when, who, as what and what was said, its line ends
/// left for whoever cuts the row. None where the words begin with
/// no message's sentence.
pub(super) fn told(words: &str) -> Option<Vec<String>> {
    let mut rows: Vec<String> = Vec::new();
    for part in words.split("\n\n") {
        if let Some(said) = sentence(part) {
            rows.push(said);
        } else if ASKS.iter().any(|asks| part.starts_with(asks)) {
            break;
        } else {
            let row = rows.last_mut()?;
            row.push(' ');
            row.push_str(here(part));
        }
    }
    (!rows.is_empty()).then_some(rows)
}

/// The start of a message's row from the sentence it was handed
/// over under: «19:38 WHO fyi:», or with no time where the sentence
/// says none. None for a part that is no such sentence.
fn sentence(part: &str) -> Option<String> {
    let said = part.strip_prefix(BEGINS)?.strip_suffix(':')?;
    let (_, said) = said.split_once(KIND)?;
    let (kind, said) = said.split_once(FROM)?;
    let (who, went) = said.split_once(TO).unwrap_or((said, ""));
    // What follows the time is the message it answers or replaces.
    let when = went.split_once(AT).map(|(_, when)| when);
    let when = when.and_then(|when| when.split(',').next());
    let plain = !part.contains('\n') && !who.is_empty() && !kind.is_empty();
    plain.then(|| match when {
        Some(when) => format!("{when} {who} {kind}:"),
        None => format!("{who} {kind}:"),
    })
}

/// A message's words without the machine it was carried from: which
/// room a peer sits on is nothing he reads a record for.
fn here(part: &str) -> &str {
    let carried = part.strip_prefix(CARRIED);
    let said = carried.and_then(|named| named.split_once("] "));
    said.map_or(part, |(_, said)| said)
}

#[cfg(test)]
mod tests {
    use super::told;

    /// What the harness says under a delivery of an fyi alone.
    const ASKED: &str = "An fyi: context only. No reply and no action.";

    #[test]
    fn a_message_is_a_row_of_when_who_as_what_and_its_words() {
        let words = format!(
            "Mesh message [7c0ff848] (fyi) from K205V7 to @W7JUQY, #portal at 05:06, \
             answering [eeb77678]:\n\n[said on kestrel-2, a worker machine] I run it \
             now.\n\nRaw figures follow.\n\n{ASKED}"
        );
        let rows = told(&words).expect("a delivery's rows");
        assert_eq!(
            rows,
            ["05:06 K205V7 fyi: I run it now. Raw figures follow."],
            "neither its id, where it went, its machine nor what is asked of the model"
        );
    }

    #[test]
    fn each_message_of_one_delivery_is_a_row_of_its_own() {
        let words = format!(
            "Mesh message [1865e2b9] (question) from U30BT9 to @W7JUQY at 2026-12-11 \
             23:58:\n\nWhich head?\n\nMesh message [90076666] (fyi) from PUR3W9 in the \
             work realm:\n\nYour room waits.\n\nA question: answer it now. {ASKED}"
        );
        let rows = told(&words).expect("a delivery's rows");
        let read = [
            "2026-12-11 23:58 U30BT9 question: Which head?",
            "PUR3W9 in the work realm fyi: Your room waits.",
        ];
        assert_eq!(
            rows, read,
            "a day said where it isn't today's, no time where none is"
        );
    }

    #[test]
    fn words_under_no_message_s_sentence_are_told_as_nothing() {
        let hold = "The hold [2f95756a] from PUR3W9 at 05:06 is over: its sender ended it.";
        assert_eq!(told(hold), None, "another sentence of the harness's");
        let worded = "Mesh message [2f95756a] from PUR3W9:\n\nYour room waits.";
        assert_eq!(told(worded), None, "a sentence worded another way");
        let broken = "Mesh message [2f95756a] (fyi) from PUR3W9:\nYour room waits:";
        assert_eq!(told(broken), None, "a sentence that doesn't end its line");
        assert_eq!(told(ASKED), None, "what is asked, and no message over it");
    }
}
