//! What Joel is shown: one row per stop standing, per alert he hasn't
//! acted on, and per resume someone else asked him for, as `pineapple
//! serve` hands them to the launcher's Needs You, each with the presses
//! it offers (src/acts.rs takes them back).
//!
//! - A stop standing offers Resume, and Widen to everything unless it
//!   already reaches everything. Narrow isn't offered: one press can't
//!   say narrower to what, so Joel says the safe word again with words.
//! - An ask to stop without the phrase, a joke waved off, and the phrase
//!   without his tag each offer Stop, reaching what a stop said there
//!   would, and Dismiss. Those in one thread with one verdict are one
//!   row, counted, so a busy thread is one row and not many.
//! - Someone else's "pineapple resume" offers Approve, resuming what it
//!   reaches, and Dismiss.
//!
//! A row stays until it's acted on, its stop resumed, or its alert a
//! week old; an alert acted on comes back only for a saying heard since.
//! Each row says whether it's in shadow, which the server never serves
//! and only writes down (src/serve.rs).
//!
//! Resume and Approve are served costly, so the launcher asks once
//! before either: each undoes someone's safe word, which Joel counts as
//! of significant consequence, while a stop or a dismissal acts at once.
//! A stop also says how many sessions it parked, as the harness writes
//! them to parked.jsonl, so For You weighs it by the work waiting on it,
//! and names each other machine that couldn't take it when last given it
//! (src/pause/carry.rs), whose agents may not have stopped, until each
//! has.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::{Value, json};

use crate::pause::carry;
use crate::record;
use crate::resume::{self, Standing};
use crate::vocabulary::Words;

/// The kind of every record the server keeps.
pub const KIND: &str = "pineapple";

/// How long an alert is offered, in milliseconds: a week, so one heard
/// while Joel was away is still there when he's back.
const OFFERED_FOR: u64 = 7 * 24 * 60 * 60 * 1000;

/// What's kept on disk that the rows are made of.
#[derive(Debug, Default)]
pub struct Kept {
    /// The stops standing.
    pub stops: Vec<Standing>,
    /// Every decision's line, as the reader wrote it.
    pub decisions: Vec<Value>,
    /// Every press Joel made, as acts.rs wrote it.
    pub acted: Vec<Value>,
    /// Every session a live stop parked, as the harness wrote it.
    pub parked: Vec<Value>,
    /// Each other machine that couldn't take a stop when last given it,
    /// by the stop's id.
    pub unreached: BTreeMap<String, Vec<String>>,
}

/// What's kept under the state folder `state`: stops/, decisions.jsonl,
/// acted.jsonl, parked.jsonl and what each stop's machines were given
/// under carried/; a torn line is skipped, as everywhere else.
#[must_use]
pub fn kept(state: &Path) -> Kept {
    let stops = resume::standing(&state.join("stops"));
    let unreached = stops
        .iter()
        .filter_map(|stop| {
            let name = stop.file.file_stem()?.to_string_lossy().into_owned();
            let machines = carry::unreached(state, &name);
            (!machines.is_empty()).then(|| (stop.id.clone(), machines))
        })
        .collect();
    Kept {
        stops,
        decisions: record::read(&state.join("decisions.jsonl")),
        acted: record::read(&state.join("acted.jsonl")),
        parked: record::read(&state.join("parked.jsonl")),
        unreached,
    }
}

/// The rows of what's kept at `now` (milliseconds since the epoch), the
/// oldest first, each titled in `words`.
#[must_use]
pub fn rows(kept: &Kept, now: u64, words: &Words) -> Vec<Value> {
    let mut rows: Vec<Value> = kept
        .stops
        .iter()
        .map(|stop| stop_row(stop, kept, words))
        .collect();
    rows.extend(alert_rows(kept, now, words));
    rows.sort_by_key(|row| row["since"].as_u64().unwrap_or(0));
    rows
}

fn text<'a>(value: &'a Value, field: &str) -> &'a str {
    value[field].as_str().unwrap_or_default()
}

/// How many characters of what was said a row carries: enough to know the
/// saying by, while the whole of it is at the row's link.
const GIST: usize = 280;

