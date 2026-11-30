//! The daemon's cycle, the model it draws and the record it keeps, as
//! its tests read them.

use super::*;

#[test]
fn a_journal_line_names_the_mac_as_written_and_stays_one_line() {
    let act = Act::Reserve {
        mac: acts::Mac::parse("02:00:00:00:00:01").expect("a MAC"),
        address: "10.0.0.31".parse().expect("an address"),
    };
    for failure in [
        Failure::Refused("held by kitchen\neero: forged".into()),
        Failure::Unknown("held by kitchen\neero: forged".into()),
    ] {
        let line = journal_line(&act, &failure);
        assert!(
            !line.contains('\n'),
            "a reason's line break wrote a journal entry of its own: {line:?}"
        );
        assert!(
            line.contains("02:00:00:00:00:01"),
            "the journal wrote the MAC otherwise than the CLI does: {line:?}"
        );
    }
}

fn contract(file: &str) -> Value {
    let path = format!("{}/contract/{file}", env!("CARGO_MANIFEST_DIR"));
    let answer: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    answer["data"].clone()
}

fn answers() -> Answers {
    Answers {
        network: contract("network.json"),
        devices: contract("net.devices.json"),
        ..Answers::default()
    }
}

const FIRST: &str = "2026-11-07T22:54:43Z";
const LATER: &str = "2026-11-07T23:00:00Z";
const LATER_STILL: &str = "2026-11-07T23:05:00Z";

fn unreachable() -> Heard {
    Heard::Unreachable("couldn't reach eero: timed out".into())
}

fn record_folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("eero-daemon-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("a folder for the test");
    folder
}

#[test]
fn a_failed_write_is_tried_again_by_a_cycle_that_drew_nothing() {
    let folder = record_folder("retried");
    let file = folder.join("home-network.json");
    let model = next_model(None, &answers(), &Heard::Answered, FIRST).expect("a model");
    // A folder in the record's place fails the rename, as a full disk
    // fails a write partway through.
    fs::create_dir_all(file.join("in-the-way")).expect("a folder in the record's place");
    let mut record = Record::at(file.clone());
    let failed = recorded(&mut record, Some(&model), Some(&model)).expect("the folder stayed");
    assert!(failed.is_some(), "the failed write wasn't said");
    fs::remove_dir_all(&file).expect("the way cleared");
    let again = recorded(&mut record, None, Some(&model)).expect("the folder stayed");
    assert!(
        again
            .as_deref()
            .is_some_and(|said| said.contains("kept again")),
        "a cycle that drew nothing didn't try the failed write again: {again:?}"
    );
    assert_eq!(
        fs::read_to_string(&file).expect("the record written again"),
        line(&model),
        "the record tried again isn't the model the daemon holds"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_cycle_that_drew_nothing_leaves_a_kept_record_be() {
    let folder = record_folder("unmoved");
    let file = folder.join("home-network.json");
    let model = next_model(None, &answers(), &Heard::Answered, FIRST).expect("a model");
    let mut record = Record::at(file.clone());
    recorded(&mut record, Some(&model), Some(&model)).expect("the folder stayed");
    fs::remove_file(&file).expect("the record taken away");
    recorded(&mut record, None, Some(&model)).expect("the folder stayed");
    assert!(
        !file.exists(),
        "a cycle that drew nothing wrote a record that hadn't failed"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn there_is_no_model_until_eero_first_answers() {
    assert_eq!(next_model(None, &answers(), &unreachable(), FIRST), None);
    let model = next_model(None, &answers(), &Heard::Answered, FIRST).unwrap();
    assert_eq!(model.read, FIRST);
    assert_eq!(model.cloud.state, CloudState::Answering);
    assert_eq!(model.cloud.since, FIRST);
}

#[test]
fn answering_on_keeps_since_and_moves_read() {
    let first = next_model(None, &answers(), &Heard::Answered, FIRST).unwrap();

    let later = next_model(Some(&first), &answers(), &Heard::Answered, LATER).unwrap();

    assert_eq!(later.read, LATER);
    assert_eq!(later.cloud.since, FIRST);
}

#[test]
fn unreachable_keeps_the_last_figures_and_says_since_when_and_why() {
    let first = next_model(None, &answers(), &Heard::Answered, FIRST).unwrap();

    let out = next_model(Some(&first), &Answers::default(), &unreachable(), LATER).unwrap();
    let still = next_model(Some(&out), &Answers::default(), &unreachable(), LATER_STILL);

    assert_eq!(out.read, FIRST, "read is when eero last answered");
    assert_eq!(out.nodes, first.nodes);
    assert_eq!(out.cloud.state, CloudState::Unreachable);
    assert_eq!(out.cloud.since, LATER);
    assert_eq!(
        out.cloud.reason.as_deref(),
        Some("couldn't reach eero: timed out")
    );
    assert_eq!(
        still.as_ref(),
        Some(&out),
        "nothing changed, so nothing is written"
    );
}

#[test]
fn answering_again_after_an_outage_starts_a_new_since() {
    let first = next_model(None, &answers(), &Heard::Answered, FIRST).unwrap();
    let out = next_model(Some(&first), &answers(), &unreachable(), LATER).unwrap();

    let back = next_model(Some(&out), &answers(), &Heard::Answered, LATER_STILL).unwrap();

    assert_eq!(back.cloud.state, CloudState::Answering);
    assert_eq!(back.cloud.since, LATER_STILL);
    assert_eq!(back.cloud.reason, None);
}

#[test]
fn signed_out_keeps_the_last_figures_and_says_how_to_sign_in() {
    let first = next_model(None, &answers(), &Heard::Answered, FIRST).unwrap();
    let reason = "eero's session aged and couldn't be refreshed: run `eero sign-in`";

    let out = next_model(
        Some(&first),
        &answers(),
        &Heard::SignedOut(reason.into()),
        LATER,
    );

    let out = out.unwrap();
    assert_eq!(out.read, FIRST);
    assert_eq!(out.cloud.state, CloudState::SignedOut);
    assert_eq!(out.cloud.since, LATER);
    assert_eq!(out.cloud.reason.as_deref(), Some(reason));
}

#[test]
fn a_speed_test_runs_until_eero_has_figures_as_new_or_its_time_is_up() {
    let asked = 1_794_091_483;
    let at = time::from_unix;
    assert_eq!(
        testing(Some(asked), Some(&at(asked - 3600)), asked + 60),
        Some(asked),
        "eero's last test is the one before, so this one still runs"
    );
    assert_eq!(
        testing(Some(asked), Some(&at(asked + 40)), asked + 60),
        None,
        "eero has this test's figures"
    );
    assert_eq!(
        testing(
            Some(asked),
            Some(&at(asked - 3600)),
            asked + TESTING_AT_MOST
        ),
        None,
        "eero never gave figures, so after a while it isn't said to run"
    );
    assert_eq!(
        testing(None, Some(&at(asked)), asked),
        None,
        "none was asked"
    );
}

#[test]
fn the_usage_window_is_the_last_day_by_hour() {
    assert_eq!(
        usage_window(1_794_091_483),
        "start=2026-11-06T22:44:43Z&end=2026-11-07T22:44:43Z&cadence=hourly"
    );
}
