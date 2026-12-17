//! The cells' hearing: each holds the watch a session keeps on its
//! node's socket, of every group, and says how long each message meant
//! for it took from being written; one watch more says how long a
//! presence written anew took to be told.
//!
//! A line is read as far as it must be and no further: a message's is
//! searched for the cell's own groups, which is less than the parse a
//! harness makes of each, and a session's is only counted, so what a
//! session pays to read its watch is not in these figures.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use mycelium::client::Client;
use mycelium::wire::{Event, Request, Response, Watch};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::sync::Semaphore;

use crate::bounds::{self, Measure};
use crate::cells::Realm;
use crate::day::Played;
use crate::home::{figure, mb, to_f64};

/// How many of the latest messages a session's watch asks for as it
/// opens (`harness/lib/mesh/node-messages.ts`).
const RECENT: usize = 32;

/// How many watches one reader opens at once: a watch's first state is
/// every session whole, so each is read before the next is asked.
const OPENED_AT_ONCE: usize = 4;

/// How much of a line is kept to be read; a message's whole line is
/// far shorter, and a longer one is only counted.
const KEPT: usize = 512 * 1024;

/// How long every watch is waited on to open.
const OPEN_WITHIN: Duration = Duration::from_secs(1800);

/// A megabyte of a million bytes in mebibytes, which a harness's limit
/// on a line is said in.
const MIB: f64 = 1.048_576;

/// What each session last wrote and what the node last told of it.
#[derive(Default)]
struct Written {
    /// When a session's presence was written anew and whether it said
    /// a turn, until the node tells as much.
    awaited: HashMap<String, (Instant, bool)>,
    /// Whether the node last told a session as in a turn.
    told: HashMap<String, bool>,
}

/// How long a change a link carries may wait its turn to be sent: the
/// least time between two sends of one session's presence
/// (`PACE`, src/link/paced.rs).
const PACED: f64 = 10_000.0;

/// How long a message may take to be heard before it is late, in
/// milliseconds.
const LATE: f64 = 2000.0;

/// A message heard by a cell it was for: which, and how long it took.
type Heard = (usize, Duration);

/// What every watch counted.
#[derive(Default)]
struct Tally {
    /// Watches that read their first state whole.
    opened: AtomicUsize,
    /// Watches that ended, or never opened.
    ended: AtomicUsize,
    /// The bytes of every first state read.
    first_bytes: AtomicU64,
    /// The longest line of any first state.
    first_longest: AtomicU64,
    /// Messages told to watches once open.
    messages: AtomicU64,
    /// Changes of a session told to watches once open, and their bytes.
    sessions: AtomicU64,
    session_bytes: AtomicU64,
    /// Feeds of sessions that read their first state whole, and those
    /// that ended or never opened.
    fed: AtomicUsize,
    feeds_ended: AtomicUsize,
    /// The bytes of every feed's first state, and of what each was
    /// sent once open.
    feed_first_bytes: AtomicU64,
    feed_bytes: AtomicU64,
    /// Messages heard before they were written, as two machines'
    /// clocks have it, and the furthest any was, in microseconds.
    early: AtomicU64,
    earliest: AtomicU64,
}

/// A watch's lines, read a chunk at a time: what is kept of the line
/// being read, and how long it is so far.
#[derive(Default)]
struct Lines {
    kept: Vec<u8>,
    bytes: u64,
}

impl Lines {
    /// Takes `chunk` as it was read and gives `each` every line it
    /// ends, as far as one is kept, with its whole length. Says false
    /// once `each` does, and reads no further.
    fn take(&mut self, chunk: &[u8], mut each: impl FnMut(&[u8], u64) -> bool) -> bool {
        let mut rest = chunk;
        while let Some(end) = rest.iter().position(|&byte| byte == b'\n') {
            keep(&mut self.kept, &rest[..end]);
            self.bytes += long(end);
            let more = each(&self.kept, self.bytes);
            self.kept.clear();
            self.bytes = 0;
            if !more {
                return false;
            }
            rest = &rest[end + 1..];
        }
        keep(&mut self.kept, rest);
        self.bytes += long(rest.len());
        true
    }
}

