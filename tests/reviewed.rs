//! `mycelium receptors say reviews` as a receptor reading a host of
//! changes GitHub's doesn't runs it: the changes asking review it
//! leaves in its own items file, and that it keeps no author, no event
//! and nothing that isn't an owner and a name, so no item of its can
//! hold an address.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::{Command, Output};

/// Runs `mycelium --realm work receptors say` and `words`, keeping its
/// state in `dir`, with no node running.
fn say(dir: &Path, words: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "receptors", "say"])
        .args(words)
        .arg("--state-folder")
        .arg(dir)
        .env("HOME", dir)
        .env("XDG_RUNTIME_DIR", dir)
        .env("XDG_STATE_HOME", dir)
        .output()
        .expect("mycelium runs")
}

#[test]
fn reviews_names_a_change_asking_review_and_never_an_author_or_an_event() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let pid = std::process::id().to_string();
    let standing = [
        "reviews", "--state", "reading", "--every", "60", "--pid", &pid,
    ];
    let reviews = |more: &[&str]| {
        let words: Vec<&str> = standing
            .iter()
            .copied()
            .chain(more.iter().copied())
            .collect();
        say(dir.path(), &words)
    };
    let file = dir.path().join("receptors").join("reviews.items.json");
    let items = || {
        let written: serde_json::Value =
            serde_json::from_slice(&fs::read(&file).expect("written")).expect("JSON");
        written["items"].as_array().expect("a list").clone()
    };
    let said = reviews(&["--owner", "jsama", "--item", "jsama/kestrel#12"]);
    assert!(
        said.status.success(),
        "{}",
        String::from_utf8_lossy(&said.stderr)
    );
    assert!(
        String::from_utf8_lossy(&said.stdout).contains(&file.display().to_string()),
        "it says where"
    );
    let mode = fs::metadata(&file).expect("there").permissions().mode() & 0o777;
    assert_eq!(mode, 0o600, "its owner's alone");
    let kept = items();
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(kept[0]["repo"], "jsama/kestrel");
    assert_eq!(kept[0]["number"], 12);
    assert_eq!(kept[0]["reason"], "review-asked");
    let mut fields: Vec<&str> = kept[0]
        .as_object()
        .expect("an item")
        .keys()
        .map(String::as_str)
        .collect();
    fields.sort_unstable();
    assert_eq!(
        fields,
        ["number", "reason", "repo", "since"],
        "an item holds what points at its change, why and since when, and no other field"
    );
    let record = dir.path().join("receptors").join("reviews.json");
    let stood = fs::read(&record).expect("its record");
    assert!(
        !dir.path()
            .join("receptors")
            .join("github.items.json")
            .exists(),
        "only its own file is written"
    );

    for (wrong, why) in [
        (
            vec!["--event", "abc123defghi"],
            "the reviews receptor keeps no events",
        ),
        (
            vec!["--owner", "jsama", "--item", "jsama/kestrel#12@osprey-dev"],
            "only GitHub's receptor says who wrote a change",
        ),
        (
            vec!["--owner", "jsama", "--item", "tern/skiff#3"],
            "isn't among the owners this receptor reads",
        ),
        (
            vec![
                "--owner",
                "jsama",
                "--item",
                "https://elsewhere.example/jsama/kestrel#3",
            ],
            "names no repository, as owner/name",
        ),
    ] {
        let said = reviews(&wrong);
        let refusal = String::from_utf8_lossy(&said.stderr);
        assert_eq!(said.status.code(), Some(64), "{wrong:?}: {refusal}");
        assert!(refusal.contains(why), "{wrong:?}: {refusal}");
        assert_eq!(items(), kept, "{wrong:?} left its items as they stood");
        assert_eq!(
            fs::read(&record).expect("its record"),
            stood,
            "{wrong:?} left its record as it stood"
        );
    }

    let said = reviews(&["--owner", "jsama"]);
    assert!(
        said.status.success(),
        "{}",
        String::from_utf8_lossy(&said.stderr)
    );
    assert!(items().is_empty(), "owners named with no item clear them");
}
