//! A backup run's tests, in a file of their own since with the code they
//! passed 800 lines.

use super::*;
use crate::presence::Sign;
use crate::records::TEXT_LIMIT;
use crate::testing::{PLAN, QUEST, Scene, files, write};

#[test]
fn test_commits_documents_lessons_and_memory_facts() {
    let scene = Scene::new();
    scene.home.quest(
        "QEST-1",
        files!["README.md" => "# One\n", "evidence/raw.txt" => "raw\n"],
    );
    write(&scene.home.sources.rules, "[\"lesson\"]\n");
    scene
        .home
        .facts(&["pi loads extensions through jiti"], "quest:QEST-1");

    let outcome = scene.back_up().unwrap();

    assert!(outcome.commit.is_some(), "{}", describe(&outcome));
    assert_eq!(
        scene.backed_up("main", true),
        [
            "governance/rules.json",
            "memory/facts.sql",
            "quests/QEST-1/README.md"
        ]
    );
    assert_eq!(
        scene.git(&["show", "main:quests/QEST-1/README.md"]),
        "# One\n"
    );
    let dump = scene.git(&["show", "main:memory/facts.sql"]);
    assert!(dump.contains("CREATE TABLE facts"), "{dump}");
    assert!(dump.contains("pi loads extensions through jiti"), "{dump}");
}

#[test]
fn test_commits_nothing_when_nothing_changed() {
    let scene = Scene::new();
    scene.home.quest("QEST-1", files!["README.md" => "# One\n"]);
    let first = scene.back_up().unwrap();

    let second = scene.back_up().unwrap();

    assert_eq!(second.commit, None);
    assert_eq!(
        Some(scene.git(&["rev-parse", "main"]).trim().to_owned()),
        first.commit
    );
}

#[test]
fn test_drops_a_removed_document_and_keeps_it_in_history() {
    let scene = Scene::new();
    let quest = scene.home.quest(
        "QEST-1",
        files!["README.md" => "# One\n", &format!("plans/{PLAN}.md") => "plan\n"],
    );
    scene.back_up().unwrap();
    std::fs::remove_file(quest.join(format!("plans/{PLAN}.md"))).unwrap();

    scene.back_up().unwrap();

    assert_eq!(scene.backed_up("main", false), ["quests/QEST-1/README.md"]);
    assert_eq!(
        scene.git(&["show", &format!("main~1:quests/QEST-1/plans/{PLAN}.md")]),
        "plan\n"
    );
}

#[test]
fn test_keeps_the_last_good_version_of_an_attachment_that_breaks_the_limits() {
    let scene = Scene::new();
    let quest = scene.home.quest(
        QUEST,
        files!["README.md" => "`attachments/a.md`\n", "attachments/a.md" => "good\n"],
    );
    scene.back_up().unwrap();
    write(
        &quest.join("attachments/a.md"),
        vec![b'x'; usize::try_from(TEXT_LIMIT).unwrap() + 1],
    );

    let outcome = scene.back_up().unwrap();

    assert_eq!(
        outcome.held,
        [(
            format!("quests/{QUEST}/attachments/a.md"),
            Problem::TooLarge
        )]
    );
    assert_eq!(
        scene.git(&["show", &format!("main:quests/{QUEST}/attachments/a.md")]),
        "good\n"
    );
    assert!(
        describe(&outcome).contains(&format!(
            "held: quests/{QUEST}/attachments/a.md (too large)"
        )),
        "{}",
        describe(&outcome)
    );
}

#[test]
fn test_drops_an_attachment_once_nothing_cites_it() {
    let scene = Scene::new();
    let quest = scene.home.quest(
        QUEST,
        files!["README.md" => "`attachments/a.md`\n", "attachments/a.md" => "a\n"],
    );
    scene.back_up().unwrap();
    write(&quest.join("README.md"), "# One\n");

    scene.back_up().unwrap();

    assert_eq!(
        scene.backed_up("main", false),
        [format!("quests/{QUEST}/README.md")]
    );
}

