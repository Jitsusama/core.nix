use super::*;

/// 2026-11-21T12:00:00Z.
const NOW: i64 = 1_795_262_400;

/// One job as the priority workflow writes it when the job ends, its
/// fields as on 21 November: given its turn at `started`, or giving up
/// waiting when that is none.
fn outcome(kind: &str, asked: &str, started: Option<&str>, ended: &str, waited: i64) -> String {
    let mut o = serde_json::json!({
        "v": 1, "id": "mwqw-1", "kind": kind, "class": "bulk", "what": "git fetch",
        "session": "s", "asked": asked, "ended": ended, "waitedS": waited,
        "capped": false, "beside": {"vms": 0, "builds": 0, "cappedBuilds": 0, "cpuPressure": 0},
        "bookedGib": 6, "waitedOn": {"memory": waited, "order": 0},
    });
    if let Some(started) = started {
        o["started"] = started.into();
        o["ranS"] = 1.into();
    }
    o.to_string()
}

/// A send as nix-offload notes it when it ends, to a builder `on`.
fn send(at: i64, on: &str, waited: i64) -> String {
    format!(r#"{{"at":{at},"on":"{on}","seconds":30,"status":0,"waited":{waited}}}"#)
}

fn found<'a>(measures: &'a [Measure], key: &str) -> &'a Measure {
    measures
        .iter()
        .find(|m| m.key == format!("{QUEUE}{key}"))
        .unwrap_or_else(|| panic!("no measure for {key} in {measures:?}"))
}

fn sorted(mut waits: Vec<f64>) -> Vec<f64> {
    waits.sort_by(f64::total_cmp);
    waits
}

#[test]
fn each_turn_counts_its_own_wait_once_it_ends_within_the_day() {
    // Each waitedS differs from its asked-to-started time, so the test sees
    // which was read: the workflow's own wait, where the line has one.
    let outcomes = [
        outcome(
            "world-walk",
            "2026-11-21T11:00:00Z",
            Some("2026-11-21T11:00:05Z"),
            "2026-11-21T11:01:00Z",
            4,
        ),
        // Gave up after ten minutes without a turn.
        outcome(
            "world-walk",
            "2026-11-21T10:00:00Z",
            None,
            "2026-11-21T10:10:00Z",
            590,
        ),
        // Asked more than a day ago, it waited long and ended today.
        outcome(
            "world-walk",
            "2026-11-20T10:00:00Z",
            Some("2026-11-21T11:00:00Z"),
            "2026-11-21T11:30:00Z",
            89_000,
        ),
        // Ended a day and more ago, and a build: neither is today's turn.
        outcome(
            "world-walk",
            "2026-11-20T11:00:00Z",
            Some("2026-11-20T11:30:00Z"),
            "2026-11-20T11:40:00Z",
            1800,
        ),
        outcome(
            "build",
            "2026-11-21T11:00:00Z",
            Some("2026-11-21T11:01:00Z"),
            "2026-11-21T11:02:00Z",
            50,
        ),
        // An older line with no waitedS waited from asking to its turn.
        serde_json::json!({
            "kind": "build",
            "asked": "2026-11-21T09:00:00Z",
            "started": "2026-11-21T09:02:00Z",
            "ended": "2026-11-21T09:05:00Z",
        })
        .to_string(),
    ]
    .join("\n");
    let walks = turns(&outcomes, "world-walk", NOW);
    assert_eq!(
        sorted(walks.waits),
        vec![4.0, 590.0, 89_000.0],
        "each of the turns that ended today, one asked yesterday too, by its waitedS"
    );
    assert_eq!(walks.flow, "3 ended in a day", "its flow is what ended");
    assert_eq!(
        sorted(turns(&outcomes, "build", NOW).waits),
        vec![50.0, 120.0],
        "builds read apart, an old line by asked to started"
    );
}

#[test]
fn only_a_vm_runs_send_counts_against_the_vm_runs_target() {
    let sends = [
        send(NOW - 60, "vm-12", 300),
        send(NOW - 70, "nearby", 0),
        send(NOW - 80, "nearby", 0),
        send(NOW - DAY - 1, "vm-11", 900),
        "not a line".to_owned(),
    ]
    .join("\n");
    let read = super::sends(&sends, NOW);
    assert_eq!(
        read.waits,
        vec![300.0],
        "the quick sends hid the VM run's wait"
    );
}

