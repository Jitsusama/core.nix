//! The tests of a run costing what moved: a hypha that hasn't moved isn't
//! read, a record a scan flagged isn't scanned again, the memory dump has
//! only its new facts scanned, and none of it changes what is backed up.
//! In a file of their own since with the run's other tests they passed 800
//! lines.

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::time::Duration;

use rusqlite::Connection;

use super::*;
use crate::chain::Plugins;
use crate::memory::dump_memory;
use crate::places::tests::{mac, readme};
use crate::records::a_run_begins_later_by;
use crate::testing::{
    Home, OTHER, PLAN, QUEST, Scene, TOKEN, back_up_with, files, gits, hashed, scans, write,
};

/// Have this test's runs begin late enough that what it wrote a moment ago
/// has settled, as on a machine it wrote it an hour before.
fn an_hour_on() {
    a_run_begins_later_by(Duration::from_secs(3));
}

/// Whether git was handed a file under a folder to hash.
fn read_under(runs: &crate::testing::Runs, folder: &Path) -> bool {
    hashed(runs).iter().any(|path| path.starts_with(folder))
}

/// Take from memory the facts whose text holds these words.
fn forget(scene: &Scene, words: &str) {
    Connection::open(&scene.home.sources.memory)
        .unwrap()
        .execute(
            "delete from facts where instr(text, ?) > 0",
            [words.to_owned()],
        )
        .unwrap();
}

#[test]
fn test_hands_git_every_record_it_reads_in_one_call() {
    let scene = Scene::new();
    let home = Home::new(&scene.root().join("mac"), mac()).create();
    for quest in [QUEST, OTHER, "QEST-20260924-EEEEEE"] {
        home.quest(
            quest,
            files!["README.md" => readme(quest, "/Users/someone", "/t")],
        );
    }
    let (tools, runs) = scene.counted();

    back_up_with(&tools, &home.sources, &scene.repo, None, &Plugins::none()).unwrap();

    let fed_a_document = runs.lock().unwrap().iter().any(|run| {
        run.iter().any(|word| word == "hash-object")
            && run
                .last()
                .is_some_and(|fed| fed.to_string_lossy().contains("# A Quest"))
    });
    assert!(!fed_a_document, "a git was run for one document alone");
    assert_eq!(gits(&runs, "--stdin-paths"), 1, "a git for the records");
    assert_eq!(hashed(&runs).len(), 4, "the rules and three READMEs");
    let stored = scene.git(&["show", &format!("main:quests/{QUEST}/README.md")]);
    assert!(stored.contains("value: $HOME/src/core.nix"), "{stored}");
}

#[test]
fn test_reads_no_file_of_a_hypha_that_has_not_moved() {
    an_hour_on();
    let scene = Scene::new();
    let still = scene.home.quest(
        QUEST,
        files![
            "README.md" => "# Still\n\n`attachments/a.md` and `attachments/trace.jsonl`\n",
            "attachments/a.md" => "kept\n",
            "attachments/trace.jsonl" => "{}\n",
        ],
    );
    let moving = scene.home.quest(OTHER, files!["README.md" => "# Moving\n"]);
    let first = scene.back_up().unwrap();
    write(&moving.join("README.md"), "# Moved\n");
    let (tools, runs) = scene.counted();

    let second = scene.back_up_by(&tools).unwrap();

    assert!(!read_under(&runs, &still), "{:?}", hashed(&runs));
    assert!(read_under(&runs, &moving), "{:?}", hashed(&runs));
    assert_eq!(
        scene.backed_up("main", false),
        [
            format!("quests/{QUEST}/README.md"),
            format!("quests/{QUEST}/attachments/a.md"),
            format!("quests/{OTHER}/README.md"),
        ]
    );
    assert_eq!(
        scene.git(&["show", &format!("main:quests/{OTHER}/README.md")]),
        "# Moved\n"
    );
    // What the run says it held back is every record held, the unmoved
    // hypha's too.
    let held = [(
        format!("quests/{QUEST}/attachments/trace.jsonl"),
        Problem::RawData,
    )];
    assert_eq!(first.held, held);
    assert_eq!(second.held, held);
}