/// Every cell's watch, held until this drops.
pub struct Hearing {
    tally: Arc<Tally>,
    heard: Mutex<mpsc::Receiver<Heard>>,
    changed: Arc<Mutex<Written>>,
    told: Arc<Mutex<Vec<f64>>>,
    readers: Vec<(tokio::sync::oneshot::Sender<()>, JoinHandle<()>)>,
    begun: Instant,
    took: Mutex<Vec<(u32, f64)>>,
    /// Whether every watch is sent every message.
    all: bool,
    /// How many cells keep a feed of sessions beside their watch.
    feeds: usize,
    /// Whether the person's node is watched here for how long a
    /// presence takes to be told.
    tells: bool,
}

impl Hearing {
    /// Opens the watch of each cell of `realm` held here where the
    /// realm says it is asked, read on `readers` threads, each
    /// message's time counted from `start`, and a watch of the
    /// sessions on the person's node at `socket`, where it runs here,
    /// for how long a presence takes to be told there. Where
    /// `hosted`, each cell on a person's machine keeps a feed of
    /// sessions too.
    pub fn begun(
        socket: Option<&Path>,
        realm: &Realm,
        readers: usize,
        hosted: bool,
        start: Instant,
    ) -> io::Result<Self> {
        let feed = realm.feed().filter(|_| hosted);
        let tally = Arc::new(Tally::default());
        let (heard, hearing) = mpsc::channel();
        let mut running = Vec::new();
        for reader in 0..readers {
            let cells: Vec<(PathBuf, String, Vec<Vec<u8>>)> = (reader..realm.len())
                .step_by(readers)
                .filter(|&n| realm.here(n))
                .map(|n| {
                    let (socket, asked) = realm.watch(n, RECENT);
                    (socket, asked, needles(realm, n))
                })
                .collect();
            let feed = feed.clone();
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?;
            let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
            let (tally, heard) = (Arc::clone(&tally), heard.clone());
            running.push((
                stop,
                thread::spawn(move || {
                    runtime.block_on(async {
                        let gate = Arc::new(Semaphore::new(OPENED_AT_ONCE));
                        for (socket, asked, needles) in cells {
                            if let Some((socket, asked)) = feed.clone() {
                                tokio::spawn(fed(
                                    socket,
                                    asked,
                                    Arc::clone(&tally),
                                    Arc::clone(&gate),
                                ));
                            }
                            tokio::spawn(watched(
                                socket,
                                asked,
                                needles,
                                Arc::clone(&tally),
                                heard.clone(),
                                start,
                                Arc::clone(&gate),
                            ));
                        }
                        // Sent or dropped, either way the run is done.
                        let _ = stopped.await;
                    });
                }),
            ));
        }
        let changed = Arc::new(Mutex::new(Written::default()));
        let told = Arc::new(Mutex::new(Vec::new()));
        if let Some(socket) = socket {
            told_as_changed(socket, Arc::clone(&changed), Arc::clone(&told))?;
        }
        Ok(Self {
            tally,
            heard: Mutex::new(hearing),
            changed,
            told,
            readers: running,
            begun: Instant::now(),
            took: Mutex::default(),
            all: realm.hears_all(),
            feeds: feed.map_or(0, |_| realm.len()),
            tells: socket.is_some(),
        })
    }

    /// Waits for every one of `cells` watches to read its first state,
    /// and says how long that took and how much was sent.
    pub fn opened(&self, cells: usize) -> io::Result<Vec<Measure>> {
        loop {
            let opened = self.tally.opened.load(Ordering::Relaxed);
            let fed = self.tally.fed.load(Ordering::Relaxed)
                + self.tally.feeds_ended.load(Ordering::Relaxed);
            if opened + self.tally.ended.load(Ordering::Relaxed) >= cells && fed >= self.feeds {
                break;
            }
            if self.begun.elapsed() > OPEN_WITHIN {
                return Err(io::Error::other(format!(
                    "{opened} of {cells} watches had opened after {} s",
                    OPEN_WITHIN.as_secs()
                )));
            }
            thread::sleep(Duration::from_millis(20));
        }
        let took = self.begun.elapsed().as_secs_f64();
        let opened = self.tally.opened.load(Ordering::Relaxed);
        let bytes = self.tally.first_bytes.load(Ordering::Relaxed);
        let longest = self.tally.first_longest.load(Ordering::Relaxed);
        Ok(vec![
            Measure::said("delivery", "every cell's watch open", took, "s").within(
                60.0,
                "a session asks its watch again 30 to 45 s after its node went, so a minute \
                 on every session should hear again (this bench's bar)",
            ),
            Measure::said(
                "delivery",
                "watches that never opened",
                to_f64(cells - opened),
                "",
            )
            .within(0.0, "a session with no watch hears by its folder alone"),
            Measure::said(
                "delivery",
                "a watch's first state, longest line",
                mb(longest) / MIB,
                "MiB",
            )
            .within(
                16.0,
                "a harness reads 16 MiB of a line at the most and ends its watch past it \
                 (harness/lib/mesh/node-watch.ts)",
            ),
            Measure::said(
                "delivery",
                "first states sent, every watch",
                mb(bytes),
                "MB",
            ),
        ])
    }

