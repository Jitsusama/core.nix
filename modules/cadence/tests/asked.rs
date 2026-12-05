//! `cadence axes --asked WORDS [--rank RANK]...` over a stand-in account:
//! his open pains and the musts a session filed, read from cadence's own
//! records as cadence-spec reads them for the launcher's Asked For, so a
//! pain is open there exactly while the hour holds it open, and a ledger
//! caught half-written is never served as most of what he asked for gone.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::{Value, json};

const WORDS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/words.json");

/// 12:00 on 26 November 2026, Toronto time, in seconds.
const NOON: i64 = 1_795_712_400;

/// `cadence axes --asked` run over the account in `folder` with `ranks`
/// after the words, and nothing it reads by command able to run, so only
/// the files there count.
fn asked(folder: &Path, ranks: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cadence"))
        .args(["axes", "--asked", WORDS])
        .args(ranks)
        .env("HOME", folder)
        .env("XDG_STATE_HOME", folder.join("state"))
        .env("XDG_DATA_HOME", folder.join("data"))
        .env_remove("PI_CODING_AGENT_DIR")
        .env("PATH", "")
        .output()
        .expect("cadence runs")
}

/// What `ran` printed, which is one line of JSON whenever it ends well.
fn made(ran: &Output) -> Value {
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "cadence failed: {said}");
    serde_json::from_slice(&ran.stdout).expect("one line of JSON")
}

/// The key of each row of `made`, in the order served.
fn keys(made: &Value) -> Vec<&str> {
    let rows = made["rows"].as_array().map_or(&[][..], Vec::as_slice);
    rows.iter().filter_map(|row| row["key"].as_str()).collect()
}

/// A pain of his in the misses ledger, said at `second` of one minute.
fn pain(second: u8, words: &str, owner: &str, more: &Value) -> String {
    let mut pain = json!({"at": format!("2026-11-26T12:00:{second:02}-05:00"), "words": words,
        "what": format!("{words}, as its owner put it"), "owner": owner});
    for (key, value) in more.as_object().into_iter().flatten() {
        pain[key] = value.clone();
    }
    pain.to_string()
}

/// A finding of cadence's ledger, open, as `kind` filed with `evidence`.
fn finding(key: &str, kind: &str, evidence: &str) -> Value {
    json!({"key": key, "owner": "OTHER1", "first": "2026-11-26", "last": "2026-11-26",
        "last_to": NOON, "due": NOON, "words": "close the hole", "axis": "security",
        "evidence": evidence, "fell_when": "", "open": true, "told": null, "late": false,
        "kind": kind})
}

#[test]
fn his_open_pains_and_filed_musts_are_read_from_cadences_own_records() {
    let account = tempfile::tempdir().expect("a stand-in account");
    let folder = account.path();
    let misses = folder.join("state/mission/misses.jsonl");
    let hour = folder.join("state/cadence/hour.json");

    let none = made(&asked(folder, &[]));
    assert_eq!(
        (&none["head"]["said"], none["rows"].as_array().map(Vec::len)),
        (&json!("nothing you asked for is open"), Some(0)),
        "an account with no record of a pain: {none}"
    );

    fs::create_dir_all(misses.parent().expect("its folder")).expect("a mission folder");
    fs::create_dir_all(hour.parent().expect("its folder")).expect("cadence's folder");
    let check = json!({"check": "bar::opens_in_a_frame"});
    let said_none = json!({"none": "a kindness", "none_at_ms": 1});
    let lines = [
        pain(1, "the bar is slow", "HOLDER", &json!({})),
        pain(2, "the bar hid", "HOLDER", &check),
        pain(3, "once carried", "OTHER1", &json!({"carried": true})),
        pain(4, "said none", "OTHER1", &said_none),
        pain(5, "the two of them", "OTHER1", &json!({})),
    ];
    fs::write(&misses, lines.join("\n") + "\n").expect("the misses");
    let must = finding(
        "security:hole",
        "hole",
        "filed by OTHER1 with `cadence owe`",
    );
    let drag = finding("hour:slow", "drag", "the hour's card");
    let ledger = hour.with_file_name("findings.jsonl");
    fs::write(&ledger, format!("{must}\n{drag}\n")).expect("cadence's ledger");

    let whole = made(&asked(folder, &[]));
    assert_eq!(
        keys(&whole),
        [
            "row:asked:OTHER1",
            "row:asked:OTHER1:1795712403",
            "row:asked:OTHER1:1795712405",
            "row:asked:OTHER1:must:security:hole",
            "row:asked:HOLDER",
            "row:asked:HOLDER:1795712401",
            "row:asked:HOLDER:1795712402",
        ],
        "with nothing kept by the hour: a pain once carried into the asks list wasn't open, \
         one its owner said none was, a line of the hour's own was taken for a must, or the \
         seat with the most open didn't lead: {whole}"
    );
    assert_eq!(
        (&whole["head"]["said"], &whole["head"]["glyph"]),
        (&json!("5 of 5 with no one on it"), &json!("failed")),
        "a seat with no session on this machine read as on it: {whole}"
    );

    let ranked = made(&asked(folder, &["--rank", "typing=HOLDER"]));
    assert_eq!(
        keys(&ranked)[0],
        "row:asked:HOLDER",
        "a seat his order covers didn't lead: {ranked}"
    );

    // The hour hasn't listed the pain with a fix named, nor told him it's
    // fixed, as when its fix was named since the hour last kept: it stays.
    let open = ["the bar is slow, as its owner put it · HOLDER"];
    fs::write(&hour, json!({"open": open}).to_string()).expect("the hour's record");
    let unjudged = made(&asked(folder, &[]));
    assert_eq!(
        keys(&unjudged).len(),
        7,
        "a pain with a fix named that the hour hasn't judged yet left: {unjudged}"
    );

    // The hour has told him it's fixed, as that fix has merged and runs
    // here, so it leaves; the one with none named stays.
    let told = ["the bar hid, as its owner put it"];
    let seen = json!({"open": open, "told": told}).to_string();
    fs::write(&hour, &seen).expect("the hour's record");
    let fixed = made(&asked(folder, &[]));
    assert_eq!(
        keys(&fixed)[4..],
        ["row:asked:HOLDER", "row:asked:HOLDER:1795712401"],
        "a pain the hour told him is fixed stayed, or one with no fix named left: {fixed}"
    );
    assert_eq!(
        fs::read_to_string(&hour).expect("the hour's record"),
        seen,
        "Asked For wrote to what the hour kept"
    );

    // The hour holds it caught, its fix having run before any hour listed
    // it open, so the hour never told him of it: it leaves the same, by
    // the check it names or, as an earlier hour kept it, its name alone.
    let by_check = ["the bar hid, as its owner put it\tbar::opens_in_a_frame"];
    for caught in [&by_check, &told] {
        let caught = json!({"open": open, "caught": caught}).to_string();
        fs::write(&hour, caught).expect("the hour's record");
        let held = made(&asked(folder, &[]));
        assert_eq!(
            keys(&held)[4..],
            ["row:asked:HOLDER", "row:asked:HOLDER:1795712401"],
            "a pain the hour holds caught stayed: {held}"
        );
    }
    // Caught by another check than the one it names now, it stays.
    let by_another = ["the bar hid, as its owner put it\tbar::closes"];
    let caught = json!({"open": open, "caught": by_another}).to_string();
    fs::write(&hour, caught).expect("the hour's record");
    let renamed = made(&asked(folder, &[]));
    assert_eq!(
        keys(&renamed).len(),
        7,
        "a pain left on a check it no longer names: {renamed}"
    );

    // With the hour's record unreadable nothing says a named fix runs,
    // so its pain stays rather than read as fixed.
    fs::write(&hour, "{").expect("the hour's record torn");
    let unkept = made(&asked(folder, &[]));
    assert_eq!(keys(&unkept).len(), 7, "{unkept}");
}

