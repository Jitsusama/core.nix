//! The chain's tests, in a file of their own since with the code they passed 800
//! lines; when a long chain starts again is in `away_tests.rs`.

use super::*;
use crate::backup::describe;
use crate::testing::{ChainScene, SMALL_PIECE, TAG_RECIPIENT, age_key};

#[test]
fn test_fingerprints_its_recipients_as_the_python_version_did() {
    // A fingerprint that differs would quietly start every machine's
    // chain again on its first run after the Python version.
    let scratch = crate::scratch::Scratch::new().unwrap();
    let git = |arguments: &[&str]| {
        let output = std::process::Command::new("git")
            .current_dir(scratch.path())
            .args(arguments)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        output.stdout
    };
    let bundle = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/python-chain.bundle");
    git(&["init", "--quiet", "--bare", "python.git"]);
    git(&[
        "-C",
        "python.git",
        "fetch",
        "--quiet",
        bundle,
        "refs/heads/age/mac",
    ]);

    let written = git(&[
        "-C",
        "python.git",
        "show",
        &format!("FETCH_HEAD:{RECIPIENTS}"),
    ]);

    assert_eq!(fingerprint(&[TAG_RECIPIENT.to_owned()]), written);
}

#[test]
fn test_pushes_one_encrypted_bundle_and_nothing_else() {
    let scene = ChainScene::new();
    scene.bare_remote();

    let outcome = scene.back_up(&scene.remote).unwrap();

    assert_eq!(outcome.sealed.as_deref(), Some("bundles/000001.bundle.age"));
    assert!(outcome.pushed, "{}", describe(&outcome));
    assert_eq!(
        scene.remote_listing(),
        [
            "bundles/000001.bundle.age",
            CHAIN_KEY,
            CHAIN_RECIPIENT,
            RECIPIENTS
        ]
    );
    let fingerprint = String::from_utf8(scene.remote_file(RECIPIENTS)).unwrap();
    assert!(
        Regex::new(r"^[0-9a-f]{64}\n$")
            .unwrap()
            .is_match(&fingerprint),
        "{fingerprint:?}"
    );
    for path in ["bundles/000001.bundle.age", CHAIN_KEY] {
        let sealed = scene.remote_file(path);
        assert!(
            sealed.starts_with(b"age-encryption.org/v1"),
            "{path} isn't sealed with age"
        );
        assert!(
            !sealed.windows(5).any(|window| window == b"# One"),
            "{path} holds a record in the clear"
        );
    }
    assert!(
        describe(&outcome).contains("sealed bundles/000001.bundle.age; pushed"),
        "{}",
        describe(&outcome)
    );
}

#[test]
fn test_seals_bundles_to_a_key_of_the_chains_own() {
    let scene = ChainScene::new();
    scene.bare_remote();

    scene.back_up(&scene.remote).unwrap();

    let key = scene.chain_key(&[]);
    assert!(
        regex::bytes::Regex::new(r"^AGE-SECRET-KEY-1[0-9A-Z]+\n$")
            .unwrap()
            .is_match(&key),
        "{}",
        String::from_utf8_lossy(&key)
    );
    let recipient = scene
        .tools
        .tool("age-keygen")
        .arg("-y")
        .input(key)
        .output()
        .unwrap();
    assert_eq!(scene.remote_file(CHAIN_RECIPIENT), recipient);
    let directly = scene
        .tools
        .tool("age")
        .args(["-d", "-i"])
        .arg(&scene.identity)
        .input(scene.remote_file("bundles/000001.bundle.age"))
        .finish()
        .unwrap();
    assert!(
        !directly.status.success(),
        "the machine's own identity opened a bundle"
    );
}

#[test]
fn test_opens_the_chains_key_once_however_long_the_chain_is() {
    let scene = ChainScene::new();
    scene.bare_remote();
    for text in ["Two", "Three", "Four"] {
        scene.back_up(&scene.remote).unwrap();
        scene.change(text);
    }
    scene.back_up(&scene.remote).unwrap();

    let mut counted = scene.tools.clone();
    let runs = std::sync::Arc::default();
    counted.runs = Some(std::sync::Arc::clone(&runs));
    let opened = open_chain(
        &counted,
        &scene.remote.url,
        "age/test",
        std::slice::from_ref(&scene.identity),
        &scene.root().join("opened.git"),
        &Plugins::none(),
    )
    .unwrap();
    let asked = runs
        .lock()
        .unwrap()
        .iter()
        .filter(|arguments| {
            arguments
                .iter()
                .any(|argument| *argument == scene.identity.as_os_str())
        })
        .count();

    assert_eq!(scene.published().len(), 4);
    assert_eq!(asked, 1);
    assert_eq!(
        scene.git_in(opened.git_dir(), &["show", "main:quests/QEST-1/README.md"]),
        "# Four\n"
    );
}

