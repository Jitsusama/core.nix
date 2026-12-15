//! The contract's examples (../contract/asks.jsonl) held to the shape
//! the page beside them gives (../contract/README.md). A window's
//! cases and a client's stand-in each replay those lines; this is the
//! one place that says what a line is, so neither side holds the
//! file's shape twice or not at all.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

/// The examples, a line an exchange.
const ASKS: &str = include_str!("../contract/asks.jsonl");

/// The page that says what they mean.
const PAGE: &str = include_str!("../contract/README.md");

/// Whom an exchange is with.
const OF: [&str; 3] = ["window", "ostioles", "door"];

/// The keys a line may hold, the first four on every line.
const KEYS: [&str; 7] = ["of", "case", "ask", "answer", "given", "when", "then"];

/// What a window's record holds, as the page's table lists it.
const FIELDS: [&str; 11] = [
    "key", "kind", "process", "terminal", "shows", "opening", "typing", "focused", "touched",
    "buffers", "since",
];

/// What else a line may say is so, each with the refusal it brings:
/// by its code, and at the line door by the word its answer begins
/// with, which holds no session out and counts no shows, and so
/// has none for either.
const WHEN: [(&str, &str, Option<&str>); 6] = [
    ("no-cell", "no-cell", Some("refused:")),
    ("node-silent", "node-silent", Some("refused:")),
    ("window-slow", "too-slow", Some("unanswered:")),
    ("window-unheard", "no-answer", Some("unanswered:")),
    ("window-busy", "busy", None),
    ("asker-a-session", "not-the-persons", None),
];

/// The most a refusal's words run to.
const SAID: usize = 240;

/// What the page says under one of its headings, to the next.
fn under(heading: &str) -> &'static str {
    let from = PAGE.split_once(&format!("\n## {heading}\n"));
    let (_, after) = from.unwrap_or_else(|| panic!("the page has no {heading}"));
    after
        .split_once("\n## ")
        .map_or(after, |(section, _)| section)
}

/// Each line of the file as what it parses to, by its number.
fn exchanges() -> Vec<(usize, Value)> {
    assert!(ASKS.ends_with('\n'), "the last line ends in no newline");
    let numbered = ASKS.lines().enumerate();
    numbered
        .map(|(at, line)| {
            let read = serde_json::from_str(line);
            let read = read.unwrap_or_else(|why| panic!("line {}: {why}", at + 1));
            (at + 1, read)
        })
        .collect()
}

/// The records one thing said holds, listed or as they changed.
fn listed(said: &Value) -> Vec<&Value> {
    let held = ["records", "changed"].map(|key| said[key].as_array());
    held.into_iter().flatten().flatten().collect()
}

/// Every record a line's answer, or what follows it, holds.
fn records(exchange: &Value) -> Vec<&Value> {
    let mut records = listed(&exchange["answer"]);
    let then = exchange["then"].as_array();
    records.extend(then.into_iter().flatten().flat_map(listed));
    records
}

/// How each window's key reads where a line answers it at once,
/// which is how it stands under `given`: a key that reads two ways
/// fails here.
fn windows(exchanges: &[(usize, Value)]) -> BTreeMap<String, Value> {
    let mut read: BTreeMap<String, Value> = BTreeMap::new();
    for (at, exchange) in exchanges {
        let answered = exchange["answer"]["records"].as_array();
        for record in answered.into_iter().flatten() {
            let key = record["key"].as_str().unwrap_or_default();
            let was = read.entry(key.to_owned()).or_insert_with(|| record.clone());
            assert_eq!(was, record, "line {at}: {key} reads two ways in the file");
        }
    }
    read
}

/// The keys a line names under `given`, none where it has none.
fn given(exchange: &Value) -> Vec<&str> {
    let given = exchange["given"].as_array();
    let keys = given.into_iter().flatten();
    keys.map(|key| key.as_str().unwrap_or_default()).collect()
}

#[test]
fn every_line_is_one_exchange_with_the_keys_the_page_gives() {
    let mut cases = BTreeSet::new();
    for (at, exchange) in exchanges() {
        let held = exchange.as_object();
        let held = held.unwrap_or_else(|| panic!("line {at} is no object"));
        for key in held.keys() {
            assert!(KEYS.contains(&key.as_str()), "line {at} holds {key:?}");
            assert!(
                PAGE.contains(&format!("`{key}`")),
                "the page says no {key:?}"
            );
        }
        for key in &KEYS[..4] {
            assert!(held.contains_key(*key), "line {at} holds no {key:?}");
        }
        let of = exchange["of"].as_str().unwrap_or_default();
        assert!(OF.contains(&of), "line {at} is of {of:?}");
        let case = exchange["case"].as_str().unwrap_or_default();
        assert!(!case.is_empty(), "line {at} names no case");
        let once = cases.insert((of.to_owned(), case.to_owned()));
        assert!(once, "line {at} says {case:?} twice");
        let (ask, answer) = (&exchange["ask"], &exchange["answer"]);
        if of == "door" {
            // The line door says a line and is answered one.
            for said in [ask, answer] {
                let line = said.as_str().unwrap_or_default();
                assert!(line.ends_with('\n'), "line {at}: {said} is no line");
            }
            let more = held.contains_key("given") || held.contains_key("then");
            assert!(!more, "line {at}: a door's line holds more than it says");
            continue;
        }
        let objects = ask.is_object() && answer.is_object();
        assert!(objects, "line {at} says no objects");
        assert_eq!(ask["id"], answer["id"], "line {at}: whose answer it is");
        for told in exchange["then"].as_array().into_iter().flatten() {
            assert_eq!(told["id"], ask["id"], "line {at}: whose watch is told");
        }
    }
}

