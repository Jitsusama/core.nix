//! His pains still open, as the launcher's Asked For shows them
//! (axes/asked.rs): each as he said it, with the seat that answers for it
//! and the fix its owner named. It reads the misses ledger by the hour's
//! own rule of what is open, so no pain is open in one place and closed
//! in the other, and takes what only the hour can see, whether a named
//! fix has merged and runs here, from what the hour last kept rather than
//! walking a repository on each read: a pain leaves on the hour's word
//! that it's fixed, never on its not being listed, since one named a fix
//! or moved to another owner since the hour last kept, or any while the
//! hour is paused, is listed nowhere yet (#8227's round, F1, F9, F16,
//! F21). The hour's word is of two kinds: the misses it told him are
//! fixed as each left its open ones, and those it holds [`caught`], whose
//! checks ran before any hour listed them open, so it never told them.

use std::collections::{BTreeMap, BTreeSet};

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

/// What the hour last kept of his misses: those `open`, as its card lines
/// them, those it `told` him are fixed, by their words, and those it
/// holds `caught` by a check that runs here, as [`caught`] names them.
#[derive(Debug, Clone, Copy)]
pub struct Seen<'a> {
    pub open: &'a [String],
    pub told: &'a [String],
    pub caught: &'a [String],
}

/// The misses in `text` that an hour which judged them holds caught: each
/// names a check and isn't among `open`, the open misses that hour listed
/// from the same text, so its check has merged and runs here. Each is
/// named as the hour names a miss, once. The card tells a miss fixed only
/// as it leaves the open misses, so one whose check ran before any hour
/// listed it open was never told, and Asked For showed it open for good:
/// on 5 December the ledger held 55 pains with a check named and the hour
/// had told 12 (#8227's light round, F26, F45).
#[must_use]
pub fn caught(text: &str, open: &[String]) -> Vec<String> {
    let listed: BTreeSet<&str> = open
        .iter()
        .map(|line| {
            line.rsplit_once(" · ")
                .map_or(line.as_str(), |(what, _)| what)
        })
        .collect();
    let caught: BTreeSet<String> = lines(text)
        .filter(|miss| !left_unfixed(miss) && !closed(miss))
        .filter(|miss| said(&miss["check"]).is_some())
        .map(|miss| named_as(&miss).to_owned())
        .filter(|what| !listed.contains(what.as_str()))
        .collect();
    caught.into_iter().collect()
}

/// The pains in `text`, the misses ledger, still open, as the ledger has
/// them. `seen` is what the hour last kept, or none where it kept nothing
/// that reads. A pain with no fix named is open by the ledger alone. One
/// with a fix named leaves only once the hour has told him it's fixed or
/// holds it caught, which it does when that fix has merged and runs here,
/// and doesn't list it open again: one the hour has neither listed, told
/// nor caught is one it hasn't judged yet, and stays. A pain is the
/// hour's by its words under any owner, as the hour's card tells one
/// fixed, so one moved to another owner is still found. With nothing kept
/// to read, every such pain stays, as nothing says its fix runs, until
/// the next hour that judges keeps those caught anew.
#[must_use]
pub fn asked(text: &str, seen: Option<Seen<'_>>) -> Vec<Pain> {
    let listed = seen.map(|seen| notes(seen.open));
    lines(text)
        .filter(|miss| !left_unfixed(miss) && !closed(miss))
        .filter_map(|miss| {
            let owner = first_owner(miss["owner"].as_str().unwrap_or_default());
            let fix = said(&miss["check"]);
            // The hour names a miss by what went wrong, else by his words,
            // so one whose owner has since said what went wrong is found
            // by either.
            let names = [named_as(&miss), miss["words"].as_str().unwrap_or_default()];
            let line = listed.as_ref().and_then(|open| {
                let its = names.iter().find_map(|name| open.get(name))?;
                its.iter()
                    .find(|(by, _)| *by == owner)
                    .or_else(|| its.first())
            });
            let fixed = seen.is_some_and(|seen| {
                let mut gone = seen.told.iter().chain(seen.caught);
                gone.any(|what| names.contains(&what.as_str()))
            });
            if fix.is_some() && line.is_none() && fixed {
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
                held: line
                    .map(|(_, note)| *note)
                    .filter(|note| !note.is_empty())
                    .map(str::to_owned),
                owner,
            })
        })
        .collect()
}

/// What `value` says on one line, or none where it holds no words.
fn said(value: &Value) -> Option<String> {
    let words = value.as_str()?.split_whitespace().collect::<Vec<_>>();
    (!words.is_empty()).then(|| words.join(" "))
}

