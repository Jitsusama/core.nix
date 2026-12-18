//! The cases of what is read of the spend watch's answer and held of
//! one cell's turns (`cell_turns.rs`).

use serde_json::{Value, json};

use super::asked::tests::turn;
use super::*;

/// The watch's answer of the turns at `ats`, with older ones or none.
fn reply(ats: &[i64], more: bool) -> Value {
    let turns: Vec<Value> = ats.iter().copied().map(turn).collect();
    json!({"id": 1, "turns": turns, "more": more,
        "over": {"since": 100, "count": 9, "median": 0.2, "p95": 0.9}})
}

/// The page that answer reads as.
fn page(ats: &[i64], more: bool) -> Page {
    match Answer::read(&reply(ats, more)) {
        Answer::Page(page) => page,
        other => panic!("no page: {other:?}"),
    }
}

/// A refusal by `code`.
fn refusal(code: &str) -> Value {
    json!({"id": 1, "error": {"code": code, "message": "said why"}})
}

#[test]
fn an_answer_reads_as_its_page_whole() {
    let page = page(&[300, 200], true);
    assert_eq!(
        (page.turns.len(), page.more, page.before()),
        (2, true, Some(200)),
        "newest first, and Earlier asks before the last"
    );
    let first = &page.turns[0];
    assert_eq!(
        (
            first.at,
            first.model.as_str(),
            first.kind.as_str(),
            first.budget.as_str()
        ),
        (300, "claude-opus-4-7", "agent", "proxy")
    );
    assert!(
        (first.dollars - 0.25).abs() < f64::EPSILON && first.estimated,
        "a turn keeps its amount and that it is an estimate: {first:?}"
    );
    let tokens = Tokens {
        input: 1,
        output: 2,
        cache_read: 3,
        cache_write: 4,
    };
    assert_eq!(first.tokens, tokens);
    let over = Over {
        since: 100,
        count: 9,
        median: Some(0.2),
        p95: Some(0.9),
    };
    assert_eq!(page.over, over);
    assert_eq!(
        super::tests::page(&[300, 200], false).before(),
        None,
        "with none older nothing is asked before"
    );
}

#[test]
fn the_median_and_the_95th_may_be_left_out_and_nothing_else() {
    let mut few = reply(&[300], false);
    few["over"] = json!({"since": 100, "count": 1});
    let Answer::Page(page) = Answer::read(&few) else {
        panic!("under five turns the watch leaves both out, and that is a page");
    };
    assert_eq!((page.over.median, page.over.p95), (None, None));
    let whole = reply(&[300], false);
    let misshapen = Answer::Unsaid(Unsaid::Misshapen);
    for (path, value) in [
        ("/turns", json!("none")),
        ("/more", Value::Null),
        ("/over", Value::Null),
        ("/over/since", json!("then")),
        ("/over/count", json!(-1)),
        ("/over/median", json!("some")),
        ("/over/p95", json!(-0.5)),
        ("/turns/0/at", json!("12:00")),
        ("/turns/0/at", json!(1.5)),
        ("/turns/0/model", Value::Null),
        ("/turns/0/kind", json!(3)),
        ("/turns/0/budget", Value::Null),
        ("/turns/0/dollars", json!("0.25")),
        ("/turns/0/dollars", json!(-0.25)),
        ("/turns/0/estimated", json!("yes")),
        ("/turns/0/tokens", Value::Null),
        ("/turns/0/tokens/input", json!(-1)),
        ("/turns/0/tokens/cache_read", json!("few")),
        ("/turns/0/tokens/cache_write", Value::Null),
    ] {
        let mut said = whole.clone();
        *said.pointer_mut(path).expect("the answer holds it") = value.clone();
        assert_eq!(
            Answer::read(&said),
            misshapen,
            "{path} as {value} is no answer: a turn read in part would say a figure the \
             watch never gave"
        );
    }
}

#[test]
fn each_refusal_reads_as_its_own_cause() {
    let read = |code: &str| Answer::read(&refusal(code));
    assert_eq!(
        read("no-session"),
        Answer::NoSession,
        "no log of the session is no figure at all"
    );
    let unsaid = [
        ("not-answering", Unsaid::NotAnswering),
        ("not-done", Unsaid::NotDone),
        ("unknown-ask", Unsaid::Older),
        ("bad-ask", Unsaid::Refused),
        ("something-new", Unsaid::Refused),
    ];
    for (code, why) in unsaid {
        assert_eq!(read(code), Answer::Unsaid(why), "{code}");
    }
    assert_eq!(
        Answer::read(&json!({"error": "no"})),
        Answer::Unsaid(Unsaid::Misshapen),
        "a refusal with no code is no answer"
    );
    let unreached = std::io::Error::other("no socket");
    assert_eq!(
        [
            Answer::of(Err(Unanswered::Unreached(unreached))),
            Answer::of(Err(Unanswered::Silent)),
            Answer::of(Ok(refusal("not-done"))),
        ],
        [
            Answer::Unsaid(Unsaid::Unreached),
            Answer::Unsaid(Unsaid::Silent),
            Answer::Unsaid(Unsaid::NotDone),
        ],
        "a watch not reached and one that says nothing are told apart"
    );
}

