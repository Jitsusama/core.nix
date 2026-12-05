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
//! A caught miss is kept with the check that caught it, so a pain in the
//! same words that names another check, or one whose owner named another
//! since, isn't dropped on that word (#8246's round, F6, F16, F22).

use std::collections::{BTreeMap, BTreeSet};

use jiff::Timestamp;
use serde_json::Value;

use super::held::{holding, judging};
use super::{Measure, closed, first_owner, left_unfixed, lines, named_as};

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

/// What parts a caught miss's name from the check that caught it: a tab,
/// which a check said on one line never holds.
const BY: char = '\t';

/// What `miss` goes by: what the hour names it, then his words, where
/// each says anything. A miss that says neither goes by nothing, so no
/// word of the hour's about another such is taken as about it.
fn names(miss: &Value) -> Vec<&str> {
    [named_as(miss), miss["words"].as_str().unwrap_or_default()]
        .into_iter()
        .filter(|name| !name.is_empty())
        .collect()
}

impl Seen<'_> {
    /// Whether the hour judged `miss` gone: it told him it's fixed, by
    /// either thing the miss goes by, or holds it caught by the check the
    /// miss names now. One kept caught by its name alone, as the hours
    /// before a caught miss named its check kept each, isn't judged gone
    /// by this: whether a measure its check names held it wasn't looked
    /// at then, so it is judged again.
    pub(super) fn gone(&self, miss: &Value) -> bool {
        let names = names(miss);
        let check = said(&miss["check"]);
        let told = || self.told.iter().any(|what| names.contains(&what.as_str()));
        let caught = || {
            self.caught.iter().any(|kept| {
                kept.rsplit_once(BY)
                    .is_some_and(|(name, by)| names.contains(&name) && check.as_deref() == Some(by))
            })
        };
        told() || caught()
    }

    /// Whether an hour from before a caught miss named its check kept
    /// `miss` caught, by its name alone. Asked For still drops such a pain
    /// until the next hour to judge says anew, rather than show him for
    /// that hour every pain those hours held caught.
    fn caught_unchecked(&self, miss: &Value) -> bool {
        let names = names(miss);
        let mut alone = self.caught.iter().filter(|kept| !kept.contains(BY));
        alone.any(|kept| names.contains(&kept.as_str()))
    }
}

/// The misses in `text` that an hour which judged them holds caught: each
/// names a check and isn't among `open`, the open misses that hour listed
/// from the same text, so its check has merged and runs here. Each is
/// named as the hour names a miss, then its check, once; one the hour
/// names by nothing is left out, as no pain could be told from it. The
/// card tells a miss fixed only as it leaves the open misses, so one
/// whose check ran before any hour listed it open was never told, and
/// Asked For showed it open for good: on 5 December the ledger held 55
/// pains with a check named and the hour had told 12 (#8227's light
/// round, F26, F45).
///
/// A miss whose check names one of `measures` that holds it (see
/// [`held`](super::held)) is caught only where the `last` hour judged it
/// gone, so the hour after holds one it didn't. With nothing the last
/// hour kept to read, none says which were judged gone, and each is
/// kept caught, as every hour kept them until #8256: kept out, the hour
/// after would read this one's record, find each neither listed, told
/// nor caught, and hold every miss judged gone long ago whose measure
/// has drifted since (#8256's round, F1, F9, F16, F24, F25). A miss no
/// hour judged whose measure is off is so closed by a lost record.
#[must_use]
pub fn caught(
    text: &str,
    open: &[String],
    measures: &[Measure],
    last: Option<Seen<'_>>,
) -> Vec<String> {
    let listed: BTreeSet<&str> = open
        .iter()
        .map(|line| {
            line.rsplit_once(" · ")
                .map_or(line.as_str(), |(what, _)| what)
        })
        .collect();
    let judging = judging(measures);
    let caught: BTreeSet<String> = lines(text)
        .filter(|miss| !left_unfixed(miss) && !closed(miss))
        .filter(|miss| !named_as(miss).is_empty() && !listed.contains(named_as(miss)))
        .filter_map(|miss| {
            let check = said(&miss["check"])?;
            let held = holding(&check, &judging).is_some();
            last.is_none_or(|last| !held || last.gone(&miss))
                .then(|| format!("{}{BY}{check}", named_as(&miss)))
        })
        .collect();
    caught.into_iter().collect()
}

