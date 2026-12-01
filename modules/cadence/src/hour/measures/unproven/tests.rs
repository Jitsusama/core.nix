//! Joel's asks unproven, read from asks lists and probe runs in the shapes
//! their keepers write. Long because each case pins one shape a keeper's
//! record or a switch has taken, and they read best side by side.

use serde_json::{Value, json};

use super::super::slipped::{at, list};
use super::*;

const NOW: i64 = 1_794_700_000;

/// An ask of Joel's asked a day before landing `ago` seconds before now,
/// known by its words as its id, answered for by `answers`, with `more`
/// fields.
fn landed(words: &str, ago: i64, answers: &str, more: &Value) -> Value {
    let mut ask = json!({
        "id": words, "at": at(asked(ago)), "words": words, "owner": "J7XHQN (WCJQSG)",
        "answers": answers, "expected": at(NOW - ago), "landed": at(NOW - ago),
        "probe": {"cmd": "true"},
    });
    if let (Some(ask), Some(more)) = (ask.as_object_mut(), more.as_object()) {
        ask.extend(more.clone());
    }
    ask
}

/// A probe run for the ask with the id `ask`, `ago` seconds before now.
fn run(ask: &str, ago: i64, passed: bool, switch: i64) -> String {
    json!({
        "ask": ask, "at": at(NOW - ago), "passed": passed, "switch": switch,
        "by": "J7XHQN",
    })
    .to_string()
}

/// A probe run for the ask with the id `ask`, `ago` seconds before now,
/// naming no switch, so it's judged on the last before it ran.
fn unnamed_run(ask: &str, ago: i64, passed: bool) -> String {
    json!({"ask": ask, "at": at(NOW - ago), "passed": passed, "by": "J7XHQN"}).to_string()
}

/// A switch `ago` seconds before now to `generation`, naming no revision.
fn named(ago: i64, generation: u64) -> String {
    json!({"at": at(NOW - ago), "generation": generation}).to_string()
}

/// A root whose running system is the one its profile's `generation`
/// links to, as a machine's `/` holds them.
fn running_root(generation: u64) -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("a root");
    let profiles = root.path().join("nix/var/nix/profiles");
    for dir in [
        root.path().join("store/a"),
        profiles.clone(),
        root.path().join("run"),
    ] {
        std::fs::create_dir_all(dir).expect("a folder");
    }
    let system = root.path().join("store/a");
    let link = |at: &Path| std::os::unix::fs::symlink(&system, at).expect("a link");
    link(&root.path().join("run/current-system"));
    link(&profiles.join(format!("system-{generation}-link")));
    std::os::unix::fs::symlink(format!("system-{generation}-link"), profiles.join("system"))
        .expect("the profile");
    root
}

/// When the ask landing `ago` seconds before now was asked.
const fn asked(ago: i64) -> i64 {
    NOW - ago - DAY
}

/// The measure over `asks`, with the runs `probes`.
fn read(asks: &[Value], probes: &[String]) -> Measure {
    unproven(&list(asks), Ok(&probes.join("\n")), Ok(""), &ANY, NOW)
}

/// A judge of switches that takes each to carry every change.
const ANY: fn(&Value, Repo, u32) -> Option<bool> = |_, _, _| Some(true);

#[test]
fn an_ask_landed_past_two_hours_with_no_probe_run_is_asked_of_who_answers_for_it() {
    let m = read(
        &[landed("show the card", 3 * 3600, "1JQPPC", &json!({}))],
        &[],
    );
    assert!((m.now - 1.0).abs() < 0.5, "one unproven, got {}", m.now);
    assert_eq!(m.target, Some(0.0), "held to none");
    assert_eq!(
        m.owner, "1JQPPC",
        "who answers for the result owns it, not the ask's owner"
    );
    assert_eq!(
        m.behind,
        [format!(
            "show the card, asked {}; its probe hasn't run since it landed · 1JQPPC",
            at(asked(3 * 3600))
        )],
        "the line names the ask, when it was asked, its state and who answers for it"
    );
    assert_eq!(m.key, KEY, "known by its key from hour to hour");
}

#[test]
fn an_ask_inside_its_two_hours_is_not_counted_and_one_past_the_week_counts_on_one_line() {
    let m = read(
        &[
            landed("just landed", GRACE - 1, "A", &json!({})),
            landed("at its grace", GRACE, "D", &json!({})),
            landed("at the week", SINCE, "E", &json!({})),
            landed("just past the week", SINCE + 1, "F", &json!({})),
            landed("long ago", 8 * DAY, "B", &json!({})),
            landed("longer ago", 30 * DAY, "C", &json!({})),
        ],
        &[],
    );
    assert!(
        (m.now - 5.0).abs() < 0.5,
        "two at the edges and three older asks counted, got {}",
        m.now
    );
    assert_eq!(
        m.behind
            .iter()
            .map(|line| line.split(", asked ").next().unwrap_or_default())
            .collect::<Vec<_>>(),
        [
            "at the week",
            "at its grace",
            &format!("3 older than a week, left to the probes' backfill · {KEEPER}"),
        ],
        "an ask still in its grace was counted, or one past the week was asked apart"
    );
}

#[test]
fn an_ask_landed_after_the_last_switch_says_it_isnt_live_yet() {
    let ago = 3 * 3600;
    let asks = list(&[landed("waits", ago, "A", &json!({}))]);
    let before = json!({"at": at(NOW - ago - 60)}).to_string();
    let m = unproven(&asks, Ok(""), Ok(&before), &ANY, NOW);
    assert!(
        m.behind[0].contains("; its probe hasn't run since it landed, not live yet,"),
        "an ask no switch has carried didn't say so: {}",
        m.behind[0]
    );
    let after = json!({"at": at(NOW - 60)}).to_string();
    let m = unproven(&asks, Ok(""), Ok(&format!("{before}\n{after}")), &ANY, NOW);
    assert!(
        !m.behind[0].contains("not live yet"),
        "an ask a switch has come since said it wasn't live: {}",
        m.behind[0]
    );
}

#[test]
fn a_probe_passing_since_landing_proves_it_and_its_latest_run_decides() {
    let ago = 5 * 3600;
    // Every ask asked at the same moment, so only its id tells its runs apart.
    let asks = [
        "passed",
        "failed after passing",
        "passed after failing",
        "passed before landing",
    ]
    .map(|words| landed(words, ago, "A", &json!({})));
    let probes = [
        run("passed", 3600, true, 1200),
        run("failed after passing", 7200, true, 1199),
        run("failed after passing", 3600, false, 1200),
        run("passed after failing", 7200, false, 1199),
        run("passed after failing", 3600, true, 1200),
        run("passed before landing", ago + 60, true, 1198),
    ];
    let m = read(&asks, &probes);
    let states: Vec<&str> = m
        .behind
        .iter()
        .filter_map(|line| line.split_once(", asked "))
        .map(|(words, _)| words)
        .collect();
    assert_eq!(
        states,
        ["failed after passing", "passed before landing"],
        "a latest run failing, or a pass only before landing, left it proven"
    );
    assert!(
        m.behind[0].contains("its probe failed after switch 1200"),
        "a failed run names the switch it ran after: {}",
        m.behind[0]
    );
}

#[test]
fn an_ask_he_confirmed_put_down_derived_or_still_open_needs_no_probe() {
    let ago = 3 * 3600;
    let m = read(
        &[
            landed("confirmed", ago, "A", &json!({"confirmed": at(NOW - 60)})),
            // Landed before it was put down, so only its being put down
            // takes it out.
            landed("put down", ago, "C", &json!({"closed": "put down"})),
            landed("derived", ago, "D", &json!({"tracking": "derived"})),
            landed("open", ago, "E", &json!({"landed": null})),
        ],
        &[],
    );
    assert!(
        m.behind.is_empty(),
        "an ask needing no probe was asked: {:?}",
        m.behind
    );
}

#[test]
fn a_landed_ask_closed_in_any_form_or_confirmed_in_words_needs_no_probe() {
    let ago = 3 * 3600;
    let closed = |words: &str, why: &str| landed(words, ago, "A", &json!({"closed": why}));
    let m = read(
        &[
            closed(
                "twin",
                "folded into its identical twin x at 2026-11-26T09:00:00-05:00: same",
            ),
            closed("superseded", "superseded (by another)"),
            closed("answered", "answered (in the thread)"),
            closed("done", "2026-11-26T09:00:00-05:00"),
            landed("agreed", ago, "B", &json!({"confirmed": true})),
            landed(
                "said so",
                ago,
                "B",
                &json!({"confirmed": "agent: he said it works"}),
            ),
            landed("still owed", ago, "C", &json!({})),
        ],
        &[],
    );
    assert_eq!(
        m.behind
            .iter()
            .map(|line| line.split(", asked ").next())
            .collect::<Vec<_>>(),
        [Some("still owed")],
        "a closed or confirmed ask was asked, or the one still owed wasn't"
    );
}

