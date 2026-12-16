//! Glimpses: a short reading of what another daemon on this machine
//! serves, asked by a session and handed back as that daemon wrote it
//! (protocol/the-socket/glimpses.md). The node reads only the daemons
//! and kinds its configuration named, writes each one watch line and
//! nothing more, and keeps nothing of what it read.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt as _, AsyncReadExt as _, AsyncWriteExt as _, BufReader};
use tokio::net::UnixStream;
use tokio::sync::{Semaphore, SemaphorePermit};

/// How many glimpses a node reads at once.
pub const AT_ONCE: usize = 4;
/// How long a daemon's socket has to take a connection.
const CONNECT: Duration = Duration::from_secs(1);
/// How long a glimpse reads from its watch line's write.
const READING: Duration = Duration::from_secs(5);
/// The most lines a glimpse hands back.
const MOST_LINES: usize = 3;
/// The most bytes of lines a glimpse hands back, together.
const MOST_BYTES: usize = 262_144;
/// How often a daemon is told it may say what moved, in milliseconds.
const EVERY: u64 = 2000;
/// How soon after its last a session may begin a glimpse.
const APART: Duration = Duration::from_secs(2);
/// How long the log holds back a refusal it said.
const SAID_AGAIN: Duration = Duration::from_secs(60 * 60);

/// A daemon a node was given to glimpse: its name, the kinds it reads
/// of it in the order given, and its socket.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Daemon {
    /// The name a glimpse asks it by.
    pub name: String,
    /// The kinds of record a glimpse may ask of it.
    pub kinds: Vec<String>,
    /// Where it serves.
    pub socket: PathBuf,
}

/// A glimpse as a session asks one.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Asked {
    /// The machine whose daemon is read, by its node's name.
    pub on: String,
    /// The daemon, by the name its node was given it under.
    pub of: String,
    /// The kinds of record asked of it.
    pub kinds: Vec<String>,
    /// The place asked of, where the daemon keeps places.
    #[serde(default)]
    pub place: Option<String>,
}

/// What a glimpse read.
#[derive(Debug, Serialize)]
pub struct Glimpsed {
    /// The machine whose daemon was read.
    pub on: String,
    /// The daemon read.
    pub of: String,
    /// The lines it wrote, in order, each without its end.
    pub lines: Vec<String>,
    /// Why the reading stopped.
    pub ended: Ended,
}

/// Why a glimpse's reading stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Ended {
    /// Its five seconds ran out.
    Time,
    /// The most lines were read.
    Lines,
    /// The daemon hung up.
    Closed,
    /// The next line would have taken them past the most bytes.
    Size,
    /// The next line was no text.
    Unread,
}

/// The watch line a glimpse writes, in the order its keys are said.
#[derive(Serialize)]
struct Watch<'a> {
    id: u8,
    ask: &'static str,
    kind: &'a [String],
    #[serde(skip_serializing_if = "Option::is_none")]
    place: Option<&'a str>,
    every: u64,
}

/// Whether `name` is 1 to `most` characters, each one `fits`.
fn named(name: &str, most: usize, fits: impl Fn(char) -> bool) -> bool {
    (1..=most).contains(&name.chars().count()) && name.chars().all(fits)
}

/// Whether `name` is 1 to 32 lowercase letters, digits and `-`.
fn lowercase(name: &str) -> bool {
    named(name, 32, |one| {
        one.is_ascii_lowercase() || one.is_ascii_digit() || one == '-'
    })
}

impl Asked {
    /// Whether this ask stands within the bounds a glimpse is asked
    /// in, judged before anything is asked of any machine.
    ///
    /// # Errors
    ///
    /// Which key is past its bound, and that bound.
    pub fn bounded(&self) -> Result<(), &'static str> {
        if !named(&self.on, 64, |one| {
            one.is_ascii_alphanumeric() || matches!(one, '-' | '_' | '.')
        }) {
            return Err("a glimpse's `on` is 1 to 64 letters, digits, `-`, `_` and `.`");
        }
        if !lowercase(&self.of) {
            return Err("a glimpse's `of` is 1 to 32 lowercase letters, digits and `-`");
        }
        let unique = self.kinds.iter().collect::<HashSet<_>>().len() == self.kinds.len();
        if !(1..=4).contains(&self.kinds.len())
            || !unique
            || !self.kinds.iter().all(|kind| lowercase(kind))
        {
            return Err(
                "a glimpse's `kinds` are 1 to 4 kinds and none twice, each 1 to 32 \
                        lowercase letters, digits and `-`",
            );
        }
        let placed = |place: &String| {
            named(place, 64, |one| {
                one.is_ascii_alphanumeric() || matches!(one, '-' | '_' | '.' | ':')
            })
        };
        if self.place.as_ref().is_some_and(|place| !placed(place)) {
            return Err("a glimpse's `place` is 1 to 64 letters, digits, `-`, `_`, `.` and `:`");
        }
        Ok(())
    }
}

