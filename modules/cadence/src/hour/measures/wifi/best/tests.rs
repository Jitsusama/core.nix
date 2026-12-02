use super::*;

/// Two made-up access points, so no real network is named here.
const NEAR: &str = "02:00:00:00:00:0a";
const FAR: &str = "02:00:00:00:00:0b";
const ELSEWHERE: &str = "02:00:00:00:00:0c";

/// The first minute, 11:25 in UTC.
const AT: i64 = 1_795_433_100;

/// One minute's line as wifid writes it, with its best-effort p95 and
/// loss, and wifid's wait on the CPU, read or not.
fn said_by_wifid(bssid: &str, p95: &str, lost: &str, wait: Option<&str>) -> String {
    let wait = wait.map_or("; wifid's wait on the CPU unread".to_owned(), |wait| {
        format!("; wifid waited on the CPU {wait} of the minute")
    });
    format!(
        "wlp0s20f3 on {bssid}: gateway 5.3 ms at p50, {p95} at p95, {lost}% of 121 echoes \
         lost; video 9.0 ms at p95, 0.0% of 120 echoes answered past 1 s, 0 unanswered; 0.00 \
         in 100 frames sent again, 0.00 lost{wait}; signal -45 dBm; moving 11 of 1200 Mbit/s"
    )
}

/// One journal entry as journalctl's json prints it, `n` minutes on.
fn entry(n: i64, message: &str) -> String {
    serde_json::json!({
        "__REALTIME_TIMESTAMP": ((AT + 60 * n) * 1_000_000).to_string(),
        "MESSAGE": message,
    })
    .to_string()
}

/// `n` quick minutes on `ELSEWHERE`, from minute `from` on, filling an
/// hour to `ENOUGH` without naming another slow access point.
fn quick_elsewhere(from: i64, n: i64) -> Vec<String> {
    let quick = said_by_wifid(ELSEWHERE, "9.0 ms", "0.0", Some("0.0 ms"));
    (from..from + n).map(|m| entry(m, &quick)).collect()
}

fn read(message: &str) -> Option<Minute> {
    minute(&serde_json::from_str(&entry(0, message)).ok()?)
}

#[test]
fn a_minute_is_slow_past_wifids_own_bars_for_leaving_a_radio() {
    let slow = |p95: &str, lost: &str| {
        read(&said_by_wifid(NEAR, p95, lost, Some("0.0 ms")))
            .as_ref()
            .is_some_and(Minute::slow)
    };
    assert!(!slow("40.0 ms", "2.0"), "a minute at both bars read slow");
    assert!(slow("40.1 ms", "0.0"), "a p95 past 40 ms read quick");
    assert!(slow("9.0 ms", "2.1"), "a loss past 2% read quick");
    assert!(slow("none", "100.0"), "a minute none answered read quick");
}

#[test]
fn a_minute_says_wifids_wait_on_the_cpu_where_it_was_read() {
    let wait = |wait: Option<&str>| read(&said_by_wifid(NEAR, "9.0 ms", "0.0", wait))?.wait;
    assert_eq!(wait(Some("38.9 ms")), Some(38.9), "the wait said");
    assert_eq!(wait(None), None, "a wait unread");
    let older =
        said_by_wifid(NEAR, "9.0 ms", "0.0", None).replace("; wifid's wait on the CPU unread", "");
    assert_eq!(
        read(&older).map(|m| (m.wait, m.p95)),
        Some((None, Some(9.0))),
        "a line from a wifid writing no wait wasn't read for its best effort"
    );
}

