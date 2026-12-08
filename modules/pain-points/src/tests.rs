//! A read from end to end over hand-built logs, a Chrome history and a
//! state in a scratch folder: what reaches the day file and the state,
//! which logs are his, and the day, offset and journal lines read.

use super::*;

#[test]
fn nothing_typed_or_answered_reaches_the_day_file_the_state_or_the_journal() {
    let root = env::temp_dir().join(format!("pain-points-{}", std::process::id()));
    let folder = root.join("sessions/--home-someone-src-a-secret-project--");
    fs::create_dir_all(&folder).expect("a scratch folder");
    // 2026-11-11 16:00 UTC; the day is counted in UTC, as `date` here
    // says nothing.
    let at: i64 = 1_794_412_800_000;
    let line = |value: serde_json::Value| value.to_string() + "\n";
    let typed = |enter: i64, delivered: &str| {
        line(serde_json::json!({
            "type": "message", "id": "a", "parentId": null, "timestamp": delivered,
            "message": {"role": "user", "timestamp": enter, "content": [
                {"type": "text", "text": "use the token sk-FAKE-7QEY1S-0001 now"}]}
        }))
    };
    let begun = serde_json::json!({"type": "session", "version": 3, "id": "01a2-b3",
        "timestamp": "2026-11-11T16:00:00.000Z", "cwd": "/home/someone/a-secret-project"});
    let log = line(begun)
        + &typed(at, "2026-11-11T16:00:20.000Z")
        + &line(serde_json::json!({
            "type": "message", "id": "b", "parentId": "a",
            "timestamp": "2026-11-11T16:00:23.000Z",
            "message": {"role": "assistant", "timestamp": at + 21_000, "durationMs": 2000,
                "stopReason": "toolUse", "content": [
                    {"type": "text", "text": "sk-FAKE-7QEY1S-0002"},
                    {"type": "toolCall", "arguments": {"command": "sk-FAKE-7QEY1S-0003"}}]}
        }))
        + &line(serde_json::json!({
            "type": "message", "id": "c", "parentId": "b",
            "timestamp": "2026-11-11T16:00:24.000Z",
            "message": {"role": "toolResult", "timestamp": at + 24_000,
                "content": [{"type": "text", "text": "sk-FAKE-7QEY1S-0004"}]}
        }))
        + &typed(at + 60_000, "2026-11-11T16:01:00.000Z");
    fs::write(folder.join("2026-11-11T16-00-00-000Z_0001.jsonl"), log).expect("a log");
    let profile = root.join("chrome/Default");
    fs::create_dir_all(&profile).expect("a profile");
    chrome::tests::history(
        &profile.join("History"),
        &[
            chrome::Visit {
                at,
                transition: 0x3000_0008,
            },
            chrome::Visit {
                at: at + 30_000,
                transition: 0x3000_0008,
            },
        ],
    );
    let run = Run {
        trials: None,
        sessions: root.join("sessions"),
        chrome: root.join("chrome"),
        journalctl: root.join("no-journalctl"),
        date: root.join("no-date"),
        state: root.join("state"),
        at,
    };
    let said = read(&run).expect("the run reads");
    let day = fs::read_to_string(root.join("state/2026-11-11.jsonl")).expect("a day file");
    let state = fs::read_to_string(root.join("state/pi-logs.json")).expect("a state");
    fs::remove_dir_all(&root).expect("the scratch folder goes");
    assert!(
        said.contains("of 2 messages") && day.contains("\"place\":\"pi\""),
        "both messages were counted and the wait named: {said} / {day}"
    );
    assert!(
        day.contains("\"session\":\"01a2-b3\""),
        "the wait names the session it was in: {day}"
    );
    assert!(
        said.contains("1 go in Chrome") && day.contains("\"place\":\"chrome\""),
        "the reloads were named: {said} / {day}"
    );
    for kept in [&said, &day, &state] {
        assert!(
            !kept.contains("FAKE"),
            "nothing typed or answered is kept: {kept}"
        );
        assert!(
            !kept.contains("secret"),
            "no session's folder is kept: {kept}"
        );
    }
}

