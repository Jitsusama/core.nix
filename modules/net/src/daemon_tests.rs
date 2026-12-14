use std::fs;
use std::path::PathBuf;

use serde_json::json;

use super::{KeptTvs, away_at_start, listed_short};
use crate::sources::samsung::{self, tests::MAC, tests::answer};
use crate::time;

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
fn a_start_is_away_only_where_a_fresh_record_before_it_says_so() {
    let folder = folder("away");
    let record = folder.join("network.json");
    let now = time::now();
    let written = |collected: u64| {
        let unheard = |name| {
            json!({"name": name, "what": "", "state": "unreachable",
                                    "since": collected - 120})
        };
        let network = json!({"schema": crate::model::SCHEMA, "collected_at": collected,
                             "sources": [unheard("modem"), unheard("switch")],
                             "devices": [], "links": []});
        fs::write(&record, network.to_string()).expect("the record");
        away_at_start(&record)
    };
    assert!(!away_at_start(&record), "no record started away");
    assert!(written(now), "a fresh record saying away started at home");
    assert!(!written(now - 600), "a stale record started away");
    fs::write(&record, "{").expect("the record");
    assert!(
        !away_at_start(&record),
        "a record that won't read started away"
    );
    let _ = fs::remove_dir_all(&folder);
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
