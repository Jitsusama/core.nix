//! The daemon as senders and the shell meet it: a session bus of the
//! test's own, started with dbus-daemon from the build's inputs, the
//! daemon serving the notifications name on it, and a client asking it
//! over its socket.

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use daemon_client::{Client, Daemon, until};
use serde_json::{Value, json};
use zbus::blocking::{Connection, MessageIterator, Proxy, fdo::DBusProxy};
use zbus::zvariant::Value as Variant;

const NAME: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";

/// A session bus of the test's own, listening in the test's folder,
/// which goes with it.
struct Bus {
    child: Child,
    address: String,
    folder: PathBuf,
}

impl Bus {
    fn start(folder: &Path) -> Bus {
        let config = folder.join("bus.conf");
        std::fs::write(
            &config,
            format!(
                "<busconfig><type>session</type>\
                 <listen>unix:dir={}</listen><auth>EXTERNAL</auth>\
                 <policy context=\"default\"><allow send_destination=\"*\" eavesdrop=\"true\"/>\
                 <allow eavesdrop=\"true\"/><allow own=\"*\"/></policy></busconfig>",
                folder.display()
            ),
        )
        .expect("the bus's config is written");
        let mut child = Command::new("dbus-daemon")
            .arg(format!("--config-file={}", config.display()))
            .arg("--nofork")
            .arg("--print-address")
            .stdout(Stdio::piped())
            .spawn()
            .expect("dbus-daemon starts");
        let mut address = String::new();
        BufReader::new(child.stdout.take().expect("its address is piped"))
            .read_line(&mut address)
            .expect("dbus-daemon says its address");
        Bus {
            child,
            address: address.trim().to_owned(),
            folder: folder.to_owned(),
        }
    }

    fn connect(&self) -> Connection {
        zbus::blocking::connection::Builder::address(self.address.as_str())
            .and_then(zbus::blocking::connection::Builder::build)
            .expect("the bus is reached")
    }
}

/// Who holds the notifications name on the bus this reaches, if anyone.
fn owner(connection: &Connection) -> Option<String> {
    let bus = DBusProxy::new(connection).expect("the bus answers");
    let name = NAME.try_into().expect("the name is well formed");
    bus.get_name_owner(name).ok().map(|owner| owner.to_string())
}

impl Drop for Bus {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// A folder of the test's own, with every sender's level, none set.
fn folder(test: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("notices-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("the test's folder is made");
    std::fs::write(folder.join("levels.json"), "{}").expect("the levels are written");
    std::fs::write(folder.join("marks.json"), r#"{"slack": "f198"}"#)
        .expect("the marks are written");
    folder
}

/// The daemon over the test's folder and bus.
fn notices(folder: &Path, bus: &Bus) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_notices"));
    command
        .arg("--socket")
        .arg(folder.join("notices.sock"))
        .arg("--state")
        .arg(folder.join("state"))
        .arg("--levels")
        .arg(folder.join("levels.json"))
        .arg("--senders")
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/senders.json"))
        .arg("--quiet")
        .arg(folder.join("quiet"))
        .arg("--vocabulary")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../quickshell/launcher/words.json"
        ))
        .arg("--marks")
        .arg(folder.join("marks.json"))
        .env("DBUS_SESSION_BUS_ADDRESS", &bus.address);
    // The chat programs judged by who Joel is in them, where the test
    // wrote any.
    let addressed = folder.join("addressed.json");
    if addressed.exists() {
        command.arg("--addressed").arg(addressed);
    }
    command
}

/// A stand-in for a chat program's daemon at `socket`: asked what Joel
/// set in the program, it says he's Ada there and that Merge Bot is a
/// bot while `says` is `KNOWS`, that it's signed out at `SIGNED_OUT`,
/// and at `LEARNING` that it knows no bot yet and is still learning
/// them, as one started after a boot does.
fn chat_daemon(socket: &Path, says: Arc<AtomicU8>) {
    let listener = UnixListener::bind(socket).expect("the stand-in listens");
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut asked = String::new();
            if BufReader::new(&stream).read_line(&mut asked).is_err() {
                continue;
            }
            let answer = match says.load(Ordering::SeqCst) {
                KNOWS if asked.contains("\"addressed\"") => {
                    json!({"id": 1, "names": ["ada"], "bots": ["Merge Bot"]})
                }
                LEARNING if asked.contains("\"addressed\"") => {
                    json!({"id": 1, "names": ["ada"], "bots": [], "learning": true})
                }
                _ => json!({"id": 1, "error": {"code": "signed-out"}}),
            };
            let _ = writeln!(&stream, "{answer}");
        }
    });
}

