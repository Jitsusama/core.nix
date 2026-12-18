//! The tests that a run costing what moved passes nothing a run that read
//! and scanned everything would hold: a scan of part of the memory dump
//! keeps a fact as passed only where it proved it read it, and a run that
//! took hyphae as read commits what a run reading them all does. Beside
//! the other tests of such a run (`moved_tests`), which with these passed
//! 800 lines.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;

use super::*;
use crate::chain::Plugins;
use crate::memory::memory_statements;
use crate::records::a_run_begins_later_by;
use crate::testing::{
    OTHER, PLAN, QUEST, RSCH, Scene, TOKEN, back_up_with, files, hashed, hidden_at_both_looks,
    on_the_path, scans, script_written_by_a_shell, taken_for_an_image, write,
};

const HELD_DUMP: (&str, Problem) = ("memory/facts.sql", Problem::Secret);

/// What a run held back, as the dump held for a secret is said.
fn held(outcome: &Outcome) -> Vec<(&str, Problem)> {
    outcome
        .held
        .iter()
        .map(|(path, problem)| (path.as_str(), *problem))
        .collect()
}

/// Whether the last commit's memory dump holds these words.
fn committed(scene: &Scene, words: &str) -> bool {
    scene
        .git(&["show", "main:memory/facts.sql"])
        .contains(words)
}

/// How far into its statement a fact's text begins.
fn lead_of_a_fact(scene: &Scene) -> usize {
    scene.home.facts(&["MARK"], "s");
    let statements = memory_statements(&scene.home.sources.memory).unwrap();
    let lead = statements
        .iter()
        .find_map(|statement| statement.find("MARK"))
        .expect("the fact's statement");
    scene.home.forget("MARK");
    lead
}

/// The text of a fact that hides from gitleaks any file its statement
/// opens, at both looks a scan takes.
fn a_fact_that_hides_a_file(scene: &Scene) -> String {
    hidden_at_both_looks(lead_of_a_fact(scene))
}

#[test]
fn test_a_fact_gitleaks_takes_for_an_image_is_read_at_the_second_look() {
    let scene = Scene::new();
    scene.home.quest(QUEST, files!["README.md" => "# One\n"]);
    scene.home.facts(&["a fact of the first hour"], "s");
    scene.back_up().unwrap();
    // The hour's first new fact opens what the scan is given, so the
    // first look reads nothing of it. The second finds the token a line
    // further down than it is, behind the line it opens the text with.
    let image = taken_for_an_image(lead_of_a_fact(&scene));
    let token = format!("the token is {TOKEN}");
    scene
        .home
        .facts(&[&image, "a fact before it", &token, "a fact after"], "s");

    let flagged = scene.back_up().unwrap();

    assert_eq!(held(&flagged), [HELD_DUMP]);
    assert!(
        !describe(&flagged).contains("then the memory dump whole"),
        "{}",
        describe(&flagged)
    );

    // Laid to the fact before or after it, the finding would hold the
    // dump with the token's own fact gone.
    scene.home.forget("the token is");
    let clean = scene.back_up().unwrap();

    assert_eq!(held(&clean), []);
    assert!(committed(&scene, "DICM"), "a clean dump was held");
    assert!(
        !describe(&clean).contains("then the memory dump whole"),
        "{}",
        describe(&clean)
    );
}

#[test]
fn test_a_fact_that_hides_a_scan_from_gitleaks_passes_nothing() {
    let scene = Scene::new();
    scene.home.quest(QUEST, files!["README.md" => "# One\n"]);
    scene.home.facts(&["a fact of the first hour"], "s");
    scene.back_up().unwrap();
    // The hour's first new fact opens what the scan is given.
    let hiding = a_fact_that_hides_a_file(&scene);
    scene
        .home
        .facts(&[&hiding, &format!("the token is {TOKEN}")], "s");

    let hidden = scene.back_up().unwrap();

    assert_eq!(held(&hidden), [HELD_DUMP]);
    assert!(
        describe(&hidden).contains("then the memory dump whole"),
        "{}",
        describe(&hidden)
    );
    assert!(!committed(&scene, "DICM"), "a dump that should be held");

    // The fact that hides the scan is still unscanned an hour on, and
    // still hides it: the dump is scanned whole again, and found clean.
    scene.home.forget("the token is");
    let clean = scene.back_up().unwrap();

    assert_eq!(held(&clean), []);
    assert!(committed(&scene, "DICM"), "a clean dump was held");
    assert!(
        describe(&clean).contains("then the memory dump whole"),
        "{}",
        describe(&clean)
    );
}