#[test]
fn a_state_another_build_kept_is_read_anew() {
    let root = env::temp_dir().join(format!("pain-points-reader-{}", std::process::id()));
    let folder = root.join("sessions/--home-someone--");
    fs::create_dir_all(&folder).expect("a scratch folder");
    let at: i64 = 1_794_412_800_000;
    let log = serde_json::json!({
        "type": "message", "id": "a", "parentId": null,
        "timestamp": "2026-11-11T16:00:00.000Z",
        "message": {"role": "user", "timestamp": at, "content": "go"}
    })
    .to_string()
        + "\n";
    let name = "2026-11-11T16-00-00-000Z_0001.jsonl";
    fs::write(folder.join(name), &log).expect("a log");
    let state = root.join("pi-logs.json");
    let read_through = serde_json::json!({name: {"end": log.len(), "open": false, "turns": []}});
    let turns = |kept: &serde_json::Value, reader: &str| {
        fs::write(&state, kept.to_string()).expect("a state");
        let logs = follow_pi(&root.join("sessions"), &state, 0, reader).expect("it reads");
        logs.get(name).map_or(0, |log| log.turns.len())
    };
    let kept = serde_json::json!({"reader": "/nix/store/a-pain-points", "logs": read_through});
    assert_eq!(
        turns(&kept, "/nix/store/a-pain-points"),
        0,
        "the build that kept it goes on from where it read to"
    );
    assert_eq!(
        turns(&kept, "/nix/store/b-pain-points"),
        1,
        "another build may count a turn otherwise, so it reads the log again"
    );
    assert_eq!(
        turns(&read_through, "/nix/store/b-pain-points"),
        1,
        "a state that names no build is read again"
    );
    fs::remove_dir_all(&root).expect("the scratch folder goes");
}

#[test]
fn a_session_begun_in_a_quests_scratch_tmp_is_an_agents_lab_not_his() {
    let root = env::temp_dir().join(format!("pain-points-lab-{}", std::process::id()));
    let at: i64 = 1_794_412_800_000;
    let scratch = "/home/someone/.cache/pi/agentic-harness.pi/quest-workspace/QEST-1-A";
    let log = |cwd: Option<&str>| {
        [
            serde_json::json!({"type": "session", "version": 3, "id": "s",
                "timestamp": "2026-11-11T16:00:00.000Z", "cwd": cwd}),
            serde_json::json!({"type": "message", "id": "a", "parentId": null,
                "timestamp": "2026-11-11T16:00:00.000Z",
                "message": {"role": "user", "timestamp": at, "content": "go"}}),
        ]
        .map(|line| line.to_string() + "\n")
        .concat()
    };
    for (name, cwd) in [
        ("lab.jsonl", Some(format!("{scratch}/tmp"))),
        ("lab-below.jsonl", Some(format!("{scratch}/tmp/rd"))),
        (
            "orchestrator.jsonl",
            Some(format!("{scratch}/agentic-harness.pi")),
        ),
        ("system-tmp.jsonl", Some("/tmp".to_owned())),
        ("home-tmp.jsonl", Some("/home/someone/src/tmp".to_owned())),
        ("no-cwd.jsonl", None),
    ] {
        let folder = root.join("sessions").join("sessions");
        fs::create_dir_all(&folder).expect("a scratch folder");
        fs::write(folder.join(name), log(cwd.as_deref())).expect("a log");
    }
    let logs =
        follow_pi(&root.join("sessions"), &root.join("pi-logs.json"), 0, "r").expect("reads");
    fs::remove_dir_all(&root).expect("the scratch folder goes");
    let names: Vec<&str> = logs.keys().map(String::as_str).collect();
    assert_eq!(
        names,
        [
            "home-tmp.jsonl",
            "no-cwd.jsonl",
            "orchestrator.jsonl",
            "system-tmp.jsonl"
        ],
        "an agent's lab drives pi as he would; any other tmp, or no header, is his"
    );
}

#[test]
fn the_offset_reads_from_date_s_own_form() {
    assert_eq!(offset_of("-0500\n"), Some(-18_000));
    assert_eq!(offset_of("+0530"), Some(19_800));
    assert_eq!(offset_of("EST"), None);
}

#[test]
fn a_day_is_named_and_begun_in_local_time() {
    // 2026-11-12 03:30 UTC is still the 11th at 22:30 in Toronto.
    let at = 1_794_454_200_000;
    assert_eq!(
        local_day(at, -18_000),
        ("2026-11-11".to_string(), 1_794_373_200_000)
    );
    assert_eq!(
        local_day(at, 0),
        ("2026-11-12".to_string(), 1_794_441_600_000)
    );
}

#[test]
fn a_journal_entry_gives_its_time_and_message() {
    let line = r#"{"__REALTIME_TIMESTAMP":"1794455125123456","MESSAGE":"  INFO qml: launcher: opening usable 195 ms from the chord, its longest stall 48 ms","_PID":"1"}"#;
    let (at, message) = journal_entry(line).expect("the entry reads");
    assert_eq!(at, 1_794_455_125_123);
    assert_eq!(pain::usable_of(&message), Some(195.0));
    let coloured = r#"{"__REALTIME_TIMESTAMP":"1000","MESSAGE":[27,91,51,50,109,104,105]}"#;
    assert_eq!(
        journal_entry(coloured),
        Some((1, "\u{1b}[32mhi".to_string()))
    );
    assert_eq!(journal_entry(r#"{"MESSAGE":"no time"}"#), None);
    assert_eq!(
        journal_entry(r#"{"__REALTIME_TIMESTAMP":"1","MESSAGE":[300]}"#),
        None
    );
}
