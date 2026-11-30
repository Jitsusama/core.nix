use super::*;
use crate::hour::measures::Lives;

/// A line asked, whose owner's reply named a change judged merged, and
/// the mesh and state folder the hour hears it from.
fn named_and_merged() -> (Vec<Entry>, tempfile::TempDir, crate::mesh::Mesh) {
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[red("drift")], "2026-11-14", NOW);
    let dir = tempfile::tempdir().expect("a folder for the test");
    let mesh = crate::mesh::Mesh {
        root: dir.path().to_owned(),
    };
    std::fs::create_dir_all(dir.path().join("mesh-workflow/messages")).expect("the messages");
    let reply = message(
        NOW + 600,
        "OWNER",
        "CADENCE",
        Some(&questions[0].id),
        "OWNER: Fixed: core #7196.",
    );
    for sent in [&questions[0], &reply] {
        mesh.send(sent).expect("a message sent");
    }
    let _ = hear(&mut ledger, &questions, &[reply], NOW + 3600);
    let filed = start_of("2026-11-14");
    judge(
        &mut ledger,
        &BTreeMap::from([(("Fixed: core #7196.".to_owned(), filed), Live::Merged)]),
    );
    (ledger, dir, mesh)
}

fn live_of(ledger: &[Entry]) -> Option<Live> {
    match ledger[0].shown.word.as_ref().map(|w| &w.said) {
        Some(Said::Change { live, .. }) => Some(*live),
        _ => None,
    }
}

/// An hour that saw a reply's change merged, but couldn't read another
/// main it names, marks it merged, so a fall waits on its switch; one
/// already judged running stays so.
#[test]
fn a_change_seen_merged_beside_an_unread_main_is_merged_at_least() {
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[red("drift")], "2026-11-14", NOW);
    let text = "OWNER: Fixed: core #7196.";
    let reply = message(NOW + 600, "OWNER", "CADENCE", Some(&questions[0].id), text);
    let _ = hear(&mut ledger, &questions, &[reply], NOW + 3600);
    let said = ("Fixed: core #7196.".to_owned(), start_of("2026-11-14"));
    raise(&mut ledger, &BTreeSet::from([said.clone()]));
    assert_eq!(
        live_of(&ledger),
        Some(Live::Merged),
        "a change seen merged wasn't marked merged"
    );
    assert_eq!(
        ledger[0].shown.merged_at,
        Some(NOW + 600),
        "a change marked merged doesn't wait on its switch from its own reply"
    );
    judge(&mut ledger, &BTreeMap::from([(said.clone(), Live::Runs)]));
    // A line filed the same day, holding the same words not yet judged,
    // is lifted without lowering the one judged running.
    let mut sibling = ledger[0].clone();
    sibling.key = "hour:sibling".to_owned();
    if let Some(Word {
        said: Said::Change { live, .. },
        ..
    }) = sibling.shown.word.as_mut()
    {
        *live = Live::No;
    }
    ledger.push(sibling);
    raise(&mut ledger, &BTreeSet::from([said]));
    assert_eq!(
        live_of(&ledger),
        Some(Live::Runs),
        "a change judged running was lowered to merged"
    );
    assert_eq!(
        (live_of(&ledger[1..]), ledger[1].shown.merged_at),
        (Some(Live::Merged), Some(NOW + 600)),
        "a line sharing the words wasn't marked merged, waiting from its reply"
    );
}

/// Makes `repo` a history of one commit on main, which merges nothing.
fn a_history(repo: &std::path::Path) {
    std::fs::create_dir_all(repo).expect("a scratch history");
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["commit", "-q", "--allow-empty", "-m", "the root"][..],
    ] {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(repo)
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "here")
            .env("GIT_AUTHOR_EMAIL", "here@example.org")
            .env("GIT_COMMITTER_NAME", "here")
            .env("GIT_COMMITTER_EMAIL", "here@example.org")
            .output()
            .expect("git runs");
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

/// A switches journal that can't be read would read as no switch, so
/// every named fix would look not yet running: the hour judges none,
/// leaving each as it stood. One not there yet means no switch has run,
/// so the hour judges as usual, and a change its main never merged is no
/// fix.
#[test]
fn an_unread_switches_journal_leaves_each_named_fix_as_it_stood() {
    let (mut ledger, dir, mesh) = named_and_merged();
    let repo = dir.path().join("core");
    a_history(&repo);
    let checkouts = [format!("core={}", repo.display())];
    std::fs::create_dir_all(dir.path().join(crate::hour::SWITCHES)).expect("a folder in its place");
    let now = NOW + 7200;
    crate::hour::hear_fixes(&mesh, &mut ledger, dir.path(), dir.path(), &checkouts, now);
    assert_eq!(
        live_of(&ledger),
        Some(Live::Merged),
        "a named fix was judged in an hour whose switches journal couldn't be read"
    );
    std::fs::remove_dir(dir.path().join(crate::hour::SWITCHES)).expect("the folder gone");
    crate::hour::hear_fixes(&mesh, &mut ledger, dir.path(), dir.path(), &checkouts, now);
    assert_eq!(
        live_of(&ledger),
        Some(Live::No),
        "a named fix wasn't judged in an hour with no switches journal yet"
    );
}

