//! Cases of posted.rs: what a landing's post is served as, and how Landed
//! lists it: asking nothing, opening the change it was made on, and one
//! for all its session posted on a change.

use std::collections::{BTreeMap, HashMap};

use super::*;
use crate::carried::Carried;
use crate::landed::{Reading, drawn, landed};
use crate::row::Words;
use crate::session::Session;

/// When the first post was said, and a later one.
const AT: &str = "2026-12-14T05:12:00.000Z";
const LATER: &str = "2026-12-14T05:40:00.000Z";

/// An hour after the first, in milliseconds since 1970.
const SOON: i64 = 1_797_225_120_000 + 3_600_000;

/// A landing as its session says it at `at`, its post bearing `more`.
fn said(at: &str, more: &Value) -> Value {
    let mut post = json!({"kind": "review", "change": "https://example.org/tide/pull/12",
        "author": "rowan", "verdict": "comment", "on": "line", "posts": 1});
    for (field, value) in more.as_object().into_iter().flatten() {
        post[field.as_str()] = value.clone();
    }
    json!({"ref": "tide#12 posts", "at": at, "what": "Commented on tide#12", "posted": post})
}

/// What Landed lists of `landings`, each as the session `id` at the
/// address SKIFF says it in its presence, newest first.
fn listed(id: &str, landings: &[Value]) -> Vec<Value> {
    folded(id, &[], landings)
}

/// What Landed lists of `kept`, each as the node or the daemon's own
/// file keeps it of the session s at SKIFF, beside the `landings` the
/// session `id` says in its presence there.
fn folded(id: &str, kept: &[Value], landings: &[Value]) -> Vec<Value> {
    read(id, (kept, landings), &Reading::default()).0
}

/// The same where he has read what `reading` holds, and the keys what
/// he read stays kept by.
fn read(id: &str, (kept, landings): (&[Value], &[Value]), reading: &Reading) -> Rows {
    let session = json!({"standing": "running", "presence": {"session": id,
        "addresses": ["SKIFF"], "landings": landings}});
    let kept: Vec<Value> = kept.iter().map(crate::approval::tests::kept).collect();
    let (mut records, held) = landed(kept.iter(), &[Session(&session)], reading, SOON);
    drawn(
        &mut records,
        &Words::default(),
        &HashMap::<&str, &str>::new(),
        &Carried::default(),
    );
    let drawers: Vec<Value> = records
        .iter()
        .filter(|one| one["kind"] == "landed-drawer")
        .map(|one| one["drawer"].clone())
        .collect();
    let landings = records.iter().filter(|one| one["kind"] == "landed");
    let rows = landings.map(|one| one["landed"].clone()).collect();
    let mut held: Vec<String> = held.into_iter().collect();
    held.sort();
    (rows, drawers, held)
}

/// The rows Landed lists, their drawers, and the keys what he read stays
/// kept by, in order.
type Rows = (Vec<Value>, Vec<Value>, Vec<String>);

#[test]
fn a_post_is_served_with_its_words_cut_then_blanked_and_none_without_a_kind_or_a_change() {
    assert_eq!(
        of(&said(AT, &json!({}))),
        Some(
            json!({"kind": "review", "change": "https://example.org/tide/pull/12",
            "author": "rowan", "verdict": "comment", "on": "line", "posts": 1})
        ),
        "the kind, the change, its author, the verdict, what it went on and how many"
    );
    let long = format!("ro\twan{}", "x".repeat(100));
    let odd = json!({"author": long, "verdict": 7, "on": null, "posts": "3"});
    assert_eq!(
        of(&said(AT, &odd)),
        Some(
            json!({"kind": "review", "change": "https://example.org/tide/pull/12",
            "author": format!("ro wan{}", "x".repeat(74))})
        ),
        "a word is cut at its most and then blanked, and one of another shape is left out"
    );
    let wordy = "w".repeat(400);
    let long = json!({"kind": wordy, "change": wordy, "verdict": wordy, "on": wordy});
    let lengths = |post: Value| {
        let of = |field: &str| post[field].as_str().map_or(0, str::len);
        [of("kind"), of("change"), of("verdict"), of("on")]
    };
    assert_eq!(
        of(&said(AT, &long)).map(lengths),
        Some([64, 300, 64, 64]),
        "each word has its own most: the kind, the change, the verdict, what it went on"
    );
    let many = json!({"posts": 9_000_000_000_u64});
    assert_eq!(
        of(&said(AT, &many)).map(|post| post["posts"].clone()),
        Some(json!(u32::MAX)),
        "a count past what a record keeps is its most"
    );
    for none in [
        json!({"change": ""}),
        json!({"change": "\t"}),
        json!({"kind": null}),
        json!({"kind": 3}),
    ] {
        assert_eq!(
            of(&said(AT, &none)),
            None,
            "{none} names no kind or no change"
        );
    }
    let unsaid = json!({"ref": "tide#12 posts", "at": AT, "posted": "yes"});
    assert_eq!(of(&unsaid), None, "a post that is no record is none");
}

