//! cadence-spec over its own socket, as the launcher's Spec asks it, with
//! a stand-in for cadence: one printing a row and a headline, which a
//! watch of Spec is served, and one failing, which heads Spec unread
//! with no row and leaves the daemon answering. Asked For is watched and
//! served the same.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;

use daemon_client::Daemon;
use serde_json::{Value, json};

/// A Mac's temp folder, `/var/folders/xb/` and 30 more before `/T`, is 48
/// bytes without its closing slash: the longest the daemon's folder sits
/// under where these tests run, so a name is held to it on any machine.
const MAC_TEMP: usize = 48;

/// The widest a folder's pid and nanoseconds name it: a Mac's pids reach
/// five digits, and a second's nanoseconds nine.
const WIDEST: &str = "99999-999999999";

/// cadence-spec started in a folder of its own, over a stand-in cadence
/// running `body`, which notes what it was asked in `asked`, with the
/// launcher's words as cadence's tests hold them, so a headline it makes
/// of them is served as the launcher's would be (round 6 on #6875, F108),
/// and one rank of Joel's order, which only Asked For's read is given.
fn started(name: &str, body: &str) -> Daemon {
    // Made new and readable by its user alone, since it holds the stand-in
    // the daemon runs: a path another user made first fails the test
    // rather than running what they put there. Only the second's
    // nanoseconds name it, not all since the epoch, since the daemon's
    // socket sits in this folder and a Mac's socket paths are held to 104
    // bytes, which the longer name would pass. Even so, a long temp folder
    // leaves the `name` given here only a few bytes, so each is one short
    // word.
    let nanos = std::time::UNIX_EPOCH
        .elapsed()
        .map_or(0, |d| d.subsec_nanos());
    let id = std::process::id();
    // One shape names both the folder made and the widest it is measured
    // at, so the measure can't drift from the socket the daemon binds.
    let named = |tail: &str| PathBuf::from(format!("cadence-spec-{name}-{tail}"));
    let temp = std::env::temp_dir();
    let made = named(&format!("{id}-{nanos}"));
    let folder = temp.join(&made);
    let socket = folder.join("cadence-spec.sock");
    // A Mac's socket path holds 104 bytes with its closing nul, so a name
    // that could pass them fails here, naming why, rather than as a daemon
    // that won't bind on some run. It is measured at its widest, under the
    // longer of this temp folder and a Mac's, so a name too long fails on
    // every run and every machine, not only one whose pid runs long. Its
    // bytes are counted, so a path that isn't UTF-8 counts in full too. The
    // temp folder is measured as the joined path holds it, less the name
    // and the one separator a join adds, since a closing "/." stays in it
    // while a path's own components drop it.
    let here = folder.as_os_str().len() - made.as_os_str().len() - 1;
    let widest = here.max(MAC_TEMP)
        + Path::new("/")
            .join(named(WIDEST))
            .join(socket.file_name().expect("the socket's name"))
            .as_os_str()
            .len();
    assert!(
        widest < 104,
        "the socket path reaches {widest} bytes at its widest, and a Mac's 104 must hold \
         it and its closing nul; shorten the name `{name}`"
    );
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&folder)
        .expect("a folder of its own, made new");
    let cadence = folder.join("cadence");
    fs::write(
        &cadence,
        format!(
            "#!{}\necho \"$*\" >> {}\n{body}\n",
            stand_in_shell().display(),
            folder.join("asked").display()
        ),
    )
    .expect("a stand-in cadence");
    fs::set_permissions(&cadence, fs::Permissions::from_mode(0o755)).expect("it runs");
    fs::write(
        folder.join("words.json"),
        include_str!("../../tests/words.json"),
    )
    .expect("its words");
    Daemon::start(
        Command::new(env!("CARGO_BIN_EXE_cadence-spec"))
            .current_dir(&folder)
            .arg(&socket)
            .arg(&cadence)
            .arg("words.json")
            .arg("typing=A"),
        socket,
        folder,
    )
}

/// What a watch of `place` holds once its headline has come, by key.
fn watched(daemon: &Daemon, place: &str) -> BTreeMap<String, Value> {
    watched_all(daemon, &[place])
}

