//! A repository a refresh couldn't read, judged by how long it has gone
//! unread: one slow answer leaves the receptor's state to the rest and
//! names no change, so mycelium keeps those it had; a repository unread
//! past three rounds fails it.

use super::*;

/// A refresh at `NOW` that read kestrel-co/tool, holding one change asking
/// the login, and couldn't read kestrel-co/infra since `since`, where it
/// is dated at all.
fn infra_unread(since: Option<u64>) -> Seen {
    let asking = numbered(
        "kestrel-co/tool",
        12,
        change("asking", NOW - 60, &["jsama"]),
    );
    let mut seen = seen(
        &[("github:kestrel-co/tool", vec![asking])],
        &["github:kestrel-co/infra: not readable here: GitHub gave up on the query"],
    );
    if let Some(since) = since {
        seen.unread_since
            .insert("github:kestrel-co/infra".to_owned(), since);
    }
    seen
}

/// What mycelium is told of `seen`, word for word.
fn said(seen: &Seen) -> Vec<String> {
    receptor("/nix/store/x-mycelium/bin/mycelium")
        .arguments(seen, NOW, 4242)
        .into_iter()
        .map(|word| word.into_string().expect("words"))
        .collect()
}

#[test]
fn a_repository_unread_for_under_three_rounds_leaves_the_state_to_the_rest_and_names_none() {
    let owners = Owners::of(DECLARED, "work");
    let round = EVERY.as_secs();
    for since in [NOW, NOW - round, NOW - 2 * round, NOW - 3 * round + 1] {
        let seen = infra_unread(Some(since));
        assert_eq!(
            told(&seen, &owners, &login(), NOW).state,
            State::Reading,
            "a repository unread {}s, under three rounds, failed the receptor",
            NOW - since
        );
        let words = said(&seen);
        assert!(
            !words
                .iter()
                .any(|word| word == "--owner" || word == "--item"),
            "a refresh missing a repository named changes, clearing those mycelium \
             kept of it: {words:?}"
        );
    }
}

#[test]
fn a_repository_unread_three_rounds_on_or_undated_fails_the_receptor() {
    let owners = Owners::of(DECLARED, "work");
    let round = EVERY.as_secs();
    for since in [Some(NOW - 3 * round), Some(NOW - 10 * round), None] {
        let seen = infra_unread(since);
        assert_eq!(
            told(&seen, &owners, &login(), NOW).state,
            State::Failing,
            "a repository unread since {since:?}, three rounds or more, or with no \
             date kept, didn't fail the receptor"
        );
        let words = said(&seen);
        assert!(
            !words
                .iter()
                .any(|word| word == "--owner" || word == "--item"),
            "a failed read named changes: {words:?}"
        );
    }
}

#[test]
fn another_realms_dated_repository_moves_nothing_of_this_ones() {
    let owners = Owners::of(DECLARED, "work");
    let mut seen = seen(
        &[("github:kestrel-co/tool", Vec::new())],
        &["github:osprey/elsewhere: not readable here"],
    );
    seen.unread_since
        .insert("github:osprey/elsewhere".to_owned(), NOW - 600);
    assert_eq!(
        told(&seen, &owners, &login(), NOW).state,
        State::Quiet,
        "another realm's repository, unread under three rounds, moved this realm's state"
    );
    let words = said(&seen);
    assert!(
        words.iter().any(|word| word == "--owner"),
        "another realm's unread repository stopped this realm's naming: {words:?}"
    );
}
