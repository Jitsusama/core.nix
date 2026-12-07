//! What the sorter makes of the nodes' answers and of its host name, case
//! by case.

use super::*;
use std::cell::Cell;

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
    // Written out, so the command can't drift from the unit's name
    // (modules/slices/nixos.nix) with the constant it is said from.
    let restart = "systemctl --user restart jobs-sorter";
    let (here, said) = named_here(Err(io::Error::other("Permission denied")));
    let said = said.unwrap_or_default();
    assert_eq!(here, "", "a host name that can't be read was taken for one");
    assert!(
        said.contains("can't be read") && said.contains("Permission denied"),
        "an unreadable host name wasn't said with the read's error: {said:?}"
    );
    assert!(
        said.ends_with(&format!(
            "once it reads, restarting the sorter with {restart} mends it"
        )),
        "an unreadable host name wasn't said with the restart that mends it: {said:?}"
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
    let mended = format!("then restarting the sorter with {restart}, mends it");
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

/// `realm`'s node listing this machine, `twice` or once.
fn listing(realm: &str, twice: bool) -> (String, Answered) {
    let answered = Answered {
        here_twice: twice,
        here_listed: true,
        ..Answered::default()
    };
    (realm.to_owned(), answered)
}

/// One round for a [`Twice`]: the answers heard, each by its realm.
type Round = Vec<(String, Answered)>;

/// What a [`Twice`] says over `rounds`.
fn said_over(rounds: &[Round]) -> Vec<Vec<String>> {
    let mut twice = Twice::default();
    rounds
        .iter()
        .map(|answers| twice.said(answers, HERE))
        .collect()
}

/// The line said as `realm`'s node lists this machine once again, `still`
/// after it.
fn ended(realm: &str, still: &str) -> String {
    format!("the {realm:?} realm's node lists one machine as \"cistern\" again{still}")
}

/// The line said as `realm`'s node is let go unheard, `still` after it.
fn silent(realm: &str, still: &str) -> String {
    format!(
        "the sorter hasn't heard the {realm:?} realm's node list \"cistern\" in 5 rounds \
         running, 150 s at the least, so it is no longer said to list it twice{still}; \
         mycelium --realm REALM machines, with REALM the realm let go, says what it answers"
    )
}

/// The line said as `realm`'s node comes to list this machine twice.
fn begun(realm: &str) -> String {
    format!(
        "the {realm:?} realm's node lists more than one machine as \"cistern\", \
         {BRAKED_PAST_ITS_OWN}, until it lists one"
    )
}

/// How a line letting the last realm go ends, once its node listed this
/// machine once.
const PASSED: &str = ", so this machine's own call record is passed over again";

/// How a line letting the last realm go ends, its node unheard.
const UNSEEN: &str = ", and no record it listed as this machine is held as a call now";

/// How a line letting a realm go ends while `realm` is held.
fn held(realm: &str) -> String {
    format!(", while the {realm:?} realm's node last listed it more than once")
}

#[test]
fn this_machine_listed_twice_is_said_as_each_realm_begins_and_ends() {
    let refused = answered(r#"{"Err":"no such realm"}"#, AT_0916, HERE);
    let none_here = answered(&on_a_call("skiff"), AT_0916, HERE);
    let empty = answered(&listed(&[]), AT_0916, HERE);
    let rounds = [
        vec![listing("work", false)],
        vec![listing("work", true)],
        vec![listing("work", true)],
        // Its node missed an ask, then another while a second answered.
        vec![],
        vec![listing("personal", false)],
        vec![
            listing("home", true),
            listing("personal", true),
            listing("work", true),
        ],
        vec![
            listing("home", false),
            listing("personal", true),
            listing("work", true),
        ],
        vec![listing("personal", false), listing("work", true)],
        // A refusal, an empty list and one without this machine are missed
        // asks too.
        vec![("work".to_owned(), refused)],
        vec![("work".to_owned(), empty)],
        vec![("work".to_owned(), none_here)],
        vec![listing("work", false)],
    ];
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
                ", while the nodes of the \"personal\", \"work\" realms last listed it \
                 more than once"
            )],
            vec![ended(
                "personal",
                ", while the \"work\" realm's node last listed it more than once"
            )],
            vec![],
            vec![],
            vec![],
            vec![ended("work", PASSED)],
        ],
        "each realm listing this machine twice wasn't said once as it began and once as \
         it ended, with what still lists it twice"
    );
}

