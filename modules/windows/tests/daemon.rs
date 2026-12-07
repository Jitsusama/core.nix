//! The daemon over its socket, hearing a stand-in for niri's event
//! stream, with data folders of its own: hello says how it stands on the
//! socket systemd hands it; a watch is answered with every window named
//! by its program, the one used last first; a retitle tells only its
//! window, a focus moving only the two it moved between, and a resize
//! nothing but a watch naming layouts; a watch of when windows were used
//! hears no retitle, and only that of each window; a window closed is
//! told gone; an entry added names its
//! windows' program; a terminal the portal titles is told as Portal's
//! until its title is its own again; niri gone and back describes the
//! desktop again;
//! an ask or kind it doesn't know is refused; and, handed the launcher's
//! words, a watch of Screens is served each screen's row and Turn Every
//! Screen Off, told only the rows a screen turned off changed; and a
//! screen looked at reads its light from a stand-in for the machine
//! daemon, which is hung up on once nothing looks, and a Warmth's switch
//! is asked of it.
//!
//! Long because every test here runs the daemon among the same stand-ins
//! for niri and the machine daemon, and each file under tests/ is a crate
//! of its own, so a second file would carry them again or a shared module
//! warned of in each crate that leaves a part of it unused.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};

use daemon_client::{Client, Daemon, until};
use serde_json::{Value, json};

/// niri's description of the desktop as its stream begins: two
/// workspaces, a kitty for a session, a Chrome and a foot.
const BEGINNING: [&str; 3] = [
    r#"{"WorkspacesChanged":{"workspaces":[{"id":1,"idx":1,"name":null,"output":"eDP-1","is_urgent":false,"is_active":true,"is_focused":true,"active_window_id":10},{"id":2,"idx":2,"name":null,"output":"eDP-1","is_urgent":false,"is_active":false,"is_focused":false,"active_window_id":13}]}}"#,
    r#"{"WindowsChanged":{"windows":[{"id":10,"title":"pi","app_id":"pi-session.3","pid":100,"workspace_id":1,"is_focused":true,"is_floating":false,"is_urgent":false,"layout":{"pos_in_scrolling_layout":[1,1],"tile_size":[640,800]},"focus_timestamp":{"secs":1000,"nanos":0}},{"id":11,"title":"Inbox - Google Chrome","app_id":"google-chrome","pid":101,"workspace_id":1,"is_focused":false,"is_floating":false,"is_urgent":false,"layout":{"pos_in_scrolling_layout":[2,1],"tile_size":[640,800]},"focus_timestamp":{"secs":900,"nanos":0}},{"id":13,"title":"~","app_id":"foot","pid":102,"workspace_id":2,"is_focused":false,"is_floating":false,"is_urgent":false,"layout":{"pos_in_scrolling_layout":[1,1],"tile_size":[640,800]},"focus_timestamp":{"secs":950,"nanos":0}}]}}"#,
    r#"{"OverviewOpenedOrClosed":{"is_open":false}}"#,
];

/// A stand-in for niri's socket, which answers an event stream with
/// `BEGINNING` and then whatever the test sends it, and hangs up when the
/// test says to, and answers an ask for its outputs with those the test
/// set, each connection on its own, as niri does. Any other ask, as an
/// act on a screen, is kept and answered handled.
struct Niri {
    send: Sender<Option<String>>,
    streams: Arc<Mutex<usize>>,
    outputs: Arc<Mutex<Value>>,
    acts: Arc<Mutex<Vec<Value>>>,
}

impl Niri {
    fn new(socket: &Path) -> Niri {
        let listener = UnixListener::bind(socket).expect("the stand-in listens");
        let (send, lines): (Sender<Option<String>>, Receiver<Option<String>>) = mpsc::channel();
        let lines = Arc::new(Mutex::new(lines));
        let streams = Arc::new(Mutex::new(0));
        let outputs = Arc::new(Mutex::new(json!({})));
        let acts = Arc::new(Mutex::new(Vec::new()));
        let (counted, shown, done) = (
            Arc::clone(&streams),
            Arc::clone(&outputs),
            Arc::clone(&acts),
        );
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.expect("the stand-in takes each connection");
                let mut asked = String::new();
                BufReader::new(stream.try_clone().unwrap())
                    .read_line(&mut asked)
                    .unwrap();
                if asked.trim() == "\"Outputs\"" {
                    let outputs = shown.lock().unwrap().clone();
                    writeln!(stream, "{}", json!({"Ok": {"Outputs": outputs}})).unwrap();
                    continue;
                }
                if asked.trim() != "\"EventStream\"" {
                    let act = serde_json::from_str(&asked).expect("what's asked of niri is JSON");
                    done.lock().unwrap().push(act);
                    writeln!(stream, "{{\"Ok\":\"Handled\"}}").unwrap();
                    continue;
                }
                let (counted, lines) = (Arc::clone(&counted), Arc::clone(&lines));
                std::thread::spawn(move || {
                    writeln!(stream, "{{\"Ok\":\"Handled\"}}").unwrap();
                    for event in BEGINNING {
                        writeln!(stream, "{event}").unwrap();
                    }
                    *counted.lock().unwrap() += 1;
                    // Until the test says to hang up.
                    let lines = lines.lock().unwrap();
                    while let Ok(Some(line)) = lines.recv() {
                        writeln!(stream, "{line}").unwrap();
                    }
                    let _ = stream.shutdown(std::net::Shutdown::Both);
                });
            }
        });
        Niri {
            send,
            streams,
            outputs,
            acts,
        }
    }

    /// What's been asked of it besides its events and its outputs.
    fn acts(&self) -> Vec<Value> {
        self.acts.lock().unwrap().clone()
    }

    /// The outputs it answers with from now on.
    fn shows(&self, outputs: &Value) {
        outputs.clone_into(&mut self.outputs.lock().unwrap());
    }

    fn says(&self, event: &Value) {
        self.send.send(Some(event.to_string())).unwrap();
    }

    fn hangs_up(&self) {
        self.send.send(None).unwrap();
    }

    fn streams(&self) -> usize {
        *self.streams.lock().unwrap()
    }
}

