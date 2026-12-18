//! The tests of a join that stand in no part's own file: what they
//! share is here, the joins, nodes and windows they are run against,
//! and the cases are a file each by what they hold.

use std::collections::VecDeque;
use std::path::PathBuf;

use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _};
use tokio::sync::mpsc;
use tokio::time::Instant;

use super::listed::{FOLLOWED_AFTER_PART, SessionListed, led_on};
use super::over::Stopped;
use super::windows::{Learnt, listed_in, spread};
use super::*;
use crate::record::Window;
use crate::wire::{Reply, Response};

mod led;
mod node;
mod opens;
mod stays;
mod tells;
mod tries;
mod words;

/// A join whose tries end as scripted, each with its code after
/// running as long as it says, and whose node says the session ended
/// at the ask numbered `ends_at`, if any, or lists no such session
/// where `unlisted`. Nobody is at its terminal while `keys` is
/// none; somebody is otherwise, who answers each time it stays
/// with the next of them, and presses nothing once none is left.
#[derive(Default)]
struct Scripted {
    tries: VecDeque<(i32, Duration)>,
    tried: Vec<Instant>,
    said: Vec<String>,
    told: Vec<String>,
    /// When each line of a lost link was said.
    counted: Vec<Instant>,
    asked: usize,
    ends_at: Option<usize>,
    unlisted: bool,
    /// The ask from which the node no longer lists the session.
    unlisted_from: Option<usize>,
    /// The ask from which it lists it again.
    listed_again_from: Option<usize>,
    /// The session's title, where it isn't Harbour work.
    titled: Option<&'static str>,
    keys: Option<VecDeque<Key>>,
    /// What would say the key a window that stays still waits for.
    unpressed: Option<oneshot::Sender<Key>>,
    /// The ask the node is a second in answering, and the key
    /// the person presses as it is asked.
    presses_at: Option<(usize, Key)>,
    /// Whether the node answers that ask at once all the same.
    prompt: bool,
    /// When its test began, which its clock counts from.
    began: Option<Instant>,
    /// How many times what was typed and not yet heard was
    /// dropped, as a line was said that asks.
    dropped: usize,
    /// Where its node leads it on each time it is asked, if
    /// anywhere.
    leads: Option<Led>,
    /// How many times its node was asked where it leads.
    led: usize,
    /// The key the person presses as its node says where it
    /// leads.
    presses_as_led: Option<Key>,
}

impl Scripted {
    fn ending(tries: &[(i32, u64)]) -> Self {
        Self {
            tries: tries
                .iter()
                .map(|&(code, lasts)| (code, Duration::from_secs(lasts)))
                .collect(),
            began: Some(Instant::now()),
            ..Self::default()
        }
    }

    /// The seconds between one try and the next.
    fn gaps(&self) -> Vec<u64> {
        self.tried
            .windows(2)
            .map(|two| (two[1] - two[0]).as_secs())
            .collect()
    }
}

impl Joining for Scripted {
    async fn join(&mut self) -> io::Result<i32> {
        self.tried.push(Instant::now());
        let (code, lasts) = self.tries.pop_front().expect("a try scripted");
        tokio::time::sleep(lasts).await;
        Ok(code)
    }

