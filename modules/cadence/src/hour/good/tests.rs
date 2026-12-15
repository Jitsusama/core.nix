use super::*;
use crate::hour::measures;
use jiff::tz::TimeZone;

const NOW: i64 = 1_795_600_000;

const fn falling_hour(at: i64, red: usize) -> super::super::falling::Hour {
    super::super::falling::Hour {
        at,
        red,
        unjudged: 0,
        seen: 0,
    }
}

/// The crowded machines, in an hour that read a realm's machines and
/// its sessions and found none over its room: judged, so its line in
/// good.md is held to its target (round 000403, F7).
fn crowded_hour() -> Measure {
    let machines = serde_json::json!({"Ok": {"Machines": [
        {"name": "here", "state": "ready", "holds": 0,
         "room": {"over": [], "takes": {"builds": 4}}},
    ]}});
    let sessions = serde_json::json!({"Ok": {"Sessions": []}});
    let hosts = measures::Hosts {
        here: "here",
        started: Some(&[]),
        now: NOW,
    };
    let read = measures::crowded(
        &[machines.to_string()],
        &[("work".to_owned(), sessions.to_string())],
        &hosts,
        "OWNER",
    );
    assert_eq!(
        read.target,
        Some(0.0),
        "the crowded machines weren't judged"
    );
    read
}

/// World cells here while a World node is live, which once judged them.
fn world_here() -> Measure {
    let machines = serde_json::json!({"Ok": {"Machines": [
        {"name": "world", "state": "ready", "declared": {"costs_money": true}},
    ]}});
    let sessions = serde_json::json!({"Ok": {"Sessions": []}});
    measures::world_here(
        &[("work".to_owned(), sessions.to_string())],
        &[machines.to_string()],
        "here",
    )
}

/// The heavy runs started here, in an hour that judged a record with
/// none in it.
fn heavy_runs() -> Measure {
    let window = measures::heavy::Window {
        through: Some(NOW - 3600),
        read: NOW,
    };
    measures::heavy::heavy(Some(""), &[], window, &TimeZone::UTC, "OWNER").measure
}

/// spend-watch's three measures judged, of a collection whose rent is
/// read and was listed a minute before, under a watch that beats, so
/// the targets they really carry are held to good.md and not only
/// their keys (round 000526, F7).
fn of_spend_watch() -> Vec<Measure> {
    let listed = jiff::Timestamp::from_second(NOW - 60).expect("a time");
    let rent = serde_json::json!({
        "rate": null, "hours": vec![0.0; 20], "seen": listed.to_string(),
    });
    let collection = serde_json::json!({"findings": [], "rent": rent}).to_string();
    let status = serde_json::json!({"v": 1, "heartbeat": NOW - 30}).to_string();
    let (collection, status) = (Some(collection.as_str()), Some(status.as_str()));
    let mut judged = vec![
        measures::unbilled::unbilled(collection, status, NOW, "OWNER"),
        measures::unresolved::unresolved(collection, status, NOW, "OWNER"),
    ];
    judged.extend(measures::listed::listed(collection, status, NOW, "OWNER"));
    assert!(
        judged.len() == 3 && judged.iter().all(|m| m.target.is_some()),
        "spend-watch's three measures weren't each made and judged: {judged:?}"
    );
    judged
}

/// A measure the hour would show under `key`, held to `target`.
fn held(key: &str, target: Option<f64>) -> Measure {
    Measure {
        key: key.to_owned(),
        class: Class::Cells,
        says: key.to_owned(),
        now: 0.0,
        target,
        owner: "OWNER".to_owned(),
        behind: Vec::new(),
    }
}

#[test]
fn the_page_gives_each_measure_a_target_a_line_of_joels_and_its_cost() {
    let faults = unsaid(&sections(PAGE));
    assert!(
        faults.is_empty(),
        "the definition of good says too little: {faults:?}"
    );
}

