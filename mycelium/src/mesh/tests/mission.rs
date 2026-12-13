//! A presence's `mission`, judged where it is read into its session's
//! record: one in its shape is kept whole, each side of every bound,
//! one in any other shape costs its session the mission alone, and the
//! log is told why once of a session and a way.
//!
//! Each case reads through `session`, the road every record takes,
//! and reads the record as a client does, as it is said. The log's
//! telling is one process's and keeps 1,024 sessions for good, so each
//! case names sessions of its own, some 120 of them all told, and the
//! case of its bound runs in a process of its own: a case that told of
//! a thousand here would leave the rest told nothing.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::mesh::session;
use crate::store::Presence;

/// A mission in its shape, each key as a harness writes it.
fn whole() -> Value {
    json!({
        "purpose": "Carry the oars to the harbour",
        "end": {"when": "the oars are stowed"},
        "by": "starter",
        "at": "2026-12-12T15:56:00.000Z",
        "changes": 0,
    })
}

/// [`whole`] with `key` saying `said`.
fn with(key: &str, said: Value) -> Value {
    let mut mission = whole();
    mission[key] = said;
    mission
}

/// [`whole`] with `changes` as `written`, a number as its text writes
/// it, since one written with a fraction, or too great to hold, is
/// another number once a value is made of it by hand.
fn counting(written: &str) -> Value {
    let said = serde_json::from_str(written).unwrap_or_else(|why| panic!("{written}: {why}"));
    with("changes", said)
}

/// The presence of `id`, a living session of this machine's, which
/// says `mission` where there is one and no such key where there is
/// none.
fn presence(id: &str, mission: Option<&Value>) -> Presence {
    let mut body = json!({
        "session": id,
        "addresses": ["WREN01"],
        "busy": true,
        "doing": {"plan": "PLAN-20261212-HARBOR", "next": "Stow the oars",
                  "at": "2026-12-12T15:57:00Z"},
        "at": "2026-12-12T15:58:00Z",
    });
    if let Some(mission) = mission {
        body["mission"] = mission.clone();
    }
    Presence {
        session: id.to_owned(),
        body: Arc::new(body),
        elsewhere: None,
        lives: true,
        unreachable_since: None,
    }
}

/// The record skiff's node makes of `presence`, as a client reads it.
fn record(presence: &Presence) -> Value {
    let read = session(presence, "skiff").expect("a presence reads as a session");
    serde_json::to_value(read).expect("a record is said")
}

/// How many lines the log was told on this thread so far.
fn told() -> usize {
    crate::lines::said().len()
}

/// Each line the log was told on this thread since it held `before`
/// lines that speaks of a mission.
fn told_since(before: usize) -> Vec<String> {
    let mut said = crate::lines::said().split_off(before);
    said.retain(|line| line.contains("mission"));
    said
}

/// The line the log is told of `id`, whose mission failed as `fault`
/// says.
fn line_of(id: &str, fault: &str) -> String {
    format!(
        "the presence of {id} says a mission that is not kept, so its session is listed with \
         none: {fault}"
    )
}

/// Holds that the session `id` saying `mission` is listed with it,
/// whole as it said it, and that the log is told nothing of it.
fn is_kept(id: &str, mission: &Value) {
    let before = told();
    let read = record(&presence(id, Some(mission)));
    assert_eq!(
        read.get("mission"),
        Some(mission),
        "{mission} is kept whole in its session's record"
    );
    assert_eq!(
        told_since(before),
        [""; 0],
        "and the log is told nothing of {mission}"
    );
}

/// Holds that the session `id` saying `mission` is listed with none,
/// every other word of its record standing as if it said no such key,
/// and that the log is told why in one line that names it and says
/// `fault`.
fn is_refused(id: &str, mission: &Value, fault: &str) {
    let before = told();
    let mut read = record(&presence(id, Some(mission)));
    assert_eq!(read.get("mission"), None, "{mission} is not kept: {fault}");
    // The record's `presence` is its session's own writing, so the key
    // is there still: with it out, the two records are one.
    let said = read["presence"]
        .as_object_mut()
        .and_then(|body| body.remove("mission"));
    assert_eq!(
        said.as_ref(),
        Some(mission),
        "its presence is handed on as it was written"
    );
    assert_eq!(
        read,
        record(&presence(id, None)),
        "the rest of the presence saying {mission} stands as if it said no mission"
    );
    assert_eq!(
        told_since(before),
        [line_of(id, fault)],
        "the log is told once why {mission} is not kept"
    );
}

