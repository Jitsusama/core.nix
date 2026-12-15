//! The served record's cases: what a caller is answered, what a
//! watch is told and when it is told nothing, that many are heard
//! at once, and whose the folder and the socket are.

use std::fs;
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::time::{Duration, UNIX_EPOCH};

use daemon_client::Client;
use serde_json::{Value, json};

use super::*;
use crate::door::Asked;
use crate::last::State;

mod bounds;
mod contract;
mod hung_up;
mod life;
mod paced;
mod say;
mod show;
mod whose;

/// Where this process's socket is under a runtime folder. A test's
/// name is short: a socket's path holds a hundred letters or so.
fn socket(state: &State) -> PathBuf {
    let named = std::process::id().to_string();
    state.0.join("portal/windows").join(named)
}

/// How long a window is given to answer a show where a case
/// holds its shows itself: far longer than any step is allowed,
/// so one it holds is held until the case answers it or ends, on
/// a builder however slow.
const HELD: Duration = Duration::from_secs(600);

/// A window's socket made as [`Served::open`] makes one, that
/// journals nowhere and hears no caller yet: a case run on a
/// machine with a journal writes nothing a reader of it would
/// take for a window's.
fn silent(folder: Option<&Path>, terminal: Option<u32>) -> Bound {
    Served::silent(folder, terminal)
}

/// A window served that journals nowhere, for a case that asks
/// it no show: one asked is his own press, and is let go.
fn quiet(folder: Option<&Path>, terminal: Option<u32>) -> Served {
    silent(folder, terminal).taking_by(drop, whose::his, HELD)
}

/// What a window's socket hands on, for a case that takes its
/// shows alone: each show is said to `tell`, and a line asked
/// for is let go, as a window that is ending lets one go.
fn shows(tell: impl Fn(Asked) + Send + Sync + 'static) -> impl Fn(Outside) + Send + Sync + 'static {
    move |asked| {
        if let Outside::Show(asked) = asked {
            tell(asked);
        }
    }
}

/// One who asks the window served under `state`, which must have
/// made its socket there.
fn caller(state: &State) -> Client {
    let socket = socket(state);
    let at = socket.display();
    assert!(socket.exists(), "no socket was made at {at}");
    Client::connect(&socket)
}

/// The key of this process's record.
fn key() -> String {
    format!("window:{}", std::process::id())
}

/// The one record a caller lists.
fn listed(caller: &mut Client) -> Value {
    let said = caller.ask(&json!({"id": 7, "ask": "list", "kind": "window"}));
    let records = said["records"].as_array().cloned().unwrap_or_default();
    assert_eq!(records.len(), 1, "how many records it holds: {said}");
    records[0].clone()
}

/// A window that shows the gate with the keys its own, its
/// terminal focused, and the gate its one buffer.
fn on_the_gate() -> Stood<'static> {
    Stood {
        shows: Some(Shown {
            address: "GATE01".into(),
            session: "s1".into(),
            name: "Gate on a Room".into(),
            machine: None,
        }),
        opening: None,
        types_to_cell: false,
        focused: true,
        buffers: vec!["GATE01".into()],
    }
}

/// The code and the words `said`, a show's answer, refuses by.
fn refusal(said: &Value) -> (&str, &str) {
    assert_eq!(said["shown"], Value::Null, "it was shown: {said}");
    let of = |part: &str| said["error"][part].as_str().unwrap_or_default();
    (of("code"), of("message"))
}

/// Now, in milliseconds since 1970.
fn now() -> u64 {
    let since = UNIX_EPOCH.elapsed().expect("a clock past 1970");
    u64::try_from(since.as_millis()).expect("a time that fits")
}

#[test]
fn a_window_answers_as_its_own_domain_and_holds_one_record_of_itself() {
    let state = State::of("sv-a");
    let before = now();
    let _served = quiet(Some(&state.0), Some(4242));
    let mut caller = caller(&state);
    let hello = caller.ask(&json!({"id": 1, "ask": "hello"}));
    assert_eq!(hello["version"], 1, "the interface it speaks: {hello}");
    assert_eq!(hello["domain"], "ostiole-window", "its domain: {hello}");
    let record = listed(&mut caller);
    let since = record["since"].as_u64().unwrap_or_default();
    let began = before..=now();
    assert!(began.contains(&since), "it began at {since}: {record}");
    // A window on no cell yet, which nothing of his has reached:
    // he touched it as it began, to the second.
    let stands = json!({
        "key": key(), "kind": "window", "process": std::process::id(),
        "terminal": 4242, "shows": null, "opening": null, "typing": "window",
        "focused": false, "touched": since / 1000 * 1000, "buffers": [],
        "since": since,
    });
    assert_eq!(record, stands, "a window on no cell yet");
    let got = caller.ask(&json!({"id": 2, "ask": "get", "keys": [key()]}));
    assert_eq!(got["records"], json!([stands]), "asked for by its key");
    // A terminal that says no process is said as none.
    let other = State::of("sv-a2");
    let _unnamed = quiet(Some(&other.0), None);
    let record = listed(&mut self::caller(&other));
    assert_eq!(record["terminal"], Value::Null, "no terminal: {record}");
}