#[test]
fn test_never_signs_even_when_git_could() {
    let scene = Scene::new();
    let key = scene.root().join("signing");
    scene
        .tools
        .tool("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-f"])
        .arg(&key)
        .output()
        .unwrap();
    let config = std::fs::read_to_string(&scene.gitconfig).unwrap();
    write(
        &scene.gitconfig,
        format!(
            "{config}[commit]\n\tgpgSign = true\n[gpg]\n\tformat = ssh\n[user]\n\tsigningkey = {}\n",
            key.display()
        ),
    );
    scene.home.quest("QEST-1", files!["README.md" => "# One\n"]);

    scene.back_up().unwrap();

    let commit = scene.git(&["cat-file", "commit", "main"]);
    assert!(!commit.contains("gpgsig"), "{commit}");
}

#[test]
fn test_leaves_commits_unsigned_when_the_config_does() {
    let scene = Scene::new();
    scene.home.quest("QEST-1", files!["README.md" => "# One\n"]);

    scene.back_up().unwrap();

    let commit = scene.git(&["cat-file", "commit", "main"]);
    assert!(!commit.contains("gpgsig"), "{commit}");
}

/// A backup of forty quests, and the outcome that made it.
fn forty_quests() -> (Scene, Outcome) {
    let scene = Scene::new();
    for number in 0..40 {
        scene.home.quest(
            &format!("QEST-{number}"),
            files!["README.md" => format!("# {number}\n")],
        );
    }
    let first = scene.back_up().unwrap();
    (scene, first)
}

/// Removes the record of each of the first `count` of a scene's quests.
fn records_vanish(scene: &Scene, count: usize) {
    for number in 0..count {
        std::fs::remove_file(
            scene
                .home
                .sources
                .quests
                .join(format!("QEST-{number}/README.md")),
        )
        .unwrap();
    }
}

#[test]
fn test_refuses_when_most_records_vanish() {
    let (scene, first) = forty_quests();
    records_vanish(&scene, 25);

    let outcome = scene.back_up().unwrap();

    assert_eq!(outcome.commit, None);
    assert!(
        outcome
            .refused
            .as_deref()
            .unwrap_or("")
            .contains("17 of 42"),
        "{outcome:?}"
    );
    assert_eq!(
        Some(scene.git(&["rev-parse", "main"]).trim().to_owned()),
        first.commit
    );
}

#[test]
fn test_still_commits_ordinary_removals() {
    let (scene, _) = forty_quests();
    records_vanish(&scene, 5);

    let outcome = scene.back_up().unwrap();

    assert_eq!(outcome.refused, None);
    assert_eq!(scene.backed_up("main", false).len(), 35);
}

#[test]
fn test_leaves_out_a_restore_still_being_laid_out() {
    let scene = Scene::new();
    scene.home.quest("QEST-1", files!["README.md" => "# One\n"]);
    scene
        .home
        .quest(".QEST-2.restoring", files!["README.md" => "# Half\n"]);

    scene.back_up().unwrap();

    assert_eq!(scene.backed_up("main", false), ["quests/QEST-1/README.md"]);
}

#[test]
fn test_refuses_and_names_a_store_that_is_not_there() {
    let scene = Scene::new();
    scene.home.quest("QEST-1", files!["README.md" => "# One\n"]);
    std::fs::remove_file(&scene.home.sources.memory).unwrap();

    let outcome = scene.back_up().unwrap();

    assert_eq!(outcome.commit, None);
    assert_eq!(
        outcome.refused,
        Some(format!(
            "missing memory at {}",
            scene.home.sources.memory.display()
        ))
    );
    assert!(
        describe(&outcome).contains("refused: missing memory"),
        "{}",
        describe(&outcome)
    );
}