#[test]
fn a_realm_listing_this_machine_twice_is_let_go_unheard_five_rounds_running() {
    // Four missed, then heard, then four more, is never five running. A
    // round is missed with no answer, as when its socket is gone or its
    // folder can't be read, or with one that doesn't list this machine.
    let refused = answered(r#"{"Err":"no such realm"}"#, AT_0916, HERE);
    let empty = answered(&listed(&[]), AT_0916, HERE);
    let none_here = answered(&on_a_call("skiff"), AT_0916, HERE);
    let from = |answer: &Answered| vec![("work".to_owned(), answer.clone())];
    let missed = || vec![vec![], from(&refused), from(&empty), from(&none_here)];
    let rounds = [
        vec![vec![listing("work", true)]],
        missed(),
        vec![vec![listing("work", true)]],
        missed(),
        vec![vec![listing("work", true)]],
        missed(),
        vec![from(&none_here)],
    ]
    .concat();
    let mut said = vec![vec![begun("work")]];
    said.resize(15, Vec::new());
    said.push(vec![silent("work", UNSEEN)]);
    assert_eq!(
        said_over(&rounds),
        said,
        "a realm listing this machine twice wasn't let go on the fifth round running unheard, \
         and only then"
    );
}

#[test]
fn a_realm_is_let_go_unheard_once_a_call_from_its_record_of_this_machine_has_lapsed() {
    let mut twice = Twice::default();
    twice.said(&[listing("work", true)], HERE);
    let rounds = (1..=20_u32)
        .find(|_| !twice.said(&[], HERE).is_empty())
        .expect("a realm held to list this machine twice wasn't let go in 20 rounds unheard");
    let at = Instant::now();
    let mut heard = Heard::default();
    heard.hear(true, at);
    assert!(
        !heard.on(at + EVERY * rounds),
        "a realm was let go unheard after {rounds} rounds, while a call a record it listed \
         as this machine said was still held"
    );
}

#[test]
fn a_mend_beside_a_realm_let_go_unheard_each_end_as_its_own_was_seen() {
    let rounds = [
        vec![listing("home", true), listing("yard", true)],
        vec![listing("yard", true)],
        vec![listing("yard", true)],
        vec![listing("yard", true)],
        vec![listing("yard", true)],
        // Home goes unheard the round yard mends, and nothing is left held.
        vec![listing("yard", false)],
    ];
    let mut said = vec![vec![begun("home"), begun("yard")]];
    said.resize(5, Vec::new());
    said.push(vec![silent("home", UNSEEN), ended("yard", PASSED)]);
    assert_eq!(
        said_over(&rounds),
        said,
        "a mend and a let-go unheard in one round didn't each end as what was read of it"
    );
}

#[test]
fn a_realm_let_go_names_the_realms_held_though_they_are_unheard_too() {
    let rounds = [
        vec![
            listing("home", true),
            listing("work", true),
            listing("yard", true),
        ],
        vec![listing("work", true), listing("yard", true)],
        vec![listing("yard", true)],
        vec![listing("yard", true)],
        vec![listing("yard", true)],
        // Home goes unheard as yard mends, while work is unheard too.
        vec![listing("yard", false)],
        vec![],
    ];
    assert_eq!(
        said_over(&rounds),
        [
            vec![begun("home"), begun("work"), begun("yard")],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![silent("home", &held("work")), ended("yard", &held("work"))],
            vec![silent("work", UNSEEN)],
        ],
        "a realm let go wasn't said naming the realm last listing this machine twice, \
         or the last let go unheard was said as a mend"
    );
}

#[test]
fn realms_changing_in_one_round_are_said_onsets_first_each_naming_the_rest() {
    let all = |twice| {
        vec![
            listing("home", twice),
            listing("personal", twice),
            listing("work", twice),
        ]
    };
    let rounds = [
        all(true),
        // Two end while one begins, and the rest go together.
        vec![
            listing("home", false),
            listing("personal", false),
            listing("work", true),
            listing("yard", true),
        ],
        vec![listing("work", false), listing("yard", false)],
        all(true),
        vec![],
        vec![],
        vec![],
        vec![],
        vec![],
    ];
    let last = ", while the nodes of the \"work\", \"yard\" realms last listed it more than once";
    assert_eq!(
        said_over(&rounds),
        [
            vec![begun("home"), begun("personal"), begun("work")],
            vec![begun("yard"), ended("home", last), ended("personal", last)],
            vec![ended("work", PASSED), ended("yard", PASSED)],
            vec![begun("home"), begun("personal"), begun("work")],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![
                silent("home", UNSEEN),
                silent("personal", UNSEEN),
                silent("work", UNSEEN)
            ],
        ],
        "realms changing in one round weren't said onsets first, each naming what still holds"
    );
}

#[test]
fn a_realm_is_said_as_its_name_is_written() {
    let [home, work, yard] = ["home", "work", "yard"].map(|name| format!("{name}\n<0>forged"));
    let mut rounds = vec![
        vec![
            listing(&home, true),
            listing(&work, true),
            listing(&yard, true),
        ],
        vec![
            listing(&home, true),
            listing(&work, false),
            listing(&yard, true),
        ],
        vec![listing(&work, true)],
    ];
    rounds.resize(8, Vec::new());
    let said = said_over(&rounds);
    let both =
        format!(", while the nodes of the {home:?}, {yard:?} realms last listed it more than once");
    assert_eq!(
        said,
        [
            vec![begun(&home), begun(&work), begun(&yard)],
            vec![ended(&work, &both)],
            vec![begun(&work)],
            vec![],
            vec![],
            vec![],
            vec![silent(&home, &held(&work)), silent(&yard, &held(&work))],
            vec![silent(&work, UNSEEN)],
        ],
        "a realm with a forged name wasn't said as each of its lines says a realm"
    );
    let said = said.concat();
    assert!(
        said.iter()
            .all(|line| !line.contains('\n') && line.contains(r"\n<0>forged")),
        "a realm's name opened a journal line of its own: {said:?}"
    );
}

#[test]
fn realms_are_the_sockets_in_their_folder() {
    let own = crate::tests::own_dir("sorter-realms");
    let missing = realms(&own.0.join("absent"));
    fs::write(own.0.join("work.sock"), "").unwrap();
    fs::write(own.0.join("notes.txt"), "").unwrap();
    // A folder that can't be read gives no realm, so each held one is missed.
    assert!(
        missing.is_empty(),
        "a sockets folder that isn't there gave realms: {missing:?}"
    );
    assert_eq!(
        realms(&own.0),
        [("work".to_owned(), own.0.join("work.sock"))],
        "the realms weren't the sockets in their folder, and only those"
    );
}

#[test]
fn a_realm_is_let_go_once_its_sockets_folder_is_gone_five_rounds() {
    // The folder sits in one of the test's own, so nobody else can make it
    // again once it has gone.
    let own = crate::tests::own_dir("sorter-rounds");
    let sockets = own.0.join("sockets");
    fs::create_dir(&sockets).unwrap();
    fs::write(sockets.join("work.sock"), "").unwrap();
    let call = record(HERE, "2026-11-17T14:16:00Z", true);
    let asked =
        |realm: &str, _: &Path| (realm == "work").then(|| listed(&[call.clone(), call.clone()]));
    let now = AT_0916 + 30;
    let mut twice = Twice::default();
    let mut said = vec![round(&sockets, now, HERE, &mut twice, asked)];
    fs::remove_dir_all(&sockets).unwrap();
    said.extend((0..5).map(|_| round(&sockets, now, HERE, &mut twice, asked)));
    let mut expected = vec![(vec![begun("work")], true)];
    expected.resize(5, (Vec::new(), false));
    expected.push((vec![silent("work", UNSEEN)], false));
    assert_eq!(
        said, expected,
        "a realm whose sockets folder went wasn't let go on the fifth round, or a call \
         was heard from a folder that wasn't there"
    );
}

#[test]
fn a_realm_whose_node_stops_answering_is_let_go_while_a_peer_is_heard() {
    let own = crate::tests::own_dir("sorter-unanswered");
    for realm in ["work", "yard"] {
        fs::write(own.0.join(format!("{realm}.sock")), "").unwrap();
    }
    let at = |name, call| record(name, "2026-11-17T14:16:00Z", call);
    let nth = Cell::new(0_u32);
    // Work's node lists this machine twice on a call, then answers no more
    // while its socket stays. Yard's lists it once beside a peer calling on
    // odd rounds, so a let-go is said beside a call heard, and a round with
    // answers but no call hears none.
    let asked = |realm: &str, socket: &Path| {
        if socket != own.0.join(format!("{realm}.sock")) {
            return None;
        }
        let which = nth.get();
        match realm {
            "work" => (which == 0).then(|| listed(&[at(HERE, true), at(HERE, true)])),
            "yard" => Some(listed(&[at(HERE, false), at("skiff", which % 2 == 1)])),
            _ => None,
        }
    };
    let now = AT_0916 + 30;
    let mut twice = Twice::default();
    let said: Vec<(Vec<String>, bool)> = (0..6)
        .map(|round_of| {
            nth.set(round_of);
            round(&own.0, now, HERE, &mut twice, asked)
        })
        .collect();
    let mut expected = vec![(vec![begun("work")], true)];
    expected.extend((1..5).map(|round_of| (Vec::new(), round_of % 2 == 1)));
    expected.push((vec![silent("work", UNSEEN)], true));
    assert_eq!(
        said, expected,
        "a realm whose node stopped answering wasn't let go on the fifth round, or a \
         round's call wasn't heard from its answers alone"
    );
}

#[test]
fn an_answer_of_two_lists_is_heard_by_both() {
    let now = AT_0916 + 30;
    let call = record(HERE, "2026-11-17T14:16:00Z", true);
    let twice = listed(&[call.clone(), call]);
    let elsewhere = listed(&[record("skiff", "2026-11-17T14:16:00Z", false)]);
    for answer in [
        format!("{twice}\n{elsewhere}"),
        format!("{elsewhere}\n{twice}"),
    ] {
        assert_eq!(
            answered(&answer, now, HERE),
            Answered {
                call: true,
                here_twice: true,
                here_listed: true,
            },
            "a list of this machine twice on a call, beside one without it, wasn't heard \
             whichever came first: {answer}"
        );
    }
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
                here_listed: true,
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
                here_listed: true,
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
            here_listed: true,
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
            here_listed: true,
            ..Answered::default()
        },
        "its own call beside a peer's no was heard as a call elsewhere, or as it twice"
    );
    assert_eq!(
        answered(&listed(&[own, skiff(true)]), now, HERE),
        Answered {
            call: true,
            here_twice: false,
            here_listed: true,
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