// A window begun on a cell's address says that cell is the one it
// is opening to the first caller it hears, in capitals as a node
// says an address; one begun on a name, or on none, says none.
#[test]
fn a_window_begun_on_an_address_says_it_is_opening_it_in_capitals() {
    let state = State::of("sv-w");
    let begun = silent(Some(&state.0), None).begun_on(Some("gate01"));
    let _served = begun.taking_by(drop, whose::his, HELD);
    let record = listed(&mut caller(&state));
    assert_eq!(record["opening"], "GATE01", "what it began on: {record}");
    assert_eq!(record["shows"], Value::Null, "it shows none yet: {record}");
    for (folder, named) in [("sv-w2", Some("the gate, by name")), ("sv-w3", None)] {
        let state = State::of(folder);
        let begun = silent(Some(&state.0), None).begun_on(named);
        let _served = begun.taking_by(drop, whose::his, HELD);
        let record = listed(&mut caller(&state));
        let opening = &record["opening"];
        assert_eq!(*opening, Value::Null, "begun on {named:?}: {record}");
    }
}

#[test]
fn a_watch_is_told_the_record_as_the_window_stands_otherwise_and_not_as_it_stands_the_same() {
    let state = State::of("sv-b");
    let mut served = quiet(Some(&state.0), None);
    let mut caller = caller(&state);
    let whole = caller.ask(&json!({"id": 1, "ask": "watch", "kind": "window"}));
    let first = &whole["records"][0];
    assert_eq!(first["key"], key(), "what a watch is answered: {whole}");
    assert_eq!(first["shows"], Value::Null, "on no cell yet: {whole}");
    let gate = on_the_gate();
    served.tell(&gate);
    let told = caller.changed(&key());
    let shows = json!({"address": "GATE01", "session": "s1",
        "name": "Gate on a Room", "machine": null});
    assert_eq!(told["shows"], shows, "the cell it shows: {told}");
    assert_eq!(told["typing"], "window", "whose the keys are: {told}");
    assert_eq!(told["focused"], true, "its focus: {told}");
    assert_eq!(told["opening"], Value::Null, "what it opens: {told}");
    assert_eq!(told["buffers"], json!(["GATE01"]), "its buffers: {told}");
    // Told as it stood, it tells nothing: the next line a watch
    // hears is of the next thing to change.
    served.tell(&gate);
    let mut asked = gate.clone();
    asked.opening = Some("MIRROR".into());
    asked.types_to_cell = true;
    asked.focused = false;
    asked.buffers.push("MIRROR".into());
    if let Some(shown) = asked.shows.as_mut() {
        shown.machine = Some("kestrel".into());
    }
    served.tell(&asked);
    let next = caller.heard();
    let told = &next["changed"][0];
    assert_eq!(told["opening"], "MIRROR", "the cell it opens: {next}");
    assert_eq!(told["typing"], "cell", "the keys the cell's: {next}");
    assert_eq!(told["focused"], false, "the focus gone: {next}");
    assert_eq!(told["shows"]["machine"], "kestrel", "its machine: {next}");
    let both = json!(["GATE01", "MIRROR"]);
    assert_eq!(told["buffers"], both, "both buffers: {next}");
    // And what a caller lists is what the watch was told last.
    assert_eq!(listed(&mut caller), *told, "the record held");
}

