//! What the config check refuses of the words a machine declares for
//! its account: a class's name, the name of a kind of the store's
//! holders, and who makes each and what it's for. The account says
//! them beside its bytes, and the disk-account daemon's records tell
//! them to a page, but tell a word that holds a `/` as nothing, since
//! a path holds one. So a word with one is refused where a machine
//! declares it, with the reason, and never lost on its way to a page
//! with nothing saying so.

use crate::config::with_account;
use disk_guard::config::Config;

/// A config whose account declares the class `a` with `words` beside
/// its root.
fn class_saying(words: &str) -> String {
    with_account(&format!(
        r#"{{"classes": {{"a": {{"roots": ["/a"], {words}}}}}}}"#
    ))
}

/// A config whose account declares the store's kind `a` with `words`
/// beside its link.
fn kind_saying(words: &str) -> String {
    with_account(&format!(
        r#"{{"store": {{"holders": {{"a": {{"links": ["/result$"], {words}}}}}}}}}"#
    ))
}

#[test]
fn a_declared_word_that_holds_a_slash_is_refused_naming_it_and_why() {
    let class = r#"the class "a""#;
    let kind = r#"the store's holder "a""#;
    for (config, word, what) in [
        (
            with_account(r#"{"classes": {"CI/CD caches": {"roots": ["/a"]}}}"#),
            "CI/CD caches",
            "the name of a class of the account".to_owned(),
        ),
        (
            class_saying(r#""made_by": "npm/pnpm""#),
            "npm/pnpm",
            format!("who makes {class}"),
        ),
        (
            class_saying(r#""for": "read/write caches""#),
            "read/write caches",
            format!("what {class} is for"),
        ),
        (
            with_account(r#"{"store": {"holders": {"old/new": {"links": ["/result$"]}}}}"#),
            "old/new",
            "the name of a kind of the store's holders".to_owned(),
        ),
        (
            kind_saying(r#""made_by": "nix/home""#),
            "nix/home",
            format!("who makes {kind}"),
        ),
        (
            kind_saying(r#""for": "roll/back""#),
            "roll/back",
            format!("what {kind} is for"),
        ),
    ] {
        let refused = Config::parse(&config).expect_err("a declared word that holds a slash");
        let word = format!("{word:?}");
        for part in [what.as_str(), word.as_str(), "holds a `/`", "as nothing"] {
            assert!(
                refused.contains(part),
                "the refusal of {word} doesn't say {part}: {refused}"
            );
        }
    }
}

// The words core declares hold apostrophes, commas and backticks, and
// a kind's links are patterns over paths: none of those is a word a
// record tells, or holds a `/` a record would drop.
#[test]
fn a_declared_word_with_no_slash_is_taken_whatever_else_it_holds() {
    let class = class_saying(
        r#""made_by": "root's `nix profile` and `nix-env`", "for": "a home, kept: all of it""#,
    );
    let taken = Config::parse(&class).expect("a class's words with no slash are taken");
    let said = &taken.account.classes["a"];
    assert_eq!(
        (said.made_by.as_str(), said.what_for.as_str()),
        (
            "root's `nix profile` and `nix-env`",
            "a home, kept: all of it"
        ),
        "a class's words are read as declared"
    );
    let kind = kind_saying(r#""made_by": "a switch, and the boot", "for": "the system's own""#);
    let taken = Config::parse(&kind).expect("a kind's words with no slash are taken");
    let said = &taken.account.store.holders["a"];
    assert_eq!(
        (said.made_by.as_str(), said.what_for.as_str()),
        ("a switch, and the boot", "the system's own"),
        "a kind's words are read as declared, beside links that are paths"
    );
    // The names core declares hold an apostrophe and spaces, and a
    // rule over a name alone reads none of the words above.
    let named = with_account(
        r#"{"classes": {"agents' work trees": {"roots": ["/a"]}},
            "store": {"holders": {"the system running and booted": {"links": ["/result$"]}}}}"#,
    );
    let taken = Config::parse(&named).expect("names with no slash are taken");
    assert!(
        taken.account.classes.contains_key("agents' work trees")
            && taken
                .account
                .store
                .holders
                .contains_key("the system running and booted"),
        "a class's and a kind's names are read as declared"
    );
}

// A class's part is a word a reader sums the classes by, knowing none
// of their paths: one word of the letters a to z, or none.
#[test]
fn a_class_s_part_is_one_word_of_small_letters_or_refused_naming_it() {
    let taken = Config::parse(&class_saying(r#""part": "trees""#)).expect("a part of one word");
    assert_eq!(taken.account.classes["a"].part, "trees", "as declared");
    let unsaid = Config::parse(&class_saying(r#""for": "showing""#)).expect("a class of no part");
    assert_eq!(
        unsaid.account.classes["a"].part, "",
        "none where none is declared"
    );
    for word in ["Trees", "work trees", "trees/kept", "tree-1", "tr\u{e9}es"] {
        let config = class_saying(&format!(r#""part": "{word}""#));
        let refused = Config::parse(&config).expect_err("a part that is no such word");
        let named = format!("{word:?}");
        for said in [r#"the part of the class "a""#, named.as_str(), "a to z"] {
            assert!(
                refused.contains(said),
                "the refusal of {word} doesn't say {said}: {refused}"
            );
        }
    }
}
