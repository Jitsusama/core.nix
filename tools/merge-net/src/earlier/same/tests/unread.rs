//! The tests of how ready takes a head no round read: one of ours merges
//! on its green gate, and one adding a pin not vouched for as ours, or
//! changing what judges this, waits for a round.

use std::fs;

use super::super::*;
use super::{mirror, round, unmerged};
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
            "tools/merge-net/src/earlier/critical.rs",
            "tools/merge-net/src/earlier/patch.rs",
            "tools/merge-net/src/earlier/pins.rs",
            "tools/merge-net/src/earlier/same.rs",
            "tools/merge-net/src/earlier/seen.rs",
            "tools/merge-net/src/earlier/under.rs",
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

/// How ready takes `head` in `repo`, which moves the lock and
/// module.nix from main, by the `rounds` this machine holds and the
/// commits a mirror's `mirrored`, where the round under the head left
/// a `critical` finding nobody decided, or none.
fn taken_past(
    repo: &Path,
    head: &str,
    rounds: &[seen::Read],
    mirrored: &[&str],
    critical: bool,
) -> Result<Option<String>, String> {
    let files = [pins::LOCK.to_owned(), "module.nix".to_owned()];
    let rounds = rounds.iter().cloned().collect();
    let peers: &[&str] = if mirrored.is_empty() { &[] } else { &["peer"] };
    let judged = judged_in_repo(
        repo,
        (head, "main", &files),
        || Ok(rounds),
        || mirror(mirrored, peers, &[]),
        &pins::tests::Fake::vouching(),
    );
    beside(judged.map_err(|unread| under::stood(unread, |_| critical)))
}

/// Files to write in a case's repo, each a name and its words.
type Files<'a> = &'a [(&'a str, &'a str)];

/// What a head is told that a round of `read`, under it, stands in for.
fn told_past(read: &str, head: &str) -> String {
    format!(
        "; a round did read {}, a commit under it, in full, and each file {} pins or \
         judges by merges as that round read it, so what it pins was read; it merges on \
         its green gate all the same, and a council (review_ask) at this head runs \
         beside it, its findings the next change",
        short(read),
        short(head)
    )
}

/// Main, in `repo`, once it holds `body` as `file`, with the branch
/// `pin` checked out again.
fn main_moves(repo: &Path, file: &str, body: &str) {
    git_in(repo, &["checkout", "-q", "main"]);
    fs::write(repo.join(file), body).unwrap();
    committed(repo, "main moves");
    git_in(repo, &["checkout", "-q", "pin"]);
}