#[test]
fn test_a_second_look_gitleaks_passed_over_proves_nothing() {
    let scene = Scene::new();
    scene.home.quest(QUEST, files!["README.md" => "# One\n"]);
    scene.home.facts(&["a fact of the first hour"], "s");
    scene.back_up().unwrap();
    // The token's fact opens what the scan is given, which gitleaks
    // reads; with it flagged and left out, the second look opens with the
    // fact that hides a file.
    let hiding = a_fact_that_hides_a_file(&scene);
    scene
        .home
        .facts(&[&format!("the token is {TOKEN}"), &hiding], "s");

    let outcome = scene.back_up().unwrap();

    assert_eq!(held(&outcome), [HELD_DUMP]);
    assert!(
        describe(&outcome).contains("then the memory dump whole"),
        "{}",
        describe(&outcome)
    );
}

#[test]
fn test_a_finding_is_laid_to_its_fact_deep_in_a_large_dump() {
    let scene = Scene::new();
    scene.home.quest(QUEST, files!["README.md" => "# One\n"]);
    // About 400 KB of facts of one to three lines ahead of the token, past
    // the 100 KB or so gitleaks reads a file by.
    let filler: Vec<String> = (0..3000)
        .map(|number| {
            let lines = vec!["lorem ipsum dolor sit amet, consectetur adipiscing"; number % 3 + 1];
            format!("filler {number}: {}", lines.join("\n"))
        })
        .collect();
    let mut facts: Vec<&str> = filler.iter().map(String::as_str).collect();
    let token = format!("the token is {TOKEN}");
    facts.extend([
        "the fact before it\nover two lines",
        &token,
        "the fact after",
    ]);
    scene.home.facts(&facts, "s");
    let (tools, kept) = scene.scans_kept();
    assert_eq!(held(&scene.back_up_by(&tools).unwrap()), [HELD_DUMP]);

    scene.home.forget("the fact before it");
    assert_eq!(held(&scene.back_up_by(&tools).unwrap()), [HELD_DUMP]);
    scene.home.forget("the fact after");
    assert_eq!(held(&scene.back_up_by(&tools).unwrap()), [HELD_DUMP]);
    scene.home.forget("the token is");
    let outcome = scene.back_up_by(&tools).unwrap();

    assert_eq!(held(&outcome), []);
    assert!(committed(&scene, "filler 2999"), "the dump committed");
    // The first run's scan and its second look at what it left unflagged:
    // a scan that proved nothing would have had the dump scanned whole,
    // by that run and by each after it.
    assert_eq!(scans(&kept).len(), 2, "{}", describe(&outcome));
}

/// The scene's tools with a gitleaks that says of anything it finds on
/// the second line of a file that it is on the first.
fn gitleaks_a_line_out(scene: &Scene) -> Tools {
    let stand_in = scene.root().join("gitleaks-a-line-out");
    fs::create_dir_all(&stand_in).unwrap();
    script_written_by_a_shell(
        &stand_in.join("gitleaks"),
        &format!(
            "'{gitleaks}' \"$@\" || exit $?\nbefore=\nfor word; do\n  \
             if [ \"$before\" = --report-path ]; then\n    \
             sed -i.bak -e 's/\"StartLine\": 2,/\"StartLine\": 1,/' \
             -e 's/\"EndLine\": 2,/\"EndLine\": 1,/' \"$word\"\n  fi\n  \
             before=$word\ndone",
            gitleaks = on_the_path("gitleaks").display(),
        ),
    );
    let path = std::env::var_os("PATH").expect("a PATH to find the tools on");
    let mut places = vec![stand_in];
    places.extend(std::env::split_paths(&path));
    scene.tools.with(
        "PATH",
        std::env::join_paths(places).unwrap().to_str().unwrap(),
    )
}

#[test]
fn test_a_finding_gitleaks_lays_to_the_wrong_fact_passes_nothing() {
    let scene = Scene::new();
    scene.home.quest(QUEST, files!["README.md" => "# One\n"]);
    let tools = gitleaks_a_line_out(&scene);
    scene.home.facts(&["a fact of the first hour"], "s");
    scene.back_up_by(&tools).unwrap();
    // The hour's new facts are what the scan is given, the token on its
    // second line, which this gitleaks says is the first: the fact before.
    scene.home.facts(
        &[
            "the fact before it",
            &format!("the token is {TOKEN}"),
            "the fact after",
        ],
        "s",
    );

    let misled = scene.back_up_by(&tools).unwrap();

    assert_eq!(held(&misled), [HELD_DUMP]);
    assert!(
        describe(&misled).contains("then the memory dump whole"),
        "{}",
        describe(&misled)
    );

    // With the fact the finding was laid to gone, only the token's own
    // fact holds the dump: passed, it would be committed here.
    scene.home.forget("the fact before it");
    let after = scene.back_up_by(&tools).unwrap();

    assert_eq!(held(&after), [HELD_DUMP]);
    assert!(!committed(&scene, TOKEN), "the token was committed");
}

