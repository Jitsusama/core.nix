//! `cadence hour` over a stand-in account holding one of Joel's misses,
//! whose check names a repository the run was given no checkout of: only
//! the run that sends the card may keep the hour or owe anyone its drag,
//! since a look by hand, missing the timer's checkouts, reads differently.
//!
//! Long because every case runs the whole hour over the one stand-in
//! account these helpers make, which a split would copy or move to a
//! folder of its own.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output};

/// One miss whose check merged in World, which a run without World's
/// checkout can't see, so it reads the miss as open.
const MISS: &str = r#"{"at": "2026-11-14T11:15:00-05:00", "words": "the notice stayed up", "what": "the backup notice stayed up after later runs succeeded", "owner": "88LQC0", "check": "world #2450001"}"#;

/// `cadence hour` with `args` over the account in `folder`, with nothing it
/// reads by command able to run, so only the files there count: an hour
/// given a realm reads the spend watch's files in the runtime folder,
/// which were the real machine's while that folder was left as it came.
fn hour(folder: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cadence"))
        .arg("hour")
        .args(args)
        .env("HOME", folder)
        .env("XDG_STATE_HOME", folder.join("state"))
        .env("XDG_DATA_HOME", folder.join("data"))
        .env("XDG_CONFIG_HOME", folder.join("config"))
        .env("XDG_RUNTIME_DIR", folder.join("run"))
        .env("PATH", "")
        .output()
        .expect("cadence runs")
}

fn account() -> tempfile::TempDir {
    let account = tempfile::tempdir().expect("a stand-in account");
    let mission = account.path().join("state/mission");
    fs::create_dir_all(&mission).expect("a mission folder");
    fs::write(mission.join("misses.jsonl"), format!("{MISS}\n")).expect("the misses");
    fs::create_dir_all(
        account
            .path()
            .join("state/pi/agentic-harness.pi/mesh-workflow/messages"),
    )
    .expect("the mesh's messages folder");
    account
}

/// The timer's hour over the account in `folder`, its standard output a
/// file standing in for the journal, with `JOURNAL_STREAM` naming that
/// file as systemd names its stream, or else another file; with what
/// it wrote there.
fn timer_hour(folder: &Path, named_out: bool) -> (Output, String) {
    use std::os::unix::fs::MetadataExt;
    let journal = folder.join("journal");
    let stream = fs::File::create(&journal).expect("a stand-in journal");
    let other = folder.join("another stream");
    fs::write(&other, "").expect("another stream");
    let named = fs::metadata(if named_out { &journal } else { &other }).expect("its inode");
    let ran = Command::new(env!("CARGO_BIN_EXE_cadence"))
        .args(["hour", "--to", "WCJQSG"])
        .env("HOME", folder)
        .env("XDG_STATE_HOME", folder.join("state"))
        .env("XDG_DATA_HOME", folder.join("data"))
        .env("XDG_CONFIG_HOME", folder.join("config"))
        .env("PATH", "")
        .env("JOURNAL_STREAM", format!("{}:{}", named.dev(), named.ino()))
        .stdout(stream)
        .output()
        .expect("cadence runs");
    let written = fs::read_to_string(&journal).expect("the stand-in journal");
    (ran, written)
}

/// The timer's hour, its output the journal, says where the card is kept
/// rather than writing about 100 kB into the journal each hour, and keeps
/// it there first, so a run failing before the card is sent, here on a
/// ledger it can't lock, still leaves it. A stream named for another
/// file isn't the journal, and gets the card whole.
#[test]
fn the_timer_s_hour_writes_where_its_card_is_not_the_card_to_the_journal() {
    let pointer = "cadence: the hour's card, ";
    let sound = account();
    let (ran, written) = timer_hour(sound.path(), true);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "cadence failed: {said}");
    let kept = fs::read_to_string(sound.path().join("state/cadence/hour.txt"))
        .expect("the card wasn't kept");
    assert!(
        written.starts_with(pointer) && written.trim_end().ends_with("hour.txt"),
        "the journal wasn't told where the card is kept: {written}"
    );
    assert!(
        kept.starts_with("cadence hour at ") && !written.contains("cadence hour at "),
        "the whole card went into the journal, or wasn't kept: {written}"
    );

    let unlocked = account();
    let folder = unlocked.path().join("state/cadence");
    fs::create_dir_all(folder.join("findings.jsonl.lock")).expect("a lock that won't open");
    let (ran, written) = timer_hour(unlocked.path(), true);
    assert!(!ran.status.success(), "a ledger it couldn't lock was taken");
    let kept = fs::read_to_string(folder.join("hour.txt")).unwrap_or_default();
    assert!(
        written.starts_with(pointer) && kept.starts_with("cadence hour at "),
        "a run failing before the card was sent left it nowhere: {written:?} {kept:?}"
    );

    // A folder where the card goes, which no file can be written over.
    let unwritable = account();
    let card = unwritable.path().join("state/cadence/hour.txt");
    fs::create_dir_all(card.join("in the way")).expect("a folder in the card's place");
    let (_, written) = timer_hour(unwritable.path(), true);
    assert!(
        written.starts_with("cadence hour at "),
        "a card that couldn't be kept wasn't written to the journal whole: {written}"
    );

    let elsewhere = account();
    let (ran, written) = timer_hour(elsewhere.path(), false);
    assert!(ran.status.success(), "cadence failed");
    assert!(
        written.starts_with("cadence hour at "),
        "a stream named for another file was taken for the journal: {written}"
    );
}

/// An hour says what it read from disk as it ends, in one line of its
/// journal, so a run is judged with no sampler beside it; one that
/// fails says it too.
#[test]
fn an_hour_says_what_it_read_from_disk_as_it_ends() {
    let said_once = |ran: &Output| {
        let said = String::from_utf8_lossy(&ran.stderr);
        let lines: Vec<&str> = said
            .lines()
            .filter(|line| line.starts_with("cadence: the hour read from disk "))
            .collect();
        assert!(
            matches!(lines[..], [line] if line.contains("(read_bytes ") && line.contains(", rchar ")),
            "the hour didn't say once what it read from disk and asked to read: {said}"
        );
    };
    let sound = account();
    let ran = hour(sound.path(), &[]);
    assert!(ran.status.success(), "cadence failed");
    said_once(&ran);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("; while these were read: the sessions' calls "),
        "the hour didn't say what it read while it read the sessions' calls: {said}"
    );
    let unlocked = account();
    let folder = unlocked.path().join("state/cadence");
    fs::create_dir_all(folder.join("findings.jsonl.lock")).expect("a lock that won't open");
    let (ran, _) = timer_hour(unlocked.path(), true);
    assert!(!ran.status.success(), "a ledger it couldn't lock was taken");
    said_once(&ran);
}

