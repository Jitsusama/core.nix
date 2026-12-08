//! Names the test that would catch a miss again, on the miss's line of
//! Joel's misses ledger, as `test`: `REPO PATH NAME`, the repository as
//! cadence calls it, the path the test is in, and words of the test that
//! find it there, such as its name. Cadence's hour asks each miss's owner
//! for one, and keeps the miss on its card until it finds NAME in PATH at
//! the revision of REPO that runs here, which that repository's own checks
//! ran before it merged: every miss gets a check that runs, as the
//! orchestrator ruled on 23 November. A pain heard as a miss that wasn't
//! one, such as his reassurance, can't name a test, so its owner says why
//! as `none` instead, which the hour shows for a day, and one mended with
//! nothing to test, such as a session no longer asking him what isn't
//! his, is said `fixed` with how, shown a day too: as a finding closes
//! on its owner's word of why it's expected, a miss closes only on its
//! owner's word, never by going quiet. A miss nothing heard, such as one a
//! cell owns up to that Joel said nothing of, is written by its owner
//! (owned.rs), which names its fix too, as nothing lands against it. A
//! miss whose fix another cell holds moves to that cell, as the hour asks
//! its owner for the test, and its line keeps whose it was before. One
//! hurt he said several times is one miss: each line but the one that
//! carries it names the carrier as `same` (same.rs).
//! pain-points stays the ledger's only writer, so the line is changed
//! under the ledger's lock and the ledger written whole. Long because each
//! word an owner can say, and each refusal of two at once, is tested beside
//! the one parser that weighs them against each other.

mod owned;
mod same;

use super::held;
use crate::hear::route::Routes;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use terminal_kit::{Exit, Failure, Help};

/// The flags `test` takes, each with a value.
pub const FLAGS: [&str; 11] = [
    "--miss",
    "--test",
    "--none",
    "--fixed",
    "--same",
    "--open",
    "--owner",
    "--what",
    "--fix",
    "--ledgers",
    "--routes",
];

/// What `pain-points test --help` says.
#[must_use]
pub fn help() -> Help {
    Help::new("test", "names the test that would catch a miss again")
        .example(
            "pain-points test --miss AT --test \"core modules/x/src/y.rs a_test\"",
            "as a miss's owner runs it",
        )
        .example(
            "pain-points test --miss AT --none \"he was reassuring, not hurt\"",
            "as its owner says a pain heard as a miss was none",
        )
        .example(
            "pain-points test --miss AT --fixed \"asks of him go through a look with choices\"",
            "as its owner says a miss was mended with nothing to test",
        )
        .example(
            "pain-points test --miss AT --same OTHER",
            "as its owner says it is one hurt with the miss at OTHER, which carries it",
        )
        .example(
            "pain-points test --miss AT --open \"closed before its owner said it was fixed\"",
            "as a miss closed in error is opened again",
        )
        .example(
            "pain-points test --miss AT --owner CELL --what \"a search walked his folders\"",
            "as a cell writes a miss of its own that nothing heard",
        )
        .example(
            "pain-points test --miss AT --owner CELL",
            "as a miss moves to the cell holding its fix",
        )
        .option(
            "--miss AT",
            "the miss's time, as its line has it, or its HH:MM as an ask shows it",
        )
        .option("--test TEST", "its test, as REPO PATH NAME")
        .option("--none WHY", "why it was no miss, in place of a test")
        .option(
            "--fixed HOW",
            "how it was mended with nothing to test, in place of one",
        )
        .option(
            "--same OTHER",
            "the time of the miss that carries it, as one hurt, in place of a test",
        )
        .option(
            "--open WHY",
            "why a test, reason, how or carrier said of it is taken back",
        )
        .option(
            "--owner CELL",
            "whose miss it is: with --what, to write one; alone, to move one",
        )
        .example(
            "pain-points test --miss AT --fix \"core #6470\"",
            "as a cell names the change that fixed a miss it wrote",
        )
        .option("--what WORDS", "what went wrong for him, with --owner")
        .option("--fix CHANGE", "the change fixing a miss its owner wrote")
        .option("--ledgers DIR", "its ledger's folder, or the mission's")
        .option(
            "--routes DIR",
            "the folder of the routes it never sends to, or the listener's",
        )
        .exit(
            Exit::Usage,
            "no miss, more than one of a test, why it's none, how it's fixed, the miss that \
             carries it and why it's open, or none of them, a test not REPO PATH NAME, a \
             miss opened that nothing closed, a carrier that is the miss itself, is carried \
             by another or is named for a miss that carries one, \
             a fix not REPO #N, on a heard miss or beside --fixed, \
             a miss its owner writes half said, \
             said none or at a time taken, or an owner the routes never send to",
        )
        .exit(Exit::NotFound, "no ledger, or no one miss at that time")
        .exit(Exit::TryAgain, "the ledger stayed locked")
        .exit(Exit::Failed, "the ledger couldn't be read or written")
}

