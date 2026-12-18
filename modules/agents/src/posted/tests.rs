//! Cases of posted.rs: what a landing's post is served as, and how Landed
//! lists it: asking nothing, opening the change it was made on, and one
//! for all its session posted on a change. What its drawer says of it is in
//! facts.rs.

use std::collections::{BTreeMap, HashMap};

use super::*;
use crate::carried::Carried;
use crate::landed::tests::landed;
use crate::landed::{Reading, drawn};
use crate::row::Words;
use crate::session::Session;

mod facts;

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
        (&Words::default(), &str::to_owned),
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
        withdrawn: BTreeMap::new(),
        quiet_from: None,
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