#[test]
fn test_a_run_in_which_nothing_moved_commits_nothing_and_packs_nothing() {
    an_hour_on();
    let scene = Scene::new();
    scene.home.quest(QUEST, files!["README.md" => "# One\n"]);
    let (tools, first_runs) = scene.counted();
    let first = scene.back_up_by(&tools).unwrap();
    let (tools, runs) = scene.counted();
    // What a run keeps for the next, by the file each is and when it was
    // written.
    let kept = || {
        ["records-as-read", "scanned"].map(|name| {
            fs::metadata(scene.repo.join(name))
                .ok()
                .map(|is| (is.ino(), is.modified().unwrap()))
        })
    };
    let kept_by_the_first = kept();

    let second = scene.back_up_by(&tools).unwrap();

    assert!(first.commit.is_some(), "{}", describe(&first));
    assert_eq!(gits(&first_runs, "repack"), 1, "a run that committed packs");
    assert_eq!(second.commit, None, "{}", describe(&second));
    assert_eq!(gits(&runs, "repack"), 0, "a run that wrote nothing packed");
    assert_eq!(gits(&runs, "write-tree"), 0, "git wrote a tree it has");
    let stored_bytes = runs
        .lock()
        .unwrap()
        .iter()
        .filter(|run| run.iter().any(|word| word == "-w"))
        .filter(|run| run.iter().any(|word| word == "--stdin"))
        .count();
    assert_eq!(stored_bytes, 0, "git stored a dump the last commit holds");
    assert_eq!(gits(&runs, "gc"), 1, "git is still asked whether to fold");
    assert!(kept_by_the_first[0].is_some(), "the first run kept nothing");
    assert_eq!(kept(), kept_by_the_first, "a file kept was written again");
}

/// Rewrite a file and put the time it was written back, as a copy that
/// keeps times does: only its inode says it changed.
fn rewrite_keeping_its_time(path: &Path, content: &str) {
    let written = fs::metadata(path).unwrap().modified().unwrap();
    fs::write(path, content).unwrap();
    fs::File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(written)
        .unwrap();
}

#[test]
fn test_reads_a_hypha_again_however_a_file_of_it_moves() {
    an_hour_on();
    let scene = Scene::new();
    let quest = scene.home.quest(
        QUEST,
        files![
            "README.md" => "# One\n\n`attachments/a.md` and `attachments/deep/`\n",
            &format!("plans/{PLAN}.md") => "plan\n",
            "attachments/a.md" => "one\n",
            "attachments/journey/2026-12-04-from-laptop.md" => "- an entry\n",
            "harness.log" => "{}\n",
        ],
    );
    scene.back_up().unwrap();
    let shown = |path: &str| scene.git(&["show", &format!("main:quests/{QUEST}/{path}")]);

    // The same size, a moment later.
    write(&quest.join("attachments/a.md"), "two\n");
    scene.back_up().unwrap();
    assert_eq!(shown("attachments/a.md"), "two\n");

    // The same size and the same time written.
    rewrite_keeping_its_time(&quest.join(format!("plans/{PLAN}.md")), "PLAN\n");
    scene.back_up().unwrap();
    assert_eq!(shown(&format!("plans/{PLAN}.md")), "PLAN\n");

    // Longer, as a day of the Journey grows.
    write(
        &quest.join("attachments/journey/2026-12-04-from-laptop.md"),
        "- an entry\n- another\n",
    );
    scene.back_up().unwrap();
    assert_eq!(
        shown("attachments/journey/2026-12-04-from-laptop.md"),
        "- an entry\n- another\n"
    );

    // Each file beside the documents, alone: the harness's log, the
    // Journey kept whole and the README.
    write(&quest.join("harness.log"), "{}\n{}\n");
    scene.back_up().unwrap();
    assert_eq!(shown("harness.log"), "{}\n{}\n");
    write(&quest.join("JOURNEY.md"), "- an entry\n");
    scene.back_up().unwrap();
    assert_eq!(shown("JOURNEY.md"), "- an entry\n");
    write(
        &quest.join("README.md"),
        "# Two\n\n`attachments/a.md` and `attachments/deep/`\n",
    );
    scene.back_up().unwrap();
    assert_eq!(shown("README.md").lines().next(), Some("# Two"));

    // A file come, in a folder the documents cite, and one gone.
    write(&quest.join("attachments/deep/b.md"), "new\n");
    fs::remove_file(quest.join("attachments/a.md")).unwrap();
    scene.back_up().unwrap();
    assert_eq!(shown("attachments/deep/b.md"), "new\n");
    assert!(
        !scene
            .backed_up("main", false)
            .contains(&format!("quests/{QUEST}/attachments/a.md")),
        "{:?}",
        scene.backed_up("main", false)
    );

    // A file moved to another name.
    fs::rename(
        quest.join("attachments/deep/b.md"),
        quest.join("attachments/deep/c.md"),
    )
    .unwrap();
    scene.back_up().unwrap();
    assert_eq!(shown("attachments/deep/c.md"), "new\n");
}