/// Every file under `folder`, by its path inside it.
fn files(folder: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(at) = folders.pop() {
        for entry in fs::read_dir(&at).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else if let Ok(inside) = path.strip_prefix(folder) {
                found.push(inside.display().to_string());
            }
        }
    }
    found.sort();
    found
}

#[test]
fn a_look_by_hand_prints_the_card_and_keeps_and_tells_nothing() {
    let account = account();
    let before = files(account.path());

    let ran = hour(account.path(), &[]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "cadence failed: {said}");
    let card = String::from_utf8_lossy(&ran.stdout);
    assert!(
        card.contains("the backup notice stayed up after later runs succeeded · 88LQC0"),
        "the look didn't print the open miss: {card}"
    );
    assert!(
        !said.contains("the hour kept can't be read"),
        "a first hour, with nothing kept, said what it kept can't be read: {said}"
    );
    assert_eq!(
        files(account.path()),
        before,
        "a look by hand kept the hour, owed its drag or told someone, which only the \
         run sending the card may"
    );
}

#[test]
fn the_card_counts_the_pains_the_hearer_summed_up() {
    let account = account();
    let hearer = account.path().join("state/pain-points");
    fs::create_dir_all(&hearer).expect("the hearer's folder");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("a clock past 1970")
        .as_millis();
    fs::write(
        hearer.join("hour.json"),
        format!(r#"{{"at": {now}, "open": 3, "worst": "the bar hides", "troubles": []}}"#),
    )
    .expect("the hearer's summary");

    let ran = hour(account.path(), &[]);
    let card = String::from_utf8_lossy(&ran.stdout);
    assert!(
        card.contains("His pains:\n  ✕ pains Joel said that nobody has taken up: 3"),
        "the card didn't read the hearer's summary into its own row: {card}"
    );
}

/// A target its machine says why of is said for Joel, though the measure
/// is within it and so isn't listed, so the orchestrator carries him the
/// ruling behind it and he can overrule it: once, on one line, and again
/// only once it changes; one with no note says nothing.
#[test]
fn the_orchestrator_is_sent_why_a_noted_target_is_what_it_is_once_for_joel() {
    let account = account();
    let health = account.path().join("state/code-health");
    fs::create_dir_all(&health).expect("code-health's folder");
    let noted = |note: &str| {
        fs::write(
            health.join("hour.json"),
            serde_json::json!({"measures": [
                {"repo": "core", "measure": "suppressions", "now": 564, "target": 564,
                 "note": note},
                {"repo": "core", "measure": "long-files", "now": 50, "target": 98}]})
            .to_string(),
        )
        .expect("code-health's hour");
    };
    let messages = account
        .path()
        .join("state/pi/agentic-harness.pi/mesh-workflow/messages");
    // What the orchestrator is sent of the notes in one more hour.
    let told = || {
        let before = files(&messages);
        let ran = hour(account.path(), &["--to", "WCJQSG"]);
        assert!(
            ran.status.success(),
            "cadence failed: {}",
            String::from_utf8_lossy(&ran.stderr)
        );
        files(&messages)
            .iter()
            .filter(|file| !before.contains(file))
            .filter_map(|file| fs::read_to_string(messages.join(file)).ok())
            .filter(|text| text.contains("@WCJQSG") && text.contains("why the target for"))
            .collect::<Vec<String>>()
    };

    // A line break in a note is no line of the card's own.
    noted("held at 30 November's count,\nas WCJQSG ruled");
    let first = told();
    assert!(
        first.len() == 1
            && first[0].contains(
                "For Joel: why the target for suppressions in core is what it is: \
                 held at 30 November's count, as WCJQSG ruled"
            )
            && !first[0].contains("long-files in core is"),
        "the orchestrator wasn't sent the note, on one line, for the noted measure alone: \
         {first:?}"
    );
    let again = told();
    assert!(
        again.is_empty(),
        "a note already told was told again: {again:?}"
    );
    // An hour code-health's read can't be read is no note taken away.
    fs::write(health.join("hour.json"), "{\"measures\": [").expect("a torn hour");
    assert!(told().is_empty(), "an unread hour told a note");
    noted("held at 30 November's count,\nas WCJQSG ruled");
    let back = told();
    assert!(
        back.is_empty(),
        "a note told before an unread hour was told again: {back:?}"
    );
    // Nor is an hour its measure isn't read, as when a checkout won't give
    // its files.
    let unnoted = |measures: serde_json::Value| {
        fs::write(
            health.join("hour.json"),
            serde_json::json!({ "measures": measures }).to_string(),
        )
        .expect("code-health's hour");
    };
    unnoted(serde_json::json!([
        {"repo": "core", "measure": "long-files", "now": 50, "target": 98}]));
    assert!(told().is_empty(), "an hour without the measure told a note");
    noted("held at 30 November's count,\nas WCJQSG ruled");
    let returned = told();
    assert!(
        returned.is_empty(),
        "a note was told again when its measure came back: {returned:?}"
    );
    // One taken from a measure read, then given again, is told again.
    unnoted(serde_json::json!([
        {"repo": "core", "measure": "suppressions", "now": 564, "target": 564}]));
    assert!(told().is_empty(), "a measure with no note told one");
    noted("held at 30 November's count,\nas WCJQSG ruled");
    let given = told();
    assert!(
        given.len() == 1,
        "a note taken away and given again wasn't told: {given:?}"
    );
    noted("held at 564, the count of 30 November");
    let changed = told();
    assert!(
        changed.len() == 1 && changed[0].contains("is what it is: held at 564, the count"),
        "a changed note wasn't told: {changed:?}"
    );
}

/// A miss renamed in the ledger, or cut from it, leaves the misses unjudged
/// the hour it goes, since the hour can't say whether it was fixed; the
/// hour after reads the ledger as it now stands, so one rename doesn't
/// leave them unjudged for good.
#[test]
fn a_miss_gone_from_the_ledger_leaves_one_hour_unjudged() {
    let account = account();
    let kept = account.path().join("state/cadence");
    fs::create_dir_all(&kept).expect("cadence's folder");
    fs::write(
        kept.join("hour.json"),
        r#"{"open": ["the notice stayed up, as first written · 88LQC0",
                     "the backup notice stayed up after later runs succeeded · 88LQC0"]}"#,
    )
    .expect("last hour");

    let mut cards = Vec::new();
    for _ in 0..2 {
        let ran = hour(account.path(), &["--to", "WCJQSG"]);
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(ran.status.success(), "cadence failed: {said}");
        cards.push(String::from_utf8_lossy(&ran.stdout).into_owned());
        // Only the gone miss leaves what's carried; one still held stays.
        let carried = fs::read_to_string(kept.join("hour.json")).expect("the hour kept");
        assert!(
            carried.contains("after later runs succeeded"),
            "a miss the ledger still holds wasn't carried: {carried}"
        );
    }
    assert!(
        cards[0].contains("wasn't read whole"),
        "the hour a miss left the ledger judged the misses: {}",
        cards[0]
    );
    assert!(
        !cards[1].contains("wasn't read whole"),
        "the hour after still couldn't judge the misses: {}",
        cards[1]
    );
    assert!(
        !cards.concat().contains("as first written"),
        "the gone miss was told fixed or kept open: {cards:?}"
    );
}

