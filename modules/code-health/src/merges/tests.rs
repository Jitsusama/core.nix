use super::*;

fn change(merge: &str, written: i64, landed: i64) -> Merged {
    Merged {
        merge: merge.to_owned(),
        title: format!("Merge {merge}"),
        written,
        landed,
        files: Vec::new(),
    }
}

fn touching(files: &[&str]) -> Merged {
    Merged {
        files: files.iter().map(|file| (*file).to_owned()).collect(),
        ..change("a", 0, 0)
    }
}

/// A change touching `files` that landed at `landed`.
fn landing(landed: i64, files: &[&str]) -> Merged {
    Merged {
        landed,
        ..touching(files)
    }
}

/// A figure with the words alone of each entry it names.
fn said(found: Option<(f64, Vec<Named>)>) -> Option<(f64, Vec<String>)> {
    found.map(|(figure, named)| (figure, named.into_iter().map(|one| one.entry).collect()))
}

/// The figure of a day whose week holds it alone.
fn alone(day: &[Merged]) -> Option<(f64, Vec<String>)> {
    said(files_per_change(day, 0, || Ok(day.to_vec())).expect("the week couldn't be read"))
}

/// A week that mustn't be asked for.
fn unasked() -> Result<Vec<Merged>, String> {
    Err("the week was asked for".to_owned())
}

#[test]
fn a_file_a_tenth_of_the_days_changes_touched_is_shared() {
    let mut day: Vec<Merged> = (0..40)
        .map(|each| touching(&[&format!("own-{each}.rs")]))
        .collect();
    day.extend((0..5).map(|_| touching(&["table.nix", "list.json"])));
    day.extend((0..5).map(|_| touching(&["table.nix"])));
    day.extend((0..4).map(|_| touching(&["rare.md"])));
    let (shared, named) = said(shared_files(&day)).expect("54 merges said nothing");
    assert!(
        (shared - 1.0).abs() < f64::EPSILON,
        "not only table.nix, 10 of 54, was shared: {shared}, {named:?}"
    );
    assert_eq!(
        named,
        ["table.nix: 10 of 54 changes"],
        "the shared file wasn't named with its count"
    );
}

#[test]
fn a_few_changes_share_no_file() {
    let day: Vec<Merged> = (0..4).map(|_| touching(&["main.rs"])).collect();
    let (shared, _) = shared_files(&day).expect("four merges said nothing");
    assert!(shared.abs() < f64::EPSILON, "four changes shared {shared}");
    assert_eq!(shared_files(&[]), None, "no merges gave a figure");
}

#[test]
fn the_figure_is_the_middle_change_and_each_is_named_slowest_first() {
    let day = [
        change("aaaaaaaaaaaaaaaa", 0, 600),
        change("bbbbbbbbbbbbbbbb", 0, 3600),
        change("cccccccccccccccc", 0, 1200),
    ];
    let (median, named) = said(edit_to_merge(&day)).expect("three merges said nothing");
    assert!(
        (median - 20.0).abs() < f64::EPSILON,
        "the median was {median}"
    );
    assert_eq!(
        named,
        [
            "bbbbbbbbbbbb Merge bbbbbbbbbbbbbbbb: 60 min",
            "cccccccccccc Merge cccccccccccccccc: 20 min",
            "aaaaaaaaaaaa Merge aaaaaaaaaaaaaaaa: 10 min",
        ],
        "the changes weren't named slowest first"
    );
}