// A mission is judged where a presence's `doing` is, into its
// session's record, so every reader is given the one shape or none.
#[test]
fn a_mission_is_an_object_of_its_five_keys_and_no_other() {
    let before = told();
    let unsaid = record(&presence("shape-unsaid", None));
    assert_eq!(
        (unsaid.get("mission"), &unsaid["address"]),
        (None, &json!("WREN01")),
        "a presence that says no mission is listed with none"
    );
    assert_eq!(
        told_since(before),
        [""; 0],
        "which is no fault, so the log is told nothing"
    );
    is_kept("shape-whole", &whole());
    let read = record(&presence("shape-whole", Some(&whole())));
    assert_eq!(
        (&read["doing"]["next"], &read["state"], &read["id"]),
        (
            &json!("Stow the oars"),
            &json!("busy"),
            &json!("shape-whole")
        ),
        "beside what it is doing and how it stands"
    );
    // A link carries a far session's presence as it was written, so
    // the node that hears it judges it as it does its own; and one
    // that names the machine reading it says its mission as it says
    // what it is doing.
    for (machine, whose) in [("kestrel", "another machine's"), ("skiff", "no machine's")] {
        let far = Presence {
            elsewhere: Some(machine.to_owned()),
            ..presence("shape-far", Some(&whole()))
        };
        assert_eq!(
            record(&far).get("mission"),
            Some(&whole()),
            "a presence that is {whose} word is judged the same"
        );
    }
    for (at, said) in [
        json!(null),
        json!("Carry the oars to the harbour"),
        json!([whole()]),
        json!(7),
        json!(true),
    ]
    .iter()
    .enumerate()
    {
        is_refused(
            &format!("shape-no-object-{at}"),
            said,
            "mission is not an object",
        );
    }
    for key in ["purpose", "end", "by", "at", "changes"] {
        let mut lacking = whole();
        lacking.as_object_mut().expect("an object").remove(key);
        is_refused(
            &format!("shape-lacks-{key}"),
            &lacking,
            &format!("mission.{key} is missing"),
        );
    }
    let sixth = "mission holds a key that is none of its five";
    is_refused("shape-sixth", &with("owner", json!("WREN01")), sixth);
    let mut other = whole();
    let fields = other.as_object_mut().expect("an object");
    let purpose = fields.remove("purpose").expect("its purpose");
    fields.insert("Purpose".to_owned(), purpose);
    is_refused("shape-other", &other, sixth);
    is_refused("shape-empty", &json!({}), "mission.purpose is missing");
}

/// Holds that a line said under `key`, a purpose or the `when` of an
/// end, is held to its bounds: `of` makes the mission that says it,
/// and each session is named after `key`.
fn a_line_is_held(key: &str, of: &dyn Fn(Value) -> Value) {
    for (at, kept) in [
        "a".repeat(240),
        "é".repeat(120),
        "a".to_owned(),
        " ".to_owned(),
        "Hold the tide, \u{1f6f6} 潮, for the oars".to_owned(),
        // A joiner and a mark that turns a run are no control
        // characters, and a name written with either is a line.
        "wren\u{200d}tern \u{202e}heron".to_owned(),
    ]
    .iter()
    .enumerate()
    {
        is_kept(&format!("{key}-kept-{at}"), &of(json!(kept)));
    }
    for (at, (said, fault)) in [
        (json!(7), "is not a string"),
        (json!(null), "is not a string"),
        (json!(["Carry the oars"]), "is not a string"),
        (json!(""), "is empty"),
        (json!("a".repeat(241)), "is longer than 240 bytes"),
        // Counted in bytes, not characters: 121 of these are 242.
        (json!("é".repeat(121)), "is longer than 240 bytes"),
        (
            json!("Carry the oars\nand the sail"),
            "holds a control character",
        ),
        (json!("Carry the oars\r"), "holds a control character"),
        (json!("\tCarry the oars"), "holds a control character"),
        (json!("Carry\u{0}the oars"), "holds a control character"),
        (json!("Carry\u{1b}[2Jthe oars"), "holds a control character"),
        (json!("Carry\u{7f}the oars"), "holds a control character"),
        (json!("Carry\u{85}the oars"), "holds a control character"),
        (
            json!("Carry the oars\u{2028}and the sail"),
            "holds a line separator",
        ),
        (
            json!("Carry the oars\u{2029}and the sail"),
            "holds a line separator",
        ),
    ]
    .iter()
    .enumerate()
    {
        let id = format!("{key}-refused-{at}");
        is_refused(&id, &of(said.clone()), &format!("mission.{key} {fault}"));
    }
    // What a line holds is its session's to write, so the log is told
    // of it and never given it: its length only as past the bound.
    let before = told();
    let long = format!("OSPREY-{}", "z".repeat(400));
    let turned = "GULL-\u{1b}]0;heron\u{7}";
    for (at, written) in [long.as_str(), turned].iter().enumerate() {
        let _ = record(&presence(
            &format!("{key}-unsaid-{at}"),
            Some(&of(json!(written))),
        ));
    }
    let said = told_since(before);
    assert_eq!(said.len(), 2, "each is told of: {said:?}");
    for word in ["OSPREY", "zzz", "400", "407", "GULL", "heron", "\\u{1b}"] {
        assert!(
            !said.iter().any(|line| line.contains(word)),
            "no line holds {word}, which the line it is told of held: {said:?}"
        );
    }
}