/// What `chat_daemon` says: who he is and a bot, that it's signed out,
/// or who he is and that it's still learning his bots.
const KNOWS: u8 = 0;
const SIGNED_OUT: u8 = 1;
const LEARNING: u8 = 2;

/// Which of his kinds the daemon says a direct message in Slack from
/// Merge Bot is, sent now.
fn kind_of_a_bots(connection: &Connection, client: &mut Client) -> Value {
    let none: &[&str] = &[];
    let sent = (
        "Slack",
        0u32,
        "slack",
        "[work] from Merge Bot",
        "merged",
        none,
        HashMap::<&str, Variant>::new(),
        5000i32,
    );
    let id: u32 = Proxy::new(connection, NAME, PATH, NAME)
        .and_then(|proxy| proxy.call("Notify", &sent))
        .expect("the notice is taken");
    held(client, &format!("notice:{id}"))["notice"]["noticeKind"].clone()
}

/// The daemon started over the test's folder, once it holds the name and
/// its socket is there.
fn started(folder: &Path, bus: &Bus, connection: &Connection) -> Child {
    let daemon = notices(folder, bus).spawn().expect("the daemon starts");
    until("the daemon never took the name", || {
        owner(connection).is_some()
    });
    until("the socket never came", || {
        folder.join("notices.sock").exists()
    });
    daemon
}

/// Stops the daemon, its socket going with it so the next start's is
/// waited for.
fn stopped(mut daemon: Child, folder: &Path) {
    let _ = daemon.kill();
    let _ = daemon.wait();
    let _ = std::fs::remove_file(folder.join("notices.sock"));
}

/// Sends a notice as a sender does, saying the id it was given.
fn notify(
    connection: &Connection,
    summary: &str,
    actions: &[&str],
    hints: HashMap<&str, Variant>,
) -> u32 {
    Proxy::new(connection, NAME, PATH, NAME)
        .and_then(|proxy| {
            proxy.call(
                "Notify",
                &(
                    "kitty",
                    0u32,
                    "kitty",
                    summary,
                    "<b>make</b> finished",
                    actions,
                    hints,
                    5000i32,
                ),
            )
        })
        .expect("the notice is taken")
}

/// The record held under this key, as the shell would get it.
fn got(client: &mut Client, id: u64, key: &str) -> Value {
    let answer = client.ask(&json!({"id": id, "ask": "get", "keys": [key]}));
    answer["records"][0].clone()
}

/// The record held under this key once there is one: the bus answers a
/// notice as it's taken, and the socket tells it a moment after, as the
/// daemon's loop hands it over.
fn held(client: &mut Client, key: &str) -> Value {
    let (client, found) = (RefCell::new(client), RefCell::new(Value::Null));
    until(&format!("{key} was never held"), || {
        let record = got(&mut client.borrow_mut(), 1, key);
        let there = !record.is_null();
        *found.borrow_mut() = record;
        there
    });
    found.into_inner()
}