#[test]
fn a_title_past_a_hundred_characters_is_cut_at_a_word_and_marked() {
    let named = |title: String| {
        let mut titled = change("aaaaaaaaaaaaaaaa", 0, 600);
        titled.title = title;
        let (_, named) = said(edit_to_merge(&[titled])).expect("one merge said nothing");
        named
    };
    assert_eq!(
        named("é".repeat(100)),
        [format!("aaaaaaaaaaaa {}: 10 min", "é".repeat(100))],
        "a title of a hundred characters wasn't said whole, with no mark"
    );
    assert_eq!(
        named("é".repeat(101)),
        [format!("aaaaaaaaaaaa {} ...: 10 min", "é".repeat(100))],
        "a title of 101 characters and no word to cut at wasn't said in its first \
         hundred and marked as cut"
    );
    // Words of nine letters: the hundred-and-first character opens the
    // eleventh, so the cut keeps ten.
    assert_eq!(
        named(["abcdefghi"; 12].join(" ")),
        [format!(
            "aaaaaaaaaaaa {} ...: 10 min",
            ["abcdefghi"; 10].join(" ")
        )],
        "a long title wasn't cut at its last whole word, or wasn't marked as cut"
    );
    // A word that ends on the hundredth character is whole, and kept.
    let ends_on_it = format!("{}abcdefghij", "abcdefghi ".repeat(9));
    assert_eq!(
        named(format!("{ends_on_it} and more")),
        [format!("aaaaaaaaaaaa {ends_on_it} ...: 10 min")],
        "a word that ended on the hundredth character was cut away with the rest"
    );
}

#[test]
fn an_even_day_takes_the_two_middle_changes_mean() {
    let day = [change("a", 0, 600), change("b", 0, 1800)];
    let (median, _) = edit_to_merge(&day).expect("two merges said nothing");
    assert!(
        (median - 20.0).abs() < f64::EPSILON,
        "the median was {median}"
    );
}

#[test]
fn the_figure_is_the_middle_changes_files_and_the_widest_are_named() {
    let mut day = vec![
        touching(&["a.rs"]),
        touching(&["a.rs", "b.rs", "c.rs", "d.rs"]),
        touching(&["a.rs", "b.rs"]),
    ];
    day[1].merge = "bbbbbbbbbbbbbbbb".to_owned();
    day[1].title = "Wide".to_owned();
    let (median, named) = alone(&day).expect("three merges said nothing");
    assert!(
        (median - 2.0).abs() < f64::EPSILON,
        "the median was {median}"
    );
    assert_eq!(
        named.first().map(String::as_str),
        Some("bbbbbbbbbbbb Wide: 4 of 4 files"),
        "the widest change wasn't named first: {named:?}"
    );
    assert_eq!(alone(&[]), None, "no merges gave a figure");
}

/// The paths of `paths` read otherwise than `behaviour` says.
fn misread(paths: &[&str], behaviour: bool) -> Vec<String> {
    paths
        .iter()
        .filter(|path| behaves(path) != behaviour)
        .map(|path| (*path).to_owned())
        .collect()
}

/// The tests that prove a change, the notes that say it and a lock
/// a tool wrote beside it are none of its behaviour, where their
/// names leave no doubt of what they are.
#[test]
fn a_file_named_beyond_doubt_a_test_a_note_or_a_lock_is_no_behaviour() {
    let aside = [
        "tests/vm/launcher.py",
        "modules/cadence/tests/hour.rs",
        "panels/__tests__/guard.ts",
        "modules/cadence/src/hour/stuck/tests.rs",
        "tools/reader/tests.py",
        "node/carry_test.go",
        "panels/guard.test.ts",
        "panels/guard.spec.tsx",
        "panels/guard.test.mjs",
        "README.md",
        "modules/cadence/README.md",
        "docs/Readme.md",
        "readme.md",
        "README.MD",
        "CHANGELOG.md",
        "CHANGES.md",
        "HISTORY.md",
        "LICENSE.md",
        "LICENCE.md",
        "NOTICE.md",
        "AUTHORS.md",
        "CONTRIBUTING.md",
        "CODE_OF_CONDUCT.md",
        "docs/SECURITY.md",
        "TODO.md",
        "tests/rules/held-counts.nix",
        "check-descriptions/cadence-asks-when-a-target-slips.nix",
        "tools/reader/check-descriptions/reads-a-day.nix",
        "modules/quickshell/tests/notice.qml",
        "panels/__tests__/guard.snap",
        "panels/__snapshots__/guard.test.ts.snap",
        "flake.lock",
        "modules/cadence/Cargo.lock",
        "environments/staging/.terraform.lock.hcl",
        "panels/package-lock.json",
        "pnpm-lock.yaml",
        "node/go.sum",
    ];
    assert_eq!(
        misread(&aside, false),
        Vec::<String>::new(),
        "a test, a note or a lock was read as behaviour"
    );
}

