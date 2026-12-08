//! The tests of how ready takes a head no round read: one of ours merges
//! on its green gate, and one adding a pin not vouched for as ours, or
//! changing what judges this, waits for a round.

use std::fs;

use super::super::*;
use super::{mirror, unmerged};
use crate::tests::git_in;

/// How ready takes `head` in `repo` against `main`, which no round read,
/// its change moving `files`, asking `asks` about a pin.
fn taken(
    repo: &Path,
    (head, main, files): (&str, &str, &[&str]),
    asks: &pins::tests::Fake,
) -> Result<Option<String>, String> {
    let files: Vec<String> = files.iter().map(|file| (*file).to_owned()).collect();
    beside(judged_in_repo(
        repo,
        (head, main, &files),
        || Ok(HashSet::new()),
        || mirror(&[], &[], &[]),
        asks,
    ))
}

// A lock-only pin declined, a pin beside another file, and a lock whose
// change git can't read each bring in what no session of ours wrote, so
// each waits for a round.
#[test]
fn an_unread_head_moving_pins_not_ours_waits() {
    let lock = pins::LOCK;
    let (repo, head) = pins::tests::pinned_to_b("taken-declined", None);
    let declined = taken(&repo, (&head, "main", &[lock]), &unmerged());
    assert!(
        declined.as_ref().is_err_and(
            |why| why.contains("moves only flake.lock") && why.contains("ask ready again")
        ),
        "a declined pin, unread, went on: {declined:?}"
    );
    let unreadable = taken(&repo, (&head, "no-such-main", &[lock]), &unmerged());
    assert!(
        unreadable
            .as_ref()
            .is_err_and(|why| why.contains("ask ready again")),
        "a lock whose change git couldn't read went on: {unreadable:?}"
    );
    fs::remove_dir_all(&repo).unwrap();
    let (repo, head) = pins::tests::pinned_to_b("taken-lock-beside", Some("module.nix"));
    let vouching = pins::tests::Fake::vouching();
    let beside_lock = taken(&repo, (&head, "main", &[lock, "module.nix"]), &vouching);
    assert!(
        beside_lock
            .as_ref()
            .is_err_and(|why| why.contains("adds a line that pins")
                && why.contains("flake.lock: ")
                && why.contains("ask ready again")),
        "a pin beside another file, unread, went on: {beside_lock:?}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

// A flake.nix can move an input's url with its lock left stale, a nested
// flake or a crate has a lock of its own, and any .nix file can fetch by a
// hash: each line pins code from elsewhere, so each head waits for a round,
// whatever file it's in.
#[test]
fn an_unread_head_adding_any_pin_waits() {
    for (file, line) in [
        ("flake.nix", "  inputs.x.url = \"github:a/b\";"),
        (
            "tools/x/flake.lock",
            r#"{"nodes":{"x":{"narHash":"sha256-x"}}}"#,
        ),
        ("tools/x/Cargo.lock", "checksum = \"0abc\""),
        (
            "hardware/x/kernel.nix",
            "src = fetchurl { url = \"https://x\"; hash = \"\"; };",
        ),
        ("modules/x/nixos.nix", "    vendorHash = \"sha256-x\";"),
        (
            "modules/x/package-lock.json",
            r#"  "integrity": "sha512-x","#,
        ),
    ] {
        let repo = pinned_then_put_back(&format!("taken-pin-{}", file.replace('/', "-")));
        let path = repo.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, format!("{line}\n")).unwrap();
        let head = committed(&repo, "pin");
        let waits = taken(&repo, (&head, "main", &[file, "module.nix"]), &unmerged());
        assert!(
            waits.as_ref().is_err_and(
                |why| why.contains(&format!("({file}: ")) && why.contains("ask ready again")
            ),
            "a head adding {line} to {file}, unread, went on: {waits:?}"
        );
        fs::remove_dir_all(&repo).unwrap();
    }
}

// A lock deleted re-locks at the build, and a crate's git source names its
// commit in a form no key reads, so a head touching a flake.nix, a
// flake.lock or a Cargo.lock waits by the file's name, adding no pin line.
#[test]
fn an_unread_head_touching_a_pinning_file_waits_by_its_name() {
    let repo = pinned_then_put_back("taken-lock-deleted");
    git_in(&repo, &["rm", "-q", pins::LOCK]);
    git_in(&repo, &["commit", "-qm", "unlock"]);
    let head = git_in(&repo, &["rev-parse", "HEAD"]);
    let waits = taken(
        &repo,
        (&head, "main", &[pins::LOCK, "module.nix"]),
        &unmerged(),
    );
    assert!(
        waits.as_ref().is_err_and(|why| why.contains("touches flake.lock")
            && why.contains("ask ready again")),
        "a head deleting the lock, unread, went on: {waits:?}"
    );
    fs::remove_dir_all(&repo).unwrap();
    let repo = pinned_then_put_back("taken-crate-source");
    let lock = "tools/x/Cargo.lock";
    fs::create_dir_all(repo.join("tools/x")).unwrap();
    fs::write(repo.join(lock), "source = \"git+https://x?rev=y#y\"\n").unwrap();
    let head = committed(&repo, "crate");
    let waits = taken(&repo, (&head, "main", &[lock, "module.nix"]), &unmerged());
    assert!(
        waits
            .as_ref()
            .is_err_and(|why| why.contains(&format!("touches {lock}"))),
        "a head adding a crate's git source, unread, went on: {waits:?}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

// Neither a binary file nor the head's own `.gitattributes` marking every
// file `-diff` hides an added pin, since every file is read as text.
#[test]
fn an_unread_head_hiding_a_pin_from_diff_waits() {
    for (name, attributes, file, body) in [
        ("taken-binary", None, "blob.bin", "a\0b\nurl = \"x\";\n"),
        (
            "taken-no-diff",
            Some("* -diff\n"),
            "x.nix",
            "url = \"x\";\n",
        ),
    ] {
        let repo = pinned_then_put_back(name);
        if let Some(attributes) = attributes {
            fs::write(repo.join(".gitattributes"), attributes).unwrap();
        }
        fs::write(repo.join(file), body).unwrap();
        let head = committed(&repo, "hidden");
        let waits = taken(&repo, (&head, "main", &[file, "module.nix"]), &unmerged());
        assert!(
            waits
                .as_ref()
                .is_err_and(|why| why.contains(&format!("({file}: "))),
            "a pin {file} hid from diff, unread, went on: {waits:?}"
        );
        fs::remove_dir_all(&repo).unwrap();
    }
}

// What judges whether a head needs a round can't be changed unread, or a
// head could widen the gate it passes through.
#[test]
fn an_unread_head_changing_the_gate_waits() {
    let repo = pinned_then_put_back("taken-the-gate");
    let head = git_in(&repo, &["rev-parse", "HEAD"]);
    assert_eq!(
        THE_GATE,
        [
            "tools/merge-net/src/earlier/pins.rs",
            "tools/merge-net/src/earlier/same.rs",
            "tools/merge-net/src/gits.rs",
        ],
        "a file that judges whether a head needs a round left those a head can't \
         change unread, or one joined them unsaid here"
    );
    for gate in THE_GATE {
        let waits = taken(&repo, (&head, "main", &[gate]), &unmerged());
        assert!(
            waits
                .as_ref()
                .is_err_and(|why| why.contains(gate) && why.contains("ask ready again")),
            "a head changing {gate}, unread, went on: {waits:?}"
        );
    }
    fs::remove_dir_all(&repo).unwrap();
}

// A lock renamed away is still one touched, and a path git would quote is
// named as the tree has it.
#[test]
fn a_head_names_each_file_it_touches_as_the_tree_has_it() {
    let repo = pinned_then_put_back("taken-renamed");
    fs::write(repo.join("a \"quoted\"\tpath.nix"), "{ }\n").unwrap();
    git_in(&repo, &["add", "."]);
    git_in(&repo, &["mv", pins::LOCK, "lock.old"]);
    git_in(&repo, &["commit", "-qm", "rename"]);
    let renamed = git_in(&repo, &["rev-parse", "HEAD"]);
    let files = crate::touched_in(&repo, "main", &renamed).unwrap();
    assert!(
        files.iter().any(|file| file == pins::LOCK),
        "a lock renamed away wasn't named as touched: {files:?}"
    );
    assert!(
        files.iter().any(|file| file == "a \"quoted\"\tpath.nix"),
        "a path git quotes wasn't named as the tree has it: {files:?}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

// A pin is read wherever a key can stand, and a name merely holding a pin's
// word, a comparison or Rust's `let` isn't taken for one.
#[test]
fn a_pin_is_a_key_given_a_value() {
    for line in [
        "url = \"x\";",
        "  inputs.nixpkgs.url = \"github:NixOS/nixpkgs\";",
        "src = fetchFromGitHub { owner = \"a\"; rev = \"b\"; hash = \"\"; };",
        r#"{"locked":{"narHash":"sha256-x","rev":"y"}}"#,
        "outputHash = \"x\";",
        "cargoHash=\"x\";",
        "tag = \"v1\"",
        r#"  "resolved": "https://registry","#,
        r#""url" = "x";"#,
    ] {
        assert!(sets_a_pin(line), "{line} wasn't read as a pin");
    }
    for line in [
        "let url = format!(\"{base}/x\");",
        "if rev == wanted {",
        "urlFor = x;",
        "# the url = below",
        "{ hashing = 1; }",
        "  description = \"a hash\";",
    ] {
        assert!(!sets_a_pin(line), "{line} was read as a pin");
    }
}

// An unread head of ours that adds no pin merges on its green gate (Joel,
// 2 December), told so rather than to wait, though it holds a pin's word
// that sets none.
#[test]
fn an_unread_head_of_ours_merges_on_its_gate() {
    let repo = pinned_then_put_back("taken-ours");
    fs::write(repo.join("src.rs"), "let url = base.join(\"x\");\n").unwrap();
    let head = committed(&repo, "ours");
    let told = taken(
        &repo,
        (&head, "main", &["module.nix", "src.rs"]),
        &unmerged(),
    );
    let Ok(Some(said)) = &told else {
        panic!("an unread head of ours wasn't told it merges: {told:?}");
    };
    assert!(
        said.starts_with(&seen::unread(short(&head)))
            && said.contains("merges on its green gate")
            && !said.contains("ask ready again"),
        "an unread head of ours was told to wait: {said}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

/// The head of `repo` once all its files are committed as `subject`.
fn committed(repo: &Path, subject: &str) -> String {
    git_in(repo, &["add", "."]);
    git_in(repo, &["commit", "-qm", subject]);
    git_in(repo, &["rev-parse", "HEAD"])
}

/// A repo whose head, on `main`'s branch, moves module.nix alone: the
/// pin beside it is put back as main had it.
fn pinned_then_put_back(name: &str) -> std::path::PathBuf {
    let (repo, _) = pins::tests::pinned_to_b(name, Some("module.nix"));
    git_in(&repo, &["checkout", "-q", "main", "--", pins::LOCK]);
    git_in(&repo, &["commit", "-qm", "unpin"]);
    repo
}