#[test]
fn a_notice_is_one_record_and_its_acts_are_said_on_the_bus() {
    let folder = folder("acts");
    let bus = Bus::start(&folder);
    let connection = bus.connect();
    // Its history goes as it stops, and the bus takes the rest.
    let daemon = Daemon::start(
        &mut notices(&folder, &bus),
        folder.join("notices.sock"),
        folder.join("state"),
    );
    until("the daemon never took the name", || {
        owner(&connection).is_some()
    });
    let mut client = daemon.client();
    client.ask(&json!({"id": 1, "ask": "hello"}));
    let watched = client.ask(&json!({"id": 2, "ask": "watch", "kind": "notice"}));
    assert_eq!(watched["records"], json!([]), "none held yet: {watched}");

    let capabilities: Vec<String> = Proxy::new(&connection, NAME, PATH, NAME)
        .and_then(|proxy| proxy.call("GetCapabilities", &()))
        .expect("it says what it does");
    assert_eq!(
        capabilities,
        [
            "body",
            "body-markup",
            "body-hyperlinks",
            "actions",
            "icon-static",
            "inline-reply"
        ]
    );

    let hints = HashMap::from([
        ("urgency", Variant::U8(2)),
        ("desktop-entry", Variant::from("kitty")),
    ]);
    let id = notify(&connection, "Done", &["default", "Open"], hints);
    let key = format!("notice:{id}");
    let record = client.changed(&key);
    let notice = &record["notice"];
    assert_eq!(record["kind"], "notice");
    assert_eq!(notice["summary"], "Done");
    assert_eq!(
        notice["body"], "<b>make</b> finished",
        "the markup kept as sent"
    );
    assert_eq!(notice["entry"], "kitty");
    assert_eq!(notice["urgency"], "critical");
    assert_eq!(notice["live"], true);
    assert_eq!(
        notice["actions"],
        json!([{"id": "default", "text": "Open"}])
    );

    let signals = MessageIterator::for_match_rule(
        "type='signal',interface='org.freedesktop.Notifications'",
        &connection,
        None,
    )
    .expect("the signals are heard");
    let invoked = json!({"id": 3, "ask": "invoke", "notice": id, "action": "default",
        "token": "token-1"});
    assert_eq!(client.ask(&invoked)["done"], true);
    // The token first, so the sender can raise its window with it as it
    // hears the action, then the action, then the card closed.
    let said: Vec<(String, String)> = signals
        .take(3)
        .map(|message| {
            let message = message.expect("a signal is heard");
            let member = message
                .header()
                .member()
                .map(ToString::to_string)
                .unwrap_or_default();
            let body = if member == "NotificationClosed" {
                let (from, why): (u32, u32) = message.body().deserialize().expect("(uu)");
                assert_eq!(from, id);
                why.to_string()
            } else {
                let (from, what): (u32, String) = message.body().deserialize().expect("(us)");
                assert_eq!(from, id);
                what
            };
            (member, body)
        })
        .collect();
    assert_eq!(
        said,
        [
            ("ActivationToken".to_owned(), "token-1".to_owned()),
            ("ActionInvoked".to_owned(), "default".to_owned()),
            ("NotificationClosed".to_owned(), "2".to_owned()),
        ]
    );
    assert_eq!(
        got(&mut client, 4, &key)["notice"]["live"],
        false,
        "closed once acted on"
    );
    let again = client.ask(&invoked);
    assert_eq!(
        again["error"]["code"], "not-open",
        "a closed card does nothing: {again}"
    );
}

#[test]
fn desktop_keeps_a_notice_read_while_its_watched_then_lets_it_go() {
    let folder = folder("desktop");
    let bus = Bus::start(&folder);
    let connection = bus.connect();
    let daemon = Daemon::start(
        &mut notices(&folder, &bus),
        folder.join("notices.sock"),
        folder.join("state"),
    );
    until("the daemon never took the name", || {
        owner(&connection).is_some()
    });
    let (mut looking, asking) = (daemon.client(), RefCell::new(daemon.client()));
    let watch = json!({"id": 1, "ask": "watch", "kind": "row", "place": "notices-desktop"});
    looking.ask(&watch);
    let id = notify(&connection, "Ana", &[], HashMap::new());
    let desktop = format!("row:notices-desktop:{id}");
    let unread = looking.changed(&desktop);
    assert_eq!(
        unread["row"]["side"].as_array().map(Vec::len),
        Some(1),
        "unread, its age alone: {unread}"
    );
    let card = got(&mut asking.borrow_mut(), 2, &format!("notice:{id}"));
    assert_eq!(card["sender"]["name"], "kitty", "its card signed: {card}");
    assert_eq!(card["body"]["plain"], "make finished");
    let history = format!("row:notices-history:{id}");
    assert!(
        got(&mut asking.borrow_mut(), 3, &history).is_null(),
        "unread, it's not History's"
    );
    asking
        .borrow_mut()
        .ask(&json!({"id": 4, "ask": "mark", "notices": [id], "read": true}));
    let read = looking.changed(&desktop);
    assert_eq!(
        read["row"]["side"][0],
        json!({"said": "read"}),
        "read in place: {read}"
    );
    assert!(
        !got(&mut asking.borrow_mut(), 5, &history).is_null(),
        "and History's"
    );
    looking.ask(&json!({"id": 1, "ask": "unwatch"}));
    until("Desktop never let it go", || {
        got(&mut asking.borrow_mut(), 6, &desktop).is_null()
    });
}

