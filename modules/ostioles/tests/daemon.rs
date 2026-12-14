//! The daemon over its socket, following windows that stand in for
//! ostioles: hello says the folder it follows answers; a window open
//! before the daemon started is in its first answer; one opened after is
//! told to a watch, as its own socket says it, nulls and all, under its
//! own key; what a window says of itself anew is told; a window that
//! ended, and one killed with its socket left behind, is told gone; the
//! window touched last is listed first; a record said at one window's
//! socket under another's key is no window's; and, started as systemd
//! starts it, it answers on the socket handed to it.
//!
//! A window standing in is this test program run again as a process of
//! its own (`a_window_standing_in`), since a window's socket is named for
//! its process and a window that ends is a process that ended. It serves
//! through daemon-serve, as an ostiole does, one `window` record at the
//! socket of its own number in the folder it's told, and takes one ask no
//! ostiole does, `says`, by which a case moves what it says of itself.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, OnceLock};

use daemon_client::{Client, Daemon, until};
use daemon_serve::asks::Domain;
use daemon_serve::serve::{self, Shared};
use serde_json::{Value, json};

/// The case that is a window standing in, run only as another starts it.
const STANDING_IN: &str = "a_window_standing_in";

/// Names the folder a window standing in makes its socket in.
const WINDOWS: &str = "OSTIOLES_TEST_WINDOWS";

/// Names what a window standing in says of itself, beside its key, kind
/// and process: JSON, a field named `key` said in place of its own.
const SAYS: &str = "OSTIOLES_TEST_SAYS";

/// A window as its own socket's hello names it.
const WINDOW: Domain = Domain {
    name: "ostiole-window",
    kinds: &["window"],
    sole: &[],
    named_only: &[],
};

/// A window standing in: serves its one record until it's killed. As a
/// case of its own it does nothing, having been told no folder.
#[test]
#[ignore = "a window standing in, run only as a case starts it"]
fn a_window_standing_in() {
    let Some(folder) = std::env::var_os(WINDOWS) else {
        return;
    };
    let process = std::process::id();
    let says = std::env::var(SAYS).expect("a window standing in is told what it says");
    let says = serde_json::from_str(&says).expect("what it says is JSON");
    let record = Arc::new(Mutex::new(said_first(process, &says)));
    // What serves its record, which its own ask reaches once it's made.
    let serving: Arc<OnceLock<Arc<Shared>>> = Arc::default();
    let own = {
        let (serving, record) = (Arc::clone(&serving), Arc::clone(&record));
        Box::new(move |said: &Value| {
            if said["ask"] != "says" {
                return None;
            }
            let mut record = record.lock().expect("its record is held");
            laid_over(&mut record, &said["fields"]);
            serving.get()?.change(vec![record.clone()], json!({}));
            Some(json!({"said": true}))
        })
    };
    let shared = Shared::new(WINDOW, own);
    let _ = serving.set(Arc::clone(&shared));
    // Its record is held before its socket is there to ask.
    let first = record.lock().expect("its record is held").clone();
    shared.change(vec![first], json!({}));
    let socket = PathBuf::from(folder).join(process.to_string());
    let listener = serve::listen(&socket).expect("the window's socket is made");
    serve::accept(shared, listener);
    loop {
        std::thread::park();
    }
}

/// A window's record as it first says it: its key, kind and process, and
/// over them what it was told to say.
fn said_first(process: u32, says: &Value) -> Value {
    let mut record = json!({
        "key": format!("window:{process}"), "kind": "window", "process": process,
    });
    laid_over(&mut record, says);
    record
}

/// Lays each of `fields` over `record`, a null as a null.
fn laid_over(record: &mut Value, fields: &Value) {
    for (field, value) in fields.as_object().into_iter().flatten() {
        record[field] = value.clone();
    }
}

/// What an ostiole on the cell at `address` says of itself, touched
/// `touched` milliseconds into the epoch.
fn on(address: &str, touched: u64) -> Value {
    json!({
        "terminal": 4242,
        "shows": {"address": address, "session": "0199-aa", "name": "A Cell", "machine": null},
        "opening": null,
        "typing": "cell",
        "focused": false,
        "touched": touched,
        "buffers": [address],
        "since": 1000,
    })
}

/// A window standing in, killed once it's dropped.
struct Window {
    child: Child,
    socket: PathBuf,
}

