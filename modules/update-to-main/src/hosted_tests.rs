//! How a hosted main's lock, commit names and failures are read, tested
//! beside it so `hosted.rs` reads as how main is asked for and built alone.

use super::*;

fn lock() -> Value {
    serde_json::json!({
        "root": "root",
        "nodes": {
            "root": { "inputs": { "private": "private_2", "followed": ["a", "b"] } },
            "private_2": {
                "inputs": { "inner": "inner_3", "along": ["private"] },
                "locked": { "type": "git", "url": "https://example.com/p", "rev": "abc" },
            },
            "inner_3": { "locked": { "type": "github", "rev": "def" } },
        },
        "version": 7,
    })
}

#[test]
fn an_input_is_found_by_the_name_the_flake_gives_it() {
    let lock = lock();
    assert_eq!(
        locked(&lock, "private").unwrap()["url"],
        "https://example.com/p",
        "the root's input should be found by its own name"
    );
}

#[test]
fn an_input_that_follows_another_or_isnt_there_isnt_found() {
    let lock = lock();
    for name in [
        "followed",
        "nowhere",
        "private/along",
        "private/nowhere",
        "nowhere/inner",
    ] {
        assert!(locked(&lock, name).is_err(), "{name} was found");
    }
}

#[test]
fn an_inputs_own_input_is_found_by_its_path_through_them() {
    let lock = lock();
    assert_eq!(
        locked(&lock, "private/inner").unwrap()["rev"],
        "def",
        "an input's input should be found through the path to it"
    );
}

#[test]
fn only_a_whole_commit_id_is_a_commit() {
    for whole in ["a".repeat(40), "0".repeat(64)] {
        assert!(is_commit(&whole), "{whole} is a whole commit id");
    }
    for not in [
        "main".to_owned(),
        format!("--{}", "a".repeat(38)),
        "a".repeat(41),
    ] {
        assert!(!is_commit(&not), "{not} isn't a commit id");
    }
}

#[test]
fn a_read_that_failed_says_what_curl_said() {
    let failure = Failure {
        why: "reading main's folder from the host failed (exit status: 22)".to_owned(),
        lines: vec![
            "https://host/api/git/trees/abc answered 404".to_owned(),
            "curl: (22) The requested URL returned error: 404".to_owned(),
        ],
    };
    assert_eq!(
        fell_back(&failure, "so main is fetched instead"),
        "update-to-main: reading main's folder from the host failed (exit status: 22): \
         https://host/api/git/trees/abc answered 404; \
         curl: (22) The requested URL returned error: 404, so main is fetched instead",
        "the fallback should say what curl said, on one line"
    );
    assert_eq!(
        fell_back(
            &Failure::new("the host gave no answer"),
            "so main is fetched instead"
        ),
        "update-to-main: the host gave no answer, so main is fetched instead",
        "a failure with nothing said should read as before"
    );
    assert_eq!(
        fell_back(&failure, "and main mayn't be fetched now"),
        "update-to-main: reading main's folder from the host failed (exit status: 22): \
         https://host/api/git/trees/abc answered 404; \
         curl: (22) The requested URL returned error: 404, and main mayn't be fetched now",
        "a read that isn't followed by a fetch should say what curl said too"
    );
}

#[test]
fn the_fetch_reads_the_variable_the_lock_is_given_in() {
    assert!(
        FETCH.contains(LOCKED),
        "the fetch's program should read the lock from {LOCKED}"
    );
}