/// What an owner says of a miss: the test that would catch it again, why
/// it was no miss, how it was mended with nothing to test, or why what
/// was said of it is taken back, and when each but the first was said; or
/// the time of the miss that carries it, as one hurt (same.rs).
#[derive(Debug, Clone, Copy)]
enum Said<'a> {
    Test(&'a str),
    NoMiss { why: &'a str, at_ms: i64 },
    Fixed { how: &'a str, at_ms: i64 },
    Same { by: &'a str, at_ms: i64 },
    Open { why: &'a str, at_ms: i64 },
}

/// What a miss's line may say closes it, each taken back when it's opened:
/// a check named by its owner's fix closes it once it runs, as cadence
/// judges a line naming one by it, and the miss that carries it goes with
/// the reason it stood beside.
pub(super) const CLOSING: [&str; 7] = [
    "test",
    "none",
    "none_at_ms",
    "fixed",
    "fixed_at_ms",
    "check",
    "same",
];

impl Said<'_> {
    /// Puts this on a miss's `line`, in place of what was said before, and
    /// says whether the line said it already, with nothing else said
    /// beside it. A reason said again keeps when it was first said.
    fn on(self, line: &mut Value) -> bool {
        let (field, said, rivals) = match self {
            Said::Open { why, at_ms } => return opened(line, why, at_ms),
            Said::Same { by, at_ms } => return same::folded(line, by, at_ms),
            Said::Test(test) => (
                "test",
                test,
                &["none", "none_at_ms", "fixed", "fixed_at_ms", "same"][..],
            ),
            Said::NoMiss { why, .. } => {
                ("none", why, &["test", "fixed", "fixed_at_ms", "same"][..])
            }
            Said::Fixed { how, .. } => ("fixed", how, &["test", "none", "none_at_ms", "same"][..]),
        };
        let same = line[field].as_str() == Some(said);
        // A reason or how with no time, as a hand may write one, stays
        // open, so saying it again gives it its time.
        let timed = match self {
            Said::NoMiss { .. } => line.get("none_at_ms").is_some_and(Value::is_i64),
            Said::Fixed { .. } => line.get("fixed_at_ms").is_some_and(Value::is_i64),
            Said::Test(_) | Said::Same { .. } | Said::Open { .. } => true,
        };
        let already = same && timed && rivals.iter().all(|rival| line.get(rival).is_none());
        if !already {
            if let Some(fields) = line.as_object_mut() {
                for rival in rivals {
                    fields.remove(*rival);
                }
            }
            if !same || !timed {
                line[field] = json!(said);
                match self {
                    Said::NoMiss { at_ms, .. } => line["none_at_ms"] = json!(at_ms),
                    Said::Fixed { at_ms, .. } => line["fixed_at_ms"] = json!(at_ms),
                    Said::Test(_) | Said::Same { .. } | Said::Open { .. } => {}
                }
            }
        }
        already
    }

    /// How the miss reads once this is said.
    fn says(self) -> String {
        match self {
            Said::Test(test) => format!("names its test, {test}"),
            Said::NoMiss { why, .. } => format!("says it was no miss: {why}"),
            Said::Fixed { how, .. } => format!("says it was fixed with nothing to test: {how}"),
            Said::Same { by, .. } => same::says(by),
            Said::Open { why, .. } => format!("is open again: {why}"),
        }
    }
}

/// Opens the miss on `line` again, as `why` says, at `at_ms`: what closed
/// it is taken off and kept as `reopened_from`, beside why and when, and
/// an earlier opening goes into `reopened_before`, so nothing said of it
/// is lost. Says whether it was open already for that reason; one nothing
/// closed, or one its landing closed, is refused before it comes here.
fn opened(line: &mut Value, why: &str, at_ms: i64) -> bool {
    let closing: serde_json::Map<String, Value> = CLOSING
        .iter()
        .filter_map(|field| {
            line.get(*field)
                .map(|was| ((*field).to_owned(), was.clone()))
        })
        .collect();
    if closing.is_empty() {
        return line["reopened"].as_str() == Some(why);
    }
    if let Some(fields) = line.as_object_mut() {
        for field in CLOSING {
            fields.remove(field);
        }
        let earlier: serde_json::Map<String, Value> =
            ["reopened", "reopened_at_ms", "reopened_from"]
                .iter()
                .filter_map(|field| fields.remove(*field).map(|was| ((*field).to_owned(), was)))
                .collect();
        if !earlier.is_empty() {
            let before = fields.entry("reopened_before").or_insert_with(|| json!([]));
            if !before.is_array() {
                *before = json!([before.take()]);
            }
            if let Some(all) = before.as_array_mut() {
                all.push(Value::Object(earlier));
            }
        }
    }
    line["reopened"] = json!(why);
    line["reopened_at_ms"] = json!(at_ms);
    line["reopened_from"] = Value::Object(closing);
    false
}

/// All an owner says of a miss at once: a test or why it was none, the
/// change that fixed one it wrote, and the cell it moves to.
#[derive(Debug, Clone, Copy)]
struct Saying<'a> {
    said: Option<Said<'a>>,
    fix: Option<&'a str>,
    owner: Option<&'a str>,
}

impl Saying<'_> {
    /// Puts this on a miss's `line`, and says whether it said it all
    /// already.
    fn on(self, line: &mut Value) -> bool {
        let said = self.said.is_none_or(|said| said.on(line));
        let fixed = self.fix.is_none_or(|fix| {
            let same = line["check"].as_str() == Some(fix);
            line["check"] = json!(fix);
            same
        });
        let moved = self.owner.is_none_or(|owner| moved_to(line, owner));
        said && fixed && moved
    }

    /// How the miss reads once this is said, or nothing for nothing said;
    /// one `still` its owner's, where more than that was said, is said to
    /// be, so it doesn't read as moved.
    fn says(self, still: bool) -> String {
        let fixed = self.fix.map(|fix| format!("names its fix, {fix}"));
        let said = self.said.map(Said::says);
        let still = if still { "still " } else { "" };
        let moved = self.owner.map(|owner| format!("is {still}{owner}'s"));
        said.into_iter()
            .chain(fixed)
            .chain(moved)
            .collect::<Vec<_>>()
            .join(" and ")
    }
}

/// Moves the miss on `line` to `owner`, adding whose it was to its
/// `owned_before`, and says whether it was `owner`'s already: a cell's
/// address read whatever its case, as the mesh reads it, so a move to the
/// same cell typed in small letters moves nothing.
pub(super) fn moved_to(line: &mut Value, owner: &str) -> bool {
    let was = line["owner"].as_str().map(str::to_owned);
    if was
        .as_deref()
        .is_some_and(|was| was.eq_ignore_ascii_case(owner))
    {
        return true;
    }
    if let Some(was) = was {
        // Whatever `owned_before` held that isn't a list is kept as its
        // first, so no earlier owner is lost to a hand-written line.
        match line.get_mut("owned_before") {
            Some(Value::Array(before)) => before.push(json!(was)),
            Some(Value::Null) | None => line["owned_before"] = json!([was]),
            Some(other) => *other = json!([other.take(), was]),
        }
    }
    line["owner"] = json!(owner);
    false
}

impl<'a> From<Said<'a>> for Saying<'a> {
    fn from(said: Said<'a>) -> Self {
        Saying {
            said: Some(said),
            fix: None,
            owner: None,
        }
    }
}

/// The ledger as a change leaves it, when it changes, and what to say.
type Changed = Result<(Option<String>, String), Failure>;