#[test]
fn test_a_file_written_as_a_run_began_is_read_again_by_the_next() {
    let scene = Scene::new();
    let quest = scene.home.quest(QUEST, files!["README.md" => "# One\n"]);
    // Written inside the tick a second write could share with the first,
    // by the time the file itself keeps: a time still to come when either
    // run begins, however long the machine takes to get from here to it.
    fs::File::options()
        .write(true)
        .open(quest.join("README.md"))
        .unwrap()
        .set_modified(std::time::SystemTime::now() + Duration::from_secs(3600))
        .unwrap();
    scene.back_up().unwrap();
    let (tools, runs) = scene.counted();

    scene.back_up_by(&tools).unwrap();

    assert!(read_under(&runs, &quest), "{:?}", hashed(&runs));
}

#[test]
fn test_reads_a_hypha_again_when_the_repository_has_lost_what_it_took() {
    an_hour_on();
    let scene = Scene::new();
    let quest = scene.home.quest(QUEST, files!["README.md" => "# One\n"]);
    scene.back_up().unwrap();
    // The history gone and what was read kept, as a repository made anew
    // under a file an older one left.
    let kept = fs::read(scene.repo.join("records-as-read")).unwrap();
    fs::remove_dir_all(&scene.repo).unwrap();
    let (tools, runs) = scene.counted();
    let repository = Repository::new(&scene.repo, &tools);
    repository.ensure().unwrap();
    fs::write(scene.repo.join("records-as-read"), kept).unwrap();

    let outcome = scene.back_up_by(&tools).unwrap();

    assert!(read_under(&runs, &quest), "{:?}", hashed(&runs));
    assert!(outcome.commit.is_some(), "{}", describe(&outcome));
    assert_eq!(
        scene.git(&["show", &format!("main:quests/{QUEST}/README.md")]),
        "# One\n"
    );
}

#[test]
fn test_reads_everything_again_for_other_places() {
    an_hour_on();
    let scene = Scene::new();
    let home = Home::new(&scene.root().join("mac"), mac()).create();
    home.quest(
        QUEST,
        files!["README.md" => readme(QUEST, "/Users/someone", "/t")],
    );
    let back_up = |sources: &Sources, tools: &Tools| {
        back_up_with(tools, sources, &scene.repo, None, &Plugins::none()).unwrap()
    };
    back_up(&home.sources, &scene.tools);
    let mut moved = home.sources.clone();
    moved.places = crate::places::Places::new(&[("HOME", "/Users")]);
    let (tools, runs) = scene.counted();

    back_up(&moved, &tools);

    // A README whose paths are written anew is handed to git from a
    // scratch file, so it is counted rather than looked for by its path.
    assert_eq!(hashed(&runs).len(), 2, "the rules and the README");
    let stored = scene.git(&["show", &format!("main:quests/{QUEST}/README.md")]);
    assert!(
        stored.contains("value: $HOME/someone/src/core.nix"),
        "{stored}"
    );
}

#[test]
fn test_still_refuses_when_most_records_are_gone_though_the_rest_have_not_moved() {
    an_hour_on();
    let scene = Scene::new();
    let quests: Vec<String> = (0..MASS_LOSS_FLOOR)
        .map(|number| format!("QEST-20260924-{number:06}"))
        .collect();
    for quest in &quests {
        scene.home.quest(quest, files!["README.md" => "# One\n"]);
    }
    scene.back_up().unwrap();
    for quest in &quests[..MASS_LOSS_FLOOR - 2] {
        fs::remove_dir_all(scene.home.sources.quests.join(quest)).unwrap();
    }

    let outcome = scene.back_up().unwrap();

    let refused = outcome.refused.unwrap_or_default();
    assert!(refused.starts_with("only "), "{refused}");
    assert!(refused.ends_with("records are still there"), "{refused}");
}

