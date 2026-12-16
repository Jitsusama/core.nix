use std::fs;
use std::path::PathBuf;

use serde_json::{Value, json};

use super::televisions::{KeptTvs, listed_short};
use super::{HEARD_FOR, Home, REPORTED, away_at_start, heard_at_start, switch_heard};
use crate::model::{SCHEMA, SourceState, kept_from};
use crate::sources::samsung::{self, tests::MAC, tests::answer};
use crate::sources::switch;

fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("net-daemon-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("a folder for the test");
    folder
}

#[test]
fn a_start_with_no_tv_heard_writes_no_file() {
    let folder = folder("none");
    let (mut kept, tvs) = KeptTvs::recalled(&folder);
    assert!(tvs.is_empty(), "TVs were recalled from no file");
    kept.keep(&tvs);
    assert!(
        !folder.join("televisions.json").exists(),
        "a file was written with no TV heard"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_file_holding_what_isnt_a_tv_is_written_anew_at_the_first_keep() {
    let folder = folder("refused");
    let file = folder.join("televisions.json");
    fs::write(&file, r#"{"02:00:00:00:00:91":"not a TV's answer"}"#).expect("the file");
    let (mut kept, tvs) = KeptTvs::recalled(&folder);
    assert!(tvs.is_empty(), "what isn't a TV was recalled: {tvs:?}");
    kept.keep(&tvs);
    assert_eq!(
        fs::read_to_string(&file).expect("the file"),
        "{}",
        "the refused entry outlived the first keep"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_good_entry_beside_a_refused_one_is_all_the_first_keep_leaves() {
    let folder = folder("beside");
    let file = folder.join("televisions.json");
    let mut both = samsung::Heard::new();
    both.insert(MAC.to_owned(), answer());
    both.insert(
        "02:00:00:00:00:91".to_owned(),
        "not a TV's answer".to_owned(),
    );
    fs::write(&file, serde_json::to_string(&both).expect("the entries")).expect("the file");
    let (mut kept, tvs) = KeptTvs::recalled(&folder);
    kept.keep(&tvs);
    let mut good = samsung::Heard::new();
    good.insert(MAC.to_owned(), answer());
    assert_eq!(
        fs::read_to_string(&file).expect("the file"),
        serde_json::to_string(&good).expect("the entry"),
        "the first keep didn't leave the good entry alone"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_file_in_another_shape_is_left_until_a_tv_is_heard() {
    // A later net may keep its TVs otherwise; a step back to this one
    // mustn't empty its file while no TV says anything.
    let folder = folder("shape");
    let file = folder.join("televisions.json");
    let later = r#"{"x":{"a":1}}"#;
    fs::write(&file, later).expect("the file");
    let (mut kept, mut tvs) = KeptTvs::recalled(&folder);
    kept.keep(&tvs);
    assert_eq!(
        fs::read_to_string(&file).expect("the file"),
        later,
        "a file in another shape was written over with no TV heard"
    );
    tvs.insert(MAC.to_owned(), answer());
    kept.keep(&tvs);
    assert_eq!(
        fs::read_to_string(&file).expect("the file"),
        serde_json::to_string(&tvs).expect("the TV"),
        "the first TV heard wasn't written in this net's shape"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_start_is_away_only_where_the_record_before_it_carries_away() {
    const NOW: u64 = 1_800_000_000;
    // A record collected `ago` seconds before now, of `schema`, with the
    // modem and the switch in `state` since two minutes before it.
    let written = |schema: &str, ago: i64, state: &str, devices: Value| {
        let collected = NOW.saturating_add_signed(-ago);
        let source =
            |name| json!({"name": name, "what": "", "state": state, "since": collected - 120});
        json!({"schema": schema, "collected_at": collected,
               "sources": [source("modem"), source("switch")],
               "devices": devices, "links": []})
        .to_string()
    };
    let away = |ago| written(SCHEMA, ago, "unreachable", json!([]));
    let unread = json!([{"id": "mac:02:00:00:00:00:01", "roles": ["a-role-yet-to-come"]}]);
    let cases = [
        ("no record", String::new(), false),
        ("one that won't read", "{".to_owned(), false),
        ("one just written", away(0), true),
        (
            "one left by a failed round, restarted a minute on",
            away(200),
            true,
        ),
        ("one at the edge of what carries", away(300), true),
        ("one past what carries", away(301), false),
        ("one dated ahead of the clock", away(-600), false),
        (
            "one of another schema",
            written("net.network/0", 0, "unreachable", json!([])),
            false,
        ),
        (
            "one hearing the modem and the switch",
            written(SCHEMA, 0, "answering", json!([])),
            false,
        ),
        (
            "one hearing the modem alone",
            away(0).replacen(r#""state":"unreachable""#, r#""state":"answering""#, 1),
            false,
        ),
        (
            "one with a device this net can't read",
            written(SCHEMA, 0, "unreachable", unread),
            true,
        ),
    ];
    let wrong: Vec<&str> = cases
        .iter()
        .filter(|(_, text, want)| away_at_start(&kept_from(text), NOW) != *want)
        .map(|(case, _, _)| *case)
        .collect();
    assert!(
        wrong.is_empty(),
        "the start was judged wrongly from {wrong:?}"
    );
}

/// A round's reads, as `Home::round` takes them: the modem answering,
/// the switch's report stamped `ago` seconds before the round, or one
/// stamped at `at` by the clock, which rounds after it find unchanged.
#[derive(Clone, Copy)]
enum Read {
    Modem,
    Switch(u64),
    SwitchAt(u64),
    Neither,
}

/// How each round of `reads` met its TVs, from `home`, the first round at
/// `start` and each after it `apart` seconds on, with the record saying
/// away where `away`: as away's or not, and the journal's line.
fn rounds(
    mut home: Home,
    reads: &[Read],
    start: u64,
    apart: u64,
    away: bool,
) -> Vec<(bool, Option<String>)> {
    let mut now = start;
    reads
        .iter()
        .map(|read| {
            let (modem, switch) = match *read {
                Read::Modem => (true, Err("no report".to_owned())),
                Read::Switch(ago) => (false, Ok(answering(now - ago))),
                Read::SwitchAt(at) => (false, Ok(answering(at))),
                Read::Neither => (false, Err("no report".to_owned())),
            };
            let met = home.round(modem, &switch, away, now);
            now += apart;
            (met.away, met.said)
        })
        .collect()
}

/// Whether each round of `reads` met its TVs as away's, as `rounds` says.
fn met(home: Home, reads: &[Read], start: u64, apart: u64, away: bool) -> Vec<bool> {
    rounds(home, reads, start, apart, away)
        .into_iter()
        .map(|(away, _)| away)
        .collect()
}

/// A hearing at `at` by the clock, of the modem, with no round missed.
fn heard_at(at: u64) -> Home {
    Home {
        at: Some(at),
        ..Home::default()
    }
}

fn answering(read_at: u64) -> switch::Report {
    switch::Report {
        schema: switch::SCHEMA.to_owned(),
        read_at,
        state: SourceState::Answering,
        reason: None,
        status: None,
        answered_at: None,
        since: None,
        silent_for: None,
        hardware: None,
        address: None,
    }
}

#[test]
fn a_round_is_met_as_away_only_after_two_rounds_running_hear_neither() {
    const NOW: u64 = 1_800_000_000;
    use Read::{Modem, Neither, Switch, SwitchAt};
    // Rounds a minute apart, as on a quick round, and a minute and a
    // half, as on a slow one: within `HEARD_FOR` of the last that heard,
    // the count, not the time, decides.
    for apart in [60, 90] {
        let cases: [(&str, &[Read], &[bool]); 7] = [
            (
                "heard, missed, missed, heard",
                &[Modem, Neither, Neither, Modem],
                &[false, false, true, false],
            ),
            (
                "the switch alone keeping a modem outage home",
                &[Modem, Switch(20), Switch(50), Neither],
                &[false, false, false, false],
            ),
            (
                "a switch report left in /run as the modem goes",
                &[Modem, Switch(REPORTED + 1), Neither],
                &[false, false, true],
            ),
            (
                "a slow reader's report, stamped as its round began",
                &[Switch(REPORTED), Neither],
                &[false, false],
            ),
            (
                "a reader's worst round, its report four minutes fifty old",
                &[Switch(290), Neither],
                &[false, false],
            ),
            (
                "a report found unchanged, which is a miss",
                &[Modem, SwitchAt(NOW + 30), SwitchAt(NOW + 30), Neither],
                &[false, false, false, true],
            ),
            (
                "no round ever heard home",
                &[Neither, Neither],
                &[true, true],
            ),
        ];
        for (case, reads, want) in cases {
            assert_eq!(
                met(Home::default(), reads, NOW, apart, false),
                want,
                "{case}, {apart} s apart, met its rounds otherwise"
            );
        }
    }
    assert_eq!(
        met(Home::default(), &[Modem, Modem], NOW, 60, true),
        [true, true],
        "a round heard home where the last record said away"
    );
    assert_eq!(
        met(Home::default(), &[Switch(301), Neither], NOW, 60, false),
        [true, true],
        "a report five minutes and a second old was heard"
    );
    // Past three minutes the time decides: rounds whose reads took over
    // two minutes meet a missed read after one heard as away.
    for (apart, want) in [(179, [false, false]), (181, [false, true])] {
        assert_eq!(
            met(Home::default(), &[Modem, Neither], NOW, apart, false),
            want,
            "a missed read {apart} s after one heard was met otherwise"
        );
    }
}

#[test]
fn a_report_standing_over_a_move_is_a_miss_not_a_hearing() {
    const NOW: u64 = 1_800_000_000;
    // The last round, a minute ago, heard the report stamped 40 s before
    // it; the machine has moved and the reader hasn't written since.
    let before = Home {
        at: Some(NOW - 60),
        reported: Some(NOW - 100),
        ..Home::default()
    };
    assert_eq!(
        met(
            before,
            &[Read::SwitchAt(NOW - 100), Read::Neither],
            NOW,
            60,
            false
        ),
        [false, true],
        "a report a round took, standing over a move, held a second round home"
    );
    // The reader writes on its own minute, so about half of moves find a
    // report it wrote after the last round at home, which no round took:
    // it's heard once more and the round after is a hiccup, so the move is
    // met at home for two rounds, the most it can be.
    assert_eq!(
        met(
            before,
            &[
                Read::SwitchAt(NOW - 40),
                Read::SwitchAt(NOW - 40),
                Read::Neither
            ],
            NOW,
            60,
            false
        ),
        [false, false, true],
        "a report no round took, standing over a move, held other than two rounds home"
    );
    // A round that reads no report forgets nothing of the stamp it took,
    // so the same report read again after it is a miss still.
    assert_eq!(
        met(
            before,
            &[
                Read::SwitchAt(NOW - 100),
                Read::Neither,
                Read::SwitchAt(NOW - 100)
            ],
            NOW,
            60,
            false
        ),
        [false, true, true],
        "a report read again after a round that read none was heard anew"
    );
}

#[test]
fn the_journal_says_once_each_time_tvs_turn_and_why() {
    const NOW: u64 = 1_800_000_000;
    use Read::{Modem, Neither};
    let said: Vec<Option<String>> = rounds(
        heard_at(NOW - 60),
        &[Neither, Neither, Neither, Modem, Modem],
        NOW,
        60,
        false,
    )
    .into_iter()
    .map(|(_, said)| said)
    .collect();
    assert_eq!(
        said,
        [
            None,
            Some(format!("net: TVs are met as away, as {MISSED_TWICE}")),
            None,
            Some("net: TVs are met at home again".to_owned()),
            None,
        ],
        "a turn wasn't said once, or no turn was"
    );
    let missed_once = Home {
        missed: 1,
        ..heard_at(NOW - 60)
    };
    for (case, home, now, away, why) in [
        (
            "a start whose record was away",
            Home::default(),
            NOW,
            true,
            "the last record was away",
        ),
        (
            "a start before any round heard",
            Home::default(),
            NOW,
            false,
            "no round since net started has heard the modem or a new switch report",
        ),
        (
            "a wake six hours on",
            heard_at(NOW),
            NOW + 6 * 3600,
            false,
            LONG,
        ),
        ("a clock set back", heard_at(NOW), NOW - 600, false, LONG),
        // Where a round was missed before a suspend, the count is said
        // first, as the first reason that holds.
        (
            "a wake after a missed round",
            missed_once,
            NOW + 6 * 3600,
            false,
            MISSED_TWICE,
        ),
    ] {
        let mut home = home;
        let met = home.round(false, &Err("no report".to_owned()), away, now);
        assert!(met.away, "{case} was met at home");
        assert_eq!(
            met.said,
            Some(format!("net: TVs are met as away, as {why}")),
            "{case} said otherwise why"
        );
    }
}

/// What the journal says of two rounds running that heard nothing new.
const MISSED_TWICE: &str =
    "2 rounds running heard neither the modem nor a new report from the switch";
/// What it says of a round long after the last that heard.
const LONG: &str =
    "no round has heard the modem or a new switch report in the last 3 min by the clock";

#[test]
fn a_switch_report_standing_through_a_modem_outage_costs_a_round_until_it_moves() {
    const NOW: u64 = 1_800_000_000;
    use Read::SwitchAt;
    // A live switch whose reader is slower than two rounds: each round
    // through the outage finds the same report until it writes the next.
    let stamp = NOW - 10;
    let rounds = rounds(
        Home::default(),
        &[
            SwitchAt(stamp),
            SwitchAt(stamp),
            SwitchAt(stamp),
            SwitchAt(stamp + 180),
        ],
        NOW,
        60,
        false,
    );
    assert_eq!(
        rounds,
        [
            (false, None),
            (false, None),
            (
                true,
                Some(format!("net: TVs are met as away, as {MISSED_TWICE}"))
            ),
            (false, Some("net: TVs are met at home again".to_owned())),
        ],
        "a report standing through an outage cost otherwise, or wasn't said so"
    );
}

#[test]
fn a_round_after_a_suspend_or_a_clock_set_back_is_met_as_away() {
    const NOW: u64 = 1_800_000_000;
    use Read::SwitchAt;
    for (case, now, want) in [
        ("a round missed after one heard", NOW + 60, false),
        ("the last a hearing holds", NOW + HEARD_FOR, false),
        (
            "a lid closed at home opened ten minutes on",
            NOW + 600,
            true,
        ),
        ("a lid closed at home opened hours on", NOW + 6 * 3600, true),
        ("a clock set back past the hearing", NOW - 60, true),
    ] {
        let mut home = heard_at(NOW);
        assert_eq!(
            home.round(false, &Err("no report".to_owned()), false, now)
                .away,
            want,
            "{case} was met otherwise"
        );
    }
    // A lid shut four minutes, under `REPORTED`, wakes to the report it
    // left: unchanged since the round before the lid shut, it's a miss.
    let mut home = Home {
        at: Some(NOW),
        reported: Some(NOW - 10),
        ..Home::default()
    };
    assert!(
        home.round(false, &Ok(answering(NOW - 10)), false, NOW + 240)
            .away,
        "a report left from before a suspend held the wake home"
    );
    // One the reader wrote after that round, before the lid shut, wasn't
    // taken: the wake hears it once and the round after, reading it still
    // unchanged, is a hiccup, so it's home two rounds, as a move is.
    let shut = Home {
        at: Some(NOW),
        reported: Some(NOW - 10),
        ..Home::default()
    };
    assert_eq!(
        met(
            shut,
            &[SwitchAt(NOW + 20), SwitchAt(NOW + 20), SwitchAt(NOW + 20)],
            NOW + 240,
            60,
            false
        ),
        [false, false, true],
        "a wake to a report no round took wasn't home two rounds at most"
    );
}

#[test]
fn a_start_meets_a_missed_read_at_home_where_its_record_heard_home_lately() {
    const AT: u64 = 1_800_000_000;
    let record = |modem: &str| {
        let source = |name, state| json!({"name": name, "what": "", "state": state});
        json!({"schema": SCHEMA, "collected_at": AT,
               "sources": [source("modem", modem), source("switch", "unreachable")],
               "devices": [], "links": []})
        .to_string()
    };
    // A restart a moment on, and one after a failed round systemd starts
    // a minute later still, a round's reads past it.
    for (case, modem, ago, want) in [
        ("a restart", "answering", 30, false),
        ("a restart after a failed round", "answering", 125, false),
        (
            "a start from a record that heard neither",
            "unreachable",
            30,
            true,
        ),
        (
            "a start long after its record",
            "answering",
            HEARD_FOR + 1,
            true,
        ),
    ] {
        let home = Home::started(&kept_from(&record(modem)));
        assert_eq!(
            met(home, &[Read::Neither], AT + ago, 60, false),
            [want],
            "{case} met its first missed read otherwise"
        );
    }
    // A restart whose record heard the switch finds its report unchanged:
    // the record's hearing holds that round home, but the stamp isn't
    // heard anew, so a second round hearing neither is away.
    let mut switch = json!({"name": "switch", "what": "", "state": "answering"});
    switch["read_at"] = json!(AT - 50);
    let modem = json!({"name": "modem", "what": "", "state": "unreachable"});
    let written = json!({"schema": SCHEMA, "collected_at": AT,
                         "sources": [modem, switch], "devices": [], "links": []})
    .to_string();
    let home = Home::started(&kept_from(&written));
    assert_eq!(
        met(
            home,
            &[Read::SwitchAt(AT - 50), Read::Neither],
            AT + 30,
            60,
            false
        ),
        [false, true],
        "a restart took its record's switch report as heard anew"
    );
}

#[test]
fn a_switch_report_is_heard_only_fresh_by_the_wall_clock_in_this_nets_shape() {
    const NOW: u64 = 1_800_000_000;
    let report = |schema: &str, read_at: u64, state| -> Result<switch::Report, String> {
        Ok(switch::Report {
            schema: schema.to_owned(),
            read_at,
            state,
            reason: None,
            status: None,
            answered_at: None,
            since: None,
            silent_for: None,
            hardware: None,
            address: None,
        })
    };
    let cases = [
        ("written this round", Ok(answering(NOW - 20)), true),
        (
            "stamped as a slow reader's round began",
            Ok(answering(NOW - REPORTED)),
            true,
        ),
        (
            "from a reader's worst round",
            Ok(answering(NOW - 290)),
            true,
        ),
        (
            "five minutes and a second old",
            Ok(answering(NOW - 301)),
            false,
        ),
        (
            "left from before a suspend",
            Ok(answering(NOW - REPORTED - 1)),
            false,
        ),
        ("written ahead of the clock", Ok(answering(NOW + 1)), false),
        (
            "of another schema",
            report("net.switch/0", NOW, SourceState::Answering),
            false,
        ),
        (
            "signed out",
            report(switch::SCHEMA, NOW, SourceState::SignedOut),
            false,
        ),
        ("not there", Err("no report".to_owned()), false),
    ];
    let wrong: Vec<&str> = cases
        .iter()
        .filter(|(_, switch, want)| switch_heard(switch, NOW) != *want)
        .map(|(case, ..)| *case)
        .collect();
    assert!(
        wrong.is_empty(),
        "the switch was heard wrongly from a report {wrong:?}"
    );
}

#[test]
fn a_start_takes_home_as_heard_when_the_record_before_it_heard_either() {
    const AT: u64 = 1_800_000_000;
    // The switch's source carries its report's own stamp, `reported`.
    let written = |modem: &str, switch: &str, reported: u64| {
        let source = |name, state| json!({"name": name, "what": "", "state": state});
        let mut switch = source("switch", switch);
        switch["read_at"] = json!(reported);
        json!({"schema": SCHEMA, "collected_at": AT,
               "sources": [source("eero", "answering"), source("modem", modem), switch],
               "devices": [], "links": []})
        .to_string()
    };
    let cases = [
        (
            "the modem alone",
            written("answering", "unreachable", AT),
            Some(AT),
        ),
        (
            "the switch alone",
            written("unreachable", "answering", AT - 50),
            Some(AT),
        ),
        (
            "the switch alone, its report left from before a suspend",
            written("unreachable", "answering", AT - 6 * 3600),
            None,
        ),
        (
            "the switch alone, from a reader's worst round",
            written("unreachable", "answering", AT - 290),
            Some(AT),
        ),
        (
            "the switch alone, its report five minutes and a second old",
            written("unreachable", "answering", AT - 301),
            None,
        ),
        (
            "the switch alone, its report stamped after the record",
            written("unreachable", "answering", AT + 1),
            None,
        ),
        (
            "the switch alone, with no stamp",
            written("unreachable", "answering", AT).replacen(&format!(r#","read_at":{AT}"#), "", 1),
            None,
        ),
        (
            "neither, eero answering",
            written("unreachable", "signed-out", AT),
            None,
        ),
        ("no record", String::new(), None),
    ];
    let wrong: Vec<&str> = cases
        .iter()
        .filter(|(_, text, want)| heard_at_start(&kept_from(text)) != *want)
        .map(|(case, ..)| *case)
        .collect();
    assert!(
        wrong.is_empty(),
        "the start heard home wrongly from {wrong:?}"
    );
}

#[test]
fn a_dropped_line_names_at_most_eight_addresses_and_counts_the_rest() {
    let macs: Vec<String> = (0..10).map(|n| format!("02:00:00:00:00:{n:02}")).collect();
    let macs: Vec<&str> = macs.iter().map(String::as_str).collect();
    assert_eq!(
        (listed_short(&macs[..2]), listed_short(&macs)),
        (
            "02:00:00:00:00:00, 02:00:00:00:00:01".to_owned(),
            format!("{} and 2 more", macs[..8].join(", "))
        ),
        "the dropped line named too many addresses, or lost count of them"
    );
    let long = "0".repeat(1 << 20);
    // Too long, and of an address's seventeen bytes but a line break in a
    // digit's place, a letter past f, or a colon a place out.
    let unshaped = [
        "02:00:00:00:00:01\nnet: forged",
        long.as_str(),
        "02:00:00:00:00:0\n",
        "02:00:00:00:00:0g",
        "020:0:00:00:00:01",
        "02:00:00:00:00:02",
    ];
    assert_eq!(
        (listed_short(&unshaped), listed_short(&unshaped[..5])),
        (
            "02:00:00:00:00:02 and 5 more".to_owned(),
            "5 entries".to_owned()
        ),
        "the dropped line named a key not shaped as a hardware address"
    );
}

#[test]
fn a_tv_kept_is_recalled_at_the_next_start() {
    let folder = folder("kept");
    let (mut kept, mut tvs) = KeptTvs::recalled(&folder);
    tvs.insert(MAC.to_owned(), answer());
    kept.keep(&tvs);
    let (mut again, recalled): (KeptTvs, samsung::Heard) = KeptTvs::recalled(&folder);
    assert_eq!(recalled, tvs, "the TV kept wasn't recalled");
    // What's recalled is what the file holds, so keeping it again,
    // with nothing new said, writes nothing.
    let file = folder.join("televisions.json");
    fs::remove_file(&file).expect("the file");
    again.keep(&recalled);
    assert!(
        !file.exists(),
        "the TVs recalled were written again unchanged"
    );
    let _ = fs::remove_dir_all(&folder);
}
