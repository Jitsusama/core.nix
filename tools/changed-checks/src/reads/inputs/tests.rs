use super::*;

/// A lock of two inputs, `a` following nothing and `b` following `a`'s
/// nixpkgs, each locked to `hashes`, by `narHash`.
fn lock(hashes: (&str, &str)) -> String {
    format!(
        r#"{{"nodes": {{
            "root": {{"inputs": {{"a": "a", "b": "b"}}}},
            "a": {{"locked": {{"type": "github", "rev": "{0}", "narHash": "{0}"}},
                   "original": {{"type": "github"}}}},
            "b": {{"inputs": {{"nixpkgs": ["a"]}},
                   "locked": {{"type": "github", "rev": "{1}", "narHash": "{1}"}},
                   "original": {{"type": "github"}}}}
        }}, "root": "root", "version": 7}}"#,
        hashes.0, hashes.1
    )
}

/// Where a stand-in source with the NAR hash `hash` sits, as nix-store
/// says: nowhere for an empty hash, which no source has.
fn at(hash: &str) -> Option<String> {
    (!hash.is_empty()).then(|| format!("/nix/store/{hash}-source"))
}

#[test]
fn a_lock_that_moved_where_inputs_are_locked_names_each_by_its_old_source() {
    assert_eq!(
        moved(&lock(("one", "two")), &lock(("one", "three")), &at),
        Some(BTreeSet::from(["/nix/store/two-source".to_owned()])),
        "the input moved, by its old source"
    );
    assert_eq!(
        moved(&lock(("one", "two")), &lock(("one", "two")), &at),
        Some(BTreeSet::new()),
        "a lock that moved nothing moved an input"
    );
}

