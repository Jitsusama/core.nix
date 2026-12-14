//! `cadence hour` as its unit runs it, told of its named work by its own
//! environment: the one link no case inside the crate holds, since each
//! hands the landings a closure in the environment's place. An hour
//! that stopped reading `CADENCE_NAMED_WORK` passed them all, and a
//! timer's hour that reads none is taken for a hand's, which judges no
//! run and asks nobody.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Where the mesh keeps its messages in the stand-in account at `home`.
fn messages(home: &Path) -> PathBuf {
    home.join("state/pi/agentic-harness.pi/mesh-workflow/messages")
}

/// A stand-in account whose mesh holds three landings by WRITER1, two
/// to four hours old, that gave him nothing: a run past his rule on
/// landings in a row.
fn account() -> tempfile::TempDir {
    let account = tempfile::tempdir().expect("a stand-in account");
    let messages = messages(account.path());
    fs::create_dir_all(&messages).expect("the mesh's messages folder");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("a clock past 1970")
        .as_millis();
    for nth in 1..=3_u128 {
        let id = format!("{}-WRITER1-1-aa{nth}", now - (nth + 1) * 3_600_000);
        let text = format!(
            "WRITER1 landed core.nix#{nth}, Its Title. For the person: none. \
             https://example.test/pull/{nth} Said by the mesh; feedback to WRITER1."
        );
        let body =
            format!(r#"{{"id": "{id}", "from": "WRITER1", "to": ["@B"], "text": "{text}"}}"#);
        fs::write(messages.join(format!("{id}.json")), body).expect("a landing's note");
    }
    account
}

/// The text of every message under `folder`.
fn sent(folder: &Path) -> Vec<String> {
    let mut said = Vec::new();
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            said.extend(sent(&path));
        } else {
            said.extend(fs::read_to_string(&path));
        }
    }
    said
}

/// What an hour that sends left behind it.
struct Ran {
    /// Its card.
    card: String,
    /// What it told its journal.
    journal: String,
    /// How many questions to cadence's keeper hold the words of the
    /// line saying the file of named work went unread.
    asked: usize,
    /// How many hours it keeps for the red lines' fall.
    kept: usize,
}

/// An hour that sends, over the account at `home`, its environment
/// naming `named` as its file of named work, or no file, and nothing
/// else of the tests' own environment; its programs are looked for in
/// a folder that holds none.
fn hour(home: &Path, named: Option<&OsStr>) -> Ran {
    let programs = home.join("no-programs");
    fs::create_dir_all(&programs).expect("a folder of no programs");
    let mut run = Command::new(env!("CARGO_BIN_EXE_cadence"));
    run.args(["hour", "--to", "WCJQSG"])
        .env_clear()
        .env("HOME", home)
        .env("XDG_STATE_HOME", home.join("state"))
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_RUNTIME_DIR", home.join("run"))
        .env("PATH", &programs);
    if let Some(named) = named {
        run.env("CADENCE_NAMED_WORK", named);
    }
    let ran = run.output().expect("cadence runs");
    let journal = String::from_utf8_lossy(&ran.stderr).into_owned();
    assert!(ran.status.success(), "cadence failed: {journal}");
    let unread = "files of named work the hour was told of and couldn't read";
    let asks = |text: &&String| {
        text.contains("\"@CGFUHT\"") && text.contains("cadence hour: ") && text.contains(unread)
    };
    let kept = fs::read_to_string(home.join("state/cadence/hour.json")).unwrap_or_default();
    let kept: serde_json::Value = serde_json::from_str(&kept).unwrap_or_default();
    Ran {
        card: String::from_utf8_lossy(&ran.stdout).into_owned(),
        journal,
        asked: sent(&messages(home)).iter().filter(asks).count(),
        kept: kept["red"].as_array().map_or(0, Vec::len),
    }
}

/// Told of a file naming the session, the card says its run on the
/// named work. Told of none, it says it was handed none, and the hour
/// isn't kept for the red lines' fall, where each other is. Told of a
/// path that is no Unicode, or of a folder, it says its file couldn't
/// be read and asks cadence's keeper, once however many hours find it
/// so, and its journal says why: that no file is opened at a path that
/// is no Unicode, where it read as an hour handed none, and the path
/// with the system's words where one was opened.
#[test]
fn the_hour_reads_the_named_work_its_own_environment_names() {
    let read = |named: &dyn Fn(&Path) -> Option<OsString>| {
        let account = account();
        let named = named(account.path());
        let first = hour(account.path(), named.as_deref());
        let again = hour(account.path(), named.as_deref());
        let says = [
            "3 in a row by WRITER1, on a page of rooms",
            "(unread: this hour was handed no named work)",
            "(unread: this hour's file of named work couldn't be read)",
        ];
        let why = [
            first
                .journal
                .contains("names a path that is no Unicode, so no file is opened"),
            first.journal.contains("the named work at ") && first.journal.contains(" is unread: "),
        ];
        let says = says.map(|words| first.card.contains(words));
        (says, (first.asked, again.asked), first.kept, why)
    };
    let file = |home: &Path| {
        let file = home.join("named.json");
        fs::write(&file, r#"{"WRITER1": "a page of rooms"}"#).expect("the named work");
        Some(file.into_os_string())
    };
    let no_unicode = |home: &Path| {
        let mut path = home.join("named").into_os_string().into_vec();
        path.push(0xff);
        Some(OsString::from_vec(path))
    };
    let folder = |home: &Path| Some(home.join("state").into_os_string());
    assert_eq!(
        [
            read(&file),
            read(&|_| None),
            read(&no_unicode),
            read(&folder)
        ],
        [
            ([true, false, false], (0, 0), 1, [false, false]),
            ([false, true, false], (0, 0), 0, [false, false]),
            ([false, false, true], (1, 1), 1, [true, false]),
            ([false, false, true], (1, 1), 1, [false, true])
        ],
        "the hour didn't read the named work its environment names: a file's run on its \
         card, none handed said so and the hour unkept, or a path no file is read at \
         said unread, asked of cadence's keeper once, kept, and its journal saying why"
    );
}
