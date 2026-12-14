//! Who writes how much: each process's `write_bytes`, sampled each step a
//! disk is below healthy, so the guard can name what's filling it and, once
//! critically full with nothing left to take, freeze it.

use std::collections::{HashMap, VecDeque};
use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use crate::proc_files::{self, PF_KTHREAD, stat_fields};

/// One process as a step saw it.
#[derive(Clone, Debug, PartialEq)]
pub struct Sample {
    pub pid: u32,
    pub start: u64,
    pub parent: u32,
    pub uid: u32,
    pub name: String,
    pub written: u64,
    pub cgroup: Option<String>,
}

/// A process and what it wrote within a window.
#[derive(Clone, Debug, PartialEq)]
pub struct Writer {
    pub pid: u32,
    pub start: u64,
    pub name: String,
    pub written: u64,
    /// Bytes a second, over the window.
    pub rate: f64,
    pub cgroup: Option<String>,
}

/// A writer the guard froze: its scope, who it is, and the filesystem it
/// was filling, by where it's mounted.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Frozen {
    pub unit: String,
    pub pid: u32,
    pub start: u64,
    pub name: String,
    #[serde(with = "crate::state::paths::one")]
    pub path: std::path::PathBuf,
    /// When, in wall seconds.
    pub at: f64,
}

/// The frozen writers as the status tells them: each as the memory
/// keeps it, but for its disk, which the memory keeps to the byte and
/// the status, read by people and the desktop, tells as text alone.
pub fn told<S: serde::Serializer>(frozen: &[Frozen], serializer: S) -> Result<S::Ok, S::Error> {
    let told: Result<Vec<serde_json::Value>, S::Error> = frozen
        .iter()
        .map(|writer| {
            let mut told = serde_json::to_value(writer).map_err(serde::ser::Error::custom)?;
            told["path"] = writer.path.to_string_lossy().into();
            Ok(told)
        })
        .collect();
    serializer.collect_seq(told?)
}

/// The longest window anything asks about; older samples are dropped.
const KEPT: f64 = 600.0;

/// What each process has written, step by step, by pid and start, so a
/// pid reused by another process starts afresh.
#[derive(Debug, Default)]
pub struct Writers {
    seen: HashMap<(u32, u64), Track>,
    /// Whether the last step's sample wouldn't read.
    unread: bool,
}

#[derive(Debug)]
struct Track {
    name: String,
    cgroup: Option<String>,
    samples: VecDeque<(f64, u64)>,
}

impl Writers {
    /// Takes a step's samples at `at`; a process not among them is gone.
    pub fn observe(&mut self, samples: Vec<Sample>, at: f64) {
        let mut seen = HashMap::with_capacity(samples.len());
        for sample in samples {
            let key = (sample.pid, sample.start);
            let mut track = self.seen.remove(&key).unwrap_or(Track {
                name: sample.name,
                cgroup: sample.cgroup.clone(),
                samples: VecDeque::new(),
            });
            track.cgroup = sample.cgroup;
            track.samples.push_back((at, sample.written));
            while track.samples.len() > 2 && track.samples[1].0 <= at - KEPT {
                track.samples.pop_front();
            }
            seen.insert(key, track);
        }
        self.seen = seen;
        self.unread = false;
    }

    /// Takes a step whose sample wouldn't read: what was seen before
    /// stands, since a writer unread isn't one gone. True at the first
    /// such step since a sample read, for whoever says so to say it
    /// once.
    #[must_use]
    pub fn went_unread(&mut self) -> bool {
        !std::mem::replace(&mut self.unread, true)
    }

    /// Every process that wrote within the last `window` seconds, most
    /// first. A sample from before the window is its start where there
    /// is one, so what was written before it counts for nothing.
    pub fn recent(&self, window: f64, now: f64) -> Vec<Writer> {
        let since = now - window;
        let mut writers: Vec<Writer> = self
            .seen
            .iter()
            .filter_map(|(&(pid, start), track)| {
                let &(last_at, last) = track.samples.back()?;
                let base = track
                    .samples
                    .iter()
                    .rev()
                    .find(|(at, _)| *at <= since)
                    .or_else(|| track.samples.front())?;
                let written = last.saturating_sub(base.1);
                let seconds = last_at - base.0;
                (written > 0 && seconds > 0.0).then(|| Writer {
                    pid,
                    start,
                    name: track.name.clone(),
                    written,
                    rate: crate::units::float(written) / seconds,
                    cgroup: track.cgroup.clone(),
                })
            })
            .collect();
        writers.sort_by_key(|writer| std::cmp::Reverse(writer.written));
        writers
    }

    /// The one process that wrote more than half of everything written
    /// within the window, if one did.
    pub fn dominant(&self, window: f64, now: f64) -> Option<Writer> {
        let writers = self.recent(window, now);
        let total: u64 = writers.iter().map(|writer| writer.written).sum();
        writers
            .into_iter()
            .next()
            .filter(|top| top.written.saturating_mul(2) > total)
    }
}

