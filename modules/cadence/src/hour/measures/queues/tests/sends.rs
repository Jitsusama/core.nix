//! The sends' row where no VM run went through in the day: what holds it
//! quiet, when it says none is sent from here, what a build turned away
//! does to its ask, and what the hour keeps of their use.

use super::*;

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
