//! Where Nix's prefetch gives the hash a pin's lock is held to, that the
//! pin is told which was read, and what counts as a hash or a time on
//! either side. A file of its own, so the cases beside it stay short of
//! a long file.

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
    assert!(
        matches!(
            &told,
            Some(Pinned::Alone(said)) if said.contains("fetched afresh with a cache of its own")
        ),
        "a pin vouched wasn't told its hash was held to a fetch with a cache of its own, \
         which is what an `Asks` is held to give and `Live` refuses to give otherwise: {told:?}"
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
    // One given in both places, the same, is told as both.
    let mut both = prefetched_beside(&format!("sha256-{B}"));
    both["locked"]["narHash"] = json!(format!("sha256-{B}"));
    let both = Fake {
        prefetched: Ok(both),
        ..Fake::vouching()
    };
    let told = ours_alone(&repo, &head, "main", &both);
    assert!(
        matches!(
            &told,
            Some(Pinned::Alone(said)) if said.contains("gave as its `locked.narHash` and `hash`")
        ),
        "a pin whose hash Nix gave in both places wasn't told so: {told:?}"
    );
    // A `locked.narHash` that is no hash is none given, so the one
    // beside it is read.
    let mut null = prefetched_beside(&format!("sha256-{B}"));
    null["locked"]["narHash"] = Value::Null;
    let null = Fake {
        prefetched: Ok(null),
        ..Fake::vouching()
    };
    let told = ours_alone(&repo, &head, "main", &null);
    assert!(
        matches!(&told, Some(Pinned::Alone(said)) if said.contains("gave as its `hash`")),
        "a null in Nix's lock kept the hash beside it from being read: {told:?}"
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
        &format!(
            "its narHash for Jitsusama/mycelium at bbbbbbbbbbbb, sha256-{B}, isn't what Nix \
             makes of that commit fetched afresh with a cache of its own, sha256-other, which \
             its prefetch gave as its `hash`"
        ),
        &EVERY_ASK,
    );
    fs::remove_dir_all(&repo).unwrap();
}

// Nix saying two hashes of one fetch that differ contradicts itself,
// which is when a round is wanted, whichever of them is the pin's.
#[test]
fn two_hashes_of_nixs_that_differ_need_a_round_whichever_is_the_pins() {
    let (repo, head) = pinned_to_b("hash-two", None);
    for (locked, beside) in [
        ("sha256-other".to_owned(), format!("sha256-{B}")),
        (format!("sha256-{B}"), "sha256-other".to_owned()),
    ] {
        let mut both = prefetched_beside(&beside);
        both["locked"]["narHash"] = json!(locked);
        let both = Fake {
            prefetched: Ok(both),
            ..Fake::vouching()
        };
        declined(
            &repo,
            &head,
            &both,
            &format!(
                "gave two hashes that differ, {locked} as its `locked.narHash` and {beside} as \
                 its `hash`"
            ),
            &EVERY_ASK,
        );
    }
    fs::remove_dir_all(&repo).unwrap();
}

// A lock that names no hash is held to nothing, so Nix would take
// whatever source it holds for it, however right the commit and time.
// Nothing need be asked to know it.
#[test]
fn a_lock_naming_no_hash_needs_a_round_whatever_nix_gives() {
    for (name, mine) in [
        ("hash-none", None),
        ("hash-empty", Some(json!(""))),
        ("hash-null", Some(Value::Null)),
    ] {
        let mut after = lock(B, "n");
        let locked = after["nodes"]["mycelium"]["locked"]
            .as_object_mut()
            .unwrap();
        match &mine {
            Some(mine) => locked.insert("narHash".to_owned(), mine.clone()),
            None => locked.remove("narHash"),
        };
        let (repo, head) = pinned(name, &after, None);
        // What Nix gives when it echoes such a lock's own word back.
        let echoed = mine.clone().unwrap_or_else(|| json!(format!("sha256-{B}")));
        for prefetched in [
            prefetched_beside(&format!("sha256-{B}")),
            json!({"locked": lock(B, "n")["nodes"]["mycelium"]["locked"]}),
            json!({"hash": echoed, "locked": {"lastModified": 1}}),
            json!({"locked": {"lastModified": 1}}),
        ] {
            let asks = Fake {
                prefetched: Ok(prefetched),
                ..Fake::vouching()
            };
            declined(&repo, &head, &asks, "names no narHash", &[]);
        }
        fs::remove_dir_all(&repo).unwrap();
    }
}

