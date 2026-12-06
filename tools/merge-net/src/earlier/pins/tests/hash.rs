//! Where Nix's prefetch gives the hash a pin's lock is held to, and that
//! the pin is told which was read. A file of its own, so the cases
//! beside it stay short of a long file.

use std::fs;

use serde_json::{Value, json};

use super::*;

/// What `nix flake prefetch --json` printed for mycelium on 6 December,
/// as nix 2.35.6 lays it out, with the test's commit and `hash`: the
/// hash at the top, beside a `locked` that names none.
fn prefetched_beside(hash: &str) -> Value {
    json!({
        "hash": hash,
        "locked": {"lastModified": 1, "owner": "Jitsusama", "repo": "mycelium", "rev": B,
            "type": "github"},
        "original": {"owner": "Jitsusama", "repo": "mycelium", "rev": B, "type": "github"},
        "storePath": "/nix/store/w11valb8fix60v5hmb2c1anq42l220r5-source"
    })
}

// On 5 December `ready` twice turned down a lock whose hash was right:
// nix 2.35.6 gave the hash beside `locked`, where nothing looked.
#[test]
fn a_pin_whose_hash_nix_gives_beside_its_lock_needs_no_round() {
    let (repo, head) = pinned_to_b("hash-beside", None);
    let asks = Fake {
        prefetched: Ok(prefetched_beside(&format!("sha256-{B}"))),
        ..Fake::vouching()
    };
    let told = ours_alone(&repo, &head, "main", &asks);
    assert!(
        matches!(&told, Some(Pinned::Alone(said)) if said.contains("gave as its `hash`")),
        "a pin whose hash Nix gave beside its lock, the lock's own, was told {told:?}"
    );
    assert_eq!(asks.asked(), EVERY_ASK, "it didn't ask each in turn");
    // A prefetch that names the hash in its lock is read there, as before.
    let told = ours_alone(&repo, &head, "main", &Fake::vouching());
    assert!(
        matches!(
            &told,
            Some(Pinned::Alone(said)) if said.contains("gave as its `locked.narHash`")
        ),
        "a pin whose hash Nix gave in its lock wasn't told so: {told:?}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_hash_nix_gives_beside_its_lock_that_isnt_the_pins_needs_a_round() {
    let (repo, head) = pinned_to_b("hash-beside-other", None);
    let other = Fake {
        prefetched: Ok(prefetched_beside("sha256-other")),
        ..Fake::vouching()
    };
    declined(
        &repo,
        &head,
        &other,
        "its narHash for Jitsusama/mycelium at bbbbbbbbbbbb isn't what Nix makes of that \
         commit, which its prefetch gave as its `hash`",
        &EVERY_ASK,
    );
    // The hash in its lock is the one read where Nix gives both, so one
    // beside it that agrees with the pin doesn't speak over it.
    let mut both = prefetched_beside(&format!("sha256-{B}"));
    both["locked"]["narHash"] = json!("sha256-other");
    let both = Fake {
        prefetched: Ok(both),
        ..Fake::vouching()
    };
    declined(
        &repo,
        &head,
        &both,
        "which its prefetch gave as its `locked.narHash`",
        &EVERY_ASK,
    );
    fs::remove_dir_all(&repo).unwrap();
}