/// The most names a refusal lists of what its node was given.
const LISTED_MOST: usize = 4;

/// The most letters a refusal that lists names runs to.
const LISTED_LETTERS: usize = 240;

/// `opening`, then the first of `names`, four or as many fewer as keep
/// it within [`LISTED_LETTERS`], and how many more there are past
/// those. At least one is named, which every opening leaves room for:
/// a machine of 64 letters, a daemon and a kind of 32 and a name of 32
/// come to 222.
fn listing(opening: &str, names: &[&str]) -> String {
    let said = |first: usize| match names.len() - first {
        0 => format!("{opening}{}", names.join(", ")),
        more => format!("{opening}{} and {more} more", names[..first].join(", ")),
    };
    let most = names.len().min(LISTED_MOST);
    (1..=most)
        .rev()
        .map(said)
        .find(|one| one.len() <= LISTED_LETTERS)
        .unwrap_or_else(|| said(most.min(1)))
}

/// The kind of reason a glimpse is refused for, which paces what its
/// log says of it, beside the daemon where the node was given it: a
/// name the asker chose is never part of what the log keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Refusal {
    /// Its asker stands in no hold.
    Unheld,
    /// It is of another machine.
    Unlinked,
    /// It is of a daemon the node wasn't given.
    Daemon,
    /// It asks a kind the node doesn't read of its daemon.
    Kind,
    /// Its session has one out.
    Out,
    /// Its session began one under two seconds ago.
    Apart,
    /// The node reads as many as it reads at once.
    AtOnce,
    /// Its daemon didn't answer at its socket.
    Unanswered,
}

/// The glimpses a node reads: the daemons it was given, how many it
/// reads now, which holds have one out and when each last began one,
/// and which refusals its log said lately.
#[derive(Debug)]
pub struct Glimpses {
    daemons: Vec<Daemon>,
    reading: Semaphore,
    out: Mutex<HashSet<String>>,
    began: Mutex<HashMap<String, Instant>>,
    said: Mutex<HashMap<(Refusal, Option<String>), Instant>>,
}

/// A glimpse a hold has out: while it stands, the hold may begin no
/// other, and it counts among those the node reads at once.
#[derive(Debug)]
pub struct Out<'a> {
    holding: &'a Mutex<HashSet<String>>,
    held: String,
    _reading: SemaphorePermit<'a>,
}

impl Drop for Out<'_> {
    fn drop(&mut self) {
        self.holding
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&self.held);
    }
}

impl Glimpses {
    /// The glimpses of a node given `daemons`, none read yet.
    #[must_use]
    pub fn new(daemons: Vec<Daemon>) -> Self {
        Self {
            daemons,
            reading: Semaphore::new(AT_ONCE),
            out: Mutex::default(),
            began: Mutex::default(),
            said: Mutex::default(),
        }
    }

    /// The daemon `of`, given to the node of `machine`, where it reads
    /// every one of `kinds` of it.
    ///
    /// # Errors
    ///
    /// That the node was given no daemon so named, naming those it
    /// was, or that it reads no such kind of it, naming those it does.
    pub fn daemon(
        &self,
        machine: &str,
        of: &str,
        kinds: &[String],
    ) -> Result<&Daemon, (Refusal, String)> {
        let Some(daemon) = self.daemons.iter().find(|daemon| daemon.name == of) else {
            if self.daemons.is_empty() {
                return Err((
                    Refusal::Daemon,
                    format!(
                        "{machine}'s node was given no daemon to glimpse: ask of a machine whose \
                     node was"
                    ),
                ));
            }
            let given: Vec<&str> = self
                .daemons
                .iter()
                .map(|daemon| daemon.name.as_str())
                .collect();
            let opening = format!(
                "{machine}'s node was given no daemon named {of} to glimpse; it was given: "
            );
            return Err((Refusal::Daemon, listing(&opening, &given)));
        };
        if let Some(kind) = kinds.iter().find(|kind| !daemon.kinds.contains(kind)) {
            let read: Vec<&str> = daemon.kinds.iter().map(String::as_str).collect();
            let opening =
                format!("{machine}'s node reads no {kind} of its daemon {of}; it reads of it: ");
            return Err((Refusal::Kind, listing(&opening, &read)));
        }
        Ok(daemon)
    }

