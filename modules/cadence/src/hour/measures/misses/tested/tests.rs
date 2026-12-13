//! How a miss's test is read from its line and found where it runs.

use std::path::Path;
use std::process::Command;

use super::*;

const AT: &str = "2026-11-14T17:24:00-05:00";

/// A ledger line for a miss of `owner`'s, with `test` as its test.
fn miss(owner: &str, what: &str, test: Option<&str>) -> String {
    let mut line = serde_json::json!({"at": AT, "owner": owner, "what": what});
    if let Some(test) = test {
        line["test"] = test.into();
    }
    line.to_string()
}

#[test]
fn a_test_is_named_by_its_repository_path_and_name() {
    assert_eq!(
        test_of("Jitsusama/core.nix modules/x/src/a.rs the_cat_never_waits mid-air"),
        Some(Test {
            repo: "core".to_owned(),
            path: "modules/x/src/a.rs".into(),
            name: "the_cat_never_waits mid-air",
        }),
        "a test's repository, path or name was read wrongly"
    );
    for said in [
        "",
        "core",
        "core modules/x.rs",
        "core modules/x.rs  ",
        "core --output=x a",
        "core modules/x.rs a\nb",
    ] {
        assert_eq!(test_of(said), None, "{said:?} was read as a test");
    }
}

#[test]
fn each_miss_is_judged_by_whether_its_test_runs_here() {
    let ledger = [
        miss("XY9H5C", "cat waits 2 s", None),
        miss("RCTRF8", "History paused", Some("somewhere")),
        miss("QCXZEB", "Super+S", Some("core src/a.rs runs")),
        miss("ZINAWZ", "Reader titles", Some("core src/a.rs gone")),
        miss("88LQC0", "backup notice", Some("world src/a.rs anything")),
        miss("16V6F4", "lost Colemak", Some("core src/a.rs unseen")),
        r#"{"at": "x", "owner": "WCJQSG", "what": "carried", "carried": true}"#.to_owned(),
        r#"{"at": "y", "owner": "IKQ63G", "what": "reassured", "none": "x", "none_at_ms": 1}"#
            .to_owned(),
        r#"{"at": "z", "owner": "IKQ63G", "what": "asked", "fixed": "x", "fixed_at_ms": 1}"#
            .to_owned(),
    ]
    .join("\n");
    let look = |unseen| {
        move |test: &Test<'_>| match (test.repo.as_str(), test.name) {
            ("world", _) => Look::Unknown,
            (_, "runs") => Look::Runs,
            (_, "unseen") => unseen,
            _ => Look::Missing,
        }
    };
    let m = judged(&ledger, look(Look::Blind));
    assert_eq!(
        m.behind,
        vec![
            format!("cat waits 2 s ({AT}), naming no test · XY9H5C"),
            format!(
                "History paused ({AT}), its test \"somewhere\" isn't REPO PATH NAME \
                 · RCTRF8"
            ),
            format!(
                "Reader titles ({AT}), its test gone isn't in core's src/a.rs as it runs \
                 here · ZINAWZ"
            ),
            format!(
                "backup notice ({AT}), its test is in world, which cadence has no \
                 checkout of · 88LQC0"
            ),
            "carried (x), naming no test · WCJQSG".to_owned(),
        ],
        "a miss was judged wrongly, or one that runs, unseen or said none was counted, or \
         one carried wasn't"
    );
    assert_eq!(m.now, 5.0, "the count isn't its lines'");
    assert_eq!(
        m.owner, "XY9H5C",
        "the oldest untested miss's owner doesn't lead"
    );
    // An owner's ask isn't closed for a miss the hour couldn't see.
    assert_eq!(m.target, None, "an hour that couldn't look judged");
    assert!(
        m.says
            .ends_with("(1 couldn't be looked for, so none is judged)"),
        "the miss the hour couldn't look for went unsaid: {}",
        m.says
    );
    let seen = judged(&ledger, look(Look::Runs));
    assert_eq!(seen.target, Some(0.0), "a whole ledger was left unjudged");
}

#[test]
fn a_ledger_not_read_whole_judges_none() {
    let ledger = format!("{}\nnot json", miss("XY9H5C", "cat waits", None));
    let m = judged(&ledger, |_| Look::Runs);
    assert_eq!(m.target, None, "a ledger not read whole was judged");
    assert!(
        m.says.ends_with(super::super::UNREAD),
        "the ledger not read whole went unsaid: {}",
        m.says
    );
}