#[test]
fn test_scans_a_record_held_for_a_secret_once_while_it_stays_the_same() {
    an_hour_on();
    let scene = Scene::new();
    scene.home.quest(
        QUEST,
        files![
            "README.md" => "`attachments/a.md`\n",
            "attachments/a.md" => format!("token = \"{TOKEN}\"\n"),
        ],
    );
    let (tools, kept) = scene.scans_kept();
    let held = [
        ("memory/facts.sql".to_owned(), Problem::Secret),
        (format!("quests/{QUEST}/attachments/a.md"), Problem::Secret),
    ];
    scene.home.facts(&[&format!("the token is {TOKEN}")], "s");
    let first = scene.back_up_by(&tools).unwrap();
    assert_eq!(first.held, held);
    // One scan of everything, and one more of the dump's statements less
    // the flagged fact.
    assert_eq!(scans(&kept).len(), 2);

    let second = scene.back_up_by(&tools).unwrap();

    assert_eq!(second.held, held);
    assert_eq!(scans(&kept).len(), 2, "what was flagged was scanned again");
    assert_eq!(
        scene.backed_up("main", true),
        [
            "governance/rules.json",
            &format!("quests/{QUEST}/README.md")
        ]
    );
}

#[test]
fn test_commits_a_held_record_once_cleared_though_the_repository_dropped_its_blob() {
    an_hour_on();
    let scene = Scene::new();
    let flagged = format!("token = \"{TOKEN}\"\n");
    scene.home.quest(
        QUEST,
        files!["README.md" => "`attachments/a.md`\n", "attachments/a.md" => flagged],
    );
    let held = scene.back_up().unwrap();
    assert_eq!(
        held.held,
        [(format!("quests/{QUEST}/attachments/a.md"), Problem::Secret)]
    );
    let blob = scene
        .tools
        .tool("git")
        .args(["hash-object", "--stdin"])
        .input(flagged.clone())
        .text()
        .unwrap();
    // Nothing reaches a held record's blob, so a fold drops it.
    scene.git(&["prune", "--expire=now"]);
    let mut sources = scene.home.sources.clone();
    sources.cleared = Some(write(
        &scene.home.root.join("cleared"),
        format!("{} quests/{QUEST}/attachments/a.md\n", blob.trim()),
    ));

    let outcome =
        back_up_with(&scene.tools, &sources, &scene.repo, None, &Plugins::none()).unwrap();

    assert!(outcome.held.is_empty(), "{:?}", outcome.held);
    assert_eq!(
        scene.git(&["show", &format!("main:quests/{QUEST}/attachments/a.md")]),
        flagged
    );
}

#[test]
fn test_scans_only_the_facts_no_scan_has_read() {
    let scene = Scene::new();
    scene.home.quest(QUEST, files!["README.md" => "# One\n"]);
    scene.home.facts(
        &["a fact of the first hour", &format!("the token is {TOKEN}")],
        "s",
    );
    let (tools, kept) = scene.scans_kept();
    scene.back_up_by(&tools).unwrap();
    scene.home.facts(&["a fact of the second hour"], "s");

    let outcome = scene.back_up_by(&tools).unwrap();

    // The first hour's scan, its second look at what it left unflagged,
    // and the second hour's.
    let scans = scans(&kept);
    assert_eq!(scans.len(), 3);
    let first = &scans[0]["memory/facts.sql"];
    assert!(first.contains("a fact of the first hour"), "{first}");
    let again = &scans[1]["memory/facts.sql"];
    assert!(again.contains("a fact of the first hour"), "{again}");
    assert!(!again.contains(TOKEN), "{again}");
    let second = &scans[2]["memory/facts.sql"];
    assert!(second.contains("a fact of the second hour"), "{second}");
    assert!(!second.contains("a fact of the first hour"), "{second}");
    assert!(!second.contains(TOKEN), "{second}");
    assert_eq!(
        outcome.held,
        [("memory/facts.sql".to_owned(), Problem::Secret)]
    );
}

