//! The records' tests, in a file of their own since with the code they
//! passed 800 lines.

use super::*;
use crate::places::tests::{mac, readme};
use crate::testing::{Home, PLAN, PNG, QUEST, RSCH, Scene, files};

fn keys<V>(map: &BTreeMap<String, V>) -> Vec<&str> {
    map.keys().map(String::as_str).collect()
}

#[test]
fn test_takes_the_record_and_lessons_but_not_working_material() {
    let scene = Scene::new();
    scene.home.quest(
        QUEST,
        files![
            "README.md" => "# One\n\n![Cost](attachments/cost.png)\n",
            &format!("plans/{PLAN}.md") => "See `attachments/sweep/` and [n](../attachments/my%20notes.md).\n",
            &format!("research/{RSCH}.md") => "research\n",
            "research/notes.md" => "not a document\n",
            "attachments/cost.png" => PNG,
            "attachments/sweep/summary.md" => "summary\n",
            "attachments/sweep/deep/table.md" => "table\n",
            "attachments/my notes.md" => "notes\n",
            "attachments/lonely.md" => "nobody cites me\n",
            "attachments/.DS_Store" => b"\0",
            "evidence/disk/PROPOSAL.md" => "evidence\n",
        ],
    );

    let selection = select_records(&scene.home.sources).unwrap();

    assert_eq!(
        keys(&selection.documents),
        [
            format!("quests/{QUEST}/README.md"),
            format!("quests/{QUEST}/plans/{PLAN}.md"),
            format!("quests/{QUEST}/research/{RSCH}.md"),
        ]
    );
    assert_eq!(
        keys(&selection.audited),
        [
            "governance/rules.json".to_owned(),
            format!("quests/{QUEST}/attachments/cost.png"),
            format!("quests/{QUEST}/attachments/my notes.md"),
            format!("quests/{QUEST}/attachments/sweep/deep/table.md"),
            format!("quests/{QUEST}/attachments/sweep/summary.md"),
        ]
    );
    assert!(selection.held.is_empty(), "{:?}", selection.held);
    assert_eq!(
        selection.documents[&format!("quests/{QUEST}/README.md")],
        Record::File(scene.home.sources.quests.join(QUEST).join("README.md"))
    );
}

#[test]
fn test_takes_a_journey_beside_the_readme_and_the_harness_log() {
    let scene = Scene::new();
    scene.home.quest(
        QUEST,
        files![
            "README.md" => "# One\n",
            "JOURNEY.md" => "- 2026-10-26: see `attachments/run.md`.\n",
            "harness.log" => "{\"moved\": \"top\"}\n",
            "attachments/run.md" => "a run\n",
        ],
    );

    let selection = select_records(&scene.home.sources).unwrap();

    assert_eq!(
        keys(&selection.documents),
        [
            format!("quests/{QUEST}/JOURNEY.md"),
            format!("quests/{QUEST}/README.md"),
        ]
    );
    // The Journey's citation counts, as a document's does.
    assert_eq!(
        keys(&selection.audited),
        [
            "governance/rules.json".to_owned(),
            format!("quests/{QUEST}/attachments/run.md"),
            format!("quests/{QUEST}/harness.log"),
        ]
    );
    assert!(selection.held.is_empty(), "{:?}", selection.held);
    assert!(
        is_document("JOURNEY.md"),
        "the Journey would be audited as an attachment"
    );
    assert!(
        !is_document("harness.log"),
        "the harness log would have its paths rewritten as a document's"
    );
}