    /// How many message events the watches are owed for `played`:
    /// every message to every open watch where each hears all, and
    /// else each message to the cells it was for.
    fn owed(&self, played: &Played) -> u64 {
        if self.all {
            long(played.posts.len()) * long(self.tally.opened.load(Ordering::Relaxed))
        } else {
            played
                .posts
                .iter()
                .map(|post| u64::from(post.hearers))
                .sum()
        }
    }

    /// What the cells' feeds of sessions were sent, as measures: none
    /// where no cell keeps one.
    pub fn feeds(&self) -> Vec<Measure> {
        if self.feeds == 0 {
            return Vec::new();
        }
        let fed = self.tally.fed.load(Ordering::Relaxed);
        vec![
            Measure::said(
                "presence",
                "feeds of sessions that never opened",
                to_f64(self.feeds.saturating_sub(fed)),
                "",
            )
            .within(
                0.0,
                "a session with no feed reads the presence folder itself",
            ),
            Measure::said(
                "presence",
                "first states sent, every feed of sessions",
                mb(self.tally.feed_first_bytes.load(Ordering::Relaxed)),
                "MB",
            ),
            Measure::said(
                "presence",
                "changes told to every feed of sessions",
                mb(self.tally.feed_bytes.load(Ordering::Relaxed)),
                "MB",
            ),
            Measure::said(
                "presence",
                "feeds of sessions the node ended",
                to_f64(self.tally.feeds_ended.load(Ordering::Relaxed)),
                "",
            )
            .within(
                0.0,
                "a session whose feed ends reads the presence folder until it asks again",
            ),
        ]
    }

    /// Says that `session`'s presence is being written anew now,
    /// saying whether it is in a turn. A writing that says what the
    /// node last told has nothing to be told, and is not timed.
    pub fn changing(&self, session: &str, busy: bool) {
        if !self.tells {
            return;
        }
        if let Ok(mut changed) = self.changed.lock() {
            if changed.told.get(session) == Some(&busy) {
                changed.awaited.remove(session);
            } else {
                changed
                    .awaited
                    .insert(session.to_owned(), (Instant::now(), busy));
            }
        }
    }

    /// Takes what was heard of `played` until every message was heard
    /// by each cell it was for, or `within` has passed with nothing
    /// more heard, and says how many were never heard by one.
    pub fn settled(&self, played: &Played, within: Duration) -> usize {
        let mut took: Vec<(u32, f64)> = vec![(0, 0.0); played.posts.len()];
        let whole = |took: &[(u32, f64)]| {
            took.iter()
                .zip(&played.posts)
                .filter(|((heard, _), post)| *heard < post.hearers)
                .count()
        };
        if let Ok(hearing) = self.heard.lock() {
            let mut wait = Duration::ZERO;
            loop {
                match hearing.recv_timeout(wait) {
                    Ok((index, after)) => {
                        if let Some((heard, longest)) = took.get_mut(index) {
                            *heard += 1;
                            *longest = longest.max(after.as_secs_f64() * 1000.0);
                        }
                        if !wait.is_zero() && whole(&took) == 0 {
                            break;
                        }
                    }
                    // Nothing waits: what is still unheard is given the
                    // time asked, once, to come.
                    Err(_) if wait.is_zero() && whole(&took) > 0 => wait = within,
                    Err(_) => break,
                }
            }
        }
        let lost = whole(&took);
        // The last written may still be on its way to a watch it is
        // owed to and wasn't for.
        let owed = self.owed(played);
        let waited = Instant::now();
        while self.tally.messages.load(Ordering::Relaxed) < owed && waited.elapsed() < within {
            thread::sleep(Duration::from_millis(20));
        }
        if let Ok(mut kept) = self.took.lock() {
            *kept = took;
        }
        lost
    }

