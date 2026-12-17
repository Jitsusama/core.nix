//! A laid run's holder: the process that starts the run's words,
//! keeps what they say and writes how they ended. It is started by
//! the node of the run's machine ([`super::lay`]) in a scope of its
//! own, or beside that node where nothing has a service manager, and
//! holds on to nothing of the node after its one line: the node may
//! end and start again under it.
//!
//! It says one line on its standard output, [`HELD`] and the second
//! it began, once the run's words have started, or [`FAILED`] and why
//! where they didn't; then it says nothing more anywhere but in the
//! run's files.

use std::fs;
use std::io::{self, Write as _};
use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use rustix::fs::FlockOperation;
use rustix::process::{Pid, Signal};
use tokio::io::AsyncReadExt as _;

use super::{Ended, How, SAID_KEPT, file, keep};
use crate::run::{GRACE, PIECE};

/// What a holder's one line opens with once it holds its run.
pub const HELD: &str = "held ";

/// What a holder's one line opens with where its run didn't start.
pub const FAILED: &str = "failed: ";

/// The folder and the letters the record at `path` is kept under.
fn kept_under(path: &Path) -> Option<(&Path, &str)> {
    let letters = path.file_name()?.to_str()?.strip_suffix(".json")?;
    Some((path.parent()?, letters))
}

/// What a holder keeps of what its run says: its newest, in two
/// files of half [`SAID_KEPT`] each at most.
struct Said<'a> {
    kept: &'a Path,
    letters: &'a str,
    newer: fs::File,
    /// How many bytes the newer file holds.
    holds: u64,
    /// How many bytes were said in all.
    all: u64,
    /// How many bytes, the first said, are kept no longer.
    cut: u64,
}

impl<'a> Said<'a> {
    /// Nothing said yet, kept under `letters` in `kept`.
    fn begun(kept: &'a Path, letters: &'a str) -> io::Result<Self> {
        Ok(Self {
            kept,
            letters,
            newer: fs::File::create(file(kept, letters, "out"))?,
            holds: 0,
            all: 0,
            cut: 0,
        })
    }

    /// Keeps `piece`, the newer file made the older once it is full
    /// and the older before it let go; answers whether any was cut.
    fn keeps(&mut self, piece: &[u8]) -> io::Result<bool> {
        let mut cut = false;
        if self.holds + piece.len() as u64 > SAID_KEPT / 2 {
            let older = file(self.kept, self.letters, "out.1");
            let gone = fs::metadata(&older).map_or(0, |one| one.len());
            fs::rename(file(self.kept, self.letters, "out"), older)?;
            self.newer = fs::File::create(file(self.kept, self.letters, "out"))?;
            self.holds = 0;
            self.cut += gone;
            cut = gone > 0;
        }
        self.newer.write_all(piece)?;
        self.holds += piece.len() as u64;
        self.all += piece.len() as u64;
        Ok(cut)
    }
}