/// Names the test `--test` gives, or why `--none` says it was no miss, and
/// the fix `--fix` gives, on the line of the miss at `--miss`, in the
/// ledger in `--ledgers`, or the mission's, and says so. With `--owner`
/// and `--what`, it writes the miss at `--miss` first, which nothing
/// heard, with its test and fix if they're given; with `--owner` alone,
/// it moves the miss there to that cell.
///
/// # Errors
///
/// As `help` says of each exit.
pub fn named(given: &BTreeMap<&str, String>) -> Result<String, Failure> {
    let wrongly = |what: &str| Failure::new(Exit::Usage, what).try_this("pain-points test --help");
    let at = given
        .get("--miss")
        .ok_or_else(|| wrongly("--miss names the miss"))?;
    let written = owned::given(given, at).map_err(|what| wrongly(&what))?;
    let fix = owned::fix(given).map_err(|what| wrongly(&what))?;
    let owner = owned::moved(given).map_err(|what| wrongly(&what))?;
    // A miss is only ever asked of its owner, so one given to a cell the
    // routes never send to would wait on no one, as pain-points never
    // gives one there itself.
    let routes = given
        .get("--routes")
        .map_or_else(|| crate::state_home().join("pain-points"), PathBuf::from);
    let routes = Routes::read(&routes);
    let given_to = owner.or(written.map(owned::Owned::owner));
    if let Some(cell) = given_to.filter(|cell| routes.refuses(cell)) {
        return Err(wrongly(&format!(
            "routes.json never sends to {cell}, so the miss would wait on no one"
        )));
    }
    let neither = "give --test, --none with why it was no miss, --fixed with how it was \
                   mended, --same with the miss that carries it, --open with why it's open \
                   again, --fix, or --owner to move it";
    let at_ms = crate::millis_now();
    let said = match (
        given.get("--test"),
        given.get("--none"),
        given.get("--fixed"),
        given.get("--open"),
    ) {
        (Some(test), None, None, None) => Some(Said::Test(test.trim())),
        (None, Some(why), None, None) => Some(Said::NoMiss {
            why: why.trim(),
            at_ms,
        }),
        (None, None, Some(how), None) => Some(Said::Fixed {
            how: how.trim(),
            at_ms,
        }),
        (None, None, None, Some(why)) => Some(Said::Open {
            why: why.trim(),
            at_ms,
        }),
        (None, None, None, None) => None,
        _ => return Err(wrongly(neither)),
    };
    let said = same::asked(given, said, fix.is_some(), at_ms).map_err(|what| wrongly(&what))?;
    match said {
        Some(Said::Test(test)) if !shaped(test) => {
            return Err(wrongly(&format!(
                "\"{test}\" isn't REPO PATH NAME, such as \"core modules/x/src/y.rs a_test\""
            )));
        }
        Some(Said::NoMiss { why, .. }) if !owned::plain(why) => {
            return Err(wrongly("--none says why on one line"));
        }
        Some(Said::Fixed { how, .. }) if !owned::plain(how) => {
            return Err(wrongly("--fixed says how on one line"));
        }
        Some(Said::Open { why, .. }) if !owned::plain(why) => {
            return Err(wrongly("--open says why on one line"));
        }
        // A miss opened again is owed its test or reason anew, not a fix.
        Some(Said::Open { .. }) if fix.is_some() => {
            return Err(wrongly(
                "--open takes back what closed it, so it takes no --fix",
            ));
        }
        // A fix still to merge and run here would close the miss before
        // it mends anything.
        Some(Said::Fixed { .. }) if fix.is_some() => {
            return Err(wrongly(
                "--fixed says it was mended with no change to name, so it takes no --fix",
            ));
        }
        _ => {}
    }
    let folder = given
        .get("--ledgers")
        .map_or_else(|| crate::state_home().join("mission"), PathBuf::from);
    let ledger = folder.join("misses.jsonl");
    let saying = Saying { said, fix, owner };
    match (written, said) {
        (Some(_), Some(Said::NoMiss { .. })) => Err(wrongly(
            "a miss its owner writes is one; say it was none once it's written",
        )),
        (Some(_), Some(Said::Open { .. })) => Err(wrongly("a miss its owner writes is open")),
        (Some(_), Some(Said::Same { .. })) => Err(wrongly(
            "a miss its owner writes is a hurt of its own; say what carries it once it's written",
        )),
        (Some(miss), _) => owned::own_in(&ledger, at, miss, saying),
        (None, None) if fix.is_none() && owner.is_none() => Err(wrongly(neither)),
        (None, _) => name_in(&ledger, at, saying),
    }
}

/// Whether `test` reads as cadence reads one: a repository, a path git
/// won't read as an option, and words to find in it, none breaking its
/// line on the card.
fn shaped(test: &str) -> bool {
    let mut parts = test.splitn(3, ' ');
    let (repo, path, name) = (parts.next(), parts.next(), parts.next());
    !test.contains(char::is_control)
        && repo.is_some_and(|repo| repo.contains(|c: char| c.is_ascii_alphanumeric()))
        && path.is_some_and(|path| !path.is_empty() && !path.starts_with('-'))
        && name.is_some_and(|name| !name.trim().is_empty())
}

/// Puts what's `said` on the line of the one miss at `at` in `ledger`, as
/// [`name_in_at`] does now.
fn name_in<'a>(ledger: &Path, at: &str, said: impl Into<Saying<'a>>) -> Result<String, Failure> {
    name_in_at(ledger, at, said, crate::millis_now())
}

/// Whether `at` is a clock time, `HH:MM`, as an ask about a miss shows it.
fn clock(at: &str) -> bool {
    let bytes = at.as_bytes();
    bytes.len() == 5 && bytes[2] == b':' && [0, 1, 3, 4].iter().all(|&i| bytes[i].is_ascii_digit())
}

/// The times of the misses in `before` at the clock time `at`, in the day
/// before `now_ms`, as each line's own clock has it: the one an ask about
/// it showed, as only that day's are asked of. Each comes with its line's
/// owner, where it names one plainly, so that whoever is refused for two
/// in a minute can tell their own without reading the ledger.
fn at_the_clock(before: &str, at: &str, now_ms: i64) -> Vec<(String, Option<String>)> {
    let since = now_ms - 24 * 3600 * 1000;
    before
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter_map(|read| {
            let owner = read["owner"].as_str().filter(|owner| owned::plain(owner));
            Some((read["at"].as_str()?.to_owned(), owner.map(str::to_owned)))
        })
        .filter(|(stamp, _)| stamp.get(11..16) == Some(at))
        .filter(|(stamp, _)| {
            stamp
                .parse::<jiff::Timestamp>()
                .is_ok_and(|then| (since..=now_ms).contains(&then.as_millisecond()))
        })
        .collect()
}

/// The time of the miss `at` names in `before`, as its line has it: `at`
/// itself, where a line has it or it is no clock time, or, as an ask
/// shows it, the time of the one miss of the day before `now_ms` in that
/// minute.
///
/// # Errors
///
/// Not found, where none or two of the day's misses in the ledger,
/// `name`, are in that minute, naming each.
fn stamp_of(before: &str, at: &str, now_ms: i64, name: &str) -> Result<String, Failure> {
    let exact = before
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .any(|read| read["at"].as_str() == Some(at));
    if exact || !clock(at) {
        return Ok(at.to_owned());
    }
    let stamps = at_the_clock(before, at, now_ms);
    let [(stamp, _)] = &stamps[..] else {
        let what = if stamps.is_empty() {
            format!("no miss in {name} of the last day is at {at}")
        } else {
            format!(
                "{} misses in {name} of the last day are at {at}: {}",
                stamps.len(),
                stamps.iter().map(of_whom).collect::<Vec<_>>().join(", ")
            )
        };
        let failed = Failure::new(Exit::NotFound, what);
        return Err(failed.try_this("its time whole, as its line has it"));
    };
    Ok(stamp.clone())
}

/// A miss's time with whose it is, as a refusal for two in a minute names
/// each.
fn of_whom((stamp, owner): &(String, Option<String>)) -> String {
    owner
        .as_ref()
        .map_or_else(|| stamp.clone(), |owner| format!("{stamp} ({owner}'s)"))
}