/// A name that only mentions tests, a `test` that may name an
/// environment or a command, whatever kind of file bears it, a `.md`
/// by any name but a note's, and a name that looks like one set aside
/// are behaviour: read as tests, notes or locks, their drift would go
/// unseen.
#[test]
fn a_name_that_leaves_doubt_is_behaviour() {
    let behaviour = [
        "modules/cadence/src/hour.rs",
        "modules/cadence/checks.nix",
        "modules/cadence/check-descriptions.nix",
        "modules/cadence/descriptions/asks-when-a-target-slips.nix",
        "tools/reader/check-descriptions",
        "modules/code-health/src/terraform_tests.rs",
        "modules/code-health/src/attributes_tests.rs",
        "node/src/speed_test.rs",
        "tools/load_test.py",
        "tools/test_reader.py",
        "modules/reader/src/test_folder.rs",
        "src/test_support/mod.rs",
        "src/testing.rs",
        "modules/mpv/keys-test.sh",
        "node/carry_test.go.orig",
        "modules/theme/SKILL.md",
        "AGENTS.md",
        "CLAUDE.md",
        "node/PROTOCOL.md",
        "GEMINI.md",
        "prompts/SYSTEM.md",
        "modules/neovim/KEYBINDINGS.md",
        "docs/Design.md",
        "README-dev.md",
        "README.tmpl.md",
        "TODO.prompt.md",
        ".github/instructions/security.instructions.md",
        "modules/review/prompts/security.md",
        "prompts/todo.md",
        "skills/release/changelog.md",
        "Changelog.md",
        "jobs/load.test.py",
        "rules/guard.spec.rb",
        "docs/\u{8a2d}\u{8a08}.md",
        "api/openapi.spec.yaml",
        "deploy/values.test.yaml",
        "rpm/tool.spec.in",
        ".env.test.local",
        "settings.test.toml",
        "environments/test/main.tf",
        "overlays/test/kustomization.yaml",
        "environments/test/bootstrap.sh",
        "environments/test/handler.py",
        "overlays/test/patch.js",
        "node/test/carry.rs",
        "node/test/fixtures/carry.json",
        "src/commands/test.rs",
        "cmd/test.go",
        "bin/test.sh",
        "tools/reader/test.py",
        "test.tfvars",
        "tests.toml",
        "package.json",
        "go.mod",
        "pnpm-workspace.yaml",
        "docs/package-lock.json.md",
        "panels/guard.test.d.ts",
        "modules/review/prompts/good.md",
        "docs/glossary.md",
        "node/src/attest.rs",
        "node/src/contests.rs",
        "tools/latest_reader.py",
        "tools/testbed/run.sh",
        "panels/inspect.ts",
        "panels/spec.ts",
        "docs/protocol.txt",
        "README",
        "2026.md",
        "Cargo.toml",
        "lock",
        "md",
    ];
    assert_eq!(
        misread(&behaviour, true),
        Vec::<String>::new(),
        "behaviour was read as a test, a note or a lock"
    );
}

/// Each extension the rule for tests turns on has a case of its own,
/// spelled here and not read from the rule's lists, so one dropped
/// from either list is seen, and one outside them says what a file is
/// about and is behaviour.
#[test]
fn every_program_and_script_extension_marks_its_tests_and_no_other_does() {
    let scripts = ["ts", "tsx", "js", "jsx", "mjs", "cjs"];
    let programs = [
        "rs", "go", "py", "rb", "sh", "bash", "lua", "java", "kt", "c", "cc", "cpp", "h",
    ];
    let marked = scripts.iter().flat_map(|extension| {
        [
            format!("panels/guard.test.{extension}"),
            format!("panels/guard.spec.{extension}"),
        ]
    });
    let aside: Vec<String> = programs
        .iter()
        .chain(&scripts)
        .map(|extension| format!("node/src/tests.{extension}"))
        .chain(marked)
        .collect();
    let aside: Vec<&str> = aside.iter().map(String::as_str).collect();
    assert_eq!(
        misread(&aside, false),
        Vec::<String>::new(),
        "a program's `tests` file, or a script marked a test, was read as behaviour"
    );
    let marked = ["py", "rb", "go", "rs", "snap"]
        .iter()
        .map(|extension| format!("jobs/load.test.{extension}"));
    let behaviour: Vec<String> = ["tf", "nix", "qml", "toml", "yaml", "json"]
        .iter()
        .map(|extension| format!("settings/tests.{extension}"))
        .chain(marked)
        .collect();
    let behaviour: Vec<&str> = behaviour.iter().map(String::as_str).collect();
    assert_eq!(
        misread(&behaviour, true),
        Vec::<String>::new(),
        "a file that is no program's, or no script, was read as a test by its name"
    );
}