impl Window {
    /// A window opened in `windows` that says `says` of itself, once its
    /// socket is there.
    fn open(windows: &Path, says: &Value) -> Window {
        let child = Command::new(std::env::current_exe().expect("this test has a path"))
            .args([STANDING_IN, "--exact", "--ignored", "--quiet"])
            .env(WINDOWS, windows)
            .env(SAYS, says.to_string())
            .stdout(Stdio::null())
            .spawn()
            .expect("a window standing in starts");
        let socket = windows.join(child.id().to_string());
        let window = Window { child, socket };
        until("the window's socket never came", || window.socket.exists());
        window
    }

    /// The key its record is served by.
    fn key(&self) -> String {
        format!("window:{}", self.child.id())
    }

    /// Its record whole, as it says it once it says `says`.
    fn record(&self, says: &Value) -> Value {
        said_first(self.child.id(), says)
    }

    /// Has it say `fields` of itself from now.
    fn says(&self, fields: &Value) {
        let said =
            Client::connect(&self.socket).ask(&json!({"id": 1, "ask": "says", "fields": fields}));
        assert_eq!(said["said"], true, "the window took what it says: {said}");
    }

    /// Ends it as an ostiole ends by itself: its socket goes, then it.
    fn ends(mut self) {
        std::fs::remove_file(&self.socket).expect("its socket goes");
        self.is_killed();
    }

    /// Kills it outright, its socket left where it was, and waits for it
    /// to have gone, so no process of its number is left.
    fn is_killed(&mut self) {
        self.child.kill().expect("the window is killed");
        self.child.wait().expect("the window has ended");
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        // One a case killed or ended has nothing left to kill.
        if matches!(self.child.try_wait(), Ok(None)) {
            self.is_killed();
        }
    }
}

/// The daemon running, over a folder of its own.
struct Running {
    daemon: Daemon,
}