    fn still(&mut self) -> impl Future<Output = Still> {
        self.asked += 1;
        let again = self
            .listed_again_from
            .is_some_and(|from| self.asked >= from);
        let unlisted =
            self.unlisted || (self.unlisted_from.is_some_and(|from| self.asked >= from) && !again);
        let title = self.titled.unwrap_or("Harbour work").to_owned();
        let slow = match self.presses_at {
            Some((at, key)) if at == self.asked => {
                let unpressed = self.unpressed.take().expect("a key is waited for");
                unpressed.send(key).expect("its answer is waited for");
                !self.prompt
            }
            _ => false,
        };
        let answer = if unlisted {
            Still::Unknown
        } else if Some(self.asked) == self.ends_at {
            Still::Ended(title)
        } else {
            Still::Runs(title)
        };
        async move {
            if slow {
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
            answer
        }
    }

    fn led(&mut self) -> impl Future<Output = Option<Led>> {
        self.led += 1;
        // The key is typed as the answer is waited for, not as
        // it is asked: a key typed before is heard before it.
        let pressing = (self.presses_as_led.take())
            .map(|key| (key, self.unpressed.take().expect("a key is waited for")));
        let leads = self.leads.clone();
        async move {
            if let Some((key, unpressed)) = pressing {
                unpressed.send(key).expect("its answer is waited for");
            }
            leads
        }
    }

    fn reset(&mut self) {
        self.told.push("(reset)".to_owned());
    }

    fn say(&mut self, line: &str) {
        self.said.push(line.to_owned());
        self.told.push(line.to_owned());
    }

    /// A clock that read midnight as the test began.
    fn now(&self) -> String {
        let since = self.began.map_or(0, |began| began.elapsed().as_secs());
        let (hours, minutes, seconds) = (since / 3600, since / 60 % 60, since % 60);
        format!("{hours:02}:{minutes:02}:{seconds:02}")
    }

    fn counts(&mut self, lost: &mut Lost) {
        self.counted.push(Instant::now());
        self.say(&lost.rows().join("\n"));
    }

    fn stays(&self, _code: i32) -> bool {
        self.keys.is_some()
    }

    fn hears(&mut self, _returns: Arc<AtomicBool>) -> Hearing {
        let (answer, answered) = oneshot::channel();
        self.unpressed = Some(answer);
        Hearing {
            key: answered,
            leaves: None,
        }
    }

    fn asks(&mut self, line: &str) {
        self.dropped += 1;
        self.say(line);
        if let Some(key) = self.keys.as_mut().and_then(VecDeque::pop_front) {
            let unpressed = self.unpressed.take().expect("a key is waited for");
            unpressed.send(key).expect("its answer is waited for");
        }
    }
}

fn never() -> std::future::Pending<()> {
    std::future::pending()
}

/// The one line a join keeps of a link to skiff it lost `at`
/// seconds into its test, at the try numbered `tries` since, its
/// two rows a new line apart.
fn lost(at: u64, tries: u32) -> String {
    format!(
        "Lost the link to skiff at 00:00:{at:02}.\n\
         Trying again (try {tries}). Ctrl+C closes this window."
    )
}

/// What a window says as it stays on a session still running whose
/// join ended with 7, before it says what the person may do.
const STAYS: &str = "\"Harbour work\" is still listed on skiff, and its join ended with 7.";

/// What a window that stays says once the node no longer says
/// whether its session runs, before it says what the person may do.
const UNSAID: &str = "This machine's node no longer says whether \"Harbour work\" runs \
                      on skiff; it may have ended.";

/// What a person may do at a window that stays, said a line each
/// after either.
const RETURN: &str = "Return joins it again.";

const CLOSES: &str = "Ctrl+C or Ctrl+D closes this window.";

/// What a window says as it is led on from the hold 0e500e50 to
/// the hold 7bf12940 its session stands in now.
const LED: &str = "Joining 7bf12940 on skiff in place of 0e500e50: \"Harbour work\" stood in \
                   0e500e50 before, and this machine's node says it is held as 7bf12940 now.";

/// The lead that line says.
fn lead_said() -> Led {
    Led {
        was: "0e500e50".to_owned(),
        now: "7bf12940".to_owned(),
        name: "Harbour work".to_owned(),
    }
}

/// What a window says as it closes on a join that ended with 3.
const RELEASED: &str = "The pi host on skiff let the conversation go back to plain pi, so \
                        this window isn't kept to join it again: its join ended with 3, \
                        which is how the host says so.";

fn words(words: &[&str]) -> Vec<String> {
    words.iter().map(|&word| word.to_owned()).collect()
}

fn session(said: &Value) -> Session {
    let mut session = serde_json::json!({
        "id": "0e50",
        "address": "HARBOR",
        "machine": "skiff",
        "groups": [],
        "state": "idle",
        "held": "5e55",
        "at": "2026-11-16T10:00:00Z",
    });
    for (key, value) in said.as_object().expect("fields") {
        session[key] = value.clone();
    }
    serde_json::from_value(session).expect("a session")
}

/// A window of kitty's, as a join tells its node.
fn kitty() -> Window {
    Window {
        terminal: "kitty".to_owned(),
        id: "7".to_owned(),
        within: None,
        app_id: None,
        joined_at: None,
    }
}

/// How long after `began` each time a join told the node at `node`
/// of its window, within `within`: the node, at `listens`, keeps
/// each word and lets its connection go after `stands`, the first
/// word after the first of them, and so on, every word past them
/// after the last. The clock is paused, so it runs on whenever the
/// runtime is idle: each time leans on the kernel handing a word
/// over the socket before the runtime parks, which on a loaded
/// machine may come late and read as a wait gone long.
async fn told_at(
    listens: &tokio::net::UnixListener,
    stands: &[Duration],
    within: Duration,
) -> Vec<Duration> {
    let began = Instant::now();
    let mut asked = Vec::new();
    while let Ok(Ok((asking, _))) = tokio::time::timeout_at(began + within, listens.accept()).await
    {
        asked.push(began.elapsed());
        let (reading, mut writing) = asking.into_split();
        let mut line = String::new();
        let mut reading = tokio::io::BufReader::new(reading);
        reading
            .read_line(&mut line)
            .await
            .expect("the word is read");
        let mut kept = serde_json::to_vec(&Reply::Ok(Response::Joined)).expect("an answer");
        kept.push(b'\n');
        writing.write_all(&kept).await.expect("the word is kept");
        let stand = stands.get(asked.len() - 1).or(stands.last());
        tokio::time::sleep(stand.copied().unwrap_or_default()).await;
    }
    asked
}

/// How long after the node let it go a join told it of its window
/// a third time, beyond the wait's part of a second, where the node
/// let the first word go at once, so the wait doubled to 2 s, and
/// kept the second `kept`; with each time it was told, to say.
async fn told_again_after(kept: Duration) -> (Option<Duration>, Vec<Duration>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("work.sock");
    let listens = tokio::net::UnixListener::bind(&node).expect("a node's socket");
    let target = Target::Held("5e55".to_owned());
    let told = tells(node, "skiff", &target, kitty(), Waits::default());

    let asked = told_at(&listens, &[Duration::ZERO, kept], Duration::from_secs(60)).await;
    drop(told);
    let apart = Duration::from_millis(u64::from(std::process::id() % 1000));
    let again = (asked.get(1).zip(asked.get(2))).and_then(|(second, third)| {
        third
            .checked_sub(*second)?
            .checked_sub(kept)?
            .checked_sub(apart)
    });
    (again, asked)
}

/// How long after `began` each time a join told the node at
/// `listens` of its window, within a minute, where the node gave
/// each word `answer` and let its connection go.
async fn answered_at(listens: &tokio::net::UnixListener, answer: &Reply) -> Vec<Duration> {
    let mut said = serde_json::to_vec(answer).expect("an answer");
    said.push(b'\n');
    said_at(listens, &said).await
}

/// How long after `began` each time a join told the node at
/// `listens` of its window, within a minute, where the node read
/// each word, said `said` back as it stands, none of it a reply
/// if so made, and let its connection go. Like [`told_at`], each
/// time leans on the kernel handing a word over before the paused
/// clock jumps on.
async fn said_at(listens: &tokio::net::UnixListener, said: &[u8]) -> Vec<Duration> {
    let began = Instant::now();
    let mut asked = Vec::new();
    while let Ok(Ok((asking, _))) =
        tokio::time::timeout_at(began + Duration::from_secs(60), listens.accept()).await
    {
        asked.push(began.elapsed());
        let (reading, mut writing) = asking.into_split();
        let mut line = String::new();
        let mut reading = tokio::io::BufReader::new(reading);
        reading
            .read_line(&mut line)
            .await
            .expect("the word is read");
        writing.write_all(said).await.expect("the word is answered");
    }
    asked
}

/// Whether the telling `told` has ended of itself, as a return
/// and not a panic, within a second.
async fn telling_returned(told: &mut Told) -> bool {
    matches!(
        tokio::time::timeout(Duration::from_secs(1), &mut told.0).await,
        Ok(Ok(()))
    )
}

/// Writes the record of the hold `win1` kept in `dir`, saying
/// `joined` terminals are joined to it, whole under another name
/// first as a holder writes it.
fn recorded_as(dir: &Path, joined: u32) {
    let said = serde_json::json!({
        "id": "win1",
        "command": ["mycelium"],
        "folder": dir,
        "holder": 1,
        "pid": 1,
        "since": "2026-11-16T10:00:00Z",
        "joined": joined,
    });
    let writing = dir.join(".win1.json");
    std::fs::write(&writing, said.to_string()).expect("the record is written");
    std::fs::rename(&writing, dir.join("win1.json")).expect("the record is named");
}

/// A stand-in node's one watch, taken a step at a time.
struct OneWatch {
    /// Told once the watch was asked of it.
    asked: mpsc::UnboundedReceiver<()>,
    /// Tells it to go on.
    goes: std::sync::mpsc::Sender<()>,
    /// Its end of the watch, still open, once it went on.
    went: std::sync::mpsc::Receiver<std::os::unix::net::UnixStream>,
}

/// A stand-in node at `dir`'s `work.sock` that takes one watch,
/// and once told to go on answers it and lists `listed` where
/// any, both in one write so that both lie in the socket at
/// once (a node writes its answer and then its listing), or
/// else says nothing.
fn node_of_one_watch(dir: &Path, listed: Option<String>) -> OneWatch {
    use std::io::{BufRead as _, BufReader, Write as _};
    let listens = std::os::unix::net::UnixListener::bind(dir.join("work.sock"));
    let listens = listens.expect("a node's socket");
    let (tells, asked) = mpsc::unbounded_channel();
    let (goes, told) = std::sync::mpsc::channel();
    let (hands, went) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let (watching, _) = listens.accept().expect("the watch arrives");
        let mut ask = String::new();
        let read = BufReader::new(&watching).read_line(&mut ask);
        read.expect("the ask is read");
        let _ = tells.send(());
        let _ = told.recv();
        if let Some(listed) = listed {
            let answer = serde_json::json!({"Ok": "Watching"});
            let answered = (&watching).write_all(format!("{answer}\n{listed}\n").as_bytes());
            answered.expect("the watch is answered");
        }
        let _ = hands.send(watching);
    });
    OneWatch { asked, goes, went }
}