/// What places each entry with an owner: a change's files of behaviour,
/// all it touched where none is, with its own figure, and a shared
/// file's own path, which has no figure of its own.
#[test]
fn an_entry_is_placed_by_its_behaviour_else_all_it_touched_and_a_shared_file_by_itself() {
    let day = [
        touching(&["src/a.rs", "tests/a.rs", "README.md"]),
        touching(&["tests/b.rs", "flake.lock"]),
    ];
    let (_, slow) = edit_to_merge(&day).expect("two merges said nothing");
    let placed: Vec<(bool, Vec<&str>)> = slow
        .iter()
        .map(|one| {
            let files = one.files.iter().map(String::as_str).collect();
            (one.own.is_some_and(|own| own.abs() < f64::EPSILON), files)
        })
        .collect();
    assert_eq!(
        placed,
        [
            (true, vec!["src/a.rs"]),
            (true, vec!["tests/b.rs", "flake.lock"])
        ],
        "a change wasn't placed by its behaviour, or by all it touched where it had none, \
         with its own minutes"
    );
    let wide = files_per_change(&day, 0, || Ok(vec![day[0].clone(); 3]))
        .expect("the week wasn't read")
        .expect("three changes of behaviour said nothing");
    assert!(
        wide.1
            .iter()
            .all(|one| one.own.is_some_and(|own| (own - 1.0).abs() < f64::EPSILON)),
        "a change's own figure wasn't its files of behaviour: {wide:?}"
    );
    let day: Vec<Merged> = (0..5).map(|_| touching(&["table.nix"])).collect();
    let (_, shared) = shared_files(&day).expect("five merges said nothing");
    assert_eq!(
        shared,
        [Named {
            entry: "table.nix: 5 of 5 changes".to_owned(),
            own: None,
            files: vec!["table.nix".to_owned()],
        }],
        "a shared file wasn't placed by its own path, with no figure of its own"
    );
}

#[test]
fn a_change_is_as_wide_as_its_behaviour_and_named_with_all_it_touched() {
    let mut day = vec![
        touching(&["src/a.rs", "src/a/tests.rs", "README.md", "Cargo.lock"]),
        touching(&["flake.lock"]),
        touching(&["tests/a.rs", "README.md"]),
        touching(&["src/a.rs", "src/b.rs", "src/c.rs", "tests/c.rs"]),
        touching(&["src/a.rs", "PROTOCOL.md", "README.md"]),
    ];
    day[0].title = "One".to_owned();
    day[3].title = "Three".to_owned();
    day[4].title = "Two".to_owned();
    let (median, named) = alone(&day).expect("three changes of behaviour said nothing");
    assert!(
        (median - 2.0).abs() < f64::EPSILON,
        "the median of one file, two and three was {median}"
    );
    assert_eq!(
        named,
        [
            "a Three: 3 of 4 files",
            "a Two: 2 of 3 files",
            "a One: 1 of 4 files"
        ],
        "a change wasn't named with its files of behaviour out of all it touched, or one \
         of none was named"
    );
    // A week of two changes of behaviour is no design to read: the
    // wider would be half its figure, and alone all of it.
    assert_eq!(
        (alone(&day[..4]), alone(&day[3..4])),
        (None, None),
        "a week of one change of behaviour, or of two, gave a figure"
    );
    assert_eq!(
        files_per_change(&day[1..3], 0, unasked),
        Ok(None),
        "a day whose changes touched no behaviour gave a figure, or asked for its week"
    );
}

