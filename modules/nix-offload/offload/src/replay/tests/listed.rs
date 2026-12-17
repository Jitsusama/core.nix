//! The guard on a listing, case by case: a change isn't replayed back
//! before a module it names was listed, and the patch the guard reads
//! is made by nothing the tree's config, its attributes or a
//! repository inside it names, from whatever folder the run began in.

use std::path::PathBuf;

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
fn listings() -> [Listing; 12] {
    let short = "{\n  one = ./modules/one/home.nix;\n}\n";
    let long = "{\n  one = ./modules/one/home.nix;\n  two = ./modules/two/home.nix;\n}\n";
    let dotted = "imports = [ self.homeModules.two ];\n";
    let home = "home-modules.nix";
    // The `lib` outputs, in a file of their own since the same day: the
    // one main gives ends its line at its name, as a long one does.
    let lib = "lib-outputs.nix";
    let few = "{\n  one = pkgs: pkgs.callPackage ./one.nix { };\n}\n";
    let more = "{\n  one = pkgs: pkgs.callPackage ./one.nix { };\n  two =\n    pkgs: 2;\n}\n";
    let called = "check = self.lib.two pkgs;\n";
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
        // An output main gave, or took away, which the change calls,
        // and one whose name only begins as the one it calls does.
        (lib, few, more, called, true, true),
        (lib, more, few, called, true, true),
        (
            lib,
            few,
            more,
            "check = self.lib.twofold pkgs;\n",
            true,
            false,
        ),
    ]
}

