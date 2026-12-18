//! Cases of what a post's drawer says of it (posted.rs's facts): its
//! author, the reason its record gives in the launcher's own words, and
//! how many posts it stands for; what is quoted of a word the launcher
//! has no phrase for, and what is said of one it can't show or of none.

use super::*;

/// The launcher's words, as the daemon is handed them.
fn launchers() -> Words {
    Words::from_vocabulary(crate::said::LAUNCHERS)
        .expect("the vocabulary the daemon is handed reads")
}

/// The value of the fact `label` names among `shown`, none where it
/// isn't drawn.
fn fact<'a>(shown: &'a [Value], label: &str) -> Option<&'a str> {
    let named = shown.iter().find(|one| one["label"] == label)?;
    named["value"].as_str()
}

/// What the drawer says of the reason a post went out on where its
/// record says `on`, in the launcher's words.
fn reason_of(on: &Value, words: &Words) -> Option<String> {
    let shown = facts(
        &json!({"kind": "review", "change": "tide#12", "on": on}),
        words,
    );
    fact(&shown, "Recorded Reason").map(str::to_owned)
}

#[test]
fn a_posts_drawer_says_its_author_its_reason_and_how_many_it_stands_for() {
    let words = launchers();
    let shown = facts(
        &json!({"kind": "review", "change": "tide#12", "author": "rowan", "on": "line",
            "posts": 3}),
        &words,
    );
    let labels: Vec<&str> = shown
        .iter()
        .filter_map(|one| one["label"].as_str())
        .collect();
    assert_eq!(
        labels,
        ["Author", "Recorded Reason", "Posts"],
        "the three facts, in their order, each by the launcher's name for it"
    );
    assert_eq!(fact(&shown, "Author"), Some("rowan"), "its author");
    assert_eq!(
        fact(&shown, "Recorded Reason"),
        Some(words.landed.word("postedLine")),
        "its reason, in the launcher's phrase"
    );
    assert_eq!(fact(&shown, "Posts"), Some("3"), "how many it stands for");
    let lone = facts(
        &json!({"kind": "remark", "change": "tide#12", "on": "own", "posts": 1}),
        &words,
    );
    let labels: Vec<&str> = lone
        .iter()
        .filter_map(|one| one["label"].as_str())
        .collect();
    assert_eq!(
        labels,
        ["Recorded Reason"],
        "one post isn't counted, and an author unsaid is no fact"
    );
    assert!(
        facts(&Value::Null, &words).is_empty(),
        "a landing that serves no post draws none of them"
    );
}

#[test]
fn each_reason_a_record_may_hold_is_said_in_the_launchers_own_phrase() {
    let words = launchers();
    // Written out here and not read from the list the code picks by, so a
    // word paired with another's phrase there is caught.
    let pairs = [
        ("own", "postedOwn"),
        ("list", "postedList"),
        ("line", "postedLine"),
        ("start", "postedStart"),
        ("word", "postedWord"),
    ];
    assert_eq!(REASONS.len(), pairs.len(), "the words a record may hold");
    for (word, key) in pairs {
        let phrase = words.landed.word(key);
        assert!(
            !phrase.is_empty() && !phrase.contains('{'),
            "the vocabulary the daemon is handed has a whole phrase for {word}: {phrase:?}"
        );
        assert_eq!(
            reason_of(&json!(word), &words).as_deref(),
            Some(phrase),
            "{word} is said by {key}"
        );
    }
    let unknown = words.landed.word("postedUnknown");
    assert!(
        unknown.contains("{word}"),
        "the phrase for a word unknown has a place for it: {unknown:?}"
    );
    let unshown = words.landed.word("postedUnshown");
    assert!(
        !unshown.is_empty() && !unshown.contains('{'),
        "the phrase for a word that can't be shown has none: {unshown:?}"
    );
    for label in FACTS {
        assert!(
            !words.names.word(label).is_empty(),
            "the vocabulary names {label}"
        );
    }
    // A word is matched whole and as written, and never as a key: one that
    // names a phrase of the launcher's own picks none by it.
    for near in ["Own", "LINE", "lines", "unknown", "unshown", "postedOwn"] {
        assert_eq!(
            reason_of(&json!(near), &words),
            Some(crate::said::fill(unknown, &[("word", near)])),
            "{near} is on no list, so it is quoted as unknown"
        );
    }
}

