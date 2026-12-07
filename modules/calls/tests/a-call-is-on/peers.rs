//! a-call-is-on hearing what other machines' records say, as one stand-in
//! node tells them: which is a call, which is none, and how a machine whose
//! call goes unseen is named. How a node itself fails to answer is beside
//! the set-up, in a-call-is-on.rs.

use std::fs;

use super::{World, node, peer};

#[test]
fn a_call_on_another_machine_is_a_call_without_waiting_on_pipewire() {
    let world = World::new();
    world.account("1000", "[]");
    node(&world, "1000", "work", &peer(10, true, r#"{"call":true}"#));
    let (code, _) = world.asked();
    assert_eq!(code, 0, "a call on a peer wasn't a call");
    assert!(
        !world.runtimes.join("1000").join("asked").exists(),
        "it asked PipeWire though a peer had a call"
    );
}

#[test]
fn a_peer_saying_no_call_and_a_call_gone_stale_are_no_call() {
    for (record, why) in [
        (peer(10, true, r#"{"call":false}"#), "a fresh no"),
        (
            peer(240, true, r#"{"call":true}"#),
            "a yes four minutes old",
        ),
        (peer(240, true, "{}"), "a stale record with no reading"),
    ] {
        let world = World::new();
        world.account("1000", "[]");
        node(&world, "1000", "personal", &record);
        let told = world.told(&[world.runtimes.to_str().expect("a folder as text")]);
        assert_eq!(
            told.status.code(),
            Some(1),
            "{why} wasn't no call: {told:?}"
        );
        assert!(told.stderr.is_empty(), "{why} said something: {told:?}");
    }
}

#[test]
fn this_machines_own_record_is_no_peers_call() {
    // mycelium names a machine by its hostname up to the first dot, read
    // as lossily as a-call-is-on reads it. Only a cargo test on a dotted
    // host makes this the dotted case end to end, which a build sandbox's
    // never is: the unit cases hold the cut.
    let here = fs::read("/proc/sys/kernel/hostname").expect("a hostname");
    let here = String::from_utf8_lossy(&here);
    let short = here.trim().split('.').next().unwrap_or_default();
    let world = World::new();
    world.account("1000", "[]");
    let written = serde_json::to_string(short).expect("a name as JSON");
    let own = peer(10, true, r#"{"call":true}"#).replace("\"skiff\"", &written);
    node(&world, "1000", "work", &own);
    let told = world.told(&[world.runtimes()]);
    assert_eq!(
        told.status.code(),
        Some(1),
        "this machine's own record was heard as a peer's call: {told:?}"
    );
    assert!(
        told.stderr.is_empty(),
        "this machine's own record alone was cautioned on: {told:?}"
    );
    // Listed twice, neither is its own, and the cause is said first.
    let world = World::new();
    world.account("1000", "[]");
    node(&world, "1000", "work", &format!("{own},{own}"));
    let told = world.told(&[world.runtimes()]);
    let lines: Vec<String> = String::from_utf8_lossy(&told.stderr)
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(
        (told.status.code(), lines),
        (
            Some(0),
            vec![
                "a node lists more than one record written as this machine, so none can be \
                 told for its own and each counts under no host name; mycelium --realm REALM \
                 machines, for each realm here, lists them"
                    .to_owned(),
                "a record under no host name says a call is on, so it counts as one; mycelium \
                 --realm REALM machines, for each realm here, lists it"
                    .to_owned(),
            ]
        ),
        "this machine listed twice wasn't said before the call under no name it makes"
    );
}

#[test]
fn a_peer_whose_probe_said_nothing_is_named_and_no_wait() {
    let world = World::new();
    world.account("1000", "[]");
    node(&world, "1000", "work", &peer(10, true, "{}"));
    let told = world.told(&[world.runtimes.to_str().expect("a folder as text")]);
    assert_eq!(
        told.status.code(),
        Some(1),
        "no reading was a wait: {told:?}"
    );
    let said = "machines whose call probe said nothing lately, so a call on them goes unseen: \
                skiff";
    assert!(
        String::from_utf8_lossy(&told.stderr)
            .lines()
            .any(|line| line == said),
        "it didn't name the peer in the words it names many in: {told:?}"
    );
}

#[test]
fn a_peer_declaring_no_call_probe_is_named_unseen_and_no_wait() {
    let world = World::new();
    world.account("1000", "[]");
    node(&world, "1000", "work", &peer(10, false, r#"{"home":true}"#));
    let told = world.told(&[world.runtimes.to_str().expect("a folder as text")]);
    assert_eq!(
        told.status.code(),
        Some(1),
        "an unseen peer was a wait: {told:?}"
    );
    let said = "machines declaring no call probe, so a call on them goes unseen: skiff";
    assert!(
        String::from_utf8_lossy(&told.stderr)
            .lines()
            .any(|line| line == said),
        "it didn't name the unseen peer in the words it names many in: {told:?}"
    );
}

#[test]
fn a_peer_dated_ahead_is_named_and_no_wait() {
    let world = World::new();
    world.account("1000", "[]");
    node(
        &world,
        "1000",
        "work",
        &peer(-600, true, r#"{"call":true}"#),
    );
    let told = world.told(&[world.runtimes()]);
    assert_eq!(
        told.status.code(),
        Some(1),
        "an undated yes was a wait: {told:?}"
    );
    let said = "machines whose record is dated ahead of this clock or not at all, so a call on \
                them goes unseen: skiff";
    assert!(
        String::from_utf8_lossy(&told.stderr)
            .lines()
            .any(|line| line == said),
        "it didn't name the undated peer in the words it names many in: {told:?}"
    );
}

#[test]
fn a_yes_is_a_call_whatever_the_record_declares() {
    let world = World::new();
    world.account("1000", "[]");
    node(&world, "1000", "work", &peer(10, false, r#"{"call":true}"#));
    let told = world.told(&[world.runtimes.to_str().expect("a folder as text")]);
    assert_eq!(
        told.status.code(),
        Some(0),
        "a yes from a record declaring no probe wasn't a call: {told:?}"
    );
}

#[test]
fn machines_past_the_most_are_said_to_go_unnamed() {
    let world = World::new();
    world.account("1000", "[]");
    let skiff = peer(10, false, "{}");
    let fleet: Vec<String> = (0..70)
        .map(|n| skiff.replace("\"skiff\"", &format!("\"m{n:02}\"")))
        .collect();
    node(&world, "1000", "work", &fleet.join(","));
    let told = world.told(&[world.runtimes()]);
    assert_eq!(told.status.code(), Some(1), "no call was one: {told:?}");
    let stderr = String::from_utf8_lossy(&told.stderr);
    assert!(
        stderr.contains("so 6 machines past them go unnamed"),
        "the records past the most weren't said to go unnamed: {told:?}"
    );
    // The 64 kept are each named in it, once and in order, none past them.
    let all: Vec<String> = (0..64).map(|n| format!("m{n:02}")).collect();
    let unseen: Vec<&str> = stderr
        .lines()
        .filter(|line| line.contains("no call probe"))
        .collect();
    assert_eq!(
        unseen,
        [format!(
            "machines declaring no call probe, so a call on them goes unseen: {}",
            all.join(", ")
        )],
        "the 64 machines kept weren't all named in one line: {told:?}"
    );
}

#[test]
fn machines_alike_are_named_together_in_a_line_a_kind() {
    let world = World::new();
    world.account("1000", "[]");
    // Two of each kind, where one machine's line and many machines' part;
    // the undated two are what a clock here a minute behind makes of every
    // peer.
    let fleet: Vec<String> = [
        ("dinghy", peer(10, false, "{}")),
        ("skiff", peer(10, false, "{}")),
        ("ketch", peer(10, true, "{}")),
        ("yawl", peer(10, true, "{}")),
        ("sloop", peer(-600, true, "{}")),
        ("punt", peer(-600, true, "{}")),
    ]
    .iter()
    .map(|(name, record)| record.replace("\"skiff\"", &format!("\"{name}\"")))
    .collect();
    node(&world, "1000", "work", &fleet.join(","));
    let told = world.told(&[world.runtimes()]);
    assert_eq!(told.status.code(), Some(1), "no call was one: {told:?}");
    let stderr = String::from_utf8_lossy(&told.stderr);
    let unseen: Vec<&str> = stderr
        .lines()
        .filter(|line| line.contains("goes unseen"))
        .collect();
    assert_eq!(
        unseen,
        [
            "machines declaring no call probe, so a call on them goes unseen: dinghy, skiff",
            "machines whose call probe said nothing lately, so a call on them goes unseen: \
             ketch, yawl",
            "machines whose record is dated ahead of this clock or not at all, so a call on \
             them goes unseen: punt, sloop",
        ],
        "the machines whose calls go unseen weren't named in one line a kind, in the words \
         one is named in: {told:?}"
    );
}

#[test]
fn a_call_and_records_under_no_name_are_said_in_their_place() {
    // What a-call-is-on answers of a fleet of names and records, and its
    // stderr's lines.
    let told = |fleet: &[(&str, String)]| {
        let world = World::new();
        world.account("1000", "[]");
        let records: Vec<String> = fleet
            .iter()
            .map(|(name, record)| record.replace("\"skiff\"", &format!("\"{name}\"")))
            .collect();
        node(&world, "1000", "work", &records.join(","));
        let told = world.told(&[world.runtimes()]);
        let lines: Vec<String> = String::from_utf8_lossy(&told.stderr)
            .lines()
            .map(str::to_owned)
            .collect();
        (told.status.code(), lines)
    };
    let a_call = || peer(10, true, r#"{"call":true}"#);
    let unseen = || peer(10, false, "{}");
    let nameless_call = "a record under no host name says a call is on, so it counts as one; \
                         mycelium --realm REALM machines, for each realm here, lists it";
    let one = told(&[
        ("-skiff", a_call()),
        ("dinghy", a_call()),
        ("_ketch", unseen()),
        ("punt", unseen()),
    ]);
    assert_eq!(
        one,
        (
            Some(0),
            vec![
                nameless_call.to_owned(),
                "machines declaring no call probe, so a call on them goes unseen: punt".to_owned(),
                "1 record under no host name says nothing of a call, so a call on its \
                 machine may go unseen"
                    .to_owned(),
            ]
        ),
        "a call or one record under no name, beside named machines, went unsaid or out of \
         its place"
    );
    let two = told(&[
        ("-skiff", a_call()),
        ("_ketch", unseen()),
        ("...", peer(-600, true, "{}")),
    ]);
    assert_eq!(
        two,
        (
            Some(0),
            vec![
                nameless_call.to_owned(),
                "2 records under no host name say nothing of a call, so a call on their \
                 machines may go unseen"
                    .to_owned(),
            ]
        ),
        "what holds the switch, or what may go unseen, under no name went unsaid"
    );
}

#[test]
fn under_json_stderr_holds_no_caution_in_words() {
    let world = World::new();
    world.account("1000", "[]");
    node(&world, "1000", "work", &peer(10, false, "{}"));
    let told = world.told(&["--json", world.runtimes()]);
    assert_eq!(
        told.status.code(),
        Some(1),
        "an unseen peer was a wait: {told:?}"
    );
    let stderr = String::from_utf8_lossy(&told.stderr);
    assert!(
        stderr
            .lines()
            .all(|line| serde_json::from_str::<serde_json::Value>(line).is_ok()),
        "stderr held words under --json: {told:?}"
    );
    let told = world.told(&[world.runtimes()]);
    assert!(
        String::from_utf8_lossy(&told.stderr).contains("declaring no call probe"),
        "without --json, the unseen peer wasn't named: {told:?}"
    );
}