#[test]
fn an_ask_landed_at_his_own_offset_is_read_at_its_true_time() {
    // The list writes every time with -05:00, never Z; one landed an hour
    // ago by the clock there is an hour old, not inside the grace.
    let five = 5 * 3600;
    let local = |ago: i64| {
        let at = jiff::Timestamp::from_second(NOW - ago - five).expect("a time");
        format!("{}-05:00", at.strftime("%Y-%m-%dT%H:%M:%S"))
    };
    let late = landed("late", 3600, "A", &json!({"landed": local(3600)}));
    let old = landed("old", 3 * 3600, "A", &json!({"landed": local(3 * 3600)}));
    let m = read(&[late, old], &[]);
    assert_eq!(
        m.behind
            .iter()
            .map(|line| line.split(", asked ").next())
            .collect::<Vec<_>>(),
        [Some("old")],
        "an offset time was misread, so the grace slipped by five hours"
    );
}

#[test]
fn an_ask_parked_on_a_ruling_before_it_landed_is_still_asked_once_landed() {
    let parked = landed("parked", 3 * 3600, "B", &json!({"parked": "b95ea57b"}));
    let m = read(&[parked], &[]);
    assert!(
        m.behind
            .first()
            .is_some_and(|line| line.starts_with("parked, asked ")),
        "a landed ask its old ruling still names escaped the measure: {:?}",
        m.behind
    );
}

#[test]
fn a_pass_from_before_any_switch_since_it_landed_proves_nothing() {
    let ago = 3 * 3600;
    let asks = list(&[landed("early", ago, "A", &json!({}))]);
    let before = named(ago + 60, 1199);
    let early = run("early", 3600, true, 1199);
    let m = unproven(&asks, Ok(&early), Ok(&before), &ANY, NOW);
    assert!(
        m.behind.first().is_some_and(|line| {
            line.contains("; its probe passed before a switch could carry it, not live yet,")
        }),
        "a pass on what doesn't carry it proved the ask: {:?}",
        m.behind
    );
    // A switch since, then a pass after it, proves it; a pass between
    // landing and that switch still doesn't.
    let switch = named(1800, 1200);
    let switches = format!("{before}\n{switch}");
    let m = unproven(&asks, Ok(&early), Ok(&switches), &ANY, NOW);
    assert!(
        m.behind
            .first()
            .is_some_and(|line| line.contains("passed before a switch")),
        "a pass from before the switch that carried it proved the ask: {:?}",
        m.behind
    );
    let late = [early, run("early", 600, true, 1200)].join("\n");
    let m = unproven(&asks, Ok(&late), Ok(&switches), &ANY, NOW);
    assert!(
        m.behind.is_empty(),
        "a pass after the switch that carried it didn't prove it: {:?}",
        m.behind
    );
}

#[test]
fn asks_naming_no_probe_count_on_their_keepers_line_once_the_list_names_any() {
    let ago = 3 * 3600;
    let bare = landed("no probe", ago, "A", &json!({"probe": null}));
    let m = read(std::slice::from_ref(&bare), &[]);
    assert_eq!(
        (m.target, m.says.contains("no ask names a probe yet")),
        (None, true),
        "a list naming no probe yet was judged: {} at {:?}",
        m.says,
        m.target
    );
    let other = landed("no probe either", ago, "C", &json!({"probe": null}));
    let m = read(&[bare, other, landed("probed", ago, "B", &json!({}))], &[]);
    assert_eq!(m.target, Some(0.0), "a list naming a probe is judged");
    assert!((m.now - 3.0).abs() < 0.5, "all three count, got {}", m.now);
    assert_eq!(
        m.behind[1..],
        [format!("{UNNAMED}; 2 of them · {KEEPER}")],
        "asks naming no probe were asked of a cell that can't write one: {:?}",
        m.behind
    );
}

#[test]
fn unread_probe_runs_leave_it_unjudged_and_an_ask_is_read_from_its_latest_line() {
    let ago = 3 * 3600;
    let first = landed("moved", ago, "A", &json!({"landed": null}));
    let latest = landed("moved", ago, "B", &json!({}));
    let m = unproven(
        &list(&[first, latest]),
        Err("permission denied"),
        Ok(""),
        &ANY,
        NOW,
    );
    assert_eq!(
        (
            m.target,
            m.says.contains("the probe runs unread: permission denied")
        ),
        (None, true),
        "unread runs passed as none passed: {} at {:?}",
        m.says,
        m.target
    );
    assert_eq!(
        m.behind.len(),
        1,
        "an ask written twice counted twice: {:?}",
        m.behind
    );
    assert!(
        m.behind[0].ends_with(" · B"),
        "not its latest line: {}",
        m.behind[0]
    );
    assert!(
        m.behind[0].contains("; its probe runs unread · "),
        "an unread record's line said no probe ran: {}",
        m.behind[0]
    );
}

#[test]
fn a_twin_folded_into_its_kept_record_neither_counts_nor_hides_it() {
    let ago = 3 * 3600;
    let kept = landed("kept", ago, "A", &json!({}));
    // Landed as its record did, so it would count again were it read.
    let twin = landed("kept", ago, "B", &json!({"id": "kept~1"}));
    let m = read(&[kept, twin], &[]);
    assert_eq!(
        m.behind
            .iter()
            .map(|line| line.ends_with(" · A"))
            .collect::<Vec<_>>(),
        [true],
        "a folded twin counted, or stood in for its kept record: {:?}",
        m.behind
    );
}

#[test]
fn an_ask_with_no_id_reads_no_runs() {
    let ago = 3 * 3600;
    let bare = landed("no id", ago, "A", &json!({"id": null}));
    let m = read(&[bare], &[run("no id", 60, true, 1200)]);
    assert!(
        m.behind
            .first()
            .is_some_and(|line| line.contains("its probe hasn't run since it landed")),
        "an ask with no id read a run by its words: {:?}",
        m.behind
    );
}

#[test]
fn an_ask_written_first_with_no_id_and_then_with_one_counts_once() {
    let ago = 3 * 3600;
    let bare = landed("given an id", ago, "A", &json!({"id": null}));
    let empty = landed("given an id", ago, "A", &json!({"id": ""}));
    let named = landed("given an id", ago, "B", &json!({}));
    let m = read(&[bare, empty, named], &[run("given an id", 60, true, 1200)]);
    assert!(
        m.behind.is_empty(),
        "its lines with no id or an empty one counted apart from it: {:?}",
        m.behind
    );
}

#[test]
fn a_confirmed_written_false_is_not_confirmed() {
    let m = read(
        &[landed(
            "unconfirmed",
            3 * 3600,
            "A",
            &json!({"confirmed": false}),
        )],
        &[],
    );
    assert_eq!(m.behind.len(), 1, "confirmed false read as confirmed");
}

#[test]
fn a_probe_record_kept_is_read_where_its_keeper_writes_it() {
    let home = tempfile::tempdir().expect("a state folder");
    std::fs::create_dir_all(home.path().join("mission")).expect("a folder for the record");
    std::fs::write(home.path().join(PROBES), run("proven", 3600, true, 1200)).expect("a record");
    std::fs::create_dir_all(home.path().join("integration")).expect("a folder for switches");
    std::fs::write(home.path().join(SWITCHES), named(7200, 1200)).expect("a switch record");
    let asks = list(&[landed("proven", 3 * 3600, "A", &json!({}))]);
    // Read on a root running 1200, which the build's own root doesn't.
    let root = running_root(1200);
    let m = super::read(home.path(), home.path(), &[], &asks, NOW, root.path());
    assert_eq!(
        (m.target, m.behind.len()),
        (Some(0.0), 0),
        "a pass after a switch kept where their keepers write them wasn't read: {} at {:?}, {:?}",
        m.says,
        m.target,
        m.behind
    );
}

#[test]
fn a_switch_record_that_cant_be_read_leaves_it_unjudged() {
    let home = tempfile::tempdir().expect("a state folder");
    std::fs::create_dir_all(home.path().join("mission")).expect("a folder for the record");
    std::fs::write(home.path().join(PROBES), run("proven", 3600, true, 1200)).expect("a record");
    // A folder where the record is, so reading it fails as no file gone does.
    std::fs::create_dir_all(home.path().join(SWITCHES)).expect("a folder in its place");
    let asks = list(&[landed("proven", 3 * 3600, "A", &json!({}))]);
    let m = super::read(home.path(), home.path(), &[], &asks, NOW, home.path());
    assert_eq!(
        (m.target, m.says.contains("the switch record unread: ")),
        (None, true),
        "a switch record that couldn't be read let any pass count: {} at {:?}",
        m.says,
        m.target
    );
}

#[test]
fn a_probe_record_gone_leaves_it_unjudged() {
    let home = tempfile::tempdir().expect("a state folder");
    let asks = list(&[landed("proven", 3 * 3600, "A", &json!({}))]);
    let m = super::read(home.path(), home.path(), &[], &asks, NOW, home.path());
    assert_eq!(
        (
            m.target,
            m.says.contains("the probe runs unread: none kept")
        ),
        (None, true),
        "a probe record gone read as none passed: {} at {:?}",
        m.says,
        m.target
    );
}