#[test]
fn test_takes_the_journeys_files_under_the_attachments_as_documents() {
    let scene = Scene::new();
    let day = "attachments/journey/2026-12-04-from-laptop.md";
    let room = "attachments/journey/2026-12-05-from-a-room.1.md";
    // The README cites nothing, so nothing here is taken as cited.
    scene.home.quest(
        QUEST,
        files![
            "README.md" => "# One\n",
            day => "- **2026-12-04 18:12 -05:00**: see `attachments/run.md`.\n",
            room => "- **2026-12-05 01:00 +00:00**: a room's entry.\n",
            "attachments/journey.md" => "- **2026-10-20**: see `attachments/first.md`.\n",
            "attachments/run.md" => "a run\n",
            "attachments/first.md" => "the first\n",
            "attachments/journey/notes.md" => "no day's file\n",
            "attachments/journey/2026-12-04-from-laptop.md.bak" => "no day's file\n",
            "attachments/journey/deep/2026-12-04-from-laptop.md" => "too deep\n",
            "attachments/journey/.writing/2026-12-04-from-laptop.md" => "half written\n",
            "attachments/other/2026-12-04-from-laptop.md" => "another folder\n",
        ],
    );

    let selection = select_records(&scene.home.sources).unwrap();

    assert_eq!(
        keys(&selection.documents),
        [
            format!("quests/{QUEST}/README.md"),
            format!("quests/{QUEST}/attachments/journey.md"),
            format!("quests/{QUEST}/{day}"),
            format!("quests/{QUEST}/{room}"),
        ]
    );
    // What a day's file and the first file cite is cited, and neither is
    // taken a second time as an attachment.
    assert_eq!(
        keys(&selection.audited),
        [
            "governance/rules.json".to_owned(),
            format!("quests/{QUEST}/attachments/first.md"),
            format!("quests/{QUEST}/attachments/run.md"),
        ]
    );
    assert!(selection.held.is_empty(), "{:?}", selection.held);
}

#[test]
fn test_takes_a_cited_journey_folder_once_and_never_its_half_written_files() {
    let scene = Scene::new();
    let day = "attachments/journey/2026-12-04-from-laptop.md";
    // The pointer the harness gives a README cites the whole folder.
    scene.home.quest(
        QUEST,
        files![
            "README.md" => "Kept in `attachments/journey/`, a file for each day and machine.\n",
            day => "- **2026-12-04 18:12 -05:00**: an entry.\n",
            "attachments/journey/notes.md" => "a note beside the days\n",
            "attachments/journey/.writing/2026-12-04-from-laptop.md" => "half written\n",
        ],
    );

    let selection = select_records(&scene.home.sources).unwrap();

    assert_eq!(
        keys(&selection.documents),
        [
            format!("quests/{QUEST}/README.md"),
            format!("quests/{QUEST}/{day}"),
        ]
    );
    assert_eq!(
        keys(&selection.audited),
        [
            "governance/rules.json".to_owned(),
            format!("quests/{QUEST}/attachments/journey/notes.md"),
        ]
    );
    assert!(selection.held.is_empty(), "{:?}", selection.held);
}

#[test]
fn test_takes_a_cited_first_file_of_the_journey_once() {
    let scene = Scene::new();
    // The pointer an earlier harness gave a README cites the one file.
    scene.home.quest(
        QUEST,
        files![
            "README.md" => "Kept in [Journey](attachments/journey.md).\n",
            "attachments/journey.md" => "- **2026-10-20**: an entry.\n",
        ],
    );

    let selection = select_records(&scene.home.sources).unwrap();

    assert_eq!(
        keys(&selection.documents),
        [
            format!("quests/{QUEST}/README.md"),
            format!("quests/{QUEST}/attachments/journey.md"),
        ]
    );
    assert_eq!(keys(&selection.audited), ["governance/rules.json"]);
    assert!(selection.held.is_empty(), "{:?}", selection.held);
}

#[test]
fn test_takes_a_day_of_the_journey_past_the_limits_an_attachment_keeps() {
    let scene = Scene::new();
    let heavy = "attachments/journey/2026-12-04-from-laptop.md";
    let binary = "attachments/journey/2026-12-05-from-laptop.md";
    let long = "- an entry\n".repeat(usize::try_from(TEXT_LIMIT).unwrap() / 11 + 1);
    // A Journey is a document wherever it's kept: JOURNEY.md met no limit
    // beside the README, and a day's file meets none here.
    scene.home.quest(
        QUEST,
        files![
            "README.md" => "Kept in `attachments/journey/`.\n",
            heavy => long.as_str(),
            binary => b"- an entry\0\n",
        ],
    );

    let selection = select_records(&scene.home.sources).unwrap();

    assert_eq!(
        keys(&selection.documents),
        [
            format!("quests/{QUEST}/README.md"),
            format!("quests/{QUEST}/{heavy}"),
            format!("quests/{QUEST}/{binary}"),
        ]
    );
    assert_eq!(keys(&selection.audited), ["governance/rules.json"]);
    assert!(selection.held.is_empty(), "{:?}", selection.held);
}