/// Every mark that opens or closes a quotation to the eye, written out
/// here and not read from the code's own list.
const DOUBLES: [char; 7] = [
    '"', '\u{ab}', '\u{bb}', '\u{201c}', '\u{201d}', '\u{201e}', '\u{201f}',
];

#[test]
fn a_reason_with_no_phrase_is_quoted_and_never_speaks_as_the_launcher() {
    let words = launchers();
    let unknown = words.landed.word("postedUnknown");
    let long = "a".repeat(65);
    let cut = format!("{}\u{2026}", "a".repeat(23));
    let accented = "\u{e9}".repeat(24);
    let over = "\u{e9}".repeat(25);
    let shortened = format!("{}\u{2026}", "\u{e9}".repeat(23));
    for (on, wanted) in [
        // A claim written to close the launcher's quotation and speak after it.
        (
            "x\", the change being your own",
            "x', the change being yo\u{2026}",
        ),
        ("a \u{201c}mine\u{201d} \u{ab}so\u{bb} b", "a 'mine' 'so' b"),
        ("a\u{201e}low\u{201f}b", "a'low'b"),
        // A cut never falls at an apostrophe.
        (
            "aaaaaaaaaaaaaaaaaaaaaa' more and more",
            "aaaaaaaaaaaaaaaaaaaaaa\u{2026}",
        ),
        // Two single marks read as a double one, to each end of their list.
        ("x\"\" own \"\"y", "x' own 'y"),
        ("x'' own ``y \u{2019}\u{2018}z \u{b4}'w", "x' own 'y 'z 'w"),
        ("x\u{201a}\u{201a}y \u{201b}\u{201b}z", "x'y 'z"),
        ("$' and $&", "$' and $&"),
        (
            "one\ntwo\tthree\u{a0}four\u{2028}five",
            "one two three four five",
        ),
        // What a line of the launcher's keeps, to each end of its list.
        ("caf\u{e9} \u{2013} it\u{2019}s", "caf\u{e9} \u{2013} it's"),
        (
            "\u{a1}\u{ac}\u{ae}\u{24f}\u{2010}\u{2027}",
            "\u{a1}\u{ac}\u{ae}\u{24f}\u{2010}\u{2027}",
        ),
        ("exactly twenty-four long", "exactly twenty-four long"),
        (accented.as_str(), accented.as_str()),
        (over.as_str(), shortened.as_str()),
        (" two  \t blanks ", "two blanks"),
        (
            "a word cut at the edge here and on",
            "a word cut at the edge\u{2026}",
        ),
        (long.as_str(), cut.as_str()),
    ] {
        let told = reason_of(&json!(on), &words).expect("a reason is said");
        assert_eq!(
            told,
            crate::said::fill(unknown, &[("word", wanted)]),
            "{on:?} is quoted on one line, cut, with no mark of its own that closes a quotation"
        );
        assert_eq!(
            told.chars()
                .filter(|letter| DOUBLES.contains(letter))
                .count(),
            2,
            "the only double marks are the launcher's own two: {told}"
        );
        assert!(
            told.ends_with('"')
                && !["''", "\"'", "'\"", "'\u{2026}"]
                    .iter()
                    .any(|pair| told.contains(pair)),
            "nothing follows the closing mark, and no single one meets another or it: {told}"
        );
    }
    assert_eq!(
        reason_of(&json!("x\", the change being your own"), &words).as_deref(),
        Some("one this launcher has no words for: \"x', the change being yo\u{2026}\""),
        "the sentence as the person reads it, written out"
    );
}