#[test]
fn an_emptied_probe_record_leaves_it_unjudged() {
    let home = tempfile::tempdir().expect("a state folder");
    std::fs::create_dir_all(home.path().join("mission")).expect("a folder for the record");
    std::fs::write(home.path().join(PROBES), "\n").expect("an emptied record");
    let asks = list(&[landed("proven", 3 * 3600, "A", &json!({}))]);
    let m = super::read(home.path(), home.path(), &[], &asks, NOW, home.path());
    assert_eq!(
        (
            m.target,
            m.says.contains("the probe runs unread: none kept")
        ),
        (None, true),
        "an emptied probe record read as none passed: {} at {:?}",
        m.says,
        m.target
    );
}

#[test]
fn a_torn_probe_line_leaves_the_runs_unread_rather_than_skipped() {
    let asks = [landed("torn", 5 * 3600, "A", &json!({}))];
    let probes = [
        run("torn", 7200, true, 1199),
        r#"{"ask": "torn", "at": "#.to_owned(),
    ];
    let m = read(&asks, &probes);
    assert_eq!(
        (
            m.target,
            m.says.contains("the probe runs unread: line 2 won't parse")
        ),
        (None, true),
        "a torn run after a pass was skipped, so the ask read as proven: {} at {:?}",
        m.says,
        m.target
    );
}

#[test]
fn records_unread_while_an_ask_names_a_probe_are_asked_of_their_keeper() {
    let asks = [landed("torn", 5 * 3600, "A", &json!({}))];
    let text = list(&asks);
    let torn = read(
        &asks,
        &[
            run("torn", 7200, true, 1199),
            r#"{"ask": "torn", "at": "#.to_owned(),
        ],
    );
    let [owed, switches] = records_unread(&torn, &text, NOW);
    assert_eq!(
        (
            owed.now,
            owed.target,
            owed.owner.as_str(),
            owed.key.as_str()
        ),
        (1.0, Some(0.0), KEEPER, RUNS_UNREAD_KEY),
        "torn probe runs, which stop every cell's clock, weren't owed by their keeper: {:?}",
        owed.behind
    );
    assert!(
        owed.says
            .starts_with("asks-unproven judges no ask, the probe runs unread: line 2"),
        "what the keeper is asked doesn't say why its record is unread: {}",
        owed.says
    );
    assert_eq!(
        (switches.now, switches.key.as_str()),
        (0.0, SWITCHES_UNREAD_KEY),
        "torn probe runs were owed by who runs the switches: {}",
        switches.says
    );
    let whole = read(&asks, &[run("torn", 3600, true, 1200)]);
    assert_eq!(
        records_unread(&whole, &text, NOW).map(|m| (m.now, m.behind.len())),
        [(0.0, 0), (0.0, 0)],
        "records read whole were owed as unread: {}",
        whole.says
    );
}

#[test]
fn a_switch_record_unread_is_asked_of_who_runs_the_switches() {
    let asks = list(&[landed("switched", 5 * 3600, "A", &json!({}))]);
    let probes = run("switched", 3600, true, 1200);
    let untimed = json!({"generation": 1200}).to_string();
    for (switches, why) in [
        (Err("permission denied"), "permission denied"),
        (Ok(untimed.as_str()), "no line names when it ran"),
    ] {
        let m = unproven(&asks, Ok(&probes), switches, &ANY, NOW);
        let [runs, owed] = records_unread(&m, &asks, NOW);
        assert_eq!(
            (
                runs.now,
                owed.now,
                owed.owner.as_str(),
                owed.key.as_str(),
                owed.says.as_str()
            ),
            (
                0.0,
                1.0,
                cited::SWITCHES,
                SWITCHES_UNREAD_KEY,
                format!("asks-unproven judges no ask, the switch record unread: {why}").as_str()
            ),
            "a switch record unread ({why}) wasn't asked of its writer alone, saying why: {}",
            m.says
        );
    }
}

#[test]
fn no_record_is_owed_before_any_ask_names_a_probe() {
    let unprobed = list(&[landed("unprobed", 5 * 3600, "A", &json!({"probe": null}))]);
    let gone = unproven(&unprobed, Err("permission denied"), Ok(""), &ANY, NOW);
    assert_eq!(
        (gone.target, records_unread(&gone, &unprobed, NOW)[0].now),
        (None, 0.0),
        "probe runs unread were owed before any ask named a probe: {}",
        gone.says
    );
}

#[test]
fn probe_runs_none_has_written_are_owed_once_a_probed_ask_is_past_the_grace() {
    for (ago, owed) in [(3600, 0.0), (3 * 3600, 1.0)] {
        let probed = list(&[landed("probed", ago, "A", &json!({}))]);
        let unwritten = unproven(&probed, Err(NONE_KEPT), Ok(""), &ANY, NOW);
        assert_eq!(
            (
                unwritten.target,
                records_unread(&unwritten, &probed, NOW)[0].now
            ),
            (None, owed),
            "probe runs none had written, with a probed ask landed {ago} s ago, owed {owed} \
             wrongly: {}",
            unwritten.says
        );
        let torn = unproven(&probed, Err("permission denied"), Ok(""), &ANY, NOW);
        assert_eq!(
            records_unread(&torn, &probed, NOW)[0].now,
            1.0,
            "probe runs torn, with a probed ask landed {ago} s ago, weren't owed at once: {}",
            torn.says
        );
    }
}

#[test]
fn a_switch_record_unknown_while_the_probe_runs_are_unread_is_left_unjudged() {
    let asks = list(&[landed("both", 5 * 3600, "A", &json!({}))]);
    let both = unproven(
        &asks,
        Err("permission denied"),
        Err("permission denied"),
        &ANY,
        NOW,
    );
    let [runs, switches] = records_unread(&both, &asks, NOW);
    assert_eq!(
        (runs.now, runs.target, switches.now, switches.target),
        (1.0, Some(0.0), 0.0, None),
        "with both records unread, the switch record's ask could close as mended: {}",
        switches.says
    );
}

#[test]
fn cadences_own_blindness_is_not_owed_by_a_records_writer() {
    let ago = 3 * 3600;
    let asks = list(&[landed("card", ago, "A", &json!({"pr": "core.nix#6835"}))]);
    let unjudged = |_: &Value, _: Repo, _: u32| None;
    let blind = unproven(
        &asks,
        Ok(&run("card", 600, true, 1199)),
        Ok(&named(ago + 30, 1199)),
        &unjudged,
        NOW,
    );
    assert!(
        sightless(&blind),
        "the case meant to leave cadence blind didn't: {}",
        blind.says
    );
    assert_eq!(
        records_unread(&blind, &asks, NOW).map(|m| m.now),
        [0.0, 0.0],
        "cadence's own blindness was owed by a record's writer: {}",
        blind.says
    );
}

#[test]
fn a_line_that_parses_but_isnt_a_run_leaves_the_runs_unread_rather_than_skipped() {
    let asks = [landed("odd", 5 * 3600, "A", &json!({}))];
    for (odd, why) in [
        (
            json!({"ask": "odd", "at": "an hour ago", "passed": false}),
            "a time that isn't one",
        ),
        (
            json!({"ask": "odd", "at": at(NOW - 3600), "passed": "false"}),
            "a word passed",
        ),
        (
            json!({"ask_id": "odd", "at": at(NOW - 3600), "passed": false}),
            "no ask",
        ),
        (
            json!({"ask": "odd", "at": at(NOW - 3600), "passed": false, "switch": "abc1"}),
            "a switch by rev",
        ),
        (json!(null), "no record"),
    ] {
        let probes = [run("odd", 7200, true, 1199), odd.to_string()];
        let m = read(&asks, &probes);
        assert_eq!(
            (
                m.target,
                m.says.contains("the probe runs unread: line 2 isn't a run")
            ),
            (None, true),
            "a run with {why} was skipped, so the ask read as proven: {} at {:?}",
            m.says,
            m.target
        );
    }
}

#[test]
fn a_run_timed_by_a_number_is_read_as_the_records_own_reader_reads_it() {
    let asks = [landed("timed", 5 * 3600, "A", &json!({}))];
    for (when, unit) in [
        ((NOW - 3600) * 1000, "milliseconds"),
        (NOW - 3600, "seconds"),
    ] {
        for (passed, counted) in [(false, 1.0), (true, 0.0)] {
            let probes = [
                run("timed", 7200, !passed, 1199),
                json!({"ask": "timed", "at": when, "passed": passed}).to_string(),
            ];
            let m = read(&asks, &probes);
            assert_eq!(
                m.target,
                Some(0.0),
                "a run timed in {unit} left the runs unread: {}",
                m.says
            );
            assert!(
                (m.now - counted).abs() < 0.5,
                "a run timed in {unit}, passed {passed}, wasn't read as the latest: {}",
                m.now
            );
        }
    }
}

#[test]
fn a_run_dated_past_now_is_not_its_latest() {
    let asks = [landed("fails now", 5 * 3600, "A", &json!({}))];
    let probes = [
        run("fails now", -DAY, true, 1201),
        run("fails now", 3600, false, 1200),
    ];
    let m = read(&asks, &probes);
    assert!(
        m.behind
            .first()
            .is_some_and(|line| line.contains("its probe failed after switch 1200")),
        "a pass dated tomorrow hid the failure since: {:?}",
        m.behind
    );
}

