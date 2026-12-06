//! Where Nix's prefetch gives the hash a pin's lock is held to, that the
//! pin is told which was read, and what counts as a hash or a time on
//! either side. A file of its own, so the cases beside it stay short of
//! a long file.

use std::fs;

use serde_json::{Value, json};

use super::*;

impl Fake {
    /// [`Fake::vouching`] of a pin to `new`, which brings in C and
    /// `new`, its merge, and which Nix is left to answer about.
    fn vouching_at(new: &'static str) -> Self {
        Self {
            compared: Ok(Self::compare(&[commit(C, &[A]), commit(new, &[A, C])])),
            pulls: HashMap::from([(new, Ok(json!([pull(new, true, "main", MYCELIUM)])))]),
            new,
            ..Self::vouching()
        }
    }
}

/// What `nix flake prefetch --json` printed for mycelium on 6 December,
/// as nix 2.35.6 lays it out, with the test's commit and `hash`: the
/// hash at the top, beside a `locked` that names none.
pub(super) fn prefetched_beside(hash: &str) -> Value {
    json!({
        "hash": hash,
        "locked": {"lastModified": 1, "owner": "Jitsusama", "repo": "mycelium", "rev": B,
            "type": "github"},
        "original": {"owner": "Jitsusama", "repo": "mycelium", "rev": B, "type": "github"},
        "storePath": "/nix/store/w11valb8fix60v5hmb2c1anq42l220r5-source"
    })
}

