//! What a session told only by the name its process gives reads of
//! the session it names: what every cell may, by the table the node
//! read first.

use super::*;

#[test]
fn a_session_told_only_by_what_it_names_reads_what_every_cell_may() {
    const SKIFF: &str = "changes/git.example/jsama/skiff";
    const OSPREY: &str = "changes/git.example/jsama/osprey";
    let dir = tempfile::tempdir().expect("a folder");
    let file = dir.path().join("senses.json");
    let table = json!({"open": [TERN], "fenced": [OSPREY], "unfenced": [SKIFF]}).to_string();
    fs::write(&file, table).expect("written");
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).expect("its folder shut");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("it shut");
    let declarers = [0, 65534, rustix::process::getuid().as_raw()];
    let (open, why) = Open::read(Some(&file), &declarers);
    assert_eq!(why, None, "the table is taken");
    let tray = tray();
    let mut sensing = cell(
        "AAAAAA",
        &[TERN, &format!("{SKIFF}/3"), &format!("{OSPREY}/4")],
    );
    sensing.refused.push(Refused {
        id: "sense@9".to_owned(),
        why: "a unit is a source and its parts".to_owned(),
        named: None,
    });
    tray.stand(&cells(&[("aaaaaa", sensing)]), 1_000);
    let wants = |proof: Proof| -> Vec<Value> {
        let records = tray.of("aaaaaa", "AAAAAA", 0, proof);
        records
            .iter()
            .map(|record| record["want"].clone())
            .collect()
    };
    assert_eq!(
        wants(Proof::Alone),
        ["sense@1", "sense@2", "sense@3", "sense@9"],
        "the session proved to ask reads each of its senses"
    );
    assert_eq!(
        wants(Proof::Named),
        ["sense@9"],
        "one only named reads no sense taken, until the node has read its table"
    );
    tray.opened(&open);
    assert_eq!(
        wants(Proof::Named),
        ["sense@1", "sense@9"],
        "then those of a unit open to every cell, which any session it named might sense, \
         and none of one open only to some fences"
    );
    tray.opened(&Open::shut());
    assert_eq!(
        wants(Proof::Named).len(),
        2,
        "by the table the node read first, whatever is given after"
    );
}

// A row of 10 December 2026: a session proved only by name was shown
// nothing of a unit open to some fences only, and nothing said so, so
// a wait of an hour on one read as an hour in which nothing moved.
#[test]
fn a_reader_proved_only_by_name_is_told_how_many_of_its_records_are_held_back() {
    const SKIFF: &str = "changes/git.example/jsama/skiff";
    let dir = tempfile::tempdir().expect("a folder");
    let file = dir.path().join("senses.json");
    let table = json!({"open": [TERN], "unfenced": [SKIFF]}).to_string();
    fs::write(&file, table).expect("written");
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).expect("its folder shut");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("it shut");
    let declarers = [0, 65534, rustix::process::getuid().as_raw()];
    let (open, why) = Open::read(Some(&file), &declarers);
    assert_eq!(why, None, "the table is taken");
    let tray = tray();
    tray.opened(&open);
    let sensing = cell("AAAAAA", &[TERN, &format!("{SKIFF}/3")]);
    tray.stand(&cells(&[("aaaaaa", sensing)]), 1_000);
    let read = |proof: Proof, after: u64| {
        tray.read(
            &Reader::Session("aaaaaa".to_owned(), proof),
            "AAAAAA",
            after,
        )
    };
    let named = read(Proof::Named, 0);
    assert_eq!(
        named
            .iter()
            .map(|line| line["want"].clone())
            .collect::<Vec<_>>(),
        [json!("sense@1"), Value::Null],
        "one only named is shown the unit open to every cell, then a line that is no record"
    );
    let said = named.last().expect("a line of what is held back");
    assert_eq!(
        said["held_back"],
        json!(1),
        "how many of its own are held back"
    );
    assert_eq!(said.get("seq"), None, "it carries no count to ask on past");
    assert!(
        said["why"]
            .as_str()
            .is_some_and(|why| why.contains("only by the name")),
        "and why: {said}"
    );
    let past = named[0]["seq"].as_u64().expect("a count").max(2);
    assert!(
        read(Proof::Named, past).is_empty(),
        "past every record of its own, none is held back and nothing is said"
    );
    let alone = read(Proof::Alone, 0);
    assert!(
        alone.iter().all(|line| line.get("held_back").is_none()),
        "one proved alone is shown each and told of nothing held back: {alone:?}"
    );
    assert_eq!(alone.len(), 2, "both its records");
}