/// Puts what's `said` on the line of the one miss at `at` in `ledger`: its
/// time as its line has it, or, as an ask shows it, a clock time, when one
/// miss alone of the day before `now_ms` is in that minute; two are
/// refused, naming each, as is none. A fix goes only on a miss its owner
/// wrote: a heard one closes on the landing pain-points finds, and the
/// keeper's lines name their own.
fn name_in_at<'a>(
    ledger: &Path,
    at: &str,
    said: impl Into<Saying<'a>>,
    now_ms: i64,
) -> Result<String, Failure> {
    let said = said.into();
    changed_in(ledger, false, |before, name| {
        let stamp = stamp_of(before, at, now_ms, name)?;
        let at = stamp.as_str();
        let by = same::carrier(said.said, before, at, now_ms, name)?;
        let said = same::carried(said, by.as_deref());
        let mut found = 0;
        let mut heard = false;
        let mut already = false;
        let mut still = false;
        let mut beside: Option<bool> = None;
        let mut unclosed = false;
        let mut landed: Option<String> = None;
        let mut lines: Vec<String> = before
            .lines()
            .map(|line| {
                let Ok(mut read) = serde_json::from_str::<Value>(line) else {
                    return line.to_owned();
                };
                if read["at"].as_str() != Some(at) {
                    return line.to_owned();
                }
                found += 1;
                heard = read["heard_by"] != owned::OWNER;
                unclosed = matches!(said.said, Some(Said::Open { why, .. })
                    if read["reopened"].as_str() != Some(why))
                    && CLOSING.iter().all(|field| read.get(*field).is_none());
                landed = matches!(said.said, Some(Said::Open { .. }))
                    .then(|| {
                        read.get("closed_by").map(|commit| {
                            commit
                                .as_str()
                                .map_or_else(|| commit.to_string(), str::to_owned)
                        })
                    })
                    .flatten();
                still = said.owner.is_some_and(|owner| {
                    read["owner"]
                        .as_str()
                        .is_some_and(|was| was.eq_ignore_ascii_case(owner))
                });
                already = said.on(&mut read);
                beside = mended_beside_a_check(&read);
                read.to_string()
            })
            .collect();
        if found != 1 {
            let what = format!("{found} misses in {name} are at {at}, not one");
            let failed = Failure::new(Exit::NotFound, what);
            return Err(failed.try_this("its time as its line has it"));
        }
        // One its landing closed stays closed for every reader of
        // `closed_by`, and the listener writes it again each hearing, so
        // an opening would say what no reader takes.
        if let Some(commit) = landed {
            let what = format!(
                "the miss at {at} closed when its fix landed in {commit}, so it isn't opened"
            );
            let failed = Failure::new(Exit::Usage, what);
            return Err(failed.try_this("his words again, if it came back, as a new miss"));
        }
        // Nothing to take back would write nothing and say it was opened.
        if unclosed {
            let what = format!("nothing said of the miss at {at} closes it, so none is taken back");
            let failed = Failure::new(Exit::Usage, what);
            return Err(failed.try_this("its time, if another miss was meant"));
        }
        if heard && said.fix.is_some() {
            let what = format!("the miss at {at} wasn't written by its owner, so it takes no fix");
            let failed = Failure::new(Exit::Usage, what);
            return Err(failed.try_this("its test, as a heard miss closes on its landing"));
        }
        if let Some(landed) = beside {
            return Err(checked_already(at, landed));
        }
        if already {
            let said = format!("pain-points: the miss at {at} already {}", said.says(false));
            return Ok((None, said));
        }
        lines.push(String::new());
        let said = format!("pain-points: the miss at {at} now {}", said.says(still));
        Ok((Some(lines.join("\n")), said))
    })
}

/// Whether a miss's `line` would say it was mended with nothing to test
/// beside a check, and if so whether that check landed, with the commit it
/// closed on. A line naming a check is judged by it, whether it is still to
/// run or ran, as cadence and the listener read it, so a how beside one
/// would say what no reader takes. Both writers weigh the line once what
/// is said is on it, so it is refused however the two arrive, in one call
/// or two.
pub(super) fn mended_beside_a_check(line: &Value) -> Option<bool> {
    let named = line.get("check").is_some_and(|check| !check.is_null());
    (line.get("fixed").is_some() && named).then(|| line.get("closed_by").is_some())
}

/// The refusal of a how beside a check on the miss at `at`, one that
/// `landed` or one still to run.
pub(super) fn checked_already(at: &str, landed: bool) -> Failure {
    if landed {
        let what = format!("the miss at {at} is closed by the check its landing ran");
        return Failure::new(Exit::Usage, what).try_this("nothing: its check catches it");
    }
    let what = format!("the miss at {at} would name a fix still to run and how it was mended");
    Failure::new(Exit::Usage, what).try_this(
        "the one said first: a fix closes it once it runs, and --fixed only one naming none",
    )
}

