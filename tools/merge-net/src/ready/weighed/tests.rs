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
fn put(repo: &Path, file: &str, words: &str) -> String {
    fs::create_dir_all(repo.join(file).parent().unwrap()).unwrap();
    add(repo, file, words)
}

/// A repository whose main holds the crates `a`, which reads `b`, and
/// `c`, and a head cut there that changed a file of `a` and added a
/// file no crate holds and a list file: the repository, main's commit
/// and the head's.
fn reaching(name: &str) -> (PathBuf, String, String) {
    let repo = scratch(name);
    fs::create_dir_all(&repo).unwrap();
    git_in(&repo, &["init", "-q", "-b", "main"]);
    let reads = "[package]\nname = \"a\"\n[dependencies]\nb = { path = \"../b\" }\n";
    put(&repo, "a/Cargo.toml", reads);
    put(&repo, "b/Cargo.toml", "[package]\nname = \"b\"\n");
    put(&repo, "c/Cargo.toml", "[package]\nname = \"c\"\n");
    let main = put(&repo, "a/src/lib.rs", "a's\n");
    git_in(&repo, &["checkout", "-q", "-b", "head"]);
    put(&repo, "a/src/lib.rs", "the head's\n");
    put(&repo, "both.txt", "the head's\n");
    let head = put(&repo, "tools/merge-net/quarantine/vm-x.json", "[]\n");
    (repo, main, head)
}

#[test]
fn what_main_moved_since_reaches_a_change_by_its_files_its_crates_and_what_no_crate_holds() {
    let (repo, main, head) = reaching("reached");
    // What main moves after the weighing's, and what of it reaches
    // the change.
    let moves: [(&[&str], &[&str]); 12] = [
        (&["c/src/lib.rs"], &[]),
        (&["notes.txt"], &[]),
        (&["docs/a.md"], &[]),
        (&["c/checks.nix"], &[]),
        (&["a/src/lib.rs"], &["a/src/lib.rs"]),
        (&["both.txt"], &["both.txt"]),
        (&["a/src/other.rs"], &["a/src/other.rs"]),
        (&["b/src/lib.rs"], &["b/src/lib.rs"]),
        (
            &["modules/quarantine-list/src/lib.rs"],
            &["tools/merge-net/quarantine/vm-x.json"],
        ),
        (&["flake.lock"], &["flake.lock"]),
        (
            &["modules/clippy/clippy.nix"],
            &["modules/clippy/clippy.nix"],
        ),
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
        // Asked below the repository's top too: the first take read a
        // file's name from the folder asked in, and there said main
        // had moved none.
        let top = reached_since(&repo, &head, &at, &main);
        let below = reached_since(&repo.join("a"), &head, &at, &main);
        assert_eq!(top, below, "asked below the top, main moved otherwise");
        came.push(top);
    }
    let unrelated = reached_since(&repo, &head, &main, &head);
    fs::remove_dir_all(&repo).unwrap();
    let reached: Vec<_> = moves
        .iter()
        .map(|(_, reached)| Ok(files(reached)))
        .collect();
    assert_eq!(
        came, reached,
        "what main moved since doesn't reach the change by the files both moved, the \
         crates beside its own, what judges its list file and each nix file or lock no \
         crate holds, each once, or something else does"
    );
    assert!(
        unrelated.is_err_and(|why| why.contains("doesn't come after")),
        "a main that doesn't come after the weighing's was asked what it moved"
    );
}

/// What a weighing kept by `a-program` at 1000 is asked of by
/// `program` at `now`, main having since moved `reached`: why it
/// doesn't speak, and whether git was asked.
fn asked_of(
    program: Option<&str>,
    now: u64,
    reached: Result<&[&str], &str>,
) -> (Option<String>, bool) {
    let kept = Weighing {
        main: "a1".into(),
        built: files(&["one"]),
        program: "a-program".into(),
        at: 1000,
    };
    let asked = RefCell::new(false);
    let reached = |from: &str| {
        assert_eq!(
            from, "a1",
            "git was asked of another main than the kept one"
        );
        asked.replace(true);
        reached.map(files).map_err(str::to_owned)
    };
    let asks = Asks {
        program,
        now,
        reached: &reached,
        say: &|_| {},
    };
    (silent(&kept, &asks), asked.into_inner())
}

#[test]
fn a_kept_weighing_speaks_to_its_own_program_within_a_day_where_main_reached_nothing() {
    let ours = Some("a-program");
    let came = [
        asked_of(ours, 1000, Ok(&[])),
        asked_of(ours, 1000 + KEPT_FOR, Ok(&[])),
        // A clock set back since says no day has gone.
        asked_of(ours, 10, Ok(&[])),
        asked_of(ours, 1001 + KEPT_FOR, Ok(&[])),
        asked_of(Some("another"), 1000, Ok(&[])),
        asked_of(None, 1000, Ok(&[])),
        asked_of(ours, 1000, Err("git's words")),
        asked_of(ours, 1000, Ok(&["m"])),
        asked_of(ours, 1000, Ok(&["m", "n\no", "p", "q", "r"])),
    ];
    let why = |why: &str| Some(why.to_owned());
    let others = "another merge-net kept it, or git doesn't name this one";
    assert_eq!(
        came,
        [
            (None, true),
            (None, true),
            (None, true),
            (why("it was kept more than a day ago"), false),
            (why(others), false),
            (why(others), false),
            (
                why("git didn't say what main has moved since: git's words"),
                true
            ),
            (why("main has since moved m"), true),
            (why("main has since moved m, n o, p and 2 more"), true),
        ],
        "a kept weighing didn't speak to the program that kept it within a day of a main \
         that reached nothing, or spoke past the day, to another program, where git \
         didn't say or where main moved what reaches the change; or why isn't said"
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
    };
    keep(&root, "0123", &weighing(1000)).unwrap();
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
        (stays, left),
        (
            true,
            files(&["4567", "89ab", "a-folder", "a-link", "ffff.1-0.partial"])
        ),
        "a weighing kept a day went, one kept a second longer stayed, or what holds \
         no weighing went, a link among it"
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
    let (given, said) = (RefCell::new(Vec::new()), RefCell::new(Vec::new()));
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
        let asks = Asks {
            program,
            now: 1000,
            reached: &|_| Ok(files(reached)),
            say: &|line| said.borrow_mut().push(line.to_owned()),
        };
        let _ = merges_by(root, "0123abcd", (&named, "yes"), &asks, &weigh);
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
        "a program git doesn't name kept a weighing none could hear, or heard one"
    );
}