#[test]
fn a_post_made_in_his_name_is_listed_and_asks_him_nothing_whatever_its_line_says() {
    let mut one = said(AT, &json!({}));
    one["person"] = json!("Open the launcher and read it");
    let rows = listed("s", std::slice::from_ref(&one));
    assert_eq!(
        rows.iter()
            .map(|row| (&row["name"], &row["tries"], &row["posted"]["posts"]))
            .collect::<Vec<_>>(),
        [(&json!("Commented on tide#12"), &json!(false), &json!(1))],
        "listed by what was posted, never waiting in To Try, its post on its record"
    );
    let (_, drawers, _) = read("s", (&[], std::slice::from_ref(&one)), &Reading::default());
    assert_eq!(
        (
            &drawers[0]["title"],
            &drawers[0]["whole"],
            &drawers[0]["prose"]
        ),
        (&json!("Commented on tide#12"), &Value::Null, &Value::Null),
        "its drawer is headed by what was posted too, never by its line as something to try"
    );
    let mut bare = one.clone();
    bare["posted"] = Value::Null;
    bare["person"] = json!("");
    assert_eq!(
        listed("s", &[bare]),
        Vec::<Value>::new(),
        "the same landing with no post, no line for him and no change's ref is not listed"
    );
}

#[test]
fn its_return_opens_the_change_it_was_made_on_where_that_is_a_page() {
    let urls = |landing: Value| {
        let rows = listed("s", &[landing]);
        rows[0]["url"].clone()
    };
    assert_eq!(
        urls(said(AT, &json!({}))),
        json!("https://example.org/tide/pull/12"),
        "the page of the change, its landing naming none"
    );
    assert_eq!(
        urls(said(AT, &json!({"change": "tide#12"}))),
        json!(""),
        "a label opens nothing"
    );
    let mut paged = said(AT, &json!({"change": "javascript:alert(1)"}));
    paged["url"] = json!("https://example.org/tide/pull/12/files");
    assert_eq!(
        urls(paged.clone()),
        json!("https://example.org/tide/pull/12/files"),
        "its landing's own page where the change is no page a browser opens"
    );
    paged["posted"]["change"] = json!("https://example.org/tide/pull/12");
    assert_eq!(
        urls(paged),
        json!("https://example.org/tide/pull/12"),
        "the change it was made on stands ahead of a page its landing names"
    );
}

#[test]
fn all_a_session_posted_on_one_change_is_one_row_as_it_was_said_last() {
    let first = said(AT, &json!({}));
    let mut last = said(LATER, &json!({"kind": "remark", "posts": 2}));
    last["what"] = json!("Replied on tide#12");
    for (order, both) in [
        ("the later said last", [first.clone(), last.clone()]),
        ("the later said first", [last.clone(), first.clone()]),
    ] {
        let rows = listed("s", &both);
        assert_eq!(
            rows.iter()
                .map(|row| (&row["name"], &row["at"], &row["posted"]["posts"]))
                .collect::<Vec<_>>(),
            [(&json!("Replied on tide#12"), &json!(LATER), &json!(2))],
            "{order}: one row, the saying said last"
        );
    }
    let mut other = said(AT, &json!({}));
    other["ref"] = json!("tide#13 posts");
    assert_eq!(
        listed("s", &[first.clone(), other]).len(),
        2,
        "another ref is a row of its own, the change the same"
    );
    let moved = said(
        LATER,
        &json!({"change": "https://example.org/tide/pull/13"}),
    );
    assert_eq!(
        listed("s", &[first.clone(), moved]).len(),
        1,
        "and one ref is one row, whatever change its sayings name: its writer gives each its ref"
    );
    let keys = |id: &str| listed(id, std::slice::from_ref(&first))[0]["key"].clone();
    assert_ne!(keys("s"), keys("t"), "and so is another session's");
}