/// A join of `5e55` on skiff that is the program of the hold
/// `win1` kept in `dir`, its record judged its own already,
/// asking the node at `dir`'s `work.sock`; and what tells it
/// that its hold's files changed.
fn join_of_a_hold(dir: &Path) -> (Over, mpsc::UnboundedSender<()>) {
    let (tell, changed) = mpsc::unbounded_channel();
    let watching = crate::watching::watcher(|_: notify::Result<notify::Event>| {});
    let windows = Windows {
        dir: dir.to_owned(),
        id: "win1".to_owned(),
        parent: 1,
        judged: true,
        session: None,
        learning: None,
        elsewhere: None,
        gone: 0,
        refused: None,
        dropped: false,
        changed,
        _watching: watching.expect("a watcher"),
    };
    let over = Over {
        words: Vec::new(),
        node: dir.join("work.sock"),
        on: "skiff".to_owned(),
        target: Target::Held("5e55".to_owned()),
        closes: Vec::new(),
        windows: Some(windows),
        watches_again: Waits::default().most,
        returns_within: Waits::default().most,
        reached: None,
        takes: Takes::AtEachTry,
        told: None,
        unstarted: None,
        account: rustix::process::geteuid().as_raw(),
    };
    (over, tell)
}

/// What the wait of `over` for a window ends with where, inside
/// one turn of the join and before it looks at either, its node
/// goes on with the watch it was asked and its hold's record
/// comes to say a window is open. The node is waited for on the
/// join's own thread, so the runtime looks at no socket between
/// the node's going on and the join's look at its record.
fn waits_as_its_window_opens(
    over: &mut Over,
    mut watch: OneWatch,
    tell: &mpsc::UnboundedSender<()>,
) -> Option<i32> {
    let dir = over.node.parent().expect("the node's folder").to_owned();
    let opens = async move {
        watch.asked.recv().await.expect("the node is asked");
        watch.goes.send(()).expect("the node goes on");
        let kept = watch.went.recv().expect("the node went on");
        recorded_as(&dir, 1);
        tell.send(()).expect("the join is told");
        kept
    };
    waits_beside(over, opens)
}

