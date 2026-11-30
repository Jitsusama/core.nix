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
