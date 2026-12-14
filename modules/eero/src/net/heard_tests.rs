//! How net's record is heard where it can't be read as net's: a folder
//! in its place, a record of another schema or none, concerns not net's,
//! and one gone mid-look; how a look's read leaves it standing and what
//! the journal is told; and net's own golden record, read as net's.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::super::{Sensor, Thermostat};
use super::{Flip, QUOTED, Read, Standing, flip, heard, standing};

/// A path of the test's own named `name`, nothing at it yet.
fn place(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("eero-heard-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("the test's folder is made");
    folder.join(name)
}

/// Why a record holding `whole` can't be read as net's, having read
/// as quiet; or nothing, having read as heard.
fn refused(name: &str, whole: &Value) -> Option<String> {
    let record = place(name);
    std::fs::write(&record, whole.to_string()).expect("the record is written");
    let (net, read) = heard(&record, false, true);
    match read {
        Read::Unread(why) => {
            assert!(net.quiet, "a record not net's reads as net's: {net:?}");
            Some(why)
        }
        Read::Whole => {
            assert!(!net.quiet, "a record read whole reads as quiet: {net:?}");
            None
        }
        Read::Absent => panic!("a record just written was heard as absent"),
    }
}

#[test]
fn a_folder_where_the_record_should_be_is_quiet_and_says_why() {
    let record = place("folder.json");
    std::fs::create_dir_all(&record).expect("a folder takes the record's place");
    let (net, read) = heard(&record, false, true);
    assert!(
        net.quiet,
        "a record that can't be read reads as the all-clear"
    );
    assert!(
        matches!(read, Read::Unread(_)),
        "why the record can't be read isn't said: {read:?}"
    );
}

#[test]
fn a_record_of_another_schema_or_none_says_what_it_names() {
    let concerns = json!([{"kind": "lost", "says": "The modem"}]);
    assert_eq!(
        refused("unnamed.json", &json!({"concerns": concerns})).as_deref(),
        Some("it names no schema, where this eero reads net.network/1"),
        "a record naming no schema isn't said as such"
    );
    assert_eq!(
        refused(
            "later.json",
            &json!({"schema": "net.network/2", "concerns": concerns}),
        )
        .as_deref(),
        Some(
            "it names its schema \"net.network/2\", where this eero reads net.network/1; \
             restart eero if net was updated"
        ),
        "a later net's record isn't told from a stray file, or says no way out"
    );
    for schema in [json!(2), json!(["net.network/1"])] {
        assert_eq!(
            refused(
                "untext.json",
                &json!({"schema": schema, "concerns": concerns})
            )
            .as_deref(),
            Some("its schema isn't text, where this eero reads net.network/1"),
            "a schema of {schema} is said as none"
        );
    }
}

/// The schema a record naming `schema` is said to name, read back from
/// its reason, whole or cut short.
fn quoted(schema: &str) -> String {
    let why = refused("quoted.json", &json!({"schema": schema, "concerns": []}))
        .expect("a schema not net's is refused");
    assert!(
        !why.chars()
            .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{202e}')),
        "a record's schema wrote what a journal or terminal acts on: {why:?}"
    );
    why.split(" where ").next().unwrap_or_default().to_owned()
}

#[test]
fn a_schema_not_nets_is_quoted_escaped_and_cut_at_forty_characters() {
    // The widest escape Debug writes for a character, ten bytes.
    const WIDEST: &str = "\\u{10ffff}";
    // Short or long, a newline, a terminal's escape, a line separator and
    // a bidirectional override are each quoted escaped.
    assert_eq!(
        quoted("a\nb"),
        "it names its schema \"a\\nb\",",
        "a short schema holding a newline isn't quoted escaped"
    );
    // The escape byte is spelled apart from the bracket after it, so this
    // source spells no escape sequence for commands-agree's inks.
    let hostile = concat!("\u{1b}", "[2K\r\u{2028}\u{202e}");
    assert!(
        quoted(hostile).contains(concat!("\\u{1b}", "[2K\\r\\u{2028}\\u{202e}")),
        "a schema's escapes aren't quoted escaped"
    );
    let long = format!("net.network/2\n{}", "x".repeat(100));
    assert!(
        quoted(&long).ends_with(", cut short,"),
        "a long schema isn't said cut short"
    );
    // Forty characters are quoted whole, and forty-one cut to forty,
    // counted by character, so a cut never falls inside one.
    let forty = "é".repeat(40);
    assert_eq!(
        quoted(&forty),
        format!("it names its schema {forty:?},"),
        "forty characters are cut"
    );
    assert_eq!(
        quoted(&"é".repeat(41)),
        format!("it names its schema {forty:?}, cut short,"),
        "forty-one characters aren't cut to forty"
    );
    // A schema of ten thousand of the widest escape, ten bytes each, is
    // said in the forty it's cut to and the line's own words.
    let schema = "\u{10ffff}".repeat(10_000);
    let why = refused("quoted.json", &json!({"schema": schema, "concerns": []}))
        .expect("a schema not net's is refused");
    assert!(
        why.contains(WIDEST),
        "the widest escape wasn't quoted escaped: {why}"
    );
    let words = "it names its schema \"\", cut short, where this eero reads \
                 net.network/1; restart eero if net was updated";
    assert!(
        why.len() <= words.len() + QUOTED * WIDEST.len(),
        "ten thousand escapes made a line of {} bytes",
        why.len()
    );
}

#[test]
fn concerns_that_arent_kinds_and_words_are_refused() {
    let cases = [
        json!({"schema": "net.network/1"}),
        json!({"schema": "net.network/1", "concerns": {"kind": "lost"}}),
        json!({"schema": "net.network/1", "concerns": [{"kind": "lost"}]}),
        json!({"schema": "net.network/1", "concerns": [{"kind": 1, "says": "The modem"}]}),
        // A good concern first doesn't vouch for the one after it.
        json!({"schema": "net.network/1", "concerns": [
            {"kind": "ceiling", "says": "The line"},
            {"kind": "lost"},
        ]}),
    ];
    for whole in cases {
        assert_eq!(
            refused("concerns.json", &whole).as_deref(),
            Some("its concerns aren't a list of kinds and what each says"),
            "concerns not net's read as nothing worth a look: {whole}"
        );
    }
}

/// What net writes of a thermostat whatever it says, its figures null
/// where unsaid, so a key net renames is missed rather than read as
/// unsaid on both sides.
const FIGURES: [&str; 9] = [
    "answering",
    "read_at",
    "temperature_c",
    "humidity",
    "running",
    "mode",
    "target_c",
    "heat_below_c",
    "cool_above_c",
];

/// That the thermostat `mac`, which net writes as `written`, is drawn as
/// `drawn` whole, sensors and all, with every figure's key written; and
/// the figures it gives a value, for the record to cover between them.
/// Each figure is held against net's own JSON rather than against eero's
/// type read again, so a field the type names otherwise than net writes
/// it is caught rather than read as nothing on both sides; the type is
/// taken apart whole, so a field it gains fails to build here until it
/// is held.
fn holds_figures<'a>(mac: &str, written: &Value, drawn: &Thermostat) -> Vec<&'a str> {
    let Thermostat {
        answering,
        read_at,
        temperature_c,
        humidity,
        running,
        mode,
        target_c,
        heat_below_c,
        cool_above_c,
        sensors,
    } = drawn;
    for figure in FIGURES {
        assert!(
            written.get(figure).is_some(),
            "net's golden thermostat {mac} writes no {figure}"
        );
    }
    let number = |figure: &str| written[figure].as_f64();
    let word = |figure: &str| written[figure].as_str();
    let drawn_figures = [
        ("temperature_c", *temperature_c, number("temperature_c")),
        ("humidity", *humidity, number("humidity")),
        ("target_c", *target_c, number("target_c")),
        ("heat_below_c", *heat_below_c, number("heat_below_c")),
        ("cool_above_c", *cool_above_c, number("cool_above_c")),
    ];
    for (figure, ours, nets) in drawn_figures {
        assert_eq!(ours, nets, "eero draws {mac}'s {figure} otherwise than net");
    }
    assert_eq!(
        Some(*answering),
        written["answering"].as_bool(),
        "eero draws whether {mac} answers otherwise than net"
    );
    assert_eq!(
        *read_at,
        written["read_at"].as_i64(),
        "eero draws when {mac} was read otherwise than net"
    );
    assert_eq!(
        running.as_deref(),
        word("running"),
        "eero draws what {mac} is doing otherwise than net"
    );
    assert_eq!(
        mode.as_deref(),
        word("mode"),
        "eero draws {mac}'s mode otherwise than net"
    );
    let mut valued: Vec<&str> = FIGURES
        .into_iter()
        .filter(|figure| !written[*figure].is_null())
        .collect();
    valued.extend(holds_sensors(mac, written, sensors));
    valued
}

/// What net writes of a room sensor whatever it senses, null where it
/// doesn't, so a key net renames is missed rather than read as unsaid.
const SENSED: [&str; 3] = ["name", "temperature_c", "occupied"];

/// That each of the thermostat `mac`'s sensors is drawn as net writes
/// it, by name, temperature and whether its room is occupied, in net's
/// order, with none missing or added and every key written; and what
/// they give a value, as `sensors.<key>`, for the record to cover.
fn holds_sensors<'a>(mac: &str, written: &Value, drawn: &[Sensor]) -> Vec<&'a str> {
    let sensors = written["sensors"].as_array().map_or(&[][..], Vec::as_slice);
    assert_eq!(
        drawn.len(),
        sensors.len(),
        "eero draws {mac} with another count of sensors than net"
    );
    let mut valued = Vec::new();
    for (ours, nets) in drawn.iter().zip(sensors) {
        let Sensor {
            name,
            temperature_c,
            occupied,
        } = ours;
        for key in SENSED {
            assert!(
                nets.get(key).is_some(),
                "net's golden thermostat {mac} writes a sensor with no {key}"
            );
        }
        assert_eq!(
            Some(name.as_str()),
            nets["name"].as_str(),
            "eero names {mac}'s sensor otherwise than net"
        );
        assert_eq!(
            *temperature_c,
            nets["temperature_c"].as_f64(),
            "eero draws {mac}'s sensor {name} otherwise than net"
        );
        assert_eq!(
            *occupied,
            nets["occupied"].as_bool(),
            "eero draws whether {mac}'s sensor {name} is occupied otherwise than net"
        );
        valued.push("sensors");
        if temperature_c.is_some() {
            valued.push("sensors.temperature_c");
        }
        if occupied.is_some() {
            valued.push("sensors.occupied");
        }
    }
    valued
}

#[test]
#[should_panic(expected = "humidity otherwise than net")]
fn a_figure_net_writes_and_eero_draws_blank_is_caught() {
    // The fault the figures are held for: net says the humidity and eero
    // reads it under another name, so draws it blank.
    let written = json!({
        "answering": true, "read_at": 1, "temperature_c": 21.9,
        "humidity": 47.0, "running": "idle", "mode": "heat",
        "target_c": 22.0, "heat_below_c": null, "cool_above_c": null,
        "sensors": []
    });
    let drawn = Thermostat {
        answering: true,
        read_at: Some(1),
        temperature_c: Some(21.9),
        humidity: None,
        running: Some("idle".into()),
        mode: Some("heat".into()),
        target_c: Some(22.0),
        heat_below_c: None,
        cool_above_c: None,
        sensors: Vec::new(),
    };
    holds_figures("02:00:00:00:00:30", &written, &drawn);
}

#[test]
#[should_panic(expected = "writes a sensor with no occupied")]
fn a_sensor_key_net_renames_is_caught_though_both_read_nothing() {
    let written = json!([{ "name": "Bedroom", "temperature_c": 20.5, "occupancy": false }]);
    let drawn = [Sensor {
        name: "Bedroom".into(),
        temperature_c: Some(20.5),
        occupied: None,
    }];
    holds_sensors("02:00:00:00:00:30", &json!({ "sensors": written }), &drawn);
}

#[test]
#[ignore = "run beside net's golden record by eero-hears-nets-own-record (checks.nix), \
            since the daemon is built without it"]
fn nets_own_golden_record_is_heard_as_nets() {
    let golden = Path::new(env!("CARGO_MANIFEST_DIR")).join("../net/tests/network.json");
    let text = std::fs::read_to_string(&golden).expect("net's golden record reads");
    let whole: Value = serde_json::from_str(&text).expect("net's golden record is JSON");
    let (net, read) = heard(&golden, false, true);
    assert_eq!(read, Read::Whole, "net's own record isn't read as net's");
    // The worst is net's first concern, read from the same file, so
    // whatever net finds there is held to; net lists the line's ceilings
    // last, so the first is one only where nothing else is worth a look.
    let first = &whole["concerns"][0];
    assert_ne!(
        first["kind"], "ceiling",
        "net's golden record finds nothing worth a look but the line's ceilings"
    );
    let worst = first["says"].as_str();
    assert!(worst.is_some(), "net's golden record lists no concern");
    assert_eq!(
        (net.quiet, net.worst.as_deref()),
        (false, worst),
        "net's own record reads as quiet or another worst"
    );
    // Each device net reads over its own interface is heard by its
    // address, as the rows take it, each figure as net writes it.
    let devices = whole["devices"]
        .as_array()
        .expect("net's record lists devices");
    let (mut valued, mut televisions) = (Vec::new(), 0);
    for device in devices {
        let (thermostat, television) = (&device["thermostat"], &device["television"]);
        if thermostat.is_null() && television.is_null() {
            continue;
        }
        let mac = device["macs"][0]
            .as_str()
            .expect("a device read has an address");
        let said = net.devices.of(mac);
        // Held to a name net writes, so a key renamed on either side
        // isn't read as both saying none.
        let name = device["name"].as_str();
        assert!(name.is_some(), "net's golden {mac} writes no name");
        assert_eq!(
            said.and_then(|said| said.name.as_deref()),
            name,
            "eero names net's {mac} otherwise than net"
        );
        assert_eq!(
            said.map(|said| (said.thermostat.is_some(), said.television.is_some())),
            Some((!thermostat.is_null(), !television.is_null())),
            "net's {mac} isn't heard as net reads it"
        );
        if let Some(drawn) = said.and_then(|said| said.thermostat.as_ref()) {
            valued.extend(holds_figures(mac, thermostat, drawn));
        }
        if let Some(drawn) = said.and_then(|said| said.television.as_ref()) {
            televisions += 1;
            let written = (
                television["power"].as_str(),
                television["answering"].as_bool(),
            );
            assert!(written.0.is_some(), "net's golden TV {mac} says no power");
            assert_eq!(
                (drawn.power.as_deref(), Some(drawn.answering)),
                written,
                "eero draws TV {mac} otherwise than net writes it"
            );
        }
    }
    let sensed = ["sensors", "sensors.temperature_c", "sensors.occupied"];
    for figure in FIGURES.into_iter().chain(sensed) {
        assert!(
            valued.contains(&figure),
            "no thermostat in net's golden record says its {figure}, so it isn't held"
        );
    }
    assert!(televisions >= 1, "net's golden record reads no TV");
    // net reads an all-clear the same, its concerns an empty list.
    let mut clear = whole;
    clear["concerns"] = json!([]);
    assert_eq!(
        refused("all-clear.json", &clear),
        None,
        "net's all-clear isn't read as net's"
    );
}

#[test]
fn a_read_leaves_the_record_standing_and_says_why_once_a_kind() {
    let fresh = Standing::default();
    let unread = Standing {
        unread: true,
        ..Standing::default()
    };
    let old = Standing {
        old: true,
        ..unread
    };
    let torn = Read::Unread("it isn't JSON: EOF at line 1 column 1".to_owned());
    let moved = Read::Unread("it isn't JSON: EOF at line 1 column 9".to_owned());
    let later = Read::Unread("it names its schema \"net.network/2\"".to_owned());
    let json_said = Some("it isn't JSON: EOF at line 1 column 1");
    // A schema holding a colon is still a kind of its own, whole.
    let colon = Read::Unread("it names its schema \"net:3\"".to_owned());
    let colon_said = Some("it names its schema \"net:2\"");
    let rows = [
        // First told, then not again while its kind holds, whatever
        // column serde names; a reason of another kind is told afresh.
        (Some((fresh, None)), false, &torn, unread, true),
        (Some((unread, json_said)), false, &moved, unread, false),
        (Some((unread, json_said)), false, &later, unread, true),
        (Some((unread, colon_said)), false, &colon, unread, true),
        // Going old says only that; the first write after says why
        // afresh, so the journal's last word isn't a stopped net.
        (Some((unread, json_said)), true, &torn, old, false),
        (Some((old, json_said)), false, &torn, unread, true),
    ];
    for (was, is_old, read, stands, told) in rows {
        let (now, why) = standing(was, is_old, false, true, read);
        assert_eq!(
            (now, why.is_some()),
            (stands, told),
            "{read:?} after {was:?}, old {is_old}, stands or is told otherwise"
        );
    }
}

#[test]
fn a_record_gone_between_the_glance_and_the_read_is_said_gone_once() {
    // Seen at the glance, gone at the read: lost, and said so, even on the
    // look it went old, since a gone record is never said old after.
    for old in [false, true] {
        let (now, why) = standing(
            Some((Standing::default(), None)),
            old,
            false,
            true,
            &Read::Absent,
        );
        assert!(
            now.lost && why.is_none(),
            "a record gone mid-look stands as {now:?}"
        );
        assert_eq!(
            flip(Standing::default(), now),
            Some(Flip::Gone),
            "a record gone mid-look, old {old}, isn't said gone"
        );
        // Still gone at the next look, nothing more is said.
        let (next, _) = standing(Some((now, None)), false, true, false, &Read::Absent);
        assert_eq!(flip(now, next), None, "a gone record is said gone again");
        let (back, _) = standing(Some((next, None)), false, false, true, &Read::Whole);
        assert_eq!(
            flip(next, back),
            Some(Flip::Back),
            "a record back isn't said so"
        );
    }
    let (never, _) = standing(None, false, false, false, &Read::Absent);
    assert!(!never.lost, "a record never there stands as gone");
}

#[test]
fn a_record_gone_since_the_look_glanced_at_it_is_quiet() {
    let record = place("gone.json");
    let (net, read) = heard(&record, false, true);
    assert!(
        net.quiet,
        "a record gone between the glance and the read isn't quiet"
    );
    assert_eq!(read, Read::Absent, "a gone record isn't heard as gone");
    let (net, _) = heard(&record, false, false);
    assert!(!net.quiet, "a record never there reads as a net gone quiet");
}