/// What the wait of `over` for a window ends with, on a runtime
/// of one thread as a join's is, where `beside` is turned before
/// the join each time the two are, until it ends with a node's
/// end of the watch, which is kept open to the end.
fn waits_beside(
    over: &mut Over,
    beside: impl Future<Output = std::os::unix::net::UnixStream>,
) -> Option<i32> {
    use std::task::Poll;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");
    runtime.block_on(async {
        let opens = beside;
        let waits = over.waits_for_a_window();
        tokio::pin!(opens, waits);
        // The node's end of the watch, kept open to the end.
        let mut kept = None;
        let waited = std::future::poll_fn(|turn| {
            if kept.is_none()
                && let Poll::Ready(end) = opens.as_mut().poll(turn)
            {
                kept = Some(end);
            }
            waits.as_mut().poll(turn)
        });
        let within = Duration::from_secs(20);
        let ended = tokio::time::timeout(within, waited).await;
        let ended = ended.expect("the wait for a window ends");
        assert!(kept.is_some(), "the join waited until its node had gone on");
        ended
    })
}

/// What a node says as a watch begins where it lists the session
/// `0e50`, titled, in the hold `5e55` on skiff as `state`.
fn listing_it_as(state: &str) -> String {
    let listed = serde_json::json!({"SessionsChanged": {"sessions": [{
        "id": "0e50",
        "address": "HARBOR",
        "machine": "skiff",
        "title": "Harbour work",
        "groups": [],
        "state": state,
        "held": "5e55",
        "at": "2026-11-16T10:00:00Z",
    }]}});
    listed.to_string()
}

