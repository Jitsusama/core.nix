//! How net's record is heard where it can't be read as net's: a folder
//! in its place, a record of another schema, and one gone mid-look.

use std::path::PathBuf;

use super::heard;

/// A path of the test's own named `name`, nothing at it yet.
fn place(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("eero-heard-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("the test's folder is made");
    folder.join(name)
}

#[test]
fn a_folder_where_the_record_should_be_is_quiet_and_says_why() {
    let record = place("folder.json");
    std::fs::create_dir_all(&record).expect("a folder takes the record's place");
    let (net, why) = heard(&record, false, true);
    assert!(
        net.quiet,
        "a record that can't be read reads as the all-clear"
    );
    assert!(why.is_some(), "why the record can't be read isn't said");
}

#[test]
fn a_record_of_another_schema_is_quiet_rather_than_all_clear() {
    let record = place("schema.json");
    let concerns = serde_json::json!({"concerns": [{"kind": "lost", "says": "The modem"}]});
    std::fs::write(&record, concerns.to_string()).expect("the record is written");
    let (net, why) = heard(&record, false, true);
    assert!(net.quiet, "a record not net's reads as net's: {net:?}");
    assert_eq!(
        why.as_deref(),
        Some("it isn't a net.network/1 record"),
        "a record not net's isn't said as such"
    );
}

#[test]
fn a_record_gone_since_the_look_glanced_at_it_is_quiet() {
    let record = place("gone.json");
    let (net, why) = heard(&record, false, true);
    assert!(
        net.quiet,
        "a record gone between the glance and the read isn't quiet"
    );
    assert_eq!(why, None, "a gone record is said as unreadable");
    let (net, _) = heard(&record, false, false);
    assert!(!net.quiet, "a record never there reads as a net gone quiet");
}