#[test]
fn test_a_new_chain_gets_a_new_key() {
    let scene = ChainScene::new();
    scene.bare_remote();
    let remote = scene.remote_with(|limits| limits.checkpoint_after = 1);
    scene.back_up(&remote).unwrap();
    let first = scene.remote_file(CHAIN_RECIPIENT);
    scene.change("Two");

    scene.back_up(&remote).unwrap();

    assert_ne!(scene.remote_file(CHAIN_RECIPIENT), first);
    assert_eq!(
        scene.opened().head().unwrap().unwrap(),
        scene.git(&["rev-parse", "main"]).trim()
    );
}

#[test]
fn test_carries_on_a_chain_with_the_key_it_already_has() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    let key = scene.remote_file(CHAIN_KEY);
    scene.change("Two");

    let outcome = scene.back_up(&scene.remote).unwrap();

    assert_eq!(outcome.sealed.as_deref(), Some("bundles/000002.bundle.age"));
    assert_eq!(scene.remote_file(CHAIN_KEY), key);
}

#[test]
fn test_a_chain_from_before_its_own_key_starts_again() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    let repository = Repository::new(&scene.repo, &scene.tools);
    let mut entries = repository
        .blobs(repository.rev(CARRIER).unwrap().as_deref())
        .unwrap();
    entries.remove(CHAIN_KEY);
    entries.remove(CHAIN_RECIPIENT);
    let old = repository
        .commit_tree(
            &repository.write_tree(&entries).unwrap(),
            None,
            "old format",
        )
        .unwrap();
    repository.git(["update-ref", CARRIER, &old]).unwrap();
    repository
        .command(["push", "-q", "-f"])
        .arg(&scene.remote_dir)
        .arg(format!("{old}:refs/heads/age/test"))
        .output()
        .unwrap();
    repository.git(["update-ref", PUSHED, &old]).unwrap();
    scene.change("Two");

    let outcome = scene.back_up(&scene.remote).unwrap();

    assert!(outcome.pushed, "{}", describe(&outcome));
    assert_eq!(outcome.sealed.as_deref(), Some("bundles/000001.bundle.age"));
    assert_eq!(scene.opened().head().unwrap(), outcome.commit);
}

#[test]
fn test_a_change_adds_a_bundle_and_the_chain_opens_to_the_latest_record() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.change("One, changed");

    let outcome = scene.back_up(&scene.remote).unwrap();

    assert_eq!(outcome.sealed.as_deref(), Some("bundles/000002.bundle.age"));
    assert_eq!(
        scene.published(),
        ["bundles/000001.bundle.age", "bundles/000002.bundle.age"]
    );
    let verified = scene.verified_alone("000002");
    assert!(
        verified.contains("lacks these prerequisite commits"),
        "{verified}"
    );
    let opened = scene.opened();
    assert_eq!(opened.head().unwrap(), outcome.commit);
    assert_eq!(
        scene.git_in(opened.git_dir(), &["show", "main:quests/QEST-1/README.md"]),
        "# One, changed\n"
    );
}

#[test]
fn test_seals_and_pushes_nothing_when_nothing_changed() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();

    let outcome = scene.back_up(&scene.remote).unwrap();

    assert_eq!(outcome.sealed, None);
    assert!(!outcome.pushed, "{}", describe(&outcome));
    assert_eq!(scene.published(), ["bundles/000001.bundle.age"]);
}

#[test]
fn test_a_bundle_too_big_for_one_file_is_pushed_in_pieces_and_opens_whole() {
    let scene = ChainScene::new();
    scene.bare_remote();
    let remote = scene.remote_with(|limits| limits.piece_size = SMALL_PIECE);

    let outcome = scene.back_up(&remote).unwrap();

    assert!(outcome.pushed, "{}", describe(&outcome));
    assert_eq!(outcome.sealed.as_deref(), Some("bundles/000001.bundle.age"));
    let pieces = scene.published();
    assert!(pieces.len() > 1, "{pieces:?}");
    let numbered: Vec<String> = (1..=pieces.len())
        .map(|n| format!("bundles/000001.bundle.age.{n:03}"))
        .collect();
    assert_eq!(pieces, numbered);
    let sizes: Vec<usize> = pieces
        .iter()
        .map(|piece| scene.remote_file(piece).len())
        .collect();
    assert!(
        sizes.iter().all(|size| *size as u64 <= SMALL_PIECE),
        "{sizes:?}"
    );
    assert!(
        scene
            .remote_file(&pieces[0])
            .starts_with(b"age-encryption.org/v1"),
        "{} isn't sealed with age",
        pieces[0]
    );
    assert_eq!(scene.opened().head().unwrap(), outcome.commit);
}