#[test]
fn test_a_push_says_what_it_carried_and_how_long_it_took_before_the_rest() {
    let outcome = Outcome {
        commit: Some("a9c0a844aa02e5".to_owned()),
        flagged: vec!["quests/QEST-1/JOURNEY.md".to_owned()],
        sealed: Some("bundles/000028.bundle.age".to_owned()),
        pushed: true,
        push_bytes: 416_616,
        push_time: Some(Duration::from_millis(23_400)),
        ..Outcome::default()
    };

    assert_eq!(
        describe(&outcome),
        "committed a9c0a844aa02; sealed bundles/000028.bundle.age; \
             pushed 416.6 KB in 23 s; flagged in documents: quests/QEST-1/JOURNEY.md"
    );
}

#[test]
fn test_a_push_that_cannot_tell_what_it_carried_says_at_most_what() {
    let outcome = Outcome {
        commit: Some("a9c0a844aa02e5".to_owned()),
        pushed: true,
        push_bytes: 778,
        push_unsure: true,
        push_time: Some(Duration::from_millis(23_400)),
        ..Outcome::default()
    };

    assert_eq!(
        describe(&outcome),
        "committed a9c0a844aa02; pushed up to 778 B in 23 s"
    );
}

#[test]
fn test_a_failed_push_says_how_long_it_went_before_it_failed() {
    let outcome = Outcome {
        commit: Some("e6305ad985f0".to_owned()),
        sealed: Some("bundles/000021.bundle.age".to_owned()),
        push_bytes: 10_035_306,
        push_time: Some(Duration::from_secs(713)),
        publish_error: Some("pushing: the remote end hung up unexpectedly".to_owned()),
        ..Outcome::default()
    };

    assert_eq!(
        describe(&outcome),
        "committed e6305ad985f0; sealed bundles/000021.bundle.age; \
             push of 10.0 MB failed after 11 min 53 s: \
             pushing: the remote end hung up unexpectedly"
    );
}

#[test]
fn test_a_catch_up_says_how_many_bundles_it_pushed() {
    let outcome = Outcome {
        pushed: true,
        push_bytes: 604_200,
        push_time: Some(Duration::from_secs(95)),
        pushes: 2,
        pushes_landed: 2,
        ..Outcome::default()
    };

    assert_eq!(
        describe(&outcome),
        "nothing changed; pushed 2 bundles, 604.2 KB in 1 min 35 s"
    );
}

#[test]
fn test_a_run_whose_pushes_waited_for_their_pace_says_how_long() {
    let outcome = Outcome {
        pushed: true,
        push_bytes: 985_600_000,
        push_time: Some(Duration::from_secs(1443)),
        paced: Duration::from_secs(250),
        pushes: 2,
        pushes_landed: 2,
        ..Outcome::default()
    };

    assert_eq!(
        describe(&outcome),
        "nothing changed; pushed 2 bundles, 985.6 MB in 24 min 3 s; \
             its pushes waited 4 min 10 s to keep their pace"
    );
}

#[test]
fn test_a_run_whose_pushes_waited_under_a_second_does_not_say_so() {
    let outcome = Outcome {
        pushed: true,
        push_bytes: 604_200,
        push_time: Some(Duration::from_secs(95)),
        paced: Duration::from_millis(999),
        ..Outcome::default()
    };

    assert_eq!(
        describe(&outcome),
        "nothing changed; pushed 604.2 KB in 1 min 35 s"
    );
}

#[test]
fn test_a_catch_up_that_failed_says_how_many_bundles_landed_first() {
    let outcome = Outcome {
        push_bytes: 604_200,
        push_time: Some(Duration::from_secs(95)),
        pushes: 3,
        pushes_landed: 1,
        publish_error: Some("pushing: the remote end hung up unexpectedly".to_owned()),
        unreachable: true,
        ..Outcome::default()
    };

    assert_eq!(
        describe(&outcome),
        "nothing changed; push of 604.2 KB failed after 1 min 35 s \
             with 1 of 3 bundles landed: pushing: the remote end hung up unexpectedly"
    );
}

