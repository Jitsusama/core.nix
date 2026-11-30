use super::*;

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