/// What one client watching each of `places` holds once every one's
/// headline has come, by key, less what it was told went.
///
/// It waits for each headline to have been heard once, not to be held, so
/// a place told gone as another moves, as handing one place's rows alone
/// would tell it (round 7 on #6875, 123), fails the asserts rather than
/// waiting for ever.
fn watched_all(daemon: &Daemon, places: &[&str]) -> BTreeMap<String, Value> {
    let mut client = daemon.client();
    client.ask(&json!({"id": 1, "ask": "hello"}));
    for (id, place) in (2..).zip(places) {
        client.send(&json!({"id": id, "ask": "watch", "kind": ["row", "head"], "place": place}));
    }
    let mut held = BTreeMap::new();
    let mut heard = BTreeSet::new();
    while !places
        .iter()
        .all(|place| heard.contains(&format!("head:{place}")))
    {
        let said = client.heard();
        for record in said["records"]
            .as_array()
            .into_iter()
            .chain(said["changed"].as_array())
            .flatten()
        {
            let key = record["key"].as_str().unwrap_or("").to_owned();
            heard.insert(key.clone());
            held.insert(key, record.clone());
        }
        for gone in said["gone"].as_array().into_iter().flatten() {
            held.remove(gone.as_str().unwrap_or(""));
        }
    }
    held
}

/// The shell the stand-in runs in, from the test's PATH, since a build's
/// sandbox may have none at /bin.
fn stand_in_shell() -> PathBuf {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .map(|folder| folder.join("sh"))
        .find(|found| found.is_file())
        .unwrap_or_else(|| PathBuf::from("/bin/sh"))
}

/// Everything the stand-in cadence was asked, a line each, or nothing yet.
fn asked(folder: &Path) -> String {
    fs::read_to_string(folder.join("asked")).unwrap_or_default()
}

#[test]
fn a_watch_of_spec_is_served_the_rows_cadence_makes() {
    let printed = json!({
        "rows": [{"key": "row:spec:scale", "place": "spec", "name": "Scale"}],
        "head": {"key": "head:spec", "place": "spec", "said": "1 reading out of spec",
            "out": 1, "read": 2, "of": 3, "unread": false},
    });
    let clock = || std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_secs());
    let began = clock();
    let daemon = started("served", &format!("echo '{printed}'"));
    let held = watched(&daemon, "spec");
    assert_eq!(held["head:spec"]["kind"], "head", "{held:?}");
    // The one case that shows a read headline's counts reach a watcher
    // whole through the running loop, where a headline said unread
    // loses its own.
    assert_eq!(
        ["out", "read", "of", "unread"].map(|fact| &held["head:spec"]["head"][fact]),
        [&json!(1), &json!(2), &json!(3), &json!(false)],
        "a read headline's counts, and that it was read, didn't reach a watcher as data"
    );
    assert_eq!(
        held["head:spec"]["head"]["said"], "1 reading out of spec",
        "{held:?}"
    );
    assert_eq!(held["row:spec:scale"]["row"]["name"], "Scale", "{held:?}");
    assert_eq!(asked(daemon.folder()).trim(), "axes --served words.json");
    // A watch shaped as the launcher's, of rows and headlines, is told
    // no reading, though one is served by now.
    assert!(
        !held.contains_key("read:spec"),
        "a watch of rows and headlines was told the reading: {held:?}"
    );
    // The headline's reading, when it was taken and until when it
    // stands, reaches a watch that names it, in the answer that holds
    // the headline.
    let mut client = daemon.client();
    client.ask(&json!({"id": 1, "ask": "hello"}));
    let watch = json!({"id": 2, "ask": "watch", "kind": ["head", "read"], "place": "spec"});
    let first = client.ask(&watch);
    let records = || first["records"].as_array().into_iter().flatten();
    let mut keys: Vec<&str> = records()
        .filter_map(|record| record["key"].as_str())
        .collect();
    keys.sort_unstable();
    let read = records().find(|record| record["key"] == "read:spec");
    let read = read.map_or(&Value::Null, |record| &record["read"]);
    let (made, until) = (read["made"].as_u64(), read["until"].as_u64());
    assert_eq!(
        (
            keys,
            &read["place"],
            made.is_some_and(|made| (began..=clock()).contains(&made)),
            made.zip(until)
                .and_then(|(made, until)| until.checked_sub(made))
        ),
        (
            vec!["head:spec", "read:spec"],
            &json!("spec"),
            true,
            Some(380)
        ),
        "a watch naming the readings wasn't answered Spec's with its headline, taken as \
         the read began and standing five minutes, each place's deadline and ten \
         seconds on: {first}"
    );
}

