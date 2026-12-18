//! The bulk road's cases, each over a pipe in memory between a sender
//! a case plays by hand and the landing end, which lands on a machine
//! under a temporary folder whose disk says what the case sets.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use tokio::io::{AsyncWriteExt as _, BufReader, DuplexStream, ReadHalf, WriteHalf};

use super::ground::{Disk, Ground};
use super::landing::land;
use super::lines::{self, Answered, Chunk, Part, Sent, sum_of};

mod ahead;
mod dialled;
mod fetched;
mod gone_on;
mod handed;
mod judged;
mod landed;
mod left;
mod resumed;
mod sends;
mod sent;
mod served;
mod told;
mod words;

/// The quest whose scratch the cases' parts are of.
const QUEST: &str = "QEST-20261216-AAAAAA";

/// The session whose scratch they are.
const SESSION: &str = "0193-ab";

/// A machine that lands, under a temporary folder, with a disk that
/// says what a case sets.
struct Tern {
    /// Kept for as long as the machine is.
    _dir: tempfile::TempDir,
    scratch: PathBuf,
    state: PathBuf,
    disk: Mutex<Disk>,
}

impl Tern {
    /// A machine with its scratch folder made and a disk a tenth
    /// used.
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let scratch = dir.path().join("scratch");
        fs::create_dir_all(scratch.join(QUEST)).expect("the quest's scratch is made");
        Self {
            scratch,
            state: dir.path().join("state"),
            _dir: dir,
            disk: Mutex::new(Disk {
                used: 100,
                size: 1_000_000_000,
            }),
        }
    }

    /// Has the disk say `used` of `size` bytes are in use.
    fn disk_says(&self, used: u64, size: u64) {
        *self.disk.lock().expect("the disk's figures") = Disk { used, size };
    }

    /// The folder parts `from` sent of the cases' quest lie in.
    fn bulk(&self, from: &str) -> PathBuf {
        self.scratch.join(QUEST).join("bulk").join(from)
    }

    /// Lays the done file of the cases' session as `from` shared it,
    /// naming `parts` as the parts of its scratch, and gives each as
    /// its sender says it.
    fn done(&self, from: &str, parts: &[&[u8]]) -> Vec<Part> {
        self.done_of(from, SESSION, parts)
    }

    /// As [`Self::done`], of `session`.
    fn done_of(&self, from: &str, session: &str, parts: &[&[u8]]) -> Vec<Part> {
        let (said, named) = said_of(session, parts, |n| format!("{session}.scratch.{n}.tar"));
        let done = serde_json::json!({
            "session": session,
            "scratch": { "archive": format!("{session}.scratch.tar"), "parts": named },
        });
        let handover = self.scratch.join(QUEST).join("handover").join(from);
        fs::create_dir_all(&handover).expect("the handover is made");
        fs::write(
            handover.join(format!("{session}.done.json")),
            done.to_string(),
        )
        .expect("the done file is laid");
        said
    }
}

impl Ground for Tern {
    fn here(&self) -> &'static str {
        "tern"
    }

    fn scratch(&self) -> &Path {
        &self.scratch
    }

    fn state(&self) -> &Path {
        &self.state
    }

    fn disk(&self) -> io::Result<Disk> {
        Ok(*self.disk.lock().expect("the disk's figures"))
    }
}

/// The sending end of a stream, as a case plays it.
struct End {
    reading: BufReader<ReadHalf<DuplexStream>>,
    writing: WriteHalf<DuplexStream>,
}

impl End {
    /// Says `part` begins, and gives what the landing end answers.
    async fn part(&mut self, part: &Part) -> Answered {
        lines::write(&mut self.writing, &Sent::Part(part.clone()))
            .await
            .expect("the part's line is written");
        self.heard().await
    }