/// A miss open last hour that its owner has since said was none leaves the
/// open misses with its reason shown, and Joel is never told it's fixed:
/// it wasn't, and nothing catches it if it comes back.
/// An account whose last hour carried the backup notice's miss open,
/// cadence's folder in it, and the time now in milliseconds, for its
/// owner's word on that miss since.
fn a_miss_open_last_hour() -> (tempfile::TempDir, std::path::PathBuf, u128) {
    let account = account();
    let kept = account.path().join("state/cadence");
    fs::create_dir_all(&kept).expect("cadence's folder");
    fs::write(
        kept.join("hour.json"),
        r#"{"open": ["the backup notice stayed up after later runs succeeded · 88LQC0"]}"#,
    )
    .expect("last hour");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("a clock past 1970")
        .as_millis();
    (account, kept, now)
}

#[test]
fn a_miss_said_none_closes_with_why_and_is_never_told_fixed() {
    let (account, kept, now) = a_miss_open_last_hour();
    let said = MISS.replace(
        r#""owner""#,
        &format!(r#""none": "a notice it meant to keep", "none_at_ms": {now}, "owner""#),
    );
    fs::write(
        account.path().join("state/mission/misses.jsonl"),
        format!("{said}\n"),
    )
    .expect("the miss said none");

    let ran = hour(account.path(), &["--to", "WCJQSG"]);
    let stderr = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "cadence failed: {stderr}");
    let card = String::from_utf8_lossy(&ran.stdout);
    assert!(
        card.contains("a notice it meant to keep") && !card.contains("For Joel"),
        "a miss said none was told fixed, or its reason wasn't shown: {card}"
    );
    // Judged, and none open: an hour that judged nothing would tell no one
    // it was fixed either, so the misses' own line says this one judged.
    assert!(
        card.contains(
            "✓ misses Joel found himself, with no check yet running here to catch the \
             next: 0, at most 0"
        ) && !card.contains("Why didn't our checks catch these?"),
        "a miss said none was still listed open, or the misses went unjudged: {card}"
    );
    let carried = fs::read_to_string(kept.join("hour.json")).expect("the hour kept");
    assert!(
        !carried.contains("after later runs succeeded"),
        "a miss said none was carried open: {carried}"
    );
}

/// A miss open last hour that its owner has since said was mended with
/// nothing to test leaves the open misses with how it was mended shown,
/// and Joel is never told a check now catches it: none does.
#[test]
fn a_miss_said_fixed_closes_with_how_and_is_never_told_caught() {
    let (account, kept, now) = a_miss_open_last_hour();
    let how = "the notice goes once a run succeeds";
    // Mended with nothing to test, it names no check: one beside the how
    // would still owe its fix's run.
    let said = MISS.replace(r#", "check": "world #2450001""#, "").replace(
        r#""owner""#,
        &format!(r#""fixed": "{how}", "fixed_at_ms": {now}, "owner""#),
    );
    assert!(
        !said.contains("check"),
        "the miss still names a check: {said}"
    );
    fs::write(
        account.path().join("state/mission/misses.jsonl"),
        format!("{said}\n"),
    )
    .expect("the miss said fixed");

    let ran = hour(account.path(), &["--to", "WCJQSG"]);
    let stderr = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "cadence failed: {stderr}");
    let card = String::from_utf8_lossy(&ran.stdout);
    assert!(
        card.contains("the notice goes once a run succeeds")
            && !card.contains("a check now catches it"),
        "a miss said fixed was told caught by a check, or how wasn't shown: {card}"
    );
    assert!(
        card.contains(
            "✓ misses Joel found himself, with no check yet running here to catch the \
             next: 0, at most 0"
        ),
        "a miss said fixed was still listed open, or the misses went unjudged: {card}"
    );
    let carried = fs::read_to_string(kept.join("hour.json")).expect("the hour kept");
    assert!(
        !carried.contains("after later runs succeeded"),
        "a miss said fixed was carried open: {carried}"
    );
}

/// A ledger torn mid-write names no miss gone, so the hour carries every
/// one open last hour, and the one that closes later is still told fixed.
#[test]
fn a_torn_ledger_leaves_the_misses_unjudged_and_carried() {
    let account = account();
    let kept = account.path().join("state/cadence");
    fs::create_dir_all(&kept).expect("cadence's folder");
    fs::write(
        kept.join("hour.json"),
        r#"{"open": ["the notice stayed up, as first written · 88LQC0"]}"#,
    )
    .expect("last hour");
    fs::write(
        account.path().join("state/mission/misses.jsonl"),
        format!("{MISS}\n{{\"what\": \"the notice st"),
    )
    .expect("a torn ledger");

    let ran = hour(account.path(), &["--to", "WCJQSG"]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "cadence failed: {said}");
    let card = String::from_utf8_lossy(&ran.stdout);
    assert!(
        card.contains("wasn't read whole") && !card.contains("For Joel"),
        "a torn ledger was judged: {card}"
    );
    let carried = fs::read_to_string(kept.join("hour.json")).expect("the hour kept");
    assert!(
        carried.contains("as first written"),
        "a torn ledger dropped a miss open last hour: {carried}"
    );
}

