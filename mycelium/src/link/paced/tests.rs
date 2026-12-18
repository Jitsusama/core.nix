//! The tests of `../paced.rs`, its `tests` module, kept beside it so
//! the file that says what a far end reads of a presence, and how
//! soon a move of it goes, stays short: what reads as nothing moved,
//! what goes at once, on the pace or by the minute, and what an end
//! told as a worker is reads less of.

use serde_json::json;

use super::ReadAs::{Whole, Worker};
use super::*;

#[test]
fn ticking_fields_read_as_nothing_moved() {
    // Proves a presence whose only moves are of fields no far reader
    // takes as news reads the same, and one whose shown usage moves
    // does not.
    let before = json!({
        "session": "16V6F4",
        "at": "2026-11-28T18:00:00Z",
        "owner": {"pid": 1},
        "usage": {"day": "2026-11-28", "today": {"input": 1}, "turns": {"today": 3}},
    });
    let ticked = json!({
        "session": "16V6F4",
        "at": "2026-11-28T18:00:05Z",
        "owner": {"pid": 2},
        "usage": {"day": "2026-11-28", "today": {"input": 9}, "turns": {"today": 3}},
    });
    let turned = json!({
        "session": "16V6F4",
        "at": "2026-11-28T18:00:05Z",
        "usage": {"turns": {"today": 4}},
    });

    assert_eq!(read(&before, Whole), read(&ticked, Whole));
    assert_ne!(read(&before, Whole), read(&turned, Whole));

    // As a worker reads: what a step, a strip and the usage of a
    // session at work say is nothing moved; that it waits or not,
    // a field newly said, and when an idle one's last turn ended
    // are.
    let working = |step: &str, waits: Value, turn: &str| {
        json!({
            "session": "16V6F4", "busy": true, "step": step,
            "stepDetail": {"name": step}, "strip": [step], "waits": waits,
            "usage": {"turns": {"today": 3, "last": {"at": turn}}},
        })
    };
    let idle = |turn: &str, today: u64| {
        json!({"session": "16V6F4", "busy": false,
               "usage": {"turns": {"today": today, "last": {"at": turn}}}})
    };
    // One that says it is at work by its state alone, and one
    // that says neither way, which reads as not at work.
    let by_state = |turn: &str| {
        json!({"session": "16V6F4", "state": "busy",
               "usage": {"turns": {"last": {"at": turn}}}})
    };
    let silent =
        |turn: &str| json!({"session": "16V6F4", "usage": {"turns": {"last": {"at": turn}}}});
    let paused = |paused: bool| json!({"session": "16V6F4", "paused": paused});
    let one = working("a", json!([{"job": "j1"}]), "18:00:00");
    let two = working("b", json!([{"job": "j1"}, {"job": "j2"}]), "18:00:09");
    let none = working("a", json!([]), "18:00:00");
    let unsaid = json!({"session": "16V6F4", "busy": true});
    let stepping = json!({"session": "16V6F4", "busy": true, "step": "a"});
    assert_eq!(read(&one, Worker), read(&two, Worker));
    assert_ne!(read(&one, Whole), read(&two, Whole));
    // Council 000118 (F21 and F34), 8 December 2026: an install
    // landing moves what every session of a machine says of the
    // code it runs, twice, and a stub says it now. Nothing on a
    // worker acts on it, a watch there counts builds by it, so
    // it is unread there as a step is: said or not is read.
    let running = |runs: &str| json!({"session": "16V6F4", "code": {"runs": runs}});
    assert_eq!(
        read(&running("0a1b2c3"), Worker),
        read(&running("4d5e6f7"), Worker)
    );
    assert_ne!(
        read(&running("0a1b2c3"), Whole),
        read(&running("4d5e6f7"), Whole)
    );
    assert_ne!(read(&running("0a1b2c3"), Worker), read(&unsaid, Worker));
    assert_ne!(read(&one, Worker), read(&none, Worker));
    assert_ne!(read(&unsaid, Worker), read(&stepping, Worker));
    assert_eq!(
        read(&idle("18:00:00", 3), Worker),
        read(&idle("18:00:00", 9), Worker)
    );
    assert_ne!(
        read(&idle("18:00:00", 3), Worker),
        read(&idle("18:00:09", 3), Worker)
    );
    assert_eq!(
        read(&by_state("18:00:00"), Worker),
        read(&by_state("18:00:09"), Worker)
    );
    assert_ne!(
        read(&silent("18:00:00"), Worker),
        read(&silent("18:00:09"), Worker)
    );
    assert_ne!(read(&paused(false), Worker), read(&paused(true), Worker));
}