#[test]
fn a_window_s_record_holds_the_page_s_fields_and_each_key_reads_one_way() {
    let exchanges = exchanges();
    for (at, exchange) in &exchanges {
        for record in records(exchange) {
            let held = record.as_object();
            let held = held.unwrap_or_else(|| panic!("line {at}: a record is no object"));
            let fields: BTreeSet<&str> = held.keys().map(String::as_str).collect();
            assert_eq!(fields, BTreeSet::from(FIELDS), "line {at}: its fields");
            let key = record["key"].as_str().unwrap_or_default();
            let process = record["process"].as_u64().unwrap_or_default();
            assert_eq!(key, format!("window:{process}"), "line {at}: its key");
            assert_eq!(record["kind"], "window", "line {at}: its kind");
            let typing = record["typing"].as_str().unwrap_or_default();
            let typed = ["window", "cell"].contains(&typing);
            assert!(typed, "line {at}: typing {typing:?}");
            let touched = record["touched"].as_u64().unwrap_or_default();
            assert_eq!(touched % 1000, 0, "line {at}: touched to the second");
            let since = record["since"].as_u64().unwrap_or(u64::MAX);
            assert!(
                touched >= since / 1000 * 1000,
                "line {at}: touched before it began"
            );
        }
    }
    for field in FIELDS {
        assert!(
            under("A Window's Socket").contains(&format!("| `{field}`")),
            "the page lists no {field}"
        );
    }
    let read = windows(&exchanges);
    for (at, exchange) in &exchanges {
        for key in given(exchange) {
            assert!(
                read.contains_key(key),
                "line {at} stands on {key:?}, read nowhere"
            );
        }
    }
}

#[test]
fn a_show_is_answered_by_a_window_the_line_gives_as_that_window_reads() {
    let exchanges = exchanges();
    let read = windows(&exchanges);
    let mut shown = 0;
    for (at, exchange) in &exchanges {
        let said = &exchange["answer"]["shown"];
        if said.is_null() {
            continue;
        }
        shown += 1;
        let window = said["window"].as_str().unwrap_or_default();
        let stands = given(exchange).contains(&window);
        assert!(stands, "line {at}: {window:?} is none of its given");
        assert_eq!(
            said["terminal"], read[window]["terminal"],
            "line {at}: whose terminal"
        );
        let state = said["state"].as_str().unwrap_or_default();
        let there = read[window]["shows"]["address"] == exchange["ask"]["address"];
        let wanted = if there { "shown" } else { "opening" };
        assert_eq!(
            state, wanted,
            "line {at}: its state, by what the window shows"
        );
    }
    assert!(shown > 0, "no line of the file is a show that was shown");
}

#[test]
fn what_else_is_so_is_said_by_a_word_the_page_lists_and_brings_its_refusal() {
    let mut met = BTreeSet::new();
    for (at, exchange) in exchanges() {
        let answer = &exchange["answer"];
        let code = answer["error"]["code"].as_str();
        let word = answer.as_str().and_then(|line| line.split(' ').next());
        let door = exchange["of"] == "door";
        let Some(when) = exchange.get("when") else {
            // A line that says nothing else is so is refused by none
            // of the codes that take something else being so.
            let other = WHEN.iter().any(|(_, takes, _)| code == Some(*takes));
            assert!(
                !other,
                "line {at}: {code:?} with nothing else said to be so"
            );
            let unanswered = word.is_some_and(|word| word.starts_with("unanswered:"));
            assert!(
                !unanswered,
                "line {at}: unanswered with nothing said to be so"
            );
            continue;
        };
        let when = when.as_str().unwrap_or_default();
        let known = WHEN.iter().find(|(known, _, _)| *known == when);
        let (_, takes, begins) = known.unwrap_or_else(|| panic!("line {at}: when {when:?}"));
        if door {
            assert!(
                begins.is_some(),
                "line {at}: the door says nothing of {when}"
            );
            assert_eq!(word, *begins, "line {at}: what the door says {when}");
        } else {
            assert_eq!(code, Some(*takes), "line {at}: the refusal {when} brings");
        }
        met.insert(when.to_owned());
    }
    for (when, _, _) in WHEN {
        assert!(
            under("The Examples").contains(&format!("| `{when}`")),
            "the page lists no {when}"
        );
        assert!(met.contains(when), "no line of the file says {when}");
    }
}

#[test]
fn every_refusal_has_a_code_the_page_lists_and_words_short_enough_to_say() {
    let mut refused = 0;
    for (at, exchange) in exchanges() {
        let error = &exchange["answer"]["error"];
        if error.is_null() {
            continue;
        }
        refused += 1;
        let code = error["code"].as_str().unwrap_or_default();
        // The interface's own refusal of an ask it doesn't know.
        let listed = code == "unknown-ask" || under("Show").contains(&format!("| `{code}`"));
        assert!(listed, "line {at}: the page lists no {code:?}");
        let words = error["message"].as_str().unwrap_or_default();
        let long = words.chars().count();
        assert!(
            (1..=SAID).contains(&long),
            "line {at}: {long} letters of words"
        );
    }
    assert!(refused > 0, "no line of the file is a refusal");
}
