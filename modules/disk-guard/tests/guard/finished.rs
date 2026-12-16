use disk_guard::finished::{
    Answers, Checkout, Predicate, Tracked, ask, changed, read, tracked_installs,
};
use regex_lite::Regex;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// Runs git in a fixture repository, reading none of the machine's own
/// configuration, so the fixture is the same wherever the tests run.
pub(crate) fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.com")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.com")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

pub(crate) fn repository(dir: &Path) -> String {
    git(dir, &["init", "-q", "-b", "main"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", "first"]);
    git(
        dir,
        &[
            "remote",
            "add",
            "origin",
            "https://example.com/team/project.git",
        ],
    );
    git(
        dir,
        &[
            "remote",
            "add",
            "fork",
            "https://example.com/me/project.git",
        ],
    );
    git(dir, &["rev-parse", "HEAD"])
}

/// Whether git tracks a file in `folder` of the checkout at `dir`, asked
/// afresh, as a survey's first ask of a checkout is.
pub(crate) fn tracks(dir: &Path, folder: &Path) -> bool {
    Tracked::default().tracks(dir, folder, || tracked_installs(dir))
}

/// A file written at `path` of the checkout at `top`, its folders made.
fn write(top: &Path, path: &str) {
    fs::create_dir_all(top.join(path).parent().unwrap()).unwrap();
    fs::write(top.join(path), "x").unwrap();
}

#[test]
fn git_names_the_files_it_tracks_in_folders_named_as_installs_are() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path().canonicalize().unwrap();
    let head = repository(&top);
    // A fixture committed under a name git would quote, two files of
    // one install, a file staged and no more, a repository of its own
    // that git tracks as one entry, and an install nothing tracks
    // beside a file of the checkout's own.
    write(&top, "t\u{e9}st dir/fixtures/node_modules/test_module.js");
    write(
        &top,
        "t\u{e9}st dir/fixtures/node_modules/deep/node_modules/a.js",
    );
    write(
        &top,
        "t\u{e9}st dir/fixtures/node_modules/deep/node_modules/b.js",
    );
    git(&top, &["add", "-f", "t\u{e9}st dir"]);
    git(&top, &["commit", "-q", "-m", "a fixture"]);
    write(&top, ".venv/pyvenv.cfg");
    git(&top, &["add", "-f", ".venv"]);
    let own = format!("160000,{head},deps/node_modules");
    git(&top, &["update-index", "--add", "--cacheinfo", &own]);
    write(&top, "web/node_modules/left-pad/index.js");
    write(&top, "web/package.json");
    git(&top, &["add", "-f", "web/package.json"]);
    let fixture = top.join("t\u{e9}st dir/fixtures/node_modules");
    assert_eq!(
        tracked_installs(&top),
        Some(vec![
            top.join(".venv"),
            top.join("deps/node_modules"),
            fixture.clone(),
            fixture.join("deep/node_modules"),
        ]),
        "the checkout's installs git tracks a file in, each once"
    );
    assert!(tracks(&top, &fixture), "a fixture committed");
    assert!(tracks(&top, &top.join(".venv")), "staged and no more");
    assert!(
        !tracks(&top, &top.join("web/node_modules")),
        "an install git tracks nothing in"
    );
    // A tree cut from the repository, whose `.git` is a file, answers
    // as the repository does.
    let trees = tempfile::tempdir().unwrap();
    let cut = trees.path().canonicalize().unwrap().join("cut");
    let add = ["worktree", "add", "-q", "--detach", cut.to_str().unwrap()];
    git(&top, &add);
    let cut_fixture = cut.join("t\u{e9}st dir/fixtures/node_modules");
    assert_eq!(
        tracked_installs(&cut),
        Some(vec![
            cut_fixture.clone(),
            cut_fixture.join("deep/node_modules")
        ]),
        "what git tracks in a tree cut from the repository"
    );
}

#[test]
fn a_git_that_cannot_say_what_it_tracks_gives_no_answer() {
    // A folder with no repository in it or above it tracks nothing.
    let loose = tempfile::tempdir().unwrap();
    fs::create_dir(loose.path().join(".git")).unwrap();
    assert_eq!(tracked_installs(loose.path()), Some(Vec::new()));
    // A tree whose repository lies elsewhere and can't be reached is a
    // checkout git can't read, not a folder with none.
    let cut = tempfile::tempdir().unwrap();
    fs::write(
        cut.path().join(".git"),
        "gitdir: /nowhere/.git/worktrees/x\n",
    )
    .unwrap();
    assert_eq!(tracked_installs(cut.path()), None, "a tree cut off");
    // More names than are kept: a list cut short would leave out every
    // install after the cut.
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path().canonicalize().unwrap();
    repository(&top);
    let blob = git(&top, &["hash-object", "-w", "--stdin"]);
    let long = "n".repeat(180);
    let entry = |file: u32| format!("100644 {blob}\tbig/node_modules/{long}/{file}");
    let many: Vec<String> = (0..6000).map(entry).collect();
    fs::write(top.join("many"), many.join("\n") + "\n").unwrap();
    let mut add = Command::new("git");
    add.arg("-C")
        .arg(&top)
        .args(["update-index", "--index-info"]);
    add.stdin(fs::File::open(top.join("many")).unwrap());
    assert!(add.status().unwrap().success(), "git took the entries");
    assert_eq!(
        tracked_installs(&top),
        None,
        "more than a mebibyte of names"
    );
    assert!(
        tracks(&top, &top.join("web/node_modules")),
        "with no answer"
    );
    // An index git can't read.
    fs::write(top.join(".git/index"), "not an index").unwrap();
    assert_eq!(tracked_installs(&top), None, "an index git can't read");
}

// A folder nobody ran git in can name, in its own configuration, a
// command git runs whenever it reads the index: unpacked or copied
// under a root the guard walks, it would run as the guard's account.
#[test]
fn asking_what_git_tracks_runs_no_command_the_checkout_names() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path().canonicalize().unwrap();
    repository(&top);
    let (watcher, ran) = (top.join("watcher"), top.join("ran"));
    fs::write(&watcher, format!("#!/bin/sh\ntouch '{}'\n", ran.display())).unwrap();
    fs::set_permissions(&watcher, fs::Permissions::from_mode(0o755)).unwrap();
    git(
        &top,
        &["config", "core.fsmonitor", watcher.to_str().unwrap()],
    );
    git(&top, &["ls-files"]);
    assert!(ran.exists(), "git runs the command a checkout names");
    fs::remove_file(&ran).unwrap();
    assert_eq!(tracked_installs(&top), Some(Vec::new()));
    assert!(!ran.exists(), "the guard's ask ran the checkout's command");
}

