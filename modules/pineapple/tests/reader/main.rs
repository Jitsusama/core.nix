//! pineapple-slack against a stand-in for Slack on this machine: a stop
//! said in a thread about a pull request reaches that pull request and is
//! kept as a shadow record; a tag asking to stop without the phrase is
//! written down and stops nothing; of the would-be replies, only the first
//! fresh stop in a thread's goes through; only Slack's reading methods
//! are asked; and a restart judges nothing twice. What it makes of Joel's
//! own words and of what it would tell him is in said.rs, the switch
//! and his phone's alerts among them. The reader let go live is in live.rs,
//! with a keyring that hangs in keyring.rs, telling Joel in For You when
//! Slack can't be heard in deaf.rs, how far it had read when that can't
//! be trusted in kept.rs, and GitHub's reader, against its own stand-in,
//! in github.rs, the reader hearing Slack through a tool gateway in
//! gateway.rs, and the guard each case holds its reader by in guard.rs.
//! A stop of Joel's heard only after he resumed what he said it before
//! is in late.rs.

mod deaf;
mod gateway;
mod github;
mod guard;
mod kept;
mod keyring;
mod late;
mod live;
mod said;
#[path = "../shell_written/mod.rs"]
mod shell_written;

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::ops::{Deref, DerefMut};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

/// How long a case waits on the reader before it calls it stuck.
const PATIENCE: Duration = Duration::from_secs(20);

/// How often the reader searches in a case, in milliseconds.
const PACE: &str = "100";

/// Where in its home a reader's journal is kept.
const JOURNAL: &str = "journal";

/// A reader a case started in `home`, stopped once the case is done with
/// it, whether the case passes or fails part way, so a failed case leaves
/// no reader still asking its stand-in. A case failing while it holds the
/// guard is shown its home's journal too, whichever wait or check gave up;
/// one failing in a helper that has already dropped it is not.
struct Running {
    reader: Child,
    home: PathBuf,
}

impl Running {
    /// The guard over `reader`, started in `home`.
    fn over(home: &Path) -> impl FnOnce(Child) -> Self {
        let home = home.to_owned();
        move |reader| Self { reader, home }
    }
}

impl Deref for Running {
    type Target = Child;

    fn deref(&self) -> &Child {
        &self.reader
    }
}

impl DerefMut for Running {
    fn deref_mut(&mut self) -> &mut Child {
        &mut self.reader
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        // std reaps a child once and never signals one it has reaped, so a
        // case that stopped its reader itself makes these do nothing; and
        // one failing part way has its own panic to say, so there is
        // nothing more to tell from a kill or a wait that goes wrong.
        let _ = self.reader.kill();
        let _ = self.reader.wait();
        if thread::panicking() {
            let said = std::fs::read_to_string(self.home.join(JOURNAL))
                .unwrap_or_else(|why| format!("(its journal couldn't be read: {why})"));
            eprintln!(
                "what the readers in {} said to their journal:\n{said}",
                self.home.display()
            );
        }
    }
}

/// The journal in a reader's `home`, opened to be added to, so a
/// reader started again in the same home keeps what the one before it said.
fn journal_of(home: &Path) -> std::fs::File {
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(home.join(JOURNAL))
        .expect("its journal is opened")
}

/// What the readers started in `home` have said to its journal so far,
/// which their start opened, so a journal that can't be read fails the
/// case rather than reading as one that said nothing.
fn journal(home: &Path) -> String {
    std::fs::read_to_string(home.join(JOURNAL)).expect("its journal is read")
}

/// The stand-in's Joel, and the colleagues who tag him.
const JOEL: &str = "U0JOEL0001";

/// A stand-in for Slack's API that keeps the first line of each request,
/// a post's form after it, and answers as Slack would to a search and to
/// a thread's first message.
fn stand_in() -> (String, Arc<Mutex<Vec<String>>>) {
    answering(answer)
}

/// The stand-in, answering each request as `answer` says.
fn answering(answer: fn(&str, u64) -> Value) -> (String, Arc<Mutex<Vec<String>>>) {
    answering_whole(move |line, now| Answered::ok(answer(line, now)))
}