#[test]
fn test_holds_the_dump_while_its_flagged_fact_stays_and_commits_it_once_that_is_gone() {
    let scene = Scene::new();
    scene.home.quest(QUEST, files!["README.md" => "# One\n"]);
    // A fact over two lines before the flagged one, and one after it, so
    // a finding laid to the wrong statement holds the dump for good.
    scene.home.facts(
        &[
            "a fact over\ntwo lines",
            &format!("the token is {TOKEN}"),
            "a fact after it",
        ],
        "s",
    );
    let (tools, kept) = scene.scans_kept();
    let held = [("memory/facts.sql".to_owned(), Problem::Secret)];
    assert_eq!(scene.back_up_by(&tools).unwrap().held, held);

    forget(&scene, "a fact over");
    assert_eq!(scene.back_up_by(&tools).unwrap().held, held);
    forget(&scene, "a fact after it");
    assert_eq!(scene.back_up_by(&tools).unwrap().held, held);
    forget(&scene, "the token is");
    scene.home.facts(&["a fact come since"], "s");
    let outcome = scene.back_up_by(&tools).unwrap();

    assert!(outcome.held.is_empty(), "{:?}", outcome.held);
    let dump = scene.git(&["show", "main:memory/facts.sql"]);
    assert!(dump.contains("a fact come since"), "{dump}");
    assert!(!dump.contains(TOKEN), "{dump}");
    // The first run's scan and its second look, and the new fact's.
    assert_eq!(
        scans(&kept).len(),
        3,
        "a dump that only lost facts was scanned"
    );
}

#[test]
fn test_a_dump_held_back_is_never_stored() {
    let scene = Scene::new();
    scene.home.quest(QUEST, files!["README.md" => "# One\n"]);
    scene.home.facts(&[&format!("the token is {TOKEN}")], "s");

    scene.back_up().unwrap();

    let blob = scene
        .tools
        .tool("git")
        .args(["hash-object", "--stdin"])
        .input(dump_memory(&scene.home.sources.memory).unwrap())
        .text()
        .unwrap();
    let repository = Repository::new(&scene.repo, &scene.tools);
    assert!(
        repository.git(["cat-file", "-e", blob.trim()]).is_err(),
        "the repository holds a dump it never committed"
    );
}

#[test]
fn test_commits_a_dump_cleared_by_hand_and_holds_the_next() {
    let scene = Scene::new();
    scene.home.quest(QUEST, files!["README.md" => "# One\n"]);
    scene.home.facts(&[&format!("the token is {TOKEN}")], "s");
    let blob = scene
        .tools
        .tool("git")
        .args(["hash-object", "--stdin"])
        .input(dump_memory(&scene.home.sources.memory).unwrap())
        .text()
        .unwrap();
    let mut sources = scene.home.sources.clone();
    sources.cleared = Some(write(
        &scene.home.root.join("cleared"),
        format!("{} memory/facts.sql\n", blob.trim()),
    ));
    let back_up =
        || back_up_with(&scene.tools, &sources, &scene.repo, None, &Plugins::none()).unwrap();

    let cleared = back_up();

    assert!(cleared.held.is_empty(), "{:?}", cleared.held);
    let dump = scene.git(&["show", "main:memory/facts.sql"]);
    assert!(dump.contains(TOKEN), "{dump}");

    scene.home.facts(&["a fact come since"], "s");
    let next = back_up();

    assert_eq!(
        next.held,
        [("memory/facts.sql".to_owned(), Problem::Secret)]
    );
    let dump = scene.git(&["show", "main:memory/facts.sql"]);
    assert!(!dump.contains("a fact come since"), "{dump}");
}

#[test]
fn test_gives_gitleaks_one_thread_where_the_environment_names_no_count() {
    let scene = Scene::new();
    scene.home.quest(QUEST, files!["README.md" => "# One\n"]);
    let (tools, kept) = scene.scans_kept();

    scene.back_up_by(&tools).unwrap();

    let told = fs::read_to_string(kept.with_file_name("threads")).unwrap();
    let named = std::env::var("GOMAXPROCS").unwrap_or_else(|_| "1".to_owned());
    assert_eq!(told, named);
}