#[test]
fn test_takes_a_days_later_parts_as_documents_and_no_name_numbered_nearly_so() {
    let scene = Scene::new();
    let first = "attachments/journey/2026-12-04-from-laptop.md";
    let second = "attachments/journey/2026-12-04.2-from-laptop.md";
    let tenth = "attachments/journey/2026-12-04.10-from-a-room.1.md";
    // A part with a null byte in it: as an attachment it would be held
    // back, and the day's history from that part on lost with it.
    let binary = "attachments/journey/2026-12-04.137-from-laptop.md";
    // The README cites nothing, so nothing here is taken as cited.
    scene.home.quest(
        QUEST,
        files![
            "README.md" => "# One\n",
            first => "- **2026-12-04 09:00 -05:00**: the day's first file.\n",
            second => "- **2026-12-04 18:12 -05:00**: see `attachments/run.md`.\n",
            tenth => "- **2026-12-04 23:00 +00:00**: a room's tenth part.\n",
            binary => b"- an entry\0\n",
            "attachments/run.md" => "a run\n",
            "attachments/journey/2026-12-04.1-from-laptop.md" => "no part: a 1\n",
            "attachments/journey/2026-12-04.0-from-laptop.md" => "no part: a 0\n",
            "attachments/journey/2026-12-04.02-from-laptop.md" => "no part: a zero first\n",
            "attachments/journey/2026-12-04.2x-from-laptop.md" => "no part: more than digits\n",
            "attachments/journey/2026-12-04.2.3-from-laptop.md" => "no part: two dots\n",
            "attachments/journey/2026-12-04.-from-laptop.md" => "no part: no digit\n",
            "attachments/journey/2026-12-04-2-from-laptop.md" => "no part: a dash\n",
            "attachments/other/2026-12-04.2-from-laptop.md" => "another folder\n",
        ],
    );

    let selection = select_records(&scene.home.sources).unwrap();

    assert_eq!(
        keys(&selection.documents),
        [
            format!("quests/{QUEST}/README.md"),
            format!("quests/{QUEST}/{first}"),
            format!("quests/{QUEST}/{tenth}"),
            format!("quests/{QUEST}/{binary}"),
            format!("quests/{QUEST}/{second}"),
        ]
    );
    // What a part cites is cited, as what the day's first file cites is.
    assert_eq!(
        keys(&selection.audited),
        [
            "governance/rules.json".to_owned(),
            format!("quests/{QUEST}/attachments/run.md"),
        ]
    );
    assert!(selection.held.is_empty(), "{:?}", selection.held);
    assert!(
        is_document(second) && is_document(tenth),
        "a part would be audited as an attachment"
    );
    assert!(
        !is_document("attachments/journey/2026-12-04.1-from-laptop.md")
            && !is_document("attachments/journey/2026-12-04.02-from-laptop.md"),
        "a name the harness reads as no part would be taken as one"
    );
}

#[test]
fn test_takes_a_journey_only_by_the_name_its_folder_lists() {
    let scene = Scene::new();
    // On a disk that folds case these answer for the Journey's own names,
    // and would be taken twice: as a document, and as the attachment the
    // README cites.
    scene.home.quest(
        QUEST,
        files![
            "README.md" => "See [J](attachments/Journey.md) and `attachments/Journey/`.\n",
            "attachments/Journey.md" => "somebody's notes\n",
            "attachments/Journey/2026-12-04-from-laptop.md" => "somebody's notes\n",
        ],
    );

    let selection = select_records(&scene.home.sources).unwrap();

    assert_eq!(
        keys(&selection.documents),
        [format!("quests/{QUEST}/README.md")]
    );
    assert_eq!(
        keys(&selection.audited),
        [
            "governance/rules.json".to_owned(),
            format!("quests/{QUEST}/attachments/Journey.md"),
            format!("quests/{QUEST}/attachments/Journey/2026-12-04-from-laptop.md"),
        ]
    );
    assert!(selection.held.is_empty(), "{:?}", selection.held);
}