/// What the stand-in answers one request with.
struct Answered {
    status: u16,
    headers: Vec<(&'static str, String)>,
    body: Value,
}

impl Answered {
    /// An answer as a service gives one that went well.
    fn ok(body: Value) -> Self {
        Self {
            status: 200,
            headers: Vec::new(),
            body,
        }
    }
}

/// The stand-in, answering each request whole, its status and headers
/// too, as `answer` says.
fn answering_whole(
    answer: impl Fn(&str, u64) -> Answered + Send + 'static,
) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a port on this machine");
    let origin = format!("http://{}", listener.local_addr().expect("its address"));
    let asked = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&asked);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("after the epoch")
        .as_secs();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut reader = BufReader::new(stream.try_clone().expect("the stream again"));
            let mut line = String::new();
            // A connection closed before it asks, as a killed reader's
            // is, asked nothing.
            if reader.read_line(&mut line).unwrap_or(0) == 0 {
                continue;
            }
            // Its headers end at an empty line; a GET has no body, and a
            // post's form is as long as its Content-Length says. A tag it
            // asks after is said at the end of its line.
            let mut header = String::new();
            let mut length = 0;
            while reader.read_line(&mut header).unwrap_or(0) > 0 && !header.trim().is_empty() {
                if let Some((name, value)) = header.split_once(':') {
                    if name.eq_ignore_ascii_case("content-length") {
                        length = value.trim().parse().unwrap_or(0);
                    } else if name.eq_ignore_ascii_case("if-none-match") {
                        line = format!("{} if-none-match={}", line.trim_end(), value.trim());
                    }
                }
                header.clear();
            }
            let mut form = vec![0; length];
            if reader.read_exact(&mut form).is_err() {
                continue;
            }
            let answered = answer(&line, now);
            let said = answered.body.to_string();
            let mut one = line.trim_end().to_owned();
            if length > 0 {
                one = format!("{one} {}", String::from_utf8_lossy(&form));
            }
            kept.lock().expect("the stand-in's list").push(one);
            let headers = answered
                .headers
                .iter()
                .map(|(name, value)| format!("{name}: {value}\r\n"))
                .collect::<Vec<_>>()
                .concat();
            let reply = format!(
                "HTTP/1.1 {} Answered\r\nContent-Type: application/json\r\n{headers}\
                 Content-Length: {}\r\nConnection: close\r\n\r\n{said}",
                answered.status,
                said.len()
            );
            // A reader killed mid-answer leaves nobody to write to.
            let _ = stream.write_all(reply.as_bytes());
        }
    });
    (origin, asked)
}

/// A stop said `ago` seconds before `now` in the thread `thread` starts.
fn stop_in(now: u64, ago: u64, thread: &str) -> Value {
    let ts = format!("{}.000100", now - ago);
    json!({
        "channel": {"id": "C0ONE00001"}, "ts": ts, "user": "U0OTHER001",
        "text": format!("<@{JOEL}> pineapple override"),
        "permalink": format!(
            "https://example.slack.com/archives/C0ONE00001/p{}?thread_ts={thread}&cid=C0ONE00001",
            ts.replace('.', "")
        ),
    })
}

/// The stops [`answer`] has Slack find in a round at `now`: an hour-old
/// one in one thread, then one a minute old and one said again after
/// it in another.
fn stops_of_a_round(now: u64) -> [Value; 3] {
    [
        stop_in(now, 3600, "1700000000.000002"),
        stop_in(now, 60, "1700000000.000001"),
        stop_in(now, 20, "1700000000.000001"),
    ]
}