/// A new reply heard in an hour that can't judge it keeps the last word's
/// merge, so a fall that hour still waits on the switch rather than losing
/// the owner's word, but never its running, which would close the line as
/// fixed on a change the hour never saw.
#[test]
fn a_new_reply_an_hour_can_t_judge_keeps_how_the_last_stood() {
    for last in [Live::Merged, Live::Runs] {
        a_new_reply_unjudged_after(last);
    }
}

fn a_new_reply_unjudged_after(last: Live) {
    let (mut ledger, dir, mesh) = named_and_merged();
    let filed = start_of("2026-11-14");
    // As a run whose word was first judged `last`, never merged before it.
    ledger[0].shown.merged_at = None;
    judge(
        &mut ledger,
        &BTreeMap::from([(("Fixed: core #7196.".to_owned(), filed), last)]),
    );
    let asked = ledger[0].asked[0].clone();
    // Only the unread journal leaves this reply unjudged: core's history
    // merges nothing, so an hour that judged it would find it not merged
    // (#7611's follow-up round, F288). It names a change of its own, so
    // its word is only what it carries from the last.
    let text = "OWNER: Fixed: core #7197.";
    let reply = message(NOW + 4000, "OWNER", "CADENCE", Some(&asked), text);
    mesh.send(&reply).expect("a message sent");
    let repo = dir.path().join("core");
    a_history(&repo);
    let checkouts = [format!("core={}", repo.display())];
    std::fs::create_dir_all(dir.path().join(crate::hour::SWITCHES)).expect("a folder in its place");
    crate::hour::hear_fixes(
        &mesh,
        &mut ledger,
        dir.path(),
        dir.path(),
        &checkouts,
        NOW + 7200,
    );
    assert!(
        ledger[0]
            .shown
            .word
            .as_ref()
            .is_some_and(|w| w.at == NOW + 4000
                && matches!(&w.said, Said::Change { text, .. } if text.contains("#7197"))),
        "the new reply wasn't heard, or the last one's text was kept: {:?}",
        ledger[0].shown.word
    );
    assert_eq!(
        live_of(&ledger),
        Some(Live::Merged),
        "a new reply in an hour that couldn't judge it, after one judged {last:?}, \
         lost the last one's merge or kept its running"
    );
    // The wait counts from the run's first reply that awaited a switch: the
    // last, if it was merged, else this one, which a running one never did.
    let started = Some(if last == Live::Merged {
        NOW + 600
    } else {
        NOW + 4000
    });
    assert_eq!(
        ledger[0].shown.merged_at, started,
        "a new reply carried as merged from one judged {last:?} started the wait on a \
         switch from the wrong reply"
    );
    let again = message(NOW + 8000, "OWNER", "CADENCE", Some(&asked), text);
    mesh.send(&again).expect("a message sent");
    crate::hour::hear_fixes(
        &mesh,
        &mut ledger,
        dir.path(),
        dir.path(),
        &checkouts,
        NOW + 10800,
    );
    assert_eq!(
        ledger[0].shown.merged_at, started,
        "a later reply carried as merged, after one judged {last:?}, restarted the wait \
         on a switch"
    );
}

/// A change judged running while its line stays red awaits no switch, nor
/// did a reply only carried as merged, so a later fix its owner names,
/// merged but not yet switched, waits two days from its own reply rather
/// than none; but a wait a merged word began outlasts a reply naming what
/// isn't merged, so such a reply can't restart it.
#[test]
fn a_fix_named_after_one_that_ran_gets_its_own_wait() {
    use Live::{Merged, No, Runs};
    for (steps, own) in [
        (&[(1, Runs)][..], true),
        (&[(1, Runs), (1, Runs)], true),
        (&[(1, Runs), (1, No)], true),
        (&[(1, Merged), (0, Runs)], true),
        (&[(1, Merged), (1, Runs)], true),
        (&[(1, Runs), (2, No)], true),
        (&[(1, Runs), (2, Runs)], true),
        (&[(1, Merged), (1, No)], false),
    ] {
        assert_eq!(
            waits_from_its_own(steps),
            own,
            "a fix named after {steps:?} waited on its switch from the wrong reply"
        );
    }
}