#[test]
fn test_says_a_link_where_the_journey_is_kept_though_nothing_cites_it() {
    let scene = Scene::new();
    // A README that kept an earlier pointer cites none of these.
    let quest = scene.home.quest(
        QUEST,
        files![
            "README.md" => "# One\n",
            "attachments/journey/2026-12-03-from-laptop.md" => "- **2026-12-03**: a real one.\n",
        ],
    );
    std::os::unix::fs::symlink(
        "/etc/hosts",
        quest.join("attachments/journey/2026-12-04-from-laptop.md"),
    )
    .unwrap();
    std::os::unix::fs::symlink("/etc/hosts", quest.join("attachments/journey.md")).unwrap();
    // A link that is no file of the Journey's is nothing to say uncited.
    std::os::unix::fs::symlink("/etc/hosts", quest.join("attachments/journey/notes.md")).unwrap();
    std::os::unix::fs::symlink("/etc/hosts", quest.join("attachments/other.md")).unwrap();
    let folder = scene.home.quest(
        "QEST-20261027-FOLDER",
        files![
            "README.md" => "# Two\n",
            "attachments/lonely.md" => "nobody cites me\n",
        ],
    );
    let elsewhere = scene.root().join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    fs::write(elsewhere.join("2026-12-04-from-laptop.md"), "another's\n").unwrap();
    std::os::unix::fs::symlink(&elsewhere, folder.join("attachments/journey")).unwrap();
    // A file named as the folder is an attachment like any other.
    scene.home.quest(
        "QEST-20261028-AFILE0",
        files![
            "README.md" => "# Three\n",
            "attachments/journey" => "no folder\n",
        ],
    );

    let selection = select_records(&scene.home.sources).unwrap();

    assert_eq!(
        keys(&selection.documents),
        [
            format!("quests/{QUEST}/README.md"),
            format!("quests/{QUEST}/attachments/journey/2026-12-03-from-laptop.md"),
            "quests/QEST-20261027-FOLDER/README.md".to_owned(),
            "quests/QEST-20261028-AFILE0/README.md".to_owned(),
        ]
    );
    assert_eq!(keys(&selection.audited), ["governance/rules.json"]);
    let held: Vec<(String, Problem)> = selection.held.into_iter().collect();
    assert_eq!(held, the_journeys_links_held());
}

/// What a selection holds of a scene with a link at the quest's
/// journey.md, one at a dated file of its Journey and one at the FOLDER
/// quest's journey folder, as the case of a link nothing cites and the
/// case of a Journey file through a symlink each lay them.
fn the_journeys_links_held() -> [(String, Problem); 3] {
    [
        (
            format!("quests/{QUEST}/attachments/journey.md"),
            Problem::NotAFile,
        ),
        (
            format!("quests/{QUEST}/attachments/journey/2026-12-04-from-laptop.md"),
            Problem::NotAFile,
        ),
        (
            "quests/QEST-20261027-FOLDER/attachments/journey".to_owned(),
            Problem::NotAFile,
        ),
    ]
}

#[test]
fn test_takes_no_journey_file_through_a_symlink() {
    let scene = Scene::new();
    let quest = scene.home.quest(
        QUEST,
        files![
            "README.md" => "Kept in `attachments/journey/` and [first](attachments/journey.md).\n",
            "attachments/journey/2026-12-03-from-laptop.md" => "- **2026-12-03**: a real one.\n",
        ],
    );
    std::os::unix::fs::symlink(
        "/etc/hosts",
        quest.join("attachments/journey/2026-12-04-from-laptop.md"),
    )
    .unwrap();
    std::os::unix::fs::symlink("/etc/hosts", quest.join("attachments/journey.md")).unwrap();
    let linked = scene
        .home
        .quest("QEST-20261026-LINKED", files!["README.md" => "# Two\n"]);
    let elsewhere = scene.root().join("elsewhere");
    fs::create_dir_all(elsewhere.join("journey")).unwrap();
    fs::write(
        elsewhere.join("journey/2026-12-04-from-laptop.md"),
        "another's\n",
    )
    .unwrap();
    fs::write(elsewhere.join("journey.md"), "another's\n").unwrap();
    std::os::unix::fs::symlink(&elsewhere, linked.join("attachments")).unwrap();
    let folder = scene.home.quest(
        "QEST-20261027-FOLDER",
        files![
            "README.md" => "Kept in `attachments/journey/`.\n",
            "attachments/lonely.md" => "nobody cites me\n",
        ],
    );
    std::os::unix::fs::symlink(
        elsewhere.join("journey"),
        folder.join("attachments/journey"),
    )
    .unwrap();

    let selection = select_records(&scene.home.sources).unwrap();

    assert_eq!(
        keys(&selection.documents),
        [
            format!("quests/{QUEST}/README.md"),
            format!("quests/{QUEST}/attachments/journey/2026-12-03-from-laptop.md"),
            "quests/QEST-20261026-LINKED/README.md".to_owned(),
            "quests/QEST-20261027-FOLDER/README.md".to_owned(),
        ]
    );
    assert_eq!(keys(&selection.audited), ["governance/rules.json"]);
    // A link named as a Journey file is said as held, as any cited link is.
    let held: Vec<(String, Problem)> = selection.held.into_iter().collect();
    assert_eq!(held, the_journeys_links_held());
}

