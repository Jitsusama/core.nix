//! Cases of a kept weighing: what it is asked, and when it speaks.

use super::*;
use crate::ready::merged::tests::add;
use crate::tests::git_in;

/// A folder of this case's own, not there yet.
fn scratch(name: &str) -> PathBuf {
    let folder =
        std::env::temp_dir().join(format!("merge-net-weighed-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    folder
}

fn files(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// Commits `words` as `file` in `repo`, its folders made, and gives
/// the commit.
pub(super) fn put(repo: &Path, file: &str, words: &str) -> String {
    fs::create_dir_all(repo.join(file).parent().unwrap()).unwrap();
    add(repo, file, words)
}

/// A repository whose main holds the crates `a`, which reads `b`, `c`,
/// the list's reader and the one whose folder holds the list, and a
/// head cut there that changed a file of `a` to name a file of `c`,
/// took a file of `a` away, and added a note, a Rust file no crate
/// holds and a list file: the
/// repository, main's commit and the head's. Its git shows a diff from the folder asked in, as an
/// asker's may be set to.
fn reaching(name: &str) -> (PathBuf, String, String) {
    let repo = scratch(name);
    fs::create_dir_all(&repo).unwrap();
    git_in(&repo, &["init", "-q", "-b", "main"]);
    git_in(&repo, &["config", "diff.relative", "true"]);
    let reads = "[package]\nname = \"a\"\n[dependencies]\nb = { path = \"../b\" }\n";
    put(&repo, "a/Cargo.toml", reads);
    put(&repo, "b/Cargo.toml", "[package]\nname = \"b\"\n");
    put(&repo, "c/Cargo.toml", "[package]\nname = \"c\"\n");
    let reader = "[package]\nname = \"quarantine-list\"\n";
    put(&repo, "modules/quarantine-list/Cargo.toml", reader);
    let lists = "[package]\nname = \"merge-net\"\n";
    put(&repo, "tools/merge-net/Cargo.toml", lists);
    put(&repo, "c/old.rs", "c's\n");
    put(&repo, "notes/old.txt", "no crate's\n");
    put(&repo, "a/gone.rs", "a's\n");
    let main = put(&repo, "a/src/lib.rs", "a's\n");
    git_in(&repo, &["checkout", "-q", "-b", "topic"]);
    put(&repo, "a/src/lib.rs", "the head's, reading c/old.rs\n");
    put(&repo, "docs/both.md", "the head's, by notes/old.txt\n");
    put(
        &repo,
        "scripts/lone.rs",
        "the head's, built with no crate\n",
    );
    git_in(&repo, &["rm", "-q", "a/gone.rs"]);
    git_in(&repo, &["commit", "-qm", "a/gone.rs goes"]);
    let head = put(&repo, "tools/merge-net/quarantine/vm-x.json", "[]\n");
    (repo, main, head)
}

/// What main moved from `from` to `at` that reaches `head`, asked at
/// the top of `repo` and below it: the first take read a file's name
/// from the folder asked in, and there said main had moved none.
fn reached(repo: &Path, head: &str, at: &str, from: &str) -> Result<Vec<String>, String> {
    let top = reached_since(repo, head, at, from);
    let below = reached_since(&repo.join("b"), head, at, from);
    assert_eq!(top, below, "asked below the top, main moved otherwise");
    top.map(|reached| reached.files)
}

#[test]
fn crates_git_cant_read_in_either_tree_end_a_weighings_say() {
    let (repo, main, head) = reaching("unread-either");
    // Main moved a manifest before the weighing, so each tree holds one
    // the other doesn't and no file main moved since is either, and
    // then a file of a crate nothing ties to the change's.
    git_in(&repo, &["checkout", "-q", "--detach", &main]);
    let main = put(&repo, "b/Cargo.toml", "[package]\nname = \"b\"\n# main's\n");
    let moved = put(&repo, "c/src/lib.rs", "main's\n");
    let crates = "git couldn't read the crates at";
    let without = |rev: &str| {
        let id = git_in(&repo, &["rev-parse", &format!("{rev}:b/Cargo.toml")]);
        let object = repo.join(".git/objects").join(&id[..2]).join(&id[2..]);
        let words = fs::read(&object).unwrap();
        fs::remove_file(&object).unwrap();
        let reached = reached(&repo, &head, &moved, &main);
        fs::write(&object, words).unwrap();
        reached
    };
    let (read, heads, mains) = (
        reached(&repo, &head, &moved, &main),
        without(&head),
        without(&moved),
    );
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        read,
        Ok(Vec::new()),
        "main's move in a crate nothing ties to the change's reached it"
    );
    let said = |why: &String, rev: &str| why.contains(crates) && why.contains(rev);
    assert!(
        heads.as_ref().is_err_and(|why| said(why, &head)),
        "the head's crates, which git couldn't read, were taken as none: {heads:?}"
    );
    assert!(
        mains.as_ref().is_err_and(|why| said(why, &moved)),
        "main's crates, which git couldn't read, were taken as none: {mains:?}"
    );
}

#[test]
fn a_crate_main_added_that_reads_the_changes_reaches_it() {
    let (repo, main, head) = reaching("added-reader");
    git_in(&repo, &["checkout", "-q", "--detach", &main]);
    let reads = "[package]\nname = \"d\"\n[dependencies]\na = { path = \"../a\" }\n";
    put(&repo, "d/Cargo.toml", reads);
    // A crate main added that nothing ties to the change.
    put(&repo, "e/Cargo.toml", "[package]\nname = \"e\"\n");
    let moved = put(&repo, "c/src/lib.rs", "main's\n");
    // The head comes to read `c`, which main's `a` doesn't.
    git_in(&repo, &["checkout", "-q", &head]);
    let reads = "[package]\nname = \"a\"\n[dependencies]\nc = { path = \"../c\" }\n";
    let reading = put(&repo, "a/Cargo.toml", reads);
    let reached = reached(&repo, &reading, &moved, &main);
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        reached,
        Ok(files(&["c/src/lib.rs", "d/Cargo.toml"])),
        "what main moved wasn't judged by the head's crates and main's both: the head's \
         own tree lacks a crate main added that reads the change's, main's lacks a \
         reading the head added, and neither ties main's other new crate to the change"
    );
}

#[test]
fn a_path_either_took_away_reaches_the_file_naming_it_and_only_moves_since_the_weighing_count() {
    let (repo, main, head) = reaching("gone");
    // Main takes away a path the head's file names.
    git_in(&repo, &["checkout", "-q", "--detach", &main]);
    git_in(&repo, &["rm", "-q", "c/old.rs"]);
    git_in(&repo, &["commit", "-qm", "c/old.rs goes"]);
    let taken = git_in(&repo, &["rev-parse", "HEAD"]);
    let mains = reached(&repo, &head, &taken, &main);
    // The head's file goes, as from a clone that lacks it.
    let id = git_in(&repo, &["rev-parse", &format!("{head}:a/src/lib.rs")]);
    let object = repo.join(".git/objects").join(&id[..2]).join(&id[2..]);
    let words = fs::read(&object).unwrap();
    fs::remove_file(&object).unwrap();
    let unshown = reached(&repo, &head, &taken, &main);
    fs::write(&object, words).unwrap();
    // Main moves a file to name a path the head took away.
    git_in(&repo, &["checkout", "-q", "--detach", &main]);
    let naming = put(&repo, "c/src/lib.rs", "reads a/gone.rs\n");
    let heads = reached(&repo, &head, &naming, &main);
    // Main moved the head's own file before the weighing, and a crate
    // apart after it.
    git_in(&repo, &["checkout", "-q", "--detach", &main]);
    let weighed = put(&repo, "a/src/lib.rs", "main's before\n");
    let after = put(&repo, "c/src/lib.rs", "main's since\n");
    let since_weighed = reached(&repo, &head, &after, &weighed);
    let since_branched = reached(&repo, &head, &after, &main);
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        (mains, heads),
        (Ok(files(&["a/src/lib.rs"])), Ok(files(&["c/src/lib.rs"]))),
        "a path main took away didn't reach the head's file that names it, or a path \
         the head took away the file main moved to name it"
    );
    assert!(
        unshown
            .as_ref()
            .is_err_and(|why| why.contains("a/src/lib.rs")),
        "the head's file that git couldn't show was read as an empty one: {unshown:?}"
    );
    assert_eq!(
        (since_weighed, since_branched),
        (Ok(Vec::new()), Ok(files(&["a/src/lib.rs"]))),
        "what main moved before the weighing was counted against it, or what it moved \
         since the head was cut wasn't found"
    );
}