/// A stand-in for the machine daemon's socket, which answers a watch with
/// a backlight lighting eDP-1 at half, and an act done, as the machine
/// daemon does, and holds each connection until the daemon hangs up,
/// keeping what it was asked and how many stay open.
struct Machine {
    asked: Arc<Mutex<Vec<Value>>>,
    open: Arc<Mutex<usize>>,
}

impl Machine {
    fn new(socket: &Path) -> Machine {
        let listener = UnixListener::bind(socket).expect("the stand-in listens");
        let (asked, open) = (Arc::new(Mutex::new(Vec::new())), Arc::new(Mutex::new(0)));
        let (kept, counted) = (Arc::clone(&asked), Arc::clone(&open));
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.expect("the stand-in takes each connection");
                let (kept, counted) = (Arc::clone(&kept), Arc::clone(&counted));
                std::thread::spawn(move || {
                    let mut lines = BufReader::new(stream.try_clone().unwrap());
                    let mut line = String::new();
                    lines.read_line(&mut line).unwrap();
                    let watch: Value = serde_json::from_str(&line).unwrap_or_default();
                    let backlight = json!({"key": "backlight:intel_backlight",
                        "kind": "backlight", "device": "intel_backlight", "brightness": 48,
                        "max_brightness": 96, "connector": "eDP-1"});
                    let answer = if watch["ask"] == "act" {
                        json!({"id": watch["id"], "done": true})
                    } else {
                        json!({"id": watch["id"], "records": [backlight]})
                    };
                    // Kept before it's answered, so whoever reads the
                    // answer finds the ask among what was asked.
                    kept.lock().unwrap().push(watch);
                    writeln!(stream, "{answer}").unwrap();
                    *counted.lock().unwrap() += 1;
                    // Until the daemon hangs up.
                    while lines.read_line(&mut line).is_ok_and(|read| read > 0) {}
                    *counted.lock().unwrap() -= 1;
                });
            }
        });
        Machine { asked, open }
    }

    fn open(&self) -> usize {
        *self.open.lock().unwrap()
    }
}

struct Running {
    daemon: Daemon,
    niri: Niri,
    machine: Machine,
}

impl Running {
    fn new(test: &str) -> Running {
        Running::through(test, &[])
    }

    /// Started by `launcher` and its arguments, each given the socket's
    /// path where it says `{socket}`, rather than on its own.
    fn through(test: &str, launcher: &[&str]) -> Running {
        Running::started(test, launcher, None)
    }

    /// Handed the launcher's words, niri showing these outputs.
    fn worded(test: &str, outputs: &Value) -> Running {
        Running::started(test, &[], Some(outputs))
    }

