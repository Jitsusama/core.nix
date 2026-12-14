//! How net's record is heard where it can't be read as net's: a folder
//! in its place, a record of another schema or none, concerns not net's,
//! and one gone mid-look; how a look's read leaves it standing and what
//! the journal is told; and net's own golden record, read as net's.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::{Flip, Read, Standing, flip, heard, standing};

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

#[test]
#[ignore = "run beside net's golden record by eero-hears-nets-own-record (checks.nix), \
            since the daemon is built without it"]
fn nets_own_golden_record_is_heard_as_nets() {
    let golden = Path::new(env!("CARGO_MANIFEST_DIR")).join("../net/tests/network.json");
    let text = std::fs::read_to_string(&golden).expect("net's golden record reads");
    let whole: Value = serde_json::from_str(&text).expect("net's golden record is JSON");
    let (net, read) = heard(&golden, false, true);
    assert_eq!(read, Read::Whole, "net's own record isn't read as net's");
    // The worst is net's first concern that isn't a ceiling, read from
    // the same file, so whatever net finds there is held to.
    let worst = whole["concerns"]
        .as_array()
        .and_then(|concerns| concerns.iter().find(|concern| concern["kind"] != "ceiling"))
        .and_then(|concern| concern["says"].as_str());
    assert_eq!(
        (net.quiet, net.worst.as_deref()),
        (false, worst),
        "net's own record reads as quiet or another worst"
    );
    // Each device net reads over its own interface is heard by its
    // address, as the rows take it.
    let devices = whole["devices"]
        .as_array()
        .expect("net's record lists devices");
    let mut reads = 0;
    for device in devices {
        let (thermostat, television) = (
            !device["thermostat"].is_null(),
            !device["television"].is_null(),
        );
        if !thermostat && !television {
            continue;
        }
        reads += 1;
        let mac = device["macs"][0]
            .as_str()
            .expect("a device read has an address");
        let said = net.devices.of(mac);
        assert_eq!(
            said.map(|said| (said.thermostat.is_some(), said.television.is_some())),
            Some((thermostat, television)),
            "net's {mac} isn't heard as net reads it"
        );
    }
    assert!(reads >= 2, "net's golden record reads no thermostat and TV");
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
    let rows = [
        // First told, then not again while its kind holds, whatever
        // column serde names; a reason of another kind is told afresh.
        (Some((fresh, None)), false, &torn, unread, true),
        (Some((unread, json_said)), false, &moved, unread, false),
        (Some((unread, json_said)), false, &later, unread, true),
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