#[test]
fn what_git_tracks_is_asked_once_a_checkout_a_survey() {
    let app = Path::new("/src/app");
    let asked = std::cell::RefCell::new(Vec::new());
    let ask = |dir: &'static str, tracked: Option<Vec<PathBuf>>| {
        let asked = &asked;
        move || {
            asked.borrow_mut().push(dir);
            tracked
        }
    };
    let fixture = || {
        Some(vec![
            PathBuf::from("/src/app/Test/node_modules/deep/.venv"),
            PathBuf::from("/src/app/old/.venv-kept/node_modules"),
        ])
    };
    let mut survey = Tracked::default();
    let mut found = vec![
        survey.tracks(
            app,
            Path::new("/src/app/Test/node_modules"),
            ask("app", fixture()),
        ),
        survey.tracks(
            app,
            Path::new("/src/app/web/node_modules"),
            ask("app", None),
        ),
        // The disk spells the folder another way than git's index does.
        survey.tracks(
            app,
            Path::new("/src/app/test/node_modules"),
            ask("app", None),
        ),
        survey.tracks(
            app,
            // A folder whose name another's only opens with.
            Path::new("/src/app/old/.venv"),
            ask("app", None),
        ),
        // Another checkout, and one git gave no answer for.
        survey.tracks(
            Path::new("/src/lib"),
            Path::new("/src/lib/.venv"),
            ask("lib", fixture()),
        ),
        survey.tracks(
            Path::new("/src/odd"),
            Path::new("/src/odd/.venv"),
            ask("odd", None),
        ),
        // A name the walk might learn that git is never asked of.
        survey.tracks(
            app,
            Path::new("/src/app/vendor"),
            ask("app", Some(Vec::new())),
        ),
    ];
    // The next survey believes nothing of the last.
    let mut next = Tracked::default();
    found.push(next.tracks(
        app,
        Path::new("/src/app/Test/node_modules"),
        ask("next", Some(Vec::new())),
    ));
    assert_eq!(
        (found, asked.into_inner()),
        (
            vec![true, false, true, false, false, true, true, false],
            vec!["app", "lib", "odd", "next"]
        ),
        "whether each folder counted as tracked, and the checkouts git was asked of"
    );
    // An install holding a repository of its own is kept unasked.
    let own = tempfile::tempdir().unwrap();
    let clone = own.path().join("node_modules");
    fs::create_dir_all(clone.join(".git")).unwrap();
    assert!(
        Tracked::default().tracks(own.path(), &clone, || Some(Vec::new())),
        "a repository of its own at an install's path"
    );
}