#[test]
fn an_empty_probe_names_none() {
    let ago = 3 * 3600;
    let m = read(
        &[
            landed("empty", ago, "A", &json!({"probe": ""})),
            landed("bare", ago, "B", &json!({"probe": {}})),
            landed("blank", ago, "C", &json!({"probe": "  "})),
            landed("listed", ago, "D", &json!({"probe": []})),
        ],
        &[],
    );
    assert!(
        m.says.contains("no ask names a probe yet"),
        "an empty probe counted as named: {}",
        m.says
    );
}

#[test]
fn who_answers_falls_back_to_the_asks_owner_then_its_keeper() {
    let ago = 3 * 3600;
    let m = read(
        &[
            // The older ask's id sorts after the newer's, so the lines
            // are seen to follow landing, not the id.
            landed(
                "by owner",
                ago + 60,
                "",
                &json!({"answers": null, "owner": "Y2YBTS (WCJQSG)"}),
            ),
            landed(
                "by keeper",
                ago,
                "",
                &json!({"answers": null, "owner": null}),
            ),
        ],
        &[],
    );
    assert_eq!(
        m.behind
            .iter()
            .filter_map(|line| line.rsplit_once(" · "))
            .map(|(_, owner)| owner)
            .collect::<Vec<_>>(),
        ["Y2YBTS", KEEPER],
        "with no answers cell, the ask's first owner, else the list's keeper, answers"
    );
    assert_eq!(
        m.owner, "Y2YBTS",
        "the measure isn't owned by its oldest line's cell"
    );
}

#[test]
fn words_cant_forge_the_separators_a_line_is_split_on() {
    let ago = 3 * 3600;
    // Nine words, so none is cut: a doubled separator, and one a
    // non-breaking space would close once shortened.
    let words = "a; b · C\nd · · z;\u{a0}w";
    let m = read(&[landed(words, ago, "A:B", &json!({}))], &[]);
    let line = &m.behind[0];
    assert_eq!(
        (line.matches("; ").count(), line.matches(" · ").count()),
        (1, 1),
        "an ask's words added a separator: {line}"
    );
    assert!(
        line.ends_with(" · AB"),
        "an owner's colon would split its key: {line}"
    );
}

#[test]
fn nothing_in_an_asks_words_or_cell_can_close_the_span_its_close_command_is_in() {
    let ago = 3 * 3600;
    let m = read(
        &[landed(
            "use `nix fmt` \"strictly\"",
            ago,
            "A`B\"C\u{1b}",
            &json!({}),
        )],
        &[],
    );
    let line = &m.behind[0];
    assert!(
        !line.contains(['`', '"', '\u{1b}']),
        "a backtick, double quote or escape reached the line: {line}"
    );
    assert!(
        line.starts_with("use 'nix fmt' 'strictly', asked ") && line.ends_with(" · ABC"),
        "the words or the cell were cleaned past reading: {line}"
    );
}

#[test]
fn a_run_before_the_switch_that_carries_it_is_said_so_whether_it_passed_or_failed() {
    let ago = 3 * 3600;
    let asks = list(&[landed("early", ago, "A", &json!({}))]);
    let switches = [(ago + 60, 1199), (1800, 1200)]
        .map(|(before, generation)| named(before, generation))
        .join("\n");
    let m = unproven(
        &asks,
        Ok(&run("early", 3600, false, 1199)),
        Ok(&switches),
        &ANY,
        NOW,
    );
    assert!(
        m.behind.first().is_some_and(|line| {
            line.contains("; its probe failed before a switch could carry it · A")
        }),
        "a failure on what doesn't carry it read as the change failing: {:?}",
        m.behind
    );
}

#[test]
fn an_ask_only_the_harness_carries_counts_a_pass_with_no_switch_since() {
    let ago = 3 * 3600;
    let harness = json!({"pr": "agentic-harness.pi#2326"});
    // A part naming no change found might be one a switch carries, so only
    // a switch since it landed counts.
    let unfound = json!({"pr": "agentic-harness.pi#2326, elsewhere#2"});
    let plain = json!({});
    let asks = list(&[
        landed("installed", ago, "A", &harness),
        landed("switched", ago, "B", &plain),
        landed("unfound", ago, "C", &unfound),
    ]);
    let before = named(ago + 60, 1199);
    let passes = ["installed", "switched", "unfound"].map(|ask| run(ask, 600, true, 1199));
    let m = unproven(&asks, Ok(&passes.join("\n")), Ok(&before), &ANY, NOW);
    assert_eq!(
        m.behind
            .iter()
            .map(|line| line.split(", asked ").next())
            .collect::<Vec<_>>(),
        [Some("switched"), Some("unfound")],
        "a harness ask waited on a switch, or one a switch may carry didn't"
    );
    assert!(
        m.behind[1].contains("passed before a switch could carry it"),
        "a part naming no change found let a pass count: {}",
        m.behind[1]
    );
}

#[test]
fn a_switch_record_in_another_shape_leaves_the_measure_unjudged() {
    let ago = 3 * 3600;
    let asks = list(&[landed("waits", ago, "A", &json!({}))]);
    let passed = run("waits", 600, true, 1199);
    let shape = json!({"at": 1_794_000_000}).to_string();
    for (switches, why) in [
        (Ok(shape.as_str()), "no line names when it ran"),
        (Err("permission denied"), "permission denied"),
    ] {
        let m = unproven(&asks, Ok(&passed), switches, &ANY, NOW);
        assert_eq!(
            (
                m.target,
                m.says.contains(&format!("the switch record unread: {why}"))
            ),
            (None, true),
            "a switch record read as none let any pass count: {}",
            m.says
        );
    }
}