// 8 December: a head added comment lines to one .nix file past the
// commit of a lock cut that its council had read, and waited for a
// second council of four, which read no pin the first hadn't.
#[test]
fn a_head_past_a_commit_a_round_read_by_nothing_that_pins_merges_on_its_gate() {
    let (repo, read) = pins::tests::pinned_to_b("taken-under", Some("module.nix"));
    fs::write(repo.join("notes.nix"), "# the url = below is main's\n").unwrap();
    committed(&repo, "a comment");
    fs::write(repo.join("src.rs"), "let url = base.join(\"x\");\n").unwrap();
    let head = committed(&repo, "ours");
    let main = git_in(&repo, &["rev-parse", "main"]);
    let here = taken_past(&repo, &head, &[round(&read, None)], &[], false);
    // Asked below the repository's top, as from a crate's folder.
    let below = repo.join("below");
    fs::create_dir_all(&below).unwrap();
    let below = taken_past(&below, &head, &[round(&read, None)], &[], false);
    let ranged = taken_past(&repo, &head, &[round(&read, Some(&main))], &[], false);
    let mirrored = taken_past(&repo, &head, &[], &[&read], false);
    let objected = taken_past(&repo, &head, &[round(&read, None)], &[], true);
    // A pin in a file whose name holds a space, which a patch names
    // with a tab after it, is looked for by the name the tree has, and
    // so is one whose name begins with a space, the first git lists.
    fs::create_dir_all(repo.join("hardware")).unwrap();
    let fetch = "src = fetchurl { url = \"https://x\"; hash = \"\"; };\n";
    fs::write(repo.join("hardware/a b.nix"), fetch).unwrap();
    fs::write(repo.join(" lead.nix"), fetch).unwrap();
    let spaced = committed(&repo, "a pin");
    fs::write(repo.join("notes.nix"), "# another\n").unwrap();
    let past = committed(&repo, "another comment");
    let named = taken_past(&repo, &past, &[round(&spaced, None)], &[], false);
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        named,
        Ok(Some(format!(
            "{}{}",
            seen::unread(short(&past)),
            told_past(&spaced, &past)
        ))),
        "pins in files whose names hold a space or begin with one, as the round \
         read them, weren't found as read"
    );
    let unasked = Unread::Under {
        read: read.clone(),
        told: "told".to_owned(),
        held: "held".to_owned(),
    };
    assert_eq!(
        beside(Err(unasked)),
        Err("held".to_owned()),
        "a head a round under it stands in for went on with no critical finding \
         asked after"
    );
    let told = format!("{}{}", seen::unread(short(&head)), told_past(&read, &head));
    assert_eq!(
        [here, below, ranged],
        [
            Ok(Some(told.clone())),
            Ok(Some(told.clone())),
            Ok(Some(told))
        ],
        "a head past a commit a round read, from main, by files that pin nothing, \
         waited for a second round, or wasn't told which commit was read"
    );
    // A mirror carries no findings, so what its round objected to
    // can't be asked after.
    assert!(
        mirrored.as_ref().is_err_and(|why| {
            why.contains("ask ready again") && !why.contains("a round did read")
        }),
        "a round of the commit under the head that only a mirror holds, whose \
         findings can't be asked after, stood in: {mirrored:?}"
    );
    assert!(
        objected.as_ref().is_err_and(|why| {
            why.contains("ask ready again")
                && why.ends_with(&format!(
                    "; a round did read {}, a commit under it, but left a critical \
                     finding there that nobody decided, or one that can't be read, so \
                     it doesn't stand in for the round at this head",
                    short(&read)
                ))
        }),
        "a round that left a critical finding at the commit it read stood in for \
         the round at the head: {objected:?}"
    );
}

// What the head's change pins or judges by past the commit a round
// read is unread, so it waits for a round as any unread pin does: a
// pin by a line, in one file or beside another, by a pinning file's
// name, a file that judges this, a pin the round read as a comment,
// which the head then makes live by removals alone, and one in a file
// whose name git can't be asked after again.
#[test]
fn a_head_past_a_commit_a_round_read_by_a_pin_or_a_judge_waits() {
    let fetch = "src = fetchurl { url = \"https://x\"; hash = \"\"; };\n";
    let inert = format!("/*\n{fetch}*/\n");
    let rows: [(&str, Files, Files); 8] = [
        // A name git quotes can't be asked after again, so it waits.
        (
            "under-quoted",
            &[("hardware/a\"b.nix", fetch)],
            &[("notes.nix", "# a note\n")],
        ),
        // Nor can it be taken for a file whose own name is the quoted
        // one's, which the round read and the head left alone.
        (
            "under-decoy",
            &[
                ("hardware/a\"b.nix", fetch),
                ("\"b/hardware/a\\\"b.nix\"", "# a decoy\n"),
            ],
            &[(
                "hardware/a\"b.nix",
                "src = fetchurl { url = \"https://y\"; };\n",
            )],
        ),
        ("under-line", &[], &[("hardware/kernel.nix", fetch)]),
        (
            "under-two",
            &[],
            &[("notes.nix", "# a note\n"), ("hardware/a b.nix", fetch)],
        ),
        ("under-lock", &[], &[(pins::LOCK, "{\"nodes\":{}}\n")]),
        (
            "under-named",
            &[],
            &[("tools/x/Cargo.lock", "source = \"git+https://x\"\n")],
        ),
        ("under-gate", &[], &[(THE_GATE[5], "// widened\n")]),
        (
            "under-live",
            &[("hardware/kernel.nix", &inert)],
            &[("hardware/kernel.nix", fetch)],
        ),
    ];
    for (name, before, after) in rows {
        let (repo, mut read) = pins::tests::pinned_to_b(name, Some("module.nix"));
        let write = |files: Files| {
            for (file, body) in files {
                let path = repo.join(file);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(&path, body).unwrap();
            }
        };
        if !before.is_empty() {
            write(before);
            read = committed(&repo, "read");
        }
        write(after);
        let head = committed(&repo, "more");
        let waits = taken_past(&repo, &head, &[round(&read, None)], &[], false);
        // Below the repository's top a file asked after by name is
        // looked for from that folder, where there is none.
        let below = repo.join("below");
        fs::create_dir_all(&below).unwrap();
        let below = taken_past(&below, &head, &[round(&read, None)], &[], false);
        fs::remove_dir_all(&repo).unwrap();
        for waits in [waits, below] {
            assert!(
                waits
                    .as_ref()
                    .is_err_and(|why| why.contains("ask ready again")),
                "a head that changed {after:?} past the commit a round read went on: \
                 {waits:?}"
            );
        }
    }
}