#[test]
fn one_done_with_a_day_ago_is_historys_row_but_no_record_the_shell_watches() {
    let folder = folder("recent");
    let bus = Bus::start(&folder);
    let connection = bus.connect();
    // Kept from two days ago: one read then, and one still unread.
    let then = notices::bus::now_ms() - 2 * 86_400_000;
    let kept = json!({"next": 3, "notices": [
        {"id": 1, "at": then, "app": "mail", "summary": "Old", "read": true,
            "readAt": then},
        {"id": 2, "at": then, "app": "mail", "summary": "Waiting"},
    ]});
    std::fs::create_dir_all(folder.join("state")).expect("the state folder is made");
    std::fs::write(folder.join("state/notices.json"), kept.to_string())
        .expect("the history is written");
    let daemon = Daemon::start(
        &mut notices(&folder, &bus),
        folder.join("notices.sock"),
        folder.join("state"),
    );
    until("the daemon never took the name", || {
        owner(&connection).is_some()
    });
    let mut client = daemon.client();
    client.ask(&json!({"id": 1, "ask": "hello"}));
    let watched = client.ask(&json!({"id": 2, "ask": "watch", "kind": "notice"}));
    let records = &watched["records"];
    let count = records.as_array().map(Vec::len);
    assert_eq!(count, Some(1), "the unread alone: {watched}");
    assert_eq!(records[0]["key"], "notice:2");
    let history = got(&mut client, 3, "row:notices-history:1");
    assert!(!history.is_null(), "the read one is still History's");
}

/// A watch asked while the daemon is still taking the bus name is told the
/// history kept, never none: it once listened on its socket, and answered
/// there, before making its first records, which waited on the bus. Its
/// bus here never answers, so taking the name never ends and the watch is
/// always asked in what was that gap, whatever the builder's load. It
/// starts by hand, as when it's run from a terminal; under systemd the
/// socket is handed to it already listening, and what waits is accepting.
#[test]
fn a_watch_asked_while_the_bus_is_taken_is_told_the_kept_history() {
    let folder = folder("first");
    let bus = Bus::start(&folder);
    let kept = json!({"next": 2, "notices": [
        {"id": 1, "at": notices::bus::now_ms(), "app": "mail", "summary": "Waiting"},
    ]});
    std::fs::create_dir_all(folder.join("state")).expect("the state folder is made");
    std::fs::write(folder.join("state/notices.json"), kept.to_string())
        .expect("the history is written");
    // A bus that takes the connection and never says a word, so the
    // daemon waits on it for as long as the test runs.
    let stalled = folder.join("stalled.sock");
    let _silent = std::os::unix::net::UnixListener::bind(&stalled).expect("the silent bus listens");
    let daemon = Daemon::start(
        notices(&folder, &bus).env(
            "DBUS_SESSION_BUS_ADDRESS",
            format!("unix:path={}", stalled.display()),
        ),
        folder.join("notices.sock"),
        folder.join("state"),
    );
    let mut client = daemon.client();
    client.ask(&json!({"id": 1, "ask": "hello"}));
    let watched = client.ask(&json!({"id": 2, "ask": "watch", "kind": "notice"}));
    drop(daemon);
    let keys: Vec<&Value> = watched["records"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|record| &record["key"])
        .collect();
    assert_eq!(keys, ["notice:1"], "the kept one, at once: {watched}");
}