#[test]
fn test_a_chain_carries_on_from_whole_bundles_to_bundles_in_pieces() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.change("Two");

    let outcome = scene
        .back_up(&scene.remote_with(|limits| limits.piece_size = SMALL_PIECE))
        .unwrap();

    assert_eq!(outcome.sealed.as_deref(), Some("bundles/000002.bundle.age"));
    let published = scene.published();
    assert_eq!(published[0], "bundles/000001.bundle.age");
    assert!(
        published[1..]
            .iter()
            .all(|name| name.starts_with("bundles/000002.bundle.age.")),
        "{published:?}"
    );
    assert_eq!(scene.opened().head().unwrap(), outcome.commit);
}

#[test]
fn test_a_bundle_in_pieces_counts_once_towards_a_checkpoint() {
    let scene = ChainScene::new();
    scene.bare_remote();
    let remote = scene.remote_with(|limits| {
        limits.piece_size = SMALL_PIECE;
        limits.checkpoint_after = 2;
    });
    scene.back_up(&remote).unwrap();
    scene.change("Two");

    let second = scene.back_up(&remote).unwrap();
    scene.change("Three");
    let third = scene.back_up(&remote).unwrap();

    assert_eq!(second.sealed.as_deref(), Some("bundles/000002.bundle.age"));
    assert_eq!(third.sealed.as_deref(), Some("bundles/000001.bundle.age"));
    assert_eq!(scene.opened().head().unwrap(), third.commit);
}

#[test]
fn test_a_bundle_too_big_for_every_piece_says_so_and_pushes_nothing() {
    let scene = ChainScene::new();
    scene.bare_remote();
    let remote = scene.remote_with(|limits| {
        limits.piece_size = SMALL_PIECE;
        limits.most_pieces = 2;
    });

    let outcome = scene.back_up(&remote).unwrap();

    assert_eq!(
        outcome.publish_error.as_deref(),
        Some("sealing: a bundle needs more than 2 pieces")
    );
    assert!(!outcome.pushed, "{}", describe(&outcome));
    assert!(!scene.on_remote(), "the chain's branch reached the remote");
}

#[test]
fn test_a_bundle_missing_a_piece_says_which() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene
        .back_up(&scene.remote_with(|limits| limits.piece_size = SMALL_PIECE))
        .unwrap();
    let remote = Repository::new(&scene.remote_dir, &scene.tools);
    let mut entries = remote.blobs(Some("refs/heads/age/test")).unwrap();
    entries.remove("bundles/000001.bundle.age.002");
    let lost = remote
        .commit_tree(&remote.write_tree(&entries).unwrap(), None, "a piece lost")
        .unwrap();
    remote
        .git(["update-ref", "refs/heads/age/test", &lost])
        .unwrap();

    let error = scene
        .open(&[&scene.identity], "opened.git", &Plugins::none())
        .unwrap_err();

    assert!(
        matches!(&error, Error::Refused(why) if why.contains("bundles/000001.bundle.age is missing a piece")),
        "{error}"
    );
}

#[test]
fn test_a_new_recipient_seals_everything_again_for_it() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.change("Two");
    scene.back_up(&scene.remote).unwrap();
    let (spare, spare_recipient) = age_key(&scene.tools, scene.root(), "spare");
    let mut both = scene.remote.clone();
    both.recipients.push(spare_recipient);

    let outcome = scene.back_up(&both).unwrap();

    assert_eq!(outcome.commit, None);
    assert_eq!(outcome.sealed.as_deref(), Some("bundles/000001.bundle.age"));
    assert!(outcome.pushed, "{}", describe(&outcome));
    let opened = scene
        .open(&[&spare], "spare.git", &Plugins::none())
        .unwrap();
    assert_eq!(
        scene.git_in(opened.git_dir(), &["show", "main:quests/QEST-1/README.md"]),
        "# Two\n"
    );
}

#[test]
fn test_the_same_recipients_in_another_order_seal_nothing_again() {
    let scene = ChainScene::new();
    scene.bare_remote();
    let (_, spare) = age_key(&scene.tools, scene.root(), "spare");
    let mut both = scene.remote.clone();
    both.recipients.push(spare.clone());
    scene.back_up(&both).unwrap();
    let mut shuffled = scene.remote.clone();
    shuffled.recipients = [
        vec![spare.clone()],
        scene.remote.recipients.clone(),
        vec![spare],
    ]
    .concat();

    let outcome = scene.back_up(&shuffled).unwrap();

    assert_eq!(outcome.sealed, None);
    assert_eq!(scene.chain_tips().len(), 1);
}

