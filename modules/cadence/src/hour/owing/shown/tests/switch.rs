use super::*;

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
    assert!(
        ledger[0].shown.merged_at.is_some(),
        "a change marked merged doesn't wait on its switch"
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
        live_of(&ledger[1..]),
        Some(Live::Merged),
        "a line sharing the words wasn't marked merged"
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
    let text = "OWNER: Fixed: core #7196, and harness #12.";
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
            .is_some_and(|w| w.at == NOW + 4000),
        "the new reply wasn't heard: {:?}",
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
    let started = if last == Live::Merged {
        ledger[0].shown.merged_at.filter(|at| *at < NOW + 4000)
    } else {
        ledger[0].shown.merged_at.filter(|at| *at == NOW + 4000)
    };
    assert!(
        started.is_some(),
        "a new reply carried as merged from one judged {last:?} started the wait on a \
         switch from the wrong reply: {:?}",
        ledger[0].shown.merged_at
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

/// A change judged running while its line stays red never awaited a
/// switch, nor did a reply carried as merged and then judged running or
/// not merged, so a later fix its owner names, merged but not yet
/// switched, waits two days from its own reply rather than none.
#[test]
fn a_fix_named_after_one_that_ran_gets_its_own_wait() {
    for between in [None, Some(Live::Runs), Some(Live::No)] {
        a_fix_named_after_one_that_ran(between);
    }
}

fn a_fix_named_after_one_that_ran(between: Option<Live>) {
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
    let mut heard = vec![first];
    if let Some(live) = between {
        let middle = reply(NOW + LIVE_WITHIN, "core #7198");
        heard.push(middle);
        let _ = hear(&mut ledger, &questions, &heard, NOW + LIVE_WITHIN + 600);
        judge(&mut ledger, &judged("Fixed: core #7198.", live));
    }
    let later = NOW + 3 * LIVE_WITHIN;
    heard.push(reply(later, "core #7197"));
    let _ = hear(&mut ledger, &questions, &heard, later + 600);
    judge(&mut ledger, &judged("Fixed: core #7197.", Live::Merged));
    assert!(
        ledger[0].shown.awaits_switch(later + 3600)
            && !ledger[0].shown.awaits_switch(later + LIVE_WITHIN),
        "a fix named after one that ran, with {between:?} between, waited on its switch \
         from the wrong reply: {:?}",
        ledger[0].shown.merged_at
    );
}

/// A line waits on a switch only two days from the first change its run
/// named that merged, so a reply every day or so naming one more merged
/// change can't keep a red line from ever going late.
#[test]
fn a_later_reply_doesn_t_restart_the_wait_on_a_switch() {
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
    let later = NOW + LIVE_WITHIN - 3600;
    let second = reply(later, "core #7197");
    let _ = hear(&mut ledger, &questions, &[first, second], later + 600);
    judge(&mut ledger, &merged("Fixed: core #7197."));
    let past = NOW + 600 + LIVE_WITHIN;
    assert!(
        ledger[0].shown.awaits_switch(past - 1) && !ledger[0].shown.awaits_switch(past),
        "a later reply moved when the wait on a switch ends, or the first didn't start it"
    );
}