/// A miss whose check had merged and ran here before any hour listed it
/// open leaves no open misses, so no hour tells it fixed: the hour keeps
/// it caught, by which Asked For drops it, and none it still lists open.
#[test]
fn a_miss_whose_check_ran_before_any_hour_listed_it_is_kept_caught() {
    let account = account();
    let kept = account.path().join("state/cadence");
    fs::create_dir_all(&kept).expect("cadence's folder");
    let ran_already = MISS.replace("world #2450001", "core #4481").replace(
        "the backup notice stayed up after later runs succeeded",
        "the talk line hid",
    );
    fs::write(
        account.path().join("state/mission/misses.jsonl"),
        format!("{ran_already}\n{MISS}\n"),
    )
    .expect("the misses");
    // As the hour keeps a change it found merged, and one it saw running.
    let change = r#"[{"repo": "core", "number": 4481}]"#;
    for file in ["merged.json", "ran.json"] {
        fs::write(kept.join(file), change).expect("a change kept");
    }

    let ran = hour(account.path(), &["--to", "WCJQSG"]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "cadence failed: {said}");
    let carried = fs::read_to_string(kept.join("hour.json")).expect("the hour kept");
    let carried: serde_json::Value = serde_json::from_str(&carried).expect("the hour as JSON");
    assert_eq!(
        (&carried["caught"], carried["open"].as_array().map(Vec::len)),
        (
            &serde_json::json!(["the talk line hid\tcore #4481"]),
            Some(1)
        ),
        "a miss whose check runs here wasn't kept caught with that check, or one whose \
         check the hour can't see was: {carried}"
    );
}

/// A last hour kept that's there but won't read is said, torn or not text
/// alike.
#[test]
fn a_last_hour_that_wont_read_is_said() {
    for last in [&b"{\"asks\":"[..], b"{\"open\": [\"\xff\"]}"] {
        let account = account();
        let kept = account.path().join("state/cadence");
        fs::create_dir_all(&kept).expect("cadence's folder");
        fs::write(kept.join("hour.json"), last).expect("last hour");

        let ran = hour(account.path(), &[]);
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(ran.status.success(), "cadence failed: {said}");
        assert!(
            said.contains("the hour kept can't be read, so it starts from nothing"),
            "a last hour that won't read went unsaid: {said}"
        );
    }
}

/// A last hour left as it stands, as the disk won't give it, isn't
/// written over by an hour whose ledger can't be read either (#7554's
/// round, F5).
#[test]
fn an_hour_whose_ledger_wont_read_leaves_a_last_hour_left_as_it_stands() {
    use std::os::unix::fs::PermissionsExt;
    let account = account();
    let kept = account.path().join("state/cadence");
    fs::create_dir_all(kept.join("findings.jsonl")).expect("a ledger that can't be read");
    let path = kept.join("hour.json");
    let last = r#"{"asks":{"most":853}}"#;
    fs::write(&path, last).expect("last hour");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o200)).expect("made unreadable");
    // Root reads it all the same, so there's nothing to leave.
    if fs::read_to_string(&path).is_ok() {
        return;
    }

    let ran = hour(account.path(), &["--to", "WCJQSG"]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !ran.status.success() && said.contains("left as it stands"),
        "an hour whose ledger couldn't be read passed, or didn't say it left the hour: {said}"
    );
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).expect("readable again");
    assert_eq!(
        fs::read_to_string(&path).expect("the hour kept"),
        last,
        "an hour left as it stands was written over: {said}"
    );
}

/// An ask that can't be sent leaves last hour kept as it was, so the
/// "fixed" lines it held are told again next hour rather than never, and
/// leaves the findings ledger as it was, so no owner's finding is lost.
#[test]
fn an_ask_that_cant_be_sent_keeps_last_hour_as_it_was() {
    let account = account();
    let kept = account.path().join("state/cadence");
    fs::create_dir_all(&kept).expect("cadence's folder");
    let last = r#"{"open": []}"#;
    fs::write(kept.join("hour.json"), last).expect("last hour");
    let messages = account
        .path()
        .join("state/pi/agentic-harness.pi/mesh-workflow/messages");
    fs::create_dir_all(&messages).expect("the mesh's folder");
    fs::set_permissions(&messages, fs::Permissions::from_mode(0o555))
        .expect("a mesh nothing can be sent into");

    let ran = hour(account.path(), &["--to", "WCJQSG"]);
    assert!(!ran.status.success(), "a send that couldn't go was said to");
    let after = fs::read_to_string(kept.join("hour.json")).expect("the hour kept");
    assert_eq!(after, last, "an unsent ask's hour was kept as told");
    assert!(
        !kept.join("findings.jsonl").exists(),
        "an unsent hour's findings were kept as told"
    );
}