#[test]
fn test_starts_the_chain_again_from_one_full_bundle_once_it_is_long() {
    let scene = ChainScene::new();
    scene.bare_remote();
    let remote = scene.remote_with(|limits| limits.checkpoint_after = 2);
    scene.back_up(&remote).unwrap();
    scene.change("Two");
    let second = scene.back_up(&remote).unwrap();
    scene.change("Three");

    let outcome = scene.back_up(&remote).unwrap();

    assert_eq!(second.sealed.as_deref(), Some("bundles/000002.bundle.age"));
    assert!(outcome.pushed, "{}", describe(&outcome));
    assert_eq!(outcome.sealed.as_deref(), Some("bundles/000001.bundle.age"));
    assert_eq!(scene.published(), ["bundles/000001.bundle.age"]);
    assert_eq!(scene.chain_tips().len(), 1);
    let verified = scene.verified_alone("000001");
    assert!(!verified.contains("lacks"), "{verified}");
    assert_eq!(scene.opened().head().unwrap(), outcome.commit);
}

#[test]
fn test_carries_on_after_a_checkpoint() {
    let scene = ChainScene::new();
    scene.bare_remote();
    let remote = scene.remote_with(|limits| limits.checkpoint_after = 1);
    scene.back_up(&remote).unwrap();
    scene.change("Two");
    scene.back_up(&remote).unwrap();
    scene.change("Three");

    let outcome = scene
        .back_up(&scene.remote_with(|limits| limits.checkpoint_after = 9))
        .unwrap();

    assert_eq!(outcome.sealed.as_deref(), Some("bundles/000002.bundle.age"));
    assert_eq!(scene.chain_tips().len(), 2);
    assert_eq!(scene.opened().head().unwrap(), outcome.commit);
}

#[test]
fn test_seals_to_a_tag_recipient_as_the_tpm_and_secure_enclave_make() {
    let scene = ChainScene::new();
    scene.bare_remote();
    let mut tagged = scene.remote.clone();
    tagged.recipients = vec![TAG_RECIPIENT.to_owned()];

    let outcome = scene.back_up(&tagged).unwrap();

    assert!(outcome.pushed, "{}", describe(&outcome));
    let key = scene.chain_key(&["-j", "tagtest"]);
    assert!(
        key.starts_with(b"AGE-SECRET-KEY-1"),
        "{}",
        String::from_utf8_lossy(&key)
    );
}

#[test]
fn test_opens_a_chain_through_a_plugin_and_no_identity_file() {
    // tagtest stands in for fido2-hmac: a key on the plugin's side, and
    // nothing on disk to name it.
    let scene = ChainScene::new();
    scene.bare_remote();
    let mut tagged = scene.remote.clone();
    tagged.recipients = vec![TAG_RECIPIENT.to_owned()];
    let outcome = scene.back_up(&tagged).unwrap();

    let opened = scene
        .open(&[], "o.git", &Plugins::quiet(&["tagtest"]))
        .unwrap();

    assert_eq!(opened.head().unwrap(), outcome.commit);
}

#[test]
fn test_a_chain_will_not_open_without_its_identity() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    let (stranger, _) = age_key(&scene.tools, scene.root(), "stranger");

    let error = scene
        .open(&[&stranger], "no.git", &Plugins::none())
        .unwrap_err();

    assert!(
        matches!(&error, Error::Refused(why)
            if why.contains("can't open age/test's key: age: error: no identity matched")),
        "{error}"
    );
}

#[test]
fn test_leaves_the_repository_packed() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();

    let counted = scene.git(&["count-objects", "-v"]);
    let counts: BTreeMap<&str, &str> = counted
        .trim()
        .lines()
        .filter_map(|line| line.split_once(": "))
        .collect();

    assert_eq!(counts["count"], "0");
    assert_ne!(counts["packs"], "0");
}

#[test]
fn test_a_runs_pace_is_under_joels_rule_for_his_line_and_holds_three_pieces_a_minute() {
    let limits = Limits::default();

    assert_eq!(limits.pace.within, Duration::from_mins(1));
    assert!(
        limits.pace.bytes < 100_000_000,
        "the laptop sends no more than 100 MB in any minute: {:?}",
        limits.pace
    );
    assert_eq!(limits.pace.bytes / limits.piece_size, 3, "{limits:?}");
}
