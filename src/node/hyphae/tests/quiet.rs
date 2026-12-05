//! What a record never says though the store wrote it: a word of a
//! README shaped like a token, which the document is kept for when it
//! is asked for, and a folder or a file named as one.

use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::super::Hyphae;
use super::{KESTRL, README, indexed, write};

// A README holding a token is kept when it is asked for, and its
// record is listed to every reader and sent with each answer, kept ones
// among them: the record handed over what the document was kept for.
#[test]
fn a_readmes_word_shaped_like_a_token_is_said_by_no_record() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    // Built here, so no line pushed reads as a secret.
    let minted = format!("ghp_{}", "a1B2c3".repeat(6));
    let keyed = format!("AKIA{}", "A1B2".repeat(4));
    write(
        store,
        "QEST-20261116-TITLED/README.md",
        &format!("---\nstatus: active\n---\n# Push With {minted} to the Forge\n"),
    );
    write(
        store,
        "QEST-20261116-ADDRSD/README.md",
        "# Fetch From https://kestrel:hunter2hunter2@forge.example/nest\n",
    );
    write(
        store,
        "QEST-20261116-WORDED/README.md",
        &format!(
            "---\nstatus: {minted}\npriority: {keyed}\nparent: {minted}\n---\n# Its Words Are Tokens\n"
        ),
    );
    write(store, &format!("{KESTRL}/README.md"), README);
    let records = indexed(store);
    let titled = &records["hypha:QEST-20261116-TITLED"];
    assert_eq!(
        (&titled["title"], &titled["status"]),
        (&Value::Null, &json!("active")),
        "a title holding a token says nothing, and its other words stand: {titled}"
    );
    assert_eq!(
        records["hypha:QEST-20261116-ADDRSD"]["title"],
        Value::Null,
        "nor one holding an address with its password"
    );
    let worded = &records["hypha:QEST-20261116-WORDED"];
    assert_eq!(
        (
            &worded["title"],
            &worded["status"],
            &worded["priority"],
            &worded["parent"]
        ),
        (
            &json!("Its Words Are Tokens"),
            &Value::Null,
            &Value::Null,
            &Value::Null
        ),
        "a plain word that is a token says nothing either: {worded}"
    );
    let said = serde_json::to_string(&records).expect("the records as they are sent");
    assert!(
        !said.contains(&minted) && !said.contains(&keyed) && !said.contains("hunter2"),
        "no record carries one"
    );
    let kestrel = &records[&format!("hypha:{KESTRL}")];
    assert_eq!(
        (&kestrel["title"], &kestrel["parent"]),
        (
            &json!("Teach Kestrel to Hover"),
            &json!("QEST-20261101-OSPREY")
        ),
        "and what names no token is said as it was: {kestrel}"
    );
}

// The title was judged once it was cut to its hundred and twenty
// characters, so a token the cut fell in was said as far as the cut:
// of a web address, its password whole.
#[test]
fn a_token_the_titles_cut_falls_in_is_said_by_no_record() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    // Ninety characters, so the cut falls thirty into what follows.
    let words = "Hover ".repeat(15);
    // Built here, so no line pushed reads as a secret.
    let minted = format!("ghp_{}", "a1B2c3".repeat(6));
    write(
        store,
        "QEST-20261116-ADDRSD/README.md",
        &format!("# {words}https://kestrel:hunter2hunter2@forge.example/nest\n"),
    );
    write(
        store,
        "QEST-20261116-MINTED/README.md",
        &format!("# {words}{minted} for the Forge\n"),
    );
    let records = indexed(store);
    for id in ["QEST-20261116-ADDRSD", "QEST-20261116-MINTED"] {
        assert_eq!(
            records[&format!("hypha:{id}")]["title"],
            Value::Null,
            "a heading is judged whole, before it is cut: {id}"
        );
    }
    let said = serde_json::to_string(&records).expect("the records as they are sent");
    assert!(
        !said.contains("hunter2") && !said.contains("ghp_"),
        "and no part of either is said: {said}"
    );
}

// The shapes were drawn for a document's body, where one read wrongly
// keeps one file; on a title it leaves a quest with none in every
// list, which read as a README with no heading and was said nowhere.
#[test]
fn a_plain_title_is_said_and_one_left_unsaid_is_named_in_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    for (id, title) in [
        (
            "QEST-20261116-COMMIT",
            "Revert 0123456789abcdef0123456789abcdef01234567",
        ),
        ("QEST-20261116-NEARLY", "Basic Characterization of a Hover"),
        (
            "QEST-20261116-BASICS",
            "Basic Internationalization for the CLI",
        ),
        (
            "QEST-20261116-SKLEAR",
            "Port sk-learn-pipeline-migration-plan",
        ),
    ] {
        write(store, &format!("{id}/README.md"), &format!("# {title}\n"));
    }
    let hyphae = Hyphae::at(Some(store.to_owned()));
    hyphae.ready(Instant::now());
    let records = hyphae.records();
    let title = |id: &str| records[&format!("hypha:{id}")].value()["title"].clone();
    assert_eq!(
        (title("QEST-20261116-COMMIT"), title("QEST-20261116-NEARLY")),
        (
            json!("Revert 0123456789abcdef0123456789abcdef01234567"),
            json!("Basic Characterization of a Hover")
        ),
        "a commit's id and a word short of a header's twenty are said"
    );
    assert_eq!(
        (title("QEST-20261116-BASICS"), title("QEST-20261116-SKLEAR")),
        (Value::Null, Value::Null),
        "a title that reads as a header or a key is left unsaid, as its README is kept"
    );
    let line = "mycelium: a quest's README says a word shaped like a token, which its record \
                leaves unsaid: QEST-20261116-BASICS's title (what a request's header carries), \
                QEST-20261116-SKLEAR's title (a token told by how it opens)";
    assert_eq!(
        crate::lines::said(),
        [line],
        "the log says which quests' which words, and each shape"
    );
    // A README is read again only once it changes, so it is said once.
    hyphae.ready(Instant::now() + Duration::from_secs(2));
    assert_eq!(crate::lines::said(), [line], "and not at each look");
}

// A record's id and its documents' names are the store's words too.
#[test]
fn a_folder_or_a_file_named_as_a_token_is_no_quest_and_no_document() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    // Built here, so no line pushed reads as a secret.
    let minted = format!("ghp_{}", "a1B2c3".repeat(6));
    write(
        store,
        &format!("{minted}/README.md"),
        "# Named as a Token\n",
    );
    write(store, &format!("{KESTRL}/README.md"), README);
    write(store, &format!("{KESTRL}/plans/{minted}.md"), "- [ ] one\n");
    write(
        store,
        &format!("{KESTRL}/plans/PLAN-20261116-HOVERS.md"),
        "- [ ] lift\n",
    );
    let records = indexed(store);
    let held: Vec<&String> = records.keys().collect();
    assert_eq!(held, [&format!("hypha:{KESTRL}")], "the folder is no quest");
    let named: Vec<&str> = records[&format!("hypha:{KESTRL}")]["documents"]
        .as_array()
        .expect("its documents")
        .iter()
        .filter_map(|document| document["name"].as_str())
        .collect();
    assert_eq!(
        named,
        ["README.md", "plans/PLAN-20261116-HOVERS.md"],
        "and the file is no document"
    );
}