/// Runs git in `repo` at `when`, apart from the account's config, so it
/// neither signs nor asks who commits, and says what it printed.
fn git(repo: &Path, args: &[&str], when: i64) -> String {
    let date = format!("@{when} +0000");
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
        .env("GIT_AUTHOR_DATE", &date)
        .env("GIT_COMMITTER_DATE", &date)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

/// Commits what's staged in `repo`, or nothing, as `subject` at `when`,
/// and says the commit.
fn commit(repo: &Path, subject: &str, when: i64) -> String {
    git(
        repo,
        &["commit", "-q", "--allow-empty", "-m", subject],
        when,
    );
    git(repo, &["rev-parse", "HEAD"], when)
}

/// A scratch repository at `path`, a commit before the merge of change
/// `number` and the merge, three hours ago; says the two.
fn scratch(path: &Path, number: u32) -> (String, String) {
    std::fs::create_dir_all(path).expect("a scratch repository");
    git(path, &["init", "-q", "-b", "main"], NOW);
    let old = commit(path, "before", NOW - 3 * 3600 - 600);
    let merge = commit(path, &format!("feat: it (#{number})"), NOW - 3 * 3600 - 60);
    (old, merge)
}

/// A state folder holding a pass of the ask "card" half an hour ago, and
/// room for the switches.
fn state() -> tempfile::TempDir {
    let home = tempfile::tempdir().expect("a state folder");
    std::fs::create_dir_all(home.path().join("mission")).expect("a folder for the record");
    std::fs::write(home.path().join(PROBES), run("card", 1800, true, 7)).expect("a record");
    std::fs::create_dir_all(home.path().join("integration")).expect("a folder for switches");
    home
}

/// Marks the scratch core at `core` as fetched from main `ago` seconds
/// before now, as cadence's own fetch of it writes `FETCH_HEAD`.
fn fetched(core: &Path, ago: i64) {
    let head = core.join(".git/FETCH_HEAD");
    let took = "0123456789abcdef0123456789abcdef01234567\t\tbranch 'main' of core\n";
    std::fs::write(&head, took).expect("a fetch head");
    let when = std::time::UNIX_EPOCH
        + std::time::Duration::from_secs(u64::try_from(NOW - ago).expect("a time since 1970"));
    std::fs::File::options()
        .write(true)
        .open(&head)
        .and_then(|file| file.set_modified(when))
        .expect("the fetch dated");
}

/// A switch `ago` seconds before now to `generation`, built from `core`.
fn switch(ago: i64, generation: u64, core: &str) -> String {
    json!({"at": at(NOW - ago), "generation": generation, "revs": {"core": core}}).to_string()
}

/// The measure of the ask "card" landed three hours ago naming `pr`, kept
/// in `home` with `switches`, on a machine running `running`, with
/// `checkouts` besides core's.
fn measured(
    home: &Path,
    pr: &str,
    switches: &[String],
    running: u64,
    checkouts: &[String],
) -> Measure {
    let asks = list(&[landed("card", 3 * 3600, "A", &json!({"pr": pr}))]);
    std::fs::write(home.join(SWITCHES), switches.join("\n")).expect("switches");
    super::read_on(home, home, checkouts, &asks, NOW, Some(running))
}

#[test]
fn a_switch_counts_only_once_the_core_it_built_holds_the_merge() {
    let home = state();
    let (old, merge) = scratch(&home.path().join("core.git"), 6835);
    let over = |switches: &[String]| measured(home.path(), "core.nix#6835", switches, 7, &[]);
    // Built from a core before the merge, the pass ran on old code.
    let m = over(&[switch(3600, 7, &old)]);
    assert!(
        m.behind.first().is_some_and(|line| line.contains(
            "passed before a switch could carry it, not live yet, as the switch running \
             doesn't carry it"
        )),
        "a pass on a switch built before the merge proved it: {:?}",
        m.behind
    );
    // A revision core's checkout lacks can't be judged, so isn't live, and
    // isn't the cell's to mend.
    let m = over(&[switch(3600, 7, "0123456789abcdef")]);
    assert!(
        m.behind.first().is_some_and(|line| {
            line.contains("its probe passed on a switch cadence can't judge")
                && line.contains(BLIND)
        }),
        "a switch that couldn't be judged counted as carrying it: {:?}",
        m.behind
    );
    // Built from the merge, the pass after it proves it.
    let m = over(&[switch(3600, 6, &old), switch(2400, 7, &merge)]);
    assert_eq!(
        (m.target, m.behind.len()),
        (Some(0.0), 0),
        "a pass on a switch holding the merge didn't prove it: {} {:?}",
        m.says,
        m.behind
    );
}

#[test]
fn a_switch_back_to_what_lacks_the_merge_holds_the_ask_back() {
    let home = state();
    let (old, merge) = scratch(&home.path().join("core.git"), 6835);
    let over = |switches: &[String], running: u64| {
        measured(home.path(), "core.nix#6835", switches, running, &[])
    };
    // Switched to the merge, then to a core before it: the pass ran on the
    // later, whatever an earlier switch held.
    let m = over(&[switch(3600, 6, &merge), switch(2400, 7, &old)], 7);
    assert!(
        m.behind.first().is_some_and(|line| line.contains(
            "passed before a switch could carry it, not live yet, as the switch running \
             doesn't carry it"
        )),
        "a pass after a switch back to old code proved it: {:?}",
        m.behind
    );
    // Rolled back to 6, which the record names, the pass on 7 isn't live.
    let m = over(&[switch(3600, 6, &old), switch(2400, 7, &merge)], 6);
    assert!(
        m.behind.first().is_some_and(|line| line.contains(
            "; its probe passed, not live yet, as the switch running doesn't carry it · A"
        )),
        "a pass on what was rolled back from stood: {:?}",
        m.behind
    );
    assert_eq!(
        m.now, 1.0,
        "a rollback from the change wasn't counted: {}",
        m.says
    );
    // Rolled back to one the record doesn't name, or with none known to
    // run, what runs can't be judged.
    let m = over(&[switch(3600, 6, &old), switch(2400, 7, &old)], 5);
    assert!(
        m.behind.first().is_some_and(|line| blind(line)),
        "a generation the record doesn't name was judged: {:?}",
        m.behind
    );
    std::fs::write(home.path().join(SWITCHES), switch(2400, 7, &old)).expect("switches");
    let asks = list(&[landed(
        "card",
        3 * 3600,
        "A",
        &json!({"pr": "core.nix#6835"}),
    )]);
    let m = super::read_on(home.path(), home.path(), &[], &asks, NOW, None);
    assert!(
        m.behind.first().is_some_and(|line| blind(line)) && m.target.is_none(),
        "with no generation known to run, what runs was judged: {} {:?}",
        m.says,
        m.behind
    );
}

#[test]
fn what_runs_is_the_highest_named_generation_holding_the_running_system() {
    let root = tempfile::tempdir().expect("a root");
    let (store, profiles) = (
        root.path().join("store"),
        root.path().join("nix/var/nix/profiles"),
    );
    for dir in [
        store.join("a"),
        store.join("b"),
        profiles.clone(),
        root.path().join("run"),
    ] {
        std::fs::create_dir_all(dir).expect("a folder");
    }
    let link =
        |to: &str, at: &Path| std::os::unix::fs::symlink(store.join(to), at).expect("a link");
    link("a", &root.path().join("run/current-system"));
    for (generation, system) in [(1415, "a"), (1416, "b"), (1417, "a")] {
        link(system, &profiles.join(format!("system-{generation}-link")));
    }
    // 1416 was put back, so 1417 holds 1415's system, unrecorded.
    let record = [switch(3600, 1415, "a"), switch(2400, 1416, "b")].join("\n");
    assert_eq!(
        super::named_running(&record, root.path()),
        Some(1415),
        "the generation running wasn't found by its system"
    );
    assert_eq!(
        super::named_running(&switch(2400, 1416, "b"), root.path()),
        None,
        "a generation not running was taken to run"
    );
    // Once the record names 1417 too, built from another core, it's the
    // highest named holding the running system.
    let record = [record, switch(1200, 1417, "c")].join("\n");
    assert_eq!(
        super::named_running(&record, root.path()),
        Some(1417),
        "a later generation the record names holding the running system wasn't taken"
    );
}

#[test]
fn a_run_naming_a_generation_the_record_doesnt_is_unjudged_not_the_last_by_time() {
    let home = state();
    let (old, merge) = scratch(&home.path().join("core.git"), 6835);
    // It ran on 9, which the record doesn't name, though 7, the last
    // switch before it ran, carries the merge.
    std::fs::write(home.path().join(PROBES), run("card", 1800, true, 9)).expect("a run");
    let switches = [switch(3600, 6, &old), switch(2400, 7, &merge)];
    let m = measured(home.path(), "core.nix#6835", &switches, 7, &[]);
    assert!(
        m.behind
            .first()
            .is_some_and(|line| line.contains("its probe passed on a switch cadence can't judge")),
        "a pass on a generation the record doesn't name was judged on the last by time: {:?}",
        m.behind
    );
    // Naming no switch, it's judged on the last before it ran.
    let unnamed = unnamed_run("card", 1800, true);
    std::fs::write(home.path().join(PROBES), unnamed).expect("a run");
    let m = measured(home.path(), "core.nix#6835", &switches, 7, &[]);
    assert!(
        m.behind.is_empty(),
        "a pass naming no switch wasn't judged on the last before it ran: {:?}",
        m.behind
    );
}

#[test]
fn a_pass_while_cadence_cant_tell_what_runs_stays_blind_on_the_card() {
    let home = state();
    let (_, merge) = scratch(&home.path().join("core.git"), 6835);
    // It passed on 7, which carries it, but 8, which the record doesn't
    // name, runs now.
    let switches = [switch(3600, 6, &merge), switch(2400, 7, &merge)];
    let m = measured(home.path(), "core.nix#6835", &switches, 8, &[]);
    assert!(
        m.behind
            .first()
            .is_some_and(|line| line.contains("; its probe passed") && blind(line)),
        "a pass was taken to stand while cadence couldn't tell what runs: {:?}",
        m.behind
    );
    assert_eq!(
        (m.now, m.target, m.owner.as_str(), sightless(&m)),
        (0.0, None, "", true),
        "a pass cadence can't see running was counted, named its cell or read as judged: {}",
        m.says
    );
}

#[test]
fn a_core_merge_is_trusted_missing_only_while_cores_clone_fetched_lately() {
    let home = state();
    let core = home.path().join("core.git");
    let (old, merge) = scratch(&core, 6835);
    let switches = [switch(3600, 6, &old), switch(2400, 7, &merge)];
    for (fetch, why) in [(None, "never dated"), (Some(GRACE + 60), "stale")] {
        if let Some(ago) = fetch {
            fetched(&core, ago);
        }
        let m = measured(home.path(), "core.nix#9999", &switches, 7, &[]);
        assert!(
            m.behind.first().is_some_and(|line| blind(line)),
            "a core merge missing from a clone whose fetch is {why} was put to its cell: {:?}",
            m.behind
        );
        assert_eq!(
            (m.now, m.target),
            (0.0, None),
            "a core merge missing from a clone whose fetch is {why} counted: {}",
            m.says
        );
    }
    fetched(&core, GRACE);
    let m = measured(home.path(), "core.nix#9999", &switches, 7, &[]);
    assert!(
        m.behind
            .first()
            .is_some_and(|line| line.contains("so its pr wants mending · A")),
        "a core merge missing from a clone fetched within the grace wasn't a wrong pr: {:?}",
        m.behind
    );
}

#[test]
fn a_run_is_judged_on_the_switch_whose_generation_it_names() {
    let home = state();
    let (old, merge) = scratch(&home.path().join("core.git"), 6835);
    // It ran on 6, rolled back to, though 7 was recorded before it ran.
    std::fs::write(home.path().join(PROBES), run("card", 1800, true, 6)).expect("a run");
    let switches = [switch(3600, 6, &old), switch(2400, 7, &merge)];
    let m = measured(home.path(), "core.nix#6835", &switches, 7, &[]);
    assert!(
        m.behind
            .first()
            .is_some_and(|line| line.contains("its probe passed before a switch could carry it")),
        "a pass on a generation lacking the change proved it: {:?}",
        m.behind
    );
}

#[test]
fn an_ask_naming_no_change_isnt_live_once_rolled_back_past_its_landing() {
    let home = state();
    let (old, merge) = scratch(&home.path().join("core.git"), 6835);
    let switches = [switch(4 * 3600, 6, &old), switch(2400, 7, &merge)];
    let m = measured(home.path(), "", &switches, 7, &[]);
    assert!(
        m.behind.is_empty(),
        "a pass after its switch didn't prove it: {:?}",
        m.behind
    );
    let m = measured(home.path(), "", &switches, 6, &[]);
    assert!(
        m.behind.first().is_some_and(|line| line.contains(
            "its probe passed, not live yet, as the switch running came before it landed"
        )),
        "a rollback past its landing left a pass standing: {:?}",
        m.behind
    );
}

#[test]
fn a_wrong_core_pr_is_its_cells_and_a_checkout_cadence_lacks_leaves_it_unjudged() {
    let home = state();
    let (old, merge) = scratch(&home.path().join("core.git"), 6835);
    let switches = [switch(3600, 6, &old), switch(2400, 7, &merge)];
    fetched(&home.path().join("core.git"), 600);
    // Core's main is cadence's own, fetched each tick, so a merge it
    // lacks is a wrong pr, the ask's cell's to mend.
    let m = measured(home.path(), "core.nix#9999", &switches, 7, &[]);
    assert!(
        m.behind.first().is_some_and(|line| line.ends_with(
            "; core's main holds no merge of a change its pr names, so its pr wants mending · A"
        )),
        "a pr core's main holds no merge of wasn't put to its cell to mend: {:?}",
        m.behind
    );
    assert_eq!(
        (m.now, m.target, m.owner.as_str()),
        (1.0, Some(0.0), "A"),
        "a wrong core pr went uncounted: {}",
        m.says
    );
    // World's checkout isn't named here, so its merges can't be found.
    let m = measured(home.path(), "world#5", &switches, 7, &[]);
    assert!(
        m.behind.first().is_some_and(|line| line.contains(BLIND)),
        "a World change cadence can't find counted as carried: {:?}",
        m.behind
    );
    // Its line stays on the card, uncounted, so the hour's outage isn't the
    // drag, and with nothing else there the measure can't say it's in.
    assert_eq!(
        (m.now, m.target, m.owner.as_str()),
        (0.0, None, ""),
        "a line only cadence's sight holds counted, named its cell or read as in: {}",
        m.says
    );
    assert!(
        m.says
            .contains("cadence can't tell whether 1 of them are live"),
        "an hour blind to every ask didn't say so: {}",
        m.says
    );
}

#[test]
fn a_switch_before_landing_that_git_cant_judge_leaves_the_ask_unjudged() {
    let ago = 3 * 3600;
    let asks = list(&[landed("card", ago, "A", &json!({"pr": "core.nix#6835"}))]);
    let before = named(ago + 30, 1199);
    let unjudged = |_: &Value, _: Repo, _: u32| None;
    let m = unproven(
        &asks,
        Ok(&run("card", 600, true, 1199)),
        Ok(&before),
        &unjudged,
        NOW,
    );
    assert!(
        m.behind.first().is_some_and(|line| blind(line)),
        "a switch before landing that git couldn't judge was put to the cell: {:?}",
        m.behind
    );
    assert_eq!(
        (m.now, m.target),
        (0.0, None),
        "a switch before landing that git couldn't judge was counted or read as in: {}",
        m.says
    );
}

#[test]
fn a_switch_before_landing_counts_only_for_an_ask_whose_every_part_is_a_merge_it_holds() {
    let ago = 3 * 3600;
    let asks = list(&[
        landed("merged", ago, "A", &json!({"pr": "core.nix#6835"})),
        // The harness's install isn't read for a switch.
        landed(
            "mixed",
            ago,
            "B",
            &json!({"pr": "agentic-harness.pi#2326, core.nix#6835"}),
        ),
        landed(
            "unfound",
            ago,
            "C",
            &json!({"pr": "core.nix#6835, elsewhere#2"}),
        ),
    ]);
    let before = named(ago + 30, 1199);
    let passes = ["merged", "mixed", "unfound"].map(|ask| run(ask, 600, true, 1199));
    let m = unproven(&asks, Ok(&passes.join("\n")), Ok(&before), &ANY, NOW);
    let mut waits: Vec<_> = m
        .behind
        .iter()
        .filter(|line| line.contains("passed before a switch could carry it"))
        .filter_map(|line| line.split(", asked ").next())
        .collect();
    waits.sort_unstable();
    assert_eq!(
        (waits, m.behind.len()),
        (vec!["mixed", "unfound"], 2),
        "a switch before landing proved a part it can't be shown to hold, or not the merge: {:?}",
        m.behind
    );
}

#[test]
fn a_line_only_cadences_sight_holds_names_no_owner() {
    let world = json!({"pr": "world#5"});
    let core = json!({"pr": "core.nix#6835"});
    // Cadence can judge core but not World.
    let judge = |_: &Value, repo: Repo, _: u32| (repo == Repo::Core).then_some(true);
    let switched = named(2 * 3600, 1200);
    let failed = run("core", 600, false, 1200);
    let blind_first = list(&[
        landed("world", 4 * 3600, "A", &world),
        landed("core", 3 * 3600, "B", &core),
    ]);
    let m = unproven(&blind_first, Ok(&failed), Ok(&switched), &judge, NOW);
    assert_eq!(
        (m.now, m.owner.as_str(), m.behind.len()),
        (1.0, "B", 2),
        "a blind line counted or named the owner ahead of one its cell can mend: {:?}",
        m.behind
    );
    let beside_the_keepers = list(&[
        landed("world", 4 * 3600, "A", &world),
        landed("long ago", 8 * DAY, "C", &json!({})),
    ]);
    let m = unproven(&beside_the_keepers, Ok(""), Ok(&switched), &judge, NOW);
    assert_eq!(
        (m.now, m.owner.as_str()),
        (1.0, KEEPER),
        "a blind line named the owner ahead of the keeper's: {:?}",
        m.behind
    );
    let alone = list(&[landed("world", 4 * 3600, "A", &world)]);
    let m = unproven(&alone, Ok(""), Ok(&switched), &judge, NOW);
    assert_eq!(
        (m.owner.as_str(), m.target, sightless(&m)),
        ("", None, true),
        "a card only cadence's sight holds named a cell, read as judged or didn't say why: {}",
        m.says
    );
}

#[test]
fn an_asks_own_words_cant_mark_its_line_as_one_only_cadences_sight_holds() {
    let words = format!("fix it{BLIND}");
    let core = json!({"pr": "core.nix#6835"});
    let judge = |_: &Value, _: Repo, _: u32| Some(true);
    let switched = named(2 * 3600, 1200);
    let asks = list(&[landed(&words, 3 * 3600, "B", &core)]);
    let m = unproven(
        &asks,
        Ok(&run(&words, 600, false, 1200)),
        Ok(&switched),
        &judge,
        NOW,
    );
    assert_eq!(
        (m.now, m.owner.as_str(), m.target),
        (1.0, "B", Some(0.0)),
        "an ask quoting cadence's blindness went uncounted or off its cell: {:?}",
        m.behind
    );
    assert!(
        m.behind.first().is_some_and(|line| !blind(line)),
        "an ask's own words marked its line blind: {:?}",
        m.behind
    );
    assert!(
        !sightless(&m),
        "a card judged read as sightless: {}",
        m.says
    );
}

#[test]
fn a_switch_before_its_ask_was_marked_landed_counts_once_git_shows_it_holds_the_merge() {
    let home = state();
    let (old, merge) = scratch(&home.path().join("core.git"), 6835);
    // Merged, switched, then marked landed: git shows what the mark can't.
    let between = 3 * 3600 + 30;
    let over = |switches: &[String]| measured(home.path(), "core.nix#6835", switches, 7, &[]);
    let m = over(&[switch(between, 7, &merge)]);
    assert_eq!(
        (m.target, m.behind.len()),
        (Some(0.0), 0),
        "a switch holding the merge before its landed mark didn't count: {} {:?}",
        m.says,
        m.behind
    );
    let m = over(&[switch(between, 7, &old)]);
    assert!(
        m.behind
            .first()
            .is_some_and(|line| line.contains("as the switch running doesn't carry it")),
        "a switch from before landing lacking the merge counted: {:?}",
        m.behind
    );
}

#[test]
fn a_failure_on_what_carries_it_is_its_cells_while_cadence_cant_tell_what_runs() {
    let home = state();
    std::fs::write(home.path().join(PROBES), run("card", 3000, false, 6)).expect("a run");
    let (_, merge) = scratch(&home.path().join("core.git"), 6835);
    // Switched to 8, which the record doesn't name, so what runs can't be
    // judged, though 6, the run's, carries it.
    let switches = [switch(3600, 6, &merge), switch(2400, 7, &merge)];
    let m = measured(home.path(), "core.nix#6835", &switches, 8, &[]);
    assert!(
        m.behind.first().is_some_and(|line| {
            line.ends_with(
                "; its probe failed after switch 6, though cadence can't tell whether the \
                 switch running now carries it · A",
            ) && !line.contains(BLIND)
        }),
        "a failure on a switch that carries it was kept from its cell: {:?}",
        m.behind
    );
    assert_eq!(
        (m.now, m.owner.as_str()),
        (1.0, "A"),
        "a failure on a switch that carries it wasn't counted as its cell's: {}",
        m.says
    );
}

#[test]
fn an_emptied_switch_record_leaves_it_unjudged() {
    let home = state();
    let m = measured(home.path(), "core.nix#6835", &[], 7, &[]);
    assert_eq!(
        (
            m.target,
            m.says.contains("the switch record unread: emptied")
        ),
        (None, true),
        "an emptied switch record read as a machine never switched: {}",
        m.says
    );
}

#[test]
fn an_ask_past_the_week_judges_only_the_switch_its_run_was_on() {
    let (old, pr) = (8 * DAY, json!({"pr": "core.nix#6835"}));
    let first = at(NOW - old + 60);
    // Only the switch its run was on carries it; the one running now doesn't.
    let calls = std::cell::Cell::new(0);
    let judge = |line: &Value, _: Repo, _: u32| {
        calls.set(calls.get() + 1);
        Some(line["at"] == first)
    };
    let asks = list(&[landed("unrun", old, "A", &pr), landed("ran", old, "B", &pr)]);
    let switches = format!(
        "{}\n{}",
        json!({"at": &first, "generation": 1200}),
        named(60, 1201)
    );
    let ran = run("ran", old - 120, true, 1200);
    let m = unproven(&asks, Ok(&ran), Ok(&switches), &judge, NOW);
    assert_eq!(
        (calls.get(), m.behind.len()),
        (1, 1),
        "an ask past the week judged more than its run's switch: {:?}",
        m.behind
    );
    assert!(
        m.behind[0].starts_with("1 older than a week"),
        "a pass on the switch that carried it didn't prove a week-old ask: {:?}",
        m.behind
    );
}

#[test]
fn an_ask_past_the_week_whose_run_cadence_cant_judge_is_held_back_uncounted() {
    let old = 8 * DAY;
    let asks = list(&[landed("ran", old, "B", &json!({"pr": "core.nix#6835"}))]);
    let switches = named(old - 60, 1200);
    let unjudged = |_: &Value, _: Repo, _: u32| None;
    let ran = run("ran", old - 120, true, 1200);
    let m = unproven(&asks, Ok(&ran), Ok(&switches), &unjudged, NOW);
    assert_eq!(
        (m.now, m.target, sightless(&m)),
        (0.0, None, true),
        "a week-old ask whose run cadence can't judge was counted: {} {:?}",
        m.says,
        m.behind
    );
}

#[test]
fn a_mycelium_change_counts_once_the_core_switched_to_pins_it() {
    let home = state();
    let core = home.path().join("core.git");
    let mycelium = home.path().join("mycelium");
    let (pinned_old, pinned_merge) = scratch(&mycelium, 5);
    std::fs::create_dir_all(&core).expect("a scratch core");
    git(&core, &["init", "-q", "-b", "main"], NOW);
    let pinning = |rev: &str, when: i64| {
        let lock = json!({"nodes": {
            "root": {"inputs": {"mycelium": "mycelium"}},
            "mycelium": {"locked": {"rev": rev}},
        }});
        std::fs::write(core.join("flake.lock"), lock.to_string()).expect("a lock");
        git(&core, &["add", "flake.lock"], when);
        commit(&core, "chore: pin", when)
    };
    let lags = pinning(&pinned_old, NOW - 3 * 3600);
    let pins = pinning(&pinned_merge, NOW - 3 * 3600 + 60);
    let checkouts = [format!("mycelium={}", mycelium.display())];
    let over = |switches: &[String]| measured(home.path(), "mycelium#5", switches, 7, &checkouts);
    let m = over(&[switch(3600, 7, &lags)]);
    assert!(
        m.behind
            .first()
            .is_some_and(|line| line.contains("as the switch running doesn't carry it")),
        "a core pinning mycelium before its merge carried it: {:?}",
        m.behind
    );
    let m = over(&[switch(3600, 6, &lags), switch(2400, 7, &pins)]);
    assert_eq!(
        (m.target, m.behind.len()),
        (Some(0.0), 0),
        "a pass on a core pinning the merge didn't prove it: {} {:?}",
        m.says,
        m.behind
    );
}

#[test]
fn a_switchs_lock_is_read_once_for_every_ask_on_it() {
    let home = state();
    let core = home.path().join("core.git");
    let mycelium = home.path().join("mycelium");
    let (before, merge) = scratch(&mycelium, 5);
    std::fs::create_dir_all(&core).expect("a scratch core");
    git(&core, &["init", "-q", "-b", "main"], NOW);
    let pin = |rev: &str, when| {
        let lock = json!({"nodes": {
            "root": {"inputs": {"mycelium": "mycelium"}},
            "mycelium": {"locked": {"rev": rev}},
        }});
        std::fs::write(core.join("flake.lock"), lock.to_string()).expect("a lock");
        git(&core, &["add", "flake.lock"], when);
        let pins = commit(&core, "chore: pin", when);
        serde_json::from_str::<Value>(&switch(1800, 7, &pins)).expect("a switch")
    };
    let older = pin(&before, NOW - 7200);
    let line = pin(&merge, NOW - 3600);
    let checkouts = [format!("mycelium={}", mycelium.display())];
    let repos = misses::checkouts_of(home.path(), &checkouts);
    let locks = RefCell::default();
    let holds = |line, locks| misses::holds(line, "mycelium", &merge, &repos, locks);
    let away = home.path().join("core-away");
    std::fs::rename(&core, &away).expect("the core wasn't moved away");
    assert_eq!(holds(&line, &locks), None, "a lock read with no core");
    std::fs::rename(&away, &core).expect("the core wasn't moved back");
    assert_eq!(
        holds(&line, &locks),
        Some(true),
        "a lock git couldn't show was kept for the run"
    );
    assert_eq!(
        holds(&older, &locks),
        Some(false),
        "another core revision read the first one's lock"
    );
    std::fs::remove_dir_all(&core).expect("the core wasn't taken away");
    assert_eq!(
        holds(&line, &locks),
        Some(true),
        "a second ask on the same switch read its lock again"
    );
    assert_eq!(
        holds(&line, &RefCell::default()),
        None,
        "a lock read with no core to read it from"
    );
}

#[test]
fn a_harness_part_beside_a_core_part_counts_at_once() {
    let pr = json!({"pr": "agentic-harness.pi#2326, core.nix#6835"});
    let asks = list(&[landed("mixed", 3 * 3600, "A", &pr)]);
    let switch = named(3600, 1200);
    let judge = |_: &Value, repo: Repo, _: u32| (repo != Repo::Harness).then_some(true);
    let passed = run("mixed", 600, true, 1200);
    let m = unproven(&asks, Ok(&passed), Ok(&switch), &judge, NOW);
    assert!(
        m.behind.is_empty(),
        "a harness part no switch names held back a pass on the core: {:?}",
        m.behind
    );
}

#[test]
fn a_part_a_switch_doesnt_carry_holds_it_back() {
    let ago = 3 * 3600;
    let pr = json!({"pr": "agentic-harness.pi#2326, mycelium#5"});
    let asks = list(&[landed("mixed", ago, "A", &pr)]);
    let switch = named(3600, 1200);
    let judge = |_: &Value, repo: Repo, _: u32| match repo {
        Repo::Harness => None,
        _ => Some(false),
    };
    let passed = run("mixed", 600, true, 1200);
    let m = unproven(&asks, Ok(&passed), Ok(&switch), &judge, NOW);
    assert!(
        m.behind
            .first()
            .is_some_and(|line| line.contains("as the switch running doesn't carry it")),
        "a part the switch doesn't carry let a pass count: {:?}",
        m.behind
    );
}

#[test]
fn a_run_at_the_second_its_switch_came_counts() {
    let asks = list(&[landed("same", 3 * 3600, "A", &json!({}))]);
    let switch = json!({"at": at(NOW - 1800)}).to_string();
    let passed = unnamed_run("same", 1800, true);
    let m = unproven(&asks, Ok(&passed), Ok(&switch), &ANY, NOW);
    assert!(
        m.behind.is_empty(),
        "a pass at its switch's second didn't count: {:?}",
        m.behind
    );
}

#[test]
fn probes_kept_before_any_switch_record_count_any_pass_since_landing() {
    let home = tempfile::tempdir().expect("a state folder");
    std::fs::create_dir_all(home.path().join("mission")).expect("a folder for the record");
    std::fs::write(home.path().join(PROBES), run("proven", 3600, true, 1200)).expect("a record");
    let asks = list(&[landed("proven", 3 * 3600, "A", &json!({}))]);
    let m = super::read(home.path(), home.path(), &[], &asks, NOW, home.path());
    assert_eq!(
        (m.target, m.behind.len()),
        (Some(0.0), 0),
        "a machine never switched read its pass as unproven: {} {:?}",
        m.says,
        m.behind
    );
}

#[test]
fn marks_that_hide_text_and_a_time_not_written_as_one_stay_out_of_the_line() {
    let ago = 3 * 3600;
    let m = read(
        &[
            landed(
                "a\u{202e}b\u{200b}c\u{061c}d\ne",
                ago,
                "A",
                &json!({"at": NOW}),
            ),
            landed("plain", ago - 60, "A", &json!({"at": "soon"})),
        ],
        &[],
    );
    assert_eq!(
        m.behind
            .iter()
            .map(|line| line.split("; ").next().unwrap_or_default())
            .collect::<Vec<_>>(),
        ["abcd e, asked ?", "plain, asked ?"],
        "a mark hiding text, or a time not written as one, reached the line"
    );
}

/// A scratch World in `home` whose main holds the merge of #1 twenty days
/// ago, its walked merges kept in `home`; says the repository and that
/// merge.
fn walked_world(home: &Path) -> (PathBuf, String) {
    let repo = home.join("world");
    std::fs::create_dir_all(&repo).expect("a scratch repository");
    git(&repo, &["init", "-q", "-b", "main"], NOW);
    let first = commit(&repo, "feat: first (#1)", NOW - 20 * DAY);
    (repo, first)
}

/// Puts a fresh main in `repo`, holding #5 merged twenty days ago and #6
/// an hour ago, as though its history had been rewritten; says #6's merge.
fn rewritten(repo: &Path) -> String {
    git(repo, &["checkout", "-q", "--orphan", "next"], NOW);
    commit(repo, "feat: old (#5)", NOW - 20 * DAY);
    let new = commit(repo, "feat: new (#6)", NOW - 3600);
    git(repo, &["branch", "-q", "-M", "main"], NOW);
    new
}

#[test]
fn a_kept_walk_reads_what_main_gained_since_its_commit_however_late_it_came() {
    let home = tempfile::tempdir().expect("a state folder");
    let (repo, first) = walked_world(home.path());
    let walk = |since, at| super::walked::merges(&repo, "world", since, at, home.path());
    let before = walk(NOW - 22 * DAY, NOW - 10 * DAY).expect("the main read");
    assert_eq!(
        before.get(&1),
        Some(&first),
        "the first walk missed #1: {before:?}"
    );
    // Dated two days before the last walk, it reaches main after it, as a
    // lagging checkout's prefetch brings one (#7546's round, F1).
    let late = commit(&repo, "feat: late (#7)", NOW - 12 * DAY);
    let new = commit(&repo, "feat: new (#6)", NOW - 3600);
    // A window opening after #1 still holds it from the kept walk, as only
    // a walk reading on from the kept commit would (#7546's fix round, F2).
    let after = walk(NOW - 18 * DAY, NOW).expect("the main read");
    assert_eq!(
        after.get(&1),
        Some(&first),
        "a merge kept from the last walk was forgotten, so main was walked whole: \
         {after:?}"
    );
    assert_eq!(
        (after.get(&7), after.get(&6)),
        (Some(&late), Some(&new)),
        "a merge main gained since the last walk went unread, dated before that walk or \
         after it: {after:?}"
    );
}

/// The window opens at the oldest landing ask's date less `SINCE`, so
/// from one hour to the next it opens where the kept walk's did; the
/// hour must still read only past the kept commit then, or each run
/// walks main whole (#7546's whole round, F93).
#[test]
fn a_kept_walk_whose_window_opens_where_it_did_reads_only_past_its_commit() {
    let home = tempfile::tempdir().expect("a state folder");
    let (repo, _) = walked_world(home.path());
    let since = NOW - 22 * DAY;
    let walk = |at| super::walked::merges(&repo, "world", since, at, home.path());
    walk(NOW - 10 * DAY).expect("the main read");
    // #1 struck from what was kept, so a walk that read the window whole
    // would read it again.
    let kept = home.path().join("walked-merges.json");
    let mut walks: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&kept).expect("the kept walks"))
            .expect("the kept walks as JSON");
    walks["world"]["merges"]
        .as_object_mut()
        .expect("world's kept merges")
        .remove("1");
    std::fs::write(&kept, walks.to_string()).expect("the kept walks");
    commit(&repo, "feat: new (#6)", NOW - 3600);
    let next = walk(NOW).expect("the main read");
    assert_eq!(
        next.keys().copied().collect::<Vec<_>>(),
        [6],
        "an hour whose window opened where the kept walk's did walked main whole, or \
         missed what main gained: {next:?}"
    );
}

