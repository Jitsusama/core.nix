//! The tests that a record gitleaks did not read is never taken as clean.
//! gitleaks passes over, saying nothing, a file whose first bytes read as
//! an archive or an image and one whose name its own rules or its reader
//! of archives know: each is read behind a line of the run's own under a
//! plain name, and held back where it isn't read even so (secrets.rs).

use super::*;
use crate::chain::Plugins;
use crate::records::a_run_begins_later_by;
use crate::testing::{
    PLAN, PNG, QUEST, Scene, TOKEN, back_up_with, files, hidden_at_both_looks, on_the_path, scans,
    script_written_by_a_shell, taken_for_an_image, write,
};

/// A line holding a token, as a record does that should be held back.
fn token() -> String {
    format!("token = \"{TOKEN}\"\n")
}

/// What a run held back, each record by its path in the quest.
fn held(outcome: &Outcome) -> Vec<(String, Problem)> {
    let quest = format!("quests/{QUEST}/");
    outcome
        .held
        .iter()
        .map(|(path, problem)| (path.replacen(&quest, "", 1), *problem))
        .collect()
}

/// The quest's records the last commit holds, each by its path in it.
fn committed(scene: &Scene) -> Vec<String> {
    let quest = format!("quests/{QUEST}/");
    scene
        .backed_up("main", false)
        .iter()
        .map(|path| path.replacen(&quest, "", 1))
        .collect()
}

#[test]
fn test_holds_an_attachment_whose_secret_follows_bytes_gitleaks_reads_as_an_image() {
    let scene = Scene::new();
    scene.home.quest(
        QUEST,
        files![
            "README.md" => "`attachments/a.md`\n",
            "attachments/a.md" => format!("{}\n{}", taken_for_an_image(0), token()),
        ],
    );

    let outcome = scene.back_up().unwrap();

    assert_eq!(
        held(&outcome),
        [("attachments/a.md".to_owned(), Problem::Secret)]
    );
    assert_eq!(committed(&scene), ["README.md"]);
}

#[test]
fn test_holds_an_attachment_with_a_secret_whose_name_gitleaks_passes_over() {
    // A name gitleaks' own rules pass over, one holding an archive's
    // ending, .br, which its reader of archives passes over, an image's,
    // which is taken whatever it holds, and a folder's the rules pass
    // over.
    let names = [
        "attachments/chart.svg",
        "attachments/node_modules/a.md",
        "attachments/notes.brief.md",
        "attachments/shot.png",
        "attachments/yarn.lock",
    ];
    let scene = Scene::new();
    let cited = names.map(|name| format!("`{name}`")).join(", ");
    let mut files = files!["README.md" => format!("{cited}\n")];
    files.extend(names.map(|name| (name.to_owned(), token().into_bytes())));
    scene.home.quest(QUEST, files);

    let outcome = scene.back_up().unwrap();

    assert_eq!(
        held(&outcome),
        names.map(|name| (name.to_owned(), Problem::Secret))
    );
    assert_eq!(committed(&scene), ["README.md"]);
}

#[test]
fn test_commits_a_clean_attachment_gitleaks_passes_over() {
    let scene = Scene::new();
    scene.home.quest(
        QUEST,
        files![
            "README.md" => "`attachments/a.md`, `attachments/chart.svg`, `attachments/shot.png`\n",
            "attachments/a.md" => format!("{}\nand nothing more\n", taken_for_an_image(0)),
            "attachments/chart.svg" => "<svg></svg>\n",
            "attachments/shot.png" => PNG,
        ],
    );

    let outcome = scene.back_up().unwrap();

    assert_eq!(held(&outcome), []);
    assert_eq!(
        committed(&scene),
        [
            "README.md",
            "attachments/a.md",
            "attachments/chart.svg",
            "attachments/shot.png"
        ]
    );
}

#[test]
fn test_holds_an_attachment_no_look_reads_and_gives_it_to_no_scan_again() {
    a_run_begins_later_by(std::time::Duration::from_secs(3));
    let scene = Scene::new();
    let hidden = format!("{}\n{}", hidden_at_both_looks(0), token());
    scene.home.quest(
        QUEST,
        files!["README.md" => "`attachments/a.md`\n", "attachments/a.md" => hidden],
    );
    let (tools, kept) = scene.scans_kept();
    let unscanned = [("attachments/a.md".to_owned(), Problem::Unscanned)];

    let first = scene.back_up_by(&tools).unwrap();

    assert_eq!(held(&first), unscanned);
    assert_eq!(committed(&scene), ["README.md"]);
    assert!(
        describe(&first).ends_with(&format!(
            "held: quests/{QUEST}/attachments/a.md (unscanned)"
        )),
        "{}",
        describe(&first)
    );
    // The scan's two looks at it, the second at it alone.
    assert_eq!(scans(&kept).len(), 2);
    assert_eq!(scans(&kept)[1].len(), 1, "{:?}", scans(&kept)[1]);

    let second = scene.back_up_by(&tools).unwrap();

    assert_eq!(held(&second), unscanned);
    assert_eq!(second.commit, None);
    assert_eq!(scans(&kept).len(), 2, "what no look read was scanned again");
    assert!(
        describe(&second).contains("; read 0 of 1 hypha, scanned 0 records and "),
        "{}",
        describe(&second)
    );
}