#[test]
fn what_main_moved_since_reaches_a_change_by_its_files_its_crates_a_lock_and_the_flake() {
    let (repo, main, head) = reaching("reached");
    // What main moves after the weighing's, and what of it reaches
    // the change.
    let moves: [(&[&str], &[&str]); 23] = [
        (&["c/src/lib.rs"], &[]),
        // A far crate's own lock, and two with no package's manifest
        // beside them: any crate under either may be built from it.
        (&["c/Cargo.lock"], &[]),
        (&["c/w/Cargo.lock"], &["c/w/Cargo.lock"]),
        (&["Cargo.lock"], &["Cargo.lock"]),
        // The crate whose folder holds the list holds its own code.
        (&["tools/merge-net/src/x.rs"], &[]),
        (&["docs/a.md"], &[]),
        // What no crate holds, and a nix file, leave a pass standing.
        (&["notes.txt"], &[]),
        (&["scripts/x.sh"], &[]),
        (&["c/checks.nix"], &[]),
        (&["modules/clippy/clippy.nix"], &[]),
        (&["c/flake.nix"], &[]),
        (&["c/Cargo.LOCK"], &["c/Cargo.LOCK"]),
        // A list file of main's own judges nothing the change moved.
        (&["tools/merge-net/quarantine/vm-y.json"], &[]),
        (&["a/src/lib.rs"], &["a/src/lib.rs"]),
        (&["docs/both.md"], &["docs/both.md"]),
        (&["a/src/other.rs"], &["a/src/other.rs"]),
        (&["b/src/lib.rs"], &["b/src/lib.rs"]),
        (
            &["modules/quarantine-list/src/lib.rs"],
            &["tools/merge-net/quarantine/vm-x.json"],
        ),
        (&["flake.lock"], &["flake.lock"]),
        (&["flake.nix"], &["flake.nix"]),
        // A list of modules the flake reads, and no file of its name.
        (&["home-modules.nix"], &["home-modules.nix"]),
        (&["c/home-modules.nix"], &[]),
        (
            &["b/src/lib.rs", "c/src/lib.rs", "flake.lock"],
            &["b/src/lib.rs", "flake.lock"],
        ),
    ];
    let mut came = Vec::new();
    for (moved, _) in moves {
        git_in(&repo, &["checkout", "-q", "--detach", &main]);
        let mut at = main.clone();
        for file in moved {
            at = put(&repo, file, "main's since\n");
        }
        came.push(reached(&repo, &head, &at, &main));
    }
    let unrelated = reached_since(&repo, &head, &main, &head);
    fs::remove_dir_all(&repo).unwrap();
    let reaches: Vec<_> = moves
        .iter()
        .map(|(_, reaches)| Ok(files(reaches)))
        .collect();
    assert_eq!(
        came, reaches,
        "what main moved since doesn't reach the change by the files both moved, the \
         crates beside its own, what judges its list file, each lock but a far \
         crate's own and the flake's own file, each once, or something else does"
    );
    assert!(
        unrelated.is_err_and(|why| why.contains("doesn't come after")),
        "a main that doesn't come after the weighing's was asked what it moved"
    );
}

