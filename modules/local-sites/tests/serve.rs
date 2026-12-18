//! The server as its unit runs it, on a port of its own, beside a
//! stand-in daemon speaking the daemon interface on a socket: files from
//! the documents and from a mount, a file the browser holds answered by
//! its tag alone and one written since sent again, the door shut to a
//! stranger's name and a stranger's page, and a feed whose pages share
//! one watch on the daemon, hear each change, can't act, and are told
//! when the daemon is gone, and why again when the reason changes, though
//! not each time a failing daemon's reason turns. The cases of a try kept
//! waiting, by a daemon that holds the connection in silence or a socket
//! that takes none, of a daemon that answers and fails again, of the
//! server's start, of a server short of threads, of the acting name, of
//! an act asked of a feed and of an act on the house are in serve/.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use tungstenite::client::IntoClientRequest;
use tungstenite::{Message, WebSocket};

// Beside this file rather than in tests/, where cargo would take it for a
// test binary of its own.
#[path = "serve/stand_in.rs"]
mod stand_in;
use stand_in::{Does, NOT_READY, StandIn};

// Beside this file for the same reason, each a file of the cases its
// name says.
#[path = "serve/acting.rs"]
mod acting;
#[path = "serve/acts.rs"]
mod acts;
#[path = "serve/house.rs"]
mod house;
#[path = "serve/proving.rs"]
mod proving;
#[path = "serve/relapses.rs"]
mod relapses;
#[path = "serve/rests.rs"]
mod rests;
#[path = "serve/starts.rs"]
mod starts;
#[path = "serve/threads.rs"]
mod threads;
#[path = "serve/waits.rs"]
mod waits;

/// How long a test waits for the server, or for a line it's owed.
const PATIENCE: Duration = Duration::from_secs(10);

/// How long, in milliseconds, the server is told a daemon may keep a try
/// waiting: `SOON`, under the two seconds between its tries and enough
/// for a busy machine's daemon to hang up in, where no case needs an
/// answer inside it; `LATER` where one does, or must outlast the other;
/// `LONG`, past the server's own five seconds, `OWN`, where a line told
/// sooner shows the feed's time unkept; `PAST`, past the ten seconds an
/// outage's rules count by; and `MOST`, the longest a feed may name,
/// which no case could outlast. No case sleeps one out: each
/// reads the line it is owed, and where the stand-in must be done with a
/// watch inside one, a case that fails says whether the stand-in was
/// (`StandIn::or_too_slow`).
const SOON: u64 = 1500;
const LATER: u64 = 2000;
const OWN: u64 = 5000;
const LONG: u64 = 6000;
const PAST: u64 = 11_000;
const MOST: u64 = 120_000;

/// The server, stopped and its folder taken away once it's dropped, and
/// a test failed whose server had already ended under it, since a server
/// that dies serves nothing and must not pass for one that refused.
struct Served {
    child: Child,
    port: u16,
    folder: PathBuf,
    stand_in: StandIn,
    /// The feed `mute`'s socket, where the kernel takes each connection and
    /// nothing is said on one, as on one systemd holds for a unit that fails.
    _mute: UnixListener,
}

impl Served {
    /// The lines the server has kept of the acts asked of it, in the
    /// order it kept them: each is written before its page is answered.
    fn kept(&self) -> Vec<String> {
        let said = std::fs::read_to_string(self.folder.join(SAID)).expect("what the server said");
        let acts = said.lines().filter(|line| line.starts_with("act: "));
        acts.map(str::to_owned).collect()
    }
}

impl Drop for Served {
    fn drop(&mut self) {
        let ended = self.child.try_wait().ok().flatten();
        let _ = self.child.kill();
        let _ = self.child.wait();
        if thread::panicking()
            && let Ok(said) = std::fs::read_to_string(self.folder.join(SAID))
        {
            // What the server said goes with the failure it may explain.
            let _ = write!(std::io::stderr(), "{said}");
        }
        let _ = std::fs::remove_dir_all(&self.folder);
        if let Some(status) = ended
            && !thread::panicking()
        {
            panic!("the server ended under the test: {status}");
        }
    }
}

fn served(name: &str) -> Served {
    serving(name, |_| {})
}

