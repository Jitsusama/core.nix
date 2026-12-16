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
use mycelium::group::Pattern;
use mycelium::wire::{Event, Request, Response};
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
}

/// Every cell's watch, held until this drops.
pub struct Hearing {
    tally: Arc<Tally>,
    heard: Mutex<mpsc::Receiver<Heard>>,
    changed: Arc<Mutex<HashMap<String, Instant>>>,
    told: Arc<Mutex<Vec<f64>>>,
    readers: Vec<(tokio::sync::oneshot::Sender<()>, JoinHandle<()>)>,
    begun: Instant,
    took: Mutex<Vec<(u32, f64)>>,
}

impl Hearing {
    /// Opens a watch for each cell of `realm` on the node at `socket`,
    /// read on `readers` threads, each message's time counted from
    /// `start`.
    pub fn begun(socket: &Path, realm: &Realm, readers: usize, start: Instant) -> io::Result<Self> {
        let tally = Arc::new(Tally::default());
        let (heard, hearing) = mpsc::channel();
        let asked = serde_json::to_string(&Request::Watch {
            groups: Some(Pattern::new(">").map_err(io::Error::other)?),
            recent: RECENT,
        })
        .map_err(io::Error::other)?;
        let mut running = Vec::new();
        for reader in 0..readers {
            let cells: Vec<Vec<Vec<u8>>> = (reader..realm.len())
                .step_by(readers)
                .map(|n| needles(realm, n))
                .collect();
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?;
            let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
            let (socket, asked) = (socket.to_path_buf(), asked.clone());
            let (tally, heard) = (Arc::clone(&tally), heard.clone());
            running.push((
                stop,
                thread::spawn(move || {
                    runtime.block_on(async {
                        let gate = Arc::new(Semaphore::new(OPENED_AT_ONCE));
                        for needles in cells {
                            tokio::spawn(watched(
                                socket.clone(),
                                asked.clone(),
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
        let changed = Arc::new(Mutex::new(HashMap::new()));
        let told = Arc::new(Mutex::new(Vec::new()));
        told_as_changed(socket, Arc::clone(&changed), Arc::clone(&told))?;
        Ok(Self {
            tally,
            heard: Mutex::new(hearing),
            changed,
            told,
            readers: running,
            begun: Instant::now(),
            took: Mutex::default(),
        })
    }

    /// Waits for every one of `cells` watches to read its first state,
    /// and says how long that took and how much was sent.
    pub fn opened(&self, cells: usize) -> io::Result<Vec<Measure>> {
        loop {
            let opened = self.tally.opened.load(Ordering::Relaxed);
            if opened + self.tally.ended.load(Ordering::Relaxed) >= cells {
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

    /// Says that `session`'s presence is being written anew now.
    pub fn changing(&self, session: &str) {
        if let Ok(mut changed) = self.changed.lock() {
            changed.insert(session.to_owned(), Instant::now());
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
        // Every watch is owed every message, and the last written may
        // still be on its way to those it wasn't for.
        let owed = long(played.posts.len()) * long(self.tally.opened.load(Ordering::Relaxed));
        let waited = Instant::now();
        while self.tally.messages.load(Ordering::Relaxed) < owed && waited.elapsed() < within {
            thread::sleep(Duration::from_millis(20));
        }
        if let Ok(mut kept) = self.took.lock() {
            *kept = took;
        }
        lost
    }

    /// What the watches heard of `played`, as measures.
    pub fn measures(&self, played: &Played, lost: usize) -> Vec<Measure> {
        let mut took: Vec<f64> = self.took.lock().map_or_else(
            |_| Vec::new(),
            |took| {
                took.iter()
                    .zip(&played.posts)
                    .filter(|((heard, _), post)| *heard >= post.hearers)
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
        let opened = self.tally.opened.load(Ordering::Relaxed);
        let owed = to_f64(played.posts.len()) * to_f64(opened);
        let unsent = (owed - figure(self.tally.messages.load(Ordering::Relaxed))).max(0.0);
        vec![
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
                2000.0,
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
                unsent,
                "",
            )
            .within(0.0, "every session's watch hears every group"),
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
            .within(
                2500.0,
                "a change is handed on within half a second and a launcher's row may wait \
                 two more (protocol/the-store.md, the-daemon-interface.md)",
            ),
        ]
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
/// quoted as the node writes a message's groups.
fn needles(realm: &Realm, n: usize) -> Vec<Vec<u8>> {
    realm
        .cell(n)
        .groups
        .iter()
        .map(|group| format!("\"{group}\"").into_bytes())
        .collect()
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
    let opened = async {
        let mut stream = UnixStream::connect(&socket).await?;
        stream.write_all(format!("{asked}\n").as_bytes()).await?;
        io::Result::Ok(stream)
    };
    let Ok(mut stream) = opened.await else {
        tally.ended.fetch_add(1, Ordering::Relaxed);
        return;
    };
    let mut buffer = vec![0_u8; 1 << 16];
    let mut kept: Vec<u8> = Vec::new();
    let mut bytes = 0_u64;
    let mut open = false;
    loop {
        let read = match stream.read(&mut buffer).await {
            Ok(read) if read > 0 => read,
            _ => break,
        };
        let mut rest = &buffer[..read];
        while let Some(end) = rest.iter().position(|&byte| byte == b'\n') {
            keep(&mut kept, &rest[..end]);
            bytes += long(end);
            if open {
                heard_in(&kept, bytes, &needles, &tally, &heard, start);
            } else if kept.starts_with(b"{\"Err\"") {
                tally.ended.fetch_add(1, Ordering::Relaxed);
                return;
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
            kept.clear();
            bytes = 0;
            rest = &rest[end + 1..];
        }
        keep(&mut kept, rest);
        bytes += long(rest.len());
    }
    tally.ended.fetch_add(1, Ordering::Relaxed);
}

/// How many bytes `count` is, as the tally counts them.
fn long(count: usize) -> u64 {
    u64::try_from(count).unwrap_or(u64::MAX)
}

/// Adds `more` of a line to what is `kept` of it, up to [`KEPT`].
fn keep(kept: &mut Vec<u8>, more: &[u8]) {
    let room = KEPT.saturating_sub(kept.len());
    kept.extend_from_slice(&more[..more.len().min(room)]);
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
    if !needles.iter().any(|needle| holds(kept, needle)) {
        return;
    }
    let Some((index, written)) = opening(kept) else {
        return;
    };
    // Nobody hears once the run is done.
    let _ = heard.send((index, start.elapsed().saturating_sub(written)));
}

/// Whether `line` holds `needle`.
fn holds(line: &[u8], needle: &[u8]) -> bool {
    line.windows(needle.len()).any(|window| window == needle)
}

/// Which message a line carries and when it was written, as its text
/// opens with them.
fn opening(line: &[u8]) -> Option<(usize, Duration)> {
    const TEXT: &[u8] = b"\"text\":\"";
    let at = line.windows(TEXT.len()).position(|window| window == TEXT)?;
    let opening = std::str::from_utf8(line.get(at + TEXT.len()..at + TEXT.len() + 64)?).ok()?;
    let mut words = opening.split(' ');
    let index = words.next()?.parse().ok()?;
    let written = Duration::from_nanos(words.next()?.parse().ok()?);
    Some((index, written))
}

/// Watches the sessions on the node at `socket`, on a thread of its
/// own until the node hangs up, and adds to `told` how long each
/// change took from when `changed` says its presence was written.
fn told_as_changed(
    socket: &Path,
    changed: Arc<Mutex<HashMap<String, Instant>>>,
    told: Arc<Mutex<Vec<f64>>>,
) -> io::Result<()> {
    let mut client = Client::connect(socket)?;
    match client.ask(&Request::Watch {
        groups: None,
        recent: 0,
    })? {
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
            let written = changed
                .lock()
                .ok()
                .and_then(|mut changed| changed.remove(&session.id));
            if let (Some(written), Ok(mut told)) = (written, told.lock()) {
                told.push(written.elapsed().as_secs_f64() * 1000.0);
            }
        }
    });
    Ok(())
}