    /// The messages of `played` that every cell they were for heard,
    /// and one of them more than two seconds after it was written:
    /// how many, and for the first few when each was written, how
    /// long its last hearer waited and how many heard it. A percentile
    /// of a few hundred messages is one or two of them, so this says
    /// which.
    pub fn late(&self, played: &Played) -> Measure {
        let late: Vec<String> = self.took.lock().map_or_else(
            |_| Vec::new(),
            |took| {
                took.iter()
                    .zip(&played.posts)
                    .filter(|((heard, longest), post)| *heard >= post.hearers && *longest > LATE)
                    .map(|((_, longest), post)| {
                        format!(
                            "at {:.0} s {longest:.0} ms to {}",
                            post.at.as_secs_f64(),
                            post.hearers
                        )
                    })
                    .collect()
            },
        );
        let said = Measure::said(
            "delivery",
            "written to heard, messages past two seconds",
            to_f64(late.len()),
            "",
        );
        if late.is_empty() {
            said
        } else {
            said.noted(late[..late.len().min(12)].join("; "))
        }
    }

    /// How many messages were heard before they were written: none on
    /// one machine, and across two as many as their clocks' disagreeing
    /// put there, each read as heard at once.
    pub fn early(&self) -> Measure {
        let furthest = self.tally.earliest.load(Ordering::Relaxed) / 1000;
        let early = figure(self.tally.early.load(Ordering::Relaxed));
        let named = "heard before written, by two clocks";
        Measure::said("delivery", named, early, "").noted(format!(
            "the furthest {furthest} ms before: no time from written to heard \
             between parts is truer than the clocks agree"
        ))
    }

    /// What the watches heard of `played`, as measures.
    pub fn measures(&self, played: &Played, lost: usize, spread: bool) -> Vec<Measure> {
        let (told_within, told_since) = told_within(spread);
        let mut took: Vec<f64> = self.took.lock().map_or_else(
            |_| Vec::new(),
            |took| {
                took.iter()
                    .zip(&played.posts)
                    // One no cell here was to hear took no time here.
                    .filter(|((heard, _), post)| post.hearers > 0 && *heard >= post.hearers)
                    .map(|((_, longest), _)| *longest)
                    .collect()
            },
        );
        took.sort_by(f64::total_cmp);
        let mut told = self
            .told
            .lock()
            .map(|told| told.clone())
            .unwrap_or_default();
        told.sort_by(f64::total_cmp);
        let unsent = self
            .owed(played)
            .saturating_sub(self.tally.messages.load(Ordering::Relaxed));
        let mut measures = vec![
            Measure::said(
                "delivery",
                "written to heard, p50",
                bounds::at(&took, 500),
                "ms",
            ),
            Measure::said(
                "delivery",
                "written to heard, p99",
                bounds::at(&took, 990),
                "ms",
            )
            .within(
                LATE,
                "a line a cell waits on two seconds is late to it (this bench's bar; \
                     the code sets none)",
            ),
            Measure::said(
                "delivery",
                "written to heard, longest",
                bounds::at(&took, 1000),
                "ms",
            ),
            Measure::said(
                "delivery",
                "messages a cell they were for never heard",
                to_f64(lost),
                "",
            )
            .within(0.0, "a line lost is a cell that never acts on it"),
            Measure::said(
                "delivery",
                "message events owed a watch and not sent",
                figure(unsent),
                "",
            )
            .within(
                0.0,
                "a watch is sent each message it hears: every group's on a person's machine, \
                 its own session's on a worker",
            ),
            Measure::said(
                "delivery",
                "watches the node ended",
                to_f64(self.tally.ended.load(Ordering::Relaxed)),
                "",
            )
            .within(
                0.0,
                "a node ends a watch 4,096 events behind, or 10 s in taking one \
                 (src/node/mod.rs), and its session hears by its folder alone",
            ),
            Measure::said(
                "presence",
                "changes told to every watch",
                mb(self.tally.session_bytes.load(Ordering::Relaxed)),
                "MB",
            ),
        ];
        // Told at the person's node, which a later part doesn't run.
        if self.tells {
            measures.extend([
                Measure::said(
                    "presence",
                    "written to told, p50",
                    bounds::at(&told, 500),
                    "ms",
                ),
                Measure::said(
                    "presence",
                    "written to told, p99",
                    bounds::at(&told, 990),
                    "ms",
                )
                .within(told_within, told_since),
            ]);
        }
        measures
    }
}