/// Changes `ledger` as `change` says, given what it holds and its name,
/// under its lock, and says what `change` says. It is written whole only
/// when it changes, once it reads again as it did before, as `write` does,
/// so a line a hand added without the lock isn't lost. A ledger not yet
/// there is started when `start` says to, in a folder that is.
fn changed_in(
    ledger: &Path,
    start: bool,
    change: impl FnOnce(&str, &str) -> Changed,
) -> Result<String, Failure> {
    let room = start && ledger.parent().is_some_and(Path::is_dir);
    if !ledger.is_file() && !room {
        let what = format!("no misses ledger at {}", ledger.display());
        return Err(Failure::new(Exit::NotFound, what).try_this("the mission's folder"));
    }
    let (_lock, name) = held(ledger).map_err(|why| {
        Failure::new(Exit::TryAgain, "the misses ledger couldn't be held").because(why)
    })?;
    let failed = |why: String| Failure::new(Exit::Failed, "the misses ledger").because(why);
    let read = || match fs::read_to_string(ledger) {
        Err(e) if room && e.kind() == ErrorKind::NotFound => Ok(String::new()),
        read => read.map_err(|e| failed(format!("{name}: {e}"))),
    };
    let before = read()?;
    let (after, said) = change(&before, &name)?;
    let Some(after) = after else {
        return Ok(said);
    };
    if read()? != before {
        let what = format!("{name} changed as its miss was written");
        return Err(Failure::new(Exit::TryAgain, what).try_this("pain-points test again"));
    }
    crate::write_whole(ledger, &after).map_err(failed)?;
    Ok(said)
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) const AT: &str = "2026-11-14T17:24:00-05:00";

    /// A ledger of the test's own, holding `text`, emptied first.
    pub(super) fn ledger(name: &str, text: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tested-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("a folder");
        let path = dir.join("misses.jsonl");
        fs::write(&path, text).expect("a ledger");
        path
    }

    #[test]
    fn a_test_is_named_on_its_miss_alone_and_every_other_line_kept() {
        let other = r#"{"at":"2026-11-15T00:28:00-05:00","owner":"5FWIUS"}"#;
        let written = format!("{other}\n{{\"at\":\"{AT}\",\"owner\":\"XY9H5C\"}}\nnot json\n");
        let path = ledger("named", &written);
        let test = "core modules/cat/src/air.rs the_cat_never_waits";
        let said = name_in(&path, AT, Said::Test(test)).expect("named");
        assert!(said.contains(test), "it didn't say what it named: {said}");
        let kept = fs::read_to_string(&path).expect("the ledger");
        let lines: Vec<&str> = kept.lines().collect();
        assert_eq!(lines[0], other, "another miss's line changed");
        assert_eq!(lines[2], "not json", "a line it couldn't read was dropped");
        let named: Value = serde_json::from_str(lines[1]).expect("the miss's line");
        assert_eq!(named["test"], test, "the miss doesn't name its test");
        assert_eq!(named["owner"], "XY9H5C", "the miss lost its owner");
        assert!(kept.ends_with('\n'), "the ledger lost its last line's end");
        let again = name_in(&path, AT, Said::Test(test)).expect("named again");
        assert!(
            again.contains("already"),
            "naming it twice said nothing of it: {again}"
        );
    }

    #[test]
    fn an_owner_saying_it_was_no_miss_takes_the_place_of_a_test_until_one_is_named() {
        let path = ledger(
            "none",
            &format!("{{\"at\":\"{AT}\",\"test\":\"core a b\"}}\n"),
        );
        let why = "he was reassuring, not hurt";
        let none = Said::NoMiss { why, at_ms: 1 };
        let said = name_in(&path, AT, none).expect("said");
        assert!(said.contains(why), "it didn't say why: {said}");
        let read = |path: &Path| -> Value {
            let kept = fs::read_to_string(path).expect("the ledger");
            serde_json::from_str(kept.trim()).expect("the miss's line")
        };
        let line = read(&path);
        assert_eq!(
            (&line["none"], &line["none_at_ms"], &line["test"]),
            (&json!(why), &json!(1), &Value::Null),
            "its owner's word didn't take the test's place: {line}"
        );
        let again = Said::NoMiss { why, at_ms: 2 };
        let said = name_in(&path, AT, again).expect("said again");
        assert!(
            said.contains("already"),
            "saying it twice said nothing of it: {said}"
        );
        assert_eq!(
            read(&path)["none_at_ms"],
            json!(1),
            "saying it again moved when it was said"
        );
        name_in(&path, AT, Said::Test("core a b")).expect("named");
        let line = read(&path);
        assert_eq!(
            (&line["test"], &line["none"], &line["none_at_ms"]),
            (&json!("core a b"), &Value::Null, &Value::Null),
            "a test named after didn't take its place: {line}"
        );
    }

    #[test]
    fn an_owner_saying_it_was_fixed_with_nothing_to_test_takes_the_place_of_the_rest() {
        let path = ledger(
            "fixed",
            &format!(r#"{{"at":"{AT}","test":"core a b","none":"x","none_at_ms":1}}"#),
        );
        let read = |path: &Path| -> Value {
            let kept = fs::read_to_string(path).expect("the ledger");
            serde_json::from_str(kept.trim()).expect("the miss's line")
        };
        let how = "asks of him go through a look with choices";
        let said = named(&flags(&path, &[("--fixed", how)])).expect("said");
        assert!(said.contains(how), "it didn't say how: {said}");
        let line = read(&path);
        assert_eq!(
            (
                &line["fixed"],
                &line["test"],
                &line["none"],
                &line["none_at_ms"]
            ),
            (&json!(how), &Value::Null, &Value::Null, &Value::Null),
            "its owner's how didn't take the place of a test and a reason: {line}"
        );
        let at = line["fixed_at_ms"].as_i64().expect("when it was said");
        assert!(at > 1_700_000_000_000, "it was said at {at}, not now");
        let again = name_in(&path, AT, Said::Fixed { how, at_ms: 2 }).expect("said again");
        assert!(
            again.contains("already"),
            "saying it twice said nothing of it: {again}"
        );
        assert_eq!(
            read(&path)["fixed_at_ms"],
            json!(at),
            "saying it again moved when it was said"
        );
        name_in(&path, AT, Said::NoMiss { why: "x", at_ms: 3 }).expect("said none");
        let line = read(&path);
        assert_eq!(
            (&line["none"], &line["fixed"], &line["fixed_at_ms"]),
            (&json!("x"), &Value::Null, &Value::Null),
            "a reason said after didn't take the fix's place: {line}"
        );
        name_in(&path, AT, Said::Fixed { how, at_ms: 4 }).expect("said fixed");
        name_in(&path, AT, Said::Test("core a b")).expect("named");
        let line = read(&path);
        assert_eq!(
            (&line["test"], &line["fixed"], &line["fixed_at_ms"]),
            (&json!("core a b"), &Value::Null, &Value::Null),
            "a test named after didn't take the fix's place: {line}"
        );
    }

    #[test]
    fn naming_the_test_a_line_holds_beside_a_reason_takes_the_reason_off() {
        let path = ledger(
            "both",
            &format!(r#"{{"at":"{AT}","test":"core a b","none":"x","none_at_ms":1}}"#),
        );
        let said = name_in(&path, AT, Said::Test("core a b")).expect("named");
        assert!(
            !said.contains("already"),
            "a line saying both was taken as said: {said}"
        );
        let kept = fs::read_to_string(&path).expect("the ledger");
        let line: Value = serde_json::from_str(kept.trim()).expect("the miss's line");
        assert_eq!(
            (&line["test"], &line["none"], &line["none_at_ms"]),
            (&json!("core a b"), &Value::Null, &Value::Null),
            "the reason beside the test stayed: {line}"
        );
    }

    #[test]
    fn a_test_and_a_reason_both_or_neither_or_a_reason_not_on_one_line_is_refused() {
        let nowhere = std::env::temp_dir().join(format!("tested-refused-{}", std::process::id()));
        for (given, what) in [
            (&[("--test", "core a"), ("--none", "no pain")][..], "both"),
            (&[][..], "neither"),
            (&[("--none", "  ")][..], "an empty reason"),
            (&[("--none", "a\nb")][..], "a reason of two lines"),
            (
                &[("--test", "core a b"), ("--fixed", "x")][..],
                "a test and a fix",
            ),
            (
                &[("--none", "no pain"), ("--fixed", "x")][..],
                "a reason and a fix",
            ),
            (&[("--fixed", "  ")][..], "an empty how"),
            (&[("--fixed", "a\nb")][..], "a how of two lines"),
            (
                &[("--fixed", "a\u{2028}b")][..],
                "a how broken by a line separator",
            ),
            (&[("--fixed", "a\u{202e}b")][..], "a how turned around"),
            (
                &[("--none", "a\u{2029}b")][..],
                "a reason broken by a paragraph",
            ),
        ] {
            let mut flags: BTreeMap<&str, String> = given
                .iter()
                .map(|&(flag, value)| (flag, value.to_owned()))
                .collect();
            flags.insert("--miss", AT.to_owned());
            flags.insert("--ledgers", nowhere.display().to_string());
            let failed = named(&flags).expect_err("it was taken");
            assert!(
                matches!(failed.exit, Exit::Usage),
                "{what} wasn't refused as usage"
            );
        }
    }

    /// A change still to merge and run here mends nothing yet, so a miss
    /// said fixed with none to name can't name one too.
    #[test]
    fn a_miss_said_fixed_with_its_fix_still_to_run_is_refused() {
        let path = ledger("fixed-and-fix", &format!(r#"{{"at":"{AT}"}}"#));
        let failed = named(&flags(&path, &[("--fixed", "x"), ("--fix", "core #1")]))
            .expect_err("it was taken");
        assert!(
            matches!(failed.exit, Exit::Usage) && failed.what.contains("takes no --fix"),
            "a fix still to run beside --fixed wasn't refused for it: {}",
            failed.what
        );
        let kept = fs::read_to_string(&path).expect("the ledger");
        assert!(
            !kept.contains("fixed"),
            "the refused fix was written: {kept}"
        );
    }

    /// The same said in two calls, either way round, through either writer
    /// (by its time alone, or written again with its owner and what), is
    /// refused too, and leaves the line as the first call wrote it.
    #[test]
    fn a_fix_and_a_how_said_in_two_calls_are_refused() {
        let owned = json!({"at": AT, "what": "w", "owner": "ABC123",
            "heard_by": super::owned::OWNER})
        .to_string();
        let writing: [(&'static str, &str); 2] = [("--owner", "ABC123"), ("--what", "w")];
        for (writer, (first, then)) in [
            (0, (("--fix", "core #1"), ("--fixed", "x"))),
            (0, (("--fixed", "x"), ("--fix", "core #1"))),
            (2, (("--fix", "core #1"), ("--fixed", "x"))),
            (2, (("--fixed", "x"), ("--fix", "core #1"))),
        ] {
            let path = ledger(&format!("two-calls{writer}{}", first.0), &owned);
            let said = |one| [&writing[..writer], &[one][..]].concat();
            named(&flags(&path, &said(first))).expect("the first said");
            let was = fs::read_to_string(&path).expect("the ledger");
            let failed = named(&flags(&path, &said(then))).expect_err("the second taken");
            assert!(
                matches!(failed.exit, Exit::Usage) && failed.what.contains("still to run"),
                "{then:?} after {first:?}, {writer} flags written, wasn't refused for it: {}",
                failed.what
            );
            assert_eq!(
                fs::read_to_string(&path).expect("the ledger"),
                was,
                "the refused {then:?} was written"
            );
        }
    }

    /// A heard miss pain-points closed on its landing is judged by the
    /// check it ran, so a how beside it is refused, saying so rather than
    /// blaming its owner for a fix still to run, and the line is kept.
    #[test]
    fn a_heard_miss_closed_on_its_landing_takes_no_how() {
        let landed = json!({"at": AT, "heard_by": "pain-points", "check": "core #1",
            "closed_by": "abc"})
        .to_string();
        let path = ledger("landed", &landed);
        let failed = named(&flags(&path, &[("--fixed", "x")])).expect_err("taken");
        assert!(
            matches!(failed.exit, Exit::Usage)
                && failed.what.contains("closed by the check its landing ran"),
            "a how beside a landed check wasn't refused for it: {}",
            failed.what
        );
        assert_eq!(
            fs::read_to_string(&path).expect("the ledger"),
            landed,
            "the refused how was written"
        );
    }

    /// A how written by hand with no time stays open, as cadence reads
    /// it, so saying it again gives it its time rather than "already".
    #[test]
    fn a_how_written_with_no_time_gets_its_time_when_said_again() {
        for (field, said) in [
            ("fixed", Said::Fixed { how: "x", at_ms: 7 }),
            ("none", Said::NoMiss { why: "x", at_ms: 7 }),
        ] {
            let path = ledger(
                &format!("untimed-{field}"),
                &json!({"at": AT, field: "x"}).to_string(),
            );
            let told = name_in(&path, AT, said).expect("said");
            let kept = fs::read_to_string(&path).expect("the ledger");
            let line: Value = serde_json::from_str(kept.trim()).expect("the miss's line");
            assert_eq!(
                (told.contains("already"), &line[format!("{field}_at_ms")]),
                (false, &json!(7)),
                "a {field} with no time was taken as said: {told}"
            );
        }
    }

    /// The flags of `pain-points test` for the miss at `AT` in the ledger
    /// at `path`, with `given`.
    pub(super) fn flags(
        path: &Path,
        given: &[(&'static str, &str)],
    ) -> BTreeMap<&'static str, String> {
        let folder = path.parent().expect("the ledger's folder");
        let mut flags: BTreeMap<&str, String> = given
            .iter()
            .map(|&(flag, value)| (flag, value.to_owned()))
            .collect();
        flags.insert("--miss", AT.to_owned());
        flags.insert("--ledgers", folder.display().to_string());
        flags.insert("--routes", folder.display().to_string());
        flags
    }

    #[test]
    fn a_miss_is_never_given_to_a_cell_the_routes_never_send_to() {
        let heard = json!({"at": AT, "owner": "WCJQSG", "heard_by": "x"});
        let path = ledger("moved-refused", &format!("{heard}\n"));
        let folder = path.parent().expect("the ledger's folder");
        let routes = r#"{"from":"EAR001","never":["VOID01"]}"#;
        fs::write(folder.join("routes.json"), routes).expect("the routes");
        let refused = named(&flags(&path, &[("--owner", "void01")])).expect_err("it moved");
        assert!(
            matches!(refused.exit, Exit::Usage),
            "a move to a cell never sent to wasn't refused as usage"
        );
        let kept = fs::read_to_string(&path).expect("the ledger");
        assert_eq!(
            kept,
            format!("{heard}\n"),
            "a refused move changed the ledger"
        );
        let written = [
            ("--owner", "VOID01"),
            ("--what", "a search walked his folders"),
        ];
        let mut flags = flags(&path, &written);
        flags.insert("--miss", "2026-11-14T18:00:00-05:00".to_owned());
        let refused = named(&flags).expect_err("it was written");
        assert!(
            matches!(refused.exit, Exit::Usage),
            "a miss written for a cell never sent to wasn't refused as usage"
        );
    }

    #[test]
    fn a_heard_miss_moves_to_the_cell_holding_its_fix_and_keeps_whose_it_was() {
        let heard = json!({"at": AT, "words": "stop", "owner": "WCJQSG", "heard_by": "x"});
        let path = ledger("moved", &format!("{heard}\n"));
        let read = |path: &Path| -> Value {
            let kept = fs::read_to_string(path).expect("the ledger");
            serde_json::from_str(kept.trim()).expect("the miss's line")
        };
        let said = named(&flags(&path, &[("--owner", "KP0L6A")])).expect("moved");
        assert!(
            said.contains("now is KP0L6A's"),
            "it didn't say where the miss moved: {said}"
        );
        let line = read(&path);
        assert_eq!(
            (&line["owner"], &line["owned_before"], &line["words"]),
            (&json!("KP0L6A"), &json!(["WCJQSG"]), &json!("stop")),
            "the miss didn't move, keeping whose it was and his words: {line}"
        );
        let again = named(&flags(&path, &[("--owner", "KP0L6A")])).expect("moved again");
        assert!(
            again.contains("already"),
            "moving it twice said nothing of it: {again}"
        );
        let test = "core modules/x/src/y.rs a_test";
        named(&flags(&path, &[("--owner", "85PKB2"), ("--test", test)])).expect("tested");
        let line = read(&path);
        assert_eq!(
            (&line["owner"], &line["owned_before"], &line["test"]),
            (&json!("85PKB2"), &json!(["WCJQSG", "KP0L6A"]), &json!(test)),
            "a move with its test didn't take both, keeping each owner before: {line}"
        );
    }

    #[test]
    fn a_test_named_with_the_owner_it_has_says_it_stays_theirs_not_moved() {
        let heard = json!({"at": AT, "owner": "KP0L6A", "heard_by": "x"});
        let path = ledger("kept-owner", &format!("{heard}\n"));
        let test = "core modules/x/src/y.rs a_test";
        let said =
            named(&flags(&path, &[("--owner", "kp0l6a"), ("--test", test)])).expect("tested");
        assert!(
            said.contains("now names its test") && said.contains("is still kp0l6a's"),
            "a test named with the owner it had read as a move: {said}"
        );
        let kept = fs::read_to_string(&path).expect("the ledger");
        let line: Value = serde_json::from_str(kept.trim()).expect("the miss's line");
        assert!(
            line.get("owned_before").is_none(),
            "a miss kept by its owner gained an owner before: {line}"
        );
    }

    #[test]
    fn a_move_reads_a_cell_whatever_its_case_and_keeps_an_owner_before_not_listed() {
        let heard = json!({"at": AT, "owner": "KP0L6A", "owned_before": "WCJQSG"});
        let path = ledger("moved-cased", &format!("{heard}\n"));
        let read = |path: &Path| -> Value {
            let kept = fs::read_to_string(path).expect("the ledger");
            serde_json::from_str(kept.trim()).expect("the miss's line")
        };
        let said = named(&flags(&path, &[("--owner", "kp0l6a")])).expect("moved");
        assert!(
            said.contains("already"),
            "the same cell in small letters was read as another: {said}"
        );
        assert_eq!(
            read(&path)["owner"],
            json!("KP0L6A"),
            "a move to the same cell wrote its owner again"
        );
        named(&flags(&path, &[("--owner", "85PKB2")])).expect("moved");
        let line = read(&path);
        assert_eq!(
            (&line["owner"], &line["owned_before"]),
            (&json!("85PKB2"), &json!(["WCJQSG", "KP0L6A"])),
            "an owner before written as no list was lost: {line}"
        );
    }

    #[test]
    fn a_miss_with_no_owner_moves_with_none_before() {
        let path = ledger("moved-unowned", &format!("{{\"at\":\"{AT}\"}}\n"));
        named(&flags(&path, &[("--owner", "KP0L6A")])).expect("moved");
        let kept = fs::read_to_string(&path).expect("the ledger");
        let line: Value = serde_json::from_str(kept.trim()).expect("the miss's line");
        assert_eq!(
            (&line["owner"], &line["owned_before"]),
            (&json!("KP0L6A"), &Value::Null),
            "a miss owned by no one gained an owner before: {line}"
        );
    }

    #[test]
    fn a_time_with_no_miss_or_two_names_none() {
        let one = format!("{{\"at\":\"{AT}\"}}\n");
        for (text, what) in [("", "no miss"), (&*one.repeat(2), "two misses")] {
            let path = ledger("unnamed", text);
            let failed = name_in(&path, AT, Said::Test("core a b")).expect_err("named a test");
            assert!(
                matches!(failed.exit, Exit::NotFound),
                "{what} at the time wasn't refused as not found"
            );
            assert_eq!(
                fs::read_to_string(&path).expect("the ledger"),
                text,
                "{what}: the ledger was changed"
            );
        }
    }

    #[test]
    fn a_miss_closed_in_error_opens_again_keeping_what_closed_it() {
        // On 1 December a miss was said fixed before its owner said so,
        // and only a hand could take it back.
        let closed = format!(
            "{{\"at\":\"{AT}\",\"owner\":\"8VBQXO\",\"fixed\":\"a strip\",\"fixed_at_ms\":5}}\n"
        );
        let path = ledger("opened", &closed);
        let why = "closed before its owner said it was fixed";
        let said = named(&flags(&path, &[("--open", why)])).expect("opened");
        let line: Value =
            serde_json::from_str(fs::read_to_string(&path).expect("the ledger").trim())
                .expect("a line");
        assert!(
            line.get("fixed").is_none()
                && line.get("fixed_at_ms").is_none()
                && line["reopened"] == why
                && line["reopened_at_ms"].is_i64()
                && line["reopened_from"] == json!({"fixed": "a strip", "fixed_at_ms": 5})
                && said.contains("is open again"),
            "a miss opened again kept what closed it, or lost it: {line} ({said})"
        );
        // Opened again for the same reason, it is open already.
        let again = named(&flags(&path, &[("--open", why)])).expect("opened again");
        assert!(
            again.contains("already"),
            "an open miss read as opened anew: {again}"
        );
        // Closed and opened once more, the first opening is kept.
        named(&flags(&path, &[("--none", "no pain after all")])).expect("closed again");
        named(&flags(&path, &[("--open", "it was one")])).expect("opened twice");
        let line: Value =
            serde_json::from_str(fs::read_to_string(&path).expect("the ledger").trim())
                .expect("a line");
        assert!(
            line["reopened"] == "it was one"
                && line["reopened_from"]["none"] == "no pain after all"
                && line["reopened_before"][0]["reopened"] == why
                && line["reopened_before"][0]["reopened_from"]
                    == json!({"fixed": "a strip", "fixed_at_ms": 5}),
            "a second opening lost the first: {line}"
        );
        // A check its owner's fix named is taken back with the rest.
        let checked =
            format!("{{\"at\":\"{AT}\",\"owner\":\"8VBQXO\",\"test\":\"t\",\"check\":\"c\"}}\n");
        let path = ledger("opened-checked", &checked);
        named(&flags(&path, &[("--open", why)])).expect("a checked miss opened");
        let line: Value =
            serde_json::from_str(fs::read_to_string(&path).expect("the ledger").trim())
                .expect("a line");
        assert!(
            line.get("check").is_none()
                && line["reopened_from"] == json!({"test": "t", "check": "c"}),
            "an opened miss kept the check that closes it: {line}"
        );
        // One its landing closed is refused, the ledger as it was.
        let landed = format!(
            "{{\"at\":\"{AT}\",\"owner\":\"8VBQXO\",\"test\":\"t\",\
             \"check\":\"c\",\"closed_by\":\"abc\"}}\n"
        );
        let path = ledger("opened-landed", &landed);
        let failed = named(&flags(&path, &[("--open", why)])).expect_err("opened a landed miss");
        assert!(
            matches!(failed.exit, Exit::Usage)
                && failed.what.contains("landed in abc")
                && fs::read_to_string(&path).expect("the ledger") == landed,
            "a miss its landing closed was opened: {}",
            failed.what
        );
        // One nothing closed is refused, the ledger as it was.
        let open = format!("{{\"at\":\"{AT}\",\"owner\":\"8VBQXO\"}}\n");
        let path = ledger("unopened", &open);
        let failed = named(&flags(&path, &[("--open", why)])).expect_err("opened an open miss");
        assert!(
            matches!(failed.exit, Exit::Usage)
                && fs::read_to_string(&path).expect("the ledger") == open,
            "a miss nothing closed was opened: {}",
            failed.what
        );
        // Nor is it opened beside what would close it, or on two lines; a
        // miss its owner wrote takes a fix, but not beside an opening.
        let written = format!(
            "{{\"at\":\"{AT}\",\"heard_by\":\"{}\",\"test\":\"core a b\"}}\n",
            owned::OWNER
        );
        let path = ledger("opened-with-a-fix", &written);
        let given = [("--open", why), ("--fix", "core #6470")];
        let failed = named(&flags(&path, &given)).expect_err("opened with a fix");
        assert!(
            matches!(failed.exit, Exit::Usage)
                && fs::read_to_string(&path).expect("the ledger") == written,
            "a miss its owner wrote was opened with a fix: {}",
            failed.what
        );
        for given in [
            &[("--open", why), ("--none", "no pain")][..],
            &[("--open", why), ("--fix", "core #6470")][..],
            &[("--open", "a\nb")][..],
        ] {
            let path = ledger("opened-wrongly", &closed);
            let failed = named(&flags(&path, given)).expect_err("opened wrongly");
            assert!(
                matches!(failed.exit, Exit::Usage)
                    && fs::read_to_string(&path).expect("the ledger") == closed,
                "{given:?} was taken: {}",
                failed.what
            );
        }
    }

    #[test]
    fn a_clock_time_names_the_one_miss_of_the_day_in_its_minute() {
        // On 1 December an owner was refused `--miss 18:05`, the time the
        // ask showed, as no line's time is a clock time alone.
        let now_ms = "2026-12-01T20:00:00-05:00"
            .parse::<jiff::Timestamp>()
            .expect("a time")
            .as_millisecond();
        let line = |at: &str| format!("{{\"at\":\"{at}\",\"owner\":\"IKQ63G\"}}\n");
        let (that, later, days_ago) = (
            "2026-12-01T18:05:12-05:00",
            "2026-12-01T18:08:00-05:00",
            "2026-11-29T18:05:00-05:00",
        );
        let text = [days_ago, that, later].map(line).concat();
        let path = ledger("clock", &text);
        let why = Said::NoMiss {
            why: "a new ruling, not a hurt",
            at_ms: now_ms,
        };
        let said = name_in_at(&path, "18:05", why, now_ms).expect("named by its clock time");
        let after = fs::read_to_string(&path).expect("the ledger");
        let none: Vec<(&str, bool)> = after
            .lines()
            .map(|line| {
                let read: Value = serde_json::from_str(line).expect("a line");
                (
                    if line.contains(that) { that } else { "other" },
                    read.get("none").is_some(),
                )
            })
            .collect();
        assert_eq!(
            none,
            [("other", false), (that, true), ("other", false)],
            "a clock time named another miss than the day's one in its minute: {said}"
        );
        assert!(
            said.contains(that),
            "what it said didn't name the miss whole: {said}"
        );
        // More of the day in one minute are each named with whose it is,
        // where its line names an owner plainly, and none is taken: on 6
        // December an owner refused for two couldn't tell its own.
        let twice = format!(
            "{text}{{\"at\":\"2026-12-01T18:05:40-05:00\",\"owner\":\"8VBQXO\"}}\n\
             {{\"at\":\"2026-12-01T18:05:51-05:00\",\"owner\":\"a\\u202eb\"}}\n"
        );
        let path = ledger("clock-twice", &twice);
        let failed = name_in_at(&path, "18:05", why, now_ms).expect_err("took one of two");
        let each = format!(
            "{that} (IKQ63G's), 2026-12-01T18:05:40-05:00 (8VBQXO's), 2026-12-01T18:05:51-05:00"
        );
        assert!(
            matches!(failed.exit, Exit::NotFound)
                && failed.what.ends_with(&each)
                && !failed.what.contains(days_ago)
                && fs::read_to_string(&path).expect("the ledger") == twice,
            "misses in one minute weren't refused naming each with its owner: {}",
            failed.what
        );
        let failed = name_in_at(&path, "18:30", why, now_ms).expect_err("named none");
        assert!(
            matches!(failed.exit, Exit::NotFound),
            "a clock time of no miss wasn't refused"
        );
        // A line whose time is that clock time alone, as a hand may write
        // one, is named by it whole before the day's in its minute.
        let path = ledger("clock-exact", &format!("{text}{}", line("18:05")));
        name_in_at(&path, "18:05", why, now_ms).expect("named its line");
        let none: Vec<bool> = fs::read_to_string(&path)
            .expect("the ledger")
            .lines()
            .map(|line| line.contains("\"none\""))
            .collect();
        assert_eq!(
            none,
            [false, false, false, true],
            "a clock time named the day's miss over the line at that time whole"
        );
    }

    #[test]
    fn a_test_is_repository_path_and_name() {
        assert!(
            shaped("core modules/x/src/y.rs a_test"),
            "a test was refused"
        );
        assert!(
            shaped("world areas/x/test.rb a test of many words"),
            "words were refused"
        );
        for test in [
            "",
            "core",
            "core modules/x.rs",
            "core --output=x a",
            "core  a",
            "core a.rs a\nb",
            "\"\" a.rs a",
        ] {
            assert!(!shaped(test), "\"{test}\" was taken as a test");
        }
    }
}