/// [`asked_as`], what main moved being tied to what the change is
/// built from.
fn asked_of(
    who: (Option<&str>, u64),
    now: u64,
    reached: Result<&[&str], &str>,
) -> (Result<Option<String>, String>, bool) {
    asked_as(who, now, reached, true)
}

/// What a weighing kept by `a-program` at 200000 is asked of by
/// `program` at `now`, main having since moved `reached`, `tied` to
/// what the change is built from or not: whether it speaks, and
/// whether git was asked.
fn asked_as(
    (program, means): (Option<&str>, u64),
    now: u64,
    reached: Result<&[&str], &str>,
    tied: bool,
) -> (Result<Option<String>, String>, bool) {
    let kept = Weighing {
        main: "a1".into(),
        built: files(&["one"]),
        program: "a-program".into(),
        at: 200_000,
        means,
    };
    let asked = RefCell::new(false);
    let reached = |from: &str| {
        assert_eq!(
            from, "a1",
            "git was asked of another main than the kept one"
        );
        asked.replace(true);
        let reached = reached.map(|moved| Reached {
            files: files(moved),
            tied,
        });
        reached.map_err(str::to_owned)
    };
    let asks = Asks {
        program,
        now,
        reached: &reached,
        say: &|_| {},
        through: &|_, _| {},
        pass: &|| None,
    };
    (speaks(&kept, &asks), asked.into_inner())
}