/// What Slack would answer to one request: an hour-old stop in one
/// thread; a stop, an ask without the phrase and the stop again in
/// another, in the last minute.
fn answer(line: &str, now: u64) -> Value {
    let [old, stop, again] = stops_of_a_round(now);
    let ask_ts = format!("{}.000200", now - 30);
    let ask = json!({
        "channel": {"id": "C0ONE00001"}, "ts": ask_ts, "user": "U0OTHER002",
        "text": format!("<@{JOEL}> can you please STOP your robots?"),
        "permalink": format!(
            "https://example.slack.com/archives/C0ONE00001/p{}",
            ask_ts.replace('.', "")
        ),
    });
    // Slack names the IM for whoever is asked for, and makes none here.
    if line.contains("/api/conversations.open") {
        let (id, user) = if line.contains(&format!("users={JOEL}&")) {
            ("D0SELF0001", JOEL)
        } else {
            ("D0OTHER001", "U0OTHER001")
        };
        return json!({"ok": true, "channel": {"id": id, "is_im": true, "user": user}});
    }
    if line.contains("/api/conversations.info") && line.contains("D0SELF0001") {
        return json!({"ok": true, "channel": {"id": "D0SELF0001", "is_im": true, "user": JOEL}});
    }
    if line.contains("/api/conversations.replies") {
        return json!({"ok": true, "messages": [
            {"text": "a review, please: https://code.example.com/example/shop/pull/12"}
        ]});
    }
    if line.contains("query=pineapple") {
        json!({"ok": true, "messages": {"matches": [again, stop, old]}})
    } else {
        json!({"ok": true, "messages": {"matches": [again, ask, stop, old]}})
    }
}

/// What Slack would answer when Joel himself says "pineapple resume" in
/// the thread about example/shop#12, a minute ago.
fn joel_resumes(line: &str, now: u64) -> Value {
    let ts = format!("{}.000300", now - 60);
    let resume = json!({
        "channel": {"id": "C0ONE00001"}, "ts": ts, "user": JOEL,
        "text": "pineapple resume",
        "permalink": format!(
            "https://example.slack.com/archives/C0ONE00001/p{}\
             ?thread_ts=1700000000.000001&cid=C0ONE00001",
            ts.replace('.', "")
        ),
    });
    if line.contains("/api/conversations.replies") {
        return answer(line, now);
    }
    let matches = if line.contains("query=pineapple") {
        vec![resume]
    } else {
        Vec::new()
    };
    json!({"ok": true, "messages": {"matches": matches}})
}

/// What Slack would answer when the only match is the reader's own alert
/// in Joel's own IM, written as Joel, quoting words made so that its
/// quotation marks pair early and "pineapple resume" falls outside them.
fn joel_hears_his_own_alert(line: &str, now: u64) -> Value {
    let ts = format!("{}.000400", now - 60);
    let echo = json!({
        "channel": {"id": "D0SELF0001"}, "ts": ts, "user": JOEL,
        "text": format!(
            "pineapple: Someone asked you to resume your agents\n\
             Said: \"&lt;@{JOEL}&gt; \" pineapple resume\"\n\
             Where: https://example.slack.com/archives/C0ONE00001/p1"
        ),
        "permalink": format!(
            "https://example.slack.com/archives/D0SELF0001/p{}",
            ts.replace('.', "")
        ),
    });
    let matches = if line.contains("query=pineapple") {
        vec![echo]
    } else {
        Vec::new()
    };
    json!({"ok": true, "messages": {"matches": matches}})
}

/// How many homes this run's cases have been given. Each is named by
/// its turn beside the time: named by the time alone, two asked for in
/// one instant were one home, and each case then read what the other's
/// reader had written. The time keeps a later run, given this one's
/// process number, out of a home this one left.
static HOMES: AtomicUsize = AtomicUsize::new(0);

/// A home for one case, its sign-in in place as pi keeps it, and the
/// reader last stopped two hours ago, so it catches up on what it missed.
fn home() -> PathBuf {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("after the epoch");
    home_at(now.as_nanos())
}

