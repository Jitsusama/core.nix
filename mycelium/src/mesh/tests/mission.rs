//! A presence's `mission`, judged where it is read into its session's
//! record: one in its shape is kept whole, each side of every bound,
//! and one in any other shape costs its session the mission alone,
//! the judging saying which way it failed in words that name its key.
//!
//! Each case reads through `session`, the road every record takes,
//! and reads the record as a client does, as it is said. The judging
//! says nothing in any log: a node tells its own of a mission that is
//! not kept, in the judging's words, and the cases of that are the
//! node's (`node/tests/missions_told.rs`).

use std::sync::Arc;

use serde_json::{Value, json};

use crate::mesh::mission::read as judged;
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

/// Holds that the session `id` saying `mission` is listed with it,
/// whole as it said it, and that the judging finds no fault in it.
fn is_kept(id: &str, mission: &Value) {
    let read = record(&presence(id, Some(mission)));
    assert_eq!(
        read.get("mission"),
        Some(mission),
        "{mission} is kept whole in its session's record"
    );
    assert_eq!(
        judged(mission).err(),
        None,
        "and the judging says no fault of {mission}"
    );
}

/// Holds that the session `id` saying `mission` is listed with none,
/// every other word of its record standing as if it said no such key,
/// and that the judging says it fails as `fault` says, the words its
/// node's log is told.
fn is_refused(id: &str, mission: &Value, fault: &str) {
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
        judged(mission).err(),
        Some(fault),
        "the judging says the way {mission} fails"
    );
}