// 9 December: an ask weighed its checks twice, 812 seconds in all, as
// another writer's merge to files it moved landed while it weighed.
#[test]
fn a_weighing_just_kept_stands_through_a_landing_tied_to_no_build() {
    let ours = (Some("a-program"), MEANS);
    let came = [
        asked_as(ours, 200_000, Ok(&["m"]), false),
        asked_as(
            ours,
            200_000 + FRESH_FOR,
            Ok(&["m", "n\no", "p", "q", "r"]),
            false,
        ),
        asked_as(ours, 200_001 + FRESH_FOR, Ok(&["m"]), false),
        // A clock set back since: dated ahead, it would turn fresh
        // long after it was weighed.
        asked_as(ours, 199_999, Ok(&["m"]), false),
        asked_as(ours, 200_000 - FRESH_FOR, Ok(&["m"]), false),
        // Tied to a build, or to a break git shows.
        asked_as(ours, 200_000, Ok(&["m"]), true),
        asked_as(ours, 200_000, Ok(&[]), false),
        asked_as(ours, 200_000, Err("git's words"), false),
        asked_as((Some("a-program"), 1), 200_000, Ok(&["m"]), false),
    ];
    let through = |moved: &str| Ok(Some(moved.to_owned()));
    let late = || {
        let late = "main has since moved m, and it wasn't weighed within the last 10 minutes";
        Err(late.to_owned())
    };
    assert_eq!(
        came,
        [
            (through("m"), true),
            (through("m, n o, p and 2 more"), true),
            (late(), true),
            (late(), true),
            (late(), true),
            (Err("main has since moved m".to_owned()), true),
            (Ok(None), true),
            (
                Err("git didn't say what main has moved since: git's words".to_owned()),
                true
            ),
            (
                Err("the merge-net that kept it meant otherwise by one".to_owned()),
                false
            ),
        ],
        "a weighing kept within ten minutes didn't stand through what main moved that is \
         tied to no build, naming it; or one stood past the ten minutes, dated ahead, \
         through a move tied to a build, where git didn't say, or meaning otherwise \
         than this program does; or why isn't said"
    );
}

