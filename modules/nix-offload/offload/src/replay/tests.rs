use super::*;

use std::process::Command;

/// A git tree of the test's own, whose commits it makes by name.
struct Tree {
    folder: tempfile::TempDir,
}

impl Tree {
    fn new() -> Self {
        let tree = Self {
            folder: tempfile::tempdir().expect("no folder for a tree"),
        };
        tree.said(&["init", "-q", "-b", "main"]);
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

fn kept(heads: &[&str]) -> HashSet<String> {
    heads.iter().map(|head| (*head).to_owned()).collect()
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

/// A case of main moving a list of modules under a change: the list,
/// as it is before the move and after, the line the change adds,
/// whether the kept main is the one before the move (a replay back) or
/// the one after it, and whether the replay is refused.
type Listing = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    bool,
    bool,
);

/// The cases the guard on a listing is held to.
fn listings() -> [Listing; 9] {
    let short = "{\n  one = ./modules/one/home.nix;\n}\n";
    let long = "{\n  one = ./modules/one/home.nix;\n  two = ./modules/two/home.nix;\n}\n";
    let dotted = "imports = [ self.homeModules.two ];\n";
    let home = "home-modules.nix";
    [
        (home, short, long, dotted, true, true),
        (
            home,
            short,
            long,
            "imports = [ self.homeModules.two-fold self.nixosModules.two ];\n",
            true,
            false,
        ),
        // The spelling the lists hand one module to another by.
        (
            home,
            short,
            long,
            "three = moduleFrom ./three.nix { inherit (self.homeModules) one two; };\n",
            true,
            true,
        ),
        (
            home,
            short,
            long,
            "three = moduleFrom ./three.nix { inherit (self.nixosModules) two; };\n",
            true,
            false,
        ),
        // Main took the module off: back where it's still listed, the
        // change would pass as it can't on its own base.
        (home, long, short, dotted, true, true),
        // Forward, the change meets the listing its merge would.
        (home, short, long, dotted, false, false),
        // Each list gives its own output.
        (
            "nixos-modules.nix",
            short,
            long,
            "imports = [ self.nixosModules.two ];\n",
            true,
            true,
        ),
        (
            "darwin-modules.nix",
            short,
            long,
            "imports = [ self.darwinModules.two ];\n",
            true,
            true,
        ),
        // A joined list at the margin, as nixfmt writes one: added, its
        // line begins as a patch's header does.
        (
            home,
            short,
            long,
            "++ [ self.homeModules.two ]\n",
            true,
            true,
        ),
    ]
}

#[test]
fn a_change_isnt_replayed_back_before_a_module_it_names_was_listed() {
    // 17 December: a list of modules left flake.nix for a file of its
    // own, so main listing a module no longer sends each change to its
    // own base; one that names the module would fail on a main from
    // before it was listed, for that alone.
    for (row, (list, first, then, line, back, named)) in listings().into_iter().enumerate() {
        let tree = Tree::new();
        let scratch = tempfile::tempdir().expect("no scratch");
        // The lines are read from a patch, which git would hand to a
        // program the tree's config names, colour, or leave out for an
        // attribute that tells a list as binary, unless told not to.
        let ran = scratch.path().join("ran");
        let planted = format!("touch {}; cat", ran.display());
        tree.said(&["config", "diff.external", &planted]);
        tree.said(&["config", "diff.planted.textconv", &planted]);
        tree.said(&["config", "color.ui", "always"]);
        let attribute = if row % 2 == 0 {
            "* diff=planted\n"
        } else {
            "* -diff\n"
        };
        let info = tree.top().join(".git/info");
        std::fs::create_dir_all(&info).expect("no folder for the attributes");
        std::fs::write(info.join("attributes"), attribute).expect("no attributes");
        tree.wrote(list, first, "start");
        let older = tree.wrote("modules/two/home.nix", "{ }\n", "kept");
        let (kept_head, base, head) = if back {
            let base = tree.wrote(list, then, "main moves its list");
            tree.said(&["checkout", "-q", "-b", "change"]);
            let head = tree.wrote("roles/base/home.nix", line, "bring a module");
            tree.said(&["checkout", "-q", "main"]);
            (older, base, head)
        } else {
            tree.said(&["checkout", "-q", "-b", "change"]);
            let head = tree.wrote("roles/base/home.nix", line, "bring a module");
            tree.said(&["checkout", "-q", "main"]);
            let newer = tree.wrote(list, then, "main moves its list");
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
            let module = format!("{}.two,", list.replace("-modules.nix", "Modules"));
            assert!(
                replay.as_ref().is_err_and(|why| why.contains(&module)),
                "replayed back before the module it names was listed in {list}, row \
                 {row}: {replay:?}"
            );
        } else {
            assert!(
                replay.as_ref().is_ok_and(Option::is_some),
                "not replayed over a listing of a module it doesn't name, or forward \
                 (row {row}, back: {back}): {replay:?}"
            );
        }
        assert!(
            !ran.exists(),
            "a program the tree's config names for a diff ran"
        );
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
    let why = applied(tree.top(), &ours, &theirs, scratch.path());
    assert!(
        why.as_ref().is_err_and(|why| why.contains("doesn't apply")),
        "a conflicting commit was replayed: {why:?}"
    );
}