#[test]
fn a_lock_that_moved_more_than_where_inputs_are_locked_reaches_every_check() {
    let before = lock(("one", "two"));
    let changed = |from: &str, to: &str| lock(("one", "two")).replacen(from, to, 1);
    for (after, why) in [
        (
            changed(r#""nixpkgs": ["a"]"#, r#""nixpkgs": ["b"]"#),
            "what an input follows",
        ),
        (changed(r#""b": "b"}"#, r#""b": "a"}"#), "the root's inputs"),
        (
            changed(r#""version": 7"#, r#""version": 8"#),
            "the lock's version",
        ),
        (changed(r#""root": "root""#, r#""root": "a""#), "its root"),
        (
            changed(
                r#""original": {"type": "github"}"#,
                r#""original": {"type": "git"}"#,
            ),
            "where an input is asked for from",
        ),
        (
            changed(r#""root": {"#, r#""c": {"locked": {}}, "root": {"#),
            "an input added",
        ),
        ("not a lock".to_owned(), "what isn't a lock"),
    ] {
        assert_eq!(moved(&before, &after, &at), None, "{why} moved inputs only");
    }
}

#[test]
fn a_moved_input_that_isnt_a_flake_reaches_every_check() {
    // Used as a path alone, as neovim-pi's source is, nothing opens it as
    // a check evaluates, so no trace says which checks read it.
    let not_a_flake =
        |hash: &str| lock(("one", hash)).replacen(r#""b": {"#, r#""b": {"flake": false, "#, 1);
    assert_eq!(
        moved(&not_a_flake("two"), &not_a_flake("three"), &at),
        None,
        "an input that isn't a flake moved alone"
    );
    assert_eq!(
        moved(&not_a_flake("two"), &lock(("one", "two")), &at),
        None,
        "an input becoming a flake moved alone"
    );
    let a_moved = not_a_flake("two").replacen(r#""one""#, r#""four""#, 2);
    assert_eq!(
        moved(&not_a_flake("two"), &a_moved, &at),
        Some(BTreeSet::from(["/nix/store/one-source".to_owned()])),
        "a flake moved beside an unmoved input that isn't one reached more than its readers"
    );
}

#[test]
fn a_moved_input_whose_source_cant_be_said_reaches_every_check() {
    let unhashed = lock(("one", "three")).replacen(r#", "narHash": "three""#, "", 1);
    assert_eq!(
        moved(&lock(("one", "two")), &unhashed, &at),
        Some(BTreeSet::from(["/nix/store/two-source".to_owned()])),
        "the new lock's hash was asked for, not the old one's"
    );
    let unhashed_before = lock(("one", "two")).replacen(r#", "narHash": "two""#, "", 1);
    assert_eq!(
        moved(&unhashed_before, &lock(("one", "three")), &at),
        None,
        "an input locked without a hash moved alone"
    );
    assert_eq!(
        moved(&lock(("one", "two")), &lock(("one", "three")), &|_| None),
        None,
        "a source nix-store couldn't place moved alone"
    );
}

#[test]
fn inputs_are_trusted_only_when_the_lock_names_each_and_one_was_read() {
    let paths = |hashes: &[&str]| -> BTreeSet<String> {
        hashes.iter().filter_map(|hash| at(hash)).collect()
    };
    let known = paths(&["one", "two"]);
    assert_eq!(
        trusted(paths(&["one"]), Some(&known)),
        Some(paths(&["one"])),
        "known inputs weren't kept"
    );
    for (read, why) in [
        (paths(&["one", "three"]), "an input the lock doesn't name"),
        (paths(&[]), "no input read"),
    ] {
        assert_eq!(trusted(read, Some(&known)), None, "{why} was trusted");
    }
    assert_eq!(
        trusted(paths(&["one"]), None),
        None,
        "a lock that can't be read trusted inputs"
    );
}

#[test]
fn a_distrusted_trace_says_the_guard_that_refused_it() {
    let paths = |hashes: &[&str]| -> BTreeSet<String> {
        hashes.iter().filter_map(|hash| at(hash)).collect()
    };
    let known = paths(&["one", "two"]);
    for (read, fetched, why) in [
        (
            paths(&["one"]),
            true,
            Some("its evaluation opened Nix's fetcher caches"),
        ),
        (
            paths(&[]),
            false,
            Some("its evaluation read no input's source"),
        ),
        (
            paths(&["three"]),
            false,
            Some("it read a source the lock doesn't name"),
        ),
        (paths(&["one"]), false, None),
    ] {
        assert_eq!(
            distrusted(&read, Some(&known), fetched),
            why,
            "{read:?}, fetched {fetched}"
        );
        assert_eq!(
            why.is_none(),
            trusted(read, Some(&known).filter(|_| !fetched)).is_some(),
            "a guard was said that trusted judged otherwise"
        );
    }
    assert_eq!(
        distrusted(&paths(&["three"]), None, true),
        None,
        "a lock that couldn't be placed is said where it's read"
    );
}

#[test]
fn the_lock_knows_each_locked_inputs_source_and_not_its_root() {
    assert_eq!(
        known(&lock(("one", "two")), &at),
        Some(BTreeSet::from([
            "/nix/store/one-source".to_owned(),
            "/nix/store/two-source".to_owned()
        ])),
    );
    assert_eq!(known(&lock(("one", "two")), &|_| None), None, "unplaced");
}

#[test]
fn a_line_names_input_sources_whole_and_not_the_flakes_own_or_others() {
    let a = format!("/nix/store/{}-source", "a".repeat(32));
    let own = format!("/nix/store/{}-source", "b".repeat(32));
    let built = format!("/nix/store/{}-hello", "c".repeat(32));
    let short = "/nix/store/abc-source";
    let line = format!(
        "openat(3<{a}/lib>, \"{a}/lib/x.nix\", O_RDONLY) = 4<{own}/flake.nix> \
         \"{built}\" \"{short}\""
    );
    assert_eq!(
        sources_in(&line, &own).collect::<Vec<_>>(),
        [a.clone(), a.clone()],
        "the input's source each time it's named, and nothing else"
    );
    let upper = format!("\"/nix/store/{}-source\"", "A".repeat(32));
    assert_eq!(
        sources_in(&upper, &own).count(),
        0,
        "a name that isn't a hash"
    );
}