/// A day of two changes of behaviour among ten lock moves: read
/// alone, the wide one and the narrow one are its whole figure.
#[test]
fn a_day_of_few_changes_of_behaviour_reads_the_weeks_newest_ten_of_them() {
    let since = 1_000;
    let mut day = vec![
        landing(
            2_100,
            &[
                "a.rs", "b.rs", "c.rs", "d.rs", "e.rs", "f.rs", "g.rs", "h.rs",
            ],
        ),
        landing(2_000, &["a.rs", "README.md"]),
    ];
    day.extend((0..10).map(|each| landing(1_900 - each, &["flake.lock"])));
    let mut week = day.clone();
    week.extend((0..12).map(|each| landing(900 - each, &["a.rs", "b.rs", "tests/a.rs"])));
    week.last_mut()
        .expect("a week")
        .files
        .push("c.rs".to_owned());
    let read = files_per_change(&day, since, || Ok(week.clone())).expect("the week wasn't read");
    let (median, named) = said(read).expect("two changes of behaviour said nothing");
    assert!(
        (median - 2.0).abs() < f64::EPSILON,
        "a day of two changes of behaviour wasn't read as the week's newest ten: {median}"
    );
    assert_eq!(
        (named.len(), named.first().map(String::as_str)),
        (10, Some("a Merge a: 8 of 8 files")),
        "not the newest ten of behaviour, the day's widest first: {named:?}"
    );
    assert_eq!(
        files_per_change(&day, since, unasked),
        Err("the week was asked for".to_owned()),
        "a week that couldn't be read left the day's few to stand for it"
    );
    // Ten of the day's own are read as they are, the week unasked.
    let busy: Vec<Merged> = (0..10)
        .map(|each| landing(2_000 + each, &["a.rs"]))
        .collect();
    let whole = files_per_change(&busy, since, unasked).expect("its week was asked for");
    assert!(
        whole.is_some_and(
            |(median, named)| (median - 1.0).abs() < f64::EPSILON && named.len() == 10
        ),
        "a day of ten changes of behaviour wasn't read as itself"
    );
    // What git widened a quiet day to is older than the day: a day
    // whose own change touched no behaviour has no figure.
    let quiet = [landing(2_000, &["flake.lock"]), landing(500, &["a.rs"])];
    assert_eq!(
        files_per_change(&quiet, since, unasked),
        Ok(None),
        "an older change spoke for a day with none of behaviour"
    );
}