#[test]
fn a_footer_that_ticks_is_nothing_moved_to_a_worker() {
    // Proves the status line a session says in parts, which ticks
    // as its step does and nothing on a worker draws, reads there
    // as nothing moved; that it says one or not is read, and a
    // far end told whole reads each move.
    let saying = |meter: &str| {
        json!({"session": "16V6F4", "busy": true, "footer": {"drawn": true,
               "left": [], "right": [{"text": meter, "rank": 10}]}})
    };
    let unsaid = json!({"session": "16V6F4", "busy": true});
    assert_eq!(read(&saying("12%"), Worker), read(&saying("13%"), Worker));
    assert_ne!(read(&saying("12%"), Whole), read(&saying("13%"), Whole));
    assert_ne!(read(&saying("12%"), Worker), read(&unsaid, Worker));
}

#[test]
fn a_session_sent_goes_again_only_once_its_pace_allows() {
    // Proves a session sent is held back for ten seconds, and is due
    // when those end.
    let mut pacing = Pacing::default();
    let start = Instant::now();
    let paced = &Going::Paced;
    assert!(pacing.allows("16V6F4", start, paced, false));
    pacing.sent("16V6F4", start);

    assert!(!pacing.allows("16V6F4", start + Duration::from_secs(3), paced, false));
    assert_eq!(pacing.due(), Some(start + PACE));
    assert!(pacing.allows("16V6F4", start + PACE, paced, false));
}

#[test]
fn a_change_goes_as_what_a_far_end_reads_of_it_moved() {
    // Proves the same body goes not at all, a tick alone goes on the
    // minute's refresh, a read field on the pace, and a moved lease or
    // group at once; and that the same body shares the read last
    // judged.
    let mut pacing = Pacing::default();
    let mut said = |body: &Arc<Value>, leases: Vec<Value>| {
        let read = pacing.read("16V6F4", body, Whole);
        Said::of(Arc::clone(body), read, leases, None, None)
    };
    let first = Arc::new(json!({"session": "16V6F4", "at": "18:00:00", "step": "a"}));
    let sent = said(&first, vec![]);
    let same = said(&first, vec![]);
    let leased = said(&first, vec![json!({"kind": "change"})]);
    let grouped = Arc::new(
        json!({"session": "16V6F4", "at": "18:00:00", "step": "a", "groups": ["#harbour"]}),
    );
    let grouped = said(&grouped, vec![]);
    let ticked = Arc::new(json!({"session": "16V6F4", "at": "18:00:05", "step": "a"}));
    let ticked = said(&ticked, vec![]);
    let stepped = Arc::new(json!({"session": "16V6F4", "at": "18:00:05", "step": "b"}));
    let stepped = said(&stepped, vec![]);

    assert!(Arc::ptr_eq(&same.read, &sent.read));
    assert_eq!(sent.after(None), Going::AtOnce);
    assert_eq!(same.after(Some(&sent)), Going::Not);
    assert_eq!(ticked.after(Some(&sent)), Going::Refresh);
    assert_eq!(stepped.after(Some(&sent)), Going::Paced);
    assert_eq!(leased.after(Some(&sent)), Going::AtOnce);
    assert_eq!(grouped.after(Some(&sent)), Going::AtOnce);
    assert_eq!(Going::Refresh.after(false), REFRESH);
    assert_eq!(Going::Refresh.after(true), WORKER_REFRESH);
    assert_eq!(Going::Paced.after(true), PACE);

    // A read judged as one kind of end reads is not handed to the
    // other of the same body.
    let body = Arc::new(json!({"session": "16V6F4", "step": "b"}));
    let plain = pacing.read("16V6F4", &body, Whole);
    assert_ne!(plain, pacing.read("16V6F4", &body, Worker));
    assert_eq!(plain, pacing.read("16V6F4", &body, Whole));
}