#[test]
fn a_purpose_is_one_line_of_at_most_240_bytes() {
    a_line_is_held("purpose", &|said| with("purpose", said));
}

#[test]
fn an_end_is_one_key_a_line_under_when_or_one_of_three_words_under_standing() {
    a_line_is_held("end.when", &|said| with("end", json!({"when": said})));
    for standing in ["keeper", "owner", "lead"] {
        is_kept(
            &format!("end-{standing}"),
            &with("end", json!({"standing": standing})),
        );
    }
    let refused = [
        (json!("the oars are stowed"), "mission.end is not an object"),
        (json!(null), "mission.end is not an object"),
        (
            json!([{"standing": "keeper"}]),
            "mission.end is not an object",
        ),
        (json!({}), "mission.end holds no key"),
        (
            json!({"when": "the oars are stowed", "standing": "keeper"}),
            "mission.end holds two keys",
        ),
        (
            json!({"standing": "keeper", "until": "dusk"}),
            "mission.end holds two keys",
        ),
        (
            json!({"when": "the oars are stowed", "standing": "keeper", "until": "dusk"}),
            "mission.end holds more than two keys",
        ),
        (
            json!({"until": "dusk"}),
            "mission.end holds a key that is neither when nor standing",
        ),
        (
            json!({"When": "the oars are stowed"}),
            "mission.end holds a key that is neither when nor standing",
        ),
        (
            json!({"standing": "steward"}),
            "mission.end.standing is not keeper, owner or lead",
        ),
        (
            json!({"standing": "Keeper"}),
            "mission.end.standing is not keeper, owner or lead",
        ),
        (
            json!({"standing": ["keeper"]}),
            "mission.end.standing is not keeper, owner or lead",
        ),
        (
            json!({"standing": null}),
            "mission.end.standing is not keeper, owner or lead",
        ),
    ];
    for (at, (said, fault)) in refused.iter().enumerate() {
        is_refused(
            &format!("end-refused-{at}"),
            &with("end", said.clone()),
            fault,
        );
    }
}

#[test]
fn a_by_is_starter_or_cell() {
    for by in ["starter", "cell"] {
        is_kept(&format!("by-{by}"), &with("by", json!(by)));
    }
    for (at, said) in [
        json!("person"),
        json!("Starter"),
        json!("cell "),
        json!(""),
        json!(["cell"]),
        json!(1),
        json!(null),
    ]
    .iter()
    .enumerate()
    {
        is_refused(
            &format!("by-refused-{at}"),
            &with("by", said.clone()),
            "mission.by is neither starter nor cell",
        );
    }
}