#[test]
fn a_ledger_that_cant_be_read_whole_keeps_the_last_rows() {
    let account = tempfile::tempdir().expect("a stand-in account");
    let folder = account.path();
    let misses = folder.join("state/mission/misses.jsonl");
    let ledger = folder.join("state/cadence/findings.jsonl");
    let hour = ledger.with_file_name("hour.json");
    fs::create_dir_all(misses.parent().expect("its folder")).expect("a mission folder");
    fs::create_dir_all(hour.parent().expect("its folder")).expect("cadence's folder");
    let whole = pain(1, "the bar is slow", "HOLDER", &json!({})) + "\n";

    // A line caught half-written.
    fs::write(&misses, format!("{whole}{{\"at\": ")).expect("a torn ledger");
    let torn = asked(folder, &[]);
    // The ledger emptied beside an hour's record that won't read, which
    // can't say what it listed open.
    fs::write(&hour, "{").expect("the hour's record torn");
    fs::write(&misses, "").expect("the ledger emptied");
    let unkept = asked(folder, &[]);
    // The ledger emptied, then gone, under a miss the hour last listed
    // open, and then a folder, which can't be read as a file.
    let open = ["the bar is slow, as its owner put it · HOLDER"];
    fs::write(&hour, json!({"open": open}).to_string()).expect("the hour's record");
    fs::write(&misses, "").expect("the ledger emptied");
    let emptied = asked(folder, &[]);
    fs::remove_file(&misses).expect("the ledger gone");
    let gone = asked(folder, &[]);
    fs::create_dir_all(&misses).expect("a misses ledger that can't be read");
    let unreadable = asked(folder, &[]);
    // The misses whole again, and cadence's ledger a folder.
    fs::remove_dir(&misses).expect("the folder gone");
    fs::write(&misses, whole).expect("the ledger whole");
    fs::create_dir_all(&ledger).expect("a ledger that can't be read");
    let unread = asked(folder, &[]);
    for ran in [torn, unkept, emptied, gone, unreadable, unread] {
        let said = String::from_utf8_lossy(&ran.stderr).into_owned();
        assert_eq!(
            made(&ran),
            json!({"keep": true, "head": {"key": "head:asked", "place": "asked",
                "said": "can't read what you asked for now", "glyph": "failed"}}),
            "a ledger unread wasn't a headline saying so with the last rows kept, never \
             a failure that leaves Asked For waiting on it for good: {said}"
        );
        assert!(said.contains("unread"), "the journal isn't told: {said}");
    }
}

#[test]
fn a_flag_it_does_not_take_is_asked_wrongly() {
    let account = tempfile::tempdir().expect("a stand-in account");
    let ran = asked(account.path(), &["--order", "typing=HOLDER"]);
    assert_eq!(
        ran.status.code(),
        Some(64),
        "{}",
        String::from_utf8_lossy(&ran.stderr)
    );
}