#[test]
fn what_main_moved_is_tied_where_a_build_or_a_break_git_shows_hangs_on_it() {
    let (repo, main, head) = reaching("tied");
    let moves: [(&[&str], bool); 11] = [
        (&["docs/both.md"], false),
        (&["c/w/Cargo.lock"], true),
        // What judges the list file the change added.
        (&["modules/quarantine-list/src/lib.rs"], true),
        // Rust that a build compiles with no crate around it.
        (&["scripts/lone.rs"], true),
        (&["a/src/lib.rs"], true),
        (&["b/src/lib.rs"], true),
        (&["flake.lock"], true),
        (&["flake.nix"], true),
        (&["nixos-modules.nix"], true),
        (&["c/Cargo.LOCK"], true),
        (&["docs/both.md", "b/src/lib.rs"], true),
    ];
    let asked = |at: &str| {
        let reached = reached_since(&repo, &head, at, &main);
        reached.map(|reached| (reached.files.is_empty(), reached.tied))
    };
    let mut came = Vec::new();
    for (moved, _) in moves {
        git_in(&repo, &["checkout", "-q", "--detach", &main]);
        let mut at = main.clone();
        for file in moved {
            at = put(&repo, file, "main's since\n");
        }
        came.push(asked(&at));
    }
    // A note of the change's own names the path main takes away: no
    // build reads either, and git shows the break.
    git_in(&repo, &["checkout", "-q", "--detach", &main]);
    git_in(&repo, &["rm", "-q", "notes/old.txt"]);
    git_in(&repo, &["commit", "-qm", "notes/old.txt goes"]);
    let gone = asked(&git_in(&repo, &["rev-parse", "HEAD"]));
    fs::remove_dir_all(&repo).unwrap();
    let tied: Vec<_> = moves.iter().map(|(_, tied)| Ok((false, *tied))).collect();
    assert_eq!(
        came, tied,
        "what main moved that reaches the change isn't said as tied where it is in a \
         crate, of compiled source, a lock, the flake's own file or what judges a list \
         file, and only there"
    );
    assert_eq!(
        gone,
        Ok((false, true)),
        "a note of the change's own, naming a path main took away, isn't tied"
    );
}

#[test]
fn a_kept_weighing_speaks_to_any_program_within_a_day_where_main_reached_nothing() {
    let ours = (Some("a-program"), MEANS);
    let came = [
        asked_of(ours, 200_000, Ok(&[])),
        asked_of(ours, 200_000 + KEPT_FOR, Ok(&[])),
        // A clock set back since, by a day at most.
        asked_of(ours, 200_000 - KEPT_FOR, Ok(&[])),
        asked_of(ours, 200_001 + KEPT_FOR, Ok(&[])),
        asked_of(ours, 199_999 - KEPT_FOR, Ok(&[])),
        // Main's merge-net has moved since, or git names none.
        asked_of((Some("another"), MEANS), 200_000, Ok(&[])),
        asked_of((None, MEANS), 200_000, Ok(&[])),
        // Kept before a weighing said what it means, and by one that
        // means more than this program knows.
        asked_of((Some("a-program"), 1), 200_000, Ok(&[])),
        asked_of((Some("a-program"), MEANS + 1), 200_000, Ok(&[])),
        asked_of(ours, 200_000, Err("git's words")),
        asked_of(ours, 200_000, Ok(&["m"])),
        asked_of(ours, 200_000, Ok(&["m", "n\no", "p", "q", "r"])),
    ];
    let why = |why: &str| Err(why.to_owned());
    let others = "the merge-net that kept it meant otherwise by one";
    let aged = "it was kept more than a day ago, or is dated a day ahead";
    assert_eq!(
        came,
        [
            (Ok(None), true),
            (Ok(None), true),
            (Ok(None), true),
            (why(aged), false),
            (why(aged), false),
            (Ok(None), true),
            (Ok(None), true),
            (why(others), false),
            (why(others), false),
            (
                why("git didn't say what main has moved since: git's words"),
                true
            ),
            (why("main has since moved m"), true),
            (why("main has since moved m, n o, p and 2 more"), true),
        ],
        "a kept weighing didn't speak within a day of a main that reached nothing, to the \
         program that kept it, another or one git doesn't name; or spoke a day past or \
         ahead, meaning otherwise than this program does, where git didn't say or where \
         main moved what reaches the change; or why isn't said"
    );
}