/// Those read from a machine's records, under the keys and targets the
/// hour gives them, each target read where the hour holds it; a family's
/// by one of its keys.
const AT_MOST: &[(&str, f64)] = &[
    ("misses", 0.0),
    (measures::UNTESTED, 0.0),
    (measures::FINDINGS, 0.0),
    ("broken", 0.0),
    (measures::locked::KEY, measures::locked::AT_MOST_MIN),
    (measures::apps::UNREAD, measures::apps::LOST),
    (
        measures::apps::timer::KEY,
        measures::apps::timer::AT_MOST_MIN,
    ),
    (measures::load::SLOWED, measures::load::SLOWED_TARGET),
    (measures::load::HELD, measures::load::HELD_TARGET),
    (measures::load::DRIVE, measures::load::DRIVE_TARGET),
    (measures::wifi::best::KEY, measures::wifi::best::TARGET),
    (measures::wear::WORN, measures::wear::WORN_TARGET),
    (measures::wear::WRITTEN, measures::wear::WRITTEN_TARGET),
    ("reports-unasked", 0.0),
    ("map-cells", 0.0),
    (measures::uncarried::UNREAD, 0.0),
    (measures::to_see::named::FILE_UNREAD, 0.0),
    ("cells-idle", 0.0),
    ("cells-parked-done", 0.0),
    ("quests-without-cells", 0.0),
    ("quests-cells-ended", 0.0),
    ("quests-parked-past-start", 0.0),
    (measures::rounds::KEY, measures::rounds::TARGET),
    ("rounds-past-five-fixed-nothing:#6372", 5.0),
    ("merge-to-on", 18.0),
    (measures::HELD_BY_A_HOLD, 18.0),
    ("commit-to-merge", 20.0),
    ("apps:launcher-open", 50.0),
    ("clean:core:long-files", 0.0),
    (measures::CLEAN_OLD, measures::CLEAN_OLD_DAYS),
    (measures::CLEAN_LEFT_OUT, measures::CLEAN_LEFT_OUT_MOST),
];

/// The test call's timer as it reads while it runs, so the target it
/// really carries is held to good.md.
fn timer_running() -> Option<Measure> {
    measures::apps::timer::timer("LoadState=loaded\nActiveState=active\n", "", NOW)
}

/// Both of the drives' measures judged, so the targets they really carry
/// are held to good.md, not only their keys.
fn judged_drives() -> Vec<Measure> {
    let drive = measures::wear::Drive {
        serial: "SERIAL-ONE".to_owned(),
        worn: 10.0,
        written: 2,
        updated: NOW,
    };
    let day_ago = format!(
        "{{\"at\":{},\"written\":{{\"SERIAL-ONE\":1}}}}\n",
        NOW - 86_400
    );
    let (drives, _) = measures::wear::judged(Some(&[drive]), &day_ago, NOW);
    assert!(
        drives.iter().all(|m| m.target.is_some()),
        "the drives' measures weren't judged: {drives:?}"
    );
    drives.into()
}

#[test]
fn every_measure_the_hour_shows_has_a_line_that_holds_it_to_its_target() {
    let mut shown = vec![
        measures::undated(Some("[]"), "2026-11-24", "OWNER"),
        measures::reverts("", NOW, "OWNER"),
        crowded_hour(),
        measures::pains(None, NOW, "OWNER"),
        measures::wifi::video(None, &TimeZone::UTC),
        measures::carried(&[], &[], "here"),
        world_here(),
        heavy_runs(),
        measures::mapped(None, "", "OWNER"),
        measures::cited::unread(""),
        measures::ruled::unsourced(&[], NOW),
        measures::cited::answered::answered(&[], &[], "OWNER"),
        measures::to_see::tests::ruled(&[], "OWNER"),
        measures::to_see::didnt_say(&[], "OWNER"),
        measures::to_see::named::in_a_row(&[], "OWNER", &measures::to_see::named::Named::default()),
        super::super::falling::falling(&[], falling_hour(NOW, 0)),
        super::super::falling::falling(&[falling_hour(NOW - 7 * 86_400, 3)], falling_hour(NOW, 0)),
        super::super::stuck::a_week(
            &super::super::card::Kept {
                out_from: Some(NOW - 8 * 86_400),
                ..super::super::card::Kept::default()
            },
            &[],
            NOW,
            &TimeZone::UTC,
        ),
    ];
    shown.extend(of_spend_watch());
    shown.extend(measures::apps::apps(None, NOW));
    shown.extend(timer_running());
    shown.extend(measures::load::load("", NOW));
    shown.extend(judged_drives());
    // Each of the relay's four judged, the share between two tallies.
    shown.extend(measures::way_out::relay::relay(Some(
        "model-relay: 10 asked, 0 refused, 0 failed\nmodel-relay: 19 asked, 0 refused, 0 failed",
    )));
    // The calls judged with one call in the hour, and a path of three samples.
    let call = measures::way_out::calls::Turn {
        at_ms: NOW * 1000 - 60_000,
        error: None,
    };
    shown.extend(measures::way_out::calls::calls(Some(&[call]), NOW));
    let sample = |ago: i64| {
        serde_json::json!({"at": NOW - ago, "origin": "forge.example", "tls_s": 0.25}).to_string()
    };
    let samples = [sample(60), sample(660), sample(1260)].join("\n");
    shown.extend(measures::way_out::path::path(
        &samples,
        &["forge.example".to_owned()],
        NOW,
    ));
    // The site judged on three samples of the three watches its page waits
    // on, since one left out counts as the whole wait.
    let live = |ago: i64| {
        let kinds = serde_json::json!({"cell": 0.4, "machine": 0.4, "tie": 0.5});
        serde_json::json!({"at": NOW - ago, "kinds": kinds}).to_string()
    };
    let site_lines = [live(60), live(660), live(1260)].join("\n");
    shown.push(measures::site::site(&site_lines, NOW));
    let said = serde_json::json!({"none": "no pain", "none_at_ms": NOW * 1000});
    shown.extend(measures::said_none(&said.to_string(), NOW));
    let fixed = serde_json::json!({"fixed": "mended", "fixed_at_ms": NOW * 1000});
    shown.extend(measures::said_fixed(&fixed.to_string(), NOW));
    shown.extend(AT_MOST.iter().map(|&(key, most)| held(key, Some(most))));
    for queue in measures::queues::ALL {
        let key = format!("{}{}", measures::queues::QUEUE, queue.key);
        shown.push(held(&key, Some(queue.target)));
    }
    let unjudged = [
        "landed",
        "balance",
        measures::spent::KEY,
        measures::wifi::KEY,
        measures::BY_CLASS,
        measures::uncarried::OPEN_WORK,
        measures::uncarried::ASKS,
        measures::to_see::UNSAID,
        measures::to_see::named::KEY,
    ];
    // One shown and never judged is left out of the fall's counts unless
    // it was in them from the first hour kept: a new one in neither list
    // leaves the red lines unjudged for the week after it first shows.
    let from_the_start = [
        "landed",
        "balance",
        measures::spent::KEY,
        measures::wifi::KEY,
    ];
    for key in unjudged {
        assert!(
            from_the_start.contains(&key) != super::super::falling::SHOWN_ONLY.contains(&key),
            "{key}, shown and never judged, is neither left out of the fall nor one shown \
             from the start, or is both"
        );
    }
    shown.extend(unjudged.map(|key| held(key, None)));
    let undefined = undefined(&shown);
    assert_eq!(
        undefined.behind,
        Vec::<String>::new(),
        "a measure the hour shows has no line, or another target"
    );
}

