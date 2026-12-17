//! A cell nobody leads is told of to the cell that asked for its hypha,
//! where its README names one, and only of an ask it left unanswered at
//! two hours idle; where it names none, nobody is told.

use super::*;

/// The step each cell here names.
const STEP: &str = "Merge #12";

/// What a wake says of who hears next, to one whose hypha names CGFUHT.
const HEARS: &str = "CGFUHT, which asked for its hypha, hears of it if this is unanswered at two \
                     hours idle.";

/// One nobody leads or drives, naming a step, its last turn ended at
/// `since`, whose hypha's README names `asker`.
fn cell(since: i64, asker: Option<&str>) -> Quiet {
    Quiet {
        next: Some(STEP.into()),
        driven: Some(false),
        asker: asker.map(str::to_owned),
        ..unled(since)
    }
}

/// Whom each of `tells` goes to, and whether it is a wake.
fn heard(tells: &[Tell]) -> Vec<(&str, bool)> {
    tells
        .iter()
        .map(|tell| (tell.to.as_str(), tell.wakes))
        .collect()
}

#[test]
fn an_ask_unanswered_at_two_hours_is_told_to_the_hyphas_asker_once() {
    let since = NOW - WAKE_AFTER;
    let s = cell(since, Some("CGFUHT"));
    let mut told = Told::default();
    let wake = due(std::slice::from_ref(&s), &mut told, NOW, clock);
    assert_eq!(heard(&wake), [("8C7D8C31", true)], "it wasn't asked itself");
    assert!(
        wake[0].text.ends_with(HEARS),
        "its wake doesn't say its hypha's asker hears next: {}",
        wake[0].text
    );
    let short = ticks(&mut told, std::slice::from_ref(&s), &[since + IDLE_FOR - 1]);
    assert!(
        short.is_empty(),
        "a second short of two hours idle, someone was told: {short:?}"
    );
    let at_two = ticks(&mut told, std::slice::from_ref(&s), &[since + IDLE_FOR]);
    assert_eq!(
        heard(&at_two),
        [("CGFUHT", false)],
        "two hours idle, its ask unanswered, its hypha's asker wasn't the one told"
    );
    assert_eq!(
        at_two[0].text,
        "8C7D8C31 on QEST-1 has sat idle 2 h 00 min: its last turn ended at t98800 (session \
         s-1). It was asked at t100000 to take up its next step, and has taken no turn since. \
         No orchestrator leads it, and its hypha's README names you as its asker: give it its \
         next piece, or tell it its work is done."
    );
    let after: Vec<i64> = (1..=24).map(|tick| since + IDLE_FOR + tick * 300).collect();
    let again = ticks(&mut told, std::slice::from_ref(&s), &after);
    assert!(
        again.is_empty(),
        "its asker was told twice of one spell, or it was asked again: {again:?}"
    );
}

#[test]
fn where_the_readme_names_no_asker_or_the_cell_itself_nobody_is_told() {
    for (asker, why) in [
        (None, "naming no asker"),
        (Some("8C7D8C31"), "naming the cell itself"),
        (Some("8c7d8c31"), "naming the cell itself in small letters"),
    ] {
        let since = NOW - WAKE_AFTER;
        let s = cell(since, asker);
        let mut told = Told::default();
        let wake = due(std::slice::from_ref(&s), &mut told, NOW, clock);
        assert!(
            heard(&wake) == [("8C7D8C31", true)] && wake[0].text.ends_with(UNLED_HEARS),
            "{why}, it wasn't asked itself, or was promised a line: {wake:?}"
        );
        let ats: Vec<i64> = (0..=24).map(|tick| since + IDLE_FOR + tick * 300).collect();
        let later = ticks(&mut told, &[s], &ats);
        assert!(later.is_empty(), "{why}, someone was told of it: {later:?}");
    }
}

#[test]
fn a_cell_that_took_a_turn_since_its_ask_is_told_of_to_nobody() {
    let mut told = Told::default();
    let asked = cell(NOW - WAKE_AFTER, Some("CGFUHT"));
    let wake = due(&[asked], &mut told, NOW, clock);
    assert_eq!(heard(&wake), [("8C7D8C31", true)], "it wasn't asked");
    // Its answer ended two minutes on, and it sits with the same step.
    let answered = cell(NOW + 120, Some("CGFUHT"));
    let ats: Vec<i64> = (0..=24)
        .map(|tick| NOW + 120 + IDLE_FOR + tick * 300)
        .collect();
    let later = ticks(&mut told, &[answered], &ats);
    assert!(
        later.is_empty(),
        "its asker was told of an ask it answered, or it was asked again of its step: {later:?}"
    );
}

#[test]
fn a_cell_parked_or_at_work_since_its_ask_is_told_of_to_nobody() {
    // Asked, it said nothing was its to do and stopped, and the harness
    // parked it, its last turn the one before its ask; or it is in a
    // turn its presence dates no end of yet.
    let cases: [(&str, Change); 2] = [
        ("one parked", |s| s.listening = false),
        ("one in a turn", |s| {
            s.listening = false;
            s.busy = true;
        }),
    ];
    for (which, change) in cases {
        let since = NOW - WAKE_AFTER;
        let mut told = Told::default();
        let wake = due(&[cell(since, Some("CGFUHT"))], &mut told, NOW, clock);
        assert_eq!(heard(&wake), [("8C7D8C31", true)], "it wasn't asked");
        let mut s = cell(since, Some("CGFUHT"));
        change(&mut s);
        let ats: Vec<i64> = (0..=12).map(|tick| since + IDLE_FOR + tick * 300).collect();
        let later = ticks(&mut told, &[s], &ats);
        assert!(
            later.is_empty(),
            "{which} since its ask was told of to its asker as idle: {later:?}"
        );
    }
}