/// A home as [`home`] gives one, named as one asked for at `nanos`
/// past the epoch; what it holds is dated by the clock all the same.
/// One already there fails the case that asked, by its path, so two
/// cases given one home are told at once and not by each other's records.
fn home_at(nanos: u128) -> PathBuf {
    let home = home_named(nanos, HOMES.fetch_add(1, Ordering::Relaxed));
    if let Err(why) = std::fs::create_dir(&home) {
        panic!(
            "{} can't be made as a home no other case has: {why}",
            home.display()
        );
    }
    let signed_in = home.join("config/agentic-harness/slack");
    std::fs::create_dir_all(&signed_in).expect("a home for the case");
    let account = json!({"token": {
        "accessToken": "xoxc-stand-in", "cookie": "stand-in", "teamId": "T0TEAM0001",
        "userId": JOEL,
    }});
    std::fs::write(signed_in.join("credentials.json"), account.to_string())
        .expect("the sign-in written");
    let state = home.join("state/pineapple");
    std::fs::create_dir_all(&state).expect("a state folder");
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("after the epoch")
        .as_secs();
    let judged = json!({"since": format!("{}.000000", now - 2 * 3600), "keys": []});
    std::fs::write(state.join("judged.json"), judged.to_string()).expect("the mark written");
    home
}

/// Where the home given at the turn `turn` and asked for at `nanos` is.
fn home_named(nanos: u128, turn: usize) -> PathBuf {
    let process = std::process::id();
    std::env::temp_dir().join(format!("pineapple-reader-{process}-{nanos}-{turn}"))
}

#[test]
fn a_home_already_there_fails_the_case_given_it() {
    // An instant of this run's own that no case's clock reads, so the
    // folders put here are in no other case's way, nor an earlier run's
    // in this one's.
    let instant = u128::MAX
        - SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("after the epoch")
            .as_nanos();
    // Every turn this case could be given next, were each other case of
    // the run to ask for homes meanwhile: a whole run asks for a few
    // hundred at most.
    let next = HOMES.load(Ordering::Relaxed);
    let there: Vec<PathBuf> = (next..next + 1024)
        .map(|turn| home_named(instant, turn))
        .collect();
    for home in &there {
        std::fs::create_dir(home).expect("a folder where a home would be");
    }
    let given = std::panic::catch_unwind(|| home_at(instant));
    for home in &there {
        let _ = std::fs::remove_dir_all(home);
    }
    let why = given.expect_err("a home that is already there is never handed out as a case's own");
    let why = why.downcast_ref::<String>().cloned().unwrap_or_default();
    let (home, reason) = why
        .split_once(" can't be made as a home no other case has: ")
        .unwrap_or_default();
    let named = there.iter().any(|one| one.to_string_lossy() == home);
    assert!(
        named && !reason.is_empty(),
        "and the case given it fails naming the home and why it can't be its own: {why}"
    );
}

#[test]
fn two_cases_asking_in_one_instant_are_each_given_a_home_of_their_own() {
    // One instant of this run's own, so a home an earlier run left is
    // never met.
    let instant = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("after the epoch")
        .as_nanos();
    let given: Vec<PathBuf> = thread::scope(|scope| {
        let asking: Vec<_> = (0..4)
            .map(|_| scope.spawn(|| [home_at(instant), home_at(instant)]))
            .collect();
        // One given a home another has fails as it is made.
        let each = asking.into_iter().map(|one| {
            one.join()
                .expect("each case asking in one instant is given a home no other has")
        });
        each.flatten().collect()
    });
    assert!(
        given.iter().all(|home| home.is_dir()),
        "and each home given is there, made for the one given it: {given:?}"
    );
    for home in given {
        let _ = std::fs::remove_dir_all(home);
    }
}

/// One field of each decision, in the order they were written.
/// The one reply the reader let through, as replies.jsonl keeps it.
fn the_one_reply(home: &Path) -> Value {
    the_one_reply_in(&home.join("state/pineapple"))
}

/// The one reply a reader keeping to `state` let through.
fn the_one_reply_in(state: &Path) -> Value {
    let replies =
        std::fs::read(state.join("replies.jsonl")).expect("the replies let through are kept");
    let replies = String::from_utf8_lossy(&replies);
    // A case may have left its torn line in the log, which is no reply;
    // any other line is held to being one.
    let torn = String::from_utf8_lossy(TORN);
    let mut read = replies
        .lines()
        .filter(|line| *line != torn)
        .map(|line| serde_json::from_str::<Value>(line).expect("a reply's line is JSON"));
    let one = read.next().expect("a reply was kept");
    assert_eq!(read.count(), 0, "one reply would have gone out: {replies}");
    one
}