#[test]
fn an_at_is_a_real_moment_written_as_to_iso_string_writes_one() {
    for (at, kept) in [
        "2026-12-12T15:56:00.000Z",
        "2024-02-29T23:59:59.999Z",
        "2000-02-29T00:00:00.001Z",
        "0000-01-01T00:00:00.000Z",
        "9999-12-31T23:59:59.999Z",
    ]
    .iter()
    .enumerate()
    {
        is_kept(&format!("at-kept-{at}"), &with("at", json!(kept)));
    }
    let unwritten = "mission.at is not written as toISOString writes a time";
    let unreal = "mission.at is no real moment";
    let refused = [
        (json!(1_765_555_000_000_i64), "mission.at is not a string"),
        (json!(null), "mission.at is not a string"),
        (
            json!(["2026-12-12T15:56:00.000Z"]),
            "mission.at is not a string",
        ),
        (json!(""), unwritten),
        (json!("2026-12-12T15:56:00Z"), unwritten),
        (json!("2026-12-12T15:56:00.00Z"), unwritten),
        (json!("2026-12-12T15:56:00.0000Z"), unwritten),
        (json!("2026-12-12T15:56:00.000000Z"), unwritten),
        (json!("2026-12-12T15:56:00.000"), unwritten),
        (json!("2026-12-12T15:56:00.000z"), unwritten),
        (json!("2026-12-12t15:56:00.000Z"), unwritten),
        (json!("2026-12-12 15:56:00.000Z"), unwritten),
        (json!("2026-12-12T15:56:00,000Z"), unwritten),
        (json!("2026-12-12T15:56:00.000+00:00"), unwritten),
        (json!("2026-12-12T10:56:00.000-05"), unwritten),
        (json!("20261212T155600.000Z"), unwritten),
        (json!("2026-12-12T15:56:00.000Z "), unwritten),
        (json!(" 2026-12-12T15:56:00.000Z"), unwritten),
        (json!("+275760-09-13T00:00:00.000Z"), unwritten),
        (json!("-000001-01-01T00:00:00.000Z"), unwritten),
        (json!("2026-12-12T15:56:00.000Z[UTC]"), unwritten),
        (json!("2026-12-12T15:56:0-.000Z"), unwritten),
        (json!("2026-12-12T15:56:00.00\u{662}Z"), unwritten),
        (json!("Sat, 12 Dec 2026 15:56:00 GMT"), unwritten),
        (json!("2026-02-30T15:56:00.000Z"), unreal),
        (json!("2025-02-29T15:56:00.000Z"), unreal),
        (json!("1900-02-29T15:56:00.000Z"), unreal),
        (json!("2026-04-31T15:56:00.000Z"), unreal),
        (json!("2026-13-12T15:56:00.000Z"), unreal),
        (json!("2026-00-12T15:56:00.000Z"), unreal),
        (json!("2026-12-00T15:56:00.000Z"), unreal),
        (json!("2026-12-32T15:56:00.000Z"), unreal),
        (json!("2026-12-12T24:00:00.000Z"), unreal),
        (json!("2026-12-12T15:60:00.000Z"), unreal),
        (json!("2026-12-12T23:59:60.000Z"), unreal),
    ];
    for (at, (said, fault)) in refused.iter().enumerate() {
        is_refused(
            &format!("at-refused-{at}"),
            &with("at", said.clone()),
            fault,
        );
    }
}

#[test]
fn changes_is_a_whole_number_from_0_to_2_to_the_53_less_1() {
    for (at, kept) in ["0", "1", "4096", "9007199254740991"].iter().enumerate() {
        let mission = counting(kept);
        is_kept(&format!("changes-kept-{at}"), &mission);
        let read = record(&presence(&format!("changes-kept-{at}"), Some(&mission)));
        assert_eq!(
            read["mission"]["changes"].to_string(),
            *kept,
            "and is said as the whole number it is"
        );
    }
    let unwhole = "mission.changes is not a whole number from 0";
    let past = "mission.changes is past 9007199254740991";
    let refused = [
        ("-1", unwhole),
        ("-0.0", unwhole),
        ("1.5", unwhole),
        ("3.0", unwhole),
        ("0.0", unwhole),
        ("1e2", unwhole),
        ("9007199254740991.0", unwhole),
        ("\"3\"", unwhole),
        ("null", unwhole),
        ("true", unwhole),
        ("[3]", unwhole),
        ("{\"count\": 3}", unwhole),
        ("9007199254740992", past),
        ("9007199254740993", past),
        ("18446744073709551615", past),
        ("18446744073709551616", past),
        ("9007199254740992.0", past),
        ("1e300", past),
    ];
    for (at, (written, fault)) in refused.iter().enumerate() {
        is_refused(&format!("changes-refused-{at}"), &counting(written), fault);
    }
}

