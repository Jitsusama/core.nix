//! The cases of a row that says its act takes a word (`takes`): read
//! as an act where it names the hosts an https address may be on,
//! and run for no ask, its asker told what mends it, where it names
//! none or what is no host's name.

use serde_json::json;

use super::tests::{declarers, declaring};
use super::{TELLS, asked};

// Cloud machines are to have the same access as the person's own. A
// session on one reads a signed-in page through the person's own
// machine, which holds the sign-in. An act took nothing of its
// asker's, so no act could be told which page: a row now says the
// one word its act takes, and stays an act.
#[test]
fn a_row_that_says_the_word_its_act_takes_is_read_as_an_act() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = declaring(
        folder.path(),
        &json!({"reads-a-page": {
            "runs": ["/bin/true"],
            "takes": {"https": ["pages.example", "docs.pages.example", "a-1.example"]},
        }}),
    );
    let act = asked(&file, "reads-a-page", &declarers(), "kestrel");
    assert_eq!(
        act.map(|act| act.runs),
        Ok(vec!["/bin/true".to_owned()]),
        "a row naming the hosts its word may be on is an act, its words those it declares"
    );
}

// A row that says the key and names no host by it would take any
// word, or none, if the key were read past: the reverse of what
// whoever wrote it meant. It runs for no ask, and says so.
#[test]
fn a_row_whose_takes_names_no_host_runs_for_no_ask_and_says_what_mends_it() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    for (takes, case) in [
        (json!({"https": []}), "none named"),
        (json!({}), "no kind of word named"),
        (json!("https"), "a word in the list's place"),
        (json!({"http": ["pages.example"]}), "a kind no row names"),
        (
            json!({"https": ["pages.example"], "http": ["pages.example"]}),
            "a second kind beside it",
        ),
        (json!({"https": "pages.example"}), "a host that is no list"),
        (
            json!({"https": ["pages.example", "Pages.Example"]}),
            "a host in capitals among them",
        ),
        (json!({"https": ["pages.example/docs"]}), "a path with it"),
        (json!({"https": ["pages.example:8443"]}), "a port with it"),
        (json!({"https": ["someone@pages.example"]}), "an account"),
        (json!({"https": ["https://pages.example"]}), "an address"),
        (json!({"https": [""]}), "a host of no letters"),
        (
            json!({"https": [".pages.example"]}),
            "one opening with a dot",
        ),
        (json!({"https": ["pages..example"]}), "two dots together"),
        (json!({"https": ["pages.example-"]}), "one ending in a dash"),
        (json!({"https": ["a".repeat(254)]}), "one of 254 letters"),
        (json!({"https": [7]}), "a number"),
    ] {
        let file = declaring(
            folder.path(),
            &json!({"reads-a-page": {"runs": ["/bin/true"], "takes": takes}}),
        );
        assert_eq!(
            asked(&file, "reads-a-page", &declarers(), "kestrel"),
            Err(format!(
                "kestrel's act reads-a-page names the hosts its word may be on, and what \
                 it names is none or no host's name, so it is run for no ask. What mends \
                 it is its declaration naming each host in small letters, digits, dots \
                 and dashes, or leaving \"takes\" out, in kestrel's configuration, which \
                 is for whoever keeps kestrel to bring about. No ask runs reads-a-page \
                 there until then: {TELLS}"
            )),
            "{case}"
        );
    }
    let longest = declaring(
        folder.path(),
        &json!({"reads-a-page": {"runs": ["/bin/true"], "takes": {"https": ["a".repeat(253)]}}}),
    );
    assert!(
        asked(&longest, "reads-a-page", &declarers(), "kestrel").is_ok(),
        "a host of 253 letters, the longest a name may be, is one"
    );
}

// The line a row left out for a stray key leaves names every key a
// row may hold, so whoever declared it reads which they are.
#[test]
fn a_row_left_out_for_a_key_no_row_holds_is_told_takes_among_those_one_may() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = declaring(
        folder.path(),
        &json!({"frees": {"runs": ["/bin/true"], "took": {"https": ["pages.example"]}}}),
    );
    let why = asked(&file, "frees", &declarers(), "kestrel").expect_err("its row is unread");
    assert!(
        why.contains(
            "its row holds the key \"took\", and a row holds \"runs\", \"does\", \
             \"apart_s\", \"hyphae\", \"takes\", \"hands\", \"typed_within_s\", \
             \"most_a_line\" and \"beside\" and no other"
        ),
        "{why}"
    );
}