// A round counts only where it read the commit's whole change and the
// commit is the head's own: one that read from partway up the branch
// read less than the pins, and a commit elsewhere isn't under the head.
// The newest commit read in full that stands in is the one named, past
// one read only partway and one whose lock the head has since put back.
#[test]
fn a_round_that_read_less_than_the_commit_under_the_head_doesnt_count() {
    let (repo, read) = pins::tests::pinned_to_b("under-partway", Some("module.nix"));
    fs::write(repo.join("notes.nix"), "# one\n").unwrap();
    let above = committed(&repo, "one");
    let lock = fs::read_to_string(repo.join(pins::LOCK)).unwrap();
    fs::write(repo.join(pins::LOCK), "{\"nodes\":{}}\n").unwrap();
    let relocked = committed(&repo, "another lock");
    fs::write(repo.join(pins::LOCK), lock).unwrap();
    fs::write(repo.join("notes.nix"), "# two\n").unwrap();
    let head = committed(&repo, "two");
    git_in(&repo, &["checkout", "-q", "-b", "elsewhere", &read]);
    fs::write(repo.join("other.nix"), "# other\n").unwrap();
    let elsewhere = committed(&repo, "elsewhere");
    let partway = taken_past(&repo, &head, &[round(&above, Some(&read))], &[], false);
    let aside = taken_past(&repo, &head, &[round(&elsewhere, None)], &[], false);
    let none = taken_past(&repo, &head, &[], &[], false);
    let older = taken_past(
        &repo,
        &head,
        &[
            round(&relocked, None),
            round(&above, Some(&read)),
            round(&read, None),
        ],
        &[],
        false,
    );
    let both = [round(&above, None), round(&read, None)];
    let newest = taken_past(&repo, &head, &both, &[], false);
    // A head whose change pins by no file is held for no pin, so no
    // round under it has one to have read.
    git_in(&repo, &["checkout", "-q", "-b", "plain", "main"]);
    fs::write(repo.join("plain.md"), "one\n").unwrap();
    let first = committed(&repo, "plain");
    fs::write(repo.join("plain.md"), "two\n").unwrap();
    let second = committed(&repo, "plainer");
    let unpinned = under::read_under(&repo, &second, "main", &[round(&first, None)].into());
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        unpinned, None,
        "a round under a head that pins by no file stood in for one"
    );
    assert_eq!(
        newest,
        Ok(Some(format!(
            "{}{}",
            seen::unread(short(&head)),
            told_past(&above, &head)
        ))),
        "of two commits rounds read in full that stand in, the older was named"
    );
    for (waits, how) in [
        (partway, "read only from partway up the branch"),
        (aside, "read a commit that isn't under the head"),
        (none, "read nothing"),
    ] {
        assert!(
            waits.as_ref().is_err_and(
                |why| why.contains("adds a line that pins") && why.contains("ask ready again")
            ),
            "a head whose rounds {how} went on: {waits:?}"
        );
    }
    assert_eq!(
        older,
        Ok(Some(format!(
            "{}{}",
            seen::unread(short(&head)),
            told_past(&read, &head)
        ))),
        "the commit named as read wasn't the newest whose round read it in full and \
         whose pins the head still holds"
    );
}