/// What `put` asks for: the day, widened to its fewest no further
/// back than a week, and the week whole only for a day of few
/// changes of behaviour, which is then read by it.
#[test]
fn a_day_of_few_is_given_its_week_and_a_week_unread_leaves_out_its_measure_alone() {
    let now = 10 * WEEK;
    let (since, back) = (now - DAY, now - WEEK);
    let day = vec![
        landing(now - 10, &["a.rs", "b.rs", "c.rs", "d.rs"]),
        landing(now - 20, &["flake.lock"]),
    ];
    let mut week = day.clone();
    week.extend((0..9).map(|each| landing(since - 10 - each, &["a.rs", "tests/a.rs"])));
    let asked = std::cell::RefCell::new(Vec::new());
    let read = |from: i64, to: i64, fewest: usize| {
        asked.borrow_mut().push((from, to, fewest));
        Ok(if from == since {
            day.clone()
        } else {
            week.clone()
        })
    };
    let mut health = Health::default();
    assert_eq!(put(&mut health, now, read), Ok(()), "a read failed");
    assert_eq!(
        *asked.borrow(),
        [(since, back, FEWEST_READ), (back, back, 0)],
        "not the day first and then the week whole"
    );
    let wide = health.figures.get("files-per-change");
    assert!(
        wide.is_some_and(|files| (files - 1.0).abs() < f64::EPSILON),
        "a day of one wide change wasn't read by its week's ten: {wide:?}"
    );
    let widest = health.placed.get("files-per-change").map(|each| &each[0]);
    assert_eq!(
        (
            health.named["files-per-change"].first().map(String::as_str),
            widest.map(|one| one.entry.as_str()),
            widest.map(|one| one.files.len()),
        ),
        (
            Some("a Merge a: 4 of 4 files"),
            Some("a Merge a: 4 of 4 files"),
            Some(4)
        ),
        "the widest change wasn't named first, or wasn't kept with the files that place it"
    );
    // Git widens a day of one merge to the week's newest: where that
    // one touched no behaviour, the older ones don't speak for it, and
    // the week isn't asked for.
    let mut widened = vec![landing(now - 10, &["flake.lock"])];
    widened.extend((0..9).map(|each| landing(since - 10 - each, &["a.rs"])));
    let reads = std::cell::Cell::new(0);
    let lock_alone = |_: i64, _: i64, _: usize| {
        reads.set(reads.get() + 1);
        Ok(widened.clone())
    };
    let mut health = Health::default();
    assert_eq!(put(&mut health, now, lock_alone), Ok(()), "a read failed");
    let kept: Vec<&str> = health.figures.keys().copied().collect();
    assert_eq!(
        (kept, reads.get()),
        (vec!["edit-to-merge", "shared-files"], 1),
        "older changes spoke for a day whose own touched no behaviour, a measure with a \
         figure lost it, or the week was asked for"
    );
    let unread = |from: i64, _: i64, _: usize| {
        if from == since {
            Ok(day.clone())
        } else {
            Err("git said no".to_owned())
        }
    };
    let mut health = Health::default();
    assert_eq!(
        put(&mut health, now, unread),
        Err("files-per-change left out, its week unread: git said no".to_owned()),
        "a week unread wasn't said as the one measure left out"
    );
    let kept: Vec<&str> = health.figures.keys().copied().collect();
    assert_eq!(
        kept,
        ["edit-to-merge", "shared-files"],
        "a week unread took the day's other measures with it"
    );
    let mut health = Health::default();
    assert_eq!(
        put(&mut health, now, |_, _, _| Err("git said no".to_owned())),
        Err("merges left out: git said no".to_owned()),
        "a day unread wasn't said as every measure of its merges left out"
    );
    assert!(health.figures.is_empty(), "a day unread gave a figure");
}

/// What the hour carries of a read that failed: each measure it left
/// out, with why, and none it could read or had nothing to judge.
#[test]
fn a_measure_a_read_left_out_is_said_unread_and_one_with_nothing_to_judge_is_not() {
    let now = 10 * WEEK;
    let since = now - DAY;
    let day = vec![landing(now - 10, &["a.rs", "b.rs"])];
    let unread = |from: i64, _: i64, _: usize| {
        if from == since {
            Ok(day.clone())
        } else {
            Err("git said no".to_owned())
        }
    };
    let mut health = Health::default();
    let _ = put(&mut health, now, unread);
    let left: Vec<(&str, &str)> = health
        .unread
        .iter()
        .map(|(measure, why)| (*measure, why.as_str()))
        .collect();
    assert_eq!(
        left,
        [("files-per-change", "its week unread: git said no")],
        "a week unread wasn't said of the one measure it left out, with why"
    );
    let mut health = Health::default();
    let _ = put(&mut health, now, |_, _, _| Err("git said no".to_owned()));
    let left: Vec<(&str, &str)> = health
        .unread
        .iter()
        .map(|(measure, why)| (*measure, why.as_str()))
        .collect();
    assert_eq!(
        left,
        [
            ("edit-to-merge", "git said no"),
            ("files-per-change", "git said no"),
            ("shared-files", "git said no"),
        ],
        "a day unread wasn't said of each measure of its merges"
    );
    // One change of behaviour in its week is too few to judge: read,
    // and so absent, never unread.
    let mut health = Health::default();
    let few = |_: i64, _: i64, _: usize| Ok(day.clone());
    assert_eq!(put(&mut health, now, few), Ok(()), "a read failed");
    assert!(
        health.unread.is_empty() && !health.figures.contains_key("files-per-change"),
        "a week too thin to judge was said unread, or given a figure: {health:?}"
    );
}

#[test]
fn a_day_with_no_merge_has_no_figure() {
    assert_eq!(edit_to_merge(&[]), None, "no merges gave a figure");
}

#[test]
fn a_merge_before_its_edit_took_no_time() {
    let (median, _) = edit_to_merge(&[change("a", 900, 600)]).expect("one merge said nothing");
    assert!(median.abs() < f64::EPSILON, "the median was {median}");
}
