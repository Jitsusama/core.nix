use super::*;

use std::process::Command;

/// A git tree of the test's own, whose commits it makes by name.
struct Tree {
    folder: tempfile::TempDir,
}

impl Tree {
    fn new() -> Self {
        Self::of("sha1")
    }

    /// One whose objects are named by `format`'s hashes.
    fn of(format: &str) -> Self {
        let tree = Self {
            folder: tempfile::tempdir().expect("no folder for a tree"),
        };
        let format = format!("--object-format={format}");
        tree.said(&["init", "-q", "-b", "main", &format]);
        tree
    }

    fn top(&self) -> &Path {
        self.folder.path()
    }

    /// git's answer in the tree, as one person at one time, failing the
    /// test when git does.
    fn said(&self, arguments: &[&str]) -> String {
        let output = Command::new("git")
            .arg("-C")
            .arg(self.top())
            .args(arguments)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_AUTHOR_NAME", "someone")
            .env("GIT_AUTHOR_EMAIL", "someone@example.com")
            .env("GIT_AUTHOR_DATE", "2026-11-12T10:00:00Z")
            .env("GIT_COMMITTER_NAME", "someone")
            .env("GIT_COMMITTER_EMAIL", "someone@example.com")
            .env("GIT_COMMITTER_DATE", "2026-11-12T10:00:00Z")
            .output()
            .expect("git didn't start");
        assert!(
            output.status.success(),
            "git {arguments:?} failed: {output:?}"
        );
        String::from_utf8_lossy(&output.stdout).trim().to_owned()
    }

    /// A commit writing `text` to `file`, its id.
    fn wrote(&self, file: &str, text: &str, subject: &str) -> String {
        let path = self.top().join(file);
        fs::create_dir_all(path.parent().expect("a file with no folder"))
            .expect("no folder for the file");
        fs::write(&path, text).expect("the file wasn't written");
        self.said(&["add", file]);
        self.said(&["commit", "-q", "-m", subject]);
        self.said(&["rev-parse", "HEAD"])
    }

    /// `commit` again with a signature in its header, as a forge signs
    /// main's merges, and as a session can write one: its id.
    fn signed(&self, commit: &str) -> String {
        let whole = self.said(&["cat-file", "commit", commit]);
        let (header, message) = whole.split_once("\n\n").expect("a commit with no message");
        let file = self.top().join(".git/signed");
        fs::write(
            &file,
            format!(
                "{header}\ngpgsig -----BEGIN PGP SIGNATURE-----\n \n iQEzBAABCAAdFiEE\n \
                 -----END PGP SIGNATURE-----\n\n{message}\n"
            ),
        )
        .expect("the signed commit wasn't written");
        self.said(&["hash-object", "-t", "commit", "-w", ".git/signed"])
    }

    /// Have the tree's config and attributes, which a fenced session can
    /// write, name a program of its own in `folder` for each thing git
    /// starts of a merge or of a commit it reads or makes, so what ran
    /// says which (`testing::planted`): a merge driver for every file, by
    /// its git folder's attributes; a filter for every file, by its
    /// files' own; and the program that checks a signature, or makes one
    /// for each commit.
    fn plants(&self, folder: &Path) {
        let planted = |role: &str| crate::testing::planted(folder, role);
        for (key, value) in [
            ("merge.planted.driver", planted("driver")),
            ("merge.renormalize", "true".to_owned()),
            ("filter.planted.clean", format!("{}; cat", planted("clean"))),
            (
                "filter.planted.smudge",
                format!("{}; cat", planted("smudge")),
            ),
            ("log.showSignature", "true".to_owned()),
            ("commit.gpgSign", "true".to_owned()),
            ("gpg.program", planted("gpg")),
        ] {
            self.said(&["config", key, &value]);
        }
        for (attributes, asks) in [
            (".git/info/attributes", "* merge=planted\n"),
            (".gitattributes", "* filter=planted\n"),
        ] {
            fs::write(self.top().join(attributes), asks).expect("the attributes weren't written");
        }
    }
}