#[test]
fn a_saying_kept_from_before_folds_with_the_one_its_session_says_now() {
    let first = said(AT, &json!({}));
    let last = said(LATER, &json!({"posts": 2}));
    let counts = |rows: Vec<Value>| {
        let posts = rows.iter().map(|row| row["posted"]["posts"].clone());
        posts.collect::<Vec<_>>()
    };
    assert_eq!(
        counts(folded(
            "s",
            std::slice::from_ref(&first),
            std::slice::from_ref(&last)
        )),
        [json!(2)],
        "an earlier saying the node or the daemon's file keeps gives way to the later said now"
    );
    assert_eq!(
        counts(folded(
            "s",
            std::slice::from_ref(&last),
            std::slice::from_ref(&first)
        )),
        [json!(1)],
        "and what its session says now stands over one kept, whatever date that bears"
    );
    assert_eq!(
        counts(folded("s", &[first.clone(), last.clone()], &[])),
        [json!(2)],
        "two kept and none said now are one row still"
    );
    assert_eq!(
        counts(folded("gone", &[first, last], &[])),
        [json!(2)],
        "and so they are once their session is no longer heard"
    );
}

#[test]
fn a_later_post_reads_anew_and_one_dated_ahead_of_the_clock_hides_none() {
    let first = said(AT, &json!({}));
    let last = said(LATER, &json!({"posts": 2}));
    let key = |at: &str| format!("s tide#12 posts {at}");
    let reading = Reading {
        at: BTreeMap::from([(key(AT), Some(7))]),
    };
    let (rows, _, held) = read("s", (&[], std::slice::from_ref(&first)), &reading);
    assert_eq!(
        (&rows[0]["key"], &rows[0]["read"]),
        (&json!(key(AT)), &json!(7)),
        "a post he read reads as read, by the key of the saying held"
    );
    assert_eq!(held, [key(AT)], "what he read stays kept by that key");
    let (rows, _, held) = read("s", (&[], &[first.clone(), last.clone()]), &reading);
    assert_eq!(
        (&rows[0]["key"], &rows[0]["read"]),
        (&json!(key(LATER)), &Value::Null),
        "a post said after he read the row is a saying he has not read"
    );
    assert_eq!(
        held,
        [key(LATER)],
        "and the key he read the earlier by is let go"
    );
    // An hour and five minutes after the first, as SOON is an hour after.
    let near = said("2026-12-14T06:16:00.000Z", &json!({"posts": 3}));
    let far = said("2026-12-14T06:18:00.000Z", &json!({"posts": 9}));
    for (order, sayings, posts) in [
        ("four minutes ahead", [near.clone(), last.clone()], 3),
        ("four minutes ahead, said last", [last.clone(), near], 3),
        ("six minutes ahead", [far.clone(), last.clone()], 2),
        ("six minutes ahead, said last", [last, far], 2),
    ] {
        let (rows, ..) = read("gone", (&sayings, &[]), &Reading::default());
        assert_eq!(
            rows.iter()
                .map(|row| &row["posted"]["posts"])
                .collect::<Vec<_>>(),
            [&json!(posts)],
            "{order}: a kept saying dated further ahead than a clock runs stands as undated"
        );
    }
}