#[test]
fn a_cache_is_cold_where_nothing_was_read_and_something_written() {
    let with = |cache_read: u64, cache_write: u64| Turn {
        tokens: Tokens {
            input: 1,
            output: 1,
            cache_read,
            cache_write,
        },
        ..page(&[1], false).turns.remove(0)
    };
    assert_eq!(
        [
            with(0, 5).cold(false),
            with(0, 5).cold(true),
            with(0, 0).cold(false),
            with(7, 5).cold(false),
        ],
        [true, false, false, false],
        "but on a first turn, which had nothing to read"
    );
    let mut plan = with(0, 0);
    plan.dollars = 0.0;
    plan.estimated = false;
    let mut free = plan.clone();
    free.estimated = true;
    assert_eq!(
        (plan.nought(), free.nought(), with(0, 0).nought()),
        (true, false, false),
        "a plan's turn is nothing and not estimated"
    );
}

#[test]
fn opening_a_place_keeps_a_page_in_hand_until_the_newest_comes() {
    let kept = Kept::default();
    assert_eq!(
        kept.read("TIDE01", "s-tide01"),
        None,
        "nothing is held at first"
    );
    assert!(!kept.moved(), "and nothing held owes no making");
    kept.opens("TIDE01", "s-tide01");
    assert_eq!(
        (kept.read("TIDE01", "s-tide01"), kept.moved(), kept.moved()),
        (Some(Read::Unsaid(Unsaid::Asking)), true, false),
        "opened, it says its ask is out, and that it moved once"
    );
    kept.took(
        "TIDE01",
        "s-tide01",
        Answer::read(&reply(&[300, 200], true)),
    );
    let first = Read::Page(page(&[300, 200], true), None);
    assert_eq!(
        (kept.read("TIDE01", "s-tide01"), kept.moved()),
        (Some(first.clone()), true)
    );
    assert_eq!(
        (
            kept.read("TIDE01", "s-other"),
            kept.read("REEF01", "s-tide01")
        ),
        (None, None),
        "nothing of it is read of another session at the address, or of another cell"
    );
    // Shown again: the page stands while the newest is asked.
    kept.opens("TIDE01", "s-tide01");
    assert_eq!(
        kept.read("TIDE01", "s-tide01"),
        Some(first),
        "the page in hand stands while the newest is asked for"
    );
    kept.took("TIDE01", "s-tide01", Answer::Unsaid(Unsaid::Silent));
    assert_eq!(
        kept.read("TIDE01", "s-tide01"),
        Some(Read::Unsaid(Unsaid::Silent)),
        "a newest page the watch didn't give says why: the page from before would read \
         as the newest"
    );
    kept.opens("TIDE01", "s-tide01");
    kept.took("TIDE01", "s-tide01", Answer::read(&reply(&[400], false)));
    assert_eq!(
        kept.read("TIDE01", "s-tide01"),
        Some(Read::Page(page(&[400], false), None)),
        "and gives way to the newest as it comes"
    );
    // Another cell's place: the one held is let go.
    kept.opens("REEF01", "s-reef01");
    kept.took("TIDE01", "s-tide01", Answer::read(&reply(&[500], false)));
    assert_eq!(
        (
            kept.read("TIDE01", "s-tide01"),
            kept.read("REEF01", "s-reef01")
        ),
        (None, Some(Read::Unsaid(Unsaid::Asking))),
        "an answer that comes for a cell no longer shown is dropped"
    );
    kept.took("REEF01", "s-reef01", Answer::NoSession);
    assert_eq!(kept.read("REEF01", "s-reef01"), Some(Read::NoSession));
    // The same address with a session new to it starts over.
    kept.took("REEF01", "s-reef01", Answer::read(&reply(&[300], false)));
    kept.opens("REEF01", "s-newer");
    assert_eq!(
        (
            kept.read("REEF01", "s-newer"),
            kept.read("REEF01", "s-reef01")
        ),
        (Some(Read::Unsaid(Unsaid::Asking)), None),
        "a page of the session that had the address before is not kept for the next"
    );
    let _ = kept.moved();
    assert_eq!(
        (
            kept.lets_go(),
            kept.moved(),
            kept.read("REEF01", "s-newer"),
            kept.lets_go()
        ),
        (true, true, None, false),
        "let go as the launcher shuts, once"
    );
    assert!(!kept.moved(), "letting go of nothing moves nothing");
}