#[test]
fn a_weighing_is_read_as_it_was_kept_and_only_from_a_plain_file_named_as_a_commit() {
    let root = scratch("kept");
    let weighing = Weighing {
        main: "a1".into(),
        built: files(&["one", "two"]),
        program: "a-program".into(),
        at: 1000,
        means: MEANS,
    };
    keep(&root, "0123abcd", &weighing).unwrap();
    keep(&root, "../0123abcd", &weighing).unwrap();
    let folder = root.join("weighed");
    let whole = fs::read_to_string(folder.join("0123abcd")).unwrap();
    // Cut short, as the first take kept one, with a main that is no
    // commit's name, and behind a link.
    fs::write(folder.join("89ab"), &whole[..whole.len() / 2]).unwrap();
    let first = "{\"checked\": \"c1\", \"main\": \"a1\", \"shared\": [\"m\"], \"at\": 1000}\n";
    fs::write(folder.join("cdef"), first).unwrap();
    fs::write(folder.join("4567"), whole.replace("\"a1\"", "\"HEAD~1\"")).unwrap();
    std::os::unix::fs::symlink(folder.join("0123abcd"), folder.join("fedc")).unwrap();
    // As a program kept one before weighings said what they mean.
    let before = whole.replace(&format!("\"means\":{MEANS},"), "");
    fs::write(folder.join("ba98"), &before).unwrap();
    let meant = kept(&root, "ba98").map(|kept| kept.means);
    let read = [
        "0123abcd",
        "../0123abcd",
        "89ab",
        "cdef",
        "4567",
        "fedc",
        "0000",
    ]
    .map(|commit| kept(&root, commit).is_some());
    let was = kept(&root, "0123abcd");
    let mut beside: Vec<_> = fs::read_dir(&root).unwrap().flatten().collect();
    beside.sort_by_key(std::fs::DirEntry::file_name);
    let beside: Vec<_> = beside.iter().map(std::fs::DirEntry::file_name).collect();
    fs::remove_dir_all(&root).unwrap();
    assert_eq!(
        was,
        Some(weighing),
        "a weighing kept isn't read as it was kept"
    );
    assert_eq!(
        (before.len() < whole.len(), meant),
        (true, Some(1)),
        "a weighing that doesn't say what it means isn't read as one kept before they did"
    );
    assert_eq!(
        (read, beside),
        (
            [true, false, false, false, false, false, false],
            vec!["weighed".into()]
        ),
        "a weighing was read from a name that is no commit's, a file cut short, one as \
         the first take kept it, one whose main is no commit's name, a link or no file; \
         or one was kept outside the folder"
    );
}