#[test]
fn slow_minutes_are_counted_and_named_by_access_point_against_five() {
    let quick = said_by_wifid(NEAR, "9.0 ms", "0.0", Some("0.0 ms"));
    let slow = said_by_wifid(NEAR, "48.0 ms", "0.0", Some("0.0 ms"));
    let lossy = said_by_wifid(FAR, "12.0 ms", "3.3", Some("0.0 ms"));
    let dark = said_by_wifid(NEAR, "none", "100.0", Some("0.0 ms"));
    let mut hour = vec![
        entry(0, &quick),
        entry(1, &slow),
        entry(2, &dark),
        entry(3, &format!("{lossy}, during a call")),
        entry(4, "wifid: another line"),
    ];
    hour.extend(quick_elsewhere(5, 26));
    let m = slow_measure(&hour.join("\n"));
    assert_eq!(
        (m.says, m.now.to_string(), m.target, m.behind),
        (
            format!("{SAYS}, 30 of 30 Wi-Fi minutes judged"),
            "3".to_owned(),
            Some(TARGET),
            vec![
                format!(
                    "on {NEAR}, 2 of 3 minutes slow, the worst none answered and 100.0% lost at \
                     11:27"
                ),
                format!(
                    "on {FAR}, 1 of 1 minutes slow, the worst 12.0 ms at p95 and 3.3% lost at \
                     11:28, during a call"
                ),
            ],
        ),
        "an hour's slow minutes weren't counted, or their access points misnamed"
    );
}

fn slow_measure(journal: &str) -> Measure {
    slow(Some(journal), &TimeZone::UTC)
}

#[test]
fn a_slow_minute_wifid_waited_on_the_cpu_in_or_just_before_is_set_aside() {
    let slow = |wait: &str| said_by_wifid(NEAR, "48.0 ms", "0.0", Some(wait));
    let quick = |wait: &str| said_by_wifid(NEAR, "9.0 ms", "0.0", Some(wait));
    let hour = [
        // Slow with wifid starved in it.
        entry(0, &slow("100.1 ms")),
        // Quick though starved, so judged.
        entry(1, &quick("400.0 ms")),
        // Slow with wifid starved the minute before.
        entry(2, &slow("0.0 ms")),
        // Slow, wifid starved neither now nor just before, so slow.
        entry(3, &slow("100.0 ms")),
        // Slow with its wait unread, which can't be shown starved.
        entry(4, &said_by_wifid(NEAR, "48.0 ms", "0.0", None)),
    ]
    .join("\n");
    let m = slow_measure(&hour);
    assert_eq!(
        (m.says, m.now.to_string()),
        (
            format!(
                "{SAYS}, 3 of 5 Wi-Fi minutes judged (2 set aside, wifid waiting on the CPU; 1 \
                 slow judged with wifid's wait unread), too few to hold to a target"
            ),
            "2".to_owned(),
        ),
        "a slow minute wifid was starved in, or just before, was judged, or one judged \
         unguarded went unsaid"
    );
    let apart = [entry(0, &quick("400.0 ms")), entry(2, &slow("0.0 ms"))].join("\n");
    assert_eq!(
        slow_measure(&apart).now.to_string(),
        "1",
        "a wait two minutes back set a slow minute aside"
    );
    let other_card = quick("400.0 ms").replace("wlp0s20f3", "wlp1s0");
    let beside = [entry(0, &other_card), entry(1, &slow("0.0 ms"))].join("\n");
    assert_eq!(
        slow_measure(&beside).now.to_string(),
        "1",
        "another card's wait set a slow minute aside"
    );
    let unread_before = said_by_wifid(NEAR, "9.0 ms", "0.0", None);
    let after = [entry(0, &unread_before), entry(1, &slow("0.0 ms"))].join("\n");
    assert!(
        slow_measure(&after)
            .says
            .contains("(1 slow judged with wifid's wait unread)"),
        "a slow minute whose minute before went unread wasn't said unguarded"
    );
    assert!(
        slow_measure(&entry(0, &slow("0.0 ms")))
            .says
            .contains("(1 slow judged with wifid's wait unread)"),
        "a slow minute with no minute before it in the read wasn't said unguarded"
    );
}

#[test]
fn the_shortest_minute_head_is_longer_than_an_ssid_can_hold_after_a_newline() {
    let shortest = "a on 00:00:00:00:00:00: gateway ";
    assert!(
        super::super::headed(shortest).is_some(),
        "the shortest head wifid could write wasn't read"
    );
    // An SSID is at most 32 bytes, and a forged record needs a newline
    // before the head, so a head of 32 bytes can't ride in one.
    assert_eq!(shortest.len(), 32, "the shortest head's length moved");
    assert!(
        super::super::headed("on 00:00:00:00:00:00: gateway ").is_none(),
        "a head with no card was read"
    );
}

