use std::fs;
use std::path::PathBuf;

use serde_json::{Value, json};

use super::{
    GRACE, KeptTvs, away_at_start, heard_at_start, listed_short, met_as_away, switch_heard,
};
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

#[test]
fn a_round_is_met_as_away_only_once_no_round_has_heard_home_lately() {
    const NOW: u64 = 1_800_000_000;
    let cases = [
        ("this round heard home", false, Some(NOW), false),
        (
            "one missed read after a round heard home",
            false,
            Some(NOW - 70),
            false,
        ),
        (
            "the last round in the grace",
            false,
            Some(NOW - GRACE),
            false,
        ),
        (
            "two rounds running heard neither",
            false,
            Some(NOW - GRACE - 1),
            true,
        ),
        ("no round ever heard home", false, None, true),
        (
            "a lid closed at home opened hours on",
            false,
            Some(NOW - 6 * 3600),
            true,
        ),
        (
            "a round heard ahead of the clock",
            false,
            Some(NOW + 60),
            true,
        ),
        ("the last record said away", true, Some(NOW), true),
    ];
    let wrong: Vec<&str> = cases
        .iter()
        .filter(|(_, away, home_at, want)| met_as_away(*away, *home_at, NOW) != *want)
        .map(|(case, ..)| *case)
        .collect();
    assert!(
        wrong.is_empty(),
        "a round's TVs were met wrongly where {wrong:?}"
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
        })
    };
    let answering = |read_at| report(switch::SCHEMA, read_at, SourceState::Answering);
    let cases = [
        ("written this round", answering(NOW - 20), true),
        (
            "written at the end of the grace",
            answering(NOW - GRACE),
            true,
        ),
        (
            "left from before a suspend",
            answering(NOW - GRACE - 1),
            false,
        ),
        ("written ahead of the clock", answering(NOW + 1), false),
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
    let written = |modem: &str, switch: &str| {
        let source = |name, state| json!({"name": name, "what": "", "state": state});
        json!({"schema": SCHEMA, "collected_at": AT,
               "sources": [source("eero", "answering"), source("modem", modem),
                           source("switch", switch)],
               "devices": [], "links": []})
        .to_string()
    };
    let cases = [
        (
            "the modem alone",
            written("answering", "unreachable"),
            Some(AT),
        ),
        (
            "the switch alone",
            written("unreachable", "answering"),
            Some(AT),
        ),
        (
            "neither, eero answering",
            written("unreachable", "signed-out"),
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
        "02:00:00:00:00\n01",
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