/// What the journal is told of the misses an hour holds `caught`, where
/// some weren't among those the `last` hour held: how many it holds and
/// which are new, the first few by name. None where none is new. A pain
/// dropped on a caught miss has no line on his card, so this is where
/// its leaving can be read (#8246's round, F13).
#[must_use]
pub fn newly(caught: &[String], last: &[String]) -> Option<String> {
    const NAMED: usize = 5;
    let new: Vec<String> = caught
        .iter()
        .filter(|one| !last.contains(one))
        .map(|one| one.split(BY).next().unwrap_or_default())
        .map(|name| name.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect();
    let more = match new.len().saturating_sub(NAMED) {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    let named: Vec<&str> = new.iter().take(NAMED).map(String::as_str).collect();
    (!new.is_empty()).then(|| {
        format!(
            "the hour holds {} misses caught by checks that ran before it listed them open, \
             {} of them new: {}{more}",
            caught.len(),
            new.len(),
            named.join("; ")
        )
    })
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
            let line = listed.as_ref().and_then(|open| {
                let its = names(&miss).iter().find_map(|name| open.get(name))?;
                its.iter()
                    .find(|(by, _)| *by == owner)
                    .or_else(|| its.first())
            });
            let fixed = seen.is_some_and(|seen| seen.gone(&miss) || seen.caught_unchecked(&miss));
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
        let before = [
            named("ran before any hour", "core #1"),
            named("still to merge", "core #2"),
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
            // Named by nothing, so no pain could be told from it.
            serde_json::json!({"at": AT, "owner": "ABC123", "check": "core #7"}),
        ];
        let listed = open(&["still to merge · ABC123", "names no check · ABC123"]);
        let none_kept = seen(&listed, &[]);
        let held = caught(&ledger(&before), &listed, &[], Some(none_kept));
        assert_eq!(
            held,
            ["his words alone\tcore #6", "ran before any hour\tcore #1"],
            "a miss with a check named that the hour doesn't list open wasn't held caught \
             once with its check, or one listed open, naming no check, named by nothing, \
             said none or closed was"
        );
        // A second pain in the same words, its check another, heard since.
        let mut since = before.to_vec();
        since.insert(2, named("ran before any hour", "core #3"));
        let text = ledger(&since);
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
            [
                "still to merge",
                "ran before any hour",
                "names no check",
                "heard since",
                ""
            ],
            "a pain the hour holds caught stayed open, one it lists open left, or one in \
             a caught pain's words that names another check left with it"
        );
        assert_eq!(
            whats(seen(&listed, &[])).len(),
            7,
            "a pain with a check named left though the hour holds none caught"
        );
        // Kept by its name alone, as before a caught miss named its check,
        // a pain still leaves, whatever check it names.
        assert_eq!(
            whats(Seen {
                open: &listed,
                told: &[],
                caught: &open(&["ran before any hour"]),
            })
            .len(),
            5,
            "a pain an earlier hour kept caught by its name alone came back"
        );
    }

    /// A miss whose check names a measure that holds it isn't fixed by
    /// the check's merge alone. At #8246's head one no hour had listed
    /// open was held caught whatever its measure read, and after an hour
    /// that kept nothing every such miss was (its round, F1, F12, F19).
    #[test]
    fn a_miss_a_measure_holds_is_caught_only_where_the_last_hour_judged_it_gone() {
        let text = ledger(&[
            serde_json::json!({"at": AT, "what": "drawn wrongly", "owner": "ABC123",
                "check": "core #7 Map-Cells: each cell drawn wrongly is a line"}),
        ]);
        let entry = "drawn wrongly\tcore #7 Map-Cells: each cell drawn wrongly is a line";
        // No measure was made, so map-cells wasn't read this hour.
        let caught_with = |last: Option<Seen<'_>>| caught(&text, &[], &[], last);
        let (told, kept, alone) = (
            open(&["drawn wrongly"]),
            open(&[entry]),
            open(&["drawn wrongly"]),
        );
        let none: &[String] = &[];
        for (what, last, held) in [
            // Nothing says which were judged gone, so each is kept, as
            // every hour kept them before one judged a miss by its measure.
            ("the last hour kept nothing", None, kept.as_slice()),
            (
                "the last hour neither told nor caught it",
                Some(seen(&[], &[])),
                none,
            ),
            (
                "an earlier hour kept it by its name alone",
                Some(Seen {
                    open: &[],
                    told: &[],
                    caught: &alone,
                }),
                none,
            ),
            (
                "the last hour told it fixed",
                Some(seen(&[], &told)),
                kept.as_slice(),
            ),
            (
                "the last hour held it caught by this check",
                Some(Seen {
                    open: &[],
                    told: &[],
                    caught: &kept,
                }),
                kept.as_slice(),
            ),
        ] {
            assert_eq!(
                caught_with(last),
                held,
                "where {what}, a miss whose check names a measure that holds it was caught \
                 unjudged, or one judged gone was let go"
            );
        }
    }

    #[test]
    fn the_journal_is_told_how_many_misses_are_held_caught_and_which_are_new() {
        let caught: Vec<String> = (1..=8).map(|n| format!("pain  {n}\tcore #{n}")).collect();
        assert_eq!(
            newly(&caught, &caught[..2]).as_deref(),
            Some(
                "the hour holds 8 misses caught by checks that ran before it listed them \
                 open, 6 of them new: pain 3; pain 4; pain 5; pain 6; pain 7 and 1 more"
            ),
            "the journal wasn't told how many misses are held caught and which are new, \
             each on one line"
        );
        assert_eq!(
            newly(&caught, &caught),
            None,
            "the journal was told of caught misses though none is new"
        );
    }
}