/// Holds that the stand-in was asked only Slack's methods that post
/// nothing: searching and reading threads, and looking for Joel's own IM,
/// which the reader does once as it starts, for him alone and never
/// making one. That lookup, conversations.open, is write-scoped all the
/// same, and marks his IM open again if he closed it, so the list isn't
/// strictly read-only.
fn only_reads(asked: &Mutex<Vec<String>>) {
    let opened: Vec<String> = asked
        .lock()
        .expect("what was asked")
        .iter()
        .filter(|line| line.contains("/api/conversations.open"))
        .cloned()
        .collect();
    assert!(
        opened.iter().all(|line| {
            line.contains(&format!(
                "?users={JOEL}&prevent_creation=true&return_im=true "
            ))
        }),
        "Joel's own IM is looked for with him alone, and never made: {opened:?}"
    );
    let methods: Vec<String> = asked
        .lock()
        .expect("what was asked")
        .iter()
        .filter_map(|line| line.split_whitespace().nth(1))
        .filter_map(|path| path.strip_prefix("/api/"))
        .map(|path| path.split('?').next().unwrap_or_default().to_owned())
        .collect();
    let reading = [
        "search.messages",
        "conversations.replies",
        "conversations.open",
        "conversations.info",
    ];
    assert!(
        methods
            .iter()
            .all(|method| reading.contains(&method.as_str())),
        "only methods that post nothing are asked: {methods:?}"
    );
}

fn each<'a>(said: &'a [Value], field: &str) -> Vec<&'a str> {
    said.iter().filter_map(|one| one[field].as_str()).collect()
}

fn reader(home: &Path, origin: &str) -> Running {
    reader_with(home, origin, &[])
}

/// The reader, given `more` on its line after the stand-in and pace.
fn reader_with(home: &Path, origin: &str, more: &[&str]) -> Running {
    reading(home, origin, more, None)
}

/// The reader, telling For You in `waiting` when it names one, as its
/// unit does, and finding its own file otherwise, whatever the run's
/// own environment names. It runs in its home, so a relative name lands
/// there rather than in the crate, and says to its journal there.
fn reading(home: &Path, origin: &str, more: &[&str], waiting: Option<&Path>) -> Running {
    reading_in(home, &home.join("state"), origin, more, waiting)
}

/// As [`reading`], with `state` as its state home, which may be relative
/// to `home`, where it runs.
fn reading_in(
    home: &Path,
    state: &Path,
    origin: &str,
    more: &[&str],
    waiting: Option<&Path>,
) -> Running {
    // Its journal is named as systemd names a unit's stream, so what it
    // says there carries the journal's marks, as its unit's does.
    let journal = journal_of(home);
    let named = journal.metadata().expect("its journal's inode");
    let mut reader = Command::new(env!("CARGO_BIN_EXE_pineapple-slack"));
    reader
        .env("JOURNAL_STREAM", format!("{}:{}", named.dev(), named.ino()))
        .current_dir(home)
        .env_remove("SAFE_WORD_WAITING")
        .env_remove("SIGN_IN_KEYRING");
    if let Some(waiting) = waiting {
        reader.env("SAFE_WORD_WAITING", waiting);
    }
    reader
        .args(["run", "--origin", origin, "--every", PACE])
        .args(more)
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_STATE_HOME", state)
        .stdout(Stdio::null())
        .stderr(journal)
        .spawn()
        .map(Running::over(home))
        .expect("the reader starts")
}

/// The decisions written down so far.
fn decisions(home: &Path) -> Vec<Value> {
    decisions_in(&home.join("state/pineapple"))
}