    /// Sends `bytes` as the chunk that starts at `at`, and gives what
    /// the landing end answers.
    async fn chunk(&mut self, at: u64, bytes: &[u8]) -> Answered {
        self.says_chunk(at, bytes.len() as u64, &sum_of(bytes))
            .await;
        self.bytes(bytes).await;
        self.heard().await
    }

    /// Says a chunk of `bytes` bytes that sum to `sha256` starts at
    /// `at`, sending none of them.
    async fn says_chunk(&mut self, at: u64, bytes: u64, sha256: &str) {
        let chunk = Chunk {
            at,
            bytes,
            sha256: sha256.to_owned(),
        };
        lines::write(&mut self.writing, &Sent::Chunk(chunk))
            .await
            .expect("the chunk's line is written");
    }

    /// Sends `bytes` as they are.
    async fn bytes(&mut self, bytes: &[u8]) {
        self.writing.write_all(bytes).await.expect("bytes are sent");
        self.writing.flush().await.expect("and sent at once");
    }

    /// The landing end's next answer.
    async fn heard(&mut self) -> Answered {
        lines::read(&mut self.reading)
            .await
            .expect("an answer is a line")
            .expect("the landing end answers")
    }

    /// Whether the landing end ended its stream, saying no more.
    async fn ended(&mut self) -> bool {
        matches!(lines::read::<Answered>(&mut self.reading).await, Ok(None))
    }

    /// Sends `bytes` as the part `part`, a chunk of `each` bytes at
    /// a time from what the landing end says is staged until none of
    /// them is left, and gives its last answer.
    async fn whole(&mut self, part: &Part, bytes: &[u8], each: usize) -> Answered {
        let mut answered = self.part(part).await;
        while let Answered::Staged(staged) = answered {
            let at = usize::try_from(staged).expect("a part a case holds");
            if at >= bytes.len() {
                break;
            }
            let end = bytes.len().min(at + each);
            answered = self.chunk(staged, &bytes[at..end]).await;
        }
        answered
    }
}

/// The parts `parts` of `session`'s scratch as their sender says
/// them, part `n` named `file(n)`, and what a file that names them,
/// a done file or an ahead file, says of each.
fn said_of(
    session: &str,
    parts: &[&[u8]],
    file: impl Fn(usize) -> String,
) -> (Vec<Part>, Vec<serde_json::Value>) {
    let sum = parts.iter().map(|part| part.len() as u64).sum();
    let said: Vec<Part> = (1..)
        .zip(parts)
        .map(|(n, part)| Part {
            quest: QUEST.to_owned(),
            session: session.to_owned(),
            file: file(n),
            bytes: part.len() as u64,
            sha256: sum_of(part),
            sum,
        })
        .collect();
    let named = said
        .iter()
        .map(|part| {
            serde_json::json!({
                "file": part.file, "bytes": part.bytes, "sha256": part.sha256,
            })
        })
        .collect();
    (said, named)
}

/// Lands on `tern` a stream `from` sends as `sends` plays it, to the
/// end of both, and gives what `sends` gave.
async fn stream<T>(tern: &Tern, from: &str, sends: impl AsyncFnOnce(End) -> T) -> T {
    let (near, far) = tokio::io::duplex(64 * 1024);
    let (reading, writing) = tokio::io::split(near);
    let end = End {
        reading: BufReader::new(reading),
        writing,
    };
    let (far_reading, far_writing) = tokio::io::split(far);
    let (landed, sent) = tokio::join!(land(tern, from, far_reading, far_writing), sends(end));
    landed.expect("the stream itself held");
    sent
}

/// `many` bytes no two runs of which are alike, so a part laid in the
/// wrong order is another part.
fn bytes(many: usize) -> Vec<u8> {
    (0..many)
        .map(|at| u8::try_from((at * 31 + at / 251) % 251).expect("under 251"))
        .collect()
}

/// What the landing end refused in, where `answered` is a refusal.
fn refused(answered: Answered) -> String {
    match answered {
        Answered::Refused(why) => why,
        other => panic!("it wasn't refused: {other:?}"),
    }
}