/// Holds the run whose record lies at `path`, starting `words`, the
/// first the program, in this process's own folder and environment,
/// with nothing on its input: `says` the second it began, or why it
/// didn't start, then keeps what the run says and, as it ends, how.
/// It ends the run at its life, or once `stopped` resolves, as it
/// does when this process is asked to stop, with the terminate
/// signal, and kills what outlives that by [`GRACE`]; what the run
/// left going in its process group as it ended is killed with it.
///
/// # Errors
///
/// When the record isn't one a node laid, or can't be written; when
/// its words didn't start; and when `says` fails.
pub async fn hold(
    path: &Path,
    words: &[String],
    says: impl FnOnce(Result<i64, &str>) -> io::Result<()>,
    stopped: impl Future<Output = ()>,
) -> io::Result<()> {
    let unkept = || io::Error::other(format!("{} is no laid run's record", path.display()));
    let (kept, letters) = kept_under(path).ok_or_else(unkept)?;
    let mut record = super::record(kept, letters).ok_or_else(unkept)?;
    let lock = fs::File::create(file(kept, letters, "lock"))?;
    rustix::fs::flock(&lock, FlockOperation::LockExclusive)?;
    let mut said = Said::begun(kept, letters)?;
    let (reads, writes) = io::pipe()?;
    let started = words.split_first().map(|(program, arguments)| {
        tokio::process::Command::new(program)
            .args(arguments)
            .stdin(Stdio::null())
            .stdout(writes.try_clone()?)
            .stderr(writes)
            .process_group(0)
            .spawn()
    });
    let mut run = match started {
        Some(Ok(run)) => run,
        Some(Err(error)) => return failed(says, &format!("it didn't start: {error}")),
        None => return failed(says, "nothing to run"),
    };
    record.holder = std::process::id();
    record.began_at = jiff::Timestamp::now().as_second();
    keep(kept, letters, &record)?;
    says(Ok(record.began_at))?;
    let group = run
        .id()
        .and_then(|id| i32::try_from(id).ok())
        .and_then(Pid::from_raw);
    // Read as the pipe it is, by no thread that would wait on what
    // the run left holding it open once this has ended.
    let mut reads = tokio::net::unix::pipe::Receiver::from_owned_fd(reads.into())?;
    let mut piece = vec![0; PIECE];
    let life = tokio::time::sleep(Duration::from_secs(record.life));
    let (mut life, mut stopped) = (std::pin::pin!(life), std::pin::pin!(stopped));
    // What ended it where it didn't end by itself, and when what is
    // left of it is killed.
    let mut how = None;
    let mut killed_at = None;
    let mut status = None;
    let mut reading = true;
    while status.is_none() || reading {
        let at = killed_at;
        let kill = async move {
            match at {
                Some(at) => tokio::time::sleep_until(at).await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            read = reads.read(&mut piece), if reading => match read {
                Ok(0) | Err(_) => reading = false,
                Ok(read) => {
                    if said.keeps(&piece[..read])? {
                        record.cut_bytes = said.cut;
                        keep(kept, letters, &record)?;
                    }
                }
            },
            ended = run.wait(), if status.is_none() => {
                status = Some(ended);
                // What it left going holds its output open no longer
                // than a grace, and nothing of its group outlives it.
                signal(group, Signal::KILL);
                killed_at = Some(tokio::time::Instant::now() + GRACE);
            }
            () = &mut life, if how.is_none() => {
                how = Some(How::ItsLife);
                signal(group, Signal::TERM);
                killed_at = Some(tokio::time::Instant::now() + GRACE);
            }
            () = &mut stopped, if how.is_none() => {
                let asked = file(kept, letters, "end").exists();
                how = Some(if asked { How::Asked } else { How::NotKnown });
                signal(group, Signal::TERM);
                killed_at = Some(tokio::time::Instant::now() + GRACE);
            }
            () = kill => {
                killed_at = None;
                if status.is_none() {
                    signal(group, Signal::KILL);
                } else {
                    reading = false;
                }
            }
        }
    }
    let status = status.and_then(Result::ok);
    record.cut_bytes = said.cut;
    record.ended = Some(Ended {
        at: jiff::Timestamp::now().as_second(),
        code: status.and_then(|status| status.code()),
        signal: status.and_then(|status| status.signal()),
        how: how.unwrap_or(How::ItsOwn),
        said: said.all,
    });
    keep(kept, letters, &record)?;
    let _ = fs::remove_file(file(kept, letters, "end"));
    Ok(())
}

/// Sends `signal` to the process `group` a run leads, where it has
/// one.
fn signal(group: Option<Pid>, signal: Signal) {
    if let Some(group) = group {
        let _ = rustix::process::kill_process_group(group, signal);
    }
}

/// Has `says` say why a holder's run didn't start, and ends as one
/// that holds nothing.
fn failed(says: impl FnOnce(Result<i64, &str>) -> io::Result<()>, why: &str) -> io::Result<()> {
    says(Err(why))?;
    Err(io::Error::other(why.to_owned()))
}

/// Says a holder's one line on its standard output: [`HELD`] and the
/// second it began, or [`FAILED`] and why its run didn't start. One
/// that holds its run then lets go of what it would say anything
/// more on: its output and error are whatever started it, which may
/// end under it.
///
/// # Errors
///
/// When the line can't be written, or nothing stands in for the
/// output let go.
pub fn says_once(said: Result<i64, &str>) -> io::Result<()> {
    let mut out = io::stdout().lock();
    let began_at = match said {
        Ok(began_at) => began_at,
        Err(why) => {
            writeln!(out, "{FAILED}{why}")?;
            return out.flush();
        }
    };
    writeln!(out, "{HELD}{began_at}")?;
    out.flush()?;
    let nowhere = fs::OpenOptions::new().write(true).open("/dev/null")?;
    rustix::stdio::dup2_stdout(&nowhere)?;
    rustix::stdio::dup2_stderr(&nowhere)?;
    Ok(())
}