#[test]
fn a_checkout_is_read_with_its_branch_head_and_remote() {
    let dir = tempfile::tempdir().unwrap();
    let head = repository(dir.path());
    assert_eq!(
        read(dir.path()).unwrap(),
        Checkout {
            branch: Some("main".into()),
            head: head.clone(),
            remote: "https://example.com/team/project.git".into(),
        }
    );
    git(dir.path(), &["checkout", "-q", "-b", "work"]);
    git(dir.path(), &["config", "branch.work.remote", "fork"]);
    assert_eq!(
        read(dir.path()).unwrap().remote,
        "https://example.com/me/project.git"
    );
    git(dir.path(), &["checkout", "-q", "--detach"]);
    assert_eq!(read(dir.path()).unwrap().branch, None);
}

#[test]
fn a_checkout_with_tracked_work_not_committed_is_changed() {
    let dir = tempfile::tempdir().unwrap();
    repository(dir.path());
    fs::write(dir.path().join("lib.rs"), "one").unwrap();
    git(dir.path(), &["add", "lib.rs"]);
    git(dir.path(), &["commit", "-q", "-m", "lib"]);
    // A build folder git doesn't know of is no one's work.
    fs::create_dir(dir.path().join("target")).unwrap();
    fs::write(dir.path().join("target/out"), "").unwrap();
    assert!(!changed(dir.path()), "as committed");
    fs::write(dir.path().join("lib.rs"), "two").unwrap();
    assert!(changed(dir.path()), "edited");
    git(dir.path(), &["checkout", "-q", "--", "lib.rs"]);
    fs::write(dir.path().join("new.rs"), "").unwrap();
    git(dir.path(), &["add", "new.rs"]);
    assert!(changed(dir.path()), "added");
}

#[test]
fn a_directory_that_isnt_a_checkout_reads_as_nothing() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(read(dir.path()), None);
}

fn predicate(script: &str) -> Predicate {
    Predicate {
        remote: Regex::new("^https://example\\.com/team/").unwrap(),
        command: vec![
            OsString::from("sh"),
            OsString::from("-c"),
            OsString::from(script),
        ],
        timeout: Duration::from_secs(5),
    }
}

fn checkout() -> Checkout {
    Checkout {
        branch: Some("done".into()),
        head: "abc".into(),
        remote: "https://example.com/team/project.git".into(),
    }
}