/// git's answer in `tree` under its own config and attributes, or none
/// where it fails. With no word of the guard's it's the proof that what
/// a case planted can run, so that its not having run says something
/// (council on pull 14057, F7). Handed to the guard as its reader, it's
/// what holds each of the guard's own words: the repository apart hides
/// every plant from them, so read there alone a word could be lost and
/// no case fail (the same pull's second council, F23).
fn in_the_tree(tree: &Tree, arguments: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(tree.top())
        .args(arguments)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The programs a tree's config can name for a diff, each leaving a
/// mark of its own in `marks`, with the settings that colour a patch or
/// tell a file as binary by its size, and `attribute` over every file.
/// The marks are given as the program for any file, the one that turns
/// a file to text and the one the attribute names.
fn planted(tree: &Tree, marks: &Path, attribute: &str) -> [PathBuf; 3] {
    let mark = |name: &str| marks.join(name);
    let program = |name: &str| format!("touch {}; cat", mark(name).display());
    tree.said(&["config", "diff.external", &program("external")]);
    tree.said(&["config", "diff.planted.textconv", &program("textconv")]);
    tree.said(&["config", "diff.planted.command", &program("command")]);
    tree.said(&["config", "color.ui", "always"]);
    tree.said(&["config", "core.bigFileThreshold", "1"]);
    let info = tree.top().join(".git/info");
    std::fs::create_dir_all(&info).expect("no folder for the attributes");
    std::fs::write(info.join("attributes"), attribute).expect("no attributes");
    [mark("external"), mark("textconv"), mark("command")]
}

/// Fails unless the tree's own git reads `attribute` for `list` and,
/// asked for the patch from `base` to `head` with no word of the
/// guard's, starts what was planted: under the attribute that names a
/// program, that one and, kept from it, the one that turns a file to
/// text; under the one that tells a file as binary, the program for any
/// file. Each mark is taken away again (pull 14057's second council,
/// F28: one mark for all three showed only the first alive, and the
/// binary attribute was shown by nothing).
fn plants_are_live(tree: &Tree, list: &str, (base, head): (&str, &str), marks: &[PathBuf; 3]) {
    let [external, textconv, command] = marks;
    let attribute = in_the_tree(tree, &["check-attr", "diff", "--", list]).unwrap_or_default();
    let _ = in_the_tree(tree, &["diff", base, head]);
    let ran: Vec<&PathBuf> = if attribute.trim_end().ends_with("diff: planted") {
        let _ = in_the_tree(tree, &["diff", "--no-ext-diff", base, head]);
        vec![command, textconv]
    } else {
        assert!(
            attribute.trim_end().ends_with("diff: unset"),
            "the tree's git reads no attribute for {list}: {attribute:?}"
        );
        vec![external]
    };
    for mark in marks {
        assert_eq!(
            mark.exists(),
            ran.contains(&mark),
            "{} ran, or didn't, against what its plant says ({attribute:?})",
            mark.display()
        );
        let _ = std::fs::remove_file(mark);
    }
}

#[test]
fn a_change_isnt_replayed_back_before_a_module_it_names_was_listed() {
    // 17 December: a list of modules left flake.nix for a file of its
    // own, so main listing a module no longer sends each change to its
    // own base; one that names the module would fail on a main from
    // before it was listed, for that alone.
    //
    // Each row is read under both attributes, since a row that expects
    // no refusal passes blind (council on pull 14057, F8): one hands
    // the list to a program, the other tells it as binary, with no lines.
    let attributes = ["* diff=planted\n", "* -diff\n"];
    for (row, (list, first, then, line, back, named)) in listings().into_iter().enumerate() {
        for attribute in attributes {
            let tree = Tree::new();
            let scratch = tempfile::tempdir().expect("no scratch");
            let marks = tempfile::tempdir().expect("no folder for the marks");
            // The lines are read from a patch, which git would hand to a
            // program the tree's config names, colour, or leave out for
            // a file it's told is binary, by an attribute or by its
            // size, unless told not to.
            let ran = planted(&tree, marks.path(), attribute);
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
            plants_are_live(&tree, list, (&base, &head), &ran);
            let replay = replayed(
                tree.top(),
                &base,
                &head,
                "main",
                &kept(&[&kept_head]),
                scratch.path(),
            );
            let under = attribute.trim();
            if named {
                let output = match list.strip_suffix("-outputs.nix") {
                    Some(output) => output.to_owned(),
                    None => list.replace("-modules.nix", "Modules"),
                };
                let module = format!("{output}.two,");
                assert!(
                    replay.as_ref().is_err_and(|why| why.contains(&module)),
                    "replayed back before the module it names was listed in {list}, row \
                     {row} under {under}: {replay:?}"
                );
            } else {
                assert!(
                    replay.as_ref().is_ok_and(Option::is_some),
                    "not replayed over a listing of a module it doesn't name, or forward \
                     (row {row} under {under}, back: {back}): {replay:?}"
                );
            }
            // A refusal by the guard comes after the repository apart is
            // made, and leaves none (pull 14057's second council, F25).
            let left = std::fs::read_dir(scratch.path())
                .expect("no scratch")
                .count();
            assert_eq!(left, 0, "row {row} under {under} left its repository");
            // The guard's own words, held by the tree's git reading for
            // it: there each plant is live, and a word lost shows.
            if back {
                let seen = names_a_listing(
                    |asked| in_the_tree(&tree, asked),
                    &[list.to_owned()],
                    (&kept_head, &base, &head),
                );
                assert!(
                    seen.as_ref().is_ok_and(|name| name.is_some() == named),
                    "read in the tree itself, row {row} under {under} named {seen:?}"
                );
            }
            assert!(
                !ran.iter().any(|mark| mark.exists()),
                "a program the tree's config names for a diff ran"
            );
        }
    }
}

// Council on pull 13765, 17 December, F68, F69 and F71: where the
// tree's config says `diff.submodule=diff`, git makes the patch of a
// folder with a repository of its own by a second git inside it, which
// is handed no `--no-ext-diff` and reads that repository's config. The
// repository comes at a new path, or takes a tracked file's place,
// which git tells apart (council on pull 14057, F1).
#[test]
fn a_listing_is_read_with_no_program_a_repository_inside_the_tree_names() {
    for takes_a_files_place in [false, true] {
        let tree = Tree::new();
        let scratch = tempfile::tempdir().expect("no scratch");
        let ran = scratch.path().join("ran");
        let planted = format!("touch {}; cat", ran.display());
        tree.said(&["config", "diff.submodule", "diff"]);
        tree.wrote("home-modules.nix", "{\n  one = ./one.nix;\n}\n", "start");
        if takes_a_files_place {
            tree.wrote("inside", "a file\n", "a file where a repository comes");
        }
        let older = tree.wrote("modules/two/home.nix", "{ }\n", "kept");
        let long = "{\n  one = ./one.nix;\n  two = ./two.nix;\n}\n";
        let base = tree.wrote("home-modules.nix", long, "main moves its list");
        tree.said(&["checkout", "-q", "-b", "change"]);
        if takes_a_files_place {
            tree.said(&["rm", "-q", "inside"]);
        }
        tree.said(&["init", "-q", "inside"]);
        std::fs::write(tree.top().join("inside/file"), "text\n").expect("no file inside");
        tree.said(&["-C", "inside", "add", "file"]);
        tree.said(&["-C", "inside", "commit", "-q", "-m", "inside"]);
        tree.said(&["-C", "inside", "config", "diff.external", &planted]);
        tree.said(&["add", "inside"]);
        let line = "imports = [ self.homeModules.two ];\n";
        let head = tree.wrote("roles/base/home.nix", line, "bring a module");
        let _ = in_the_tree(&tree, &["diff", &base, &head]);
        assert!(
            ran.exists(),
            "the program inside can't run at all (in a file's place: {takes_a_files_place})"
        );
        std::fs::remove_file(&ran).expect("its mark stays");
        // First with the tree's own git reading for the guard, which
        // holds the word that keeps git out of the repository inside.
        let seen = names_a_listing(
            |asked| in_the_tree(&tree, asked),
            &["home-modules.nix".to_owned()],
            (&older, &base, &head),
        );
        assert!(
            seen.as_ref().is_ok_and(Option::is_some) && !ran.exists(),
            "read in the tree itself, the listing went unread ({seen:?}) or the program \
             inside ran (in a file's place: {takes_a_files_place})"
        );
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
            "the listing wasn't read ({read}), or a program a repository inside the tree \
             names ran (in a file's place: {takes_a_files_place})"
        );
    }
}