/// Fail unless git, asked `each` in `tree`'s own repository, runs every
/// one of `roles` planted in `folder`: a plant that never fires would
/// pass each case that says nothing ran.
fn fires_in_its_own(tree: &Tree, folder: &Path, each: &[&[&str]], roles: &[&str]) {
    for arguments in each {
        tree.said(arguments);
    }
    let own = crate::testing::ran(folder);
    for role in roles {
        assert!(
            own.iter().any(|one| one.as_str() == *role),
            "git in the tree's own repository never ran the {role} planted, only {own:?}"
        );
    }
}

/// main with a kept head, a newer one that moved `moved`, and a change on
/// the newer one touching `modules/one/a`: the kept head, the base and the
/// change's head.
fn moved_since_kept(tree: &Tree, moved: &str) -> (String, String, String) {
    tree.wrote("modules/one/a", "one\n", "start");
    let kept = tree.wrote("modules/two/b", "two\n", "kept");
    let base = tree.wrote(moved, "moved\n", "main moves");
    tree.said(&["checkout", "-q", "-b", "change"]);
    tree.wrote("modules/one/a", "one, changed\n", "change one");
    let head = tree.wrote("modules/one/c", "new\n", "add to one");
    tree.said(&["checkout", "-q", "main"]);
    (kept, base, head)
}

/// The lines of the file main and a change both move in [`both_moved`].
const LINES: &str = "1\n2\n3\n4\n5\n6\n7\n8\n";

/// main and a change that each moved one end of `modules/one/a`, so a
/// replay merges the file's two sides: the base, the change's head and
/// main's.
fn both_moved(tree: &Tree) -> (String, String, String) {
    let base = tree.wrote("modules/one/a", LINES, "start");
    tree.said(&["checkout", "-q", "-b", "change"]);
    let head = tree.wrote("modules/one/a", &LINES.replace('1', "one"), "change one");
    tree.said(&["checkout", "-q", "main"]);
    let kept_head = tree.wrote("modules/one/a", &LINES.replace('8', "eight"), "main moves");
    (base, head, kept_head)
}

/// Fail unless `modules/one/a` at `commit` holds what main and the
/// change of [`both_moved`] each moved.
fn holds_both_moves(tree: &Tree, commit: &str) {
    assert_eq!(
        tree.said(&["cat-file", "-p", &format!("{commit}:modules/one/a")]),
        LINES.replace('1', "one").replace('8', "eight").trim(),
        "the file both moved isn't git's own merge of the two"
    );
}

fn kept(heads: &[&str]) -> HashSet<String> {
    heads.iter().map(|head| (*head).to_owned()).collect()
}

/// `head`'s change from `base` replayed in `scratch` onto `onto`, the
/// one head of main's that's kept.
fn onto_kept(
    tree: &Tree,
    base: &str,
    head: &str,
    onto: &str,
    scratch: &Path,
) -> Result<Option<Replayed>, String> {
    replayed(tree.top(), base, head, "main", &kept(&[onto]), scratch)
}

#[test]
fn only_a_bases_checks_for_the_system_are_kept() {
    let base = "a".repeat(40);
    let listing = format!(
        "{base}-x86_64-linux.json\n{other}-x86_64-linux.reads.json\n\
         {other}-aarch64-darwin.json\nshort-x86_64-linux.json\n{base}-x86_64-linux.writing\n",
        other = "b".repeat(40)
    );
    assert_eq!(
        kept_in(&listing, "x86_64-linux"),
        kept(&[&base]),
        "kept more or less than the one base's checks for the system"
    );
}

#[test]
fn only_a_trees_checks_for_the_system_are_kept_by_tree() {
    let (base, tree) = ("a".repeat(40), "c".repeat(40));
    let listing = format!(
        "{base}-x86_64-linux.json\ntrees/{tree}-x86_64-linux.json\n\
         trees/{other}-aarch64-darwin.json\ntrees/short-x86_64-linux.json\n",
        other = "b".repeat(40)
    );
    assert_eq!(
        trees_kept_in(&listing, "x86_64-linux"),
        kept(&[&tree]),
        "kept more or less than the one tree's checks for the system"
    );
    assert_eq!(
        kept_in(&listing, "x86_64-linux"),
        kept(&[&base]),
        "a tree was read as a base"
    );
}