/// The hour closes every ask filed for a measure cadence makes no more,
/// by its name, so a measure the page gives one of those names, or a
/// family that takes one in, would have each ask it files closed.
#[test]
fn no_measure_on_the_page_takes_the_name_of_one_cadence_makes_no_more() {
    let taken: Vec<String> = sections(PAGE)
        .iter()
        .flat_map(|section| section.keys.clone())
        .filter(|pattern| {
            let stem = pattern.strip_suffix('*').unwrap_or(pattern);
            crate::hour::withdrawn(&format!("hour:{stem}"))
                || super::super::owing::RETIRED
                    .iter()
                    .any(|gone| names(pattern, gone))
        })
        .collect();
    assert_eq!(
        taken,
        Vec::<String>::new(),
        "the page names a measure the hour closes every ask of"
    );
    assert!(
        crate::hour::withdrawn("hour:slips:CELL:0000000a") && !crate::hour::withdrawn("slips"),
        "a withdrawn measure's ask isn't known by the key the ledger files it as"
    );
}

/// A measure the hour never judges can't differ from its page's target,
/// as `unheld` reads it, so the page's own words are read for one that
/// once was judged, lest it still give a target the hour dropped.
#[test]
fn a_measure_the_hour_stopped_judging_is_said_unjudged_on_the_page() {
    let page = sections(PAGE);
    for key in [measures::wifi::KEY, measures::WORLD_HERE] {
        let section = page.iter().find(|s| s.keys.iter().any(|k| names(k, key)));
        assert_eq!(
            section.and_then(|s| s.target),
            Some(Target::Unjudged),
            "the page gives {key} a target the hour never holds it to"
        );
    }
}