/// Each queue's measure where only the sends' record, `sends`, was read.
fn of_sends(sends: &str) -> Vec<Measure> {
    let records = Records {
        outcomes: None,
        sends: Some(sends),
        landed: None,
        aboard: None,
    };
    queues(&records, NOW, &mut Sent::default())
}

#[test]
fn the_sends_say_how_long_ago_their_last_vm_run_ended() {
    let records = |sends: &str| found(&of_sends(sends), "sends").says.clone();
    // Three VM runs, the latest 20 hours ago and not the first written,
    // and a quick send a minute ago, which is no VM run's end.
    let old = [
        send(NOW - 23 * 3600, "vm-11", 30),
        send(NOW - 20 * 3600 - 59, "vm-12", 450),
        send(NOW - 22 * 3600, "vm-11", 60),
        send(NOW - 60, "nearby", 0),
    ]
    .join("\n");
    assert_eq!(
        records(&old),
        "p90 seconds waiting for a VM run's builder (median 60, worst 450; 3 ended in a day, \
         the last 20 h ago, few waits)",
        "waits about to age out weren't said to be old, by their latest"
    );
    // Minutes under two hours, hours from there.
    for (ago, said) in [(2 * 3600 - 1, "119 min"), (2 * 3600, "2 h")] {
        let says = records(&send(NOW - ago, "vm-12", 30));
        assert!(
            says.contains(&format!("1 ended in a day, the last {said} ago,")),
            "a VM run {ago} s ago wasn't said {said} ago: {says}"
        );
    }
    // One that says no wait still says when it ended.
    let unsaid = format!(r#"{{"at":{},"on":"vm-12","seconds":30}}"#, NOW - 60);
    assert!(
        records(&unsaid).ends_with(": 1 ended in a day, the last 1 min ago, no wait said"),
        "a VM run with no wait said lost when it ended: {}",
        records(&unsaid)
    );
}

/// A line as nix-offload notes a part that was sent nowhere: built here,
/// or kept as already passed.
fn unsent_line(at: i64) -> String {
    format!(r#"{{"at":{at},"on":null,"seconds":0,"status":0,"sent":null}}"#)
}

/// A line as nix-offload notes a build that asked to leave this machine
/// and didn't, exiting `status`: 75 where no builder took it, 64 where
/// none can.
fn turned_away(at: i64, status: i64) -> String {
    format!(r#"{{"at":{at},"on":null,"seconds":1800,"status":{status},"sent":null,"waited":1800}}"#)
}

/// What the sends' row says before what holds it quiet or unsent.
const ROW: &str = "seconds waiting for a VM run's builder";

/// The sends' row at `now` and whether it answers their ask, from their
/// `record` and what the last hour `kept` of their use.
fn sends_row(record: &str, now: i64, kept: &mut Sent) -> (String, bool) {
    let records = Records {
        outcomes: None,
        sends: Some(record),
        landed: None,
        aboard: None,
    };
    let measures = queues(&records, now, kept);
    let row = found(&measures, "sends");
    (row.says.clone(), answered("queue:sends", &measures))
}

#[test]
fn sends_with_none_sent_for_longer_than_an_ask_is_given_answer_their_ask() {
    let read = |record: &str| sends_row(record, NOW, &mut Sent::default());
    // The last send of any kind left ten days ago; the lines since were
    // sent nowhere, one of them within the hour.
    let gone = [
        send(NOW - 12 * DAY, "vm-12", 450),
        send(NOW - 10 * DAY - 3600, "nearby", 0),
        unsent_line(NOW - DAY),
        unsent_line(NOW - 60),
    ]
    .join("\n");
    let measures = of_sends(&gone);
    let sent = found(&measures, "sends");
    assert_eq!(
        (sent.says.as_str(), sent.target, sent.owner.as_str()),
        (
            "seconds waiting for a VM run's builder: no build sent from here in over a week, \
             the last 10 days ago",
            None,
            KEEPER
        ),
        "sends long gone were judged, read as sent by a line sent nowhere, or didn't say \
         when the last was"
    );
    assert!(
        answered("queue:sends", &measures),
        "an ask of sends nothing sends any more stayed open"
    );
    // Silent on the edge, nine days: two past the week an ask is given,
    // so a day's run has said the ask late before silence answers it.
    assert_eq!(
        read(&send(NOW - 9 * 86_400, "nearby", 0)),
        (
            format!("{ROW}: no build sent from here in over a week, the last 9 days ago"),
            true
        ),
        "sends silent two days past an ask's week weren't said unsent, with how long"
    );
    // A build no builder took as long ago doesn't hold the row quiet.
    let both = [
        send(NOW - 12 * DAY, "vm-12", 450),
        turned_away(NOW - 9 * 86_400, 64),
    ]
    .join("\n");
    assert_eq!(
        read(&both),
        (format!("{ROW}{UNSENT}, the last 12 days ago"), true),
        "a build turned away nine days ago kept the ask of sends long gone"
    );
    // A time as far back as a line can say leaves a span to say, not a
    // count past what the hour can hold, nor one below nothing.
    let far = format!(r#"{{"at":{},"on":"vm-12"}}"#, i64::MIN);
    assert_eq!(
        read(&far),
        (
            format!("{ROW}{UNSENT}, the last 106751991167300 days ago"),
            true
        ),
        "a send timed before any day wasn't said unsent, or its span ran over"
    );
}

/// With no build known to have left, the silence runs from the newest
/// thing the hour knows: a build turned away, or else when it began
/// reading the record, so such a machine's ask isn't kept for good.
#[test]
fn sends_with_no_build_known_to_have_left_answer_as_late_as_any_other() {
    let watched = |since: i64| Sent {
        since: Some(since),
        ..Sent::default()
    };
    let nothing = unsent_line(NOW - 60);
    for (what, record, mut kept, says, answers) in [
        (
            "with one turned away nine days ago and nothing since",
            turned_away(NOW - 9 * DAY, 75),
            Sent::default(),
            format!("{ROW}{UNSENT}, one no builder took 9 days ago"),
            true,
        ),
        (
            "with one turned away a second less than nine days ago",
            turned_away(NOW - 9 * DAY + 1, 75),
            Sent::default(),
            format!("{ROW}{QUIET}, one no builder took 8 days ago"),
            false,
        ),
        (
            "read for nine days with no use in their record",
            nothing.clone(),
            watched(NOW - 9 * DAY),
            format!("{ROW}{UNSENT}, none in the 9 days the hour has read its record"),
            true,
        ),
        (
            "read a second less than nine days with no use in their record",
            nothing,
            watched(NOW - 9 * DAY + 1),
            format!("{ROW}{QUIET}, no build sent in its record"),
            false,
        ),
    ] {
        assert_eq!(
            sends_row(&record, NOW, &mut kept),
            (says, answers),
            "sends {what} kept their ask for good, or answered it early"
        );
    }
    // A build here that failed asked for no builder, so it holds nothing.
    for status in [1, 76, 255] {
        let failed = format!(r#"{{"at":{},"on":null,"status":{status}}}"#, NOW - 60);
        let record = [send(NOW - 10 * DAY, "nearby", 0), failed].join("\n");
        assert_eq!(
            sends_row(&record, NOW, &mut Sent::default()),
            (format!("{ROW}{UNSENT}, the last 10 days ago"), true),
            "a build here that ended {status} kept the ask of sends long gone"
        );
    }
}

/// A build no builder took in the day the waits are judged over waited
/// longer than any of them, so it holds the ask of a row within its
/// target, and the row says it.
#[test]
fn a_build_turned_away_in_the_day_holds_the_ask_of_sends_within_their_target() {
    let read = |away: i64| {
        let record = [turned_away(away, 75), send(NOW - 60, "vm-12", 5)].join("\n");
        sends_row(&record, NOW, &mut Sent::default())
    };
    let (says, answers) = read(NOW - 3600);
    assert!(
        says.starts_with("p90 seconds waiting")
            && says.ends_with(", one no builder took 60 min ago")
            && !answers,
        "a VM run through in five seconds answered the ask in the hour a build was \
         turned away, or the row didn't say one was: {says}"
    );
    let (says, answers) = read(NOW - DAY);
    assert!(
        !says.contains("no builder took") && answers,
        "a build turned away a day ago, out of the day judged, held the ask: {says}"
    );
}

/// Quiet keeps the ask, as a machine idle a weekend or one whose every
/// send is wedged reads so, and the row says what holds it quiet, so an
/// ask that stays open can be told from the card.
#[test]
fn quiet_sends_keep_their_ask_and_say_what_holds_them_quiet() {
    let old = send(NOW - 10 * DAY, "vm-12", 450);
    let untimed = r#"{"at":"2026-11-01T00:00:00Z","on":"vm-12","waited":450}"#;
    let none = "no build sent in its record";
    let no_time = "a send in its record has no time the hour can read";
    for (what, record, holds) in [
        (
            "silent a second less than nine days",
            send(NOW - 9 * 86_400 + 1, "nearby", 0),
            "the last build sent 8 days ago",
        ),
        // Hours under two days, days from there.
        (
            "silent two days",
            send(NOW - 2 * DAY, "vm-12", 450),
            "the last build sent 2 days ago",
        ),
        (
            "silent a second less than two days",
            send(NOW - 2 * DAY + 1, "vm-12", 450),
            "the last build sent 47 h ago",
        ),
        // A send ahead of a clock set back says something still sends.
        (
            "sent ahead of the hour",
            [old.clone(), send(NOW + 60, "vm-12", 5)].join("\n"),
            "a send in its record is timed after this hour",
        ),
        // No send the hour can read may be a record it can't.
        ("unread lines", "not a line\n".to_owned(), none),
        ("no line", String::new(), none),
        ("no send", unsent_line(NOW - 10 * DAY), none),
        ("a time that is no count", untimed.to_owned(), no_time),
        // A writer that changed how it says a time still sends.
        (
            "an old send beside one whose time is no count",
            [old.as_str(), untimed].join("\n"),
            no_time,
        ),
        // A build no builder took is the queue at its worst, not gone.
        (
            "a build no builder took since the last left",
            [old.clone(), turned_away(NOW - 3600, 75)].join("\n"),
            "the last build sent 10 days ago, one no builder took 60 min ago",
        ),
        (
            "a build no builder can take since the last left",
            [old.clone(), turned_away(NOW - 3 * 3600, 64)].join("\n"),
            "the last build sent 10 days ago, one no builder took 3 h ago",
        ),
        (
            "one turned away a second less than nine days ago",
            [old.clone(), turned_away(NOW - 9 * 86_400 + 1, 75)].join("\n"),
            "the last build sent 10 days ago, one no builder took 8 days ago",
        ),
        (
            "builds no builder took and none that left",
            turned_away(NOW - 3600, 75),
            "one no builder took 60 min ago",
        ),
        // One turned away before the last left says no more than it.
        (
            "a build turned away before the last left",
            [
                turned_away(NOW - 5 * DAY, 75),
                send(NOW - 3 * DAY, "nearby", 0),
            ]
            .join("\n"),
            "the last build sent 3 days ago",
        ),
    ] {
        assert_eq!(
            sends_row(&record, NOW, &mut Sent::default()),
            (format!("{ROW}{QUIET}, {holds}"), false),
            "sends {what} answered the ask, or didn't say what holds them quiet"
        );
    }
}

/// The hour reads only the end of the sends' record, which a busy
/// machine's last send leaves before it is nine days old.
#[test]
fn the_hour_keeps_when_the_sends_were_last_used_past_what_it_reads() {
    let mut kept = Sent::default();
    let first = [
        turned_away(NOW - 6 * DAY, 75),
        send(NOW - 5 * DAY, "vm-12", 450),
        send(NOW + 60, "nearby", 0),
    ]
    .join("\n");
    sends_row(&first, NOW, &mut kept);
    let seen = Sent {
        left: Some(NOW - 5 * DAY),
        away: Some(NOW - 6 * DAY),
        since: Some(NOW),
    };
    assert_eq!(
        kept, seen,
        "the hour didn't keep when a build last left, when one was last turned away and \
         since when it has read their record, or kept one timed after it"
    );
    // Later hours read a record whose end holds neither any more.
    let end = unsent_line(NOW + 3 * DAY);
    assert_eq!(
        sends_row(&end, NOW + 4 * DAY - 1, &mut kept),
        (
            format!("{ROW}{QUIET}, the last build sent 8 days ago"),
            false
        ),
        "a send that had left the read wasn't known a second before nine days"
    );
    assert_eq!(
        sends_row(&end, NOW + 4 * DAY, &mut kept),
        (format!("{ROW}{UNSENT}, the last 9 days ago"), true),
        "a send that had left the read kept its ask open for good"
    );
    // An older read moves nothing back, and an unread record nothing.
    sends_row(&send(NOW - 20 * DAY, "nearby", 0), NOW, &mut kept);
    let unread = Records {
        outcomes: None,
        sends: None,
        landed: None,
        aboard: None,
    };
    let _ = queues(&unread, NOW, &mut kept);
    assert_eq!(
        kept, seen,
        "an older read, or a record unread, lost what the hour kept"
    );
    // A build turned away that has left the read holds the row as kept.
    let mut refused = Sent {
        left: Some(NOW - 10 * DAY),
        away: Some(NOW - DAY),
        since: None,
    };
    assert_eq!(
        sends_row(&unsent_line(NOW - 60), NOW, &mut refused),
        (
            format!("{ROW}{QUIET}, the last build sent 10 days ago, one no builder took 24 h ago"),
            false
        ),
        "a build turned away that had left the read no longer held the row quiet"
    );
    // What was kept under a clock since set back still says one sends,
    // in words that name the hour's own record of it, not the sends'.
    let left = Sent {
        left: Some(NOW + 3600),
        ..Sent::default()
    };
    let away = Sent {
        away: Some(NOW + 3600),
        ..Sent::default()
    };
    for mut ahead in [left, away] {
        assert_eq!(
            sends_row(&unsent_line(NOW - 60), NOW, &mut ahead),
            (
                format!("{ROW}{QUIET}, the hour kept a send timed after this hour"),
                false
            ),
            "a send kept from a clock since set back answered the ask, or gave a span \
             below nothing"
        );
    }
}

#[test]
fn a_riders_wait_counts_from_boarding_and_one_still_aboard_counts_so_far() {
    let landed = [
        // Three riders landed in one run: one boarded 35 minutes before,
        // and one whose file had gone, so merge-net kept no time for it.
        serde_json::json!({
            "at": NOW - 3600,
            "heads": ["a", "b", "h"],
            "boarded": [NOW - 3600 - 2100, NOW - 3600 - 600, null],
            "landed": "c",
            "seconds": 420,
        })
        .to_string(),
        // Before landings said when their riders boarded: flow, no wait.
        format!(
            r#"{{"at":{},"heads":["d"],"landed":"e","seconds":127}}"#,
            NOW - 7200
        ),
        format!(
            r#"{{"at":{},"heads":["f"],"boarded":[{}],"landed":"g","seconds":9}}"#,
            NOW - DAY - 1,
            NOW - DAY - 100
        ),
        // A rider the train refused, 15 minutes after it boarded, as
        // merge-net's keep_left writes one.
        format!(
            r#"{{"at":{},"fell":["x"],"boarded":[{}]}}"#,
            NOW - 1800,
            NOW - 2700
        ),
        // A rider that stepped off, its pull request a draft, 100 s on.
        format!(
            r#"{{"at":{},"off":["y"],"boarded":[{}]}}"#,
            NOW - 1900,
            NOW - 2000
        ),
    ]
    .join("\n");
    let read = trains(&landed, &[NOW - 3000], NOW);
    assert_eq!(
        read.waits,
        vec![100.0, 600.0, 900.0, 2100.0, 3000.0],
        "a run's length was read as its riders' wait, or one aboard or left didn't count"
    );
    assert_eq!(
        read.flow, "4 landed in a day, 2 left unlanded, 1 aboard",
        "riders, not trains"
    );
    assert_eq!(read.through, 7, "every rider went through");
}

#[test]
fn each_queue_says_its_wait_or_that_nothing_passed_or_that_it_went_unread() {
    let outcomes = [
        ("2026-11-21T11:00:00Z", "2026-11-21T11:00:01Z", 1),
        ("2026-11-21T11:05:00Z", "2026-11-21T11:05:01Z", 1),
        ("2026-11-21T11:10:00Z", "2026-11-21T11:13:00Z", 180),
    ]
    .map(|(asked, started, waited)| {
        outcome(
            "world-walk",
            asked,
            Some(started),
            "2026-11-21T11:20:00Z",
            waited,
        )
    })
    .join("\n");
    let records = Records {
        outcomes: Some(&outcomes),
        sends: None,
        landed: Some(""),
        aboard: Some(&[]),
    };
    let measures = queues(&records, NOW, &mut Sent::default());
    assert_eq!(measures.len(), 4, "every queue has its line: {measures:?}");
    let walks = found(&measures, "world-walks");
    assert_eq!(
        walks.now, 180.0,
        "three waits are judged by their p90, which a stuck one shows"
    );
    assert_eq!(walks.target, Some(60.0), "a minute at most");
    assert_eq!(
        walks.owner, "85PKB2",
        "the World git turns' keeper, the harness workflow's"
    );
    assert_eq!(walks.class, Class::Queues, "on the queues section");
    assert_eq!(
        walks.says,
        "p90 seconds waiting for a World git turn (median 1, worst 180; 3 ended in a day, \
         few waits)",
        "names the wait, its spread and its flow, and that its waits were few"
    );
    let builds = found(&measures, "builds");
    assert!(
        builds.target.is_none() && builds.says.ends_with(QUIET),
        "a quiet queue wasn't said as quiet: {builds:?}"
    );
    let sent = found(&measures, "sends");
    assert!(
        sent.target.is_none() && sent.says.ends_with(UNREAD),
        "an unread record wasn't said as unread: {sent:?}"
    );
    assert!(
        found(&measures, "trains").says.ends_with(QUIET),
        "a train with none landed and none aboard is quiet"
    );
    assert_eq!(
        ["builds", "sends", "trains"].map(|key| found(&measures, key).owner.as_str()),
        ["85PKB2", "80ECO2", "80ECO2"],
        "a queue, quiet or unread, wasn't its record's keeper's: builds the harness \
         workflow's, sends nix-offload's, the train the net's"
    );
    assert!(
        queues(
            &Records {
                aboard: None,
                ..records
            },
            NOW,
            &mut Sent::default()
        )
        .iter()
        .any(|m| m.key == "queue:trains" && m.says.ends_with(UNREAD)),
        "riders that couldn't be listed weren't said as unread"
    );
}

#[test]
fn from_seventeen_waits_the_p90_stands_apart_and_waits_unsaid_keep_the_ask() {
    let records = Records {
        outcomes: None,
        sends: None,
        landed: None,
        aboard: None,
    };
    // Builds with two of ten minutes and the rest quick: seventeen's p90 is
    // the third worst, and said to be of enough waits, where sixteen's is
    // the second worst, and said to be of few.
    for (n, p90, few) in [(17, 1.0, false), (16, 600.0, true)] {
        let builds = (0..n)
            .map(|i| {
                let asked = format!("2026-11-21T11:{i:02}:00Z");
                let waited = if i >= n - 2 { 600 } else { 1 };
                outcome(
                    "build",
                    &asked,
                    Some(&asked),
                    "2026-11-21T11:30:00Z",
                    waited,
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        let read = queues(
            &Records {
                outcomes: Some(&builds),
                ..records
            },
            NOW,
            &mut Sent::default(),
        );
        let builds = found(&read, "builds");
        assert!(
            (builds.now - p90).abs() < f64::EPSILON && builds.says.contains("few waits") == few,
            "{n} waits' p90 or their being few was misread: {builds:?}"
        );
    }
    // VM runs that ended without saying how long they waited went through.
    let unsaid = format!(r#"{{"at":{},"on":"vm-12","seconds":30}}"#, NOW - 60);
    let sent = queues(
        &Records {
            sends: Some(&unsaid),
            ..records
        },
        NOW,
        &mut Sent::default(),
    );
    let sent = found(&sent, "sends");
    assert!(
        sent.target.is_none()
            && !sent.says.contains(QUIET)
            && !answered(&sent.key, std::slice::from_ref(sent)),
        "a queue that let work through without its waits read as quiet: {sent:?}"
    );
}

#[test]
fn a_queues_ask_is_answered_back_in_and_held_while_quiet_or_unread_the_trains_too() {
    let queue = |says: &str, now: f64, target: Option<f64>| Measure {
        key: "queue:sends".to_owned(),
        class: Class::Queues,
        says: says.to_owned(),
        now,
        target,
        owner: KEEPER.to_owned(),
        behind: Vec::new(),
    };
    let key = "queue:sends";
    assert!(
        !answered(key, &[queue("x", 300.0, Some(120.0))]),
        "still past"
    );
    assert!(answered(key, &[queue("x", 30.0, Some(120.0))]), "back in");
    assert!(
        !answered(key, &[queue(&format!("x{QUIET}"), 0.0, None)]),
        "a quiet queue answered the ask, though a wedged one reads the same"
    );
    assert!(
        !answered(key, &[queue(&format!("x{UNREAD}"), 0.0, None)]),
        "an unread record answered the ask"
    );
    assert!(answered(key, &[]), "a queue gone from the hour is answered");
    assert!(
        answered(key, &[queue(&format!("x{UNSENT}, y"), 0.0, None)]),
        "sends nothing sends any more kept their ask"
    );
    let idle = Measure {
        key: "queue:trains".to_owned(),
        ..queue(&format!("x{QUIET}"), 0.0, None)
    };
    assert!(
        !answered("queue:trains", std::slice::from_ref(&idle)),
        "a quiet train answered its ask, though one that can't start reads quiet too"
    );
    let worded = Measure {
        key: "queue:trains".to_owned(),
        ..queue(&format!("x{UNSENT}"), 0.0, None)
    };
    assert!(
        !answered("queue:trains", std::slice::from_ref(&worded)),
        "the sends' words answered another queue's ask"
    );
}

#[test]
fn the_worst_queue_is_the_one_furthest_past_its_target() {
    let queue = |key: &str, now: f64, target: f64| Measure {
        key: format!("{QUEUE}{key}"),
        class: Class::Queues,
        says: String::new(),
        now,
        target: Some(target),
        owner: KEEPER.to_owned(),
        behind: Vec::new(),
    };
    let mut measures = vec![
        // Twice its target, against three times.
        queue("trains", 2400.0, 1200.0),
        queue("world-walks", 180.0, 60.0),
        queue("sends", 30.0, 120.0),
    ];
    assert_eq!(
        worst(&measures).map(|m| m.key.as_str()),
        Some("queue:world-walks"),
        "furthest past as a share of its target"
    );
    // A measure off the queues is never the worst queue, however far past.
    measures.push(Measure {
        key: "merge-to-on".to_owned(),
        class: Class::Ship,
        ..queue("x", 900.0, 18.0)
    });
    assert_eq!(
        worst(&measures).map(|m| m.key.as_str()),
        Some("queue:world-walks"),
        "only queues are asked"
    );
    assert!(
        worst(&[queue("sends", 30.0, 120.0)]).is_none(),
        "every queue in asks nothing"
    );
}

#[test]
fn every_queue_the_card_reads_is_one_the_definition_of_good_is_checked_against() {
    let read = Records {
        outcomes: Some(""),
        sends: None,
        landed: Some(""),
        aboard: Some(&[]),
    };
    let read: Vec<String> = queues(&read, NOW, &mut Sent::default())
        .into_iter()
        .map(|m| m.key)
        .collect();
    let all: Vec<String> = ALL.iter().map(|q| format!("{QUEUE}{}", q.key)).collect();
    assert_eq!(
        read, all,
        "a queue the card reads isn't in ALL, so the page's test never checks its target"
    );
}