/// The run sending the asks keeps the card in its folder, the one place
/// it's read, and sends it whole into no session: sent, it filled the
/// orchestrator's turn each hour with lines no one there could act on
/// (WCJQSG, 29 November). The owner's own lines still go, apart, and the
/// wish list's keeper is asked his pains alone.
#[test]
fn the_card_is_kept_in_its_folder_and_sent_whole_to_no_session() {
    let account = account();
    let hearer = account.path().join("state/pain-points");
    fs::create_dir_all(&hearer).expect("the pain listener's folder");
    fs::write(hearer.join("routes.json"), r#"{"ledgers": "W1SHKP"}"#).expect("the routes");

    let ran = hour(account.path(), &["--to", "WCJQSG"]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "cadence failed: {said}");
    let card = String::from_utf8_lossy(&ran.stdout);
    let kept = fs::read_to_string(account.path().join("state/cadence/hour.txt"))
        .expect("the card wasn't kept in cadence's folder");
    assert_eq!(kept, card, "the card kept isn't the card the hour printed");
    let messages = account
        .path()
        .join("state/pi/agentic-harness.pi/mesh-workflow/messages");
    let sent: Vec<String> = files(&messages)
        .iter()
        .filter_map(|file| fs::read_to_string(messages.join(file)).ok())
        .collect();
    assert!(
        !sent.is_empty() && sent.iter().all(|text| !text.contains("cadence hour at ")),
        "the card went into a session whole, or no owner was asked its lines: {sent:?}"
    );
    let keepers: Vec<&String> = sent
        .iter()
        .filter(|text| text.contains("@W1SHKP"))
        .collect();
    assert!(
        keepers.len() == 1
            && keepers[0].contains(r#""intent":"question""#)
            && keepers[0].contains("His pains:")
            && !keepers[0].contains("Cells:"),
        "the wish list's keeper wasn't asked his pains alone: {keepers:?}"
    );
    assert!(
        sent.iter()
            .any(|text| text.contains("@88LQC0") && text.contains("lines are yours"))
            && sent
                .iter()
                .all(|text| !text.contains("@WCJQSG") || !text.contains("His pains:")),
        "the miss's owner wasn't asked its lines, or the orchestrator was sent the pains a \
         keeper was asked: {sent:?}"
    );
}

/// A pause written in the account's config folder holds the timer's hour
/// until the moment it names: it reads, keeps and sends nothing, and says
/// so, while a look by hand still prints the card. A pause passed, as a
/// switch restarting the timer can't undo, leaves the hour to run.
#[test]
fn a_pause_holds_the_timer_s_hour_and_not_a_look_or_once_passed() {
    let account = account();
    let config = account.path().join("config/cadence");
    fs::create_dir_all(&config).expect("cadence's config folder");
    let ahead = jiff::Timestamp::now()
        .checked_add(jiff::SignedDuration::from_hours(1))
        .expect("an hour ahead");
    fs::write(
        config.join("paused"),
        format!("{ahead}\nthe overnight stop\n"),
    )
    .expect("a pause");
    let before = files(account.path());

    let ran = hour(account.path(), &["--to", "WCJQSG"]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "cadence failed: {said}");
    assert!(
        said.contains("cadence: the hour paused until ") && said.contains("the overnight stop"),
        "the pause wasn't said: {said}"
    );
    assert_eq!(
        files(account.path()),
        before,
        "a paused hour kept, owed or sent something"
    );
    let look = hour(account.path(), &[]);
    assert!(
        String::from_utf8_lossy(&look.stdout).contains("cadence hour at "),
        "a look by hand was paused too"
    );

    let passed = jiff::Timestamp::now()
        .checked_sub(jiff::SignedDuration::from_mins(1))
        .expect("a minute back");
    fs::write(config.join("paused"), format!("{passed}\nlast night's\n")).expect("a pause passed");
    let ran = hour(account.path(), &["--to", "WCJQSG"]);
    assert!(ran.status.success(), "cadence failed");
    assert!(
        fs::read_to_string(account.path().join("state/cadence/hour.txt"))
            .is_ok_and(|card| card.starts_with("cadence hour at ")),
        "a pause passed still held the hour"
    );
}

/// A drag that stood still long enough asks the orchestrator to steer it,
/// and with the card sent to no session that line is sent to it alone, as
/// a finding, or no one would steer it.
#[test]
fn the_orchestrator_is_sent_the_drag_to_steer_and_not_the_card() {
    let account = account();
    let ran = hour(account.path(), &["--to", "WCJQSG"]);
    assert!(
        ran.status.success(),
        "cadence failed: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let kept_at = account.path().join("state/cadence/hour.json");
    let mut kept: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&kept_at).expect("the hour kept"))
            .expect("the hour kept as JSON");
    kept["drag"]["unmoved"] = 9.into();
    fs::write(&kept_at, kept.to_string()).expect("a drag long unmoved");
    let messages = account
        .path()
        .join("state/pi/agentic-harness.pi/mesh-workflow/messages");
    let before = files(&messages);

    let ran = hour(account.path(), &["--to", "WCJQSG"]);
    assert!(
        ran.status.success(),
        "cadence failed: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let card = String::from_utf8_lossy(&ran.stdout);
    assert!(
        card.contains("Orchestrator: please steer it."),
        "the drag wasn't held up to steer: {card}"
    );
    let steer: Vec<String> = files(&messages)
        .iter()
        .filter(|file| !before.contains(file))
        .filter_map(|file| fs::read_to_string(messages.join(file)).ok())
        .filter(|text| text.contains("@WCJQSG"))
        .collect();
    assert!(
        steer.len() == 1
            && steer[0].contains(r#""intent":"finding""#)
            && steer[0].contains("Orchestrator: please steer it.")
            && steer[0].contains("His pains:")
            && !steer[0].contains("cadence hour at "),
        "the orchestrator wasn't sent the drag to steer and, with no keeper named, his \
         pains alone: {steer:?}"
    );
}

/// The hour reads only the end of the sends' record, so it keeps when a
/// build last left from one hour to the next: with the send gone from
/// the record by the second hour, its row still says when it was.
#[test]
fn the_hour_keeps_when_a_build_last_left_for_the_hour_after() {
    let account = account();
    let record = account.path().join("state/nix-offload/there.jsonl");
    fs::create_dir_all(record.parent().expect("the record's folder")).expect("its folder");
    let left = jiff::Timestamp::now().as_second() - 86_400;
    let sent = format!(r#"{{"at":{left},"on":"nearby","seconds":30,"status":0}}"#);
    fs::write(&record, sent + "\n").expect("a record holding a send");
    let ran = hour(account.path(), &["--to", "WCJQSG"]);
    assert!(
        ran.status.success(),
        "cadence failed: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let kept_at = account.path().join("state/cadence/hour.json");
    let kept: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&kept_at).expect("the hour kept"))
            .expect("the hour kept as JSON");
    assert_eq!(
        kept["sends"]["left"], left,
        "the hour didn't keep when a build last left this machine: {kept}"
    );
    let here = format!(r#"{{"at":{},"on":null,"seconds":0,"status":0}}"#, left + 60);
    fs::write(&record, here + "\n").expect("a record the send has left");
    let ran = hour(account.path(), &["--to", "WCJQSG"]);
    let card = String::from_utf8_lossy(&ran.stdout);
    assert!(
        card.contains(": none through in a day, the last build sent 24 h ago"),
        "the hour after forgot a send that had left the record's end: {card}"
    );
}

/// A wish list's keeper who is the orchestrator is sent his pains once,
/// with its own lines, rather than asked them apart as well.
#[test]
fn a_keeper_who_is_the_orchestrator_is_sent_the_pains_once() {
    let account = account();
    let hearer = account.path().join("state/pain-points");
    fs::create_dir_all(&hearer).expect("the pain listener's folder");
    fs::write(hearer.join("routes.json"), r#"{"ledgers": "WCJQSG"}"#).expect("the routes");

    let ran = hour(account.path(), &["--to", "WCJQSG"]);
    assert!(
        ran.status.success(),
        "cadence failed: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let messages = account
        .path()
        .join("state/pi/agentic-harness.pi/mesh-workflow/messages");
    let to_it: Vec<String> = files(&messages)
        .iter()
        .filter_map(|file| fs::read_to_string(messages.join(file)).ok())
        .filter(|text| text.contains("@WCJQSG") && text.contains("His pains:"))
        .collect();
    assert!(
        to_it.len() == 1 && to_it[0].contains(r#""intent":"finding""#),
        "the keeper who is the orchestrator wasn't sent his pains once, with its lines: {to_it:?}"
    );
}

/// A ledger that can't be read stops the hour's filing rather than being
/// kept as empty over every finding, but not its card, which doesn't need
/// it; the run fails after, naming the ledger (#7269's round, F39, F46).
#[test]
fn a_ledger_that_cant_be_read_stops_the_filing_and_not_the_card() {
    let account = account();
    let ledger = account.path().join("state/cadence/findings.jsonl");
    fs::create_dir_all(&ledger).expect("a ledger that can't be read as a file");

    let ran = hour(account.path(), &["--to", "WCJQSG"]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !ran.status.success(),
        "a ledger that couldn't be read was said to: {said}"
    );
    assert!(
        said.contains(&ledger.display().to_string()),
        "the failure didn't name the ledger: {said}"
    );
    assert!(
        ledger.is_dir(),
        "the ledger that couldn't be read was kept over"
    );
    let card =
        fs::read_to_string(account.path().join("state/cadence/hour.txt")).unwrap_or_default();
    assert!(
        card.contains("the backup notice stayed up after later runs succeeded"),
        "the card wasn't kept: {card}"
    );
}

/// The hour keeps where the next counts the heavy runs from only once it
/// has read its ledger: one that files nothing asks of no run, so the
/// next counts its runs again (#8245's round, F2).
#[test]
fn where_the_heavy_runs_are_counted_from_moves_only_once_the_ledger_is_read() {
    for unreadable in [false, true] {
        let account = account();
        let kept = account.path().join("state/cadence");
        let queue = account
            .path()
            .join("state/pi/agentic-harness.pi/priority-workflow");
        fs::create_dir_all(&kept).expect("cadence's folder");
        fs::create_dir_all(&queue).expect("the queue's folder");
        let walk = r#"{"kind": "world-walk", "ended": "2026-11-26T16:40:45.896Z"}"#;
        fs::write(queue.join("outcomes.jsonl"), format!("{walk}\n")).expect("its record");
        fs::write(kept.join("hour.json"), r#"{"heavy_through": 1}"#).expect("last hour");
        if unreadable {
            fs::create_dir_all(kept.join("findings.jsonl")).expect("a ledger unreadable");
        }

        let ran = hour(account.path(), &["--to", "WCJQSG"]);
        let said = String::from_utf8_lossy(&ran.stderr);
        let carried = fs::read_to_string(kept.join("hour.json")).expect("the hour kept");
        let carried: serde_json::Value = serde_json::from_str(&carried).expect("the hour");
        assert!(
            carried.get("open").is_some(),
            "the hour wasn't kept anew, so nothing is shown of what it kept: {carried} {said}"
        );
        assert_eq!(
            carried["heavy_through"] == 1,
            unreadable,
            "an hour that read its ledger left the heavy runs counted from where they \
             were, or one that couldn't moved it: {carried} {said}"
        );
    }
}

/// One of the work system's findings, two days open and sent to its
/// owner, counts on the card beside Joel's misses rather than among them,
/// and its owner is owed its drag, whatever else leads the hour. Its
/// ask names who reads a `None` on this machine, as the owner line
/// `nones` has it.
#[test]
fn a_finding_two_days_open_counts_apart_and_is_owed_to_its_owner() {
    let account = account();
    let sent = std::time::SystemTime::now() - std::time::Duration::from_hours(48);
    let ms = sent
        .duration_since(std::time::UNIX_EPOCH)
        .expect("a clock past 1970")
        .as_millis();
    let id = format!("{ms}-IKQ63G-1-ab12");
    let file = account
        .path()
        .join("state/pi/agentic-harness.pi/mesh-workflow/messages")
        .join(format!("{id}.json"));
    fs::write(
        &file,
        format!(
            r##"{{"id": "{id}", "from": "IKQ63G", "to": ["#v2-symbiosis", "@A2VLJN"],
                "intent": "finding", "text": "IKQ63G: the slots stay held"}}"##
        ),
    )
    .expect("a finding");
    fs::File::options()
        .write(true)
        .open(&file)
        .and_then(|open| open.set_modified(sent))
        .expect("written two days ago");

    let ran = hour(
        account.path(),
        &["--to", "WCJQSG", "--owner", "nones=READER"],
    );
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "cadence failed: {said}");
    let card = String::from_utf8_lossy(&ran.stdout);
    assert!(
        card.contains("open: A2VLJN 1 (1 past a day): 1, at most 0"),
        "the finding wasn't counted against its owner: {card}"
    );
    assert!(
        card.contains("to catch the next: 1, at most 0"),
        "the finding was counted among Joel's misses, or the miss was lost: {card}"
    );
    let kept = account.path().join("state/cadence");
    assert!(
        kept.join("symbiosis.json").exists(),
        "the reading of the mesh wasn't kept"
    );
    let ledger = fs::read_to_string(kept.join("findings.jsonl")).expect("the ledger");
    assert!(
        ledger.contains("\"owner\":\"A2VLJN\""),
        "the finding's owner wasn't owed its drag: {ledger}"
    );
    let messages = account
        .path()
        .join("state/pi/agentic-harness.pi/mesh-workflow/messages");
    let asked: Vec<String> = files(&messages)
        .iter()
        .filter_map(|file| fs::read_to_string(messages.join(file)).ok())
        .filter(|text| text.contains("a finding in #v2-symbiosis"))
        .collect();
    assert!(
        !asked.is_empty() && asked.iter().all(|text| text.contains("send READER alone")),
        "the finding's ask didn't go, or didn't name who the machine's owner lines say \
         reads a None: {asked:?}"
    );
}

/// The mesh's messages folder in `account`, holding one claim of Joel's
/// rule from T6E7X6 an hour old, with no word of his.
fn claimed(account: &Path) -> std::path::PathBuf {
    let messages = account.join("state/pi/agentic-harness.pi/mesh-workflow/messages");
    let ms = (std::time::SystemTime::now() - std::time::Duration::from_hours(1))
        .duration_since(std::time::UNIX_EPOCH)
        .expect("a clock past 1970")
        .as_millis();
    let id = format!("{ms}-T6E7X6-1-1f2e3d4c");
    fs::write(
        messages.join(format!("{id}.json")),
        format!(
            r##"{{"v": 1, "id": "{id}", "at": "", "from": "T6E7X6", "pid": 1,
                "to": ["#quest/wcjqsg"], "intent": "fyi", "text": "I broke Joel's rule."}}"##
        ),
    )
    .expect("a claim");
    messages
}

/// How many of cadence's asks in `messages` went to T6E7X6 about its claim.
fn asks(messages: &Path) -> usize {
    files(messages)
        .iter()
        .filter_map(|file| fs::read_to_string(messages.join(file)).ok())
        .filter(|text| {
            text.contains("\"@T6E7X6\"")
                && text.contains("\"text\":\"cadence hour: your message 1f2e3d4c ")
        })
        .count()
}

/// A claim of Joel's rule an hour old, with no word of his, is named on
/// the card and asked of its sender by the run sending the card; the next
/// run, straight after, finds that ask in the ledger it kept and asks no
/// one again. Which of the ledger's holds keeps it from asking, the ask
/// still open or its sender asked within the day, is owing.rs's to test,
/// with a clock it can set.
#[test]
fn a_claim_of_his_rule_is_asked_of_its_sender_and_not_again_the_next_run() {
    let account = account();
    let messages = claimed(account.path());
    for run in ["first", "second"] {
        let ran = hour(account.path(), &["--to", "WCJQSG"]);
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(ran.status.success(), "cadence failed: {said}");
        let card = String::from_utf8_lossy(&ran.stdout);
        assert!(
            card.contains("[1f2e3d4c] I broke Joel's rule. · T6E7X6"),
            "the {run} hour didn't name the unanswered claim: {card}"
        );
        assert_eq!(
            asks(&messages),
            1,
            "after the {run} hour its sender wasn't asked, or was asked again while its ask \
             was open"
        );
    }
}

/// With the asks switched off by the file home.nix's `askRulings = false`
/// writes in the account's config folder, a run sending the card, the
/// timer's or one by hand, still names a claim of his rule there, says
/// its sender isn't asked, and asks it nothing.
#[test]
fn switched_off_the_hour_names_a_claim_of_his_rule_and_asks_no_one() {
    let account = account();
    let messages = claimed(account.path());
    let config = account.path().join("config/cadence");
    fs::create_dir_all(&config).expect("cadence's config folder");
    fs::write(config.join("rulings-asks-off"), "").expect("the switch set off");
    let ran = hour(account.path(), &["--to", "WCJQSG"]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "cadence failed: {said}");
    let card = String::from_utf8_lossy(&ran.stdout);
    assert!(
        card.contains("[1f2e3d4c] I broke Joel's rule. · T6E7X6"),
        "the hour switched off didn't name the unanswered claim: {card}"
    );
    assert!(
        card.contains("(asks switched off: no sender is asked)"),
        "the card didn't say the claims' senders aren't asked: {card}"
    );
    assert_eq!(
        asks(&messages),
        0,
        "the hour switched off asked the claim's sender"
    );
}

#[test]
fn the_run_sending_the_card_keeps_the_hour_and_owes_its_drag() {
    let account = account();

    let ran = hour(account.path(), &["--to", "WCJQSG"]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "cadence failed: {said}");
    let kept = files(account.path());
    for wanted in ["state/cadence/hour.json", "state/cadence/findings.jsonl"] {
        assert!(
            kept.iter().any(|file| file == wanted),
            "the run sending the card didn't keep {wanted}: {kept:?}"
        );
    }
    let ledger = fs::read_to_string(account.path().join("state/cadence/findings.jsonl"))
        .expect("the ledger");
    assert!(
        ledger.contains("\"owner\":\"88LQC0\""),
        "the drag wasn't owed to the miss's owner: {ledger}"
    );
    assert!(
        kept.iter()
            .any(|file| file.starts_with("state/pi/agentic-harness.pi/mesh-workflow/messages/")),
        "the card and the owner's finding weren't sent: {kept:?}"
    );
}

/// His apps' hour as apps-under-load keeps it in `account`, written now:
/// the launcher's opening time past its target and owed to the address
/// its seat had left, and a call's figure past its own.
fn apps_hour(account: &Path) {
    let apps = account.join("state/apps-under-load");
    fs::create_dir_all(&apps).expect("apps-under-load's folder");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("a clock past 1970")
        .as_secs();
    fs::write(
        apps.join("hour.json"),
        serde_json::json!({"at": now, "measures": [
            {"measure": "launcher open ms p99", "now": 57, "target": 50,
             "lower_is_better": true, "owner": "XY9H5C", "behind": []},
            {"measure": "call fps p10", "now": 20, "target": 30,
             "lower_is_better": false, "owner": "5193FV", "behind": []}]})
        .to_string(),
    )
    .expect("his apps' hour");
}

/// Whom the `ledger` owes the finding `key` to, where it holds one.
fn owed(ledger: &str, key: &str) -> Option<String> {
    ledger
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .find(|entry| entry["key"] == key)
        .and_then(|entry| entry["owner"].as_str().map(str::to_owned))
}

/// A quest whose README is there and can't be read is said, since the
/// hour otherwise passes it over as no quest at all; a folder with no
/// README, and a file lying in the store, are no quests and say nothing.
/// A machine's file left out of a quest that was read is said too, with
/// why, or a room's live session reads as none with nothing to find it
/// by. The hour reads the quests for a realm's cells, so it is given a
/// realm, whose node doesn't answer here.
#[test]
fn a_quest_whose_readme_can_t_be_read_is_said_and_what_is_no_quest_is_not() {
    let account = account();
    let store = account
        .path()
        .join("data/pi/agentic-harness.pi/quest-workflow/quests");
    fs::create_dir_all(store.join("QEST-1-BARRED/README.md")).expect("a README that is a folder");
    fs::create_dir_all(store.join("QEST-2-BARE")).expect("a folder with no README");
    fs::write(store.join("notes.txt"), "no hypha").expect("a file in the store");
    let room = store.join("QEST-3-ROOM/attachments");
    fs::create_dir_all(&room).expect("a hypha a room keeps a file of");
    fs::write(
        store.join("QEST-3-ROOM/README.md"),
        "---\nid: QEST-3-ROOM\nstatus: active\n---\n# Room\n",
    )
    .expect("its README");
    fs::write(room.join("sessions-from-torn.json"), "{\"sessions\": [").expect("a torn file");
    let ran = hour(account.path(), &["--realm", "main"]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        ran.status.success()
            && said.contains("QEST-1-BARRED/README.md couldn't be read, so what it holds")
            && !said.contains("QEST-2-BARE")
            && !said.contains("notes.txt"),
        "a README that couldn't be read went unsaid, or a folder or file that is no hypha \
         was said as one: {said}"
    );
    assert!(
        said.contains(
            "QEST-3-ROOM/attachments/sessions-from-torn.json couldn't be read, so what it \
             holds of its hypha is left out: it holds no record of sessions"
        ),
        "a machine's file left out of a hypha went unsaid: {said}"
    );
}

/// An owner line for who reads a `None` that names no session's address
/// is said, or each finding's ask goes on naming no reader with nothing
/// to find the line by.
#[test]
fn a_line_for_who_reads_a_none_that_names_no_address_is_said() {
    let account = account();
    let ran = hour(
        account.path(),
        &["--to", "WCJQSG", "--owner", "nones=reader"],
    );
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        ran.status.success()
            && said.contains(
                "the owner line `nones` names `reader`, which reads as no session's address"
            ),
        "a line naming no session's address as who reads a None went unsaid: {said}"
    );
}

/// Only a look by hand reads the owner lines the machine's settings
/// keep. The timer's hour is handed every line its settings hold, so one
/// handed none lays by none, whatever a file left by earlier settings
/// says; and a look whose kept lines can't be read says so, rather than
/// failing or passing for a machine naming no owner.
#[test]
fn only_a_look_by_hand_reads_the_owner_lines_the_settings_keep() {
    let account = account();
    apps_hour(account.path());
    let config = account.path().join("config/cadence");
    fs::create_dir_all(&config).expect("cadence's config folder");
    fs::write(config.join("owners.txt"), "hour:apps:launcher=KEPT\n").expect("the kept lines");
    let ran = hour(account.path(), &["--to", "WCJQSG"]);
    let said = String::from_utf8_lossy(&ran.stderr);
    let ledger = fs::read_to_string(account.path().join("state/cadence/findings.jsonl"))
        .expect("the ledger");
    assert!(
        ran.status.success() && !said.contains("KEPT") && !ledger.contains("KEPT"),
        "a run that sends, handed no owner line, laid by the file its settings keep: \
         {said}\n{ledger}"
    );
    assert_eq!(
        owed(&ledger, "hour:apps:launcher open ms p99").as_deref(),
        Some("XY9H5C"),
        "the figure the kept line names wasn't filed to its writer's owner, so nothing \
         here shows it was there to be laid: {ledger}"
    );
    assert!(
        said.contains("was handed no owner line, so it lays by none")
            && said.contains("owners.txt keeps 1:"),
        "a run that sends by no owner line, while the settings keep one, didn't say so: {said}"
    );
    fs::remove_file(config.join("owners.txt")).expect("the kept lines gone");
    fs::create_dir(config.join("owners.txt")).expect("a folder where the lines were");
    let looked = hour(account.path(), &[]);
    let said = String::from_utf8_lossy(&looked.stderr);
    assert!(
        looked.status.success() && said.contains("couldn't be read, so this look lays by none"),
        "a look whose kept owner lines can't be read failed, or didn't say so: {said}"
    );
}

/// A measure is owed to whom the machine's owner lines name for it, not
/// to the owner the program that wrote its figure names: the launcher's
/// opening time went on asking the address its seat had left. The journal
/// is told what each line moved and which moved nothing, and a look by
/// hand lays by the lines the machine's settings keep, as the timer's
/// hour is handed them.
#[test]
fn a_measure_is_owed_to_whom_the_owner_line_for_the_hour_names() {
    let account = account();
    apps_hour(account.path());

    // The second is a line for the day's findings, which lays no measure
    // and isn't the hour's to speak of; the third is typed wrong.
    let lines = [
        "hour:apps:launcher=0AC8C136",
        "apps:call=Y2YBTS",
        "hour:app:launcher=TYPED",
    ];
    let moved = "cadence: the owner line `hour:apps:launcher` lays apps:launcher open ms p99 \
                 to 0AC8C136, not to XY9H5C";
    let config = account.path().join("config/cadence");
    fs::create_dir_all(&config).expect("cadence's config folder");
    fs::write(config.join("owners.txt"), format!("{}\n", lines[0])).expect("the kept lines");
    let looked = hour(account.path(), &[]);
    let said = String::from_utf8_lossy(&looked.stderr);
    assert!(looked.status.success(), "cadence failed: {said}");
    assert_eq!(
        said.matches(moved).count(),
        1,
        "a look by hand didn't lay by the lines the machine's settings keep: {said}"
    );
    fs::write(config.join("owners.txt"), "hour:apps:launcher=KEPT\n").expect("the kept lines");

    let ran = hour(
        account.path(),
        &[
            "--to", "WCJQSG", "--owner", lines[0], "--owner", lines[1], "--owner", lines[2],
        ],
    );
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "cadence failed: {said}");
    assert_eq!(
        (
            said.matches(moved).count(),
            said.matches("cadence: the owner line `hour:app:launcher` lays no measure")
                .count(),
            said.contains("`apps:call`") || said.contains("to KEPT"),
        ),
        (1, 1, false),
        "the journal isn't told once what each line moved and which moved nothing, or a \
         line for the day's findings was spoken of, or the kept lines were read beside \
         those handed: {said}"
    );
    let ledger = fs::read_to_string(account.path().join("state/cadence/findings.jsonl"))
        .expect("the ledger");
    assert_eq!(
        (
            owed(&ledger, "hour:apps:launcher open ms p99").as_deref(),
            owed(&ledger, "hour:apps:call fps p10").as_deref()
        ),
        (Some("0AC8C136"), Some("5193FV")),
        "a measure wasn't owed to whom its owner line names, or one no line for the \
         hour names left its own owner: {ledger}"
    );
}

/// A measure whose figure names no owner is cadence's keeper's, and the
/// keeper is named once: the merge train's time on the tick's card and
/// code-health's stopped read went to two addresses of core's own, each
/// an earlier holder's, after the keeper moved on 18 December. One the
/// machine's owner lines name an owner for goes to that owner, as any
/// measure does.
#[test]
fn a_measure_naming_no_owner_is_owed_to_cadences_keeper_or_whom_a_line_names() {
    let account = account();
    let state = account.path().join("state");
    fs::create_dir_all(state.join("code-health")).expect("code-health's folder");
    fs::write(
        state.join("code-health/hour.json"),
        r#"{"at": "2026-11-01T00:00:00Z", "measures": [], "left_out": ["zone"]}"#,
    )
    .expect("code-health's read, long stopped, with a repository left out");
    fs::create_dir_all(state.join("cadence")).expect("cadence's folder");
    fs::write(
        state.join("cadence/card.txt"),
        "Last commit to merge, outside boot (target median 20): median 40.0, p90 40.0, \
         max 40.0 min (n 1).\n",
    )
    .expect("the tick's card");

    let line = "hour:clean-zones-left-out=ABC123";
    let ran = hour(account.path(), &["--to", "WCJQSG", "--owner", line]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "cadence failed: {said}");
    let ledger = fs::read_to_string(state.join("cadence/findings.jsonl")).expect("the ledger");
    assert_eq!(
        [
            "hour:commit-to-merge",
            "hour:clean-zones-old",
            "hour:clean-zones-left-out"
        ]
        .map(|key| owed(&ledger, key)),
        ["CFHSBM", "CFHSBM", "ABC123"].map(|owner| Some(owner.to_owned())),
        "a measure naming no owner wasn't owed to cadence's keeper, or one an owner \
         line names wasn't owed to whom it names: {ledger}"
    );
}