#[test]
fn a_measure_with_no_section_or_another_target_is_counted() {
    let page = "# Good\n\n## Held\n\n- Measures: `held`, `family:*`\n- Target: 2 minutes.\n\
                - Joel, 1 Nov: \"good\"\n- Over costs him: much.\n\n## Shown\n\n\
                - Measures: `shown`\n- Target: none.\n- Joel, 1 Nov: \"good\"\n\
                - Over costs him: nothing.\n\n## Read\n\n- Measures: `read`\n\
                - Target: set where it's read: the source's own.\n\
                - Joel, 1 Nov: \"good\"\n- Over costs him: much.\n";
    let cases = [
        (held("held", Some(2.0)), None),
        (held("held", None), None),
        (held("family:one", Some(2.0)), None),
        (held("shown", None), None),
        (held("read", Some(7.0)), None),
        (
            held("unnamed", None),
            Some("unnamed: no section says what good is"),
        ),
        (
            held("held", Some(3.0)),
            Some("held: held to 3 here, 2 on the page"),
        ),
        (
            held("family:two", Some(1.0)),
            Some("family:two: held to 1 here, 2 on the page"),
        ),
        (
            held("shown", Some(0.0)),
            Some("shown: held to 0 here, unjudged"),
        ),
    ];
    for (measure, fault) in cases {
        let read = judged(page, std::slice::from_ref(&measure));
        assert_eq!(
            read.behind,
            fault.map(str::to_owned).into_iter().collect::<Vec<_>>(),
            "{} held to {:?} was judged wrongly",
            measure.key,
            measure.target
        );
    }
}

#[test]
fn a_section_saying_less_than_all_four_or_a_key_twice_is_counted() {
    let page = "# Good\n\n## Bare\n\n- Measures: `bare`\n\n## Unquoted\n\n\
                - Measures: `bare`, `other`\n- Target: 0.\n- Joel, 1 Nov: good\n\
                - Over costs him: much.\n\n## Undated\n\n- Measures: `third`\n- Target: 0.\n\
                - Joel, sometime: \"good\"\n- Over costs him:\n  much, once wrapped.\n\n\
                ## Worded\n\n- Measures: `family:*`\n- Target: six.\n\
                - Joel, 1 Nov: \"good\"\n- Over costs him: much.\n\n## Keyless\n\n\
                - Target: 0.\n- Joel, 1 Nov: \"good\"\n- Over costs him: much.\n\n\
                ## Overlap\n\n- Measures: `family:one`\n- Target: 0.\n\
                - Joel, 1 Nov: \"good\"\n- Over costs him: much.\n";
    assert_eq!(
        judged(page, &[]).behind,
        [
            "Bare: no target, no dated line of Joel's, no cost to him",
            "Unquoted: no dated line of Joel's",
            "bare: named twice",
            "Undated: no dated line of Joel's",
            "Worded: no target",
            "Keyless: no measure",
            "family:one: named twice",
        ],
        "a section's faults were misread"
    );
}

#[test]
fn an_items_wrapped_lines_are_read_as_one() {
    let page = "# Good\n\n## Wrapped\n\n- Measures: `one`,\n  `two`\n- Target: 0.\n\
                - Joel, 1 Nov: \"a line\n\twrapped\"\n- Over costs him: much.\n";
    let read = sections(page);
    assert_eq!(
        (&read[0].keys, read[0].joel.as_deref()),
        (
            &vec!["one".to_owned(), "two".to_owned()],
            Some("Joel, 1 Nov: \"a line wrapped\"")
        ),
        "a wrapped item wasn't read whole: {read:?}"
    );
    assert!(
        judged(page, &[]).behind.is_empty(),
        "a page wrapped by spaces and a tab was faulted"
    );
}

#[test]
fn a_line_or_item_no_field_reads_or_a_key_holding_a_space_is_counted() {
    let page = "# Good\n\n## Loose\n\n- Measures: `one`\n- Target: 0.\n  - Target: 9.\n\
                left unindented, with more words than six\n  indented after it\n\
                - Joel, 1 Nov: \"good\"\n- Joel, 2 Nov: \"again\"\n\
                - Over costs him: much,\n\n  after a blank.\n- Over costs him: again.\n\
                - Over costs him: thrice.\n- Owner: me.\n\n## Broken\n\n\
                - Measures: `two\n  three`\n- Target: 0.\n- Joel, 1 Nov: \"good\"\n\
                - Over costs him: much.\n";
    assert_eq!(
        sections(page)[0].cost.as_deref(),
        Some("much,"),
        "a line after a blank was joined to the item above it"
    );
    // Each line here joined to the item above it would leave this list.
    assert_eq!(
        judged(page, &[]).behind,
        [
            "Loose: under no item: - Target: 9.",
            "Loose: under no item: left unindented, with more words than",
            "Loose: under no item: indented after it",
            "Loose: under no item: after a blank.",
            "Loose: Joel said again: Joel, 2 Nov: \"again\"",
            "Loose: Over costs him said again: Over costs him: again.",
            "Loose: Over costs him said again: Over costs him: thrice.",
            "Loose: no such field: Owner: me.",
            "Broken: two three holds a space, as a key broken across lines does",
        ],
        "a line or item no field reads, or a key holding a space, went uncounted"
    );
}