// A session says thousands of presences, and the log is told why
// one's mission is not kept once of a session and a way, for as long
// as its node runs.
#[test]
fn the_log_is_told_once_of_a_session_and_a_way_its_mission_failed() {
    let two_keys = with(
        "end",
        json!({"when": "the oars are stowed", "standing": "lead"}),
    );
    let no_by = with("by", json!("person"));
    let (ends, by) = (
        "mission.end holds two keys",
        "mission.by is neither starter nor cell",
    );
    let before = told();
    let look = |id: &str, mission: &Value| record(&presence(id, Some(mission)));
    for _ in 0..3 {
        assert_eq!(
            look("once-wren", &two_keys).get("mission"),
            None,
            "it is listed with none at each look"
        );
    }
    assert_eq!(
        told_since(before),
        [line_of("once-wren", ends)],
        "failing the same way again says nothing more"
    );
    let _ = look("once-wren", &no_by);
    let _ = look("once-wren", &two_keys);
    let _ = look("once-wren", &no_by);
    assert_eq!(
        told_since(before),
        [line_of("once-wren", ends), line_of("once-wren", by)],
        "failing another way says that way once, and the first no more"
    );
    // One that fails in two ways is told by the first of them, in the
    // order of its keys, and by the second once the first is mended.
    let mut both = with("by", json!("person"));
    both["end"] = json!({});
    let _ = look("once-wren", &both);
    assert_eq!(
        told_since(before).last(),
        Some(&line_of("once-wren", "mission.end holds no key")),
        "one failing two ways is told by its first key's"
    );
    let so_far = told();
    assert_eq!(
        look("once-wren", &whole()).get("mission"),
        Some(&whole()),
        "mended, it is listed with its mission"
    );
    let _ = look("once-wren", &two_keys);
    let _ = look("once-wren", &no_by);
    assert_eq!(
        told_since(so_far),
        [""; 0],
        "and failing again as it did before says nothing, for as long as its node runs"
    );
    let _ = look("once-tern", &two_keys);
    let _ = look("once-tern", &two_keys);
    assert_eq!(
        told_since(so_far),
        [line_of("once-tern", ends)],
        "another session failing the same way is told of once, in its own line"
    );
}

/// What tells the case of the log's bound that it is the process run
/// to say more presences than a log is told of.
const FLOODS: &str = "MYCELIUM_TEST_MISSIONS_FLOOD";

// What is kept to say a fault once is bounded, at 1,024 sessions,
// and past it no other session's is said, which the log says once.
// The telling is one process's and fills for good, so
// the case runs itself again as a process of its own and reads what
// that one told its log, as rejoin's case of a terminal's hang-up
// runs itself to read a terminal of its own.
#[test]
fn past_1024_sessions_told_of_the_log_is_told_of_no_other_and_says_so_once() {
    const NAME: &str = "past_1024_sessions_told_of_the_log_is_told_of_no_other_and_says_so_once";
    let two_keys = with("end", json!({"when": "dusk", "standing": "lead"}));
    let no_by = with("by", json!("person"));
    if std::env::var_os(FLOODS).is_some() {
        for n in 0..1026 {
            let _ = record(&presence(&format!("flood-{n:04}"), Some(&two_keys)));
        }
        // One kept, failing another way; one past those kept, failing
        // another way and again; and one kept, failing as it did.
        let _ = record(&presence("flood-0007", Some(&no_by)));
        let _ = record(&presence("flood-1025", Some(&no_by)));
        let _ = record(&presence("flood-1025", Some(&two_keys)));
        let _ = record(&presence("flood-1023", Some(&two_keys)));
        return;
    }
    let (_, tests) = module_path!().split_once("::").expect("in a crate");
    let flooded = std::process::Command::new(std::env::current_exe().expect("this test"))
        .arg(format!("{tests}::{NAME}"))
        .args(["--exact", "--nocapture"])
        .env(FLOODS, "1")
        .stdout(std::process::Stdio::null())
        .output()
        .expect("the test runs itself again");
    let said = String::from_utf8_lossy(&flooded.stderr);
    assert!(
        flooded.status.success(),
        "the process that floods ends well: {said}"
    );
    let said: Vec<&str> = said
        .lines()
        .filter(|line| line.contains("mission"))
        .collect();
    let ends = "mission.end holds two keys";
    let kept: Vec<String> = (0..1024)
        .map(|n| line_of(&format!("flood-{n:04}"), ends))
        .collect();
    assert_eq!(
        said.len(),
        1026,
        "1,024 sessions are told of, then that no other is, then a kept one's other way"
    );
    assert_eq!(
        said[..1024],
        kept,
        "each of the first 1,024 sessions is told of once, in the order they failed"
    );
    assert_eq!(
        said[1024],
        "1024 sessions' presences said a mission that is not kept, as many as this node keeps \
         to say each once, so it says no other session's until it starts again",
        "the log says once that it is told of no other session"
    );
    assert_eq!(
        said[1025],
        line_of("flood-0007", "mission.by is neither starter nor cell"),
        "a session kept is still told of a way it has not failed in before"
    );
    assert!(
        !said
            .iter()
            .any(|line| line.contains("flood-1024") || line.contains("flood-1025")),
        "and no session past those kept is named, however it fails"
    );
}