#[test]
fn the_front_is_served_as_one_comes_and_leaves_once_its_read() {
    let folder = folder("front");
    let bus = Bus::start(&folder);
    let connection = bus.connect();
    let daemon = Daemon::start(
        &mut notices(&folder, &bus),
        folder.join("notices.sock"),
        folder.join("state"),
    );
    until("the daemon never took the name", || {
        owner(&connection).is_some()
    });
    let (mut watching, mut asking) = (daemon.client(), daemon.client());
    let watch = json!({"id": 1, "ask": "watch", "kind": "front"});
    let watched = watching.ask(&watch);
    let none = watched["records"][0]["front"].clone();
    let wanted = json!({"id": null, "critical": null, "waiting": 0, "order": []});
    assert_eq!(none, wanted, "a front with nothing come: {watched}");
    let id = notify(&connection, "Ana", &[], HashMap::new());
    let front = watching.changed("front:notices")["front"].clone();
    let wanted = json!({"id": id, "critical": null, "waiting": 1, "order": [id]});
    assert_eq!(front, wanted, "the one come isn't in front");
    let mark = json!({"id": 2, "ask": "mark", "notices": [id], "read": true});
    asking.ask(&mark);
    let read = watching.changed("front:notices")["front"].clone();
    let wanted = json!({"id": null, "critical": null, "waiting": 0, "order": []});
    assert_eq!(read, wanted, "one read stayed in front");
}

#[test]
fn the_name_is_never_taken_from_another_server() {
    let folder = folder("owned");
    let bus = Bus::start(&folder);
    let other = bus.connect();
    other
        .request_name(NAME)
        .expect("another server takes the name");
    let daemon = RefCell::new(
        notices(&folder, &bus)
            .stderr(Stdio::piped())
            .spawn()
            .expect("the daemon starts"),
    );
    until("the daemon never stopped", || {
        daemon.borrow_mut().try_wait().ok().flatten().is_some()
    });
    let stopped = daemon
        .into_inner()
        .wait_with_output()
        .expect("the daemon is waited on");
    let said = String::from_utf8_lossy(&stopped.stderr);
    assert!(
        !stopped.status.success() && said.contains("is another's"),
        "it stops failing rather than serving: {} {said}",
        stopped.status
    );
    let owner = owner(&other);
    assert_eq!(
        owner.as_deref(),
        other.unique_name().map(|name| name.as_str())
    );
}

#[test]
fn the_history_and_its_ids_outlive_a_restart() {
    let folder = folder("restart");
    let bus = Bus::start(&folder);
    let connection = bus.connect();
    let socket = folder.join("notices.sock");
    let daemon = started(&folder, &bus, &connection);
    // One red pixel, sent as pixels rather than a file.
    let pixel = Variant::from((1i32, 1i32, 3i32, false, 8i32, 3i32, vec![255u8, 0, 0]));
    let first = notify(
        &connection,
        "First",
        &[],
        HashMap::from([("image-data", pixel)]),
    );
    let key = format!("notice:{first}");
    let mut client = Client::connect(&socket);
    let picture = held(&mut client, &key)["notice"]["picture"]
        .as_str()
        .unwrap_or("")
        .to_owned();
    let file = picture
        .strip_prefix("file://")
        .expect("the picture is a file");
    assert!(
        Path::new(file).is_file(),
        "the pixels are written: {picture}"
    );
    // Let go, it's told before it's kept (keeper.rs), so the stop waits
    // for the history on the disk to say so.
    let let_go = json!({"id": 2, "ask": "dismiss", "notices": [first]});
    assert_eq!(client.ask(&let_go)["done"], true);
    let history = folder.join("state").join("notices.json");
    until("the one let go was never kept so", || {
        let kept = std::fs::read_to_string(&history).unwrap_or_default();
        let kept: Value = serde_json::from_str(&kept).unwrap_or_default();
        kept["notices"][0]["live"] == false
    });
    stopped(daemon, &folder);

    let daemon = started(&folder, &bus, &connection);
    let mut client = Client::connect(&socket);
    let kept = held(&mut client, &key);
    assert_eq!(
        kept["notice"]["summary"], "First",
        "kept over the restart: {kept}"
    );
    assert_eq!(kept["notice"]["live"], false, "let go no longer: {kept}");
    assert_eq!(kept["notice"]["picture"], picture.as_str());
    let second = notify(&connection, "Second", &[], HashMap::new());
    assert!(
        second > first,
        "no id is given twice: {first} then {second}"
    );
    stopped(daemon, &folder);
}