#[test]
fn the_listing_names_kept_trees_and_still_lists_bases_without_any() {
    let home = tempfile::tempdir().expect("no folder for a home");
    let cache = home.path().join(".cache/changed-checks");
    fs::create_dir_all(&cache).expect("no cache folder");
    fs::write(cache.join("base-x86_64-linux.json"), "{}").expect("no base kept");
    let listed = || {
        let output = Command::new("sh")
            .args(["-c", LISTING])
            .env("HOME", home.path())
            .env_remove("XDG_CACHE_HOME")
            .output()
            .expect("sh didn't start");
        assert!(output.status.success(), "the listing failed: {output:?}");
        String::from_utf8_lossy(&output.stdout).into_owned()
    };
    assert_eq!(
        listed(),
        "base-x86_64-linux.json\n",
        "a builder keeping no tree"
    );
    fs::create_dir_all(cache.join("trees")).expect("no trees folder");
    fs::write(cache.join("trees/tree-x86_64-linux.json"), "{}").expect("no tree kept");
    assert_eq!(
        listed(),
        "base-x86_64-linux.json\ntrees\ntrees/tree-x86_64-linux.json\n",
        "a builder keeping a tree"
    );
}

#[test]
fn a_main_commit_holding_a_kept_tree_is_kept() {
    let tree = Tree::new();
    tree.wrote("modules/one/a", "one\n", "start");
    let candidate = tree.wrote("modules/two/b", "two\n", "candidate");
    let evaluated = tree.said(&["rev-parse", "HEAD^{tree}"]);
    let landed = tree.said(&["commit-tree", &evaluated, "-p", &candidate, "-m", "landed"]);
    tree.said(&["update-ref", "refs/heads/main", &landed]);
    let later = tree.wrote("modules/three/c", "three\n", "later");
    assert_eq!(
        kept_by_tree(tree.top(), &later, "main", &kept(&[&evaluated])),
        kept(&[&candidate, &landed]),
        "not every main commit holding the kept tree"
    );
    let elsewhere = tree.said(&["commit-tree", &evaluated, "-m", "off main"]);
    assert!(
        kept_by_tree(tree.top(), &elsewhere, "main", &kept(&[&evaluated])).contains(&elsewhere),
        "a base off main holding the kept tree"
    );
    assert!(
        kept_by_tree(tree.top(), &later, "main", &kept(&[])).is_empty(),
        "kept by no tree"
    );
}

#[test]
fn a_change_isnt_checked_where_main_moved_beside_it() {
    let change = ["modules/one/a".to_owned()];
    let none = Crates::default();
    for forward in [false, true] {
        assert!(
            refusal(&["flake.lock".to_owned()], &change, forward, &none).is_some(),
            "a moved lock reaches every check"
        );
        assert!(
            refusal(&["modules/one/z".to_owned()], &change, forward, &none).is_some(),
            "main moved a file in the change's own folder"
        );
        assert_eq!(
            refusal(
                &["modules/two/b".to_owned(), "README.md".to_owned()],
                &change,
                forward,
                &none
            ),
            None,
            "main moved only what the change doesn't reach"
        );
        // 17 December: a module listed on main, in a list of its own
        // file, with the module's folder.
        assert_eq!(
            refusal(
                &[
                    "home-modules.nix".to_owned(),
                    "modules/two/home.nix".to_owned()
                ],
                &change,
                forward,
                &none
            ),
            None,
            "a module main listed, which the change doesn't touch, sent it to its own base"
        );
    }
}