#[test]
fn a_watch_of_asked_for_is_served_the_rows_cadence_makes_for_it() {
    let printed = json!({
        "rows": [{"key": "row:asked:A", "place": "asked", "name": "Split the Words"}],
        "head": {"key": "head:asked", "place": "asked", "said": "1 of 3 with no one on it"},
    });
    let daemon = started("asked", &format!("echo '{printed}'"));
    let held = watched(&daemon, "asked");
    assert_eq!(
        held["head:asked"]["head"]["said"], "1 of 3 with no one on it",
        "{held:?}"
    );
    assert_eq!(
        held["row:asked:A"]["row"]["name"], "Split the Words",
        "{held:?}"
    );
    assert_eq!(
        asked(daemon.folder()).trim(),
        "axes --asked words.json --rank typing=A",
        "only the place watched is asked for, and once, with Joel's order"
    );
    assert!(
        !held.contains_key("head:spec"),
        "no Spec unwatched: {held:?}"
    );
}

#[test]
fn both_places_watched_at_once_are_each_served_their_own() {
    let spec = json!({
        "rows": [{"key": "row:spec:scale", "place": "spec", "name": "Scale"}],
        "head": {"key": "head:spec", "place": "spec", "said": "all in spec"},
    });
    let asked_for = json!({
        "rows": [{"key": "row:asked:A", "place": "asked", "name": "Split the Words"}],
        "head": {"key": "head:asked", "place": "asked", "said": "1 open"},
    });
    let body = format!("if [ \"$2\" = --served ]; then echo '{spec}'; else echo '{asked_for}'; fi");
    let daemon = started("both", &body);
    let held = watched_all(&daemon, &["spec", "asked"]);
    for place in ["spec", "asked"] {
        assert!(
            held.contains_key(&format!("head:{place}")),
            "{place} was told gone as the other moved: {held:?}"
        );
        assert!(
            !held.contains_key(&format!("read:{place}")),
            "a watch of rows and headlines was told {place}'s reading: {held:?}"
        );
    }
    assert_eq!(held["row:spec:scale"]["row"]["name"], "Scale", "{held:?}");
    assert_eq!(
        held["row:asked:A"]["row"]["name"], "Split the Words",
        "{held:?}"
    );
    assert_eq!(held["head:spec"]["head"]["said"], "all in spec");
    assert_eq!(held["head:asked"]["head"]["said"], "1 open");
    // In either order, as each watch may wake it before the other comes.
    let mut asks: Vec<String> = asked(daemon.folder()).lines().map(str::to_owned).collect();
    asks.sort();
    assert_eq!(
        asks,
        [
            "axes --asked words.json --rank typing=A",
            "axes --served words.json"
        ],
        "each read once, neither's rows dropping the other's, and Spec's given no rank"
    );
}

#[test]
fn each_place_read_wrong_is_headed_unread_in_its_own_words() {
    let daemon = started(
        "unread",
        "echo 'cadence: what he asked for is unread' >&2; exit 1",
    );
    let held = watched(&daemon, "asked");
    assert_eq!(
        held["head:asked"]["head"],
        json!({"key": "head:asked", "place": "asked",
            "said": "can't read what you asked for now", "glyph": "failed", "unread": true,
            "why": "failed"}),
        "Asked For stops waiting, told in the launcher's words, and why as data: {held:?}"
    );
    let held = watched(&daemon, "spec");
    assert_eq!(
        held.into_iter().collect::<Vec<_>>(),
        [(
            "head:spec".to_owned(),
            json!({"key": "head:spec", "kind": "head", "head": {"key": "head:spec",
                "place": "spec", "said": "can't read what's in spec now", "glyph": "failed",
                "unread": true, "why": "failed"}})
        )],
        "Spec read wrong wasn't headed unread in its own words, with no count and no row"
    );
}

#[test]
fn a_failed_read_serves_no_row_and_the_daemon_keeps_answering() {
    let daemon = started(
        "failed",
        "echo 'cadence: the axes read nothing' >&2; exit 1",
    );
    let mut client = daemon.client();
    client.ask(&json!({"id": 1, "ask": "hello"}));
    let watch =
        client.ask(&json!({"id": 2, "ask": "watch", "kind": ["row", "head"], "place": "spec"}));
    assert!(
        watch["records"].as_array().is_none_or(Vec::is_empty),
        "nothing to serve yet: {watch}"
    );
    // What the failed read moved is told to the watch: the headline and
    // no row. The daemon is asked again only after, so it answers past
    // the taking of a read that failed and not beside it.
    let told = client.heard();
    let keys: Vec<&str> = told["changed"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|record| record["key"].as_str())
        .collect();
    assert_eq!(
        (keys, asked(daemon.folder()).is_empty()),
        (vec!["head:spec"], false),
        "a failed read told the watch other than its headline: {told}"
    );
    let again = client.ask(&json!({"id": 3, "ask": "hello"}));
    assert!(again.is_object(), "the daemon still answers: {again}");
}