#[test]
fn no_two_rows_are_served_by_one_key() {
    let post = said(AT, &json!({}));
    let mut approval = json!({"ref": "tide#12 posts", "at": AT, "what": "Approved tide#12"});
    approval["approval"] = json!({"change": "https://example.org/tide/pull/12"});
    for (order, sayings, approves) in [
        ("the approval first", [approval.clone(), post.clone()], true),
        ("the post first", [post.clone(), approval.clone()], false),
    ] {
        let (rows, _, held) = read("s", (&[], &sayings), &Reading::default());
        assert_eq!(
            rows.iter()
                .map(|row| (row["key"].as_str(), row["approval"].is_object()))
                .collect::<Vec<_>>(),
            [(Some("s tide#12 posts 2026-12-14T05:12:00.000Z"), approves)],
            "{order}: a post and an approval of one ref said at one time are one row, the first"
        );
        assert_eq!(held.len(), 1, "{order}: and one key is held: {held:?}");
    }
    // A later post whose own key another row is served by leaves its row
    // as it was, the earlier post.
    let mut late = approval.clone();
    late["at"] = json!(LATER);
    let sayings = [late, post.clone(), said(LATER, &json!({"posts": 2}))];
    let (rows, ..) = read("s", (&[], &sayings), &Reading::default());
    assert_eq!(
        rows.iter()
            .map(|row| (row["at"].as_str(), row["approval"].is_object()))
            .collect::<Vec<_>>(),
        [(Some(LATER), true), (Some(AT), false)],
        "a saying that would take a row to a key another holds is left out"
    );
    // The same saying kept and said now is served as it was kept, which
    // names what a presence's own copy may leave out.
    let mut kept = post.clone();
    kept["machine"] = json!("skiff");
    let (rows, ..) = read(
        "s",
        (std::slice::from_ref(&kept), std::slice::from_ref(&post)),
        &Reading::default(),
    );
    assert_eq!(
        rows.iter()
            .map(|row| row["machine"].as_str())
            .collect::<Vec<_>>(),
        [Some("skiff")],
        "one saying heard both ways is the row its kept copy makes"
    );
    // The key a later post took the row from is free again for the
    // session to say, as a saying kept of it and said again now is.
    let later = said(LATER, &json!({"posts": 2}));
    let (rows, ..) = read(
        "s",
        (&[post.clone(), later], std::slice::from_ref(&post)),
        &Reading::default(),
    );
    assert_eq!(
        rows.iter()
            .map(|row| row["posted"]["posts"].clone())
            .collect::<Vec<_>>(),
        [json!(1)],
        "a key let go as a later saying took its row is one its session may say again"
    );
}

#[test]
fn a_landing_that_says_an_approval_is_served_as_that_and_not_as_a_post() {
    let mut both = said(AT, &json!({}));
    both["approval"] = json!({"change": "https://example.org/tide/pull/12"});
    let rows = listed("s", &[both]);
    assert_eq!(
        (
            rows[0]["approval"]["change"].as_str(),
            &rows[0]["posted"],
            rows[0]["approval"]["withdraw"]["ask"].as_str()
        ),
        (
            Some("https://example.org/tide/pull/12"),
            &Value::Null,
            Some("withdraw-review")
        ),
        "its approval, no post, and the ask that takes the review back"
    );
}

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
            "x\", the change being your own. \"",
            "x', the change being yo\u{2026}",
        ),
        ("\u{201c}mine\u{201d} \u{ab}so\u{bb}", "mine' 'so"),
        ("\u{201e}low\u{201f} 'x'", "low' 'x"),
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
            told.ends_with('"') && !["''", "\"'", "'\""].iter().any(|pair| told.contains(pair)),
            "nothing follows the closing mark, and no single one meets another or it: {told}"
        );
    }
    assert_eq!(
        reason_of(&json!("x\", the change being your own. \""), &words).as_deref(),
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
        &launchers(),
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
        served(&json!({"on": "x\", the change being your own. \""})),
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
    // Served with no word: what blanks to nothing is left out by `of`.
    for none in [json!(null), json!(""), json!("  \u{200b} "), json!(7)] {
        assert_eq!(
            served(&json!({"on": none})),
            [drawn_as("Author", "rowan")],
            "{none} is no word kept, so no reason is said"
        );
    }
}