#[test]
fn a_change_is_checked_where_main_moved_its_own_files_as_ready_takes() {
    // 49 of main's 200 merges before 18:30 on 12 November moved the
    // checks' descriptions, then one table, which most changes touched too.
    let change = [
        "check-descriptions/a-check.nix".to_owned(),
        "examples/laptop.nix".to_owned(),
        "modules/one/a".to_owned(),
        "modules/one/checks.nix".to_owned(),
    ];
    let none = Crates::default();
    assert_eq!(
        refusal(
            &["check-descriptions/another-check.nix".to_owned()],
            &change,
            false,
            &none
        ),
        None,
        "refused over another check's description, which no check of the change reads"
    );
    for file in ["examples/laptop.nix", "modules/one/checks.nix"] {
        assert_eq!(
            refusal(&[file.to_owned()], &change, false, &none),
            None,
            "refused over {file}, whose lines ready reads apart"
        );
    }
    // A change listing a module of its own in each list, where main
    // listed another in one: only a list the change touches is beside
    // it, so each is asked of a change that touches it.
    let lists = [
        "darwin-modules.nix",
        "home-modules.nix",
        "nixos-modules.nix",
    ];
    let listing: Vec<String> = lists
        .iter()
        .chain(&["modules/one/home.nix"])
        .map(|file| (*file).to_owned())
        .collect();
    for file in lists {
        assert_eq!(
            refusal(&[file.to_owned()], &listing, false, &none),
            None,
            "refused over {file}, a list of modules ready reads apart"
        );
    }
    assert!(
        refusal(
            &["README.md".to_owned()],
            &["README.md".to_owned()],
            false,
            &none
        )
        .is_some(),
        "replayed back over a file at the top both moved, which ready reads whole"
    );
    assert!(
        refusal(&["modules/one/a".to_owned()], &change, false, &none).is_some(),
        "replayed back over main moving its own code, where ready refuses the pass"
    );
    assert_eq!(
        refusal(&["modules/one/a".to_owned()], &change, true, &none),
        None,
        "refused forward over its own file, where a clean apply is enough"
    );
}

#[test]
fn a_change_is_checked_where_main_moved_only_what_no_build_reads() {
    // On 16 November a gate fell back to evaluating every check because
    // main had moved the net's quarantine list beside a merge-net change,
    // though the net reads that list from main and no build holds it.
    let change = ["tools/merge-net/src/main.rs".to_owned()];
    let none = Crates::default();
    for list in [
        "tools/merge-net/quarantine.json",
        "tools/merge-net/quarantine/vm-a.json",
    ] {
        for forward in [false, true] {
            assert_eq!(
                refusal(&[list.to_owned()], &change, forward, &none),
                None,
                "refused over {list}, which no build reads"
            );
        }
        // The list's own check, whose program is the rule's crate and whose
        // definition is merge-net's checks.nix, judges main's files anew
        // where the change moves either.
        for judge in [
            "modules/quarantine-list/src/lib.rs",
            "tools/merge-net/checks.nix",
        ] {
            // Both directions are refused as judged again, by name, since a
            // judge main moved is refused anyway as a file some build reads.
            let judged = |moved: &str, change: &str| {
                refusal(&[moved.to_owned()], &[change.to_owned()], true, &none)
                    .is_some_and(|why| why.contains("judged again"))
            };
            assert!(
                judged(list, judge),
                "a change to {judge} wasn't judged again over {list}, which the list's check reads"
            );
            // And a change to the list over a judge main moved.
            assert!(
                judged(judge, list),
                "a change to {list} wasn't judged again over {judge}, which main moved"
            );
        }
    }
    assert!(
        refusal(
            &["tools/merge-net/src/kit.rs".to_owned()],
            &change,
            false,
            &none
        )
        .is_some(),
        "main moving merge-net's own code beside the change still refuses"
    );
}

#[test]
fn a_main_head_with_no_change_on_it_is_never_replayed() {
    // On 15 November keep-main's keep of a new main head, whose base is
    // the head itself, went onto the older kept head instead, which had
    // passed already, so from 22:31 no newer main was kept at all.
    let tree = Tree::new();
    let scratch = tempfile::tempdir().expect("no scratch");
    let (kept_head, base, _) = moved_since_kept(&tree, "modules/two/b");
    assert_eq!(
        replayed(
            tree.top(),
            &base,
            &base,
            "main",
            &kept(&[&kept_head]),
            scratch.path()
        ),
        Ok(None),
        "a head kept for itself was replayed onto an older kept one"
    );
}