#[test]
fn test_knows_a_document_and_a_quest_by_either_of_its_prefixes() {
    for document in [
        "plans/PLAN-20261026-IZH11J.md",
        "plans/RHIZ-20261026-IZH11J.md",
        "research/RSCH-20261026-IZH11J.md",
        "research/HAUS-20261026-IZH11J.md",
        "briefs/BRIF-20261026-IZH11J.md",
        "briefs/INOC-20261026-IZH11J.md",
        "reports/RPRT-20261026-IZH11J.md",
        "reports/PRNT-20261026-IZH11J.md",
    ] {
        assert!(
            is_document(document),
            "{document} would be kept as an attachment, or left out"
        );
    }
    for other in [
        "plans/QEST-20261026-IZH11J.md",
        "plans/HYPH-20261026-IZH11J.md",
        "plans/RHIZ-2026-IZH11J.md",
        "plans/RHIZOME-20261026-IZH11J.md",
    ] {
        assert!(!is_document(other), "{other} would be taken as a document");
    }
    for quest in ["QEST-20261026-IZH11J", "HYPH-20261026-IZH11J"] {
        assert!(
            QUEST_NAME.is_match(quest),
            "{quest} would be left out of a restore"
        );
    }
    assert!(
        !QUEST_NAME.is_match("RHIZ-20261026-IZH11J"),
        "a document's id was read as a quest's"
    );
}

#[test]
fn test_knows_the_journeys_files_from_attachments() {
    for document in [
        "attachments/journey.md",
        "attachments/journey/2026-12-04-from-laptop.md",
        "attachments/journey/2026-12-04-from-a-room.1.md",
        // Each character a machine's name may open with and hold, as the
        // harness writes them.
        "attachments/journey/2026-12-04-from-Joels-MacBook-Pro.local.md",
        "attachments/journey/2026-12-04-from-9lives.md",
        "attachments/journey/2026-12-04-from-.hidden.md",
        "attachments/journey/2026-12-04-from-X.md",
    ] {
        assert!(
            is_document(document),
            "{document} would be restored as an attachment, its paths as they were kept"
        );
    }
    for attachment in [
        "attachments/journey",
        "attachments/journey/notes.md",
        "attachments/journey/2026-12-04-from-laptop.md\n",
        "attachments/journey/2026-12-04-from-.md",
        "attachments/journey/2026-12-04-from--room.md",
        "attachments/journey/2026-12-4-from-laptop.md",
        "attachments/journey/2026-12-04-from-a_room.md",
        "attachments/journey/2026-12-04-from-caf\u{e9}.md",
        "attachments/journey/\u{662}\u{660}\u{662}\u{666}-12-04-from-laptop.md",
        "attachments/Journey.md",
        "attachments/Journey/2026-12-04-from-laptop.md",
        "attachments/journey/deep/2026-12-04-from-laptop.md",
        "attachments/journey/.writing/2026-12-04-from-laptop.md",
        "attachments/other/2026-12-04-from-laptop.md",
        "attachments/deep/journey.md",
        "plans/journey.md",
        "journey/2026-12-04-from-laptop.md",
        "journey.md",
    ] {
        assert!(
            !is_document(attachment),
            "{attachment} would be taken as a document"
        );
    }
}