// What merges is the head against main as it is now, and the round
// read its commit against the main of its day. A head that took main
// in holds what it pins as the round read it where main moved none of
// that. One that took in a main that moved the lock, and kept its own,
// holds the lock as the round saw it too, but merging it puts main's
// lock back unread, so it waits.
#[test]
fn a_head_that_took_main_in_is_read_under_only_where_main_moved_no_pin_of_its() {
    let (repo, read) = pins::tests::pinned_to_b("under-main-in", Some("module.nix"));
    fs::write(repo.join("notes.nix"), "# a note\n").unwrap();
    committed(&repo, "a comment");
    main_moves(&repo, "other.nix", "# main's\n");
    git_in(
        &repo,
        &["merge", "-q", "--no-ff", "-m", "take main in", "main"],
    );
    let took = git_in(&repo, &["rev-parse", "HEAD"]);
    let stands = taken_past(&repo, &took, &[round(&read, None)], &[], false);
    main_moves(&repo, pins::LOCK, "{\"nodes\":{}}\n");
    git_in(
        &repo,
        &["merge", "-q", "-s", "ours", "-m", "keep our lock", "main"],
    );
    let kept = git_in(&repo, &["rev-parse", "HEAD"]);
    let same_lock = git_in(
        &repo,
        &["diff", "--name-only", &read, &kept, "--", pins::LOCK],
    );
    let waits = taken_past(&repo, &kept, &[round(&read, None)], &[], false);
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        stands,
        Ok(Some(format!(
            "{}{}",
            seen::unread(short(&took)),
            told_past(&read, &took)
        ))),
        "a head that took in a main that moved no pin of its waited for a second round"
    );
    assert_eq!(
        same_lock, "",
        "the head doesn't hold the lock as the commit read did"
    );
    assert!(
        waits
            .as_ref()
            .is_err_and(|why| why.contains("ask ready again")),
        "a head that put main's lock back as the commit a round read had it went on: \
         {waits:?}"
    );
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

// A file's name is read from git's patch, where a head's own lines can
// pass for one: a removed line reading `-- x` and an added one reading
// `++ b/NAME` look like a file's two names. Read as that, the pin the
// head adds after them is booked to a file the round did read, which
// the head left alone, and the file it is in is never looked at.
#[test]
fn a_pin_the_heads_own_lines_book_to_a_file_the_round_read_waits() {
    let (repo, _) = pins::tests::pinned_to_b("under-forged", Some("module.nix"));
    main_moves(&repo, "list.nix", "-- module.nix\n");
    git_in(
        &repo,
        &["merge", "-q", "--no-ff", "-m", "take main in", "main"],
    );
    fs::write(repo.join("notes.nix"), "# a note\n").unwrap();
    let read = committed(&repo, "a comment");
    fs::write(repo.join("notes.nix"), "# another\n").unwrap();
    let past = committed(&repo, "another comment");
    let stands = taken_past(&repo, &past, &[round(&read, None)], &[], false);
    // The two lines follow one another in the patch, as a file's
    // names do.
    let fetch = "src = fetchurl { url = \"https://x\"; hash = \"\"; };";
    fs::write(repo.join("list.nix"), format!("++ b/module.nix\n{fetch}")).unwrap();
    let head = committed(&repo, "a pin under another file's name");
    let waits = taken_past(&repo, &head, &[round(&read, None)], &[], false);
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        stands,
        Ok(Some(format!(
            "{}{}",
            seen::unread(short(&past)),
            told_past(&read, &past)
        ))),
        "a head past a commit a round read, with main taken in under it, waited"
    );
    assert!(
        waits
            .as_ref()
            .is_err_and(|why| why.contains("ask ready again")),
        "a pin booked by the head's own lines to a file the round read went on: {waits:?}"
    );
}