#[test]
fn a_change_is_replayed_whole_onto_the_kept_main() {
    let tree = Tree::new();
    let scratch = tempfile::tempdir().expect("no scratch");
    let (kept_head, base, head) = moved_since_kept(&tree, "modules/two/b");
    let replay = replayed(
        tree.top(),
        &base,
        &head,
        "main",
        &kept(&[&kept_head]),
        scratch.path(),
    )
    .expect("the replay was refused")
    .expect("nothing was replayed");
    assert_eq!(
        replay.onto, kept_head,
        "replayed onto another than the kept head"
    );
    let patch = |from: &str, to: &str| tree.said(&["diff", from, to]);
    assert_eq!(
        patch(&kept_head, &replay.commit),
        patch(&base, &head),
        "the replay changed what the change does"
    );
    assert_eq!(
        tree.said(&[
            "log",
            "--format=%s%n%an %aI",
            &format!("{kept_head}..{}", replay.commit)
        ]),
        tree.said(&["log", "--format=%s%n%an %aI", &format!("{base}..{head}")]),
        "the replay lost a commit's subject or who made it when"
    );
    let again = replayed(
        tree.top(),
        &base,
        &head,
        "main",
        &kept(&[&kept_head]),
        scratch.path(),
    )
    .expect("the second replay was refused")
    .expect("nothing was replayed the second time");
    assert_eq!(
        again, replay,
        "the same change replayed twice made two commits"
    );
    assert_eq!(
        replayed(
            tree.top(),
            &base,
            &head,
            "main",
            &kept(&[&base]),
            scratch.path()
        ),
        Ok(None),
        "a change whose own base is kept was replayed"
    );
    assert!(
        fs::read_dir(scratch.path())
            .expect("no scratch")
            .next()
            .is_none(),
        "a message was left in the scratch folder"
    );
}

#[test]
fn a_change_isnt_replayed_over_a_move_beside_it() {
    let tree = Tree::new();
    let scratch = tempfile::tempdir().expect("no scratch");
    let (kept_head, base, head) = moved_since_kept(&tree, "modules/one/z");
    let why = replayed(
        tree.top(),
        &base,
        &head,
        "main",
        &kept(&[&kept_head]),
        scratch.path(),
    );
    assert!(
        why.as_ref().is_err_and(|why| why.contains("modules/one/z")),
        "replayed over main moving the change's folder: {why:?}"
    );
}

#[test]
fn a_change_isnt_replayed_back_over_a_crate_its_crate_reads() {
    // On 16 November a change to modules/programs, which reads
    // modules/repos, went back onto a main before 17 repos files moved,
    // and ready refused each pass of it for them, about 12 minutes a run.
    for (moved, refused) in [
        ("modules/two/src/lib.rs", true),
        ("modules/three/src/lib.rs", false),
    ] {
        let tree = Tree::new();
        let scratch = tempfile::tempdir().expect("no scratch");
        tree.wrote("modules/two/Cargo.toml", "[package]\n", "two");
        tree.wrote("modules/three/Cargo.toml", "[package]\n", "three");
        tree.wrote(
            "modules/one/Cargo.toml",
            "[package]\n\n[dependencies]\ntwo = { path = \"../two\" }\n",
            "one reads two",
        );
        let (kept_head, base, head) = moved_since_kept(&tree, moved);
        let replay = replayed(
            tree.top(),
            &base,
            &head,
            "main",
            &kept(&[&kept_head]),
            scratch.path(),
        );
        if refused {
            assert!(
                replay.as_ref().is_err_and(|why| why.contains(moved)),
                "replayed back over {moved}, in a crate the change's reads: {replay:?}"
            );
        } else {
            assert!(
                replay.as_ref().is_ok_and(Option::is_some),
                "not replayed back over {moved}, in a crate the change's never reads: \
                 {replay:?}"
            );
        }
    }
}

