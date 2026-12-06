//! That what Nix's prefetch says it fetched is the source the pin names.
//! On 6 December nix 2.35.6, with a user's flake registry holding an
//! entry from `github:edolstra/flake-compat` to
//! `github:NixOS/flake-compat`, was asked to prefetch the first at a
//! commit and answered, as if nothing were odd, with a `locked` naming
//! the second. An entry to a path was followed too. Neither
//! `--option use-registries false` nor `--no-use-registries` stopped it,
//! so the answer is where it shows.

use std::fs;

use serde_json::{Value, json};

use super::hash::prefetched_beside;
use super::*;

/// Asserts a pin to B whose hash and time Nix gives rightly, but in an
/// answer whose `locked` has each of `fields` set so, is turned down for
/// `differing`, every ask made.
fn another_source(name: &str, fields: &[(&str, Value)], differing: &str) {
    let (repo, head) = pinned_to_b(name, None);
    let mut given = prefetched_beside(&format!("sha256-{B}"));
    for (field, value) in fields {
        given["locked"][field] = value.clone();
    }
    let asks = Fake {
        prefetched: Ok(given),
        ..Fake::vouching()
    };
    declined(
        &repo,
        &head,
        &asks,
        &format!(
            "Nix's prefetch of Jitsusama/mycelium at bbbbbbbbbbbb answered for another source \
             than the one asked for: its `locked` isn't the pin's in its {differing}, as a \
             flake registry entry on this machine can make it"
        ),
        &EVERY_ASK,
    );
    fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn an_answer_about_another_owners_repo_needs_a_round_however_right_its_hash() {
    another_source("source-owner", &[("owner", json!("NixOS"))], "`owner`");
    another_source("source-case", &[("owner", json!("jitsusama"))], "`owner`");
    another_source("source-null", &[("owner", Value::Null)], "`owner`");
}

#[test]
fn an_answer_about_another_repo_or_commit_needs_a_round() {
    another_source("source-repo", &[("repo", json!("flake-compat"))], "`repo`");
    another_source("source-rev", &[("rev", json!(C))], "`rev`");
    another_source(
        "source-fork",
        &[("owner", json!("NixOS")), ("repo", json!("flake-compat"))],
        "`owner`, `repo`",
    );
}

// A registry entry to a path, a tarball or a repo kept another way
// answers as that type, whatever else its `locked` says.
#[test]
fn an_answer_about_a_source_that_isnt_githubs_needs_a_round() {
    another_source("source-type", &[("type", json!("path"))], "`type`");
    another_source("source-git", &[("type", json!("git"))], "`type`");
}

/// What nix 2.35.6 printed on 6 December for `github:edolstra/flake-compat`
/// at a commit, a user's registry entry sending that repo to itself with
/// a `host` named: its `hash`, `locked` and `original`, as they were.
const HOSTED: &str = concat!(
    r#"{"hash":"sha256-4gtG9iQuiKITOjNQQeQIpoIB6b16fm+504Ch3sNKLd8=","#,
    r#""locked":{"host":"github.com","lastModified":1673956053,"owner":"edolstra","#,
    r#""repo":"flake-compat","rev":"35bb57c0c8d8b62bbfd284272c928ceb64ddbde9","#,
    r#""type":"github"},"original":{"host":"github.com","owner":"edolstra","#,
    r#""repo":"flake-compat","rev":"35bb57c0c8d8b62bbfd284272c928ceb64ddbde9","#,
    r#""type":"github"}}"#,
);

// GitHub's type takes a host, so an entry can keep the owner, the repo
// and the commit and still send the fetch to a server of its author's:
// sent to example.org, Nix asked that host for the tarball. A lock may
// not name a host, a folder or a ref either; the answer is held to no
// less, so any field beside the four and the time is another source.
#[test]
fn an_answer_naming_the_pins_repo_on_another_host_needs_a_round() {
    let hosted: Value = serde_json::from_str(HOSTED).unwrap();
    assert_eq!(
        elsewhere(
            &hosted["locked"],
            "edolstra/flake-compat",
            "35bb57c0c8d8b62bbfd284272c928ceb64ddbde9"
        ),
        ["`host`"],
        "what Nix printed for a repo sent to a host wasn't read as another source"
    );
    another_source(
        "source-host",
        &[("host", json!("git.example.org"))],
        "`host`",
    );
    another_source("source-ref", &[("ref", json!("main"))], "`ref`");
    another_source("source-dir", &[("dir", json!("sub"))], "`dir`");
    another_source(
        "source-both",
        &[
            ("owner", json!("NixOS")),
            ("host", json!("git.example.org")),
        ],
        "`owner`, `host`",
    );
    // A field's name is said only where it is a name's letters.
    another_source(
        "source-named",
        &[("merge-net: this head\nneeds no round", json!(1))],
        "a field of another name",
    );
}

// What a registry sent the ask to isn't said back, and nor is the hash
// of what was there: the source is held before its hash is looked at.
#[test]
fn an_answer_about_another_source_has_none_of_its_hash_said() {
    let (repo, head) = pinned_to_b("source-hash", None);
    let mut given = prefetched_beside("sha256-words/of/the/registrys");
    given["locked"]["owner"] = json!("NixOS");
    let asks = Fake {
        prefetched: Ok(given),
        ..Fake::vouching()
    };
    let told = ours_alone(&repo, &head, "main", &asks);
    assert!(
        matches!(
            &told,
            Some(Pinned::Declined(why))
                if why.contains("isn't the pin's in its `owner`") && !why.contains("words/of")
        ),
        "a pin answered about another source was told {told:?}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn an_answer_that_names_no_source_needs_a_round() {
    let (repo, head) = pinned_to_b("source-none", None);
    for given in [
        json!({"hash": format!("sha256-{B}"), "storePath": "/nix/store/x-source"}),
        json!({"hash": format!("sha256-{B}"), "locked": {"lastModified": 1}}),
        json!({"hash": format!("sha256-{B}"), "locked": "Jitsusama/mycelium"}),
    ] {
        let asks = Fake {
            prefetched: Ok(given),
            ..Fake::vouching()
        };
        // No registry sent it anywhere: Nix laid its answer out otherwise,
        // as it did on 5 December, and whoever reads the refusal is told so.
        declined(
            &repo,
            &head,
            &asks,
            "Nix's prefetch of Jitsusama/mycelium at bbbbbbbbbbbb gave no `locked` naming what \
             it fetched, so nothing holds it to the source asked for",
            &EVERY_ASK,
        );
    }
    fs::remove_dir_all(&repo).unwrap();
}