#[test]
fn the_first_change_read_after_moved_leases_goes_at_once() {
    // Proves the first change a far end reads after a send that moved
    // the leases goes at once, a tick alone still on the refresh, and
    // the change after that on the pace; and that a first send holding
    // leases counts as moving them, one holding none as not.
    let mut pacing = Pacing::default();
    let mut said = |step: &str, at: &str, leases: Vec<Value>| {
        let body = Arc::new(json!({"session": "16V6F4", "at": at, "step": step}));
        let read = pacing.read("16V6F4", &body, Whole);
        Said::of(body, read, leases, None, None)
    };
    let lease = || vec![json!({"kind": "change"})];
    let first = said("a", "18:00:00", vec![]).going_after(None);
    let leased = said("a", "18:00:00", lease()).going_after(Some(&first));
    let ticked = said("a", "18:00:05", lease());
    let stepped = said("b", "18:00:05", lease()).going_after(Some(&leased));
    let again = said("c", "18:00:05", lease());
    let first_leased = said("a", "18:00:00", lease()).going_after(None);
    let unleased = said("b", "18:00:05", vec![]);

    assert_eq!(unleased.after(Some(&first)), Going::Paced);
    assert_eq!(ticked.after(Some(&leased)), Going::Refresh);
    assert_eq!(stepped.after(Some(&leased)), Going::AtOnce);
    assert_eq!(again.after(Some(&stepped)), Going::Paced);
    assert_eq!(stepped.after(Some(&first_leased)), Going::AtOnce);
}

#[test]
fn a_send_reading_the_same_after_moved_leases_keeps_the_next_change_at_once() {
    // Proves a tick or a newly named holder sent after the leases moved
    // leaves the first change a far end reads to go at once, since no
    // word went with the leases yet.
    let mut pacing = Pacing::default();
    let mut said = |step: &str, at: &str, held: Option<&str>| {
        let body = Arc::new(json!({"session": "16V6F4", "at": at, "step": step}));
        let read = pacing.read("16V6F4", &body, Whole);
        let leases = vec![json!({"kind": "change"})];
        Said::of(body, read, leases, held.map(str::to_owned), None)
    };
    let leased = said("a", "18:00:00", None).going_after(None);
    let ticked = said("a", "18:01:00", None).going_after(Some(&leased));
    let after_tick = said("b", "18:01:05", None);
    let held = said("a", "18:00:00", Some("tern")).going_after(Some(&leased));
    let after_held = said("b", "18:00:05", Some("tern"));

    assert_eq!(after_tick.after(Some(&ticked)), Going::AtOnce);
    assert_eq!(after_held.after(Some(&held)), Going::AtOnce);
}

#[test]
fn a_moved_fence_or_quest_goes_at_once() {
    // Proves a narrowed fence or a moved quest goes at once rather than
    // on the pace, since far authorisation reads them.
    let mut pacing = Pacing::default();
    let mut said = |body: Value| {
        let body = Arc::new(body);
        let read = pacing.read("16V6F4", &body, Whole);
        Said::of(body, read, vec![], None, None)
    };
    let sent = said(json!({"session": "16V6F4", "fence": "fence", "quest": "tern"}));
    let fenced = said(json!({"session": "16V6F4", "fence": "strict", "quest": "tern"}));
    let moved = said(json!({"session": "16V6F4", "fence": "fence", "quest": "wren"}));

    assert_eq!(fenced.after(Some(&sent)), Going::AtOnce);
    assert_eq!(moved.after(Some(&sent)), Going::AtOnce);
}