#[test]
fn a_change_isnt_replayed_back_before_a_module_it_names_was_listed() {
    // 17 December: a list of modules left flake.nix for a file of its
    // own, so main listing a module no longer sends each change to its
    // own base; one that names the module would fail on a main from
    // before it was listed, for that alone.
    let short = "{\n  one = ./modules/one/home.nix;\n}\n";
    let long = "{\n  one = ./modules/one/home.nix;\n  two = ./modules/two/home.nix;\n}\n";
    let dotted = "imports = [ self.homeModules.two ];\n";
    // Each row: main's list before its move and after, the line the
    // change adds, whether the kept main is the one before the move (a
    // replay back) or the one after it, and whether it's refused.
    for (first, then, line, back, named) in [
        (short, long, dotted, true, true),
        (
            short,
            long,
            "imports = [ self.homeModules.two-fold self.nixosModules.two ];\n",
            true,
            false,
        ),
        // The spelling the lists hand one module to another by.
        (
            short,
            long,
            "three = moduleFrom ./three.nix { inherit (self.homeModules) one two; };\n",
            true,
            true,
        ),
        (
            short,
            long,
            "three = moduleFrom ./three.nix { inherit (self.nixosModules) two; };\n",
            true,
            false,
        ),
        // Main took the module off: back where it's still listed, the
        // change would pass as it can't on its own base.
        (long, short, dotted, true, true),
        // Forward, the change meets the listing its merge would.
        (short, long, dotted, false, false),
    ] {
        let tree = Tree::new();
        let scratch = tempfile::tempdir().expect("no scratch");
        // The lines are read from a patch, which git would hand to a
        // program the tree's config names unless told not to.
        let ran = scratch.path().join("ran");
        let planted = format!("touch {}; cat", ran.display());
        tree.said(&["config", "diff.external", &planted]);
        tree.said(&["config", "color.ui", "always"]);
        tree.wrote("home-modules.nix", first, "start");
        let older = tree.wrote("modules/two/home.nix", "{ }\n", "kept");
        let (kept_head, base, head) = if back {
            let base = tree.wrote("home-modules.nix", then, "main moves its list");
            tree.said(&["checkout", "-q", "-b", "change"]);
            let head = tree.wrote("roles/base/home.nix", line, "bring a module");
            tree.said(&["checkout", "-q", "main"]);
            (older, base, head)
        } else {
            tree.said(&["checkout", "-q", "-b", "change"]);
            let head = tree.wrote("roles/base/home.nix", line, "bring a module");
            tree.said(&["checkout", "-q", "main"]);
            let newer = tree.wrote("home-modules.nix", then, "main moves its list");
            (newer, older, head)
        };
        let replay = replayed(
            tree.top(),
            &base,
            &head,
            "main",
            &kept(&[&kept_head]),
            scratch.path(),
        );
        if named {
            assert!(
                replay
                    .as_ref()
                    .is_err_and(|why| why.contains("homeModules.two,")),
                "replayed back before the module it names was listed: {replay:?}"
            );
        } else {
            assert!(
                replay.as_ref().is_ok_and(Option::is_some),
                "not replayed over a listing of a module it doesn't name, or forward \
                 (back: {back}): {replay:?}"
            );
        }
        assert!(!ran.exists(), "a program the tree's config names ran");
    }
}

#[test]
fn a_change_is_replayed_forward_over_a_move_to_its_own_file() {
    let tree = Tree::new();
    let scratch = tempfile::tempdir().expect("no scratch");
    let lines = "1\n2\n3\n4\n5\n6\n7\n8\n";
    let base = tree.wrote("modules/one/a", lines, "start");
    tree.said(&["checkout", "-q", "-b", "change"]);
    let head = tree.wrote("modules/one/a", &lines.replace('1', "one"), "change one");
    tree.said(&["checkout", "-q", "main"]);
    let kept_head = tree.wrote("modules/one/a", &lines.replace('8', "eight"), "main moves");
    let replay = replayed(
        tree.top(),
        &base,
        &head,
        "main",
        &kept(&[&kept_head]),
        scratch.path(),
    );
    assert!(
        replay.as_ref().is_ok_and(Option::is_some),
        "not replayed onto a newer main that moved its file elsewhere: {replay:?}"
    );
}