/// Whether a character parts the words shown of what was said, as a
/// space does: whitespace; a control character, since a NUL can't be
/// passed to the program that shows Joel's notice; or a mark turning the
/// text's direction, which would show its words in another order than
/// they were said.
fn parts(c: char) -> bool {
    c.is_whitespace()
        || c.is_control()
        || matches!(
            c,
            '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}'
        )
        || matches!(c, '\u{2066}'..='\u{2069}')
}

/// Words taken from what was said, such as a row's title naming what a
/// stop reaches, on one line with no character [`parts`] names.
fn shown(said: &str) -> String {
    said.split(parts)
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// What was said, as a row, its notice and Joel's phone show it: on one
/// line as [`shown`] makes it, and cut after [`GIST`] characters, so a
/// long comment heard costs the launcher and his notices no more than a
/// short one. A row's title is cut the same way, since anyone saying a
/// stop may name as many reaches as they like.
fn gist(said: &str) -> String {
    let line = shown(said);
    match line.char_indices().nth(GIST) {
        Some((cut, _)) => format!("{} ...", line[..cut].trim_end()),
        None => line,
    }
}

/// What was said, as its sayer wrote it. Slack's API sends a message
/// with its `&`, `<` and `>` as entities, kept as given in a record, so
/// a saying from Slack has them read back before a row shows it; each
/// surface that marks text up escapes it again for itself. A saying from
/// anywhere else is kept as it came.
fn as_written(key: &str, said: &str) -> String {
    if key.starts_with("slack:") {
        said.replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&amp;", "&")
    } else {
        said.to_owned()
    }
}

fn strings(value: &Value, field: &str) -> Vec<String> {
    value[field]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

fn act(verb: &str, key: &str) -> Value {
    let costly = matches!(verb, "resume" | "approve");
    json!({
        "key": format!("verb:{KIND}:{verb}"),
        "ask": {"ask": verb, "key": key},
        "costly": costly,
    })
}

/// How many sessions the stop `id` parked, each counted once however
/// often it was parked again.
fn parked(id: &str, kept: &Kept) -> usize {
    kept.parked
        .iter()
        .filter(|line| line["stop"] == id)
        .filter_map(|line| line["session"].as_str())
        .collect::<BTreeSet<_>>()
        .len()
}

fn who(by_joel: bool, words: &Words) -> String {
    words.fill(if by_joel { "you" } else { "someone" }, &[])
}

/// A title read as a sentence: the vocabulary says a word in lower case
/// wherever it may stand, so one opening a title takes its capital here.
fn sentence(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

/// Each saying among `lines` once, in the order each was first written
/// down: as it was last written, heard when it first was. A round
/// weighed again, its mark never kept, writes a message's line a second
/// time, and that is the same saying, no later than it was; what the
/// later weighing made of it is what a row shows and Joel's press takes
/// (src/acts.rs). A line that gives no key is a saying of its own.
fn sayings<'a>(lines: impl Iterator<Item = &'a Value>) -> Vec<Value> {
    let heard = |line: &Value| line["heard_at"].as_u64().unwrap_or(0);
    let mut places: BTreeMap<&str, usize> = BTreeMap::new();
    let mut said: Vec<Value> = Vec::new();
    for line in lines {
        let place = match text(line, "key") {
            "" => said.len(),
            key => *places.entry(key).or_insert(said.len()),
        };
        if place == said.len() {
            said.push(line.clone());
            continue;
        }
        let first = heard(&said[place]).min(heard(line));
        said[place] = line.clone();
        if let Some(fields) = said[place].as_object_mut() {
            fields.insert("heard_at".to_owned(), json!(first));
        }
    }
    said
}

fn stop_row(stop: &Standing, kept: &Kept, words: &Words) -> Value {
    let decisions = &kept.decisions;
    let record = &stop.record;
    let key = format!("{KIND}:{}", stop.id);
    let reaches = strings(record, "reaches");
    let everything = reaches.iter().any(|reach| reach == "everything");
    let by_joel = record["by_joel"] == true;
    let fell_back = record["fell_back"] == true;
    let who = who(by_joel, words);
    let mut title = sentence(&if everything && fell_back {
        words.fill("stoppedAll", &[("who", &who)])
    } else {
        words.fill(
            "stopped",
            &[("reach", &said_reaches(&reaches, words)), ("who", &who)],
        )
    });
    let unreached = kept.unreached.get(&stop.id).cloned().unwrap_or_default();
    if !unreached.is_empty() {
        title.push_str(&words.fill("unreached", &[("machines", &unreached.join(", "))]));
    }
    let heard_at = record["heard_at"].as_u64().unwrap_or(0);
    // Said again in its thread since, so Joel's row counts the repeats
    // nobody was answered for: each once, by when it was first heard, so
    // a stop said before this one and written again after is no repeat.
    let thread = decisions
        .iter()
        .find(|line| line["key"] == stop.id.as_str())
        .map(|line| text(line, "thread"));
    let repeats = sayings(decisions.iter().filter(|line| {
        thread.is_some_and(|thread| !thread.is_empty() && line["thread"] == thread)
            && line["verdict"] == "stop"
            && line["key"] != stop.id.as_str()
    }))
    .iter()
    .filter(|said| said["heard_at"].as_u64().unwrap_or(0) >= heard_at)
    .count();
    let mut acts = vec![act("resume", &key)];
    if !everything {
        acts.push(act("widen", &key));
    }
    json!({
        "key": key,
        "kind": KIND,
        "what": "stop",
        "title": gist(&title),
        "since": heard_at,
        "stop": stop.id,
        "saying": stop.id,
        "link": text(record, "where"),
        "words": gist(&as_written(&stop.id, text(record, "words"))),
        "said_by": text(record, "said_by"),
        "by_joel": by_joel,
        "reaches": reaches,
        "fell_back": fell_back,
        "count": repeats + 1,
        "parked": parked(&stop.id, kept),
        "unreached": unreached,
        "shadow": record["shadow"] != false,
        "acts": acts,
    })
}

/// What a verdict Joel is alerted to is named in a row, and its title's
/// word; none for a verdict that isn't one.
fn alerted(verdict: &str) -> Option<(&'static str, &'static str)> {
    match verdict {
        "stop-asked" => Some(("asked", "asked")),
        "waved:joke" => Some(("joke", "joke")),
        "waved:no-tag" => Some(("no-tag", "noTag")),
        "waved:unopened" => Some(("unopened", "unopened")),
        "resume-asked" => Some(("resume", "resumeAsked")),
        _ => None,
    }
}

fn alert_rows(kept: &Kept, now: u64, words: &Words) -> Vec<Value> {
    let last_act = |key: &str| {
        kept.acted
            .iter()
            .filter(|line| line["key"] == key)
            .filter_map(|line| line["at"].as_u64())
            .max()
    };
    let mut groups: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
    let said = sayings(kept.decisions.iter());
    for line in &said {
        let Some((what, _)) = alerted(text(line, "verdict")) else {
            continue;
        };
        let heard_at = line["heard_at"].as_u64().unwrap_or(0);
        // Only his own account's words that didn't open with the phrase
        // are shown to him, since they may have been his stop.
        let his = line["by_joel"] == true && what != "unopened";
        if his || heard_at.saturating_add(OFFERED_FOR) < now {
            continue;
        }
        let thread = match text(line, "thread") {
            "" => text(line, "key"),
            thread => thread,
        };
        groups
            .entry(format!("{KIND}:{what}:{thread}"))
            .or_default()
            .push(line);
    }
    groups
        .into_iter()
        .filter_map(|(key, mut said)| {
            if let Some(acted) = last_act(&key) {
                said.retain(|line| line["heard_at"].as_u64().unwrap_or(0) > acted);
            }
            said.sort_by_key(|line| line["heard_at"].as_u64().unwrap_or(0));
            let latest = *said.last()?;
            Some(alert_row(&key, latest, said.len(), words))
        })
        .collect()
}

fn alert_row(key: &str, latest: &Value, count: usize, words: &Words) -> Value {
    let (what, word) = alerted(text(latest, "verdict")).unwrap_or_default();
    let resuming = what == "resume";
    // A resume asked for names what it resumes; anything else names what
    // a stop said there would have reached, for Joel's Stop.
    let (reaches, fell_back) = if resuming {
        (strings(latest, "reaches"), latest["fell_back"] == true)
    } else {
        (
            strings(latest, "would_reach"),
            latest["would_fall_back"] == true,
        )
    };
    let title = sentence(&words.fill(
        word,
        &[
            ("who", &who(latest["by_joel"] == true, words)),
            ("reach", &said_reaches(&reaches, words)),
        ],
    ));
    let acts = if resuming {
        vec![act("approve", key), act("dismiss", key)]
    } else {
        vec![act("stop", key), act("dismiss", key)]
    };
    json!({
        "key": key,
        "kind": KIND,
        "what": what,
        "title": gist(&title),
        "since": latest["heard_at"].as_u64().unwrap_or(0),
        "saying": text(latest, "key"),
        "link": text(latest, "link"),
        "words": gist(&as_written(text(latest, "key"), text(latest, "text"))),
        "said_by": text(latest, "author"),
        "said_at": text(latest, "said_at"),
        "by_joel": false,
        "reaches": reaches,
        "fell_back": fell_back,
        "count": count,
        "shadow": latest["shadow"] != false,
        "acts": acts,
    })
}

/// What stops reach, said as the launcher's words say each, and joined.
#[must_use]
pub fn said_reaches(reaches: &[String], words: &Words) -> String {
    let said: Vec<String> = reaches
        .iter()
        .map(|reach| said_reach(reach, words))
        .collect();
    said.join(", ")
}

/// One reach, as `pr:owner/name#12` or `quest:ID`, in the launcher's
/// words; one of a kind it doesn't know is said as it's written.
#[must_use]
pub fn said_reach(reach: &str, words: &Words) -> String {
    let (kind, rest) = reach.split_once(':').unwrap_or((reach, ""));
    let said = match kind {
        "everything" => Some(words.fill("reach:everything", &[])),
        "pr" => rest
            .rsplit_once('#')
            .map(|(repo, number)| words.fill("reach:pr", &[("repo", repo), ("number", number)])),
        "branch" => rest.split_once('@').map(|(repo, branch)| {
            words.fill("reach:branch", &[("repo", repo), ("branch", branch)])
        }),
        "repo" => Some(words.fill("reach:repo", &[("repo", rest)])),
        "quest" => Some(words.fill("reach:quest", &[("quest", rest)])),
        "realm" => Some(words.fill("reach:realm", &[("realm", rest)])),
        "named" => Some(words.fill("reach:named", &[("name", rest)])),
        _ => None,
    };
    said.filter(|said| !said.is_empty())
        .unwrap_or_else(|| reach.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    mod twice;

    #[test]
    fn what_was_said_is_shown_on_one_line_and_cut_when_long() {
        assert_eq!(
            gist("@joel pineapple override"),
            "@joel pineapple override",
            "a short saying is shown as said"
        );
        assert_eq!(
            gist("pineapple override\n\n  on this one\n"),
            "pineapple override on this one",
            "its lines are joined into one"
        );
        assert_eq!(
            gist("pineapple\u{0}override \u{1b}[2J\u{7f}now"),
            "pineapple override [2J now",
            "control characters part words and are never shown"
        );
        assert_eq!(
            gist("pineapple \u{202e}edirrevo\u{202c} \u{2067}now\u{2069}"),
            "pineapple edirrevo now",
            "a mark turning the text's direction parts words too, so it's shown as said"
        );
        // Its 280th byte falls inside a letter, so a cut by bytes fails.
        assert_eq!(
            gist(&format!("x{}", "\u{e9}".repeat(500))),
            format!("x{} ...", "\u{e9}".repeat(279)),
            "a long one is cut after 280 letters, on a letter's edge, saying it was"
        );
        assert_eq!(
            gist(&format!("{} {}", "a".repeat(279), "b".repeat(9))),
            format!("{} ...", "a".repeat(279)),
            "a cut just after a space leaves no space before its mark"
        );
        assert_eq!(
            gist(&"x".repeat(280)),
            "x".repeat(280),
            "one just as long is shown whole"
        );
    }

    fn words() -> Words {
        Words::of(&[
            ("you", "you"),
            ("someone", "someone"),
            ("stopped", "{who} stopped agents on {reach}"),
            ("stoppedAll", "{who} stopped all agents"),
            ("unreached", ", not yet on {machines}"),
            ("asked", "{who} asked for a stop"),
            ("joke", "{who} joked, on {reach}"),
            ("noTag", "{who} didn't tag you"),
            ("unopened", "{who} named the safe word mid-text, on {reach}"),
            ("resumeAsked", "{who} asked to resume {reach}"),
            ("reach:everything", "everything"),
            ("reach:pr", "pull request {repo}#{number}"),
            ("reach:repo", "the {repo} repository"),
            ("reach:branch", "branch {branch} of {repo}"),
            ("reach:quest", "quest {quest}"),
            ("reach:realm", "the {realm} realm"),
            ("reach:named", "{name}"),
        ])
    }

    fn standing(id: &str, reaches: &[&str], fell_back: bool) -> Standing {
        Standing {
            id: id.to_owned(),
            file: id.into(),
            record: json!({"id": id, "shadow": false, "reaches": reaches,
                "fell_back": fell_back, "heard_at": 10, "said_by": "U0OTHER001",
                "where": "https://example.slack.com/archives/C1/p1", "words": "pineapple override",
                "by_joel": false, "resumed": null}),
        }
    }

    fn line(key: &str, thread: &str, verdict: &str, heard_at: u64) -> Value {
        json!({"key": key, "thread": thread, "verdict": verdict, "heard_at": heard_at,
            "by_joel": false, "shadow": false, "text": "pineapple override jk",
            "link": "https://example.slack.com/archives/C1/p2", "author": "U0OTHER001",
            "reaches": [], "would_reach": ["pr:example/shop#12"], "would_fall_back": false})
    }

    fn verbs(row: &Value) -> Vec<&str> {
        row["acts"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|one| one["ask"]["ask"].as_str())
            .collect()
    }

    #[test]
    fn a_stop_offers_resume_and_widen_and_counts_its_repeats() {
        let kept = Kept {
            stops: vec![standing("slack:C1:1.0", &["pr:example/shop#12"], false)],
            decisions: vec![
                line("slack:C1:1.0", "slack:C1:0.5", "stop", 10),
                line("slack:C1:2.0", "slack:C1:0.5", "stop", 20),
            ],
            acted: Vec::new(),
            parked: vec![
                json!({"stop": "slack:C1:1.0", "session": "s1"}),
                json!({"stop": "slack:C1:1.0", "session": "s1"}),
                json!({"stop": "slack:C1:1.0", "session": "s2"}),
                json!({"stop": "slack:C9:9.0", "session": "s3"}),
            ],
            ..Kept::default()
        };
        let rows = rows(&kept, 30, &words());
        assert_eq!(rows.len(), 1, "one row: the repeat isn't a stop of its own");
        let row = &rows[0];
        assert_eq!(row["key"], "pineapple:slack:C1:1.0", "keyed by its stop");
        assert_eq!(
            row["title"], "Someone stopped agents on pull request example/shop#12",
            "titled in the launcher's words, with no ids"
        );
        assert_eq!(row["count"], 2, "said twice in its thread");
        assert_eq!(verbs(row), ["resume", "widen"], "resume and widen");
        assert_eq!(row["acts"][0]["costly"], true, "a resume asks once first");
        assert_eq!(row["acts"][1]["costly"], false, "a widen acts at once");
        assert_eq!(row["parked"], 2, "two sessions parked, each once");
        assert_eq!(row["shadow"], false, "a live stop is served");
    }

    #[test]
    fn a_long_saying_is_its_gist_in_a_stops_row_and_an_alerts() {
        let said = format!("pineapple override\n{}", "and more ".repeat(50));
        let mut stop = standing("slack:C1:1.0", &["pr:example/shop#12"], false);
        stop.record["words"] = json!(said);
        let mut joke = line("slack:C1:2.0", "slack:C2:0.5", "waved:joke", 20);
        joke["text"] = json!(said);
        let kept = Kept {
            stops: vec![stop],
            decisions: vec![joke],
            ..Kept::default()
        };
        let rows = rows(&kept, 30, &words());
        let shown: Vec<&Value> = rows.iter().map(|row| &row["words"]).collect();
        let cut = json!(gist(&said));
        assert!(
            cut.as_str().is_some_and(|cut| cut.ends_with(" ...")),
            "the saying is long enough to be cut"
        );
        assert_eq!(
            shown,
            [&cut, &cut],
            "the stop's row and the alert's each show its gist, not the whole"
        );
    }

    #[test]
    fn a_reach_holding_a_control_character_is_titled_without_it() {
        let mut joke = line("slack:C1:2.0", "slack:C2:0.5", "waved:joke", 20);
        joke["would_reach"] = json!(["pr:exa\u{0}mple/shop#12"]);
        let kept = Kept {
            stops: vec![standing(
                "slack:C1:1.0",
                &["pr:exa\u{1b}mple/shop#12"],
                false,
            )],
            decisions: vec![joke],
            ..Kept::default()
        };
        let titles: Vec<Value> = rows(&kept, 30, &words())
            .iter()
            .map(|row| row["title"].clone())
            .collect();
        assert_eq!(
            titles,
            [
                "Someone stopped agents on pull request exa mple/shop#12",
                "Someone joked, on pull request exa mple/shop#12",
            ],
            "the stop's title and the alert's part words where the character was"
        );
    }

    #[test]
    fn a_saying_from_slack_is_shown_as_written_and_one_from_elsewhere_as_it_came() {
        let mut stop = standing("slack:C1:1.0", &["pr:example/shop#12"], false);
        stop.record["words"] = json!("pineapple override &lt;b&gt; &amp;lt; &amp; a &gt; b");
        let mut joke = line("github:example/shop#12:comment:1", "t", "waved:joke", 20);
        joke["text"] = json!("pineapple override jk &gt; &amp;");
        let kept = Kept {
            stops: vec![stop],
            decisions: vec![joke],
            ..Kept::default()
        };
        let said: Vec<Value> = rows(&kept, 30, &words())
            .iter()
            .map(|row| row["words"].clone())
            .collect();
        assert_eq!(
            said,
            [
                "pineapple override <b> &lt; & a > b",
                "pineapple override jk &gt; &amp;",
            ],
            "Slack's entities are read back once; GitHub's words are kept as written"
        );
    }

    #[test]
    fn a_title_naming_many_reaches_is_cut() {
        let reaches: Vec<String> = (0..200).map(|n| format!("pr:example/shop#{n}")).collect();
        let named: Vec<&str> = reaches.iter().map(String::as_str).collect();
        let kept = Kept {
            stops: vec![standing("slack:C1:1.0", &named, false)],
            ..Kept::default()
        };
        let title = rows(&kept, 30, &words())[0]["title"].clone();
        let title = title.as_str().unwrap_or_default();
        assert!(
            title.starts_with("Someone stopped agents on pull request example/shop#0, ")
                && title.ends_with(" ...")
                && title.chars().count() <= GIST + " ...".len(),
            "cut after its first {GIST} letters, saying it was: {title}"
        );
    }

    #[test]
    fn a_stop_reaching_everything_isnt_widened() {
        let kept = Kept {
            stops: vec![standing("s", &["everything"], true)],
            ..Kept::default()
        };
        let row = &rows(&kept, 30, &words())[0];
        assert_eq!(
            row["title"], "Someone stopped all agents",
            "said as all, since nothing narrower was named"
        );
        assert_eq!(verbs(row), ["resume"], "nothing to widen to");
    }

    #[test]
    fn a_stop_names_each_machine_that_couldnt_take_it() {
        let mut kept = Kept {
            stops: vec![standing("s", &["pr:example/shop#12"], false)],
            ..Kept::default()
        };
        kept.unreached
            .insert("s".to_owned(), vec!["far".to_owned(), "farther".to_owned()]);
        let row = &rows(&kept, 30, &words())[0];
        assert_eq!(
            row["title"],
            "Someone stopped agents on pull request example/shop#12, not yet on far, farther",
            "Joel is told his agents there may not have stopped"
        );
        assert_eq!(row["unreached"], json!(["far", "farther"]), "each by name");
        kept.unreached.clear();
        let row = &rows(&kept, 30, &words())[0];
        assert_eq!(
            row["title"], "Someone stopped agents on pull request example/shop#12",
            "and no longer once each has taken it"
        );
    }

    #[test]
    fn alerts_in_one_thread_are_one_row_until_acted_on() {
        let mut kept = Kept {
            decisions: vec![
                line("slack:C1:2.0", "slack:C1:0.5", "waved:joke", 20),
                line("slack:C1:3.0", "slack:C1:0.5", "waved:joke", 30),
                line("slack:C1:4.0", "slack:C2:0.5", "nothing", 30),
            ],
            ..Kept::default()
        };
        let rows_now = rows(&kept, 40, &words());
        assert_eq!(rows_now.len(), 1, "two jokes in one thread are one row");
        let row = &rows_now[0];
        assert_eq!(
            row["key"], "pineapple:joke:slack:C1:0.5",
            "keyed by its thread"
        );
        assert_eq!(row["count"], 2, "counting both");
        assert_eq!(row["saying"], "slack:C1:3.0", "naming the latest");
        assert_eq!(
            row["title"], "Someone joked, on pull request example/shop#12",
            "saying what a stop would have reached"
        );
        assert_eq!(verbs(row), ["stop", "dismiss"], "stop and dismiss");
        kept.acted
            .push(json!({"at": 35, "act": "dismiss", "key": row["key"]}));
        assert!(rows(&kept, 40, &words()).is_empty(), "gone once dismissed");
        kept.decisions
            .push(line("slack:C1:5.0", "slack:C1:0.5", "waved:joke", 50));
        let again = rows(&kept, 60, &words());
        assert_eq!(again[0]["count"], 1, "back for a joke heard since, alone");
    }

    #[test]
    fn an_alert_a_week_old_or_said_by_joel_is_left_out() {
        let mut joel = line("a", "t", "stop-asked", 1_000);
        joel["by_joel"] = json!(true);
        let kept = Kept {
            decisions: vec![line("b", "t2", "stop-asked", 1_000), joel],
            ..Kept::default()
        };
        assert_eq!(
            rows(&kept, 2_000, &words()).len(),
            1,
            "a fresh one is offered"
        );
        assert!(
            rows(&kept, 1_000 + OFFERED_FOR + 1, &words()).is_empty(),
            "not past a week"
        );
    }

    #[test]
    fn joels_own_words_not_opening_with_the_phrase_offer_a_stop() {
        let mut his = line("g", "github:example/shop#12", "waved:unopened", 5);
        his["by_joel"] = json!(true);
        let kept = Kept {
            decisions: vec![his],
            ..Kept::default()
        };
        let rows = rows(&kept, 10, &words());
        assert_eq!(
            rows.len(),
            1,
            "shown to him, though his own account said it"
        );
        assert_eq!(
            rows[0]["title"], "You named the safe word mid-text, on pull request example/shop#12",
            "said as his, with what a stop would reach"
        );
        assert_eq!(verbs(&rows[0]), ["stop", "dismiss"], "stop and dismiss");
    }

    #[test]
    fn someone_elses_resume_offers_approve() {
        let mut asked = line("r", "t", "resume-asked", 5);
        asked["reaches"] = json!(["quest:QEST-A"]);
        let kept = Kept {
            decisions: vec![asked],
            ..Kept::default()
        };
        let row = &rows(&kept, 10, &words())[0];
        assert_eq!(
            row["title"], "Someone asked to resume quest QEST-A",
            "what it resumes"
        );
        assert_eq!(verbs(row), ["approve", "dismiss"], "approve and dismiss");
    }

    #[test]
    fn each_reach_is_said_in_words_and_an_unknown_one_as_written() {
        let said = |reach: &str| said_reach(reach, &words());
        assert_eq!(
            said("branch:example/shop@main"),
            "branch main of example/shop",
            "a branch"
        );
        assert_eq!(
            said("repo:example/shop"),
            "the example/shop repository",
            "a repo"
        );
        assert_eq!(said("realm:work"), "the work realm", "a realm");
        assert_eq!(said("odd:thing"), "odd:thing", "an unknown kind as written");
        assert_eq!(
            said_reach("everything", &Words::default()),
            "everything",
            "a word the vocabulary lacks is said as written"
        );
    }
}