/// A test of core's in `path` named `name`.
fn test(path: &'static str, name: &'static str) -> Test<'static> {
    Test {
        repo: "core".to_owned(),
        path: path.into(),
        name,
    }
}

/// A miss's line names a harness test from the harness's own top, where
/// its mirror held it; once the revision installed is core's, the same
/// file is under the harness's folder there. The mirror's main turns to
/// core's before the install does, so the revision read says which.
#[test]
fn a_harness_test_is_found_under_the_harnesss_folder_at_a_revision_of_cores() {
    let scratch = tempfile::tempdir().expect("a scratch folder");
    let repo = scratch.path().join("mirror");
    let write = |file: &str, name: &str| {
        let at = repo.join(file);
        std::fs::create_dir_all(at.parent().expect("a folder")).expect("a scratch history");
        std::fs::write(at, format!("test(\"{name}\", () => {{}});\n")).expect("a test");
    };
    // The harness's own repository, and then core's main, fetched over it.
    write("tests/a.test.ts", "the cat never waits");
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "the harness's own"]);
    let own = git(&repo, &["rev-parse", "HEAD"]);
    git(&repo, &["rm", "-q", "-r", "tests"]);
    write("harness/tests/a.test.ts", "the cat never waits");
    write("harness/tests/b.test.ts", "the dog waits");
    git(&repo, &["add", "."]);
    git(
        &repo,
        &["commit", "-q", "-m", "core, the harness a folder of it"],
    );
    let core = git(&repo, &["rev-parse", "HEAD"]);
    let repos = super::super::Checkouts::from([("harness".to_owned(), repo.clone())]);
    let look = |rev: &str, path: &'static str, name: &'static str| {
        let revs = BTreeMap::from([("harness".to_owned(), Some(rev.to_owned()))]);
        let test = Test {
            repo: "harness".to_owned(),
            path: path.into(),
            name,
        };
        looked(&repos, &revs, &test)
    };
    assert_eq!(
        look(&core, "tests/a.test.ts", "the cat never waits"),
        Look::Runs,
        "a harness test wasn't found under the harness's folder at a revision of core's"
    );
    assert_eq!(
        look(&core, "tests/b.test.ts", "the dog waits"),
        Look::Runs,
        "a test the harness gained in core wasn't found under its folder"
    );
    assert_eq!(
        look(&own, "tests/a.test.ts", "the cat never waits"),
        Look::Runs,
        "a harness test was looked for under core's folder at a revision of the harness's \
         own, though the mirror's main is core's by now"
    );
    assert_eq!(
        look(&own, "tests/b.test.ts", "the dog waits"),
        Look::Missing,
        "a test the install doesn't hold yet was found on the mirror's main"
    );
    assert_eq!(
        look("f00dfeed", "tests/a.test.ts", "the cat never waits"),
        Look::Blind,
        "a revision git couldn't read was taken for the one repository or the other"
    );
    // A test of another repository is looked for where its line says.
    let other = super::super::Checkouts::from([("core".to_owned(), repo.clone())]);
    let revs = BTreeMap::from([("core".to_owned(), Some(core.clone()))]);
    let named = Test {
        repo: "core".to_owned(),
        path: "tests/a.test.ts".into(),
        name: "the cat never waits",
    };
    assert_eq!(
        looked(&other, &revs, &named),
        Look::Missing,
        "a test of core's own was looked for under the harness's folder"
    );
}

/// What git says in `repo`, run as no one's config would change it.
fn git(repo: &Path, args: &[&str]) -> String {
    git_at(repo, None, args)
}

/// What git says in `repo`, as `git` does, committing `at` that time where
/// one is given.
fn git_at(repo: &Path, at: Option<&str>, args: &[&str]) -> String {
    let mut git = Command::new("git");
    git.arg("-C")
        .arg(repo)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "here")
        .env("GIT_AUTHOR_EMAIL", "here@example.org")
        .env("GIT_COMMITTER_NAME", "here")
        .env("GIT_COMMITTER_EMAIL", "here@example.org");
    if let Some(at) = at {
        git.env("GIT_COMMITTER_DATE", at);
    }
    let out = git.output().expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