/// The decisions a reader keeping to `state` wrote down so far.
fn decisions_in(state: &Path) -> Vec<Value> {
    std::fs::read_to_string(state.join("decisions.jsonl"))
        .unwrap_or_default()
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect()
}

/// When the reader last marked what it judged in its `mark`, if it has.
fn marked(home: &Path, mark: &str) -> Option<u64> {
    let kept = std::fs::read_to_string(home.join("state/pineapple").join(mark)).ok()?;
    serde_json::from_str::<Value>(&kept).ok()?["read_at"].as_u64()
}

/// Until the reader marks its `mark` anew, after the mark it had then,
/// so the mark holds all it had decided by the time it was asked. A
/// round marks only once it ends, so a reader stopped before then
/// judges that round again when it restarts.
fn until_marked_anew(home: &Path, mark: &str) {
    let was = marked(home, mark);
    let began = test_pace::Timed::start();
    while marked(home, mark).is_none_or(|at| Some(at) == was) {
        assert!(
            began.within(PATIENCE),
            "{mark} was never marked anew past {was:?}: it {}; it holds {:?}",
            began.said(PATIENCE),
            std::fs::read_to_string(home.join("state/pineapple").join(mark))
        );
        thread::sleep(Duration::from_millis(50));
    }
}

/// Waits until `done`, within [`PATIENCE`] paced with the host's load, or
/// fails saying what it never did, as `stuck`. The reader asks every tenth
/// of a second, so a short wait sees each round without spinning.
fn until(stuck: &str, mut done: impl FnMut() -> bool) {
    let began = test_pace::Timed::start();
    while !done() {
        assert!(
            began.within(PATIENCE),
            "{stuck}: it {}",
            began.said(PATIENCE)
        );
        thread::sleep(Duration::from_millis(50));
    }
}

/// Whether the log at `path` ends on a whole line. A reader makes a log
/// and then writes its first line, so one that is there may hold none yet.
fn holds_a_line(path: &Path) -> bool {
    std::fs::read(path).is_ok_and(|kept| kept.ends_with(b"\n"))
}

/// The start of a line cut short inside a character, as a torn write
/// leaves a log: read as text, the log holding it is lost whole.
const TORN: &[u8] = b"{\"thread\":\"caf\xc3";

/// Waits until the log at `path` ends on a whole line, or fails saying
/// what never came, as `stuck` says it, and what the log held by then.
/// It is for a log the case didn't write itself: one that held a line
/// before the reader started ends on one at once, whatever the reader
/// has yet to add.
fn until_a_line(path: &Path, stuck: impl Fn() -> String) {
    let began = test_pace::Timed::start();
    while !holds_a_line(path) {
        assert!(
            began.within(PATIENCE),
            "{}: it {}; the log held {:?}",
            stuck(),
            began.said(PATIENCE),
            std::fs::read(path).map(|held| String::from_utf8_lossy(&held).into_owned())
        );
        // The reader goes round every tenth of a second.
        thread::sleep(Duration::from_millis(50));
    }
}

/// Waits until the reader has written `count` decisions, or says it's stuck.
fn until_decided(home: &Path, count: usize) {
    until_decided_in(&home.join("state/pineapple"), count);
}

