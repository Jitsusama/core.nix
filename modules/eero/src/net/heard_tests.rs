//! How net's record is heard where it can't be read as net's: a folder
//! in its place, a record of another schema or none, concerns not net's,
//! and one gone mid-look; and net's own golden record, read as net's.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::{Read, heard};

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
        Some("it names no schema, where net's is net.network/1"),
        "a record naming no schema isn't said as such"
    );
    assert_eq!(
        refused(
            "later.json",
            &json!({"schema": "net.network/2", "concerns": concerns}),
        )
        .as_deref(),
        Some("it names its schema \"net.network/2\", where net's is net.network/1"),
        "a later net's record isn't told from a stray file"
    );
}

#[test]
fn a_schema_not_nets_is_quoted_cut_short_and_on_one_line() {
    let long = format!("net.network/2\n{}", "x".repeat(100));
    let why = refused("long.json", &json!({"schema": long, "concerns": []})).unwrap_or_default();
    assert!(
        !why.contains('\n') && why.len() < 120 && why.contains("cut short"),
        "a record's schema wrote a line of its own choosing: {why:?}"
    );
}

#[test]
fn concerns_that_arent_kinds_and_words_are_refused() {
    let cases = [
        json!({"schema": "net.network/1"}),
        json!({"schema": "net.network/1", "concerns": {"kind": "lost"}}),
        json!({"schema": "net.network/1", "concerns": [{"kind": "lost"}]}),
        json!({"schema": "net.network/1", "concerns": [{"kind": 1, "says": "The modem"}]}),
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
fn nets_own_golden_record_is_heard_as_nets() {
    let golden = Path::new(env!("CARGO_MANIFEST_DIR")).join("../net/tests/network.json");
    let (net, read) = heard(&golden, false, true);
    assert_eq!(read, Read::Whole, "net's own record isn't read as net's");
    assert!(
        !net.quiet && net.worst.is_some(),
        "net's own record reads as quiet or finding nothing: {net:?}"
    );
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