impl Drop for Hearing {
    fn drop(&mut self) {
        for (stop, reader) in self.readers.drain(..) {
            // The reader may have ended already.
            let _ = stop.send(());
            let _ = reader.join();
        }
    }
}

/// What cell `n` knows a message as its own by: each group it hears,
/// quoted as the node writes a message's groups. None where its watch
/// is sent only what is for it, so every message there is its own.
fn needles(realm: &Realm, n: usize) -> Vec<Vec<u8>> {
    if !realm.hears_all() {
        return Vec::new();
    }
    realm
        .cell(n)
        .groups
        .iter()
        .map(|group| format!("\"{group}\"").into_bytes())
        .collect()
}

/// Asks `asked` of the node at `socket` and gives `each` every line
/// it answers with, as far as one is kept, with its whole length,
/// until the node hangs up or `each` says false. Nothing is given
/// where the node can't be asked.
async fn answered(socket: &Path, asked: &str, mut each: impl FnMut(&[u8], u64) -> bool) {
    let opened = async {
        let mut stream = UnixStream::connect(socket).await?;
        stream.write_all(format!("{asked}\n").as_bytes()).await?;
        io::Result::Ok(stream)
    };
    let Ok(mut stream) = opened.await else {
        return;
    };
    let mut buffer = vec![0_u8; 1 << 16];
    let mut lines = Lines::default();
    loop {
        let read = match stream.read(&mut buffer).await {
            Ok(read) if read > 0 => read,
            _ => break,
        };
        if !lines.take(&buffer[..read], &mut each) {
            break;
        }
    }
}

/// One cell's watch, read until the node hangs up.
async fn watched(
    socket: PathBuf,
    asked: String,
    needles: Vec<Vec<u8>>,
    tally: Arc<Tally>,
    heard: mpsc::Sender<Heard>,
    start: Instant,
    gate: Arc<Semaphore>,
) {
    let mut turn = gate.acquire_owned().await.ok();
    let mut open = false;
    answered(&socket, &asked, |kept, bytes| {
        if open {
            heard_in(kept, bytes, &needles, &tally, &heard, start);
        } else if kept.starts_with(b"{\"Err\"") {
            return false;
        } else {
            tally.first_bytes.fetch_add(bytes, Ordering::Relaxed);
            tally.first_longest.fetch_max(bytes, Ordering::Relaxed);
            // The latest messages close a watch's first state.
            if kept.starts_with(b"{\"MessagesChanged\"") {
                open = true;
                tally.opened.fetch_add(1, Ordering::Relaxed);
                turn.take();
            }
        }
        true
    })
    .await;
    tally.ended.fetch_add(1, Ordering::Relaxed);
}

/// One cell's feed of sessions, read until the node hangs up: every
/// session whole as it opens, then each one as it changes, as a
/// conversation a host holds on a person's machine keeps beside its
/// watch (harness/lib/mesh/node-watch.ts).
async fn fed(socket: PathBuf, asked: String, tally: Arc<Tally>, gate: Arc<Semaphore>) {
    let mut turn = gate.acquire_owned().await.ok();
    let mut open = false;
    answered(&socket, &asked, |kept, bytes| {
        if open {
            tally.feed_bytes.fetch_add(bytes, Ordering::Relaxed);
        } else if kept.starts_with(b"{\"SessionsChanged\"") {
            open = true;
            tally.fed.fetch_add(1, Ordering::Relaxed);
            tally.feed_first_bytes.fetch_add(bytes, Ordering::Relaxed);
            tally.first_longest.fetch_max(bytes, Ordering::Relaxed);
            turn.take();
        }
        !kept.starts_with(b"{\"Err\"")
    })
    .await;
    tally.feeds_ended.fetch_add(1, Ordering::Relaxed);
}

/// How many bytes `count` is, as the tally counts them.
fn long(count: usize) -> u64 {
    u64::try_from(count).unwrap_or(u64::MAX)
}

/// Adds `more` of a line to what is `kept` of it, up to [`KEPT`].
fn keep(kept: &mut Vec<u8>, more: &[u8]) {
    let left = KEPT.saturating_sub(kept.len());
    kept.extend_from_slice(&more[..more.len().min(left)]);
}