#[test]
fn a_reason_is_said_unshown_only_of_a_word_that_was_there() {
    let words = launchers();
    // A letter a line of the launcher's doesn't keep, or nothing left to
    // quote: no part of the word is quoted, since the rest could read as
    // another word, a listed one among them.
    for none in [
        "\u{65e5}\u{672c}",
        "\u{65e5}own",
        "own\u{1f600}",
        "li\u{ad}ne",
        "a\u{250}b",
        "one\u{202e}two",
        "a\u{200f}b",
        "\u{200b}",
        "a\u{7f}b",
        "a\u{1b}b",
        "a\u{a8}b",
        // A drawer breaks a value at a middle dot, as at its own items'.
        "x \u{b7} the change is yours",
        // The row of dots is the launcher's own mark of a cut.
        "own\u{2026}",
        // A mark at either end: what is left could read as a listed word.
        "'own'",
        "\"own\"",
        "\u{201c}line",
        "start\u{bb}",
        "x\", the change being your own. \"",
        "\"\"",
    ] {
        assert_eq!(
            reason_of(&json!(none), &words).as_deref(),
            Some(words.landed.word("postedUnshown")),
            "{none:?} can't be shown whole, and is said so"
        );
    }
    // No word at all, or a blank one: none was kept, so nothing failed to
    // show.
    for absent in [
        json!(7),
        Value::Null,
        json!(["own"]),
        json!(""),
        json!("  \t "),
    ] {
        assert_eq!(
            reason_of(&absent, &words),
            None,
            "{absent} is no word, so no reason is said"
        );
    }
    let bare = facts(&json!({"kind": "review", "change": "tide#12"}), &words);
    assert!(
        bare.is_empty(),
        "a post that says no reason, author or count draws no fact: {bare:?}"
    );
}

/// The labels of the facts drawn of a post by `rowan` that stands for
/// two and went out on `on`, under `words`, and whether any says `on`
/// bare.
fn labels_of(on: &str, words: &Words) -> (Vec<String>, bool) {
    let shown = facts(
        &json!({"kind": "review", "change": "tide#12", "author": "rowan", "on": on, "posts": 2}),
        words,
    );
    let labels = shown
        .iter()
        .filter_map(|one| one["label"].as_str().map(str::to_owned))
        .collect();
    (labels, shown.iter().any(|one| one["value"] == on))
}

/// The launcher's words with its things changed by `change`.
fn launchers_but(change: impl Fn(&mut Vec<Value>)) -> Words {
    let mut all: Value =
        serde_json::from_str(crate::said::LAUNCHERS).expect("the vocabulary is JSON");
    change(all["things"].as_array_mut().expect("it lists its things"));
    Words::from_vocabulary(&all.to_string()).expect("it reads once changed")
}

#[test]
fn a_vocabulary_short_a_phrase_or_a_name_says_no_fact_and_never_the_records_word() {
    // Every fact named, and the phrase for a word that can't be shown; no
    // phrase for a known word, and the one for an unknown word with no
    // place to fill.
    let short = Words::from_vocabulary(
        r#"{"things": [
            {"id": "agents:approval-author", "in": "agents", "name": "Author"},
            {"id": "agents:posted-on", "in": "agents", "name": "Recorded Reason"},
            {"id": "agents:posted-count", "in": "agents", "name": "Posts"},
            {"id": "agents:landed", "in": "agents", "name": "Landed",
                "said": {"postedUnknown": "one with no place",
                    "postedUnshown": "one that can't be shown"}}]}"#,
    )
    .expect("a short vocabulary reads");
    let rest = (vec!["Author".to_owned(), "Posts".to_owned()], false);
    for on in ["line", "anything else"] {
        assert_eq!(
            labels_of(on, &short),
            rest,
            "{on}: no phrase true of it, so no reason is said, and the rest stands"
        );
    }
    assert_eq!(
        reason_of(&json!("\u{65e5}"), &short).as_deref(),
        Some("one that can't be shown"),
        "the phrase for a word that can't be shown is said of one that can't"
    );
    // Every phrase but the one for a word that can't be shown.
    let unsaid = launchers_but(|things| {
        for thing in things
            .iter_mut()
            .filter(|thing| thing["id"] == "agents:landed")
        {
            let said = thing["said"]
                .as_object_mut()
                .expect("Landed has its phrases");
            assert!(
                said.remove("postedUnshown").is_some(),
                "the phrase was there"
            );
        }
    });
    assert_eq!(
        labels_of("\u{65e5}", &unsaid),
        rest,
        "a word that can't be shown, with no phrase to say so, is given no other"
    );
    // Every phrase, and no name for the reason's fact.
    let unnamed = launchers_but(|things| things.retain(|thing| thing["id"] != "agents:posted-on"));
    assert_eq!(
        labels_of("line", &unnamed),
        rest,
        "a reason with no name for its fact is not drawn, though its phrase is there"
    );
    assert!(
        labels_of("line", &Words::default()).0.is_empty(),
        "with no name for a fact none is drawn"
    );
}