#[test]
fn a_test_is_found_in_its_path_at_the_revision_that_runs() {
    let scratch = tempfile::tempdir().expect("a scratch folder");
    let repo = scratch.path().join("tested");
    std::fs::create_dir_all(repo.join("src")).expect("a scratch history");
    git(&repo, &["init", "-q", "-b", "main"]);
    std::fs::write(repo.join("src/a.rs"), "fn the_cat_never_waits() {}\n").expect("a test");
    std::fs::write(repo.join("b.rs"), "fn elsewhere() {}\n").expect("another");
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "the test"]);
    // A folder, a pattern or part of a word names no test.
    let cases = [
        (test("src/a.rs", "the_cat_never_waits"), Look::Runs),
        (test("src/a.rs", "elsewhere"), Look::Missing),
        (test("src/a.rs", "the_cat_never"), Look::Missing),
        (test("src", "the_cat_never_waits"), Look::Folder),
        (test(".", "fn"), Look::Missing),
        (test("*", "fn"), Look::Missing),
        (test("src/b.rs", "fn"), Look::Missing),
    ];
    for (test, look) in cases {
        assert_eq!(
            found(&repo, "main", &test),
            look,
            "{test:?} was found wrongly"
        );
    }
    // A repository is read at what runs here, a switch's revision for one
    // it follows and its main for any other, or none it doesn't hold.
    let repos = super::super::Checkouts::from([
        ("core".to_owned(), repo.clone()),
        ("other".to_owned(), repo.clone()),
    ]);
    let head = git(&repo, &["rev-parse", "HEAD"]);
    for (runs, core) in [
        (Some(head.clone()), Some(head.clone())),
        (Some("0000000".to_owned()), None),
        (None, None),
    ] {
        let runs: BTreeMap<String, String> = runs
            .map(|rev| ("core".to_owned(), rev))
            .into_iter()
            .collect();
        let revs = revisions(&repos, &runs);
        assert_eq!(revs["core"], core, "core was read at the wrong revision");
        assert_eq!(
            revs["other"].as_deref(),
            Some("refs/heads/main"),
            "a repository cadence doesn't follow wasn't read at its main"
        );
    }
}

/// A checkout's main is its prefetched main where that holds its
/// origin's, so a fetch that fails while the prefetch goes on doesn't hold
/// it back; else its origin's, so a prefetch that stopped, even one dated
/// after a push that rewrote main, can't outrank it, and a checkout with
/// no prefetch reads its origin's; then its own. Each is judged by the
/// commit it reads, not how it's spelled.
#[test]
fn a_checkouts_main_is_its_prefetch_only_where_that_holds_its_origins() {
    let scratch = tempfile::tempdir().expect("a folder for the scratch history");
    let repo = scratch.path();
    git(repo, &["init", "-q", "-b", "main"]);
    let commit = |message: &str, at: &str| {
        git_at(
            repo,
            Some(at),
            &["commit", "-q", "--allow-empty", "-m", message],
        );
        git(repo, &["rev-parse", "HEAD"])
    };
    let base = commit("base", "2026-11-01T00:00:00Z");
    let ahead = commit("Merge pull request #9 from a/b", "2026-11-03T00:00:00Z");
    // main rewritten from base, dropping #9, by a commit dated before it.
    git(repo, &["checkout", "-q", "--detach", &base]);
    let rewritten = commit("rewritten", "2026-11-02T00:00:00Z");
    let path = repo.to_string_lossy().into_owned();
    let point = |name: &str, at: &str| git(repo, &["update-ref", name, at]);
    let reads = || git(repo, &["rev-parse", super::super::main_of(&path)]);
    let (prefetched, origin) = (
        "refs/prefetch/remotes/origin/main",
        "refs/remotes/origin/main",
    );
    git(repo, &["branch", "-q", "-f", "main", &base]);
    assert_eq!(
        reads(),
        base,
        "a checkout with no origin wasn't read at its own main"
    );
    point(prefetched, &ahead);
    assert_eq!(
        reads(),
        ahead,
        "a checkout with only a prefetched main wasn't read there"
    );
    point(origin, &base);
    assert_eq!(
        reads(),
        ahead,
        "an origin's main a failed fetch left behind was read over the prefetch ahead of it"
    );
    point(origin, &ahead);
    point(prefetched, &base);
    assert_eq!(
        reads(),
        ahead,
        "a prefetch that stopped held a checkout's main back behind its origin's"
    );
    point(origin, &rewritten);
    point(prefetched, &ahead);
    assert_eq!(
        reads(),
        rewritten,
        "a stopped prefetch outranked the main a push rewrote, keeping a merge main dropped"
    );
    point(origin, &ahead);
    git(repo, &["update-ref", "-d", prefetched]);
    assert_eq!(
        reads(),
        ahead,
        "a checkout with no prefetch wasn't read at its origin's main"
    );
}