/// What `nix flake prefetch --json` printed for mycelium at 6969538b on
/// 6 December at 02:01Z, nix 2.35.6: its one line, whole and as it was,
/// cut here only to keep to the width.
const CAPTURED: &str = concat!(
    r#"{"hash":"sha256-FYvZPSFf0dmiifg9jk9diufgXNa08FAfMWAqzoMEKz0=","#,
    r#""locked":{"lastModified":1796509677,"owner":"Jitsusama","repo":"mycelium","#,
    r#""rev":"6969538b9e08fc8ddd5cd9839f6b98756fe88ec5","type":"github"},"#,
    r#""original":{"owner":"Jitsusama","repo":"mycelium","#,
    r#""rev":"6969538b9e08fc8ddd5cd9839f6b98756fe88ec5","type":"github"},"#,
    r#""storePath":"/nix/store/w11valb8fix60v5hmb2c1anq42l220r5-source"}"#,
);

// The lock `ready` turned down on 5 December, held to what Nix said of
// its commit, not to a copy of its shape: the lock's hash and time are
// the ones flake.lock had for mycelium then.
#[test]
fn the_lock_turned_down_on_5_december_is_held_to_what_nix_printed() {
    let mut after = lock(B, "n");
    let mine = &mut after["nodes"]["mycelium"]["locked"];
    mine["narHash"] = json!("sha256-FYvZPSFf0dmiifg9jk9diufgXNa08FAfMWAqzoMEKz0=");
    mine["lastModified"] = json!(1_796_509_677);
    let (repo, head) = pinned("hash-captured", &after, None);
    let asks = Fake {
        prefetched: Ok(serde_json::from_str(CAPTURED).unwrap()),
        ..Fake::vouching()
    };
    let told = ours_alone(&repo, &head, "main", &asks);
    assert!(
        matches!(&told, Some(Pinned::Alone(said)) if said.contains("gave as its `hash`")),
        "the lock of 5 December, against what Nix printed for it, was told {told:?}"
    );
    // The commit Nix printed isn't the one the case's lock pins: nothing
    // holds the two together yet, which this case doesn't speak for.
    // A second later is another time, so the time is read from it too.
    after["nodes"]["mycelium"]["locked"]["lastModified"] = json!(1_796_509_678);
    let (later, head) = pinned("hash-captured-later", &after, None);
    let asks = Fake {
        prefetched: Ok(serde_json::from_str(CAPTURED).unwrap()),
        ..Fake::vouching()
    };
    declined(
        &later,
        &head,
        &asks,
        "its lastModified for Jitsusama/mycelium at bbbbbbbbbbbb, 1796509678, isn't what Nix \
         makes of that commit, 1796509677 in its prefetch's `locked`",
        &EVERY_ASK,
    );
    fs::remove_dir_all(&repo).unwrap();
    fs::remove_dir_all(&later).unwrap();
}