// A presence is read as JSON before its mission is judged, and a key
// written twice is read there by its last value: the judging is
// handed one value a key and can't tell that another stood before
// it. So a mission is judged by what each key says last.
#[test]
fn a_key_written_twice_in_a_mission_is_read_by_its_last_value() {
    // The record of the session whose presence writes its mission as
    // `mission`, a text, since a value made by hand holds a key once.
    let read = |mission: &str| {
        let body = format!(
            r#"{{"session":"twice","addresses":["WREN01"],"busy":true,
                "at":"2026-12-12T15:58:00Z","mission":{mission}}}"#
        );
        let body: Value = serde_json::from_str(&body).expect("a presence reads as JSON");
        let presence = Presence {
            session: "twice".to_owned(),
            body: Arc::new(body),
            elsewhere: None,
            lives: true,
            unreachable_since: None,
        };
        record(&presence).get("mission").cloned()
    };
    let rest = r#""end":{"when":"the oars are stowed"},"by":"starter",
                  "at":"2026-12-12T15:56:00.000Z","changes":0"#;
    let stowing = with("purpose", json!("Stow the sail"));
    assert_eq!(
        read(&format!(
            r#"{{"purpose":"Carry the oars to the harbour","purpose":"Stow the sail",{rest}}}"#
        )),
        Some(stowing.clone()),
        "a purpose written twice is the second, and the first is as if never written"
    );
    assert_eq!(
        read(&format!(
            r#"{{"purpose":"","purpose":"Stow the sail",{rest}}}"#
        )),
        Some(stowing),
        "so a first that would fail costs nothing"
    );
    assert_eq!(
        read(&format!(
            r#"{{"purpose":"Stow the sail","purpose":"",{rest}}}"#
        )),
        None,
        "and a second that fails costs the mission, whatever the first said"
    );
    assert_eq!(
        read(
            r#"{"purpose":"Carry the oars to the harbour",
                "end":{"when":"dusk","when":"the oars are stowed"},"by":"starter",
                "at":"2026-12-12T15:56:00.000Z","changes":0}"#
        ),
        Some(whole()),
        "a key written twice within its end is one key, read by its last value"
    );
}

// One fault is said of a mission, the first: that it is no object,
// then a key that is none of its five, then the first of the five it
// lacks, and only then a key whose own value fails. So a key that is
// missing is said whatever another key holds, before or after it.
#[test]
fn a_mission_lacking_a_key_is_refused_by_that_keys_words_whatever_another_holds() {
    let failing = [
        ("purpose", json!("")),
        ("end", json!({})),
        ("by", json!("person")),
        ("at", json!("yesterday")),
        ("changes", json!(-1)),
    ];
    // The words the judging says of `mission`, which its session's
    // record is held to say none of.
    let fault = |mission: &Value| {
        let read = record(&presence("order", Some(mission)));
        assert_eq!(read.get("mission"), None, "{mission} is not kept");
        crate::mesh::mission::read(mission).err()
    };
    for (lacked, _) in &failing {
        for (other, fails) in &failing {
            if other == lacked {
                continue;
            }
            let mut mission = with(other, fails.clone());
            assert!(
                fault(&mission).is_some_and(|fault| fault.starts_with(&format!("mission.{other}"))),
                "{other} saying {fails} fails by its own words while no key is missing"
            );
            mission.as_object_mut().expect("an object").remove(*lacked);
            assert_eq!(
                fault(&mission),
                Some(format!("mission.{lacked} is missing").as_str()),
                "{lacked} missing is said, though {other} says {fails}"
            );
        }
    }
    let mut two = with("purpose", json!(""));
    let fields = two.as_object_mut().expect("an object");
    fields.remove("changes");
    fields.remove("by");
    assert_eq!(
        fault(&two),
        Some("mission.by is missing"),
        "of two keys missing the first is said, in the order of the five"
    );
    let mut sixth = with("owner", json!("WREN01"));
    sixth.as_object_mut().expect("an object").remove("purpose");
    assert_eq!(
        fault(&sixth),
        Some("mission holds a key that is none of its five"),
        "and a key that is none of the five is said before one that is missing"
    );
}
