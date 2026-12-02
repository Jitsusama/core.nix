use super::*;

/// A fall while the change its owner named has merged but doesn't run here
/// yet can't disprove that fix, so the line keeps its word and its filing,
/// and closes fixed once the change runs and the figure is back. Before,
/// the fall dropped the word, and the reopen dated the line afresh, so the
/// same reply then judged the change as merged before the line was filed.
#[test]
fn a_fall_while_its_named_change_waits_on_a_switch_keeps_its_word() {
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[red("drift")], "2026-11-14", NOW);
    let reply = message(
        NOW + 600,
        "OWNER",
        "CADENCE",
        Some(&questions[0].id),
        "OWNER: Fixed: core #7196, which stops it.",
    );
    let _ = hear(&mut ledger, &questions, &[reply], NOW + 3600);
    let said = "Fixed: core #7196, which stops it.".to_owned();
    let filed = start_of("2026-11-14");
    let live = |live: Live| BTreeMap::from([((said.clone(), filed), live)]);
    judge(&mut ledger, &live(Live::Merged));
    file(&mut ledger, &[back("drift")], "2026-11-14", NOW + 3600);
    let told = file(&mut ledger, &[red("drift")], "2026-11-14", NOW + 7200);
    assert_eq!(
        (
            ledger.len(),
            ledger[0].open,
            ledger[0].back.as_deref(),
            ledger[0].shown.ended,
            ledger[0].reopened,
            told.len(),
        ),
        (1, true, None, None, 0, 0),
        "a fall while its named change waited on a switch ended or reopened its line, \
         or asked its owner again"
    );
    assert_eq!(
        changes(&ledger),
        [(said.clone(), filed)],
        "a fall while its named change waited on a switch dropped its word or its filing"
    );
    judge(&mut ledger, &live(Live::Runs));
    file(&mut ledger, &[back("drift")], "2026-11-14", NOW + 10_800);
    assert_eq!(
        (ledger[0].open, ledger[0].shown.ended.map(|e| e.how)),
        (false, Some(How::Fixed)),
        "a line whose named change came to run here after a fall didn't close as fixed"
    );
}

/// Once the change has had its two days to go live, the word no longer
/// holds the line, so a fall ends its run and drops the word as any other,
/// and the same hour reopens it, counted.
#[test]
fn a_fall_once_its_named_change_had_its_two_days_still_drops_its_word() {
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[red("drift")], "2026-11-14", NOW);
    let reply = message(
        NOW + 600,
        "OWNER",
        "CADENCE",
        Some(&questions[0].id),
        "OWNER: Fixed: core #7196.",
    );
    let _ = hear(&mut ledger, &questions, &[reply], NOW + 3600);
    let filed = start_of("2026-11-14");
    judge(
        &mut ledger,
        &BTreeMap::from([(("Fixed: core #7196.".to_owned(), filed), Live::Merged)]),
    );
    file(&mut ledger, &[back("drift")], "2026-11-14", NOW + 3600);
    let late = NOW + 600 + LIVE_WITHIN;
    file(&mut ledger, &[red("drift")], "2026-11-16", late);
    assert_eq!(
        (
            ledger[0].open,
            ledger[0].reopened,
            ledger[0].shown.word.is_none()
        ),
        (true, 1, true),
        "a fall after its named change's two days kept the word or didn't reopen its line"
    );
}

/// A fall disproves the fix named while back, so a line kept open unfiled
/// drops it, as one filed again does, though it keeps its questions: the
/// next hour back in finds no fix shown and closes nothing. A merged change
/// within its two days awaits a switch, so a fall then disproves nothing,
/// and the line keeps its word and its wait until the two days are out.
#[test]
fn a_fall_kept_unfiled_drops_a_disproved_fix_and_keeps_one_awaiting_a_switch() {
    for wait in [None, Some(false), Some(true)] {
        a_fall_kept_unfiled_from(wait);
    }
}

/// A fall kept unfiled on a line whose fix holds `wait`. `wait` is none
/// for a fix said with `cadence owe --done`, which holds no wait, so a word
/// the fall failed to drop would close the line back in, and that fall
/// comes within the two days. Otherwise it says whether a merged change's
/// wait was carried, and a fall within the two days keeps the wait while
/// one after them ends it.
fn a_fall_kept_unfiled_from(wait: Option<bool>) {
    let pains = |past: f64| measure("pains-open", Class::Pains, past, Some(0.0));
    let mut ledger = Vec::new();
    file_and_ask(&mut ledger, &[pains(2.0)], "2026-11-14", NOW);
    file(&mut ledger, &[pains(0.0)], "2026-11-14", NOW + 3600);
    let carried = wait.unwrap_or(false);
    let (said, fell, day) = if wait.is_none() {
        (Said::Fix("core #7196".to_owned()), NOW + 7200, "2026-11-14")
    } else {
        // Only a reply naming a merged change begins a wait, as one
        // carried from an earlier reply has.
        let said = Said::Change {
            text: "core #7196".to_owned(),
            live: Live::Merged,
        };
        (said, NOW + 5400 + LIVE_WITHIN, "2026-11-16")
    };
    ledger[0].shown.word = Some(Word {
        said,
        at: NOW + 5400,
    });
    if wait.is_some() {
        // A run's wait, which a fall once its two days are out ends with
        // the run, so the owner's next merged fix waits on its switch from
        // its own reply (#7611's tenth round, F277). A firm one, seen
        // merged, shows the fall ends the wait; a carried one, that it ends
        // its being carried too.
        ledger[0].shown.merged_at = Some(NOW + 5400);
        ledger[0].shown.merged_carried = carried;
        // While the change may still be switched in, a fall says nothing
        // of it: the line is red again, not back, and keeps its word and
        // its wait, carried or not.
        let mut waiting = ledger.clone();
        file(
            &mut waiting,
            &[pains(2.0), red("drift")],
            "2026-11-14",
            NOW + 7200,
        );
        let kept = &waiting[0].shown;
        assert_eq!(
            (
                waiting[0].open,
                kept.red_at,
                waiting[0].back.is_none(),
                kept.word.is_some(),
                kept.merged_at,
                kept.merged_carried
            ),
            (
                true,
                Some(NOW + 7200),
                true,
                true,
                Some(NOW + 5400),
                carried
            ),
            "a fall while its change awaited a switch closed the line, left it unred or \
             back, or dropped its word or wait, carried: {carried}"
        );
        // Nor is it a fall of the run, which a later reply is heard after.
        assert_eq!(
            (kept.fell_at, kept.ended.is_none()),
            (None, true),
            "a fall while its change awaited a switch was kept as the run's fall or \
             ended its run, carried: {carried}"
        );
    }
    file(&mut ledger, &[pains(2.0), red("drift")], day, fell);
    let shown = &ledger[0].shown;
    assert_eq!(
        (
            shown.word.is_none(),
            shown.merged_at,
            shown.merged_carried,
            ledger[0].asked.len()
        ),
        (true, None, false, 1),
        "a fall kept unfiled kept the word it disproved or its wait, wait: {wait:?}, \
         or lost its question"
    );
    file(&mut ledger, &[pains(0.0), back("drift")], day, fell + 3600);
    assert_eq!(
        (ledger[0].open, ledger[0].shown.ended),
        (true, None),
        "a pain back in closed on the fix its fall disproved, wait: {wait:?}"
    );
}