    fn started(test: &str, launcher: &[&str], outputs: Option<&Value>) -> Running {
        let folder = std::env::temp_dir().join(format!("windows-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        for (path, text) in [
            (
                "far/applications/kitty.desktop",
                "[Desktop Entry]\nType=Application\nName=kitty\n",
            ),
            (
                "far/applications/google-chrome.desktop",
                "[Desktop Entry]\nType=Application\nName=Google Chrome\n",
            ),
            (
                "far/applications/portal.desktop",
                "[Desktop Entry]\nType=Application\nName=Portal\n",
            ),
        ] {
            let file = folder.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        }
        std::fs::create_dir_all(folder.join("near/applications")).unwrap();
        std::fs::create_dir_all(folder.join("daemons")).unwrap();
        let niri = Niri::new(&folder.join("niri.sock"));
        let machine = Machine::new(&folder.join("machine.sock"));
        let socket = folder.join("daemons").join("windows.sock");
        let words = folder.join("words.json");
        if let Some(outputs) = outputs {
            niri.shows(outputs);
            std::fs::write(&words, SCREEN_WORDS).unwrap();
        }
        let program = env!("CARGO_BIN_EXE_windows");
        let mut command = match launcher.split_first() {
            Some((first, arguments)) => {
                let mut command = Command::new(first);
                for argument in arguments {
                    command.arg(argument.replace("{socket}", &socket.to_string_lossy()));
                }
                command.arg(program);
                command
            }
            None => Command::new(program),
        };
        command.arg(&socket);
        command.arg("--portal").arg(PORTALS_MARK);
        if outputs.is_some() {
            command.arg("--words").arg(&words);
            command.arg("--machine").arg(folder.join("machine.sock"));
        }
        command
            .env("NIRI_SOCKET", folder.join("niri.sock"))
            .env("XDG_DATA_HOME", folder.join("near"))
            .env("XDG_DATA_DIRS", folder.join("far"))
            .env("XDG_STATE_HOME", folder.join("state"))
            .stderr(Stdio::null());
        let running = Running {
            daemon: Daemon::start(&mut command, socket, folder),
            niri,
            machine,
        };
        // One systemd starts begins only as it's first asked.
        if launcher.is_empty() {
            running.hears_niri();
        }
        running
    }

    fn hears_niri(&self) {
        until("the daemon never heard niri", || self.niri.streams() == 1);
    }

    fn path(&self, path: &str) -> PathBuf {
        self.daemon.folder().join(path)
    }

    /// A client watching the windows, once the daemon holds all three.
    fn watching(&self) -> (Client, Vec<Value>) {
        let mut client = self.daemon.client();
        loop {
            let said = client.ask(&json!({"id": 1, "ask": "watch", "kind": "window"}));
            let records = said["records"].as_array().cloned().unwrap_or_default();
            if records.len() == 3 {
                return (client, records);
            }
            client.ask(&json!({"id": 1, "ask": "unwatch"}));
        }
    }
}

/// The mark the daemon is told opens the title of a terminal the portal
/// runs in, as a theme might name one.
const PORTALS_MARK: &str = "\u{2302}";

/// The launcher's words for its Screens, as words.json says them, which
/// screens.rs's own tests read too.
const SCREEN_WORDS: &str = include_str!("screen-words.json");

/// A screen niri lays out at this scale, or, with none, one it lays
/// nothing out on.
fn screen(make: &str, scale: Option<f64>) -> Value {
    json!({"make": make, "model": "0x1234", "current_mode": 0,
        "modes": [{"width": 2880, "height": 1920, "refresh_rate": 120_000}],
        "logical": scale.map(|scale| json!({"scale": scale})), "powered_off": false})
}

/// The records a watch was told first, those inside a row left out, as a
/// screen's settings are.
fn placed(said: &Value) -> Vec<Value> {
    said["records"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|record| record["row"].get("parent").is_none())
        .cloned()
        .collect()
}

/// Whether a watch's records were made after the light was read as the
/// daemon started: the Brightness inside the screen holding it says the
/// stand-in's half. The light is read on a thread of its own, so it can
/// come after a watch's first answer, and its change would be heard
/// before the one a case waits on.
fn lit(said: &Value) -> bool {
    said["records"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|record| {
            record["key"] == "row:displays:setting:eDP-1:brightness"
                && record["row"]["side"] == json!([{"said": "50%"}])
        })
}

/// The keys of the records a message changed, those inside a row left
/// out, as a screen's settings are.
fn keys(said: &Value) -> Vec<String> {
    said["changed"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|record| record["row"].get("parent").is_none())
        .filter_map(|record| record["key"].as_str().map(str::to_owned))
        .collect()
}

fn window(id: u64, title: &str, app_id: &str, workspace: u64, column: u64, secs: u64) -> Value {
    json!({"WindowOpenedOrChanged": {"window": {
        "id": id, "title": title, "app_id": app_id, "pid": 100 + id, "workspace_id": workspace,
        "is_focused": false, "is_floating": false, "is_urgent": false,
        "layout": {"pos_in_scrolling_layout": [column, 1], "tile_size": [640, 800]},
        "focus_timestamp": {"secs": secs, "nanos": 0}}}})
}

#[test]
fn hello_says_it_answers_on_the_socket_systemd_hands_it() {
    // systemd-socket-activate hands on only the environment it's told to.
    let running = Running::through(
        "hello",
        &[
            "systemd-socket-activate",
            "--listen={socket}",
            "-E",
            "NIRI_SOCKET",
            "-E",
            "XDG_DATA_HOME",
            "-E",
            "XDG_DATA_DIRS",
        ],
    );
    let said = running
        .daemon
        .client()
        .ask(&json!({"id": 1, "ask": "hello", "version": 1}));
    running.hears_niri();
    assert_eq!(said["domain"], "windows");
    assert_eq!(said["version"], 1);
    assert_eq!(said["state"], "answering");
    assert_eq!(said["sources"]["entries"], "answering");
    // The entries reached it through what systemd handed on: Chrome's
    // window is named by its entry.
    let (_, records) = running.watching();
    assert!(
        records
            .iter()
            .any(|record| record["entry"] == "google-chrome"),
        "no window was named by its entry: {records:?}"
    );
}

#[test]
fn a_watch_answers_every_window_named_the_one_used_last_first() {
    let running = Running::new("watch");
    let (_, records) = running.watching();
    let order: Vec<&Value> = records.iter().map(|record| &record["key"]).collect();
    assert_eq!(order, ["window:10", "window:13", "window:11"]);
    assert_eq!(records[0]["app_id"], "kitty");
    assert_eq!(records[0]["session"], true);
    assert_eq!(records[0]["focused"], true);
    assert_eq!(records[1]["elsewhere"], true);
    assert_eq!(records[1]["program"], "foot");
    assert_eq!(records[2]["named"], "Inbox");
    assert_eq!(records[2]["entry"], "google-chrome");
}

#[test]
fn a_retitle_tells_only_its_window() {
    let running = Running::new("retitle");
    let (mut client, _) = running.watching();
    running.niri.says(&window(
        11,
        "Calendar - Google Chrome",
        "google-chrome",
        1,
        2,
        900,
    ));
    let said = client.heard();
    assert_eq!(keys(&said), ["window:11"]);
    assert_eq!(said["changed"][0]["named"], "Calendar");
}

#[test]
fn a_focus_moving_tells_only_its_two_windows_and_a_resize_nothing() {
    let running = Running::new("focus");
    let (mut client, _) = running.watching();
    running
        .niri
        .says(&json!({"WindowLayoutsChanged": {"changes": [
        [10, {"pos_in_scrolling_layout": [1, 1], "tile_size": [900, 800]}]]}}));
    running
        .niri
        .says(&json!({"WindowFocusChanged": {"id": 11}}));
    let said = client.heard();
    assert_eq!(keys(&said), ["window:10", "window:11"]);
    running.niri.says(&json!({"WindowFocusTimestampChanged": {
        "id": 11, "focus_timestamp": {"secs": 1100, "nanos": 0}}}));
    let said = client.heard();
    assert_eq!(keys(&said), ["window:11"]);
    assert_eq!(said["changed"][0]["order"], 1_100_000);
}

#[test]
fn a_resize_is_told_only_to_a_watch_naming_layouts() {
    let running = Running::new("layouts");
    running.watching();
    let mut unnamed = running.daemon.client();
    let said = unnamed.ask(&json!({"id": 1, "ask": "watch"}));
    let kinds: Vec<&str> = said["records"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|record| record["key"].as_str())
        .collect();
    assert!(kinds.contains(&"screenshot"), "{kinds:?}");
    assert!(
        !kinds.iter().any(|key| key.starts_with("layout:")),
        "{kinds:?}"
    );
    let mut tiles = running.daemon.client();
    let said = tiles.ask(&json!({"id": 2, "ask": "watch", "kind": "layout"}));
    assert_eq!(said["records"].as_array().map(Vec::len), Some(3));
    running
        .niri
        .says(&json!({"WindowLayoutsChanged": {"changes": [
        [10, {"pos_in_scrolling_layout": [1, 1], "tile_size": [900, 800]}]]}}));
    let said = tiles.heard();
    assert_eq!(keys(&said), ["layout:10"]);
    assert_eq!(said["changed"][0]["tile_size"], json!([900, 800]));
    // The watch naming no kind hears the next thing that isn't a tile,
    // and not the resize before it.
    running
        .niri
        .says(&window(11, "Calendar", "google-chrome", 1, 2, 900));
    let heard = keys(&unnamed.heard());
    assert!(
        !heard.contains(&"layout:10".to_owned()),
        "a watch naming no kind heard the resize: {heard:?}"
    );
}

#[test]
fn a_watch_of_when_windows_were_used_hears_no_retitle() {
    let running = Running::new("used");
    running.watching();
    let mut client = running.daemon.client();
    let said = client.ask(&json!({"id": 2, "ask": "watch", "kind": "window",
        "fields": ["order"]}));
    assert_eq!(
        said["records"][0],
        json!({"key": "window:10", "order": 1_000_000})
    );
    running.niri.says(&window(
        11,
        "Calendar - Google Chrome",
        "google-chrome",
        1,
        2,
        900,
    ));
    running.niri.says(&json!({"WindowFocusTimestampChanged": {
        "id": 11, "focus_timestamp": {"secs": 1100, "nanos": 0}}}));
    let said = client.heard();
    assert_eq!(
        said["changed"],
        json!([{"key": "window:11", "order": 1_100_000}])
    );
}

#[test]
fn a_window_closed_is_told_gone() {
    let running = Running::new("closed");
    let (mut client, _) = running.watching();
    running.niri.says(&json!({"WindowClosed": {"id": 13}}));
    assert_eq!(client.gone(), [json!("window:13")]);
}

#[test]
fn a_watch_of_whats_open_hears_a_window_closed() {
    let running = Running::new("open");
    running.watching();
    let mut client = running.daemon.client();
    let said = client.ask(&json!({"id": 2, "ask": "watch", "kind": "windows-open"}));
    let open = &said["records"][0];
    assert_eq!(open["key"], "windows-open");
    assert_eq!(open["open"], 3);
    assert!(
        open["programs"]
            .as_array()
            .is_some_and(|programs| programs.contains(&json!({"program": "foot", "count": 1}))),
        "{open}"
    );
    running.niri.says(&json!({"WindowClosed": {"id": 13}}));
    let open = client.changed("windows-open");
    assert_eq!(open["open"], 2);
    assert!(!open["programs"].to_string().contains("foot"), "{open}");
}

#[test]
fn an_entry_added_names_its_windows_program() {
    let running = Running::new("entry");
    let (mut client, _) = running.watching();
    std::fs::write(
        running.path("near/applications/foot.desktop"),
        "[Desktop Entry]\nType=Application\nName=Foot\n",
    )
    .unwrap();
    let foot = client.changed("window:13");
    assert_eq!(foot["entry"], "foot");
    assert_eq!(foot["program"], "Foot");
}

#[test]
fn a_terminal_the_portal_titles_is_told_as_portal_s_until_its_title_is_its_own() {
    let running = Running::new("portal");
    let (mut client, _) = running.watching();
    let title = format!("{PORTALS_MARK} Gate on a Room");
    running.niri.says(&window(20, &title, "kitty", 1, 3, 800));
    let opened = client.changed("window:20");
    assert_eq!(opened["owner"], "portal");
    // To every other reader it's the terminal's window still.
    assert_eq!(opened["app_id"], "kitty");
    assert_eq!(opened["entry"], "kitty");
    // The portal ends, and the terminal's title is its shell's again.
    running.niri.says(&window(20, "~/src", "kitty", 1, 3, 800));
    assert_eq!(client.changed("window:20")["owner"], "kitty");
    // A session's window is classed apart, and never Portal's.
    running
        .niri
        .says(&window(21, &title, "pi-session.4", 1, 4, 700));
    assert_eq!(client.changed("window:21")["owner"], "kitty");
}

#[test]
fn a_reader_window_says_the_file_it_shows() {
    let running = Running::new("shows");
    let (mut client, records) = running.watching();
    assert!(
        records.iter().all(|record| record.get("file").is_none()),
        "a window said a file before any reader said one: {records:?}"
    );
    let showing = running.path("state/reader/showing");
    std::fs::create_dir_all(&showing).unwrap();
    std::fs::write(showing.join("120"), "120\t/notes/sanderling.md\n").unwrap();
    running.niri.says(&window(
        20,
        "Sanderling Notes · Reader",
        "reader",
        1,
        3,
        950,
    ));
    assert_eq!(client.changed("window:20")["file"], "/notes/sanderling.md");
}

#[test]
fn niri_gone_and_back_describes_the_desktop_again() {
    let running = Running::new("again");
    let (mut client, _) = running.watching();
    running.niri.says(&window(14, "Notes", "foot", 1, 3, 1200));
    assert_eq!(keys(&client.heard()), ["window:14"]);
    running.niri.hangs_up();
    until("the daemon never asked niri again", || {
        running.niri.streams() == 2
    });
    // The new niri's description has no window 14, so it's gone.
    assert_eq!(client.gone(), [json!("window:14")]);
    let health = running
        .daemon
        .client()
        .ask(&json!({"id": 2, "ask": "health"}));
    assert_eq!(health["sources"]["niri"]["state"], "answering");
}

/// What a watch is told until the screenshot niri is now told to say,
/// the `taken`th, reaches it, by which every line niri said before it has
/// been heard too.
fn told_through(running: &Running, watch: &mut Client, taken: u64) -> Vec<Value> {
    running
        .niri
        .says(&json!({"ScreenshotCaptured": {"path": "/tmp/marker.png"}}));
    let mut told = Vec::new();
    loop {
        let said = watch.heard();
        let marked = said["changed"].as_array().is_some_and(|changed| {
            changed
                .iter()
                .any(|record| record["key"] == "screenshot" && record["taken"] == taken)
        });
        told.push(said);
        if marked {
            return told;
        }
    }
}

/// Where in what a watch was told it first heard this, if it did.
fn first(told: &[Value], heard: impl Fn(&Value) -> bool) -> Option<usize> {
    told.iter().position(heard)
}

/// What a watch was told of the casts source, in the order told.
fn casts_said(told: &[Value]) -> Vec<Value> {
    told.iter()
        .filter_map(|said| said["sources"].get("casts").cloned())
        .collect()
}

#[test]
fn the_casts_stand_unheard_until_each_stream_of_niris_says_them() {
    let running = Running::new("casts");
    let mut watch = running.daemon.client();
    watch.ask(&json!({"id": 1, "ask": "watch", "kind": ["cast", "screenshot"]}));
    let casts = || {
        let health = running
            .daemon
            .client()
            .ask(&json!({"id": 3, "ask": "health"}));
        health["sources"]["casts"]["state"].clone()
    };
    let answering = |said: &Value| said["sources"]["casts"] == "answering";
    // The stand-in's beginning says no casts, so none are heard yet,
    // and a share begun now isn't taken for none.
    let told = told_through(&running, &mut watch, 1);
    assert_eq!(casts(), "starting", "casts heard before niri said them");
    // The stand-in is counted once it has written its beginning, which
    // the daemon may not have read by the time the watch begins. Hearing
    // niri answer then tells the watch how every source stands, casts
    // still starting among them, which is true, so only casts said heard
    // would be wrong.
    assert!(
        casts_said(&told).iter().all(|said| said == "starting"),
        "casts said heard before niri said them: {told:?}"
    );
    // Heard, a watch is told the casts before it's told they're heard.
    let sharing = json!({"stream_id": 7, "kind": "PipeWire", "is_active": true});
    running
        .niri
        .says(&json!({"CastsChanged": {"casts": [sharing]}}));
    let told = told_through(&running, &mut watch, 2);
    let cast = first(&told, |said| {
        said["changed"]
            .as_array()
            .is_some_and(|changed| changed.iter().any(|record| record["key"] == "cast:7"))
    });
    let heard = first(&told, answering);
    assert!(
        cast.is_some() && cast < heard,
        "casts heard before they were told: {told:?}"
    );
    // A niri begun again under the daemon hasn't said its casts, and
    // the last niri's no longer stand (ISXEG8 on #5399, 2026-11-17).
    running.niri.hangs_up();
    until("the daemon never asked niri again", || {
        running.niri.streams() == 2
    });
    let told = told_through(&running, &mut watch, 3);
    assert_eq!(
        casts(),
        "starting",
        "the last niri's casts stood for the new one's"
    );
    assert_eq!(
        casts_said(&told).last(),
        Some(&json!("starting")),
        "{told:?}"
    );
    // The new niri says none, so the last one's share goes before the
    // casts are heard again.
    running.niri.says(&json!({"CastsChanged": {"casts": []}}));
    let told = told_through(&running, &mut watch, 4);
    let gone = first(&told, |said| said["gone"] == json!(["cast:7"]));
    let heard = first(&told, answering);
    assert!(
        gone.is_some() && gone < heard,
        "casts heard before they were told: {told:?}"
    );
}

#[test]
fn a_watch_of_screens_summary_is_told_how_many_there_are_and_how_many_are_on() {
    let running = Running::worded(
        "screens-summary",
        &json!({"eDP-1": screen("BOE", Some(2.0)), "DP-2": screen("Dell", None)}),
    );
    let mut client = running.daemon.client();
    let summarised = |said: &Value| {
        said["records"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|record| record["key"] == "summary:displays")
            .map(|record| record["summary"]["said"].clone())
    };
    // The screens are read as the daemon starts, so a first watch can
    // come before them, as the case below waits for its rows.
    let mut said = Value::Null;
    for _ in 0..50 {
        said = client.ask(&json!({"id": 1, "ask": "watch",
            "kind": ["row", "summary"], "place": "displays"}));
        if summarised(&said) == Some(json!("1 of 2 on")) {
            return;
        }
        client.ask(&json!({"id": 1, "ask": "unwatch"}));
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    panic!("the place's summary isn't served beside its rows: {said}");
}

#[test]
fn a_watch_of_screens_is_told_each_screens_row_and_only_those_a_change_moved() {
    let running = Running::worded(
        "screens",
        &json!({"eDP-1": screen("BOE", Some(2.0)), "DP-2": screen("Dell", Some(1.0))}),
    );
    let mut client = running.daemon.client();
    let records = loop {
        let said = client.ask(&json!({"id": 1, "ask": "watch", "kind": "row",
            "place": "displays"}));
        let records = placed(&said);
        if records.len() == 3 && lit(&said) {
            break records;
        }
        client.ask(&json!({"id": 1, "ask": "unwatch"}));
    };
    let mut shown: Vec<(i64, String)> = records
        .iter()
        .map(|record| {
            let row = &record["row"];
            (row["order"].as_i64().unwrap_or(0), row["name"].to_string())
        })
        .collect();
    shown.sort();
    let names: Vec<&str> = shown.iter().map(|(_, name)| name.as_str()).collect();
    assert_eq!(
        names,
        [
            "\"Built-in Screen\"",
            "\"Dell\"",
            "\"Turn Every Screen Off\""
        ],
        "the built-in screen leads, then each by its connector: {records:?}"
    );
    // A watch naming no kind is a window's, and takes no row.
    let said = running
        .daemon
        .client()
        .ask(&json!({"id": 2, "ask": "watch"}));
    let rowed: Vec<&Value> = said["records"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|record| record["kind"] == "row")
        .collect();
    assert!(rowed.is_empty(), "a watch of no kind took rows: {rowed:?}");
    // The other screen turned off, a workspace change asks again; the
    // built-in one is no longer said focused beside another lit, and
    // Turn Every Screen Off's drawer names it alone as what it turns off.
    running
        .niri
        .shows(&json!({"eDP-1": screen("BOE", Some(2.0)), "DP-2": screen("Dell", None)}));
    running
        .niri
        .says(&serde_json::from_str::<Value>(BEGINNING[0]).unwrap());
    let said = client.heard();
    let mut told = keys(&said);
    told.sort();
    assert_eq!(
        told,
        [
            "row:displays:display:DP-2",
            "row:displays:display:eDP-1",
            "row:displays:sleep"
        ]
    );
    let off = said["changed"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|record| record["key"] == "row:displays:display:DP-2");
    assert_eq!(
        off.map(|record| &record["row"]["side"]),
        Some(&json!([{"said": "off"}])),
        "the screen turned off says so: {said}"
    );
}

#[test]
fn a_look_asked_tells_a_screen_the_shell_changed_with_nothing_in_niris_stream() {
    let running = Running::worded("look", &json!({"eDP-1": screen("BOE", Some(2.0))}));
    let mut client = running.daemon.client();
    loop {
        let said = client.ask(&json!({"id": 1, "ask": "watch", "kind": "row",
            "place": "displays"}));
        if placed(&said).len() == 2 && lit(&said) {
            break;
        }
        client.ask(&json!({"id": 1, "ask": "unwatch"}));
    }
    // Scaled by the shell, niri's stream says nothing; asked to look, the
    // daemon asks niri, and its row is told before the look is answered.
    running
        .niri
        .shows(&json!({"eDP-1": screen("BOE", Some(1.5))}));
    let looked = running
        .daemon
        .client()
        .ask(&json!({"id": 2, "ask": "look"}));
    assert_eq!(
        looked["looked"], true,
        "a daemon making rows looks: {looked}"
    );
    let said = client.heard();
    assert_eq!(keys(&said), ["row:displays:display:eDP-1"]);
    let row = &said["changed"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|record| record["key"] == "row:displays:display:eDP-1")
        .expect("the screen's row changed")["row"];
    assert_eq!(
        row["note"], "2880 \u{d7} 1920 \u{b7} 120 Hz \u{b7} scale 1.5\u{d7}",
        "the new scale is said: {said}"
    );
    assert_eq!(
        row["held"]["line"]["scale"]["now"], "1.5",
        "the : line's scale isn't niri's as it is now: {said}"
    );
}

#[test]
fn a_screens_return_is_served_and_done_on_niri() {
    let running = Running::worded("act", &json!({"eDP-1": screen("BOE", Some(2.0))}));
    let mut client = running.daemon.client();
    let row = loop {
        let said = client.ask(&json!({"id": 1, "ask": "list", "kind": "row",
            "place": "displays"}));
        let found = said["records"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|record| record["key"] == "row:displays:display:eDP-1");
        if let Some(record) = found {
            break record["row"].clone();
        }
    };
    let act = &row["acts"][0];
    assert_eq!(
        act["key"], "displays:focus",
        "a lit screen's Return focuses it: {row}"
    );
    let mut asked = act["ask"].clone();
    asked["id"] = json!(2);
    let done = client.ask(&asked);
    assert_eq!(
        done,
        json!({"id": 2, "done": true}),
        "the act was answered otherwise"
    );
    assert_eq!(
        running.niri.acts(),
        [json!({"Action": {"FocusMonitor": {"output": "eDP-1"}}})],
        "niri was asked otherwise"
    );
}

/// The first fact of the built-in screen's drawer, among a watch's
/// records or its changes, with what it says.
fn leading(records: &Value) -> Option<(String, String)> {
    let fact = records
        .as_array()?
        .iter()
        .find(|record| record["key"] == "row:displays:display:eDP-1")?["row"]["drawer"]["facts"][0]
        .clone();
    Some((
        fact["name"].as_str()?.to_owned(),
        fact["said"].as_str().unwrap_or("").to_owned(),
    ))
}

#[test]
fn a_screen_looked_at_reads_its_light_from_the_machine_daemon_until_it_isnt() {
    let running = Running::worded("light", &json!({"eDP-1": screen("BOE", Some(2.0))}));
    let mut client = running.daemon.client();
    let records = loop {
        let said = client.ask(&json!({"id": 1, "ask": "watch", "kind": "row",
            "place": "displays"}));
        if placed(&said).len() == 2 {
            break said["records"].clone();
        }
        client.ask(&json!({"id": 1, "ask": "unwatch"}));
    };
    assert_ne!(
        leading(&records).map(|(name, _)| name).as_deref(),
        Some("Brightness"),
        "a screen nothing looks at says its light: {records}"
    );
    // Read once as the daemon starts, the light is hung up on at once.
    until("the light is watched while nothing looks", || {
        running.machine.open() == 0
    });
    let read = running.machine.asked.lock().unwrap().len();
    // The shell's watch ahead, as a screen is selected.
    let mut ahead = running.daemon.client();
    ahead.ask(&json!({"id": "ahead", "ask": "watch", "kind": "row",
        "keys": ["row:displays:display:eDP-1"]}));
    until("the light was never watched", || {
        running.machine.open() == 1
    });
    let asked = running.machine.asked.lock().unwrap()[read].clone();
    assert_eq!(
        asked["kind"],
        json!(["backlight", "light", "brightness", "warmth"]),
        "the light's kinds aren't what's watched: {asked}"
    );
    loop {
        let said = client.heard();
        if let Some((name, told)) = leading(&said["changed"]).filter(|(_, told)| !told.is_empty()) {
            assert_eq!(
                (name.as_str(), told.as_str()),
                ("Brightness", "50% \u{b7} 48 of 96 steps"),
                "the light read isn't said first: {said}"
            );
            break;
        }
    }
    // Unselected, the machine daemon is hung up on, and the light goes.
    ahead.ask(&json!({"id": "ahead", "ask": "unwatch"}));
    until("the light was watched after the look", || {
        running.machine.open() == 0
    });
    let said = client.heard();
    assert_ne!(
        leading(&said["changed"]).map(|(name, _)| name).as_deref(),
        Some("Brightness"),
        "a screen no longer looked at still says its light: {said}"
    );
}

#[test]
fn a_warmth_switch_is_asked_of_the_machine_daemon_and_answered_as_it_answers() {
    let running = Running::worded("warmth", &json!({"eDP-1": screen("BOE", Some(2.0))}));
    let mut client = running.daemon.client();
    let done = client.ask(&json!({"id": 3, "ask": "light", "do": "night-light", "on": true}));
    assert_eq!(
        done,
        json!({"id": 3, "done": true}),
        "the switch was answered otherwise"
    );
    // The light's read as the daemon starts may come before the act or
    // after it, so the act is looked for among everything asked.
    let asked = running.machine.asked.lock().unwrap().clone();
    let acts: Vec<&Value> = asked.iter().filter(|one| one["ask"] == "act").collect();
    assert_eq!(
        acts,
        vec![&json!({"id": 3, "ask": "act", "act": "night-light", "on": true})],
        "the machine daemon was asked otherwise: {asked:?}"
    );
    let refused = client.ask(&json!({"id": 4, "ask": "light", "do": "dim"}));
    assert_eq!(
        refused["error"]["code"], "unknown-act",
        "a light act it doesn't know was answered otherwise: {refused}"
    );
}

#[test]
fn a_brightness_level_is_asked_of_the_machine_daemon_as_the_keys_set_it() {
    let running = Running::worded("level", &json!({"eDP-1": screen("BOE", Some(2.0))}));
    let mut client = running.daemon.client();
    let done = client.ask(&json!({"id": 5, "ask": "light", "do": "brightness", "share": 40}));
    assert_eq!(
        done,
        json!({"id": 5, "done": true}),
        "the level was answered otherwise"
    );
    // :set brightness=0 asks none, which would leave the screen black.
    client.ask(&json!({"id": 6, "ask": "light", "do": "brightness", "share": 0}));
    let asked = running.machine.asked.lock().unwrap().clone();
    let acts: Vec<&Value> = asked.iter().filter(|one| one["ask"] == "act").collect();
    assert_eq!(
        acts,
        vec![
            &json!({"id": 5, "ask": "act", "act": "brightness", "share": 40}),
            &json!({"id": 6, "ask": "act", "act": "brightness", "share": 1}),
        ],
        "the machine daemon was asked otherwise: {asked:?}"
    );
}

#[test]
fn an_ask_or_kind_it_doesnt_know_is_refused() {
    let running = Running::new("refused");
    let mut client = running.daemon.client();
    let said = client.ask(&json!({"id": 1, "ask": "close"}));
    assert_eq!(said["error"]["code"], "unknown-ask");
    let said = client.ask(&json!({"id": 2, "ask": "watch", "kind": "program"}));
    assert_eq!(said["error"]["code"], "unknown-kind");
}
