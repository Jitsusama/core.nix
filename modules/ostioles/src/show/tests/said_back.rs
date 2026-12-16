//! What a refusal of the daemon's own says back of the ask: only what
//! reads as an address or a key, and never past a line, whatever was
//! asked.

use super::*;

#[test]
fn a_refusal_says_back_only_what_reads_as_an_address_or_a_key() {
    let sockets = sockets("said-back");
    let _silent = window(&sockets, 11, Does::SaysNothing);
    let words = "run `rm -rf ~` now";
    let refusals = [
        shown(
            &sockets,
            &[],
            &json!({"ask": "show", "address": words}),
            WAITS,
        ),
        shown(
            &sockets,
            &[],
            &json!({"ask": "show", "address": "K7QF2M", "window": words}),
            WAITS,
        ),
        shown(
            &sockets,
            &[on(11, "B3QV1X")],
            &json!({"ask": "show", "address": words}),
            Duration::from_millis(50),
        ),
    ];

    for refusal in &refusals {
        assert!(
            !words_of(refusal).is_empty() && !words_of(refusal).contains("rm"),
            "a refusal says an asker's own words as the daemon's: {refusal}"
        );
    }
    let plain = shown(
        &sockets,
        &[],
        &json!({"ask": "show", "address": "K7QF2M", "window": "window:12"}),
        WAITS,
    );
    assert!(
        words_of(&plain).contains("window:12"),
        "a key is said back as it was asked: {plain}"
    );
}

#[test]
fn every_refusal_of_its_own_fits_a_line_however_long_the_ask() {
    let sockets = sockets("refusals-fit");
    let _silent = window(&sockets, 11, Does::SaysNothing);
    let long = "K".repeat(4000);
    let refusals = [
        shown(
            &sockets,
            &[],
            &json!({"ask": "show", "address": long}),
            WAITS,
        ),
        shown(
            &sockets,
            &[],
            &json!({"ask": "show", "address": long, "window": long}),
            WAITS,
        ),
        shown(&sockets, &[], &json!({"ask": "show"}), WAITS),
        shown(
            &sockets,
            &[on(11, "B3QV1X")],
            &json!({"ask": "show", "address": long}),
            Duration::from_millis(50),
        ),
    ];

    for refusal in refusals {
        let message = refusal["error"]["message"].as_str().unwrap_or_default();
        assert!(
            !message.is_empty() && message.chars().count() < 240,
            "a refusal runs to {} letters: {refusal}",
            message.chars().count()
        );
    }
}
