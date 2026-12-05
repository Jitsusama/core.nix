//! His pains still open, as the launcher's Asked For shows them
//! (axes/asked.rs): each as he said it, with the seat that answers for it
//! and the fix its owner named. It reads the misses ledger by the hour's
//! own rule of what is open, so no pain is open in one place and closed
//! in the other, and takes what only the hour can see, whether a named
//! fix has merged and runs here, from the open misses the hour last kept
//! rather than walking a repository on each read.

use std::collections::BTreeMap;

use jiff::Timestamp;
use serde_json::Value;

use super::{closed, first_owner, left_unfixed, lines, named_as};

/// One pain of his still open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pain {
    /// What he said, on one line; where the ledger kept none of his
    /// words, what went wrong.
    pub words: String,
    /// What went wrong, as its owner put it, or nothing where none has.
    pub what: String,
    /// The seat that answers for it, by address, or none named.
    pub owner: String,
    /// When he said it, in seconds.
    pub at: Option<i64>,
    /// The check its owner named as its fix, which doesn't yet run here.
    pub fix: Option<String>,
    /// Why the hour holds it open though its fix merged, in its words.
    pub held: Option<String>,
}

/// The pains in `text`, the misses ledger, still open, oldest first.
/// `listed` is the open misses the hour last kept, as its card lines
/// them, or none where it kept nothing that reads. A pain with no fix
/// named is open by the ledger alone. One with a fix named is open only
/// while the hour still lists it: the hour drops it once that fix has
/// merged and runs here, and says so on its card. With nothing kept to
/// read, every such pain stays, as nothing says its fix runs.
#[must_use]
pub fn asked(text: &str, listed: Option<&[String]>) -> Vec<Pain> {
    let listed = listed.map(notes);
    lines(text)
        .filter(|miss| !left_unfixed(miss) && !closed(miss))
        .filter_map(|miss| {
            let owner = first_owner(miss["owner"].as_str().unwrap_or_default());
            let fix = said(&miss["check"]);
            let named = (named_as(&miss).to_owned(), owner);
            let line = listed.as_ref().map(|open| open.get(&named));
            if fix.is_some() && line == Some(None) {
                return None;
            }
            let what = said(&miss["what"]).unwrap_or_default();
            Some(Pain {
                words: said(&miss["words"]).unwrap_or_else(|| what.clone()),
                what,
                at: miss["at"]
                    .as_str()
                    .and_then(|at| at.parse::<Timestamp>().ok())
                    .map(Timestamp::as_second),
                fix,
                held: line.flatten().filter(|note| !note.is_empty()).cloned(),
                owner: named.1,
            })
        })
        .collect()
}

/// What `value` says on one line, or none where it holds no words.
fn said(value: &Value) -> Option<String> {
    let words = value.as_str()?.split_whitespace().collect::<Vec<_>>();
    (!words.is_empty()).then(|| words.join(" "))
}

/// Each of the hour's `open` lines by what it names and its owner, with
/// the note after them: a line is its words, then its owner, then any
/// note, which opens ", though ", as the open misses write each.
fn notes(open: &[String]) -> BTreeMap<(String, String), String> {
    open.iter()
        .map(|line| {
            let (what, rest) = line.rsplit_once(" · ").unwrap_or((line.as_str(), ""));
            let (owner, note) = rest.split_once(',').unwrap_or((rest, ""));
            let note = note.trim_start();
            let note = note.strip_prefix("though ").unwrap_or(note);
            ((what.to_owned(), owner.to_owned()), note.to_owned())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: &str = "2026-11-14T17:34:00-05:00";
    const AT_SECONDS: i64 = 1_794_695_640;

    fn ledger(lines: &[Value]) -> String {
        lines
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn open(lines: &[&str]) -> Vec<String> {
        lines.iter().map(|line| (*line).to_owned()).collect()
    }

    #[test]
    fn a_pain_is_open_until_its_owner_or_its_fix_running_here_closes_it() {
        let text = ledger(&[
            serde_json::json!({"at": AT, "words": "why is  it\nslow?", "what": "the bar lagged",
                "owner": "ABC123 (was XYZ789)"}),
            serde_json::json!({"at": AT, "words": "said none", "owner": "ABC123",
                "none": "he was reassuring", "none_at_ms": 1}),
            serde_json::json!({"at": AT, "words": "said fixed", "owner": "ABC123",
                "fixed": "a page changed", "fixed_at_ms": 1}),
            serde_json::json!({"at": AT, "words": "closed here", "owner": "ABC123",
                "heard_by": "pain-points", "closed_by": "255494bb414c"}),
            serde_json::json!({"at": "soon", "what": "no words kept", "owner": ""}),
        ]);
        assert_eq!(
            asked(&text, Some(&[])),
            [
                Pain {
                    words: "why is it slow?".to_owned(),
                    what: "the bar lagged".to_owned(),
                    owner: "ABC123".to_owned(),
                    at: Some(AT_SECONDS),
                    fix: None,
                    held: None,
                },
                Pain {
                    words: "no words kept".to_owned(),
                    what: "no words kept".to_owned(),
                    owner: String::new(),
                    at: None,
                    fix: None,
                    held: None,
                },
            ],
            "a pain said none, said fixed or closed on its fix stayed, or one open went, \
             lost its owner, kept a line break in his words or read a time that isn't one"
        );
    }

    #[test]
    fn a_pain_with_a_fix_named_is_open_while_the_hour_still_lists_it() {
        let named = |what: &str, owner: &str| {
            serde_json::json!({"at": AT, "words": "w", "what": what, "owner": owner,
                "check": " core #1's  red case "})
        };
        let text = ledger(&[
            named("unmerged", "ABC123"),
            named("merged, not live", "ABC123"),
            named("fixed and live", "ABC123"),
            named("unmerged", "XYZ789"),
        ]);
        let listed = open(&[
            "unmerged · ABC123",
            "merged, not live · ABC123, though its check core #1 merged, but a switch waits",
        ]);
        let of = |pains: &[Pain]| -> Vec<(String, String, Option<String>)> {
            pains
                .iter()
                .map(|p| (p.what.clone(), p.owner.clone(), p.held.clone()))
                .collect()
        };
        let pain = |what: &str, owner: &str, held: Option<&str>| {
            (what.to_owned(), owner.to_owned(), held.map(str::to_owned))
        };
        let held = Some("its check core #1 merged, but a switch waits");
        assert_eq!(
            of(&asked(&text, Some(&listed))),
            [
                pain("unmerged", "ABC123", None),
                pain("merged, not live", "ABC123", held),
            ],
            "a pain whose fix the hour no longer lists stayed, another owner's in the same \
             words was taken for it, or the hour's reason for holding one was lost"
        );
        assert_eq!(
            asked(&text, Some(&listed))[0].fix.as_deref(),
            Some("core #1's red case"),
            "the fix named wasn't given on one line"
        );
        assert_eq!(
            asked(&text, None).len(),
            4,
            "with nothing kept by the hour, a pain with a fix named was taken as fixed"
        );
    }
}
