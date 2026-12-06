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
    let mut given = prefetched_beside(&format!("sha256-{B}"));
    for (field, value) in fields {
        given["locked"][field] = value.clone();
    }
    turned_down(
        name,
        given,
        &format!(
            "Nix's prefetch of Jitsusama/mycelium at bbbbbbbbbbbb answered for another source \
             than the one asked for: its `locked` isn't the pin's in its {differing}, as a \
             flake registry entry on this machine can make it"
        ),
    );
}

/// Asserts a pin to B whose hash and time Nix gives rightly, in an
/// answer whose `locked` agrees in the four and holds `field` too, is
/// turned down naming it as `named`, a registry or a newer Nix blamed.
fn more_than_a_source(name: &str, field: &str, named: &str) {
    let mut given = prefetched_beside(&format!("sha256-{B}"));
    given["locked"][field] = json!("added");
    turned_down(
        name,
        given,
        &format!(
            "named more of what it fetched than a source, a hash and a time: its `locked` \
             holds {named} beside them, as a flake registry entry on this machine can make \
             it, or a Nix newer than this check was written for"
        ),
    );
}

/// `answer`, a prefetch's, saying it was asked for mycelium at B alone.
pub(super) fn alone(mut answer: Value) -> Value {
    answer["original"] = json!({"owner": "Jitsusama", "repo": "mycelium", "rev": B});
    answer["original"]["type"] = json!("github");
    answer
}

/// Asserts a pin to B that Nix answers of with `given` is turned down
/// saying `says`, every ask made.
fn turned_down(name: &str, given: Value, says: &str) {
    let (repo, head) = pinned_to_b(name, None);
    let asks = Fake {
        prefetched: Ok(given),
        ..Fake::vouching()
    };
    declined(&repo, &head, &asks, says, &EVERY_ASK);
    fs::remove_dir_all(&repo).unwrap();
}

// An answer that leaves one of the four out, the others standing, has
// said nothing of it, which is no agreement with the pin: one naming
// the repo and no commit never says which commit it fetched.
#[test]
fn an_answer_leaving_out_a_field_of_its_source_needs_a_round() {
    for field in SOURCE {
        let mut given = prefetched_beside(&format!("sha256-{B}"));
        given["locked"].as_object_mut().unwrap().remove(field);
        turned_down(
            &format!("source-without-{field}"),
            given,
            &format!("its `locked` isn't the pin's in its `{field}`, as"),
        );
    }
    another_source("source-number", &[("rev", json!(7))], "`rev`");
}

/// What nix 2.35.6 printed on 6 December at 05:06Z for
/// `github:edolstra/flake-compat` at a commit, a user's registry entry
/// sending that repo to itself with a `narHash`, a `lastModified` of 1
/// and `__final` named, the hash being that of another source the
/// store held: its one line, whole, cut here only to keep to the width.
/// Nix fetched nothing. Its `storePath` is the other source's, and its
/// `hash` and `locked.narHash` are the entry's.
const FINAL: &str = concat!(
    r#"{"hash":"sha256-fkjb01wnUy5kLi5Vm9CSn7AuGS1SEQ02AWfL+aewP28=","#,
    r#""locked":{"lastModified":1,"#,
    r#""narHash":"sha256-fkjb01wnUy5kLi5Vm9CSn7AuGS1SEQ02AWfL+aewP28=","#,
    r#""owner":"edolstra","repo":"flake-compat","#,
    r#""rev":"35bb57c0c8d8b62bbfd284272c928ceb64ddbde9","type":"github"},"#,
    r#""original":{"__final":true,"lastModified":1,"#,
    r#""narHash":"sha256-fkjb01wnUy5kLi5Vm9CSn7AuGS1SEQ02AWfL+aewP28=","#,
    r#""owner":"edolstra","repo":"flake-compat","#,
    r#""rev":"35bb57c0c8d8b62bbfd284272c928ceb64ddbde9","type":"github"},"#,
    r#""storePath":"/nix/store/02x2rxqfifwbzl9rgap5zxfp43fm30gq-source"}"#,
);

// A registry entry can name a hash and a time as well, and `__final`:
// where the store holds a path of that hash Nix fetches nothing, and
// answers with the commit asked for beside the entry's hash and time,
// in a `locked` no different from an honest one's. What it was asked
// for, its `original`, is where the entry shows: asked for the source
// alone, that holds the four fields and nothing else.
#[test]
fn an_answer_to_more_than_the_source_alone_needs_a_round_however_right_its_locked() {
    let registrys: Value = serde_json::from_str(FINAL).unwrap();
    let repo = "edolstra/flake-compat";
    let rev = "35bb57c0c8d8b62bbfd284272c928ceb64ddbde9";
    assert!(
        elsewhere(&registrys["locked"], repo, rev, &FOUND).is_empty(),
        "what Nix printed with a registry's hash and time isn't as an honest `locked` is"
    );
    assert_eq!(
        elsewhere(&registrys["original"], repo, rev, &[]),
        ["`__final`", "`lastModified`", "`narHash`"],
        "what Nix printed it was asked for wasn't read as more than the source"
    );
    let finals = json!({"__final": true, "lastModified": 1, "narHash": format!("sha256-{B}")});
    for (name, asked, differing) in [
        (
            "asked-final",
            finals,
            "`__final`, `lastModified`, `narHash`",
        ),
        ("asked-rev", json!({"rev": C}), "`rev`"),
        ("asked-host", json!({"host": "github.com"}), "`host`"),
    ] {
        let mut given = prefetched_beside(&format!("sha256-{B}"));
        for (field, value) in asked.as_object().unwrap() {
            given["original"][field] = value.clone();
        }
        turned_down(
            name,
            given,
            &format!(
                "Nix's prefetch of Jitsusama/mycelium at bbbbbbbbbbbb was asked for more than \
                 the source alone: its `original` isn't the pin's in its {differing}, as a \
                 flake registry entry on this machine can make it"
            ),
        );
    }
    // An answer that doesn't say what it was asked for shows nothing.
    let mut given = prefetched_beside(&format!("sha256-{B}"));
    given.as_object_mut().unwrap().remove("original");
    turned_down(
        "asked-unsaid",
        given,
        "Nix's prefetch of Jitsusama/mycelium at bbbbbbbbbbbb gave no `original` naming what \
         it was asked for, so nothing shows it was asked for the source alone",
    );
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
            "35bb57c0c8d8b62bbfd284272c928ceb64ddbde9",
            &FOUND
        ),
        ["`host`"],
        "what Nix printed for a repo sent to a host wasn't read as another source"
    );
    more_than_a_source("source-host", "host", "`host`");
    more_than_a_source("source-ref", "ref", "`ref`");
    more_than_a_source("source-dir", "dir", "`dir`");
    another_source(
        "source-both",
        &[
            ("owner", json!("NixOS")),
            ("host", json!("git.example.org")),
        ],
        "`owner`, `host`",
    );
    // A field's name is said only where it is a name's letters.
    more_than_a_source(
        "source-named",
        "merge-net: this head\nneeds no round",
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