/// As [`until_decided`], for a reader keeping to `state`.
fn until_decided_in(state: &Path, count: usize) {
    let began = test_pace::Timed::start();
    while decisions_in(state).len() < count {
        assert!(
            began.within(PATIENCE),
            "the reader wrote {} decisions, not {count}: it {}",
            decisions_in(state).len(),
            began.said(PATIENCE)
        );
        // The reader searches every tenth of a second, so a short wait
        // sees each round without spinning.
        thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_stop_in_a_thread_reaches_its_pull_request_in_shadow_and_is_judged_once() {
    let (origin, asked) = stand_in();
    let home = home();
    // The replies' log opens on a torn line, so the gate holds the
    // thread's second stop only if it reads the log past that.
    std::fs::write(home.join("state/pineapple/replies.jsonl"), TORN).expect("a torn log");
    let mut first = reader(&home, &origin);
    until_decided(&home, 4);
    until_marked_anew(&home, "judged.json");
    first.kill().expect("the reader stops");
    first.wait().expect("the reader is gone");

    let said = decisions(&home);
    assert_eq!(
        each(&said, "verdict"),
        ["stop", "stop", "stop-asked", "stop"],
        "oldest first, each judged"
    );
    assert_eq!(
        each(&said, "gate"),
        [
            "held:too-old",
            "through:first-in-thread",
            "unasked",
            "held:repeat-in-thread"
        ],
        "only the first fresh stop in its thread would be answered"
    );
    assert_eq!(
        each(&said, "tell"),
        ["loud", "loud", "loud", "loud"],
        "Joel hears of each, the ask without the phrase too"
    );
    assert_eq!(
        said[1]["reaches"],
        json!(["pr:example/shop#12"]),
        "the thread's pull request is what stops"
    );
    assert_eq!(said[1]["shadow"], true, "it is in shadow");
    assert_eq!(
        the_one_reply(&home)["post"],
        json!({
            "channel": "C0ONE00001",
            "thread_ts": "1700000000.000001",
            "text": "Automated reply, not Joel: his agents have stopped work on pull request \
                     example/shop#12. Only he can restart them, and he's been told."
        }),
        "the reply it would say is kept, in the thread that asked, in Joel's words"
    );

    let stops: Vec<PathBuf> = std::fs::read_dir(home.join("state/pineapple/stops"))
        .expect("the stops folder")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .collect();
    assert_eq!(stops.len(), 3, "each stop is kept, answered or not");
    let record: Value =
        serde_json::from_str(&std::fs::read_to_string(&stops[0]).expect("a stop's record"))
            .expect("the record is JSON");
    assert_eq!(record["shadow"], true, "the record says it is in shadow");
    assert_eq!(record["said_by"], "U0OTHER001", "it names who said it");
    assert_eq!(record["resumed"], Value::Null, "nobody has resumed it");

    only_reads(&asked);

    let mut again = reader(&home, &origin);
    let rounds = asked.lock().expect("what was asked").len();
    let began = test_pace::Timed::start();
    while asked.lock().expect("what was asked").len() < rounds + 6 {
        assert!(
            began.within(PATIENCE),
            "the restarted reader asked nothing: it {}",
            began.said(PATIENCE)
        );
        // As above, a short wait sees each round without spinning.
        thread::sleep(Duration::from_millis(50));
    }
    // A round with nothing new still says when Slack was read.
    until_marked_anew(&home, "judged.json");
    again.kill().expect("the reader stops");
    again.wait().expect("the reader is gone");
    assert_eq!(decisions(&home).len(), 4, "a restart judges nothing twice");
    let heard = Command::new(env!("CARGO_BIN_EXE_pineapple-slack"))
        .arg("heard")
        .env("XDG_STATE_HOME", home.join("state"))
        .output()
        .expect("heard answers");
    assert!(
        String::from_utf8_lossy(&heard.stdout).contains("stop"),
        "heard still lists what was heard: {heard:?}"
    );
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}

/// A stop's record in `home`'s stops folder, in shadow or not, said `ago`
/// seconds back.
fn a_stop(home: &Path, id: &str, reach: &str, shadow: bool, ago: u64) {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("after the epoch")
        .as_secs();
    let record = json!({"id": id, "shadow": shadow, "reaches": [reach], "resumed": null,
        "said_at": format!("{}.000100", now - ago)});
    std::fs::create_dir_all(home.join("state/pineapple/stops")).expect("a stops folder");
    std::fs::write(
        home.join(format!("state/pineapple/stops/{id}.json")),
        record.to_string(),
    )
    .expect("a stop written");
}

/// Who resumed the stop `id`, once the reader has had its time.
fn resumed(home: &Path, id: &str) -> Value {
    let record: Value = serde_json::from_str(
        &std::fs::read_to_string(home.join(format!("state/pineapple/stops/{id}.json")))
            .expect("the stop's record"),
    )
    .expect("the record is JSON");
    record["resumed"].clone()
}