/// Counts one line an open watch was sent, `bytes` long and `kept` as
/// far as it is read, and where it is a message for this cell says how
/// long it took.
fn heard_in(
    kept: &[u8],
    bytes: u64,
    needles: &[Vec<u8>],
    tally: &Tally,
    heard: &mpsc::Sender<Heard>,
    start: Instant,
) {
    if !kept.starts_with(b"{\"Message\"") {
        tally.sessions.fetch_add(1, Ordering::Relaxed);
        tally.session_bytes.fetch_add(bytes, Ordering::Relaxed);
        return;
    }
    tally.messages.fetch_add(1, Ordering::Relaxed);
    if !needles.is_empty() && !needles.iter().any(|needle| holds(kept, needle)) {
        return;
    }
    let Some((index, written)) = opening(kept) else {
        return;
    };
    let now = start.elapsed();
    if let Some(before) = written.checked_sub(now) {
        let before = u64::try_from(before.as_micros()).unwrap_or(u64::MAX);
        tally.early.fetch_add(1, Ordering::Relaxed);
        tally.earliest.fetch_max(before, Ordering::Relaxed);
    }
    // Nobody hears once the run is done.
    let _ = heard.send((index, now.saturating_sub(written)));
}

/// Whether `line` holds `needle`.
fn holds(line: &[u8], needle: &[u8]) -> bool {
    line.windows(needle.len()).any(|window| window == needle)
}

/// Which message a line carries and when it was written, as its text
/// opens with them. A message heard on another machine than it was
/// said on opens with where that was, in square brackets, which is
/// passed over.
fn opening(line: &[u8]) -> Option<(usize, Duration)> {
    const TEXT: &[u8] = b"\"text\":\"";
    let at = line.windows(TEXT.len()).position(|window| window == TEXT)? + TEXT.len();
    let rest = line.get(at..)?;
    let opening = String::from_utf8_lossy(&rest[..rest.len().min(192)]);
    let opening = match opening.strip_prefix('[') {
        Some(said_on) => said_on.split_once("] ")?.1,
        None => &opening,
    };
    let mut words = opening.split(' ');
    let index = words.next()?.parse().ok()?;
    let written = Duration::from_nanos(words.next()?.parse().ok()?);
    Some((index, written))
}

/// How long a presence written anew may take to be told, and why:
/// longer where a link carries it, as it does where cells are `spread`
/// over worker machines.
fn told_within(spread: bool) -> (f64, &'static str) {
    if spread {
        (
            PACED + 2500.0,
            "a link sends one session's presence no oftener than every ten seconds \
             (src/link/paced.rs), and a launcher's row may wait two more",
        )
    } else {
        (
            2500.0,
            "a change is handed on within half a second and a launcher's row may wait \
             two more (protocol/the-store.md, the-daemon-interface.md)",
        )
    }
}

/// Watches the sessions on the node at `socket`, on a thread of its
/// own until the node hangs up, and adds to `told` how long each
/// change took from when `changed` says its presence was written. A
/// change is told once the node tells the session as what it wrote:
/// in a turn or out of one.
fn told_as_changed(
    socket: &Path,
    changed: Arc<Mutex<Written>>,
    told: Arc<Mutex<Vec<f64>>>,
) -> io::Result<()> {
    let mut client = Client::connect(socket)?;
    match client.ask(&Request::Watch(Watch::of(None, 0)))? {
        Ok(Response::Watching) => {}
        other => {
            return Err(io::Error::other(format!(
                "the node didn't watch: {other:?}"
            )));
        }
    }
    thread::spawn(move || {
        while let Ok(Some(event)) = client.next_event() {
            let Event::SessionChanged { session } = event else {
                continue;
            };
            let Some(busy) = session.presence["busy"].as_bool() else {
                continue;
            };
            let written = changed.lock().ok().and_then(|mut changed| {
                changed.told.insert(session.id.clone(), busy);
                let (_, awaited) = changed.awaited.get(&session.id)?;
                (*awaited == busy).then(|| changed.awaited.remove(&session.id))?
            });
            if let (Some((written, _)), Ok(mut told)) = (written, told.lock()) {
                told.push(written.elapsed().as_secs_f64() * 1000.0);
            }
        }
    });
    Ok(())
}