#[test]
fn a_change_holding_a_merge_isnt_replayed() {
    let tree = Tree::new();
    let scratch = tempfile::tempdir().expect("no scratch");
    let (kept_head, base, _) = moved_since_kept(&tree, "modules/two/b");
    tree.wrote("modules/three/d", "three\n", "main moves again");
    tree.said(&["checkout", "-q", "change"]);
    tree.said(&["merge", "-q", "--no-ff", "-m", "merge main", "main"]);
    let merged = tree.said(&["rev-parse", "HEAD"]);
    let why = replayed(
        tree.top(),
        &base,
        &merged,
        "main",
        &kept(&[&kept_head]),
        scratch.path(),
    );
    assert!(
        why.as_ref().is_err_and(|why| why.contains("merge")),
        "replayed a change holding a merge: {why:?}"
    );
    let why = replayed(
        tree.top(),
        &base,
        &merged,
        "main",
        &kept(&[]),
        scratch.path(),
    );
    assert!(why.is_err(), "replayed with no main kept: {why:?}");
}

#[test]
fn a_commit_that_doesnt_apply_isnt_replayed() {
    let tree = Tree::new();
    let scratch = tempfile::tempdir().expect("no scratch");
    let start = tree.wrote("modules/one/a", "one\n", "start");
    let theirs = tree.wrote("modules/one/a", "theirs\n", "theirs");
    tree.said(&["checkout", "-q", "-b", "change", &start]);
    let ours = tree.wrote("modules/one/a", "ours\n", "ours");
    let why = replayed(
        tree.top(),
        &start,
        &ours,
        "main",
        &kept(&[&theirs]),
        scratch.path(),
    );
    assert!(
        why.as_ref().is_err_and(|why| why.contains("doesn't apply")),
        "a conflicting commit was replayed: {why:?}"
    );
    let left = fs::read_dir(scratch.path()).expect("no scratch").count();
    assert_eq!(left, 0, "a replay that was refused left its repository");
}

// Every failure of the merge was said as a change that doesn't apply, so
// git failing apart from the tree read as a run of conflicts, and the run
// went on quietly without its replay.
#[test]
fn a_merge_git_cant_make_isnt_said_as_a_conflict() {
    let tree = Tree::new();
    let scratch = tempfile::tempdir().expect("no scratch");
    let start = tree.wrote("modules/one/a", "one\n", "start");
    let apart = Apart::new(tree.top(), scratch.path()).expect("no repository apart");
    let why = applied(&apart, &start, &"0".repeat(40)).expect_err("merged onto no commit");
    assert!(
        why.contains("git couldn't merge") && !why.contains("doesn't apply"),
        "git's own failure was said as a conflict: {why}"
    );
}

// The tree's attributes, in its files and in its git folder, ask git to
// merge a file both sides moved by keeping both sides' lines, which the
// tree's own repository does; apart, none is read, and the two sides of
// one line conflict as text does.
#[test]
fn a_replay_merges_as_text_whatever_the_trees_attributes_ask() {
    let tree = Tree::new();
    let scratch = tempfile::tempdir().expect("no scratch");
    tree.wrote(".gitattributes", "* merge=union\n", "attributes");
    fs::write(tree.top().join(".git/info/attributes"), "* merge=union\n")
        .expect("the attributes weren't written");
    let start = tree.wrote("modules/one/a", "one\n", "start");
    let theirs = tree.wrote("modules/one/a", "theirs\n", "theirs");
    tree.said(&["checkout", "-q", "-b", "change", &start]);
    let ours = tree.wrote("modules/one/a", "ours\n", "ours");
    let why = onto_kept(&tree, &start, &ours, &theirs, scratch.path());
    assert!(
        why.as_ref()
            .is_err_and(|why| why.contains("doesn't apply cleanly")),
        "the two sides of one line were merged as the tree's attributes ask: {why:?}"
    );
    // In the tree's own repository the same merge keeps both, so the
    // attributes are ones git reads.
    tree.said(&[
        "merge-tree",
        "--write-tree",
        "--merge-base",
        &start,
        &theirs,
        &ours,
    ]);
}