/// The server started on a folder of its own, which `laid` is given
/// first: what it lays at `proving::WORD` there is where the server is
/// told to keep its word, and nothing laid has it ask no proof.
fn serving(name: &str, laid: impl FnOnce(&Path)) -> Served {
    let folder = std::env::temp_dir().join(format!("local-sites-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("the server's folder");
    laid(&folder);
    let (documents, kit) = (folder.join("sites"), folder.join("kit"));
    std::fs::create_dir_all(documents.join("mycelium")).expect("the documents");
    std::fs::create_dir_all(&kit).expect("the kit");
    std::fs::write(documents.join("mycelium/index.html"), "<h1>map</h1>").expect("a page");
    std::fs::write(kit.join("theme.css"), ":root {}").expect("the kit's file");
    // A file no other server has, by which this one is known (`own`).
    let named = folder.file_name().expect("the folder's name");
    std::fs::write(kit.join(named), "").expect("the server's own file");
    let socket = folder.join("node.sock");
    let stand_in = StandIn::start(&socket, &[Does::Answers]);
    let mute = UnixListener::bind(folder.join("mute.sock")).expect("the mute socket");
    // A port given up is free for any test to be given next, so one server
    // starts at a time, from its port's choosing until it listens; and one
    // that can't listen anyway, its port taken by another's reader or by
    // another program's server, starts again on another.
    let _starting = STARTING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    for _ in 0..TRIES {
        let (child, port) = started(&folder, &socket);
        if let Some(child) = listening(child, port, &folder) {
            return Served {
                child,
                port,
                folder,
                stand_in,
                _mute: mute,
            };
        }
    }
    panic!("the server never listened, on {TRIES} ports");
}

/// The file in a server's folder that holds what it said on standard
/// error, which a case reads the lines it keeps from (`Served::kept`).
const SAID: &str = "said.txt";

/// One server starting at a time, so no two are given the same free port.
static STARTING: Mutex<()> = Mutex::new(());

/// How many ports a server is started on before the test gives up.
const TRIES: usize = 5;

/// A server started on a port nobody held, with the documents in `folder`.
fn started(folder: &Path, socket: &Path) -> (Child, u16) {
    let (documents, kit) = (folder.join("sites"), folder.join("kit"));
    let port = TcpListener::bind("127.0.0.1:0")
        .and_then(|free| free.local_addr())
        .expect("a free port")
        .port();
    // `prompt` is the node again, `held` the daemon that is away and
    // `patient`, `lasting` and `waiting` the mute one, each under another
    // time to answer in; `full` is a socket a case makes (serve/waits.rs),
    // and `brimming` the same one under a time past the server's own.
    // Four take every act (serve/acts.rs): `acts` is the node, `gone` the
    // daemon that is away, `deaf` the mute one and `shut` the full socket;
    // `house` takes only an act on the house, of the node standing in for
    // net (serve/house.rs).
    let [nobody, mute, full] =
        ["nobody.sock", "mute.sock", "full.sock"].map(|name| folder.join(name));
    let machine = json!({"machine": {}});
    let every = json!(acts::TAKEN);
    let word = Some(folder.join(proving::WORD)).filter(|word| word.symlink_metadata().is_ok());
    let opener = word.as_ref().map(|_| folder.join(proving::OPENER));
    let config = json!({
        "proof": word,
        "opener": opener,
        "listen": format!("127.0.0.1:{port}"),
        "names": ["localhost"],
        "acting": acting::LIVE,
        "documents": documents,
        "mounts": {"kit": kit},
        "feeds": {
            "agents": {"socket": folder.join(acts::AGENTS), "kinds": {"session": {"fields": ["title"]}}},
            "node": {"socket": socket, "kinds": {"session": {"fields": ["title"], "limit": 20}}},
            "prompt": {"socket": socket, "kinds": {"session": {}}, "silent": LATER},
            "away": {"socket": nobody, "kinds": machine},
            "held": {"socket": nobody, "kinds": machine, "silent": SOON},
            "mute": {"socket": mute, "kinds": machine, "silent": LATER},
            "patient": {"socket": mute, "kinds": machine, "silent": LONG},
            "lasting": {"socket": mute, "kinds": machine, "silent": PAST},
            "waiting": {"socket": mute, "kinds": machine, "silent": MOST},
            "full": {"socket": full, "kinds": machine, "silent": SOON},
            "brimming": {"socket": full, "kinds": machine, "silent": LONG},
            "acts": {"socket": socket, "kinds": {"session": {"fields": ["title"]}}, "acts": every},
            "gone": {"socket": nobody, "kinds": machine, "acts": every},
            "deaf": {"socket": mute, "kinds": machine, "acts": every},
            "shut": {"socket": full, "kinds": machine, "acts": every},
            "house": {"socket": socket, "kinds": machine, "acts": ["home"]}
        }
    });
    let file = folder.join("config.json");
    std::fs::write(&file, config.to_string()).expect("the config");
    let said = std::fs::File::create(folder.join(SAID)).expect("where the server says");
    let child = Command::new(env!("CARGO_BIN_EXE_local-sites"))
        .arg("--config")
        .arg(&file)
        .stderr(said)
        .spawn()
        .expect("the server starts");
    (child, port)
}

/// The server once it answers on `port` as the one serving `folder`, or
/// none when it ended first.
fn listening(mut child: Child, port: u16, folder: &Path) -> Option<Child> {
    let started = Instant::now();
    while !own(port, folder) {
        if child.try_wait().ok().flatten().is_some() {
            return None;
        }
        assert!(started.elapsed() < PATIENCE, "the server never listened");
        // Nothing to wait on but the port itself, so it's looked at again.
        thread::sleep(Duration::from_millis(20));
    }
    Some(child)
}

/// Whether a server answers on `port` with the file only `folder`'s has.
/// Another program's cases, run beside these, may have been given the
/// port between this server's being given it and its listening: theirs
/// then answers on it while this one ends, and is not to be taken for it.
fn own(port: u16, folder: &Path) -> bool {
    let Ok(mut stream) = TcpStream::connect(("127.0.0.1", port)) else {
        return false;
    };
    let named = folder.file_name().and_then(|named| named.to_str());
    let asked = write!(
        stream,
        "GET /kit/{} HTTP/1.1\r\nHost: localhost:{port}\r\n\r\n",
        named.unwrap_or_default()
    );
    let mut answer = String::new();
    asked.is_ok()
        && stream.set_read_timeout(Some(PATIENCE)).is_ok()
        && stream.read_to_string(&mut answer).is_ok()
        && answer.starts_with("HTTP/1.1 200 ")
}

/// What a GET of `path`, naming the server `host`, is answered: its status
/// line and its body.
fn get(port: u16, host: &str, path: &str) -> (String, String) {
    let (status, _, body) = asked(port, host, &format!("GET {path}"), "");
    (status, body)
}

/// What `ask`, a method and a path, with `extra` header lines is answered:
/// its status line, its header lines and its body. The request is written
/// whole in one write: a server with no thread reads a connection once
/// before it answers, and would read a request in pieces without its name.
fn asked(port: u16, host: &str, ask: &str, extra: &str) -> (String, String, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("it connects");
    let request = format!("{ask} HTTP/1.1\r\nHost: {host}\r\n{extra}\r\n");
    stream.write_all(request.as_bytes()).expect("it asks");
    let mut answer = String::new();
    stream.read_to_string(&mut answer).expect("it's answered");
    let (head, body) = answer.split_once("\r\n\r\n").unwrap_or((&answer, ""));
    let (status, headers) = head.split_once("\r\n").unwrap_or((head, ""));
    (status.to_owned(), headers.to_owned(), body.to_owned())
}

/// The value of the header `name` among `headers`, however its name is cased.
fn header<'a>(headers: &'a str, name: &str) -> Option<&'a str> {
    headers.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        key.eq_ignore_ascii_case(name).then(|| value.trim())
    })
}

