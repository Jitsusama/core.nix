//! The parts an ask says apart from its line and its whole text: what
//! led to it, the options its session listed, the one it would choose
//! and what it holds up, as the harness lifts them into `parts` on a
//! want (its `want-parts.ts`). The launcher's card for an ask says each
//! in its own place, and could say none while a want's record left them
//! out: the record was made of the line, the whole ask and the answers
//! alone, so every card said its session's own work was held up and
//! none drew the options (a VM case through a real presence,
//! 2026-12-16).

use serde_json::{Map, Value, json};

/// Each part served and the most letters of it, as the harness holds
/// them (`PART_CHARS`, and `OPTIONS_CHARS` for the options). A presence
/// is another program's writing, so the bounds are held here too, and
/// a part of any other name is served to no reader.
const PARTS: [(&str, usize); 4] = [
    ("ledTo", 300),
    ("options", 600),
    ("recommended", 300),
    ("holdsUp", 300),
];

/// The mark a part cut short ends on, as the harness ends one.
const ELLIPSIS: char = '\u{2026}';

/// The parts `wants` says, each on one line as the kit holds words from
/// outside to one, cut to its most with the mark of a cut; or nothing
/// where it says none. A part that is no string, says nothing, or is a
/// payload no reader is served (`unserved`) is left out.
///
/// They are no part of an ask's sum (`summed`): the same ask said again
/// with other parts is still the one he put off or answered, and rings
/// nothing (B3QV1X, 2026-12-16).
pub(crate) fn parts(wants: &Value) -> Option<Value> {
    let served: Map<String, Value> = PARTS
        .iter()
        .filter_map(|(part, most)| {
            let said = wants["parts"][part].as_str()?;
            let line = one_line(said, *most)?;
            Some(((*part).to_owned(), json!(line)))
        })
        .collect();
    (!served.is_empty()).then_some(Value::Object(served))
}

/// `said` on one line and no longer than `most`, the mark of a cut
/// counted in it; nothing where nothing is left of it or it is served
/// to no reader. Its length is counted as the harness and the shell
/// count one, in UTF-16 units, and a letter of two is kept whole or
/// not at all (Y2YBTS, 2026-12-16: "count the cut in the units the
/// shell reads, UTF-16, and never split a pair").
fn one_line(said: &str, most: usize) -> Option<String> {
    if super::unserved(said) {
        return None;
    }
    let spaced = terminal_kit::layout::spaced(said);
    let whole = spaced.trim();
    if whole.is_empty() {
        return None;
    }
    if whole.encode_utf16().count() <= most {
        return Some(whole.to_owned());
    }
    let mut units = 0;
    let kept: String = whole
        .chars()
        .take_while(|letter| {
            units += letter.len_utf16();
            units < most
        })
        .collect();
    Some(format!("{}{ELLIPSIS}", kept.trim_end()))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::{PutOff, asks};

    /// A session said what led to its ask, its options, the one it
    /// would choose and what it holds up, each on its own line, and the
    /// launcher's card had a place for each, but the want's record
    /// carried none of them, so no card said one (a VM case through a
    /// real presence, 2026-12-16). Each is served on one line, held to
    /// its most with the mark of a cut; one that is no string or says
    /// nothing is left out, as a part of another name is; a want with
    /// none has no `parts`; and they change nothing of its sum.
    #[test]
    fn a_want_serves_the_parts_its_session_said_apart_each_on_one_line_held_to_its_most() {
        let bare = json!({"kind": "question", "said": "which trip?",
            "since": "2026-12-16T11:00:00.000Z"});
        let mut said = bare.clone();
        said["parts"] = json!({"ledTo": " Eleven receipts\nname  two trips. ",
            "options": "word ".repeat(200), "recommended": 4, "holdsUp": " \n ",
            "urgency": "high"});
        let mut paired = bare.clone();
        paired["parts"] = json!({"holdsUp": "\u{1f9fe}".repeat(200)});
        let put_off = PutOff::default();
        let record = asks("SKIFF", &said, (&put_off, 0));
        let options = record["parts"]["options"].as_str().unwrap_or("");
        assert_eq!(
            record["parts"]["ledTo"],
            json!("Eleven receipts name two trips."),
            "a part is served on one line"
        );
        assert_eq!(
            (options.chars().count(), options.ends_with("word\u{2026}")),
            (600, true),
            "the options are held to 600 letters, the mark of a cut among them"
        );
        assert_eq!(
            record["parts"].as_object().map(serde_json::Map::len),
            Some(2),
            "a part that is no string, says nothing or has another name is left out"
        );
        let held = asks("SKIFF", &paired, (&put_off, 0));
        assert_eq!(
            held["parts"]["holdsUp"],
            json!(format!("{}\u{2026}", "\u{1f9fe}".repeat(149))),
            "its most is counted in UTF-16 units, a letter of two kept whole or not at all"
        );
        let without = asks("SKIFF", &bare, (&put_off, 0));
        assert_eq!(
            (without.get("parts"), &without["sum"]),
            (None, &record["sum"]),
            "a want with no part has no `parts`, and parts change nothing of its sum"
        );
    }
}