// The empty tree the merge is told to read attributes from is named as
// the tree names its objects: named by SHA-1 in a tree of SHA-256, git
// refused each merge of a file both sides moved, the first that asks a
// file's attributes, and the change read as one that doesn't apply.
#[test]
fn a_change_is_replayed_in_a_tree_whose_objects_are_named_by_sha256() {
    let tree = Tree::of("sha256");
    let scratch = tempfile::tempdir().expect("no scratch");
    let (base, head, kept_head) = both_moved(&tree);
    let replay = onto_kept(&tree, &base, &head, &kept_head, scratch.path())
        .expect("the replay of a SHA-256 tree's change was refused")
        .expect("nothing of a SHA-256 tree's change was replayed");
    holds_both_moves(&tree, &replay.commit);
}

// The repository a replay merges in is made only in a scratch that's the
// person's alone, since git reads that repository's config: a scratch
// another could have made first, as a link stands for, is refused, and
// nothing is written through it.
#[test]
fn a_replay_is_refused_where_the_scratch_isnt_the_persons_alone() {
    let tree = Tree::new();
    let folder = tempfile::tempdir().expect("no folder");
    let (kept_head, base, head) = moved_since_kept(&tree, "modules/two/b");
    let elsewhere = folder.path().join("elsewhere");
    fs::create_dir(&elsewhere).expect("no folder for the link");
    let scratch = folder.path().join("scratch");
    std::os::unix::fs::symlink(&elsewhere, &scratch).expect("no link");
    let why = onto_kept(&tree, &base, &head, &kept_head, &scratch);
    assert!(
        why.as_ref()
            .is_err_and(|why| why.contains("no scratch of its own")),
        "a replay went on in a scratch that's a link: {why:?}"
    );
    let written = fs::read_dir(&elsewhere).expect("no folder").count();
    assert_eq!(written, 0, "the replay wrote through the link");
}

// A fenced session can write its tree's config and attributes, and a gate
// kept to the lent builders still replays its change. The merge git made
// in the tree's own repository ran the merge driver they named for a file
// both main and the change moved, and with `merge.renormalize` their
// filters, as the person, outside the fence of the session that wrote
// them.
#[test]
fn a_replay_runs_nothing_the_repository_says_of_a_merge() {
    let tree = Tree::new();
    let folder = tempfile::tempdir().expect("no folder");
    let (base, head, kept_head) = both_moved(&tree);
    let head = tree.signed(&head);
    tree.plants(folder.path());
    let replay = replayed(
        tree.top(),
        &base,
        &head,
        "main",
        &kept(&[&kept_head]),
        &folder.path().join("scratch"),
    )
    .expect("the replay was refused")
    .expect("nothing was replayed");
    let ran = crate::testing::ran(folder.path());
    assert!(ran.is_empty(), "the repository's {ran:?} ran");
    holds_both_moves(&tree, &replay.commit);
    // git makes a commit by `commit-tree` with no program, whatever the
    // config asks, so nothing planted is shown to fire for that one.
    fires_in_its_own(
        &tree,
        folder.path(),
        &[
            &[
                "merge-tree",
                "--write-tree",
                "--merge-base",
                &base,
                &kept_head,
                &head,
            ],
            &["show", "-s", "--format=%an", &head],
        ],
        &["driver", "clean", "smudge", "gpg"],
    );
}

// git checks a commit's signature, as it shows or lists one, with the
// program its config names, where that config asks every signature shown;
// a forge signs main's merges, and a session can write a signed commit.
#[test]
fn reading_mains_commits_runs_nothing_the_repository_says() {
    let tree = Tree::new();
    let folder = tempfile::tempdir().expect("no folder");
    tree.wrote("modules/one/a", "one\n", "start");
    let landed = tree.wrote("modules/two/b", "two\n", "landed");
    let landed = tree.signed(&landed);
    tree.said(&["update-ref", "refs/heads/main", &landed]);
    let evaluated = tree.said(&["rev-parse", "HEAD^{tree}"]);
    tree.plants(folder.path());
    assert_eq!(
        kept_by_tree(tree.top(), &landed, "main", &kept(&[&evaluated])),
        kept(&[&landed]),
        "a signed commit of main's holding the kept tree wasn't found"
    );
    let ran = crate::testing::ran(folder.path());
    assert!(ran.is_empty(), "the repository's {ran:?} ran");
    fires_in_its_own(
        &tree,
        folder.path(),
        &[&["log", "-1", "--format=%H", &landed]],
        &["gpg"],
    );
}