/// Each of the hour's `open` lines by what it names: its owner and the
/// note after them, for each owner the hour lists those words under. A
/// line is its words, then its owner, then any note, which opens
/// ", though ", as the open misses write each.
fn notes(open: &[String]) -> BTreeMap<&str, Vec<(&str, &str)>> {
    let mut notes: BTreeMap<&str, Vec<(&str, &str)>> = BTreeMap::new();
    for line in open {
        let (what, rest) = line.rsplit_once(" · ").unwrap_or((line.as_str(), ""));
        let (owner, note) = rest.split_once(',').unwrap_or((rest, ""));
        let note = note.trim_start();
        let note = note.strip_prefix("though ").unwrap_or(note);
        notes.entry(what).or_default().push((owner, note));
    }
    notes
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

    /// What the hour kept: those `open` and those `told` fixed, with none
    /// caught.
    fn seen<'a>(open: &'a [String], told: &'a [String]) -> Seen<'a> {
        Seen {
            open,
            told,
            caught: &[],
        }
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
            asked(&text, Some(seen(&[], &[]))),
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

    /// A pain with a fix named leaves only on the hour's word that it's
    /// fixed. At #8227's first head one the hour hadn't listed yet, as
    /// one named a fix or moved to another owner since the hour last
    /// kept, read as fixed and left his screen (its round, F1).
    #[test]
    fn a_pain_with_a_fix_named_is_open_until_the_hour_tells_him_its_fixed() {
        let named = |what: &str, owner: &str| {
            serde_json::json!({"at": AT, "words": "w", "what": what, "owner": owner,
                "check": " core #1's  red case "})
        };
        let text = ledger(&[
            named("unmerged", "ABC123"),
            named("merged, not live", "ABC123"),
            named("fixed and live", "ABC123"),
            // Moved to another owner since the hour listed it.
            named("unmerged", "XYZ789"),
            // Named a fix since the hour last kept: neither listed nor told.
            named("not judged yet", "ABC123"),
            // Told fixed once, and listed open again since.
            named("back again", "ABC123"),
            // Told fixed by his words, before its owner said what went wrong.
            serde_json::json!({"at": AT, "words": "his words", "what": "said since",
                "owner": "ABC123", "check": "core #2"}),
            // Words the hour told fixed, on a pain that names no fix.
            serde_json::json!({"at": AT, "words": "fixed and live", "owner": "ABC123"}),
        ]);
        let listed = open(&[
            "unmerged · ABC123",
            "merged, not live · ABC123, though its check core #1 merged, but a switch waits",
            "back again · ABC123",
        ]);
        let told = open(&["fixed and live", "back again", "his words"]);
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
            of(&asked(&text, Some(seen(&listed, &told)))),
            [
                pain("unmerged", "ABC123", None),
                pain("merged, not live", "ABC123", held),
                pain("unmerged", "XYZ789", None),
                pain("not judged yet", "ABC123", None),
                pain("back again", "ABC123", None),
                pain("", "ABC123", None),
            ],
            "a pain the hour told him is fixed stayed, one it hasn't judged, has listed under \
             another owner or lists open again left, one that names no fix left on words \
             told fixed, or the hour's reason for holding one was lost"
        );
        assert_eq!(
            of(&asked(&text, Some(seen(&listed, &[])))).len(),
            8,
            "a pain with a fix named left though the hour told nothing fixed"
        );
        assert_eq!(
            asked(&text, Some(seen(&listed, &told)))[0].fix.as_deref(),
            Some("core #1's red case"),
            "the fix named wasn't given on one line"
        );
        assert_eq!(
            asked(&text, None).len(),
            8,
            "with nothing kept by the hour, a pain with a fix named was taken as fixed"
        );
    }

    /// A pain whose check ran before any hour listed it open is never
    /// told fixed, so it leaves on the hour holding it caught. At #8227's
    /// merged head such a pain stayed open for good (its light round,
    /// F26, F45).
    #[test]
    fn a_pain_whose_check_ran_before_any_hour_listed_it_leaves_once_the_hour_holds_it_caught() {
        let named = |what: &str, check: &str| {
            serde_json::json!({"at": AT, "words": format!("said of {what}"), "what": what,
                "owner": "ABC123", "check": check})
        };
        let text = ledger(&[
            named("ran before any hour", "core #1"),
            named("still to merge", "core #2"),
            named("ran before any hour", "core #3"),
            // Its check names nothing, which is no check, and one heard
            // since the hour listed its open ones names none either.
            named("names no check", "  "),
            serde_json::json!({"at": AT, "what": "heard since", "owner": "ABC123"}),
            // Said none, and closed on its fix, are no misses of the hour's.
            serde_json::json!({"at": AT, "what": "said none", "owner": "ABC123",
                "check": "core #4", "none": "a kindness", "none_at_ms": 1}),
            serde_json::json!({"at": AT, "what": "closed here", "owner": "ABC123",
                "check": "core #5", "heard_by": "pain-points", "closed_by": "255494bb414c"}),
            // Named by his words where its owner said nothing of it.
            serde_json::json!({"at": AT, "words": "his words alone", "owner": "ABC123",
                "check": "core #6"}),
        ]);
        let listed = open(&["still to merge · ABC123", "names no check · ABC123"]);
        let held = caught(&text, &listed);
        assert_eq!(
            held,
            ["his words alone", "ran before any hour"],
            "a miss with a check named that the hour doesn't list open wasn't held caught \
             once, or one listed open, naming no check, said none or closed was"
        );
        let whats = |seen: Seen<'_>| -> Vec<String> {
            asked(&text, Some(seen))
                .into_iter()
                .map(|pain| pain.what)
                .collect()
        };
        assert_eq!(
            whats(Seen {
                open: &listed,
                told: &[],
                caught: &held,
            }),
            ["still to merge", "names no check", "heard since"],
            "a pain the hour holds caught stayed open, or one it lists open left"
        );
        assert_eq!(
            whats(seen(&listed, &[])).len(),
            6,
            "a pain with a check named left though the hour holds none caught"
        );
    }
}