#[test]
fn a_kept_walk_whose_commit_main_no_longer_holds_is_walked_whole() {
    let home = tempfile::tempdir().expect("a state folder");
    let (repo, _) = walked_world(home.path());
    let walk = |at| super::walked::merges(&repo, "world", NOW - 29 * DAY, at, home.path());
    walk(NOW - 10 * DAY).expect("the main read");
    rewritten(&repo);
    let after = walk(NOW).expect("the main read");
    assert_eq!(
        after.keys().copied().collect::<Vec<_>>(),
        [5, 6],
        "a merge kept from a main since rewritten stayed, or the new main wasn't walked \
         whole (#7546's round, F2): {after:?}"
    );
}

#[test]
fn a_walk_kept_from_after_the_window_long_before_it_or_unread_is_walked_whole() {
    // Each main only gains, so the kept commit stays on it, and only these
    // guards send a walk whole (#7546's fix round, F1, F8).
    let home = tempfile::tempdir().expect("a state folder");
    let (repo, _) = walked_world(home.path());
    let walk = |since, at| super::walked::merges(&repo, "world", since, at, home.path());
    let none = walk(NOW - 15 * DAY, NOW - 10 * DAY).expect("the main read");
    assert!(none.is_empty(), "a walk read before its window: {none:?}");
    commit(&repo, "feat: new (#6)", NOW - 3600);
    let earlier = walk(NOW - 29 * DAY, NOW).expect("the main read");
    assert_eq!(
        earlier.keys().copied().collect::<Vec<_>>(),
        [1, 6],
        "a window opening before the kept walk's wasn't walked whole: {earlier:?}"
    );
    let later = home.path().join("later");
    std::fs::create_dir_all(&later).expect("a scratch repository");
    git(&later, &["init", "-q", "-b", "main"], NOW);
    commit(&later, "feat: oldest (#4)", NOW - 35 * DAY);
    commit(&later, "feat: first (#1)", NOW - 20 * DAY);
    let walk_later = |since, at| super::walked::merges(&later, "later", since, at, home.path());
    walk_later(NOW - 40 * DAY, NOW - 10 * DAY).expect("the main read");
    commit(&later, "feat: new (#6)", NOW - 3600);
    let moved = walk_later(NOW - 29 * DAY, NOW).expect("the main read");
    assert_eq!(
        moved.keys().copied().collect::<Vec<_>>(),
        [1, 6],
        "a walk kept from over a week before the window kept what it had left: {moved:?}"
    );
    // Kept sound, this walk would keep #1 from the last, as the late-merge
    // case shows; torn, only a whole walk is left (#7546's whole round, F50).
    let (torn_repo, _) = walked_world(&home.path().join("torn"));
    let walk_torn = |since, at| super::walked::merges(&torn_repo, "torn", since, at, home.path());
    walk_torn(NOW - 22 * DAY, NOW - 10 * DAY).expect("the main read");
    commit(&torn_repo, "feat: new (#6)", NOW - 3600);
    std::fs::write(home.path().join("walked-merges.json"), "not json").expect("a torn file");
    let torn = walk_torn(NOW - 18 * DAY, NOW).expect("the main read");
    assert_eq!(
        torn.keys().copied().collect::<Vec<_>>(),
        [6],
        "an unread kept walk wasn't walked whole from main: {torn:?}"
    );
}