/// A reply carried as merged and passed over in the same hour began no
/// wait, so the newer one, judged merged, or seen merged beside an unread
/// main and so merged at least, waits from itself, and its wait is no
/// longer only carried.
#[test]
fn a_reply_passed_over_unjudged_begins_no_wait() {
    for lifted in [false, true] {
        assert_eq!(
            passed_over_then(lifted),
            (Some(NOW + LIVE_WITHIN + 60), false),
            "a reply carried and passed over unjudged began the wait on a switch, \
             or left it carried, the newer lifted: {lifted}"
        );
    }
}

/// Judges the newer reply as `live` hands the hour a judgement: wholly, or
/// as merged at least and nothing else.
fn passed_over_then(lifted: bool) -> (Option<i64>, bool) {
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[red("drift")], "2026-11-14", NOW);
    let filed = start_of("2026-11-14");
    let reply = |at: i64, change: &str| {
        message(
            at,
            "OWNER",
            "CADENCE",
            Some(&questions[0].id),
            &format!("OWNER: Fixed: {change}."),
        )
    };
    let first = reply(NOW + 600, "core #7196");
    let _ = hear(
        &mut ledger,
        &questions,
        std::slice::from_ref(&first),
        NOW + 3600,
    );
    let ran = BTreeMap::from([(("Fixed: core #7196.".to_owned(), filed), Live::Runs)]);
    judge(&mut ledger, &ran);
    let newer = NOW + LIVE_WITHIN;
    let heard = [
        first,
        reply(newer, "core #7197"),
        reply(newer + 60, "core #7198"),
    ];
    let _ = hear(&mut ledger, &questions, &heard, newer + 600);
    let text = "Fixed: core #7198.".to_owned();
    let key = (text, filed);
    let lives = if lifted {
        Lives {
            judged: BTreeMap::new(),
            merged_at_least: BTreeSet::from([key]),
        }
    } else {
        Lives {
            judged: BTreeMap::from([(key, Live::Merged)]),
            merged_at_least: BTreeSet::new(),
        }
    };
    judge(&mut ledger, &lives.judged);
    raise(&mut ledger, &lives.merged_at_least);
    (ledger[0].shown.merged_at, ledger[0].shown.merged_carried)
}

/// A ledger kept before the switch wait was stamped holds a word judged
/// merged without a stamp, whose wait began at the word, so a reply heard
/// after it and judged not merged can't restart it.
#[test]
fn a_merged_word_kept_unstamped_keeps_its_wait() {
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[red("drift")], "2026-11-14", NOW);
    let filed = start_of("2026-11-14");
    let reply = |at: i64, change: &str| {
        message(
            at,
            "OWNER",
            "CADENCE",
            Some(&questions[0].id),
            &format!("OWNER: Fixed: {change}."),
        )
    };
    let first = reply(NOW + 600, "core #7196");
    let _ = hear(
        &mut ledger,
        &questions,
        std::slice::from_ref(&first),
        NOW + 3600,
    );
    let merged = BTreeMap::from([(("Fixed: core #7196.".to_owned(), filed), Live::Merged)]);
    judge(&mut ledger, &merged);
    ledger[0].shown.merged_at = None;
    let heard = [first, reply(NOW + 7200, "core #7197")];
    let _ = hear(&mut ledger, &questions, &heard, NOW + 7800);
    let unmerged = BTreeMap::from([(("Fixed: core #7197.".to_owned(), filed), Live::No)]);
    judge(&mut ledger, &unmerged);
    assert_eq!(
        (ledger[0].shown.merged_at, ledger[0].shown.merged_carried),
        (Some(NOW + 600), false),
        "a merged word kept without a stamp lost its wait to the reply after it"
    );
}

/// Hears each step's count of new replies, two days after the last step,
/// in one pass, and judges only the newest as the step says; then a fix
/// named after them is judged merged, and this says whether it waits on
/// its switch two days from its own reply.
fn waits_from_its_own(steps: &[(usize, Live)]) -> bool {
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[red("drift")], "2026-11-14", NOW);
    let filed = start_of("2026-11-14");
    let reply = |at: i64, change: &str| {
        message(
            at,
            "OWNER",
            "CADENCE",
            Some(&questions[0].id),
            &format!("OWNER: Fixed: {change}."),
        )
    };
    let judged =
        |change: usize, live| BTreeMap::from([((format!("Fixed: core #{change}."), filed), live)]);
    let mut heard = Vec::new();
    let mut newest = 0;
    let mut at = NOW;
    for (step, (count, live)) in steps.iter().enumerate() {
        at = NOW + 600 + i64::try_from(step).expect("a few steps") * LIVE_WITHIN;
        for one in 0..*count {
            newest = 7100 + heard.len();
            let sent = at + i64::try_from(one).expect("a few replies") * 60;
            heard.push(reply(sent, &format!("core #{newest}")));
        }
        let _ = hear(&mut ledger, &questions, &heard, at + 3600);
        judge(&mut ledger, &judged(newest, *live));
    }
    let later = at + LIVE_WITHIN;
    heard.push(reply(later, "core #7199"));
    let _ = hear(&mut ledger, &questions, &heard, later + 600);
    judge(&mut ledger, &judged(7199, Live::Merged));
    ledger[0].shown.awaits_switch(later + 3600)
        && !ledger[0].shown.awaits_switch(later + LIVE_WITHIN)
}