#[test]
fn a_weighing_kept_over_a_day_goes_as_the_next_is_kept() {
    let root = scratch("old");
    let weighing = |at: u64| Weighing {
        main: "a1".into(),
        built: files(&["one"]),
        program: "a-program".into(),
        at,
        means: MEANS,
    };
    // One dated days ahead goes as the next is kept.
    keep(&root, "aaaa", &weighing(1002 + 3 * KEPT_FOR)).unwrap();
    keep(&root, "0123", &weighing(1000)).unwrap();
    let ahead = kept(&root, "aaaa").is_some();
    // What holds no time stays: another ask may be writing it.
    fs::write(root.join("weighed").join("ffff.1-0.partial"), "").unwrap();
    fs::create_dir_all(root.join("weighed").join("a-folder")).unwrap();
    // Nor is a link followed to a weighing kept elsewhere.
    fs::write(root.join("elsewhere"), "{\"at\": 1}\n").unwrap();
    std::os::unix::fs::symlink(root.join("elsewhere"), root.join("weighed").join("a-link"))
        .unwrap();
    keep(&root, "4567", &weighing(1000 + KEPT_FOR)).unwrap();
    let stays = kept(&root, "0123").is_some();
    keep(&root, "89ab", &weighing(1001 + KEPT_FOR)).unwrap();
    let mut left: Vec<String> = fs::read_dir(root.join("weighed"))
        .unwrap()
        .map(|file| file.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    left.sort();
    fs::remove_dir_all(&root).unwrap();
    assert_eq!(
        (ahead, stays, left),
        (
            false,
            true,
            files(&["4567", "89ab", "a-folder", "a-link", "ffff.1-0.partial"])
        ),
        "a weighing dated days ahead stayed, one kept a day went, one kept a second \
         longer stayed, or what holds no weighing went, a link among it"
    );
}

/// What `weigh` was given at each of `asks` of one head in turn, with
/// what was said: whether the ask's build passes, what main has moved
/// since any weighing kept that reaches the change, and the checks
/// the pass names. A build that passes says so as `ready/merged.rs`
/// does.
fn weighed(
    root: &Path,
    program: Option<&str>,
    asks: &[(bool, &[&str], &[&str])],
) -> (Vec<(Vec<String>, String)>, Vec<String>) {
    weighed_as(root, program, asks, true)
}

/// [`weighed`], what main moved being `tied` to what the change is
/// built from or not. Each ask is made as its build is kept.
fn weighed_as(
    root: &Path,
    program: Option<&str>,
    asks: &[(bool, &[&str], &[&str])],
    tied: bool,
) -> (Vec<(Vec<String>, String)>, Vec<String>) {
    let (given, said) = (RefCell::new(Vec::new()), RefCell::new(Vec::new()));
    // Each ask a minute after the last, the first as its build is kept.
    let mut now = 1000;
    for (passes, reached, named) in asks {
        let named = files(named);
        let weigh = |named: &[String], said: &str| {
            given.borrow_mut().push((named.to_vec(), said.to_owned()));
            if *passes {
                passed_at("0123abcd", "a1", named, 1000);
                return ExitCode::SUCCESS;
            }
            ExitCode::FAILURE
        };
        let through = |weighed_at: &str, moved: &str| {
            let kept = format!("kept as heard at {weighed_at} through {moved}");
            said.borrow_mut().push(kept);
        };
        let asks = Asks {
            program,
            now,
            reached: &|_| {
                Ok(Reached {
                    files: files(reached),
                    tied,
                })
            },
            say: &|line| said.borrow_mut().push(line.to_owned()),
            through: &through,
            pass: &|| None,
        };
        let _ = merges_by(root, "0123abcd", (&named, "yes"), &asks, &weigh);
        now += 60;
    }
    (given.into_inner(), said.into_inner())
}

#[test]
fn a_head_is_weighed_whole_until_a_build_passes_and_then_for_what_that_didnt_build() {
    let root = scratch("merges");
    let (both, three) = (&["one", "two"][..], &["one", "two", "three"][..]);
    let (given, said) = weighed(
        &root,
        Some("a-program"),
        &[
            // A build that fails keeps nothing, so the next is whole.
            (false, &[], both),
            (true, &[], both),
            // The weighing stands, and a check named since is built;
            // that build keeps nothing, so the check is built again.
            (true, &[], three),
            (true, &[], three),
            (true, &[], both),
            // Main moved what reaches the change.
            (true, &["m"], both),
        ],
    );
    // Outside a weighing, a build that passes keeps nothing.
    passed_at("4567", "a1", &files(both), 1000);
    let outside = kept(&root, "4567");
    fs::remove_dir_all(&root).unwrap();
    let whole = (files(both), "yes".to_owned());
    let since = "and main has moved nothing that reaches the change since";
    let stood = |rest: &[&str], but: &str| {
        (
            files(rest),
            format!("yes; they were built where it landed on a1{but}, {since}"),
        )
    };
    let but = ", but for 1 it didn't build";
    assert_eq!(
        (given, outside),
        (
            vec![
                whole.clone(),
                whole.clone(),
                stood(&["three"], but),
                stood(&["three"], but),
                stood(&[], ""),
                whole
            ],
            None
        ),
        "a head's named checks weren't built until a build of them passed, weren't left \
         to that weighing while it stood but for those it didn't build, or weren't built \
         again once main moved what reaches the change; or a build outside a weighing \
         was kept as one"
    );
    let stands = "the checks that pass named were built at what 0123abcd landed on a1 as, \
                  and origin's main has since moved nothing that reaches the change, so they \
                  aren't built again";
    assert_eq!(
        said,
        [
            format!("{stands}{but}"),
            format!("{stands}{but}"),
            stands.to_owned(),
            "the checks built at what 0123abcd landed on a1 as are built again: main has \
             since moved m"
                .to_owned(),
        ],
        "a weighing that stands, or one that doesn't, isn't said with why"
    );
}

#[test]
fn a_program_git_doesnt_name_keeps_no_weighing() {
    let root = scratch("unnamed");
    let both = &["one", "two"][..];
    let (given, _) = weighed(&root, None, &[(true, &[], both), (true, &[], both)]);
    let whole = (files(both), "yes".to_owned());
    assert!(
        !root.exists() && given == [whole.clone(), whole],
        "a program git doesn't name kept a weighing with no keeper to name"
    );
}

#[test]
fn a_weighing_heard_through_a_landing_builds_what_it_lacked_and_is_kept_as_it_was() {
    let root = scratch("fresh");
    let (both, three) = (&["one", "two"][..], &["one", "two", "three"][..]);
    let asks: [(bool, &[&str], &[&str]); 2] = [(true, &[], both), (true, &["m", "n"], three)];
    let (given, said) = weighed_as(&root, Some("a-program"), &asks, false);
    let after = kept(&root, "0123abcd").map(|kept| (kept.main, kept.built, kept.at));
    fs::remove_dir_all(&root).unwrap();
    let left = "yes; they were built where it landed on a1 no more than 10 minutes ago and \
                not again at this main, but for 1 it didn't build, and what main has moved \
                since, m, n, is left to main's own run after the merge";
    assert_eq!(
        given,
        [
            (files(both), "yes".to_owned()),
            (files(&["three"]), left.to_owned())
        ],
        "a weighing just kept wasn't heard through what main moved, but for the check \
         it didn't build; or the yes doesn't say what is left to main's own run"
    );
    assert_eq!(
        said,
        [
            "kept as heard at a1 through m, n",
            "the checks that pass named were built at what 0123abcd landed on a1 as no more \
             than 10 minutes ago; origin's main has since moved m, n, which the change moved \
             too and no build compiles, so they aren't built again, but for 1 it didn't \
             build, and main's own run after the merge reads what the two make together"
        ],
        "a weighing heard through a landing isn't kept as that, or isn't said with what \
         main moved"
    );
    assert_eq!(
        after,
        Some(("a1".to_owned(), files(both), 1000)),
        "a weighing heard through a landing was kept anew, as if made at the later main \
         or at the time it was heard"
    );
}

#[test]
fn a_line_that_couldnt_be_kept_is_named_as_the_kind_it_was() {
    assert_eq!(
        ["weighing", "pass", "yes", "yes-harness", "met-join"].map(kept_as),
        [
            "a weighing heard through what main moved",
            "a weighing heard through what main moved",
            "a yes that stood past a move of main",
            "a yes that stood past a move of main",
            "a move of main that met the harness's gate",
        ],
        "a yes that stood, or a move that met the harness's gate, is named as a \
         weighing heard through where its line couldn't be kept"
    );
}

#[test]
fn each_weighing_heard_through_a_landing_is_a_line_that_can_be_counted() {
    let root = scratch("through");
    heard_through(&root, ("0123", "b2"), ("a1", "weighing"), "m, n", 1000);
    heard_through(&root, ("4567", "c3"), ("b2", "pass"), "p", 1060);
    let kept = fs::read_to_string(root.join("through.jsonl")).unwrap();
    fs::remove_dir_all(&root).unwrap();
    let lines: Vec<Value> = kept
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(
        lines,
        [
            json!({"at": 1000, "head": "0123", "main": "b2", "weighed_at": "a1",
                "moved": "m, n", "on": "weighing"}),
            json!({"at": 1060, "head": "4567", "main": "c3", "weighed_at": "b2",
                "moved": "p", "on": "pass"}),
        ],
        "each weighing heard through a landing isn't kept as a line of its own, whole"
    );
}

// 8 December: main's merge-net moved eight times in two hours, and
// each new program built again what the last had.
#[test]
fn a_weighing_one_program_kept_is_left_to_by_the_next() {
    let root = scratch("next");
    let both = &["one", "two"][..];
    let (first, _) = weighed(&root, Some("a-program"), &[(true, &[], both)]);
    let (second, _) = weighed(&root, Some("another"), &[(true, &[], both)]);
    let (unnamed, _) = weighed(&root, None, &[(true, &[], both)]);
    fs::remove_dir_all(&root).unwrap();
    let built: Vec<usize> = [first, second, unnamed]
        .iter()
        .map(|given| given.first().map_or(usize::MAX, |(named, _)| named.len()))
        .collect();
    assert_eq!(
        built,
        [2, 0, 0],
        "the checks one program built and kept were built again by the next, or by one \
         git doesn't name"
    );
}
