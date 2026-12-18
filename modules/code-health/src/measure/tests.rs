use super::*;

fn lines(count: usize, each: &str) -> String {
    let lines: Vec<String> = (0..count).map(|n| format!("{each} {n}\n")).collect();
    lines.concat()
}

fn paths(files: &[File]) -> Vec<String> {
    files.iter().map(|file| file.path.clone()).collect()
}

/// A whole repository's health, read from no folder in particular.
fn measure(paths: &[String], files: &[File]) -> Health {
    super::measure(paths, files, &[])
}

#[test]
fn a_long_file_counts_only_without_its_reason() {
    let files = [
        file("long.rs", &lines(LONG + 1, "let a =")),
        file(
            "said.rs",
            &format!("// Long because a table.\n{}", lines(LONG, "let b =")),
        ),
        file("short.rs", &lines(LONG, "let c =")),
        file("long.md", &lines(LONG + 1, "words")),
    ];
    let health = measure(&paths(&files), &files);
    assert_eq!(
        health.named["long-files"],
        ["long.rs"],
        "a long file was missed, one with its reason or not code was counted"
    );
    assert!(
        (health.figures["long-files"] - 1.0).abs() < f64::EPSILON,
        "the figure didn't match the files named: {health:?}"
    );
}

#[test]
fn a_suppression_is_read_in_its_own_languages_way() {
    let files = [
        file("a.py", "x = 1  # noqa: E501\ny = '# noqa'\n"),
        file(
            "b.sh",
            "# shellcheck disable=SC2086\necho \"# shellcheck\"\n",
        ),
        file(
            "c.rs",
            "#[expect(clippy::x, reason = \"y\")]\nlet s = \"#[allow(x)]\";\n",
        ),
        file("d.ts", "// biome-ignore lint: why\nconst a = 1;\n"),
        file("e.md", "# noqa\n"),
    ];
    let health = measure(&paths(&files), &files);
    assert_eq!(
        health.named["suppressions"],
        ["a.py:1", "b.sh:1", "c.rs:1", "d.ts:1"],
        "a suppression was missed, or a string naming one was counted"
    );
}

#[test]
fn a_terraform_suppression_is_read_in_each_tools_way() {
    let files = [file(
        "main.tf",
        concat!(
            "# tflint-ignore: terraform_unused_declarations\n",
            "// tflint-ignore: all\n",
            "#trivy:ignore:GCP-0072 hosts reach each other\n",
            "# tfsec:ignore:google-compute-no-public-ip\n",
            "description = \"# tflint-ignore: x\"\n",
        ),
    )];
    let health = measure(&paths(&files), &files);
    assert_eq!(
        health.named["suppressions"],
        ["main.tf:1", "main.tf:2", "main.tf:3", "main.tf:4"],
        "a Terraform suppression was missed, or a string naming one was counted"
    );
}

#[test]
fn a_line_is_read_with_the_file_from_its_own_start() {
    // The character wider than a byte puts each later line's start in
    // bytes past its start in characters, so a cut counted in characters
    // lands in the wrong place. The attribute runs across lines, so a
    // line read alone misses it, and one read from the next line's
    // start counts it a line early.
    let files = [file(
        "x.rs",
        concat!(
            "fn a() {}\n",
            "// \u{e9}\n",
            "#[cfg_attr(\n",
            "    test,\n",
            "    allow(x)\n",
            ")]\n",
            "fn b() {}\n",
        ),
    )];
    let health = measure(&paths(&files), &files);
    assert_eq!(
        health.named["suppressions"],
        ["x.rs:3"],
        "a line was read from other than its own start, or numbered as another"
    );
}

#[test]
fn a_crowded_folder_counts_only_without_its_reason() {
    let mut all: Vec<String> = (0..=CROWDED).map(|n| format!("many/{n}.txt")).collect();
    all.extend((0..=CROWDED).map(|n| format!("said/{n}/x.txt")));
    all.push("said/README.md".to_owned());
    all.extend((0..CROWDED).map(|n| format!("few/{n}.txt")));
    let notes = [file(
        "said/README.md",
        "Many entries because each is a case.\n",
    )];
    let health = measure(&all, &notes);
    assert_eq!(
        health.named["crowded-folders"],
        ["many"],
        "a crowded folder was missed, or one with its reason or few entries was counted"
    );
}