// Council on pull 14057, F13: a run may begin in a folder below the
// tree's top, where git reads a file's name from that folder and, told
// `diff.relative`, names only what moved under it. Either way the guard
// read no list and the change went back unrefused.
#[test]
fn a_run_begun_below_the_trees_top_reads_the_listing_all_the_same() {
    for relative in [false, true] {
        let tree = Tree::new();
        let scratch = tempfile::tempdir().expect("no scratch");
        if relative {
            tree.said(&["config", "diff.relative", "true"]);
        }
        tree.wrote("home-modules.nix", "{\n  one = ./one.nix;\n}\n", "start");
        let older = tree.wrote("modules/two/home.nix", "{ }\n", "kept");
        let long = "{\n  one = ./one.nix;\n  two = ./two.nix;\n}\n";
        let base = tree.wrote("home-modules.nix", long, "main moves its list");
        tree.said(&["checkout", "-q", "-b", "change"]);
        let line = "imports = [ self.homeModules.two ];\n";
        let head = tree.wrote("roles/base/home.nix", line, "bring a module");
        let replay = replayed(
            &tree.top().join("modules"),
            &base,
            &head,
            "main",
            &kept(&[&older]),
            scratch.path(),
        );
        assert!(
            replay
                .as_ref()
                .is_err_and(|why| why.contains("homeModules.two,")),
            "replayed back from a folder below the top (diff.relative: {relative}): {replay:?}"
        );
    }
}

// Pull 14057's second council, F25: the repository apart is made ahead
// of every refusal, so one for what main moved leaves none either.
#[test]
fn a_replay_refused_for_what_main_moved_leaves_no_repository() {
    let tree = Tree::new();
    let scratch = tempfile::tempdir().expect("no scratch");
    tree.wrote("flake.lock", "{ }\n", "start");
    let older = tree.wrote("modules/one/a", "a\n", "kept");
    let base = tree.wrote("flake.lock", "{ \"moved\": 1 }\n", "main moves its lock");
    tree.said(&["checkout", "-q", "-b", "change"]);
    let head = tree.wrote("modules/one/b", "b\n", "a change");
    let scratch_at = scratch.path();
    let replay = replayed(
        tree.top(),
        &base,
        &head,
        "main",
        &kept(&[&older]),
        scratch_at,
    );
    assert!(
        replay.is_err(),
        "replayed over a lock main moved: {replay:?}"
    );
    let left = std::fs::read_dir(scratch_at).expect("no scratch").count();
    assert_eq!(
        left, 0,
        "a replay refused for what moved left its repository"
    );
}

// Council on pull 14057, F3 and F11.
#[test]
fn a_patchs_header_lines_are_told_by_their_place_in_each_file() {
    let patch = "diff --git a/one b/one\nindex 1..2 100644\n--- a/one\n+++ b/one\n\
                 @@ -1 +1 @@\n-old\n+++ [ joined ]\n\
                 diff --git a/two b/two\nnew file mode 100644\n--- /dev/null\n+++ b/two\n\
                 @@ -0,0 +1 @@\n+new\n";
    assert_eq!(moved_lines(patch), ["-old", "+++ [ joined ]", "+new"]);
}

// Council on pull 13765, 17 December, F72: a clone made without its
// files' contents can give no patch, and the refusal named neither file
// nor commit. Each of the two reads says its own (pull 14057, F10).
#[test]
fn lines_git_cant_read_are_named_with_the_commits_they_lie_between() {
    let moved = vec!["home-modules.nix".to_owned()];
    let no_list = names_a_listing(|_| None, &moved, ("older", "base", "head"));
    assert_eq!(
        no_list,
        Err(
            "git couldn't read the lines of home-modules.nix that moved from older to base; \
             where the clone was made without its files' contents, `git diff --no-ext-diff \
             --no-textconv older base -- :/home-modules.nix` by hand fetches them"
                .into()
        )
    );
    let the_list_alone = |asked: &[&str]| {
        asked
            .contains(&"--")
            .then(|| "@@ -1 +1,2 @@\n+  two = ./modules/two/home.nix;".to_owned())
    };
    let no_change = names_a_listing(the_list_alone, &moved, ("older", "base", "head"));
    assert_eq!(
        no_change,
        Err(
            "git couldn't read the lines the change adds, from base to head; where the \
             clone was made without its files' contents, `git diff --no-ext-diff \
             --no-textconv base head` by hand fetches them"
                .into()
        )
    );
}