#[test]
fn the_place_made_says_whose_turns_are_asked_for_and_wakes_the_asking_as_that_changes() {
    let kept = Kept::default();
    let (stirs, stirred) = std::sync::mpsc::sync_channel(1);
    kept.stirred_by(stirs);
    assert_eq!(
        (kept.wanted("TIDE01"), stirred.try_recv().ok()),
        (None, None),
        "no place made, no session is asked for"
    );
    kept.wants("TIDE01", "s-tide01");
    assert_eq!(
        (
            kept.wanted("TIDE01"),
            kept.wanted("REEF01"),
            stirred.try_recv().ok()
        ),
        (Some("s-tide01".to_owned()), None, Some(())),
        "a place made names its cell's session, and wakes the asking"
    );
    kept.wants("TIDE01", "s-tide01");
    assert_eq!(
        stirred.try_recv().ok(),
        None,
        "made again of the same session it wakes nothing: no making asks"
    );
    kept.answered("TIDE01", "s-tide01", Answer::read(&reply(&[300], false)));
    kept.wants("TIDE01", "s-newer");
    assert_eq!(
        (
            kept.wanted("TIDE01"),
            stirred.try_recv().ok(),
            kept.holds("TIDE01", "s-tide01"),
            kept.holds("TIDE01", "s-newer")
        ),
        (Some("s-newer".to_owned()), Some(()), true, false),
        "a session that takes the address wakes the asking, which holds nothing of it"
    );
}

#[test]
fn an_answer_past_what_the_watch_could_give_is_no_answer() {
    let most: Vec<i64> = (0..256).collect();
    let past: Vec<i64> = (0..257).collect();
    assert_eq!(
        (
            matches!(Answer::read(&reply(&most, false)), Answer::Page(_)),
            Answer::read(&reply(&past, false))
        ),
        (true, Answer::Unsaid(Unsaid::Misshapen)),
        "more turns than the watch answers any ask with is misshapen"
    );
    let mut long = reply(&[300], false);
    long["turns"][0]["model"] = Value::from("m".repeat(257));
    assert_eq!(
        Answer::read(&long),
        Answer::Unsaid(Unsaid::Misshapen),
        "and so is a turn whose model is longer than any model's name"
    );
}

#[test]
fn earlier_is_asked_once_and_only_of_the_page_held() {
    let kept = Kept::default();
    assert_eq!(
        kept.earlier("TIDE01", 200),
        None,
        "nothing held, nothing asked"
    );
    kept.holding("TIDE01", "s-tide01", &reply(&[300, 200], true));
    let _ = kept.moved();
    assert_eq!(
        (
            kept.earlier("TIDE01", 300),
            kept.earlier("REEF01", 200),
            kept.moved()
        ),
        (None, None, false),
        "a press that names another turn than the page's last, or another cell, asks nothing"
    );
    assert_eq!(
        (
            kept.earlier("TIDE01", 200),
            kept.moved(),
            kept.earlier("TIDE01", 200)
        ),
        (Some("s-tide01".to_owned()), true, None),
        "the page's own is asked of its session, and not again while its ask is out"
    );
    let held = page(&[300, 200], true);
    assert_eq!(
        kept.read("TIDE01", "s-tide01"),
        Some(Read::Page(held.clone(), Some(Unsaid::Asking)))
    );
    kept.took_earlier("TIDE01", 200, Answer::Unsaid(Unsaid::NotDone));
    assert_eq!(
        kept.read("TIDE01", "s-tide01"),
        Some(Read::Page(held, Some(Unsaid::NotDone))),
        "a refusal leaves the page standing, with why"
    );
    assert_eq!(
        kept.earlier("TIDE01", 200),
        Some("s-tide01".to_owned()),
        "and pressed again it is asked again"
    );
    kept.took_earlier("TIDE01", 200, Answer::read(&reply(&[100, 50], false)));
    assert_eq!(
        kept.read("TIDE01", "s-tide01"),
        Some(Read::Page(page(&[100, 50], false), None)),
        "the page before takes the place of the one it was asked from"
    );
    let _ = kept.moved();
    kept.took_earlier("TIDE01", 200, Answer::read(&reply(&[9], false)));
    assert_eq!(
        (
            kept.read("TIDE01", "s-tide01"),
            kept.moved(),
            kept.earlier("TIDE01", 50)
        ),
        (Some(Read::Page(page(&[100, 50], false), None)), false, None),
        "an answer for a page since replaced is dropped, and a page with none older \
         has no Earlier to press"
    );
    // A refusal standing on Earlier is cleared as the place is shown anew.
    kept.holding("TIDE01", "s-tide01", &reply(&[300, 200], true));
    let _ = kept.earlier("TIDE01", 200);
    kept.took_earlier("TIDE01", 200, Answer::Unsaid(Unsaid::Silent));
    kept.opens("TIDE01", "s-tide01");
    assert_eq!(
        kept.read("TIDE01", "s-tide01"),
        Some(Read::Page(page(&[300, 200], true), None))
    );
}