/// Every process `proc` lists whose writes can be read, which for an
/// account is its own and for root every one. A process whose files
/// are refused is another account's, or one `/proc` is mounted to
/// hide, and is left out as none of this guard's to sample; a `proc`
/// that isn't there lists nobody.
///
/// # Errors
///
/// The listing, or the `stat` or `io` of a process that is there, that
/// wouldn't read for any other reason, and why. Its process may run and
/// write still, so a list without it would say it gone: its writes would
/// leave the whole another writer is judged against, and whoever
/// remembers a writer only while it lives would forget it. A listing
/// that fails would say so of every writer at once.
pub fn sample(proc: &Path) -> io::Result<Vec<Sample>> {
    match fs::read_dir(proc) {
        Ok(entries) => sample_of(proc, entries),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(named(proc, &error)),
    }
}

/// Every process among `entries`, what `proc` lists, as `sample` tells
/// them. The listing is handed in so a case can cut one short, which
/// no folder of files does on asking.
///
/// # Errors
///
/// As `sample` fails: an entry that won't list fails the whole, since
/// every process listed after it would else read as gone at once.
pub fn sample_of(
    proc: &Path,
    entries: impl Iterator<Item = io::Result<fs::DirEntry>>,
) -> io::Result<Vec<Sample>> {
    let mut samples = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| named(proc, &error))?;
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|name| name.parse().ok())
        else {
            continue;
        };
        let dir = entry.path();
        // A process gone since it was listed is none to sample.
        let Some(stat) = its(&dir, "stat")? else {
            continue;
        };
        samples.extend(sampled(&dir, pid, &stat)?);
    }
    Ok(samples)
}

/// `error` as it is said of the file or folder at `path`.
fn named(path: &Path, error: &io::Error) -> io::Error {
    io::Error::new(error.kind(), format!("{}: {error}", path.display()))
}

/// What the file `name` in a process's folder `dir` tells, or none
/// where the process is gone or the file is refused: a process of
/// another account's, whose writes this guard neither reads nor
/// freezes.
fn its(dir: &Path, name: &str) -> io::Result<Option<String>> {
    let path = dir.join(name);
    match proc_files::told(path.clone()) {
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => Ok(None),
        told => told.map_err(|error| named(&path, &error)),
    }
}

/// The process in `dir` as `told`, what its `stat` holds, tells it, or
/// none where it is a kernel thread or a zombie, gone since its stat
/// was read, or another account's, whose files are refused.
fn sampled(dir: &Path, pid: u32, told: &str) -> io::Result<Option<Sample>> {
    let Some((name, fields)) = stat_fields(told) else {
        return Ok(None);
    };
    let field = |at: usize| fields.get(at).and_then(|field| field.parse::<u64>().ok());
    let (Some(flags), Some(start), Some(parent)) = (field(6), field(19), field(1)) else {
        return Ok(None);
    };
    let Ok(parent) = u32::try_from(parent) else {
        return Ok(None);
    };
    if fields.first() == Some(&"Z") || flags & PF_KTHREAD != 0 {
        return Ok(None);
    }
    let Some(io) = its(dir, "io")? else {
        return Ok(None);
    };
    let wrote = |line: &str| line.strip_prefix("write_bytes:")?.trim().parse().ok();
    let Some(written) = io.lines().find_map(wrote) else {
        return Ok(None);
    };
    // A group is named in whatever bytes its maker chose, and is only
    // asked whether it starts, ends or holds plain words: so it is
    // read as its stat is, and a writer in a group of no text is
    // frozen as any other.
    //
    // A group that won't read fails no sample, unlike what a process
    // wrote: a process can nest its own group until the kernel refuses
    // to tell a path that long, and would so end every freeze for as
    // long as it lived. It is counted with no group known, which
    // nothing freezes.
    let cgroup = match proc_files::told(dir.join("cgroup")) {
        Ok(None) => return Ok(None),
        Ok(Some(told)) => told
            .lines()
            .find_map(|line| line.strip_prefix("0::").map(str::to_owned)),
        Err(_) => None,
    };
    // A folder whose files just read tells its owner, unless its
    // process ended since.
    let Ok(folder) = fs::metadata(dir) else {
        return Ok(None);
    };
    let uid = folder.uid();
    Ok(Some(Sample {
        pid,
        start,
        parent,
        uid,
        name: name.to_owned(),
        written,
        cgroup,
    }))
}

/// A process and every process descended from it.
pub fn descendants(samples: &[Sample], pid: u32) -> Vec<u32> {
    let mut found = vec![pid];
    let mut next = 0;
    while let Some(&parent) = found.get(next) {
        next += 1;
        for sample in samples {
            if sample.parent == parent && !found.contains(&sample.pid) {
                found.push(sample.pid);
            }
        }
    }
    found
}

/// What the scope a writer named `name` is frozen in is described as,
/// for filling `path`. The name is the writer's own to choose, and a
/// unit's description is drawn in a terminal by whoever asks after the
/// unit, so it is quoted, as a line says any name another process chose.
/// The path is a mount the guard's own settings name, so it is said as
/// it is.
#[must_use]
pub fn described(name: &str, pid: u32, path: &Path) -> String {
    format!(
        "{} (pid {pid}), frozen by disk-guard for filling {}",
        crate::quoted(Path::new(name)),
        path.display()
    )
}