#[test]
fn a_minute_slowed_by_what_the_card_moved_is_set_aside() {
    let own = format!(
        "{}, slowed by what it moves",
        said_by_wifid(NEAR, "143.0 ms", "0.0", Some("0.0 ms"))
    );
    let unread = "wlp0s20f3 on 02:00:00:00:00:0a: gateway soon".to_owned();
    let hour = [entry(0, &own), entry(1, &unread)].join("\n");
    let m = slow_measure(&hour);
    assert_eq!(
        (m.says, m.now.to_string(), m.target),
        (
            format!(
                "{SAYS}, 0 of 2 Wi-Fi minutes judged (1 set aside, slowed by what the card \
                 moved; 1 unread), too few to hold to a target"
            ),
            "0".to_owned(),
            None,
        ),
        "a minute slowed by the card's own traffic was judged, one unread not counted, or \
         an hour judging none of its minutes held to its target"
    );
}

#[test]
fn an_hour_judging_under_half_its_minutes_or_half_an_hour_is_held_to_no_target() {
    let slow = said_by_wifid(NEAR, "48.0 ms", "0.0", Some("0.0 ms"));
    let starved = said_by_wifid(NEAR, "48.0 ms", "0.0", Some("400.0 ms"));
    let target = |own: &[(i64, &str)], quick: i64| {
        let mut hour: Vec<String> = own.iter().map(|(n, m)| entry(*n, m)).collect();
        hour.extend(quick_elsewhere(100, quick));
        let m = slow_measure(&hour.join("\n"));
        (m.now.to_string(), m.target)
    };
    let three_slow = [(0, slow.as_str()), (2, &slow), (4, &slow)];
    assert_eq!(
        target(&three_slow, 27),
        ("3".to_owned(), Some(TARGET)),
        "an hour judging half an hour was held to no target"
    );
    assert_eq!(
        target(&three_slow, 26),
        ("3".to_owned(), None),
        "an hour judging under half an hour, every own minute slow, was held to its target"
    );
    let starved_hour: Vec<(i64, &str)> = (0..31).map(|n| (n, starved.as_str())).collect();
    assert_eq!(
        target(&starved_hour, 30),
        ("0".to_owned(), None),
        "an hour judging under half its Wi-Fi minutes was held to its target"
    );
}

#[test]
fn a_line_not_opening_as_wifid_writes_a_minute_is_no_wifi_minute() {
    let real = said_by_wifid(NEAR, "48.0 ms", "0.0", Some("0.0 ms"));
    let forged = [
        format!("sign-in page at http://portal.example/?a {real}"),
        real.replace(NEAR, "02:00:00:00:00"),
        real.replace(NEAR, "02:00:00:00:00:0g"),
        real.replace("wlp0s20f3", "wlp0s20f3wlp0s20f3"),
    ];
    for line in &forged {
        assert_eq!(
            read(line),
            None,
            "a forged line was read as a minute: {line}"
        );
        assert_eq!(
            slow_measure(&entry(0, line)).says,
            format!("{SAYS}: no Wi-Fi minute"),
            "a forged line was counted as a Wi-Fi minute: {line}"
        );
        assert!(
            super::super::video(Some(&entry(0, line)), &TimeZone::UTC)
                .says
                .ends_with(": no Wi-Fi minute"),
            "the video measure counted a forged line as a Wi-Fi minute: {line}"
        );
    }
    assert!(read(&real).is_some(), "wifid's own line wasn't read");
}

#[test]
fn an_hour_with_no_wifi_minute_is_unjudged_and_says_why() {
    let why = |journal: Option<&str>| {
        let m = slow(journal, &TimeZone::UTC);
        (m.target, m.says)
    };
    assert_eq!(
        why(None),
        (None, format!("{SAYS}: wifid's journal unread")),
        "an unread journal"
    );
    assert_eq!(
        why(Some("")),
        (
            None,
            format!("{SAYS}: no wifid line, as when wired or asleep, or the journal unread here")
        ),
        "no line"
    );
    assert_eq!(
        why(Some(&entry(0, "wifid: started"))),
        (None, format!("{SAYS}: no Wi-Fi minute")),
        "no Wi-Fi minute"
    );
}
