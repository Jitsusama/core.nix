//! What a record never says though the README wrote it: a word shaped
//! like a token, which the document is kept for when it is asked for.

use serde_json::{Value, json};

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