#[test]
fn what_the_person_waits_on_goes_at_once_where_a_step_waits_on_the_pace() {
    // Proves a session that asks the person, lays a look on his
    // list or hears that he left, a second after its last send,
    // goes at once, and so does the answer that ends it, since a
    // person waits on both; and that a step alone still goes on
    // the pace.
    let mut pacing = Pacing::default();
    let mut said = |body: Value| {
        let body = Arc::new(body);
        let read = pacing.read("16V6F4", &body, Whole);
        Said::of(body, read, vec![], None, None)
    };
    let sent = said(json!({"session": "16V6F4", "at": "18:00:00", "step": "a"}));
    for (field, says) in [
        ("wants", json!({"kind": "question", "said": "Which tide?"})),
        (
            "wanting",
            json!([{"kind": "question", "said": "Which tide?"}]),
        ),
        ("looks", json!([{"title": "The tide table"}])),
        ("person", json!("away")),
    ] {
        let mut body = json!({"session": "16V6F4", "at": "18:00:01", "step": "a"});
        body[field] = says;
        let asking = said(body);
        let answered = said(json!({"session": "16V6F4", "at": "18:00:02", "step": "a"}));

        assert_eq!(
            asking.after(Some(&sent)),
            Going::AtOnce,
            "a presence that newly says `{field}` waits behind its last send"
        );
        assert_eq!(
            answered.after(Some(&asking)),
            Going::AtOnce,
            "a presence whose `{field}` ended waits behind its last send"
        );
    }
    let stepped = said(json!({"session": "16V6F4", "at": "18:00:01", "step": "b"}));

    assert_eq!(
        stepped.after(Some(&sent)),
        Going::Paced,
        "a presence whose step alone moved skips the pace"
    );
    assert_eq!(
        Going::AtOnce.after(false),
        Duration::ZERO,
        "a presence going at once is held back"
    );
}

// Every link of a machine is handed the one body its store keeps of a
// session, or the one cut its links keep of it, and the links that
// read it alike send the same of it. A machine of forty links once
// kept what far ends read of every session forty times over, so that
// is kept once for them all.
#[test]
fn links_that_read_a_body_alike_keep_one_read_of_it() {
    let (mut tern, mut wren, mut gull) = (Pacing::default(), Pacing::default(), Pacing::default());
    let footer = json!({"drawn": true});
    let body = json!({"session": "s", "at": "18:00:01", "step": "a", "footer": footer});
    let body = Arc::new(body);
    let ours = tern.read("s", &body, Worker);
    let theirs = wren.read("s", &body, Worker);
    assert!(
        Arc::ptr_eq(&ours, &theirs),
        "two links that read a body as a worker does kept a read of it each"
    );
    assert_eq!(
        gull.read("s", &body, Whole).get("step"),
        Some(&json!("a")),
        "a link that reads it whole was given what a worker reads of it"
    );

    // The status line is read as said only by a link whose far
    // end's viewers show the session, so that link's read is its own.
    wren.watches("s", true);
    let drawn = wren.read("s", &body, Worker);
    let plain = tern.read("s", &body, Worker);
    assert_eq!(
        (drawn.get(FOOTER), plain.get(FOOTER)),
        (Some(&footer), Some(&Value::Null)),
        "a footer is read as said by the link whose viewers show its session, and by no other"
    );

    // Nothing but the links that hold a read keeps it.
    let kept = Arc::downgrade(&ours);
    drop((tern, wren, gull));
    drop((ours, theirs, drawn, plain));
    assert!(
        kept.upgrade().is_none(),
        "a read no link holds is still kept"
    );
}