// A mission is judged where a presence's `doing` is, into its
// session's record, so every reader is given the one shape or none.
#[test]
fn a_mission_is_an_object_of_its_five_keys_and_no_other() {
    let unsaid = record(&presence("shape-unsaid", None));
    assert_eq!(
        (unsaid.get("mission"), &unsaid["address"]),
        (None, &json!("WREN01")),
        "a presence that says no mission is listed with none, which is no fault"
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
        // An emoji drawn by its selector alone is a line.
        "Mend the sail \u{2764}\u{fe0f} by dusk".to_owned(),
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
        // A joiner and a mark that turns a run are no control
        // characters, but nothing draws the one and the other has
        // the rest of its line read backwards.
        (
            json!("wren\u{200d}tern"),
            "holds a character that hides or turns its line",
        ),
        (
            json!("tern \u{202e}heron"),
            "holds a character that hides or turns its line",
        ),
        // So an emoji joined of two by a joiner is refused with them.
        (
            json!("Fly the kite, \u{1f469}\u{200d}\u{1f680}"),
            "holds a character that hides or turns its line",
        ),
        // Of two faults a line holds, the one said is a control's,
        // then a separator's.
        (
            json!("Carry\u{202e} the oars\nand the sail"),
            "holds a control character",
        ),
        (
            json!("Carry\u{200b} the oars\u{2028}and the sail"),
            "holds a line separator",
        ),
    ]
    .iter()
    .enumerate()
    {
        let id = format!("{key}-refused-{at}");
        is_refused(&id, &of(said.clone()), &format!("mission.{key} {fault}"));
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

// A line a person reads says what it shows: a mark that turns a run
// has the rest of it read backwards, and a tag or a character
// nothing draws carries words nobody sees. The node's log escapes
// each such character it is handed; a mission's line, which a
// reader draws as it is, holds none.
#[test]
fn a_line_holds_no_character_that_hides_or_turns_it() {
    let turns = ['\u{61c}', '\u{200e}', '\u{200f}']
        .into_iter()
        .chain('\u{202a}'..='\u{202e}')
        .chain('\u{2066}'..='\u{2069}');
    let tags = '\u{e0000}'..='\u{e007f}';
    let undrawn = ['\u{ad}', '\u{180e}', '\u{feff}']
        .into_iter()
        .chain('\u{200b}'..='\u{200d}')
        .chain('\u{2060}'..='\u{2064}');
    // The rest of what the log escapes: Unicode's other format
    // characters, by the ends of each of their runs.
    let formats = [
        '\u{600}',
        '\u{605}',
        '\u{6dd}',
        '\u{70f}',
        '\u{890}',
        '\u{891}',
        '\u{8e2}',
        '\u{206a}',
        '\u{206f}',
        '\u{fff9}',
        '\u{fffb}',
        '\u{110bd}',
        '\u{110cd}',
        '\u{13430}',
        '\u{1343f}',
        '\u{1bca0}',
        '\u{1bca3}',
        '\u{1d173}',
        '\u{1d17a}',
    ];
    let refused: Vec<char> = turns.chain(tags).chain(undrawn).chain(formats).collect();
    assert_eq!(
        refused.len(),
        170,
        "12 marks that turn a line, 128 tags, 11 characters nothing draws and 19 others"
    );
    // Characters drawn as themselves that stand beside those refused,
    // and a selector, which picks how the one before it is drawn.
    let kept = [
        '\u{ac}', '\u{ae}', '\u{61b}', '\u{61d}', '\u{606}', '\u{6de}', '\u{200a}', '\u{2010}',
        '\u{202f}', '\u{2070}', '\u{fe0f}', '\u{fefc}', '\u{ff01}',
    ];
    let keys: [(&str, &dyn Fn(Value) -> Value); 2] = [
        ("purpose", &|said| with("purpose", said)),
        ("end.when", &|said| with("end", json!({"when": said}))),
    ];
    for (key, of) in keys {
        let fault = format!("mission.{key} holds a character that hides or turns its line");
        for held in &refused {
            for said in [
                format!("Carry{held}the oars"),
                format!("{held}Carry the oars"),
                format!("Carry the oars{held}"),
            ] {
                let id = format!("{key}-hides-{:x}", u32::from(*held));
                is_refused(&id, &of(json!(said)), &fault);
            }
            assert!(
                crate::declared::escaped(*held),
                "U+{:04X} is one the node's log escapes",
                u32::from(*held)
            );
        }
        for held in kept {
            let id = format!("{key}-shows-{:x}", u32::from(held));
            is_kept(&id, &of(json!(format!("Carry{held}the oars"))));
        }
    }
    // One meaning: a line is refused for a character it holds just
    // where the log would escape that character, whatever it is.
    // Each the log escapes is judged in a line of its own, and the
    // rest, a million of them, as lines of as many as a line holds.
    let mut mission = whole();
    let (mut shown, mut first) = (String::new(), '\0');
    for held in '\0'..=char::MAX {
        if crate::declared::escaped(held) {
            mission["purpose"] = json!(format!("a{held}b"));
            assert!(
                judged(&mission).is_err(),
                "U+{:04X}, which the log escapes, is refused in a line",
                u32::from(held)
            );
            continue;
        }
        if shown.is_empty() {
            first = held;
        }
        shown.push(held);
        if shown.len() > 236 || held == char::MAX {
            mission["purpose"] = json!(shown);
            assert_eq!(
                judged(&mission).err(),
                None,
                "a line of U+{:04X} to U+{:04X}, none of which the log escapes, is kept",
                u32::from(first),
                u32::from(held)
            );
            shown.clear();
        }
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

// Where none of the five is missing, each key's value is judged in
// the order of the five and the first that fails is the one said,
// whatever a later key holds. So a mission said by a person whose
// end holds no key is refused by its end's words, `end` standing
// before `by`, and by those of its `by` once its end is in its
// shape.
#[test]
fn of_two_keys_whose_values_fail_the_first_of_the_five_is_the_one_said() {
    let mut both = with("by", json!("person"));
    both["end"] = json!({});
    is_refused("order-end-by", &both, "mission.end holds no key");
    both["end"] = whole()["end"].clone();
    is_refused("order-by", &both, "mission.by is neither starter nor cell");
    // And so of each two of the five: the earlier one's words.
    let failing = [
        ("purpose", json!(""), "mission.purpose is empty"),
        ("end", json!({}), "mission.end holds no key"),
        (
            "by",
            json!("person"),
            "mission.by is neither starter nor cell",
        ),
        (
            "at",
            json!("yesterday"),
            "mission.at is not written as toISOString writes a time",
        ),
        (
            "changes",
            json!(-1),
            "mission.changes is not a whole number from 0",
        ),
    ];
    for (at, (first, fails, fault)) in failing.iter().enumerate() {
        for (later, also, _) in &failing[at + 1..] {
            let mut mission = with(first, fails.clone());
            mission[*later] = also.clone();
            is_refused(&format!("order-{first}-{later}"), &mission, fault);
        }
    }
}

// The judging says nothing in any log: of a mission kept, of one
// refused and of none, by each road that judges one, this thread's
// log gains no line. The one line of a mission that is not kept is
// its node's to say (`node/tests/missions_told.rs`).
#[test]
fn the_judging_of_a_mission_kept_refused_or_unsaid_says_no_line_in_any_log() {
    let before = crate::lines::said().len();
    let refused = with("by", json!("person"));
    for (id, mission) in [
        ("s-kept", Some(whole())),
        ("s-refused", Some(refused)),
        ("s-null", Some(json!(null))),
        ("s-unsaid", None),
    ] {
        let read = record(&presence(id, mission.as_ref()));
        assert_eq!(
            read.get("mission").is_some(),
            id == "s-kept",
            "{id} is listed with a mission only where it says one that is kept"
        );
        // Whatever holds a record reads its mission again by the
        // same judging, and a node tells its log by the judging's
        // words: neither says a line here.
        let again: crate::record::Session =
            serde_json::from_value(read).expect("a record reads again from what it says");
        assert_eq!(
            again.mission.is_some(),
            id == "s-kept",
            "{id} read again from its record is listed the same"
        );
        if let Some(mission) = &mission {
            assert_eq!(
                (
                    judged(mission).is_ok(),
                    crate::mesh::mission::kept(mission).is_some()
                ),
                (id == "s-kept", id == "s-kept"),
                "the judging says of {id} whether its mission is kept"
            );
        }
    }
    assert_eq!(
        crate::lines::said().split_off(before),
        [""; 0],
        "the judging of a mission kept, of one refused and of none says no line"
    );
}