#[test]
fn who_he_is_in_a_chat_program_is_asked_of_its_daemon_and_kept_through_a_restart() {
    let folder = folder("said");
    let bus = Bus::start(&folder);
    let connection = bus.connect();
    let socket = folder.join("notices.sock");
    let says = Arc::new(AtomicU8::new(KNOWS));
    chat_daemon(&folder.join("chat.sock"), Arc::clone(&says));
    let addressed = json!({"slack": {"posted": folder.join("chat.sock")}});
    std::fs::write(folder.join("addressed.json"), addressed.to_string())
        .expect("the chat programs are written");
    let daemon = started(&folder, &bus, &connection);
    // It asks on a thread of its own once it serves, and keeps what
    // it's told once its notices are judged by it.
    until("what the chat program's daemon said was never kept", || {
        folder.join("state").join("said.json").exists()
    });
    let mut client = Client::connect(&socket);
    let kind = kind_of_a_bots(&connection, &mut client);
    assert_eq!(kind, "interest", "a bot its daemon named knocks");
    stopped(daemon, &folder);

    // Signed out as the daemon starts again, the program's daemon can't
    // say, and what it last said stands from the first notice.
    says.store(SIGNED_OUT, Ordering::SeqCst);
    let daemon = started(&folder, &bus, &connection);
    let mut client = Client::connect(&socket);
    let kind = kind_of_a_bots(&connection, &mut client);
    assert_eq!(kind, "interest", "what it last said was lost to a restart");
    stopped(daemon, &folder);

    // After a boot the program's daemon knows no bot yet and says it's
    // still learning them, so the one kept from before stands beside
    // what it says: the reading taken is kept as one still learning.
    says.store(LEARNING, Ordering::SeqCst);
    let daemon = started(&folder, &bus, &connection);
    until("what a daemon still learning said was never kept", || {
        let kept = std::fs::read_to_string(folder.join("state").join("said.json"));
        kept.is_ok_and(|kept| kept.contains("\"learning\":true"))
    });
    let mut client = Client::connect(&socket);
    let kind = kind_of_a_bots(&connection, &mut client);
    assert_eq!(
        kind, "interest",
        "a bot known before a boot knocks after it"
    );
    stopped(daemon, &folder);
}

#[test]
fn a_history_that_doesnt_read_gives_none_of_its_ids_again() {
    let folder = folder("torn");
    let bus = Bus::start(&folder);
    let connection = bus.connect();
    let kept = folder.join("state/notices.json");
    let daemon = started(&folder, &bus, &connection);
    // What a shell that outlives the daemon may still hold open.
    let before = [
        notify(&connection, "First", &[], HashMap::new()),
        notify(&connection, "Second", &[], HashMap::new()),
    ];
    stopped(daemon, &folder);
    // Left empty, as a battery running out mid-write can.
    std::fs::write(&kept, "").expect("the history is torn");

    let daemon = started(&folder, &bus, &connection);
    let anew = notify(&connection, "Begun again", &[], HashMap::new());
    assert!(
        before.iter().all(|id| anew > *id),
        "after a history set aside the next id is {anew}, among {before:?} given before it"
    );
    until("the history begun again was never written", || {
        std::fs::read_to_string(&kept).is_ok_and(|written| written.contains("Begun again"))
    });
    stopped(daemon, &folder);

    // The history begun again reads, so its ids count on from there.
    let daemon = started(&folder, &bus, &connection);
    let next = notify(&connection, "And on", &[], HashMap::new());
    assert!(
        next > anew,
        "the id after a restart is {next}, no further than {anew} before it"
    );
    stopped(daemon, &folder);
}