#[test]
fn test_holds_a_harness_log_that_breaks_the_text_limits() {
    let scene = Scene::new();
    let big = vec![b'x'; usize::try_from(TEXT_LIMIT).unwrap() + 1];
    scene.home.quest(
        QUEST,
        files!["README.md" => "# One\n", "harness.log" => big],
    );
    let linked = scene
        .home
        .quest("QEST-20261026-LINKED", files!["README.md" => "# Two\n"]);
    std::os::unix::fs::symlink("/etc/hosts", linked.join("harness.log")).unwrap();

    let selection = select_records(&scene.home.sources).unwrap();

    let held: Vec<(String, Problem)> = selection.held.into_iter().collect();
    assert_eq!(
        held,
        [
            (format!("quests/{QUEST}/harness.log"), Problem::TooLarge),
            (
                "quests/QEST-20261026-LINKED/harness.log".to_owned(),
                Problem::NotAFile
            ),
        ]
    );
}

#[test]
fn test_holds_cited_attachments_that_break_the_limits() {
    let scene = Scene::new();
    let big_text = vec![b'x'; usize::try_from(TEXT_LIMIT).unwrap() + 1];
    let big_image = [PNG, &vec![b'x'; usize::try_from(TEXT_LIMIT).unwrap()]].concat();
    let quest = scene.home.quest(
        QUEST,
        files![
            "README.md" => "Everything in `attachments/x/`.\n",
            "attachments/x/rows.jsonl" => "{}\n",
            "attachments/x/blob" => b"\x01\0\x02",
            "attachments/x/big.md" => big_text,
            "attachments/x/big.png" => big_image,
            "attachments/x/repo/.git/HEAD" => "ref: refs/heads/main\n",
            "attachments/x/shouted/.GIT/HEAD" => "ref: refs/heads/main\n",
        ],
    );
    std::os::unix::fs::symlink("/etc/hosts", quest.join("attachments/x/hosts")).unwrap();

    let selection = select_records(&scene.home.sources).unwrap();

    assert_eq!(
        keys(&selection.audited),
        [
            "governance/rules.json".to_owned(),
            format!("quests/{QUEST}/attachments/x/big.png")
        ]
    );
    let held: Vec<(String, Problem)> = selection.held.into_iter().collect();
    assert_eq!(
        held,
        [
            (
                format!("quests/{QUEST}/attachments/x/big.md"),
                Problem::TooLarge
            ),
            (
                format!("quests/{QUEST}/attachments/x/blob"),
                Problem::Binary
            ),
            (
                format!("quests/{QUEST}/attachments/x/hosts"),
                Problem::NotAFile
            ),
            (
                format!("quests/{QUEST}/attachments/x/repo/.git"),
                Problem::InACheckout
            ),
            (
                format!("quests/{QUEST}/attachments/x/rows.jsonl"),
                Problem::RawData
            ),
            (
                format!("quests/{QUEST}/attachments/x/shouted/.GIT"),
                Problem::InACheckout
            ),
        ]
    );
}

#[test]
fn test_backs_up_a_readme_with_its_paths_as_placeholders() {
    let scene = Scene::new();
    let home = Home::new(&scene.root().join("mac"), mac()).create();
    home.quest(
        QUEST,
        files!["README.md" => readme(QUEST, "/Users/someone", "/t")],
    );

    let selection = select_records(&home.sources).unwrap();

    let Record::Bytes(stored) = &selection.documents[&format!("quests/{QUEST}/README.md")] else {
        panic!("the README was taken as the file, not rewritten");
    };
    let stored = String::from_utf8_lossy(stored);
    assert!(stored.contains("value: $HOME/src/core.nix"), "{stored}");
    assert!(
        stored.contains("The clone is at /Users/someone/src/core.nix"),
        "{stored}"
    );
}

#[test]
fn test_backs_up_a_documents_frontmatter_paths_as_placeholders() {
    let scene = Scene::new();
    let plan = format!("---\nid: {PLAN}\nworkspace: /Users/someone/w\n---\nAt /Users/someone/w.\n");
    let home = Home::new(&scene.root().join("mac"), mac()).create();
    home.quest(
        QUEST,
        files!["README.md" => "# Q\n", &format!("plans/{PLAN}.md") => plan],
    );

    let selection = select_records(&home.sources).unwrap();

    assert_eq!(
        selection.documents[&format!("quests/{QUEST}/plans/{PLAN}.md")],
        Record::Bytes(
            plan.replace("workspace: /Users/someone", "workspace: $HOME")
                .into_bytes()
        )
    );
}