    /// Begins a glimpse for the hold `held` on the node of `machine`,
    /// which stands until the [`Out`] is dropped.
    ///
    /// # Errors
    ///
    /// That the hold has one out, that it began one under two seconds
    /// ago, or that the node reads as many as it reads at once.
    pub fn begin(&self, held: &str, machine: &str) -> Result<Out<'_>, (Refusal, String)> {
        let mut out = self
            .out
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if out.contains(held) {
            return Err((
                Refusal::Out,
                "this session's last glimpse is still out: ask again once it is \
                 answered, 15 seconds on at the most"
                    .to_owned(),
            ));
        }
        let mut began = self
            .began
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let now = Instant::now();
        began.retain(|_, at| now.duration_since(*at) < APART);
        if began.contains_key(held) {
            return Err((
                Refusal::Apart,
                "this session began a glimpse under 2 seconds ago: ask again in 2 seconds"
                    .to_owned(),
            ));
        }
        let Ok(reading) = self.reading.try_acquire() else {
            return Err((
                Refusal::AtOnce,
                format!(
                    "{machine} reads {AT_ONCE} glimpses at once, the most: ask again in a few \
                     seconds"
                ),
            ));
        };
        began.insert(held.to_owned(), now);
        out.insert(held.to_owned());
        Ok(Out {
            holding: &self.out,
            held: held.to_owned(),
            _reading: reading,
        })
    }

    /// Has the log say that a glimpse of `of` was refused for `why`,
    /// once for each kind of reason, and for each daemon the node was
    /// given, and again an hour on. A daemon it wasn't given is named
    /// by its asker, so it keys nothing and goes unnamed.
    pub fn refused(&self, refusal: Refusal, of: &str, why: &str) {
        let given = self.daemons.iter().any(|daemon| daemon.name == of);
        let mut said = self
            .said
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let now = Instant::now();
        said.retain(|_, at| now.duration_since(*at) < SAID_AGAIN);
        if said
            .insert((refusal, given.then(|| of.to_owned())), now)
            .is_none()
        {
            if given {
                said!("a glimpse of {of} was refused: {why}");
            } else {
                said!("a glimpse was refused: {why}");
            }
        }
    }
}

/// Reads a glimpse of `daemon` as `asked`: connects, writes one watch
/// line, reads its lines for five seconds from that write, and hangs
/// up. None where its socket took no connection within a second.
pub async fn read(daemon: &Daemon, asked: &Asked) -> Option<(Vec<String>, Ended)> {
    let connecting = UnixStream::connect(&daemon.socket);
    let stream = tokio::time::timeout(CONNECT, connecting).await.ok()?.ok()?;
    let (reading, mut writing) = stream.into_split();
    let watch = Watch {
        id: 1,
        ask: "watch",
        kind: &asked.kinds,
        place: asked.place.as_deref(),
        every: EVERY,
    };
    let mut line = serde_json::to_vec(&watch).ok()?;
    line.push(b'\n');
    if writing.write_all(&line).await.is_err() {
        return Some((Vec::new(), Ended::Closed));
    }
    let until = tokio::time::Instant::now() + READING;
    Some(lines_until(BufReader::new(reading), until).await)
}