#[test]
fn a_kept_walk_reads_only_past_its_commit_for_each_checkout_keeping_the_newest_merge() {
    let home = tempfile::tempdir().expect("a state folder");
    let (repo, _) = walked_world(home.path());
    let other = home.path().join("other");
    std::fs::create_dir_all(&other).expect("a scratch repository");
    git(&other, &["init", "-q", "-b", "main"], NOW);
    let three = commit(&other, "feat: three (#3)", NOW - 20 * DAY);
    let four = commit(&other, "feat: four (#4)", NOW - 20 * DAY);
    let walk = |path: &Path, name, since, at| {
        super::walked::merges(path, name, since, at, home.path()).expect("the main read")
    };
    walk(&other, "other", NOW - 22 * DAY, NOW - 10 * DAY);
    walk(&repo, "world", NOW - 22 * DAY, NOW - 10 * DAY);
    // #1 struck from what was kept: a walk bounded by the kept commit never
    // reads it again, where one walking all of main, or the whole window by
    // date, would (F55; the whole round after, F69, F83).
    let kept = home.path().join("walked-merges.json");
    let mut walks: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&kept).expect("the kept walks"))
            .expect("the kept walks as JSON");
    walks["world"]["merges"]
        .as_object_mut()
        .expect("world's kept merges")
        .remove("1");
    std::fs::write(&kept, walks.to_string()).expect("the kept walks");
    commit(&repo, "feat: new (#6)", NOW - 3600);
    let again = commit(&other, "fix: three again (#3)", NOW - 3600);
    let world = walk(&repo, "world", NOW - 21 * DAY, NOW);
    assert_eq!(
        world.keys().copied().collect::<Vec<_>>(),
        [6],
        "a kept walk read main from before its commit, or the window by date: {world:?}"
    );
    // #4 is kept only by a read of what was kept for "other", after
    // "world" was kept twice (F56); #3, merged again, is its newest (F57).
    let other = walk(&other, "other", NOW - 18 * DAY, NOW);
    assert_eq!(
        (other.get(&3), other.get(&4)),
        (Some(&again), Some(&four)),
        "another checkout's kept walk was lost when one was kept, or a change merged \
         again kept its older merge ({three}): {other:?}"
    );
}