/// A line waits on a switch only two days from the first change its run
/// named that merged, so a reply every day or so naming one more merged
/// change, or saying between them that none was needed, can't keep a red
/// line from ever going late (#7611's tenth round, F283).
#[test]
fn a_later_reply_doesn_t_restart_the_wait_on_a_switch() {
    for unneeded_between in [false, true] {
        assert!(
            ends_from_the_first(unneeded_between),
            "a later reply moved when the wait on a switch ends, or the first didn't start \
             it, a reply needing no fix between: {unneeded_between}"
        );
    }
}

fn ends_from_the_first(unneeded_between: bool) -> bool {
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[red("drift")], "2026-11-14", NOW);
    let filed = start_of("2026-11-14");
    let reply = |at: i64, change: &str| {
        message(
            at,
            "OWNER",
            "CADENCE",
            Some(&questions[0].id),
            &format!("OWNER: Fixed: {change}."),
        )
    };
    let merged = |text: &str| BTreeMap::from([((text.to_owned(), filed), Live::Merged)]);
    let first = reply(NOW + 600, "core #7196");
    let _ = hear(
        &mut ledger,
        &questions,
        std::slice::from_ref(&first),
        NOW + 3600,
    );
    judge(&mut ledger, &merged("Fixed: core #7196."));
    let mut heard = vec![first];
    if unneeded_between {
        let unneeded = "OWNER: None: it fixed itself.";
        heard.push(message(
            NOW + 7200,
            "OWNER",
            "CADENCE",
            Some(&questions[0].id),
            unneeded,
        ));
        let _ = hear(&mut ledger, &questions, &heard, NOW + 7800);
        assert_eq!(
            ledger[0].shown.word.as_ref().map(|w| (&w.said, w.at)),
            Some((&Said::Unneeded("it fixed itself.".to_owned()), NOW + 7200)),
            "a reply needing no fix, between two naming one, went unheard"
        );
    }
    let later = NOW + LIVE_WITHIN - 3600;
    heard.push(reply(later, "core #7197"));
    let _ = hear(&mut ledger, &questions, &heard, later + 600);
    judge(&mut ledger, &merged("Fixed: core #7197."));
    let past = NOW + 600 + LIVE_WITHIN;
    ledger[0].shown.awaits_switch(past - 1) && !ledger[0].shown.awaits_switch(past)
}

/// A wait only carried, from a word no hour saw merged, ends when the word
/// is judged not merged, rather than waiting for `merged_from` to give it
/// way, so the ledger keeps no stamp its word never earned (#7611's
/// tenth round, F282). Nothing reads that stamp today; this pins the
/// ledger's state, not a behaviour.
#[test]
fn a_carried_wait_judged_unmerged_ends() {
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[red("drift")], "2026-11-14", NOW);
    let filed = start_of("2026-11-14");
    let reply = |at: i64, change: &str| {
        message(
            at,
            "OWNER",
            "CADENCE",
            Some(&questions[0].id),
            &format!("OWNER: Fixed: {change}."),
        )
    };
    let judged = |text: &str, live| BTreeMap::from([((text.to_owned(), filed), live)]);
    let first = reply(NOW + 600, "core #7196");
    let _ = hear(
        &mut ledger,
        &questions,
        std::slice::from_ref(&first),
        NOW + 3600,
    );
    judge(&mut ledger, &judged("Fixed: core #7196.", Live::Runs));
    let heard = [first, reply(NOW + 7200, "core #7197")];
    let _ = hear(&mut ledger, &questions, &heard, NOW + 7800);
    let carried = (ledger[0].shown.merged_at, ledger[0].shown.merged_carried);
    judge(&mut ledger, &judged("Fixed: core #7197.", Live::No));
    assert_eq!(
        (
            carried,
            (ledger[0].shown.merged_at, ledger[0].shown.merged_carried)
        ),
        ((Some(NOW + 7200), true), (None, false)),
        "a carried wait wasn't begun at its reply, or outlived its judgement as not merged"
    );
}