/// The lines `reading` says before `until`, within a glimpse's bounds,
/// and why it stopped.
async fn lines_until(
    mut reading: impl tokio::io::AsyncBufRead + Unpin,
    until: tokio::time::Instant,
) -> (Vec<String>, Ended) {
    let mut lines = Vec::new();
    let mut bytes = 0;
    loop {
        if lines.len() == MOST_LINES {
            return (lines, Ended::Lines);
        }
        let left = MOST_BYTES - bytes;
        let mut line = Vec::new();
        // One byte past what is left, so a line that would pass it is
        // told from one that fills it, and nothing past is held.
        let mut taken = (&mut reading).take(left as u64 + 1);
        let next = taken.read_until(b'\n', &mut line);
        match tokio::time::timeout_at(until, next).await {
            Err(_) => return (lines, Ended::Time),
            Ok(Err(_) | Ok(0)) => return (lines, Ended::Closed),
            Ok(Ok(_)) => {}
        }
        if line.last() == Some(&b'\n') {
            line.pop();
        }
        if line.len() > left {
            return (lines, Ended::Size);
        }
        let Ok(text) = String::from_utf8(line) else {
            return (lines, Ended::Unread);
        };
        bytes += text.len();
        lines.push(text);
    }
}

#[cfg(test)]
mod tests {
    // The cases that hold the reading and its refusals' lists to what
    // this file says of them, on a clock no load moves: the third line
    // ends a reading at once, silence ends it five seconds from its
    // start, and a list names one name whole however long it runs.

    use tokio::io::{DuplexStream, duplex};

    use super::*;

    /// How long a case waits on a reading before it fails rather than
    /// hangs, on a clock that moves only when every task waits.
    const PATIENCE: Duration = Duration::from_secs(30);

    /// What a reading of `daemon` stops at, and how long after it began.
    async fn read_of(daemon: DuplexStream) -> (Vec<String>, Ended, Duration) {
        let began = tokio::time::Instant::now();
        let reading = lines_until(BufReader::new(daemon), began + READING);
        let (lines, ended) = tokio::time::timeout(PATIENCE, reading)
            .await
            .expect("the reading ends within its patience");
        (lines, ended, began.elapsed())
    }

    #[tokio::test(start_paused = true)]
    async fn the_third_line_ends_a_reading_before_any_time_passes() {
        let (mut daemon, reading) = duplex(1024);
        daemon
            .write_all(b"1\n2\n3\n")
            .await
            .expect("the duplex takes the lines");
        let (lines, ended, took) = read_of(reading).await;
        drop(daemon);
        assert_eq!(
            lines,
            ["1", "2", "3"],
            "the three lines the daemon wrote, in order"
        );
        assert_eq!(
            ended,
            Ended::Lines,
            "the third line ends it, not its five seconds"
        );
        assert_eq!(
            took,
            Duration::ZERO,
            "the third line ends it before the clock moves"
        );
    }

    // The second line comes three seconds in, so a reading that waited
    // five seconds from its last line rather than from its start would
    // end at eight.
    #[tokio::test(start_paused = true)]
    async fn a_daemon_silent_after_two_lines_is_read_for_five_seconds_from_its_start() {
        let (mut daemon, reading) = duplex(1024);
        let writing = tokio::spawn(async move {
            daemon
                .write_all(b"1\n")
                .await
                .expect("the duplex takes a line");
            tokio::time::sleep(Duration::from_secs(3)).await;
            daemon
                .write_all(b"2\n")
                .await
                .expect("the duplex takes a line");
            tokio::time::sleep(PATIENCE).await;
        });
        let (lines, ended, took) = read_of(reading).await;
        writing.abort();
        assert_eq!(
            lines,
            ["1", "2"],
            "the two lines the daemon wrote, in order"
        );
        assert_eq!(
            ended,
            Ended::Time,
            "its five seconds end it, the daemon still open"
        );
        assert_eq!(
            took,
            Duration::from_secs(5),
            "it reads five seconds from its start, not from its last line"
        );
    }

    #[test]
    fn one_name_past_the_letters_alone_is_named_whole() {
        let long = "n".repeat(LISTED_LETTERS + 60);
        assert_eq!(
            listing("given: ", &[&long]),
            format!("given: {long}"),
            "the one name is named whole, with nothing counted"
        );
    }

    #[test]
    fn a_first_name_past_the_letters_is_named_and_the_rest_counted() {
        let long = "n".repeat(LISTED_LETTERS + 60);
        assert_eq!(
            listing("given: ", &[&long, "b"]),
            format!("given: {long} and 1 more"),
            "the first name is named whole, and the one past it counted"
        );
    }
}