#[test]
fn test_a_run_whose_heavy_bundle_waits_says_what_went_up_and_what_waits() {
    let outcome = Outcome {
        push_bytes: 604_200,
        push_time: Some(Duration::from_secs(95)),
        pushes: 3,
        pushes_landed: 1,
        pieces_ahead: 59,
        pieces_landed_ahead: 12,
        waiting_for_away: Some(Waiting {
            bundles: 2,
            sign: Sign::Mark,
        }),
        runs_held: Some(Held { runs: 7, most: 24 }),
        ..Outcome::default()
    };

    assert_eq!(
        describe(&outcome),
        "nothing changed; pushed 1 of 3 bundles, 604.2 KB; 2 bundles wait until Joel is \
             away (a key or a touch just now), the first too heavy to go up while he is at \
             the machine, held 7 of at most 24 runs in a row; back-up --now sends them; \
             12 of 59 pieces landed ahead"
    );
}

#[test]
fn test_a_run_that_ends_waiting_for_joel_says_its_pushes_waited_with_no_time_beside_it() {
    let outcome = Outcome {
        paced: Duration::from_secs(40),
        pushes: 1,
        pieces_ahead: 59,
        pieces_landed_ahead: 3,
        waiting_for_away: Some(Waiting {
            bundles: 1,
            sign: Sign::Mark,
        }),
        ..Outcome::default()
    };

    assert_eq!(
        describe(&outcome),
        "nothing changed; 1 bundle waits until Joel is away (a key or a touch just now), \
             too heavy to go up while he is at the machine; back-up --now sends it; \
             its pushes waited 40 s to keep their pace; 3 of 59 pieces landed ahead"
    );
}

#[test]
fn test_a_run_that_only_waits_says_no_push_failed() {
    let outcome = Outcome {
        push_time: Some(Duration::from_secs(1)),
        pushes: 1,
        pieces_ahead: 59,
        waiting_for_away: Some(Waiting {
            bundles: 1,
            sign: Sign::CallUnsure,
        }),
        ..Outcome::default()
    };

    assert_eq!(
        describe(&outcome),
        "nothing changed; 1 bundle waits until Joel is away (the call program didn't \
             say), too heavy to go up while he is at the machine; back-up --now sends it; \
             0 of 59 pieces landed ahead"
    );
}

#[test]
fn test_a_long_chain_that_waits_to_start_again_says_how_long_it_is() {
    let outcome = Outcome {
        sealed: Some("bundles/000104.bundle.age".to_owned()),
        checkpoint_waits: Some(Waiting {
            bundles: 104,
            sign: Sign::Unread,
        }),
        pushed: true,
        ..Outcome::default()
    };

    assert_eq!(
        describe(&outcome),
        "nothing changed; sealed bundles/000104.bundle.age; the chain is 104 bundles long \
             and starts again once Joel is away (rhythm's minutes can't be read); pushed"
    );
}

#[test]
fn test_a_fail_safe_that_fires_says_so() {
    let longest = Outcome {
        sealed: Some("bundles/000001.bundle.age".to_owned()),
        chain_at_longest: Some(200),
        pushed: true,
        ..Outcome::default()
    };
    let waited = Outcome {
        sent_after_waiting: Some(Waited {
            runs: 24,
            sign: Sign::CallUnsure,
        }),
        pushed: true,
        ..Outcome::default()
    };

    assert_eq!(
        describe(&longest),
        "nothing changed; sealed bundles/000001.bundle.age; the chain reached its \
             longest, 200 bundles, and starts again whoever is at the machine; pushed"
    );
    assert_eq!(
        describe(&waited),
        "nothing changed; a heavy bundle waited 24 runs in a row for Joel to be away and \
             goes up with him at the machine (the call program didn't say); pushed"
    );
}

#[test]
fn test_weighs_bytes_as_a_person_reads_them() {
    assert_eq!(
        [747, 999_999, 1_000_000, 31_557_714, 2_100_000_000].map(weight),
        ["747 B", "999.9 KB", "1.0 MB", "31.5 MB", "2.1 GB"]
    );
}

#[test]
fn test_a_run_with_nothing_new_says_so() {
    assert_eq!(
        describe(&Outcome::default()),
        "nothing changed; nothing to push"
    );
}