// A head stacked on a change that has since merged, and that took main
// in before it did, meets main at two commits. Git names whichever it
// likes as the base, and from the lower change's own commit a lock
// the head kept over main's reads as one main never moved.
#[test]
fn a_head_that_meets_main_at_two_commits_isnt_read_under() {
    let (repo, lower) = pins::tests::pinned_to_b("under-crossed", Some("module.nix"));
    let began = git_in(&repo, &["rev-parse", "main"]);
    fs::write(repo.join(pins::LOCK), "{\"nodes\":{\"ours\":{}}}\n").unwrap();
    let read = committed(&repo, "our lock");
    let once = under::base(&repo, "main", &read);
    main_moves(&repo, pins::LOCK, "{\"nodes\":{}}\n");
    git_in(
        &repo,
        &["merge", "-q", "-s", "ours", "-m", "keep our lock", "main"],
    );
    // The change below lands, by a merge, as main takes them.
    git_in(&repo, &["checkout", "-q", "main"]);
    let lands = [
        "merge",
        "-q",
        "-s",
        "ours",
        "--no-ff",
        "-m",
        "the lower lands",
    ];
    git_in(&repo, &[&lands[..], &[&lower]].concat());
    git_in(&repo, &["checkout", "-q", "pin"]);
    let head = git_in(&repo, &["rev-parse", "HEAD"]);
    let twice = under::base(&repo, "main", &head);
    let waits = taken_past(&repo, &head, &[round(&read, None)], &[], false);
    // Once it takes main in again it meets main at one commit, but the
    // commit a round read under it still met main at two.
    git_in(
        &repo,
        &["merge", "-q", "-s", "ours", "-m", "keep it again", "main"],
    );
    fs::write(repo.join("notes.nix"), "# a note\n").unwrap();
    let again = committed(&repo, "a comment");
    let met = under::base(&repo, "main", &again);
    let unsure = taken_past(&repo, &again, &[round(&head, None)], &[], false);
    let landed = git_in(&repo, &["rev-parse", "main"]);
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(met, Ok(landed), "a head that took main in met it elsewhere");
    assert!(
        unsure
            .as_ref()
            .is_err_and(|why| why.contains("ask ready again")),
        "a round of a commit that meets main at two commits stood in: {unsure:?}"
    );
    assert_eq!(
        once,
        Ok(began),
        "a head off main at one commit met it elsewhere"
    );
    assert!(
        twice
            .as_ref()
            .is_err_and(|why| why.ends_with("at one commit alone")),
        "a head that meets main at two commits was given one as its base: {twice:?}"
    );
    assert!(
        waits
            .as_ref()
            .is_err_and(|why| why.contains("ask ready again")),
        "a head that meets main at two commits, its lock kept over main's, went on: \
         {waits:?}"
    );
}

// The gate itself reads a head's change from where it meets main. A
// head stacked on a change that landed after the head took main in
// meets main at two commits, and from the lower change's own commit
// what the head kept over main's shows as no change at all.
#[test]
fn an_unread_head_that_meets_main_at_two_commits_waits() {
    let (repo, lower) = pins::tests::pinned_to_b("taken-crossed", Some("module.nix"));
    main_moves(&repo, "other.nix", "# main's\n");
    git_in(
        &repo,
        &["merge", "-q", "--no-ff", "-m", "take main in", "main"],
    );
    fs::write(repo.join("notes.nix"), "# a note\n").unwrap();
    let head = committed(&repo, "a comment");
    git_in(&repo, &["checkout", "-q", "main"]);
    let lands = ["merge", "-q", "--no-ff", "-m", "the lower lands"];
    git_in(&repo, &[&lands[..], &[&lower]].concat());
    git_in(&repo, &["checkout", "-q", "pin"]);
    let waits = taken(&repo, (&head, "main", &["notes.nix"]), &unmerged());
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        waits.as_ref().is_err_and(|why| {
            why.contains("at one commit alone") && why.contains("ask ready again")
        }),
        "an unread head that meets main at two commits went on: {waits:?}"
    );
}