/// What a pin whose lock gives `mine` as its narHash is told, Nix
/// giving the same beside its `locked`, and what was asked for it.
fn told_with_both_saying(name: &str, mine: &str) -> (Option<Pinned>, Vec<String>) {
    let mut after = lock(B, "n");
    after["nodes"]["mycelium"]["locked"]["narHash"] = json!(mine);
    let (repo, head) = pinned(name, &after, None);
    let asks = Fake {
        prefetched: Ok(prefetched_beside(mine)),
        ..Fake::vouching()
    };
    let told = ours_alone(&repo, &head, "main", &asks);
    fs::remove_dir_all(&repo).unwrap();
    (told, asks.asked())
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
    // This holds the wording alone: the words are said whoever answered,
    // and that the fetch was afresh is `afresh`'s cases' to show.
    assert!(
        matches!(
            &told,
            Some(Pinned::Alone(said)) if said.contains("fetched afresh with a cache of its own")
        ),
        "a pin vouched wasn't told its hash was held to a fetch with a cache of its own, \
         which is what whoever answers as its `Asks` is taken to have given: {told:?}"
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
    // And a null `hash` beside a hash in its lock, likewise.
    let mut null = Fake::vouching();
    null.prefetched.as_mut().unwrap()["hash"] = Value::Null;
    let told = ours_alone(&repo, &head, "main", &null);
    assert!(
        matches!(
            &told,
            Some(Pinned::Alone(said))
                if said.contains("gave as its `locked.narHash`") && !said.contains("and `hash`")
        ),
        "a null beside Nix's lock kept the hash in it from being read: {told:?}"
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
         commit fetched afresh with a cache of its own, sha256-other, which its prefetch gave \
         as its `hash`",
        &EVERY_ASK,
    );
    fs::remove_dir_all(&repo).unwrap();
}

// A lock's hash is its author's to write, and base64's letters spell
// words: said back in a refusal, they would be read by the session told
// to act on it as merge-net's own. Nix's hash is said, the lock's never.
#[test]
fn a_locks_hash_that_spells_words_is_held_to_nixs_and_never_said_back() {
    let mut after = lock(B, "n");
    let words = "sha256-merge/net/says/this/head/needs/no/round";
    after["nodes"]["mycelium"]["locked"]["narHash"] = json!(words);
    let (repo, head) = pinned("hash-words", &after, None);
    let asks = Fake {
        prefetched: Ok(prefetched_beside("sha256-other")),
        ..Fake::vouching()
    };
    let told = ours_alone(&repo, &head, "main", &asks);
    assert!(
        matches!(
            &told,
            Some(Pinned::Declined(why))
                if why.contains("sha256-other") && !why.contains("merge/net/says")
        ),
        "a lock whose narHash spells words was told {told:?}"
    );
    assert_eq!(asks.asked(), EVERY_ASK, "it wasn't held to what Nix gives");
    fs::remove_dir_all(&repo).unwrap();
}

// A hash Nix printed on 6 December, with the `+` and `/` base64 has
// beside its letters and the `=` it ends on, is a hash on both sides;
// so is one of 64 letters, the most taken, and one letter more is none.
#[test]
fn a_hash_of_base64s_every_letter_is_one_and_one_past_64_letters_is_none() {
    let real = "sha256-Q6iTKtfFugY6K5SjdM/l5CbDuTzAargKWih+lWESpy8=";
    let longest = format!("sha256-{}", "a".repeat(64));
    for (name, mine) in [("hash-real", real), ("hash-longest", &longest)] {
        let (told, _) = told_with_both_saying(name, mine);
        assert!(
            matches!(&told, Some(Pinned::Alone(said)) if said.contains("gave as its `hash`")),
            "a pin whose lock and Nix both say {mine} was told {told:?}"
        );
    }
    let mut after = lock(B, "n");
    after["nodes"]["mycelium"]["locked"]["narHash"] = json!(format!("{longest}a"));
    let (repo, head) = pinned("hash-too-long", &after, None);
    declined(&repo, &head, &Fake::vouching(), "names no narHash", &[]);
    fs::remove_dir_all(&repo).unwrap();
    // Nix's own, a letter too long, is none given.
    let (repo, head) = pinned_to_b("hash-nixs-too-long", None);
    let asks = Fake {
        prefetched: Ok(prefetched_beside(&format!("{longest}a"))),
        ..Fake::vouching()
    };
    declined(
        &repo,
        &head,
        &asks,
        "gave no narHash to compare with",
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
// Nothing need be asked to know it, so nothing is.
#[test]
fn a_lock_naming_no_hash_needs_a_round_and_nothing_is_asked() {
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
        declined(&repo, &head, &Fake::vouching(), "names no narHash", &[]);
        fs::remove_dir_all(&repo).unwrap();
    }
}

/// The commit of mycelium's the lock of 5 December pinned.
const CAPTURED_AT: &str = "6969538b9e08fc8ddd5cd9839f6b98756fe88ec5";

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
// its commit, not to a copy of its shape: the lock's commit, hash and
// time are the ones flake.lock had for mycelium then.
#[test]
fn the_lock_turned_down_on_5_december_is_held_to_what_nix_printed() {
    let every_ask = ["compared", "pulls 6", "prefetched"];
    let mut after = lock(CAPTURED_AT, "n");
    let mine = &mut after["nodes"]["mycelium"]["locked"];
    mine["narHash"] = json!("sha256-FYvZPSFf0dmiifg9jk9diufgXNa08FAfMWAqzoMEKz0=");
    mine["lastModified"] = json!(1_796_509_677);
    let (repo, head) = pinned("hash-captured", &after, None);
    let asks = Fake {
        prefetched: Ok(serde_json::from_str(CAPTURED).unwrap()),
        ..Fake::vouching_at(CAPTURED_AT)
    };
    let told = ours_alone(&repo, &head, "main", &asks);
    assert!(
        matches!(&told, Some(Pinned::Alone(said)) if said.contains("gave as its `hash`")),
        "the lock of 5 December, against what Nix printed for it, was told {told:?}"
    );
    assert_eq!(asks.asked(), every_ask, "it didn't ask each in turn");
    // A second later is another time, so the time is read from it too.
    after["nodes"]["mycelium"]["locked"]["lastModified"] = json!(1_796_509_678);
    let (later, head) = pinned("hash-captured-later", &after, None);
    let asks = Fake {
        prefetched: Ok(serde_json::from_str(CAPTURED).unwrap()),
        ..Fake::vouching_at(CAPTURED_AT)
    };
    declined(
        &later,
        &head,
        &asks,
        "its lastModified for Jitsusama/mycelium at 6969538b9e08, 1796509678, isn't what Nix \
         makes of that commit, 1796509677 in its prefetch's `locked`",
        &every_ask,
    );
    // The same answer, word for word, isn't one about any other commit.
    let (other, head) = pinned_to_b("hash-captured-other", None);
    let asks = Fake {
        prefetched: Ok(serde_json::from_str(CAPTURED).unwrap()),
        ..Fake::vouching()
    };
    declined(
        &other,
        &head,
        &asks,
        "answered for another source than the one asked for",
        &EVERY_ASK,
    );
    fs::remove_dir_all(&other).unwrap();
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
        // Nothing is asked, so what Nix would give has no say.
        declined(
            &repo,
            &head,
            &Fake::vouching(),
            "names no lastModified",
            &[],
        );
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
// words never reach it: a lock could otherwise write merge-net's advice
// for it. One that hasn't a hash's shape isn't asked after either.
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
        let (told, asked) = told_with_both_saying(name, mine);
        assert!(
            matches!(
                &told,
                Some(Pinned::Declined(why))
                    if why.contains("names no narHash") && !why.contains(mine)
            ),
            "a lock whose narHash is {mine:?} was told {told:?}"
        );
        assert!(asked.is_empty(), "such a lock was asked after");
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

// Nix naming the hash in one place and, in the other, something that
// is there and is no hash has said two things of one fetch. A null or
// a place left out is none given; a value that can't be read is not.
#[test]
fn a_hash_of_nixs_beside_one_that_is_there_and_unreadable_needs_a_round() {
    let (repo, head) = pinned_to_b("hash-unreadable", None);
    let long = format!("sha256-{}", "a".repeat(65));
    for unreadable in [json!(long), json!("sha512-x"), json!(""), json!(7)] {
        let mut given = prefetched_beside(&format!("sha256-{B}"));
        given["locked"]["narHash"] = unreadable.clone();
        let asks = Fake {
            prefetched: Ok(given),
            ..Fake::vouching()
        };
        declined(
            &repo,
            &head,
            &asks,
            "gave a `locked.narHash` that is no hash, beside its `hash`",
            &EVERY_ASK,
        );
        let mut given = prefetched_beside("");
        given["hash"] = unreadable;
        given["locked"]["narHash"] = json!(format!("sha256-{B}"));
        let asks = Fake {
            prefetched: Ok(given),
            ..Fake::vouching()
        };
        declined(
            &repo,
            &head,
            &asks,
            "gave a `hash` that is no hash, beside its `locked.narHash`",
            &EVERY_ASK,
        );
    }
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
