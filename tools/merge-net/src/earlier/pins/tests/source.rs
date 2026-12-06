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

// A registry entry to a path, a tarball or another host answers as that
// type, whatever else its `locked` says.
#[test]
fn an_answer_about_a_source_that_isnt_githubs_needs_a_round() {
    another_source("source-type", &[("type", json!("path"))], "`type`");
    another_source("source-git", &[("type", json!("git"))], "`type`");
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
        declined(
            &repo,
            &head,
            &asks,
            "its `locked` isn't the pin's in its `type`, `owner`, `repo`, `rev`",
            &EVERY_ASK,
        );
    }
    fs::remove_dir_all(&repo).unwrap();
}