#[test]
fn a_crowded_folders_reason_is_read_anywhere_in_its_note_as_cores_rule_reads_it() {
    let late = format!(
        "{}Many entries because each is a case.\n",
        "A line.\n".repeat(40)
    );
    let notes = [
        file("late/README.md", &late),
        file(
            "wrapped/README.md",
            "Here are cases:\n\n- Many entries\n  because each is one.\n",
        ),
        file("agents/AGENTS.md", "(Many entries because each is one.)\n"),
        file("after/README.md", "Too Many entries becausewords.\n"),
        file("before/README.md", "TooMany entries because each is one.\n"),
        file("under/README.md", "_Many entries because_ each is one.\n"),
    ];
    let mut all = Vec::new();
    for note in &notes {
        let (folder, _) = note.path.split_once('/').unwrap();
        all.extend((0..=CROWDED).map(|n| format!("{folder}/{n}.txt")));
        all.push(note.path.clone());
    }
    let health = measure(&all, &notes);
    assert_eq!(
        health.named["crowded-folders"],
        ["after", "before", "under"],
        "a reason past the opening, wrapped or in AGENTS.md was missed, or one joined to a \
         word was taken"
    );
}

#[test]
fn a_repeated_run_is_counted_once_where_it_repeats() {
    let shared = lines(SAME + 2, "let shared =");
    let files = [
        file("a.rs", &format!("fn a() {{\n{shared}}}\n")),
        file("b.rs", &format!("fn b() {{\n}}\n{shared}")),
        file("c.rs", &lines(SAME * 2, "let own =")),
    ];
    let health = measure(&paths(&files), &files);
    assert!(
        (health.figures["duplicated-lines"] - figure(SAME + 2)).abs() < f64::EPSILON,
        "the repeated lines weren't counted once each: {health:?}"
    );
    assert_eq!(
        health.named["duplicated-lines"],
        ["b.rs:3 repeats a.rs:2"],
        "a repeated run wasn't named once, where it repeats"
    );
}

#[test]
fn each_quarantined_test_is_counted_by_its_name() {
    let files = [file(
        "tools/net/quarantine.json",
        r#"[{"test": "vm-a", "reason": "flaky"}, {"test": "b"}]"#,
    )];
    let health = measure(&paths(&files), &files);
    assert_eq!(
        health.named["quarantined-tests"],
        ["vm-a", "b"],
        "a quarantined test was missed or misnamed"
    );
    assert!(
        (health.figures["quarantined-tests"] - 2.0).abs() < f64::EPSILON,
        "the figure didn't match the tests named: {health:?}"
    );
}

#[test]
fn a_test_quarantined_for_two_causes_is_counted_once() {
    let files = [
        file(
            "tools/net/quarantine/vm-a.json",
            r#"[{"test": "vm-a", "subtests": ["one"]}, {"test": "vm-a", "subtests": ["two"]}]"#,
        ),
        file(
            "tools/net/quarantine/b.json",
            r#"[{"test": "b"}, {"test": "vm-a"}, {"reason": "x"}, {"reason": "y"}]"#,
        ),
    ];
    let health = measure(&paths(&files), &files);
    assert_eq!(
        health.named["quarantined-tests"],
        ["vm-a", "b", "unnamed", "unnamed"],
        "a test in two entries, of one file or of two, was counted more than once, or \
         entries naming none were folded into one"
    );
    assert!(
        (health.figures["quarantined-tests"] - 4.0).abs() < f64::EPSILON,
        "the figure didn't match the tests named: {health:?}"
    );
}