/// The row of a session on skiff that stood in the hold 0e500e50
/// before and stands in 7bf12940 now, with the words its node
/// says join it there and whatever else `said` says of it.
fn back_in_another_hold(said: &Value) -> Value {
    let served = [
        [
            "mycelium", "--realm", "work", "attach", "--on", "skiff", "7bf12940",
        ]
        .as_slice(),
        ["--", "ssh", "-p", "2200", "-t", "--", "skiff", "mycelium"].as_slice(),
        ["--realm", "work", "attach", "7bf12940"].as_slice(),
    ]
    .concat();
    let mut row = serde_json::json!({
        "id": "0e50",
        "address": "HARBOR",
        "machine": "skiff",
        "title": "Harbour work",
        "groups": [],
        "state": "idle",
        "held": "7bf12940",
        "held_before": ["0e500e50"],
        "at": "2026-11-16T10:00:00Z",
        "attach": served,
    });
    for (key, value) in said.as_object().expect("fields") {
        row[key] = value.clone();
    }
    row
}

/// Where `rows`, a node's, lead a join of the hold 0e500e50 on
/// skiff: the hold and the name the line would say.
fn led_by(rows: &[Value]) -> Option<(String, String)> {
    let sessions: Vec<Session> = rows
        .iter()
        .map(|row| serde_json::from_value(row.clone()).expect("a session"))
        .collect();
    led_on(&sessions, "skiff", &Target::Held("0e500e50".to_owned()))
        .map(|(led, _)| (led.now, led.name))
}

/// A node's socket in `dir` that answers every ask with `rows`
/// as its sessions.
fn node_listing(dir: &Path, rows: &[Value]) -> PathBuf {
    use std::io::{BufRead as _, BufReader, Write as _};
    let node = dir.join("work.sock");
    let listens = std::os::unix::net::UnixListener::bind(&node).expect("a node's socket");
    let listed = serde_json::json!({"Ok": {"Sessions": rows}}).to_string();
    std::thread::spawn(move || {
        for asking in listens.incoming().map_while(Result::ok) {
            let mut asked = String::new();
            let _ = BufReader::new(&asking).read_line(&mut asked);
            let _ = writeln!(&asking, "{listed}");
        }
    });
    node
}