#[test]
fn test_a_run_that_took_hyphae_as_read_commits_what_a_run_reading_them_all_does() {
    a_run_begins_later_by(std::time::Duration::from_secs(3));
    let scene = Scene::new();
    let still = scene.home.quest(
        QUEST,
        files![
            "README.md" => "# Still\n\n`attachments/a.md`, `attachments/b.md`\n",
            &format!("research/{RSCH}.md") => "`attachments/c.jsonl`\n",
            &format!("plans/{PLAN}.md") => "plan\n",
            "attachments/a.md" => "kept\n",
            "attachments/b.md" => format!("token = \"{TOKEN}\"\n"),
            "attachments/c.jsonl" => "{}\n",
            "harness.log" => "{}\n",
        ],
    );
    let moving = scene.home.quest(OTHER, files!["README.md" => "# Moving\n"]);
    scene.home.facts(&["a fact of the first hour"], "s");
    scene.back_up().unwrap();
    write(&moving.join("README.md"), "# Moved\n");
    write(&moving.join("attachments/new.md"), "uncited\n");
    scene.home.facts(&["a fact of the second hour"], "s");
    let (tools, runs) = scene.counted();

    let moved = scene.back_up_by(&tools).unwrap();

    let read_again = hashed(&runs).iter().any(|path| path.starts_with(&still));
    assert!(!read_again, "{:?}", hashed(&runs));
    // The same home into a repository with no history and nothing kept.
    let anew = scene.root().join("read-whole.git");
    let whole = back_up_with(
        &scene.tools,
        &scene.home.sources,
        &anew,
        None,
        &Plugins::none(),
    )
    .unwrap();
    assert_eq!(moved.held, whole.held);
    assert_eq!(
        scene.git(&["rev-parse", "main^{tree}"]),
        scene.git_in(&anew, &["rev-parse", "main^{tree}"])
    );
    assert!(
        describe(&moved).contains("; read 1 of 2 hyphae, scanned 1 record and "),
        "{}",
        describe(&moved)
    );
    assert!(
        describe(&whole).contains("; read 2 of 2 hyphae, scanned "),
        "{}",
        describe(&whole)
    );
}

#[test]
fn test_a_record_held_at_its_last_clean_version_stays_held_while_its_hypha_is_still() {
    a_run_begins_later_by(std::time::Duration::from_secs(3));
    let scene = Scene::new();
    let quest = scene.home.quest(
        QUEST,
        files!["README.md" => "`attachments/a.md`\n", "attachments/a.md" => "clean\n"],
    );
    scene.back_up().unwrap();
    write(
        &quest.join("attachments/a.md"),
        format!("token = \"{TOKEN}\"\n"),
    );
    let (tools, kept) = scene.scans_kept();
    let held_record = [(format!("quests/{QUEST}/attachments/a.md"), Problem::Secret)];
    let shown = || scene.git(&["show", &format!("main:quests/{QUEST}/attachments/a.md")]);
    assert_eq!(scene.back_up_by(&tools).unwrap().held, held_record);

    for run in ["the run after", "the one after that"] {
        let outcome = scene.back_up_by(&tools).unwrap();

        assert_eq!(outcome.held, held_record, "{run}");
        assert_eq!(outcome.commit, None, "{run}");
        assert_eq!(shown(), "clean\n", "{run}");
    }
    assert_eq!(scans(&kept).len(), 1, "what was flagged was scanned again");
}

#[test]
fn test_a_hypha_this_account_may_not_search_is_passed_over_as_it_was() {
    let scene = Scene::new();
    scene.home.quest(QUEST, files!["README.md" => "# One\n"]);
    let shut = scene.home.quest(OTHER, files!["README.md" => "# Shut\n"]);
    let allow = |mode: u32| fs::set_permissions(&shut, fs::Permissions::from_mode(mode)).unwrap();
    allow(0o000);
    // An account that may search any folder, as root may, can't be shut
    // out of one, so there is nothing here for it to show.
    let shut_out = fs::read_dir(&shut).is_err();

    let outcome = scene.back_up();

    allow(0o755);
    let outcome = outcome.expect("a run past a folder it may not search");
    if shut_out {
        assert_eq!(
            scene.backed_up("main", false),
            [format!("quests/{QUEST}/README.md")]
        );
    }
    let work: BTreeMap<&str, usize> = outcome
        .work
        .iter()
        .flat_map(|work| [("hyphae", work.hyphae), ("read", work.hyphae_read)])
        .collect();
    assert_eq!(work, BTreeMap::from([("hyphae", 2), ("read", 2)]));
}