#[test]
fn a_quarantine_kept_a_file_a_test_is_counted_across_its_files() {
    let files = [
        file("tools/net/quarantine/vm-a.json", r#"[{"test": "vm-a"}]"#),
        file("tools/net/quarantine/b.json", r#"[{"test": "b"}]"#),
        file("tools/net/quarantine/README.md", "# The list\n"),
    ];
    let health = measure(&paths(&files), &files);
    assert_eq!(
        health.named["quarantined-tests"],
        ["vm-a", "b"],
        "a test in a file of its own was missed, or the folder's note was read as one"
    );
    for path in [
        "quarantine/.json",
        "tools/quarantined/a.json",
        "quarantine.yaml",
    ] {
        assert!(
            !is_quarantine(path),
            "{path} was taken as a quarantine list"
        );
    }
}

#[test]
fn a_repository_keeping_no_quarantine_has_no_figure_for_it() {
    let files = [file("a.rs", "fn a() {}\n")];
    let health = measure(&paths(&files), &files);
    assert!(
        !health.figures.contains_key("quarantined-tests"),
        "a quarantine nobody keeps was counted as empty: {health:?}"
    );
}

#[test]
fn each_point_a_daemon_waits_on_is_counted_by_its_daemon() {
    // Each daemon in a file of its own, beside the folder's note, which
    // holds no points however it reads, and a deeper file, no entry.
    let note = "Each \"one\" = [ \"a\" ]\n";
    let agents = "{ agents = [ \"shown\" ]; }\n";
    let calls = "{\n  calls = [\n    \"held\"\n    \"named\"\n  ];\n}\n";
    let files = [
        file(&format!("{DAEMONS_WAITING}README.md"), note),
        file(&format!("{DAEMONS_WAITING}agents.nix"), agents),
        file(&format!("{DAEMONS_WAITING}calls.nix"), calls),
        file(&format!("{DAEMONS_WAITING}old/kept.nix"), agents),
    ];
    let health = measure(&paths(&files), &files);
    assert_eq!(
        health.named["daemons-waiting"],
        ["agents: shown", "calls: held", "calls: named"],
        "a point a daemon waits on was missed or misnamed"
    );
    assert!(
        (health.figures["daemons-waiting"] - 3.0).abs() < f64::EPSILON,
        "the figure didn't match the points named: {health:?}"
    );
}

#[test]
fn a_waiting_folder_holding_only_its_note_counts_no_points() {
    // Every daemon agrees, a figure of 0, not a repository holding none.
    let files = [file(&format!("{DAEMONS_WAITING}README.md"), "Daemons.\n")];
    let health = measure(&paths(&files), &files);
    assert_eq!(
        health.figures.get("daemons-waiting"),
        Some(&0.0),
        "a folder every daemon left wasn't counted as 0: {health:?}"
    );
}

#[test]
fn each_line_a_list_lets_name_what_builds_on_it_is_counted_by_its_place() {
    // An entry a line, an entry with its day, and a folder's row in each
    // of two lists, beside a note that holds none however it reads and a
    // deeper file, no entry.
    let [dated, bare, holds, waits] = NAMES_HELD;
    let by = "{\n  \"src/guarded.rs\" = {\n    by = \"2026-12-18\";\n    lines = 2;\n  };\n}\n";
    let files = [
        file(&format!("{waits}README.md"), "As \"a.ts\" = 9;\n"),
        file(&format!("{waits}a.ts.nix"), "{ \"a.ts\" = 1; }\n"),
        file(&format!("{dated}src+guarded.rs.nix"), by),
        file(
            &format!("{holds}modules+reef.nix"),
            "# Its row.\n{ \"modules/reef\" = 135; }\n",
        ),
        file(&format!("{holds}old/kept.nix"), "{ \"b.ts\" = 7; }\n"),
        file(
            &format!("{bare}modules+reef.nix"),
            "{ \"modules/reef\" = 6; }\n",
        ),
    ];
    let health = measure(&paths(&files), &files);
    assert_eq!(
        health.named["names-held"],
        [
            "modules/reef: 135 lines",
            "modules/reef: 6 lines",
            "src/guarded.rs: 2 lines",
            "a.ts: 1 lines"
        ],
        "a place a list holds was missed, misnamed or out of order"
    );
    assert!(
        (health.figures["names-held"] - 144.0).abs() < f64::EPSILON,
        "the figure didn't match the lines named: {health:?}"
    );
}

#[test]
fn lists_holding_only_their_notes_count_no_lines() {
    // Every name gone, a figure of 0, not a repository keeping no list.
    let files = [file(&format!("{}README.md", NAMES_HELD[0]), "Names.\n")];
    let health = measure(&paths(&files), &files);
    assert_eq!(
        health.figures.get("names-held"),
        Some(&0.0),
        "lists every name left weren't counted as 0: {health:?}"
    );
}

#[test]
fn a_repository_keeping_no_list_of_names_has_no_figure_for_them() {
    let files = [file("a.rs", "fn a() {}\n")];
    let health = measure(&paths(&files), &files);
    assert!(
        !health.figures.contains_key("names-held"),
        "lists nobody keeps were counted as empty: {health:?}"
    );
}

#[test]
fn a_repository_holding_no_daemons_to_the_convention_has_no_figure_for_it() {
    let files = [file("a.rs", "fn a() {}\n")];
    let health = measure(&paths(&files), &files);
    assert!(
        !health.figures.contains_key("daemons-waiting"),
        "a daemons list nobody keeps was counted as empty: {health:?}"
    );
}

#[test]
fn a_vm_tests_lines_are_counted_less_blanks_and_comments() {
    let files = [
        file(
            "tests/a-vm-test.py",
            "# Proves a.\nstart_all()\n\nmachine.succeed('a')\n",
        ),
        file("tests/b-vm-test.py", &"machine.succeed('b')\n".repeat(3)),
        file("tests/c_session.py", "x = 1\n"),
    ];
    let health = measure(&paths(&files), &files);
    assert_eq!(
        health.named["vm-test-lines"],
        ["tests/b-vm-test.py: 3 lines", "tests/a-vm-test.py: 2 lines"],
        "a VM test was missed, misread or out of order"
    );
    assert!(
        (health.figures["vm-test-lines"] - 5.0).abs() < f64::EPSILON,
        "the figure didn't add the lines named: {health:?}"
    );
    let none = [file("a.rs", "fn a() {}\n")];
    assert!(
        !measure(&paths(&none), &none)
            .figures
            .contains_key("vm-test-lines"),
        "a repository with no VM tests was counted as keeping them cheap"
    );
}

#[test]
fn the_standards_measures_are_each_read() {
    let files = [
        file("README.md", "# A repository\n"),
        file(
            "biome.json",
            "{ \"linter\": { \"rules\": { \"preset\": \"all\", \"noVoid\": \"off\" } } }\n",
        ),
        file("src/main.rs", "//! The program.\n"),
        file("src/orphan.rs", "\n"),
        file("docs/a.md", "# A\n"),
        file("docs/b.md", "# B\n"),
        file("src/lib.rs", "//! Beside src/words/gone.json.\n"),
        file("src/words/README.md", "# Words\n"),
    ];
    let health = measure(&paths(&files), &files);
    for (measure, named) in [
        ("lints-off", "biome.json: noVoid"),
        ("unreached-files", "src/orphan.rs"),
        ("folders-without-notes", "docs"),
        ("stale-paths", "src/lib.rs:1: src/words/gone.json"),
    ] {
        assert_eq!(health.named[measure], [named], "{measure} misread");
        assert!(
            (health.figures[measure] - 1.0).abs() < f64::EPSILON,
            "{measure}'s figure didn't match what it named: {health:?}"
        );
    }
}

#[test]
fn braces_alone_repeat_nothing() {
    let braces = "}\n".repeat(SAME * 3);
    let files = [file("a.rs", &braces), file("b.rs", &braces)];
    let health = measure(&paths(&files), &files);
    assert!(
        health.figures["duplicated-lines"].abs() < f64::EPSILON,
        "lines of punctuation alone were taken for a duplicate: {health:?}"
    );
}