#[test]
fn a_predicate_is_asked_in_the_checkout_with_its_branch_head_and_remote() {
    let dir = tempfile::tempdir().unwrap();
    let real = dir.path().canonicalize().unwrap();
    let script = format!(
        r#"[ "$(pwd)" = "{}" ] && [ "$DISK_GUARD_BRANCH" = done ] && [ "$DISK_GUARD_HEAD" = abc ] \
           && [ "$DISK_GUARD_REMOTE" = https://example.com/team/project.git ] \
           && echo '{{"finished": true}}' || echo '{{"finished": false}}'"#,
        real.display()
    );
    assert!(
        ask(&predicate(&script), dir.path(), &checkout()),
        "not asked in the checkout with its branch, head and remote"
    );
    let unfinished = Checkout {
        branch: Some("open".into()),
        ..checkout()
    };
    assert!(
        !ask(&predicate(&script), dir.path(), &unfinished),
        "a checkout on another branch was finished"
    );
}

#[test]
fn anything_but_a_plain_yes_is_not_finished() {
    let dir = tempfile::tempdir().unwrap();
    for script in [
        r#"echo '{"finished": true}'; exit 1"#,
        r"echo 'finished'",
        r#"echo '{"finished": "true"}'"#,
        r#"echo '{"finished": true, "why": "merged"}'"#,
        r#"sleep 10; echo '{"finished": true}'"#,
    ] {
        let mut predicate = predicate(script);
        predicate.timeout = Duration::from_millis(300);
        assert!(!ask(&predicate, dir.path(), &checkout()), "{script}");
    }
    assert!(
        ask(
            &predicate(r#"echo '{"finished": true}'"#),
            dir.path(),
            &checkout()
        ),
        "a plain yes wasn't finished"
    );
}

#[test]
fn a_predicate_is_chosen_by_the_checkouts_remote() {
    let predicates = [predicate("true")];
    assert!(
        disk_guard::finished::predicate_for(&predicates, "https://example.com/team/x").is_some(),
        "no predicate for the team's remote"
    );
    assert!(
        disk_guard::finished::predicate_for(&predicates, "https://example.com/me/x").is_none(),
        "a predicate was chosen for a remote none matches"
    );
}

#[test]
fn a_finished_head_is_remembered_and_an_unfinished_one_asked_again_hourly() {
    let mut answers = Answers::default();
    let dir = Path::new("/home/u/src/project");
    let mut asked = 0;
    let mut answer = |finished: bool| {
        asked += 1;
        finished
    };
    assert!(
        !answers.finished(dir, "abc", 0.0, || answer(false)),
        "a first no was finished"
    );
    assert!(
        !answers.finished(dir, "abc", 3_000.0, || answer(true)),
        "asked again within the hour"
    );
    assert!(
        answers.finished(dir, "abc", 3_700.0, || answer(true)),
        "not asked again past the hour"
    );
    assert!(
        answers.finished(dir, "abc", 900_000.0, || answer(false)),
        "a finished head was asked again"
    );
    assert!(
        !answers.finished(dir, "def", 900_000.0, || answer(false)),
        "a new head kept the last one's answer"
    );
    assert_eq!(asked, 3);
}

#[test]
fn the_answers_for_a_checkout_that_went_are_forgotten() {
    let root = tempfile::tempdir().unwrap();
    let here = root.path().join("here");
    std::fs::create_dir(&here).unwrap();
    let gone = root.path().join("gone");
    let mut answers = Answers::default();
    answers.finished(&here, "abc", 0.0, || true);
    answers.finished(&gone, "abc", 0.0, || true);
    answers.forget_gone();
    let mut asked = Vec::new();
    answers.finished(&here, "abc", 1.0, || {
        asked.push("here");
        true
    });
    answers.finished(&gone, "abc", 1.0, || {
        asked.push("gone");
        true
    });
    assert_eq!(asked, ["gone"]);
}

// A checkout in a folder named in another encoding refused every save of
// the answers, so each guard started asked its forge about every checkout
// again.
#[test]
fn an_answer_for_a_checkout_whose_name_isnt_utf8_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("answers.json");
    let checkout = crate::odd(b"/home/u/src/caf\xe9");
    let mut answers = Answers::default();
    answers.finished(&checkout, "abc", 0.0, || true);
    answers.finished(Path::new("/home/u/src/plain"), "abc", 0.0, || true);
    disk_guard::state::save(&file, &answers)
        .unwrap_or_else(|error| panic!("the answers were refused: {error}"));
    let mut kept: Answers = disk_guard::state::load(&file)
        .unwrap()
        .expect("nothing was saved");
    let mut asked = Vec::new();
    kept.finished(&checkout, "abc", 1.0, || {
        asked.push("odd");
        true
    });
    kept.finished(Path::new("/home/u/src/plain"), "abc", 1.0, || {
        asked.push("plain");
        true
    });
    assert_eq!(asked, [""; 0], "a kept answer was asked for again");
}