#[test]
fn when_he_last_touched_it_is_said_to_the_second_and_told_once_a_second_at_most() {
    let state = State::of("sv-c");
    let mut served = quiet(Some(&state.0), None);
    let mut caller = caller(&state);
    caller.ask(&json!({"id": 1, "ask": "watch", "kind": "window"}));
    let gate = on_the_gate();
    let at = |ms: u64| UNIX_EPOCH + Duration::from_millis(ms);
    // A touch says nothing until the window next tells how it stands.
    served.touched(at(1_900_000_000_250));
    served.tell(&gate);
    let told = caller.changed(&key());
    let first: u64 = 1_900_000_000_000;
    assert_eq!(told["touched"], first, "a quarter past the second: {told}");
    // More of his in the same second moves nothing a watch is told.
    served.touched(at(1_900_000_000_900));
    served.tell(&gate);
    served.touched(at(1_900_000_001_100));
    served.tell(&gate);
    let next = caller.heard();
    let told = &next["changed"][0]["touched"];
    assert_eq!(*told, first + 1000, "the next second: {next}");
}

#[test]
fn many_callers_are_answered_at_once_and_each_watch_is_told() {
    let state = State::of("sv-d");
    let mut served = quiet(Some(&state.0), None);
    // One that connects and says nothing holds no other back.
    let mut silent = caller(&state);
    let mut callers = [caller(&state), caller(&state)];
    for caller in &mut callers {
        let whole = caller.ask(&json!({"id": 1, "ask": "watch", "kind": "window"}));
        assert_eq!(whole["records"][0]["key"], key(), "its watch: {whole}");
    }
    served.tell(&on_the_gate());
    for caller in &mut callers {
        let told = caller.changed(&key());
        assert_eq!(told["shows"]["address"], "GATE01", "each told: {told}");
    }
    // Nor does a line that is no ask end what serves it: in a
    // window, a thread that broke would end the window with it.
    for no_ask in [json!(7), json!(["list"]), json!({"id": 2})] {
        silent.send(&no_ask);
    }
    let record = listed(&mut silent);
    assert_eq!(record["focused"], true, "the one that waited: {record}");
}

#[test]
fn the_socket_is_the_account_s_alone_over_what_was_left_and_goes_as_the_window_ends() {
    let state = State::of("sv-e");
    let socket = socket(&state);
    let folder = socket.parent().expect("the sockets' folder").to_owned();
    // A process of this number that was killed left its name behind.
    fs::create_dir_all(&folder).expect("the folder is made");
    fs::write(&socket, "left behind").expect("a file at the name");
    let served = quiet(Some(&state.0), None);
    let found = fs::symlink_metadata(&socket).expect("it is there");
    let listens = found.file_type().is_socket();
    assert!(listens, "what was left is at the name still");
    let record = listed(&mut caller(&state));
    assert_eq!(record["key"], key(), "served over what was left");
    let open_to = |path: &Path| {
        let found = fs::symlink_metadata(path).expect("it is there");
        found.permissions().mode() & 0o777
    };
    assert_eq!(open_to(&folder), 0o700, "who may enter the folder");
    assert_eq!(open_to(&socket), 0o600, "who may ask at the socket");
    drop(served);
    assert!(!socket.exists(), "the socket outlived its window");
}

#[test]
fn nothing_is_served_through_a_link_or_with_no_folder_and_the_window_is_told_all_the_same() {
    // A folder of the account's own is served in: these cases see one.
    let plain = State::of("sv-f");
    let _served = quiet(Some(&plain.0), None);
    assert!(socket(&plain).exists(), "no socket in a folder of its own");
    let state = State::of("sv-g");
    let elsewhere = state.0.join("elsewhere");
    fs::create_dir_all(&elsewhere).expect("a folder to point at");
    fs::create_dir_all(state.0.join("portal")).expect("the portal's");
    let link = state.0.join("portal/windows");
    std::os::unix::fs::symlink(&elsewhere, link).expect("a link laid");
    let mut through = quiet(Some(&state.0), None);
    assert_eq!(through.socket, None, "a socket made through a link");
    let made = fs::read_dir(&elsewhere).expect("it lists").count();
    assert_eq!(made, 0, "something was made where the link points");
    let mut nowhere = quiet(None, None);
    assert_eq!(nowhere.socket, None, "a socket with no folder named");
    // A window that serves nothing is told how it stands and goes on.
    for served in [&mut through, &mut nowhere] {
        served.touched(UNIX_EPOCH);
        served.tell(&on_the_gate());
    }
}

#[test]
fn a_terminal_s_process_is_figures_alone() {
    let said = |said: &str| terminal(Some(said.to_owned()));
    assert_eq!(said("4242"), Some(4242), "a process's number");
    for unsaid in ["", "+7", "42a", "../4242", " 4242", "99999999999"] {
        assert_eq!(said(unsaid), None, "{unsaid:?} named a process");
    }
    assert_eq!(terminal(None), None, "a terminal that says none");
}