impl Running {
    /// The daemon started as `launcher` starts it, `{socket}` in it the
    /// daemon's socket, or by itself with none; `before` is run first,
    /// given the windows' folder, for what is there as it starts.
    fn through<Before>(
        name: &str,
        launcher: &[&str],
        before: impl FnOnce(&Path) -> Before,
    ) -> (Running, Before) {
        let folder = std::env::temp_dir().join(format!("ostioles-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(folder.join("daemons")).expect("the daemons' folder is made");
        let windows = folder.join("portal/windows");
        let before = before(&windows);
        let socket = folder.join("daemons/ostioles.sock");
        let program = env!("CARGO_BIN_EXE_ostioles");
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
        command.arg(&socket).arg("--windows").arg(&windows);
        command.stderr(Stdio::null());
        let daemon = Daemon::start(&mut command, socket, folder);
        (Running { daemon }, before)
    }

    /// The daemon started by itself, with no window open.
    fn start(name: &str) -> Running {
        Running::through(name, &[], |_| ()).0
    }

    /// Where each window's socket is.
    fn windows(&self) -> PathBuf {
        self.daemon.folder().join("portal/windows")
    }

    /// A client watching the windows, and those it was answered with.
    fn watching(&self) -> (Client, Vec<Value>) {
        let mut client = self.daemon.client();
        let said = client.ask(&json!({"id": 1, "ask": "watch", "kind": "window"}));
        let records = said["records"].as_array().cloned().unwrap_or_default();
        (client, records)
    }

    /// The keys of the windows listed now, in the order listed.
    fn listed(&self) -> Vec<String> {
        let said = self
            .daemon
            .client()
            .ask(&json!({"id": 1, "ask": "list", "kind": "window"}));
        let records = said["records"].as_array().cloned().unwrap_or_default();
        let key = |record: &Value| record["key"].as_str().unwrap_or_default().to_owned();
        records.iter().map(key).collect()
    }
}

#[test]
fn hello_says_the_folder_it_follows_answers() {
    let running = Running::start("hello");

    let said = running
        .daemon
        .client()
        .ask(&json!({"id": 1, "ask": "hello"}));

    assert_eq!(said["version"], 1, "the interface's version: {said}");
    assert_eq!(said["domain"], "ostioles", "its domain: {said}");
    assert_eq!(
        said["sources"],
        json!({"windows": "answering"}),
        "how the windows' folder stands: {said}"
    );
}

#[test]
fn a_window_open_before_it_started_is_in_its_first_answer() {
    let says = on("K7QF2M", 5000);
    let (running, window) =
        Running::through("open-before", &[], |windows| Window::open(windows, &says));

    let said = running
        .daemon
        .client()
        .ask(&json!({"id": 1, "ask": "list", "kind": "window"}));

    assert_eq!(
        said["records"],
        json!([window.record(&says)]),
        "the first answer holds the window as its socket says it"
    );
}

#[test]
fn a_window_opened_after_is_told_as_its_socket_says_it() {
    let running = Running::start("opened-after");
    let (mut client, records) = running.watching();
    assert_eq!(records, Vec::<Value>::new(), "no window is open yet");

    let says = on("K7QF2M", 5000);
    let window = Window::open(&running.windows(), &says);

    assert_eq!(
        client.changed(&window.key()),
        window.record(&says),
        "the window, under its own key, its nulls as it says them"
    );
}

#[test]
fn what_a_window_says_anew_is_told() {
    let running = Running::start("says-anew");
    let (mut client, _) = running.watching();
    let says = on("K7QF2M", 5000);
    let window = Window::open(&running.windows(), &says);
    client.changed(&window.key());

    let turned = json!({"shows": null, "opening": "B3QV1X", "touched": 6000});
    window.says(&turned);

    let told = client.changed(&window.key());
    assert_eq!(told["shows"], Value::Null, "the cell it shows: {told}");
    assert_eq!(told["opening"], "B3QV1X", "the cell it opens: {told}");
    assert_eq!(told["touched"], 6000, "when it was touched: {told}");
    assert_eq!(
        told["buffers"],
        json!(["K7QF2M"]),
        "what it didn't say anew: {told}"
    );
}

#[test]
fn a_window_that_ended_is_told_gone() {
    let running = Running::start("ended");
    let (mut client, _) = running.watching();
    let window = Window::open(&running.windows(), &on("K7QF2M", 5000));
    let key = window.key();
    client.changed(&key);

    window.ends();

    assert_eq!(client.gone(), [json!(key)], "the window that ended");
}

#[test]
fn a_window_killed_is_told_gone_though_its_socket_stays() {
    let running = Running::start("killed");
    let (mut client, _) = running.watching();
    let mut window = Window::open(&running.windows(), &on("K7QF2M", 5000));
    client.changed(&window.key());

    window.is_killed();

    assert_eq!(client.gone(), [json!(window.key())], "the window killed");
    assert!(
        window.socket.exists(),
        "its socket was taken away, which is its window's to do"
    );
}

#[test]
fn the_window_touched_last_is_listed_first() {
    let running = Running::start("touched-last");
    let earlier = Window::open(&running.windows(), &on("K7QF2M", 5000));
    let later = Window::open(&running.windows(), &on("B3QV1X", 7000));
    let both = [later.key(), earlier.key()];
    until("the two windows were never listed, the later first", || {
        running.listed() == both
    });

    earlier.says(&json!({"touched": 9000}));

    let turned = [earlier.key(), later.key()];
    until("the window touched since was never listed first", || {
        running.listed() == turned
    });
}

#[test]
fn a_record_under_another_windows_key_is_no_windows() {
    let running = Running::start("anothers-key");
    let mut says = on("K7QF2M", 9000);
    says["key"] = json!("window:1");
    let _posing = Window::open(&running.windows(), &says);
    let window = Window::open(&running.windows(), &on("B3QV1X", 5000));

    // The window posing opened first and was touched last, so it would be
    // listed by now, and ahead, were it listed at all.
    until("the window under its own key was never listed", || {
        running.listed().contains(&window.key())
    });
    assert_eq!(running.listed(), [window.key()]);
}

#[test]
fn started_as_systemd_starts_it_it_answers_on_the_socket_handed_it() {
    let says = on("K7QF2M", 5000);
    let (running, window) = Running::through(
        "handed",
        &["systemd-socket-activate", "--listen={socket}"],
        |windows| Window::open(windows, &says),
    );

    let said = running
        .daemon
        .client()
        .ask(&json!({"id": 1, "ask": "list", "kind": "window"}));

    assert_eq!(
        said["records"],
        json!([window.record(&says)]),
        "the window open as its first ask started it"
    );
}