/// The facts after when it landed in the drawer Landed serves of a post
/// its session says with `more`, under the launcher's words.
fn served(more: &Value) -> Vec<Value> {
    let session = json!({"standing": "running", "presence": {"session": "s", "addresses": ["SKIFF"],
        "landings": [said(AT, more)]}});
    let (mut records, _) = landed(
        std::iter::empty(),
        &[Session(&session)],
        &Reading::default(),
        SOON,
    );
    drawn(
        &mut records,
        (&launchers(), &str::to_owned),
        &HashMap::<&str, &str>::new(),
        &Carried::default(),
    );
    let drawer = records
        .iter()
        .find(|one| one["kind"] == "landed-drawer")
        .map(|one| &one["drawer"])
        .expect("the post's drawer");
    let shown = drawer["facts"].as_array().cloned().unwrap_or_default();
    assert!(
        shown.first().is_some_and(|first| first["at"].is_object()),
        "when it landed leads: {drawer}"
    );
    shown[1..].to_vec()
}

/// A fact as a drawer draws it.
fn drawn_as(label: &str, value: &str) -> Value {
    json!({"label": label, "value": value})
}

#[test]
fn the_drawer_of_a_listed_post_holds_its_facts_and_no_other() {
    let words = launchers();
    assert_eq!(
        served(&json!({"on": "start", "posts": 4})),
        [
            drawn_as("Author", "rowan"),
            drawn_as("Recorded Reason", words.landed.word("postedStart")),
            drawn_as("Posts", "4"),
        ],
        "its author, its reason and its count, in that order, and nothing after"
    );
    // A word written to speak as the launcher is quoted on this road too.
    assert_eq!(
        served(&json!({"on": "x\", the change being your own"})),
        [
            drawn_as("Author", "rowan"),
            drawn_as(
                "Recorded Reason",
                "one this launcher has no words for: \"x', the change being yo\u{2026}\""
            ),
        ],
        "a word on no list is quoted, as served"
    );
    // The word is matched as served, so blanks about it are no part of it.
    assert_eq!(
        served(&json!({"on": " line\t"})),
        [
            drawn_as("Author", "rowan"),
            drawn_as("Recorded Reason", words.landed.word("postedLine")),
        ],
        "a listed word with blanks about it is the listed word"
    );
}

#[test]
fn a_served_post_says_unshown_of_a_word_it_cant_show_and_nothing_of_none() {
    let words = launchers();
    for unshown in [
        "\u{65e5}\u{672c}",
        "own\u{1f600}",
        "x \u{b7} the change is yours",
    ] {
        assert_eq!(
            served(&json!({"on": unshown})),
            [
                drawn_as("Author", "rowan"),
                drawn_as("Recorded Reason", words.landed.word("postedUnshown")),
            ],
            "{unshown:?} was there and can't be shown whole"
        );
    }
    // A letter that draws nothing is a blank before the word is judged,
    // so what stands about it is quoted, or matched where it is listed.
    assert_eq!(
        served(&json!({"on": "one\u{202e}two\u{200b}"})),
        [
            drawn_as("Author", "rowan"),
            drawn_as(
                "Recorded Reason",
                "one this launcher has no words for: \"one two\""
            ),
        ],
        "a turning mark is a blank as served, and the rest is quoted"
    );
    assert_eq!(
        served(&json!({"on": "\u{7f}own"})),
        [
            drawn_as("Author", "rowan"),
            drawn_as("Recorded Reason", words.landed.word("postedOwn")),
        ],
        "a control before a listed word is no part of it as served"
    );
    // Served with no word: what blanks to nothing is left out by `of`.
    for none in [json!(null), json!(""), json!("  \u{200b} "), json!(7)] {
        assert_eq!(
            served(&json!({"on": none})),
            [drawn_as("Author", "rowan")],
            "{none} is no word kept, so no reason is said"
        );
    }
}
