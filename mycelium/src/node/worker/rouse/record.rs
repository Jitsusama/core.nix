//! What a worker's node settled for its sessions, kept beside its holds for
//! the node started after it ([`super`]): a floor, this node's clock as it
//! last looked, and each session's line that woke it or that it was read
//! running long enough after. Beside it, in a file of its own that a build
//! before this one never reads, is when this node woke each session it
//! counted in the last minute, so the count that bounds how fast sessions
//! start on a worker outlasts a start.
//!
//! The files choose which sessions the node after wakes, and how soon, so
//! they are read and written only in a folder of holds that is the node's
//! account's alone, as a wake file is ([`crate::wake::wake`]).

use std::collections::{HashSet, VecDeque};
use std::io;
use std::path::Path;
use std::time::Duration;

use crate::store::folder::Folder;

/// The most sessions' lines kept as settled, the newest.
const SETTLED_MOST: usize = 1024;

/// How far the floor moves before it alone is written again, in
/// milliseconds.
const KEPT_EVERY: i64 = 60_000;

/// The file, beside the holds, of what this node settled.
const SETTLED: &str = "roused";

/// The file, beside the holds, of when this node woke each session it
/// counted in the last minute: one line, each a time in
/// milliseconds, oldest first.
const WOKEN: &str = "woken";

/// What a node keeps beside its holds for the node started after it.
pub(super) struct Record {
    /// This node's clock at its last look, in milliseconds, held
    /// back to the oldest line still owed.
    pub(super) floor: i64,
    /// Each session's line settled, as `session line`, oldest first.
    pairs: VecDeque<String>,
    known: HashSet<String>,
    /// The floor its file holds, where the file holds every pair.
    written: Option<i64>,
    /// Whether no node before left a floor, so the lines the store
    /// held as this one started are yet to be passed over.
    pub(super) first: bool,
    /// When each session counted in the last minute was woken, in
    /// milliseconds, oldest first: as the node before left them
    /// until this one counts its own.
    pub(super) woke: Vec<i64>,
    /// Whether its file holds them.
    counted: bool,
}

impl Record {
    /// What the file beside the holds in `held` says, at `now`: a
    /// floor of now and nothing settled where there is none, as a
    /// node started for the first time reads, or it can't be read or
    /// opens with no floor, each of which is said. With it, when
    /// the node before woke each session it counted less than `counted_for`
    /// before now: none where that can't be read, and one that says a time
    /// after now as woken now.
    pub(super) fn read(held: &Path, now: i64, counted_for: Duration) -> Self {
        let read = Self::folder(held).and_then(|folder| folder.read(SETTLED));
        let said = read.unwrap_or_else(|error| {
            said!(
                "what the node before settled for its seats can't be read beside its \
                 holds, so this one starts as a first one does, and may wake a seat for \
                 a line settled in the last minutes: {error}"
            );
            None
        });
        let stands = said.is_some();
        let said = String::from_utf8_lossy(&said.unwrap_or_default()).into_owned();
        let mut lines = said.lines();
        let floor: Option<i64> = (lines.next())
            .and_then(|first| first.strip_prefix("until ")?.parse().ok())
            .map(|floor: i64| floor.min(now));
        if stands && floor.is_none() {
            said!(
                "what the node before settled for its seats doesn't open with its floor \
                 beside its holds, so this one starts as a first one does, and writes it \
                 anew at its next look"
            );
        }
        let pairs: VecDeque<String> = if floor.is_some() {
            lines.map(str::to_owned).collect()
        } else {
            VecDeque::new()
        };
        Self {
            woke: Self::woke(held, now, counted_for),
            counted: true,
            floor: floor.unwrap_or(now),
            known: pairs.iter().cloned().collect(),
            pairs,
            written: floor,
            first: floor.is_none(),
        }
    }

    /// When the file beside the holds in `held` says the node
    /// before woke each session it counted less than `counted_for` before
    /// `now`, oldest first.
    fn woke(held: &Path, now: i64, counted_for: Duration) -> Vec<i64> {
        let said = Self::folder(held).and_then(|folder| folder.read(WOKEN));
        let said = String::from_utf8_lossy(&said.ok().flatten().unwrap_or_default()).into_owned();
        let counted_for = i64::try_from(counted_for.as_millis()).unwrap_or(i64::MAX);
        let mut woke: Vec<i64> = (said.split_whitespace())
            .filter_map(|at| at.parse().ok())
            .map(|at: i64| at.min(now))
            .filter(|at| now.saturating_sub(*at) < counted_for)
            .collect();
        woke.sort_unstable();
        woke
    }

    /// The folder of holds, where it is this account's alone.
    fn folder(held: &Path) -> io::Result<Folder> {
        let folder = Folder::open(held, &[])?;
        if folder.own() {
            Ok(folder)
        } else {
            Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "the folder of holds is one another account may write",
            ))
        }
    }

    pub(super) fn knows(&self, session: &str, line: &str) -> bool {
        self.known.contains(&format!("{session} {line}"))
    }

    /// Each line settled for `session`, by id, oldest first.
    pub(super) fn settled_of<'a>(&'a self, session: &'a str) -> impl Iterator<Item = &'a str> {
        let its = move |pair: &'a String| pair.strip_prefix(session)?.strip_prefix(' ');
        self.pairs.iter().filter_map(its)
    }

    pub(super) fn settle(&mut self, session: &str, line: &str) {
        let pair = format!("{session} {line}");
        if self.known.insert(pair.clone()) {
            self.pairs.push_back(pair);
            self.written = None;
        }
        while self.pairs.len() > SETTLED_MOST {
            if let Some(oldest) = self.pairs.pop_front() {
                self.known.remove(&oldest);
            }
        }
    }

    /// Takes `woke` as when each session this node counts now was woken, to
    /// be written at its next [`Self::keep`] where it differs from what its
    /// file holds.
    pub(super) fn count(&mut self, woke: Vec<i64>) {
        if self.woke != woke {
            self.woke = woke;
            self.counted = false;
        }
    }

    /// Writes it beside the holds in `held` with `floor`, where a
    /// pair was settled since it was written or the floor moved by
    /// [`KEPT_EVERY`]: once a look, whatever the look settled. The
    /// wakes it counts are written too, in their own file, where
    /// they changed; that they couldn't be is answered once what was
    /// settled is kept.
    pub(super) fn keep(&mut self, held: &Path, floor: i64) -> io::Result<()> {
        self.floor = floor;
        let counted = self.keep_counted(held);
        let moved = |written: i64| floor.saturating_sub(written).saturating_abs();
        if (self.written).is_some_and(|written| moved(written) < KEPT_EVERY) {
            return counted;
        }
        let said =
            (self.pairs.iter()).fold(format!("until {floor}\n"), |said, pair| said + pair + "\n");
        Self::folder(held)?.write_whole(SETTLED, said.as_bytes())?;
        self.written = Some(floor);
        counted
    }

    /// Writes the wakes it counts beside the holds in `held`, where
    /// they changed since they were written.
    fn keep_counted(&mut self, held: &Path) -> io::Result<()> {
        if self.counted {
            return Ok(());
        }
        let said: Vec<String> = self.woke.iter().map(i64::to_string).collect();
        let kept = Self::folder(held)
            .and_then(|folder| folder.write_whole(WOKEN, (said.join(" ") + "\n").as_bytes()));
        self.counted = kept.is_ok();
        kept.map_err(|error| {
            let what = format!("the seats it woke this minute, kept apart: {error}");
            io::Error::new(error.kind(), what)
        })
    }
}
