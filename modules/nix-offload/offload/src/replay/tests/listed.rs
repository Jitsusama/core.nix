//! The guard on a listing, case by case: a change isn't replayed back
//! before a module it names was listed, and the patch the guard reads
//! is made by nothing the tree's config, its attributes or a
//! repository inside it names.

use super::*;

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

// Council of 17 December, F68, F69 and F71: where the tree's config
// says `diff.submodule=diff`, git makes the patch of a folder with a
// repository of its own by a second git inside it, which is handed no
// `--no-ext-diff` and reads that repository's config.
#[test]
fn a_listing_is_read_with_no_program_a_repository_inside_the_tree_names() {
    let tree = Tree::new();
    let scratch = tempfile::tempdir().expect("no scratch");
    let ran = scratch.path().join("ran");
    let planted = format!("touch {}; cat", ran.display());
    tree.said(&["config", "diff.submodule", "diff"]);
    tree.wrote("home-modules.nix", "{\n  one = ./one.nix;\n}\n", "start");
    let older = tree.wrote("modules/two/home.nix", "{ }\n", "kept");
    let long = "{\n  one = ./one.nix;\n  two = ./two.nix;\n}\n";
    let base = tree.wrote("home-modules.nix", long, "main moves its list");
    tree.said(&["checkout", "-q", "-b", "change"]);
    tree.said(&["init", "-q", "inside"]);
    std::fs::write(tree.top().join("inside/file"), "text\n").expect("no file inside");
    tree.said(&["-C", "inside", "add", "file"]);
    tree.said(&["-C", "inside", "commit", "-q", "-m", "inside"]);
    tree.said(&["-C", "inside", "config", "diff.external", &planted]);
    tree.said(&["add", "inside"]);
    let line = "imports = [ self.homeModules.two ];\n";
    let head = tree.wrote("roles/base/home.nix", line, "bring a module");
    tree.said(&["checkout", "-q", "main"]);
    let replay = replayed(
        tree.top(),
        &base,
        &head,
        "main",
        &kept(&[&older]),
        scratch.path(),
    );
    let read = replay.is_err_and(|why| why.contains("homeModules.two,"));
    assert!(
        read && !ran.exists(),
        "the listing wasn't read ({read}), or a program a repository inside the tree names ran"
    );
}

// Council of 17 December, F72: a clone made without its files' contents
// can give no patch, and the refusal named neither file nor commit.
#[test]
fn a_list_git_cant_read_is_named_with_the_commits_it_was_read_between() {
    let moved = vec!["home-modules.nix".to_owned()];
    let refused = names_a_listing(|_| None, &moved, ("older", "base", "head"));
    assert_eq!(
        refused,
        Err("git couldn't read the lines of home-modules.nix that moved from older to base".into())
    );
}