#[test]
fn test_commits_an_attachment_no_look_reads_once_cleared_by_hand() {
    let scene = Scene::new();
    let hidden = format!("{}\nread by hand\n", hidden_at_both_looks(0));
    scene.home.quest(
        QUEST,
        files!["README.md" => "`attachments/a.md`\n", "attachments/a.md" => hidden],
    );
    let held_back = scene.back_up().unwrap();
    assert_eq!(
        held(&held_back),
        [("attachments/a.md".to_owned(), Problem::Unscanned)]
    );
    let blob = scene
        .tools
        .tool("git")
        .args(["hash-object", "--stdin"])
        .input(hidden.clone())
        .text()
        .unwrap();
    let mut sources = scene.home.sources.clone();
    sources.cleared = Some(write(
        &scene.home.root.join("cleared"),
        format!("{} quests/{QUEST}/attachments/a.md\n", blob.trim()),
    ));

    let outcome =
        back_up_with(&scene.tools, &sources, &scene.repo, None, &Plugins::none()).unwrap();

    assert_eq!(held(&outcome), []);
    assert_eq!(
        scene.git(&["show", &format!("main:quests/{QUEST}/attachments/a.md")]),
        hidden
    );
}

/// The scene's tools with a gitleaks that reads nothing it is given, and
/// reports that it found nothing.
fn gitleaks_that_reads_nothing(scene: &Scene) -> Tools {
    let stand_in = scene.root().join("gitleaks-reads-nothing");
    std::fs::create_dir_all(&stand_in).unwrap();
    script_written_by_a_shell(
        &stand_in.join("gitleaks"),
        &format!(
            "[ \"$1\" = dir ] || exec '{gitleaks}' \"$@\"\nbefore=\nfor word; do\n  \
             if [ \"$before\" = --report-path ]; then\n    printf '[]' > \"$word\"\n  fi\n  \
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
fn test_a_gitleaks_that_reads_nothing_passes_nothing() {
    let scene = Scene::new();
    scene.home.quest(
        QUEST,
        files!["README.md" => "`attachments/a.md`\n", "attachments/a.md" => "clean\n"],
    );
    scene.home.facts(&["a fact"], "s");
    let tools = gitleaks_that_reads_nothing(&scene);

    let outcome = scene.back_up_by(&tools).unwrap();

    // Everything a scan must pass is held back, the memory dump after it
    // was given whole, and the one document is committed, and named.
    assert_eq!(
        outcome.held,
        [
            ("governance/rules.json".to_owned(), Problem::Unscanned),
            ("memory/facts.sql".to_owned(), Problem::Unscanned),
            (
                format!("quests/{QUEST}/attachments/a.md"),
                Problem::Unscanned
            ),
        ]
    );
    assert_eq!(outcome.unscanned, [format!("quests/{QUEST}/README.md")]);
    assert_eq!(
        scene.backed_up("main", true),
        [format!("quests/{QUEST}/README.md")]
    );
    assert!(
        describe(&outcome).contains("then the memory dump whole"),
        "{}",
        describe(&outcome)
    );
}

#[test]
fn test_commits_a_document_no_look_reads_and_names_it() {
    let scene = Scene::new();
    let plan = format!("plans/{PLAN}.md");
    scene.home.quest(
        QUEST,
        files![
            "README.md" => "# One\n",
            &plan => format!("{}\n{}", hidden_at_both_looks(0), token()),
        ],
    );

    let outcome = scene.back_up().unwrap();

    assert_eq!(outcome.unscanned, [format!("quests/{QUEST}/{plan}")]);
    assert_eq!(outcome.flagged, [] as [&str; 0]);
    assert_eq!(held(&outcome), []);
    assert_eq!(committed(&scene), ["README.md", &plan]);
    assert!(
        describe(&outcome).ends_with(&format!("unscanned in documents: quests/{QUEST}/{plan}")),
        "{}",
        describe(&outcome)
    );

    // The commit vouches for it from here, as it does a flagged one.
    let after = scene.back_up().unwrap();

    assert_eq!(after.unscanned, [] as [&str; 0]);
}