#[test]
fn one_first_seen_past_two_hours_is_asked_first_and_told_of_twenty_minutes_on() {
    let since = NOW - 3 * 3600;
    let s = cell(since, Some("CGFUHT"));
    let mut told = Told::default();
    let first = due(std::slice::from_ref(&s), &mut told, NOW, clock);
    assert_eq!(
        heard(&first),
        [("8C7D8C31", true)],
        "first seen three hours idle, it wasn't asked before its asker was told"
    );
    let short = ticks(&mut told, std::slice::from_ref(&s), &[NOW + WAKE_AFTER - 1]);
    assert!(
        short.is_empty(),
        "its asker was told before its ask had twenty minutes to take: {short:?}"
    );
    let on = ticks(&mut told, std::slice::from_ref(&s), &[NOW + WAKE_AFTER]);
    assert_eq!(
        heard(&on),
        [("CGFUHT", false)],
        "twenty minutes past its ask, unanswered, its asker wasn't told"
    );
}

#[test]
fn a_cell_spared_its_ask_is_told_of_to_no_asker() {
    // One with work of its own out is asked an hour into its spell; one
    // whose strip names a wait, two hours from that line. Neither was
    // asked at two hours idle, so neither left an ask unanswered.
    let since = NOW - IDLE_FOR;
    let waiting = Quiet {
        waits: Some(NOW - 60),
        ..cell(since, Some("CGFUHT"))
    };
    let tells = due(&[waiting], &mut Told::default(), NOW, clock);
    assert!(
        tells.is_empty(),
        "one whose wait holds, never asked, was told of to its asker: {tells:?}"
    );
    let detached = Quiet {
        spared: true,
        ..cell(since, Some("CGFUHT"))
    };
    let tells = due(&[detached], &mut Told::default(), NOW, clock);
    assert!(
        tells.is_empty(),
        "one spared its wake, never asked, was told of to its asker: {tells:?}"
    );
}

#[test]
fn an_orchestrators_cell_is_told_of_to_its_orchestrator_whatever_asker_is_named() {
    let since = NOW - WAKE_AFTER;
    let s = Quiet {
        next: Some(STEP.into()),
        asker: Some("CGFUHT".into()),
        ..quiet(WAKE_AFTER)
    };
    let mut told = Told::default();
    let wake = due(std::slice::from_ref(&s), &mut told, NOW, clock);
    assert!(
        heard(&wake) == [("8C7D8C31", true)]
            && wake[0].text.contains("VP50PC")
            && !wake[0].text.contains("CGFUHT, which asked"),
        "its wake doesn't name its orchestrator, or names its hypha's asker: {wake:?}"
    );
    let at_two = ticks(&mut told, &[s], &[since + IDLE_FOR]);
    assert_eq!(
        heard(&at_two),
        [("VP50PC", false)],
        "two hours idle, its orchestrator wasn't the one told"
    );
    assert!(
        at_two[0]
            .text
            .ends_with("Give it its next piece, or park it if it has none."),
        "its orchestrator was told in an asker's words: {}",
        at_two[0].text
    );
}

#[test]
fn every_wake_opens_with_the_session_it_asks_as_the_hour_reads_it() {
    let stepless = |s: Quiet| Quiet {
        next: None,
        stepless: true,
        ..s
    };
    let by_hand = Quiet {
        driven: None,
        ..cell(NOW - UNLED_AFTER, None)
    };
    for (which, s) in [
        (
            "one an orchestrator leads, naming a step",
            with_next(WAKE_AFTER),
        ),
        (
            "one an orchestrator leads, naming none",
            stepless(quiet(WAKE_AFTER)),
        ),
        (
            "one nobody leads, naming a step",
            cell(NOW - WAKE_AFTER, None),
        ),
        (
            "one nobody leads, naming none",
            stepless(cell(NOW - WAKE_AFTER, None)),
        ),
        ("one a person drives by hand", by_hand),
        (
            "one whose hypha names an asker",
            cell(NOW - WAKE_AFTER, Some("CGFUHT")),
        ),
    ] {
        let tells = due(&[s], &mut Told::default(), NOW, clock);
        assert!(
            tells.len() == 1 && tells[0].wakes,
            "{which} wasn't asked: {tells:?}"
        );
        assert_eq!(
            asked(&tells[0].text),
            Some("8C7D8C31"),
            "the wake to {which} isn't read as an ask of its session: {}",
            tells[0].text
        );
    }
    for (which, text) in [
        ("no words", String::new()),
        (
            "a lead's line",
            "8C7D8C31 on QEST-1 has sat idle 2 h 00 min: its last turn ended at t98800".to_owned(),
        ),
        (
            "a wake quoted in another line",
            "As it was asked: 8C7D8C31: this session has sat idle 0 h 20 min".to_owned(),
        ),
        (
            "a wake's words after no address",
            ": this session has sat idle 0 h 20 min".to_owned(),
        ),
    ] {
        assert_eq!(asked(&text), None, "{which} was read as an ask");
    }
}