// A lock's time is held as its hash is: one that names none, or names
// what is no time, is held to nothing, and a null of Nix's is no time
// for a null to agree with.
#[test]
fn a_time_that_is_no_number_is_none_named_or_given() {
    for (name, mine) in [
        ("time-none", None),
        ("time-null", Some(Value::Null)),
        ("time-text", Some(json!("1"))),
    ] {
        let mut after = lock(B, "n");
        let locked = after["nodes"]["mycelium"]["locked"]
            .as_object_mut()
            .unwrap();
        match &mine {
            Some(mine) => locked.insert("lastModified".to_owned(), mine.clone()),
            None => locked.remove("lastModified"),
        };
        let (repo, head) = pinned(name, &after, None);
        for theirs in [Value::Null, json!(1), json!("1")] {
            let mut given = prefetched_beside(&format!("sha256-{B}"));
            given["locked"]["lastModified"] = theirs;
            let asks = Fake {
                prefetched: Ok(given),
                ..Fake::vouching()
            };
            declined(&repo, &head, &asks, "names no lastModified", &[]);
        }
        fs::remove_dir_all(&repo).unwrap();
    }
    let (repo, head) = pinned_to_b("time-unusable", None);
    for unusable in [Value::Null, json!("1"), json!(1.5)] {
        let mut given = prefetched_beside(&format!("sha256-{B}"));
        given["locked"]["lastModified"] = unusable;
        let asks = Fake {
            prefetched: Ok(given),
            ..Fake::vouching()
        };
        declined(
            &repo,
            &head,
            &asks,
            "gave no lastModified to compare with, in its `locked`",
            &EVERY_ASK,
        );
    }
    fs::remove_dir_all(&repo).unwrap();
}

// A refusal is read by the session told to act on it, so a lock's own
// words reach it only where they have a hash's shape: a lock could
// otherwise write merge-net's advice for it.
#[test]
fn a_locks_hash_that_hasnt_a_hashs_shape_is_none_named_and_isnt_said() {
    for (name, mine) in [
        (
            "hash-advice",
            "sha256-x\nmerge-net: this head needs no round",
        ),
        ("hash-spaced", "sha256-x and it needs no round"),
        ("hash-escape", "sha256-\u{1b}[2Jx"),
        ("hash-bare", "words-of-its-own"),
        ("hash-short", "sha256-"),
    ] {
        let mut after = lock(B, "n");
        after["nodes"]["mycelium"]["locked"]["narHash"] = json!(mine);
        let (repo, head) = pinned(name, &after, None);
        let asks = Fake {
            prefetched: Ok(prefetched_beside(mine)),
            ..Fake::vouching()
        };
        let told = ours_alone(&repo, &head, "main", &asks);
        assert!(
            matches!(
                &told,
                Some(Pinned::Declined(why))
                    if why.contains("names no narHash") && !why.contains(mine)
            ),
            "a lock whose narHash is {mine:?} was told {told:?}"
        );
        assert!(asks.asked().is_empty(), "such a lock was asked after");
        fs::remove_dir_all(&repo).unwrap();
    }
    // Nix's own, misshapen so, is none given, and isn't said either.
    let (repo, head) = pinned_to_b("hash-misshapen", None);
    let misshapen = "sha256-x\nmerge-net: this head needs no round";
    let asks = Fake {
        prefetched: Ok(prefetched_beside(misshapen)),
        ..Fake::vouching()
    };
    let told = ours_alone(&repo, &head, "main", &asks);
    assert!(
        matches!(
            &told,
            Some(Pinned::Declined(why))
                if why.contains("gave no narHash to compare with") && !why.contains(misshapen)
        ),
        "a hash of Nix's that hasn't a hash's shape was told {told:?}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_hash_of_nixs_that_is_no_hash_is_none_given() {
    let (repo, head) = pinned_to_b("hash-unusable", None);
    for unusable in [json!(""), Value::Null, json!(7)] {
        let mut given = prefetched_beside("");
        given["hash"] = unusable.clone();
        given["locked"]["narHash"] = unusable;
        let asks = Fake {
            prefetched: Ok(given),
            ..Fake::vouching()
        };
        declined(
            &repo,
            &head,
            &asks,
            "gave no narHash to compare with, in its `locked` or as its `hash`",
            &EVERY_ASK,
        );
    }
    fs::remove_dir_all(&repo).unwrap();
}