fn page(port: u16, feed: &str, origin: &str) -> Result<WebSocket<TcpStream>, String> {
    opened(port, "localhost", feed, origin).map(|(socket, _)| socket)
}

/// A feed opened by a page at `origin` naming the server `host`, and the
/// header lines its handshake was answered with, or why it wasn't opened.
fn opened(
    port: u16,
    host: &str,
    feed: &str,
    origin: &str,
) -> Result<(WebSocket<TcpStream>, String), String> {
    sent(port, host, feed, &[("origin", origin)])
}

/// A feed opened by a handshake naming the server `host` and saying
/// `headers`, and the header lines it was answered with, or why not.
fn sent(
    port: u16,
    host: &str,
    feed: &str,
    headers: &[(&'static str, &str)],
) -> Result<(WebSocket<TcpStream>, String), String> {
    let mut request = format!("ws://{host}:{port}/feed/{feed}")
        .into_client_request()
        .expect("a request");
    for (name, value) in headers {
        let value = value.parse().expect("a header's value");
        request.headers_mut().insert(*name, value);
    }
    let stream = TcpStream::connect(("127.0.0.1", port)).expect("it connects");
    stream.set_read_timeout(Some(PATIENCE)).expect("a timeout");
    let (socket, answer) = tungstenite::client(request, stream).map_err(|why| why.to_string())?;
    let headers = answer
        .headers()
        .iter()
        .map(|(name, value)| format!("{name}: {}\r\n", value.to_str().unwrap_or_default()));
    Ok((socket, headers.collect()))
}

fn own_page(served: &Served, feed: &str) -> WebSocket<TcpStream> {
    let origin = format!("http://localhost:{}", served.port);
    page(served.port, feed, &origin).expect("its own page is admitted")
}

fn ask(page: &mut WebSocket<TcpStream>, asked: &Value) {
    page.send(Message::text(asked.to_string()))
        .expect("the page asks");
}

fn told(page: &mut WebSocket<TcpStream>) -> Value {
    // A ping or a pong carries no line; the next message is read instead.
    loop {
        if let Message::Text(line) = page.read().expect("the page is told something") {
            return serde_json::from_str(line.as_str()).expect("a JSON line");
        }
    }
}

/// The next line saying how a page's watch stands past `connecting`, or
/// null where `PATIENCE` brings none. The server tells a page joining a
/// watch how it then stands, under the watch's own lock, and its first
/// try may have ended before the page that opened it is added: so
/// `connecting` comes first only where no try has ended yet, and what the
/// watch holds, which is told first where its daemon has answered, is
/// passed over with it.
fn stands(page: &mut WebSocket<TcpStream>) -> Value {
    loop {
        let line: Value = match page.read() {
            Ok(Message::Text(line)) => serde_json::from_str(line.as_str()).expect("a JSON line"),
            Ok(_) => continue,
            Err(_) => return Value::Null,
        };
        if line["state"] != "connecting" && line.get("records").is_none() {
            return line;
        }
    }
}

/// Opens the watch of `kind` on a page's feed, under the id 1.
fn watch(page: &mut WebSocket<TcpStream>, kind: &str) {
    ask(page, &json!({"id": 1, "ask": "watch", "kind": kind}));
}

/// Now, in milliseconds since the epoch, as the server says a `since`.
fn now() -> u128 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    now.map_or(0, |now| now.as_millis())
}

#[test]
fn it_serves_the_documents_and_a_mount_at_its_own_path() {
    let served = served("files");
    let host = format!("localhost:{}", served.port);
    assert_eq!(
        get(served.port, &host, "/mycelium/"),
        ("HTTP/1.1 200 OK".to_owned(), "<h1>map</h1>".to_owned())
    );
    assert_eq!(get(served.port, &host, "/kit/theme.css").1, ":root {}");
    assert_eq!(
        get(served.port, &host, "/mycelium").0,
        "HTTP/1.1 301 Moved Permanently"
    );
    assert_eq!(
        get(served.port, &host, "/nothing").0,
        "HTTP/1.1 404 Not Found"
    );
}

#[test]
fn a_file_unchanged_since_its_last_visit_is_not_sent_again() {
    let served = served("unchanged");
    let host = format!("localhost:{}", served.port);
    for (path, kind) in [
        ("/mycelium/", "text/html; charset=utf-8"),
        ("/kit/theme.css", "text/css; charset=utf-8"),
    ] {
        let (_, headers, sent) = asked(served.port, &host, &format!("GET {path}"), "");
        let tag = header(&headers, "etag").expect("a file is sent with its tag");
        let (status, asked_head, body) = asked(served.port, &host, &format!("HEAD {path}"), "");
        assert_eq!(
            (status.as_str(), body.as_str()),
            ("HTTP/1.1 200 OK", ""),
            "HEAD {path}"
        );
        for said in [&headers, &asked_head] {
            let length = sent.len().to_string();
            let told = ["content-type", "content-length", "cache-control", "etag"]
                .map(|name| header(said, name));
            let owed = [
                Some(kind),
                Some(length.as_str()),
                Some("no-cache"),
                Some(tag),
            ];
            assert_eq!(told, owed, "{path} was sent without what it's owed");
        }
        for ask in [format!("GET {path}"), format!("HEAD {path}")] {
            let held = format!("If-None-Match: {tag}\r\n");
            let (status, headers, body) = asked(served.port, &host, &ask, &held);
            assert_eq!(status, "HTTP/1.1 304 Not Modified", "{ask} was sent again");
            assert_eq!(body, "", "{ask} was answered unchanged with a body");
            assert_eq!(header(&headers, "etag"), Some(tag), "{ask} lost its tag");
            for unsaid in ["content-length", "content-type"] {
                let said = header(&headers, unsaid);
                assert_eq!(said, None, "{ask} was answered unchanged with a {unsaid}");
            }
        }
        let listed = format!("If-None-Match: \"other\", W/{tag}\r\n");
        let (status, _, _) = asked(served.port, &host, &format!("GET {path}"), &listed);
        let unchanged = "HTTP/1.1 304 Not Modified";
        assert_eq!(status, unchanged, "{path} missed its weak tag in a list");
    }
}

#[test]
fn a_file_written_since_its_last_visit_is_sent_again() {
    let served = served("written");
    let host = format!("localhost:{}", served.port);
    let page = served.folder.join("sites/mycelium/index.html");
    // Each rewrite keeps the page's size and puts its write time back, so a
    // tag of the size and that time alone can't see it. What the tag sees
    // instead here is the change time; within one tick of the clock, its
    // inode would see a rename too, which no test can make the clock do.
    for (how, page_now) in [("in place", "<h1>pam</h1>"), ("by rename", "<h1>amp</h1>")] {
        let (_, headers, _) = asked(served.port, &host, "GET /mycelium/", "");
        let tag = header(&headers, "etag").expect("the page's tag").to_owned();
        let written = std::fs::metadata(&page).and_then(|about| about.modified());
        let written = written.expect("the page's time");
        if how == "by rename" {
            let beside = page.with_extension("new");
            std::fs::write(&beside, page_now).expect("the new page is written");
            std::fs::rename(&beside, &page).expect("it takes the page's place");
        } else {
            std::fs::write(&page, page_now).expect("the page is rewritten");
        }
        let file = std::fs::File::options().write(true).open(&page);
        let set = file.and_then(|file| file.set_modified(written));
        set.expect("the page's time is put back");
        let held = format!("If-None-Match: {tag}\r\n");
        let (status, headers, body) = asked(served.port, &host, "GET /mycelium/", &held);
        assert_eq!(
            (status.as_str(), body.as_str()),
            ("HTTP/1.1 200 OK", page_now),
            "a page rewritten {how} was answered as unchanged"
        );
        let moved = header(&headers, "etag") != Some(tag.as_str());
        assert!(moved, "a page rewritten {how} kept its tag");
    }
}

#[test]
fn a_file_that_cant_be_read_is_said_so() {
    use std::os::unix::fs::PermissionsExt;
    let served = served("unreadable");
    let host = format!("localhost:{}", served.port);
    let page = served.folder.join("sites/mycelium/index.html");
    let shut = std::fs::Permissions::from_mode(0o000);
    std::fs::set_permissions(&page, shut).expect("the page is shut");
    let (status, body) = get(served.port, &host, "/mycelium/");
    assert_eq!(
        (status.as_str(), body.as_str()),
        (
            "HTTP/1.1 500 Internal Server Error",
            "the file couldn't be read\n"
        ),
        "a page that can't be read was answered otherwise"
    );
}

#[test]
fn a_request_naming_another_host_is_refused() {
    let served = served("host");
    let rebound = format!("evil.example:{}", served.port);
    assert_eq!(
        get(served.port, &rebound, "/mycelium/").0,
        "HTTP/1.1 403 Forbidden"
    );
}

#[test]
fn a_strangers_page_cant_open_a_feed() {
    let served = served("origin");
    let why = page(served.port, "node", "http://evil.example").expect_err("refused");
    assert!(why.contains("403"), "{why}");
}

#[test]
fn pages_share_one_watch_and_each_hears_every_change_trimmed() {
    let served = served("watch");
    let mut first = own_page(&served, "node");
    ask(
        &mut first,
        &json!({"id": "map", "ask": "watch", "kind": "session"}),
    );
    // It is told the watch is live and what it holds, in the order the
    // daemon's first answer and its own joining fell, and `connecting`
    // before both only where it joined first (`stands` says why).
    let mut opened = Vec::new();
    while opened.len() < 2 {
        let line = told(&mut first);
        if line["state"] != "connecting" {
            opened.push(line);
        }
    }
    opened.sort_by_key(|line| line.get("records").is_some());
    let held = json!({"id": "map", "records": [
        {"key": "session:a", "title": "A"},
        {"key": "session:b", "title": "B"}
    ]});
    assert_eq!(
        opened,
        [json!({"id": "map", "state": "live"}), held],
        "a field the feed doesn't show never reaches the page"
    );
    let mut second = own_page(&served, "node");
    ask(
        &mut second,
        &json!({"id": 1, "ask": "watch", "kind": "session", "keys": ["session:b"]}),
    );
    assert_eq!(
        told(&mut second),
        json!({"id": 1, "records": [{"key": "session:b", "title": "B"}]}),
        "a later page is told what the watch holds, narrowed to its keys"
    );
    assert_eq!(told(&mut second), json!({"id": 1, "state": "live"}));
    served.stand_in.say(json!({"changed": [
        {"key": "session:a", "title": "A again"},
        {"key": "session:b", "title": "B again"}
    ]}));
    assert_eq!(
        told(&mut first),
        json!({"id": "map", "changed": [
            {"key": "session:a", "title": "A again"},
            {"key": "session:b", "title": "B again"}
        ]})
    );
    assert_eq!(
        told(&mut second),
        json!({"id": 1, "changed": [{"key": "session:b", "title": "B again"}]})
    );
    assert_eq!(
        served.stand_in.met(),
        1,
        "two pages, one watch on the daemon"
    );
    let asked = served.stand_in.heard.lock().expect("what it heard").clone();
    let watch = asked
        .iter()
        .find(|asked| asked["ask"] == "watch")
        .expect("a watch");
    assert_eq!(
        watch["fields"],
        json!(["title"]),
        "the daemon is asked only what's shown"
    );
    assert_eq!(
        watch["limit"],
        json!(20),
        "the daemon is asked for only as many records as the feed names"
    );
}

#[test]
fn a_page_can_get_but_never_act() {
    let served = served("act");
    let mut page = own_page(&served, "node");
    ask(
        &mut page,
        &json!({"id": 1, "ask": "steer", "address": "ABC123", "steer": "stop"}),
    );
    assert_eq!(told(&mut page)["error"]["code"], "refused");
    ask(
        &mut page,
        &json!({"id": 2, "ask": "get", "keys": ["session:a"]}),
    );
    assert_eq!(
        told(&mut page),
        json!({"id": 2, "records": [{"key": "session:a", "title": "A"}]})
    );
    let asked = served.stand_in.heard.lock().expect("what it heard").clone();
    assert!(
        asked.iter().all(|asked| asked["ask"] != "steer"),
        "the steer reached the daemon: {asked:?}"
    );
}

/// A page watching `feed`, which is `away` or `held`, the one daemon whose
/// socket isn't there, on a server of its own, with the line that told it
/// the watch is broken.
fn away(name: &str, feed: &str) -> (Served, WebSocket<TcpStream>, Value) {
    let served = served(name);
    let mut page = own_page(&served, feed);
    watch(&mut page, "machine");
    let broken = stands(&mut page);
    (served, page, broken)
}

/// The daemon `away` watches, back on its socket to do `does` with the
/// watches asked of it. It starts beside the socket and is moved onto it
/// listening, so no try of the server's finds a socket nobody listens on
/// yet, which it would say refused.
fn back(served: &Served, does: &[Does]) -> StandIn {
    let [beside, socket] = ["back.sock", "nobody.sock"].map(|name| served.folder.join(name));
    let stand_in = StandIn::start(&beside, does);
    std::fs::rename(&beside, &socket).expect("the daemon's socket is back");
    stand_in
}

/// Each reason `page` is told its watch is broken for after `first`, the
/// one it broke for, until it is told anything else.
fn reasons(page: &mut WebSocket<TcpStream>, first: &Value) -> Vec<Value> {
    let mut reasons = vec![first["reason"].clone()];
    loop {
        let line = told(page);
        if line["state"] != "broken" {
            return reasons;
        }
        reasons.push(line["reason"].clone());
    }
}

/// What the server says of a watch its daemon hung up on unanswered.
const HUNG_UP: &str = "the daemon hung up";

#[test]
fn a_daemon_that_isnt_there_is_said_broken_with_why() {
    let (_served, _page, broken) = away("away", "away");
    assert_eq!(broken["state"], "broken");
    assert!(
        broken["reason"]
            .as_str()
            .is_some_and(|why| why.contains("nobody.sock")),
        "{broken}"
    );
}

#[test]
fn an_outage_whose_reason_changes_tells_its_readers_the_new_reason() {
    let (served, mut page, first) = away("restated", "away");
    let daemon = back(&served, &[Does::HangsUp, Does::Answers]);
    let again = told(&mut page);
    let still = format!("the daemon's hang-up left it reading {}", first["reason"]);
    assert_eq!(
        (&again["state"], &again["reason"]),
        (&json!("broken"), &json!(HUNG_UP)),
        "{}",
        daemon.or_too_slow(OWN, &still)
    );
}

#[test]
fn an_outage_said_again_is_since_its_first_break() {
    let (served, mut page, first) = away("since", "away");
    let _back = back(&served, &[Does::HangsUp, Does::Answers]);
    let again = told(&mut page);
    assert!(
        first["since"].is_u64() && again["since"].is_u64(),
        "an outage was said with no time: {first}, then {again}"
    );
    assert_eq!(
        again["since"], first["since"],
        "the outage was said again as {again}, not since it first broke"
    );
}

#[test]
fn a_try_that_fails_for_the_reason_told_tells_nobody() {
    let served = served("same");
    // Back before any page asks, so the hang-up is the reason the watch
    // first breaks for, which no hold-back keeps a page from being told
    // again: only its being the reason told does. The daemon answers its
    // third watch, so the page is told it is live only after two tries
    // have ended in the one reason.
    let daemon = back(&served, &[Does::HangsUp, Does::HangsUp, Does::Answers]);
    let mut page = own_page(&served, "away");
    watch(&mut page, "machine");
    let first = stands(&mut page);
    assert_eq!(
        reasons(&mut page, &first),
        [json!(HUNG_UP)],
        "{}",
        daemon.or_too_slow(OWN, "a watch that broke twice for one reason said it twice")
    );
}

#[test]
fn a_daemon_failing_two_ways_in_turn_moves_no_line_each_try() {
    let (served, mut page, first) = away("turns", "away");
    // A daemon that isn't ready, then dies as it is asked, then answers: the
    // second way comes two seconds after the first was told, too soon to move
    // the line again, and the answer comes before it could be told at last.
    let daemon = back(&served, &[Does::Refuses, Does::HangsUp, Does::Answers]);
    let refused = format!("the watch was refused: {NOT_READY}");
    let each = "a daemon failing two ways in turn told its page each way as it came";
    assert_eq!(
        reasons(&mut page, &first),
        [first["reason"].clone(), json!(refused)],
        "{}",
        daemon.or_too_slow(OWN, each)
    );
}

#[test]
fn a_page_joining_an_outage_is_told_why_as_it_stands_now() {
    let (served, _page, first) = away("joined", "away");
    back(&served, &[Does::HangsUp]).has_met(2);
    let mut later = own_page(&served, "away");
    ask(
        &mut later,
        &json!({"id": 2, "ask": "watch", "kind": "machine"}),
    );
    // The daemon never answered, so the watch holds nothing of its: no
    // records are told, which whole, and none, would say it has none.
    assert_eq!(
        told(&mut later),
        json!({"id": 2, "state": "broken", "reason": HUNG_UP, "since": first["since"]}),
        "a page joining the outage was told why it first broke, or since another time, or \
         first of records a daemon that never answered never sent"
    );
}
