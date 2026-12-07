//! What the sorter makes of the nodes' answers and of its host name, case
//! by case.

use super::*;

/// This machine's name, as the tests give it.
const HERE: &str = "cistern";

/// A node's answer as `mycelium machines` writes it, a document a line:
/// its machines, this one quiet and the laptop beside it measured at
/// `measured_at` with its probes saying `reached`, then its builders.
fn answer(measured_at: &str, reached: &str) -> String {
    let here = format!(r#"{{"name":"{HERE}","measured_at":"{measured_at}","reached":{{}}}}"#);
    let machine =
        format!(r#"{{"name":"skiff","measured_at":"{measured_at}","reached":{reached}}}"#);
    let builders = r#"{"Ok":{"Builders":[]}}"#;
    format!("{{\"Ok\":{{\"Machines\":[{here},{machine}]}}}}\n{builders}\n")
}

/// One machine's record, `name`'s, measured at `measured_at` and saying
/// whether a `call` is on.
fn record(name: &str, measured_at: &str, call: bool) -> String {
    format!(r#"{{"name":"{name}","measured_at":"{measured_at}","reached":{{"call":{call}}}}}"#)
}

/// A node's answer listing `records`.
fn listed(records: &[String]) -> String {
    format!("{{\"Ok\":{{\"Machines\":[{}]}}}}", records.join(","))
}

/// A node's answer listing one machine, `name`, saying at 14:16 that a
/// call is on.
fn on_a_call(name: &str) -> String {
    listed(&[record(name, "2026-11-17T14:16:00Z", true)])
}

/// Whether `answer` says a call is on elsewhere.
fn a_call_in(answer: &str, now: i64, here: &str) -> bool {
    answered(answer, now, here).call
}

/// 2026-11-17T14:16:00Z, in seconds since the epoch.
const AT_0916: i64 = 1_794_924_960;

#[test]
fn this_machine_goes_by_its_host_name_up_to_the_first_dot() {
    for (hostname, named) in [
        (&b"cistern\n"[..], "cistern"),
        (&b"cistern"[..], "cistern"),
        (&b"cistern.lan\n"[..], "cistern"),
        (&b"cistern.lan.example\n"[..], "cistern"),
        (&b"cist\xffern.lan\n"[..], "cist\u{fffd}ern"),
        (&b".lan\n"[..], ""),
        (&b"...\n"[..], ""),
        (&b""[..], ""),
    ] {
        assert_eq!(
            own_name(hostname),
            named,
            "the host name {} wasn't known by its node's name",
            hostname.escape_ascii()
        );
    }
    // Its own record, written by its node's name, is no call elsewhere
    // on a dotted host, read as the sorter reads it at its start.
    let (here, unnamed) = named_here(Ok(b"cistern.lan\n".to_vec()));
    assert_eq!(unnamed, None, "a dotted host was said to have no name");
    assert!(
        !a_call_in(&on_a_call(HERE), AT_0916 + 30, &here),
        "a dotted host's own record was heard as a call elsewhere"
    );
}

#[test]
fn a_host_name_that_gives_no_name_is_said_with_its_cause() {
    let (here, said) = named_here(Err(io::Error::other("Permission denied")));
    let said = said.unwrap_or_default();
    assert_eq!(here, "", "a host name that can't be read was taken for one");
    assert!(
        said.contains("can't be read") && said.contains("Permission denied"),
        "an unreadable host name wasn't said with the read's error: {said:?}"
    );
    let (here, said) = named_here(Ok(b".lan\n".to_vec()));
    let said = said.unwrap_or_default();
    assert_eq!(
        here, "",
        "a host name opening with a dot was taken for a name"
    );
    assert!(
        said.contains(r#"".lan""#) && !said.contains("can't be read"),
        "a host name that read but cut to nothing wasn't said as read: {said:?}"
    );
    let mended = format!("{A_RESTART}, mends it");
    assert!(
        said.ends_with(&mended),
        "the line for a host name cut to nothing doesn't say what mends it: {said:?}"
    );
    for empty in [&b""[..], &b"\n"[..], &b"  \n"[..]] {
        let (here, said) = named_here(Ok(empty.to_vec()));
        let said = said.unwrap_or_default();
        assert_eq!(here, "", "an empty host name was taken for a name");
        assert!(
            said.contains("is empty") && !said.contains("dot") && said.ends_with(&mended),
            "the empty host name {} wasn't said as empty, with its mend: {said:?}",
            empty.escape_ascii()
        );
    }
}

/// `realm`'s node listing machines, and this one `twice` among them.
fn listing(realm: &str, twice: bool) -> (String, Answered) {
    let answered = Answered {
        here_twice: twice,
        listed: true,
        ..Answered::default()
    };
    (realm.to_owned(), answered)
}

/// One round for a [`Twice`]: the answers heard, each by its realm, and
/// the realms served a socket.
type Round = (Vec<(String, Answered)>, Vec<String>);

/// What a [`Twice`] says over `rounds`.
fn said_over(rounds: &[Round]) -> Vec<Vec<String>> {
    let mut twice = Twice::default();
    rounds
        .iter()
        .map(|(answers, served)| twice.said(answers, served, HERE))
        .collect()
}

/// The line said as `realm`'s node comes to list this machine twice.
fn begun(realm: &str) -> String {
    format!(
        "the \"{realm}\" realm's node lists more than one machine as \"cistern\", \
         {BRAKED_PAST_ITS_OWN}, until it lists one"
    )
}

/// How a line letting the last realm go ends.
const PASSED: &str = ", so this machine's own call record is passed over again";

#[test]
fn this_machine_listed_twice_is_said_as_each_realm_begins_and_ends() {
    let refused = answered(r#"{"Err":"no such realm"}"#, AT_0916, HERE);
    let all = ["home", "personal", "work"].map(str::to_owned).to_vec();
    let rounds = [
        (vec![listing("work", false)], all.clone()),
        (vec![listing("work", true)], all.clone()),
        (vec![listing("work", true)], all.clone()),
        // Its node missed an ask, then another while a second answered.
        (vec![], all.clone()),
        (vec![listing("personal", false)], all.clone()),
        (
            vec![
                listing("home", true),
                listing("personal", true),
                listing("work", true),
            ],
            all.clone(),
        ),
        (
            vec![
                listing("home", false),
                listing("personal", true),
                listing("work", true),
            ],
            all.clone(),
        ),
        (
            vec![listing("personal", false), listing("work", true)],
            all.clone(),
        ),
        // A refusal lists no machines, so it is a missed ask too.
        (vec![("work".to_owned(), refused)], all.clone()),
        (vec![listing("work", false)], all),
    ];
    let ended = |realm: &str, still: &str| {
        format!("the \"{realm}\" realm's node lists one machine as \"cistern\" again{still}")
    };
    assert_eq!(
        said_over(&rounds),
        [
            vec![],
            vec![begun("work")],
            vec![],
            vec![],
            vec![],
            vec![begun("home"), begun("personal")],
            vec![ended(
                "home",
                ", while the nodes of the \"personal\", \"work\" realms still list it \
                 more than once"
            )],
            vec![ended(
                "personal",
                ", while the \"work\" realm's node still lists it more than once"
            )],
            vec![],
            vec![ended("work", PASSED)],
        ],
        "each realm listing this machine twice wasn't said once as it began and once as \
         it ended, with what still lists it twice"
    );
}

#[test]
fn a_realm_listing_this_machine_twice_is_let_go_when_its_node_is_silent_or_gone() {
    let all = ["personal", "work"].map(str::to_owned).to_vec();
    let rounds = [
        (vec![listing("work", true)], all.clone()),
        (vec![], all.clone()),
        (vec![], all.clone()),
        (vec![], all.clone()),
        (vec![], all.clone()),
        (vec![], all.clone()),
        (vec![listing("work", true)], all),
        // Its socket gone, it is let go at once.
        (
            vec![listing("personal", false)],
            vec!["personal".to_owned()],
        ),
    ];
    assert_eq!(
        said_over(&rounds),
        [
            vec![begun("work")],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![format!(
                "the \"work\" realm's node has listed no machines in 5 rounds running, so it \
                 is no longer said to list \"cistern\" twice{PASSED}"
            )],
            vec![begun("work")],
            vec![format!(
                "the \"work\" realm's socket is gone, so its node is no longer said to list \
                 \"cistern\" twice{PASSED}"
            )],
        ],
        "a realm listing this machine twice wasn't let go once its node was silent past \
         its brake, or at once when its socket went"
    );
    assert_eq!(
        EVERY * UNHEARD_AT_MOST,
        HELD,
        "a silent node is let go before a brake its records set could be"
    );
}

#[test]
fn a_realm_is_said_as_its_name_is_written() {
    let forged = "work\n<0>jobs-sorter: forged";
    let said = said_over(&[(vec![listing(forged, true)], vec![forged.to_owned()])]);
    let said = said.concat();
    assert!(
        said.len() == 1 && said.iter().all(|line| !line.contains('\n')),
        "a realm's name opened a journal line of its own: {said:?}"
    );
}

#[test]
fn a_peer_written_as_this_machine_beside_its_own_record_is_heard() {
    let now = AT_0916 + 30;
    let at = |call| record(HERE, "2026-11-17T14:16:00Z", call);
    let stale = record(HERE, "2026-11-17T14:00:00Z", false);
    let stale_call = record(HERE, "2026-11-17T14:00:00Z", true);
    for (records, why) in [
        ([at(true), at(true)], "its own call beside a peer's"),
        ([at(false), at(true)], "its own no beside a peer's call"),
        ([at(true), at(false)], "a call beside a no"),
        ([stale, at(true)], "a call beside a stale record"),
    ] {
        assert_eq!(
            answered(&listed(&records), now, HERE),
            Answered {
                call: true,
                here_twice: true,
                listed: true,
            },
            "{why}, both written as this machine, wasn't heard, or told as it twice"
        );
    }
    for records in [
        vec![stale_call.clone(), at(false)],
        vec![at(false), at(false)],
        vec![stale_call.clone(), stale_call],
        vec![at(false), at(false), at(false)],
    ] {
        assert_eq!(
            answered(&listed(&records), now, HERE),
            Answered {
                call: false,
                here_twice: true,
                listed: true,
            },
            "{} records written as this machine, none a fresh call, were heard as one, \
             or not told as it twice: {records:?}",
            records.len()
        );
    }
    // Each realm's node lists it once, so two answers hold no peer.
    let twice = format!("{}\n{}", on_a_call(HERE), on_a_call(HERE));
    assert_eq!(
        answered(&twice, now, HERE),
        Answered {
            listed: true,
            ..Answered::default()
        },
        "this machine, listed once by each of two nodes, was heard as a peer"
    );
}

#[test]
fn its_own_record_beside_a_named_peer_is_passed_over_and_the_peer_is_heard() {
    let now = AT_0916 + 30;
    let own = record(HERE, "2026-11-17T14:16:00Z", true);
    let skiff = |call| record("skiff", "2026-11-17T14:16:00Z", call);
    assert_eq!(
        answered(&listed(&[own.clone(), skiff(false)]), now, HERE),
        Answered {
            listed: true,
            ..Answered::default()
        },
        "its own call beside a peer's no was heard as a call elsewhere, or as it twice"
    );
    assert_eq!(
        answered(&listed(&[own, skiff(true)]), now, HERE),
        Answered {
            call: true,
            here_twice: false,
            listed: true,
        },
        "a peer's call beside this machine's own wasn't heard, or was told as it twice"
    );
}

#[test]
fn a_call_under_no_name_is_heard_when_this_machine_has_none() {
    assert!(
        a_call_in(&on_a_call(""), AT_0916 + 30, ""),
        "a call under no name was taken for this machine's, whose name can't be read"
    );
}

#[test]
fn only_a_literal_yes_in_a_fresh_record_is_a_call() {
    let now = AT_0916 + 30;
    assert!(
        a_call_in(
            &answer("2026-11-17T14:16:00Z", r#"{"call":true}"#),
            now,
            HERE
        ),
        "a fresh record saying a call is on wasn't heard as one"
    );
    assert!(
        !a_call_in(&on_a_call(HERE), now, HERE),
        "this machine's own call, which the sound server already says, was heard as one elsewhere"
    );
    for (said, why) in [
        (answer("2026-11-17T14:16:00Z", r#"{"call":false}"#), "a no"),
        (
            answer("2026-11-17T14:16:00Z", r#"{"call":"true"}"#),
            "a string",
        ),
        (answer("2026-11-17T14:16:00Z", r#"{"call":1}"#), "a number"),
        (
            answer("2026-11-17T14:16:00Z", r#"{"home":true}"#),
            "no call probe",
        ),
        (answer("2026-11-17T14:16:00Z", "{}"), "no probes"),
        (
            answer("2026-11-17T14:12:00Z", r#"{"call":true}"#),
            "a record four minutes old",
        ),
        (
            answer("2026-11-17T14:18:00Z", r#"{"call":true}"#),
            "a record from the future",
        ),
        (
            answer("not a time", r#"{"call":true}"#),
            "a record with no time",
        ),
        (r#"{"Err":"no such realm"}"#.to_owned(), "a refusal"),
        ("not json".to_owned(), "an answer that isn't JSON"),
    ] {
        assert!(
            !a_call_in(&said, now, HERE),
            "{why} was heard as a call: {said}"
        );
    }
    // Read at its own time, a record from past 9999 would be fresh to a
    // reader with no bound on the year, in any build; calls' reader
    // takes no such year, so it is no call.
    let past_9999 = 253_402_300_800;
    assert!(
        !a_call_in(
            &answer("10000-01-01T00:00:00Z", r#"{"call":true}"#),
            past_9999 + 30,
            HERE
        ),
        "a record from the year 10000, read then, was heard as a call"
    );
}

#[test]
fn a_call_heard_elsewhere_holds_this_mornings_two_calls_and_lets_go_after_each() {
    // On 17 November a meeting moved from this machine to the laptop
    // beside it at 09:16 and ran to 10:05, and another ran there from
    // 10:22 to 11:12, while this machine's own microphone was off from
    // 09:16:54: each minute, the node's answer as it would have read,
    // the laptop's record measured that minute and read 30 s on, one
    // round of asking a minute missing its yes, as a probe past its
    // time would.
    let start = Instant::now();
    let minute = |of_day: u64| start + Duration::from_secs((of_day - 9 * 60) * 60);
    let on_call = |of_day: u64| (556..605).contains(&of_day) || (622..672).contains(&of_day);
    let mut heard = Heard::default();
    for of_day in 9 * 60..11 * 60 + 40 {
        let missed = of_day == 580 || of_day == 640;
        let (hour, of_hour) = (of_day / 60 + 5, of_day % 60);
        let measured = format!("2026-11-17T{hour:02}:{of_hour:02}:00Z");
        let said = if on_call(of_day) && !missed {
            r#"{"call":true}"#
        } else {
            r#"{"call":false}"#
        };
        let read_at = AT_0916 + (i64::try_from(of_day).unwrap_or(0) - 556) * 60 + 30;
        let yes = a_call_in(&answer(&measured, said), read_at, HERE);
        heard.hear(yes, minute(of_day));
        let braked = heard.on(minute(of_day));
        if on_call(of_day) {
            assert!(
                braked,
                "the laptop's call wasn't braked for at {}:{:02}",
                of_day / 60,
                of_day % 60
            );
        }
        let after = |end: u64| (end + 2..622).contains(&of_day) || of_day >= end + 2 && end == 672;
        if after(605) || after(672) || of_day < 556 {
            assert!(
                !braked,
                "builds stayed braked at {}:{:02}, with no call on",
                of_day / 60,
                of_day % 60
            );
        }
    }
}
