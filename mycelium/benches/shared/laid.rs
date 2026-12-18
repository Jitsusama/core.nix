//! A home's ledgers laid from its shape: each written whole through
//! the node's own keep, holding as many files, machines, keys and
//! bytes as its row says, under made-up names.
//!
//! A row says how many keys a ledger holds and how many bytes it
//! takes, so each key is made as long as fills the bytes the counts
//! leave: one length a ledger, the same for a file's key wherever it
//! stands.

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use mycelium::share::ledger::part::{Column, Columns};
use mycelium::share::ledger::{Entry, Ledger, Ledgers, Seen};
use mycelium::share::version::Version;

use crate::shape::{Named, Row};

/// The machine the ledgers are kept on.
pub const HOME: &str = "the-persons-laptop";

/// The person's other machine, which every ledger names.
const BESIDE: &str = "the-persons-desktop";

/// How many workers the ledgers name between them. A link is held
/// to the first of them, as many as are asked; the rest are workers
/// let go since, which a ledger still names.
pub const FLEET: usize = 64;

/// The bytes a file's entry takes beside its key as a ledger is
/// written, then a state's, a hash's, a list of one hash's, a
/// count's and a version's.
const BESIDE_KEY: [usize; 6] = [166, 114, 70, 72, 9, 29];

/// The shortest and the longest a key is made.
const KEY_WITHIN: (usize, usize) = (24, 240);

/// The id of the `nth` hypha.
pub fn quest(nth: usize) -> String {
    format!("QEST-20261216-{nth:06}")
}

/// The name of the `nth` worker.
pub fn worker(nth: usize) -> String {
    format!("worker-{nth:03}-of-a-fleet-in-a-cloud")
}

/// Sixty-four hexadecimal digits that differ for each `of`, as a
/// file's hash is written.
pub fn hash(of: u64) -> String {
    let mixed = |turn: u64| {
        (of ^ turn)
            .wrapping_mul(0x9e37_79b9_7f4a_7c15)
            .rotate_left(29)
    };
    let (first, second, third, fourth) = (mixed(1), mixed(2), mixed(3), mixed(4));
    format!("{first:016x}{second:016x}{third:016x}{fourth:016x}")
}

/// Lays a ledger for each of `rows` in mycelium's folder `state`.
///
/// # Errors
///
/// When a ledger can't be held or kept.
pub fn lay(state: &Path, rows: &[Row]) -> io::Result<()> {
    let ledgers = Ledgers::in_state(state);
    for (nth, row) in rows.iter().enumerate() {
        let mut held = ledgers.hold(&quest(nth))?;
        held.ledger = Laying::of(nth, row).ledger();
        held.keep()?;
    }
    Ok(())
}

/// One ledger being laid.
struct Laying<'a> {
    nth: usize,
    row: &'a Row,
    /// How long each of its keys is.
    key: usize,
}

impl<'a> Laying<'a> {
    /// The `nth` ledger, laid as `row` says, its keys as long as
    /// fills the bytes its counts leave.
    fn of(nth: usize, row: &'a Row) -> Self {
        let [file, state, held, sent, count, version] = BESIDE_KEY;
        let named = [row.theirs, row.read, row.held_by, row.sent, row.written];
        let [theirs, read, held_by, sent_to, written] = named.map(|named| named.keys);
        let taken = row.files * file
            + (theirs + read + row.away) * state
            + held_by * held
            + sent_to * sent
            + (written + row.weighed) * count
            + row.forgotten * version
            + row.journey;
        let keys = row.files + theirs + read + held_by + sent_to + written;
        let keys = keys + row.forgotten + row.away + row.weighed;
        let left = usize::try_from(row.bytes).unwrap_or(usize::MAX);
        let key = left.saturating_sub(taken) / keys.max(1);
        Self {
            nth,
            row,
            key: key.clamp(KEY_WITHIN.0, KEY_WITHIN.1),
        }
    }

    /// The key of this ledger's file `file`, or of what stands
    /// `under` another word where it names no file held.
    fn key(&self, under: &str, file: usize) -> String {
        let named = format!("{under}/a-folder-of-the-quest/{file:07}");
        let filled = self.key.saturating_sub(named.len());
        format!("{named}{}", "-and-on".repeat(filled.div_ceil(7)))
    }

    /// What tells file `file` of this ledger from every other.
    fn told_by(&self, file: usize) -> u64 {
        u64::try_from(self.nth * 1_000_003 + file).unwrap_or(u64::MAX)
    }

    /// File `file` as this ledger holds it.
    fn entry(&self, file: usize) -> Entry {
        let told_by = self.told_by(file);
        Entry {
            hash: Some(hash(told_by)),
            version: Version::default().changed_on(HOME),
            seen: Some(Seen {
                len: 4_096 + told_by % 65_536,
                modified: 1_797_450_000_000_000_000 + u128::from(told_by),
            }),
        }
    }

    /// A map by machine holding what `named` says, `held` under
    /// each key: the keys shared out evenly, each machine's the
    /// first of the ledger's files.
    fn columns<V: Clone>(
        &self,
        named: Named,
        machine: impl Fn(usize) -> String,
        held: impl Fn(usize) -> V,
    ) -> Columns<V> {
        let mut columns = Columns::default();
        let each = named.keys.div_ceil(named.machines.max(1));
        let mut left = named.keys;
        for nth in 0..named.machines {
            let takes = each.min(left);
            left -= takes;
            let column: Column<V> = (0..takes)
                .map(|file| (self.key("scratch", file), held(file)))
                .collect();
            columns.insert(machine(nth), column);
        }
        columns
    }

    /// The ledger whole.
    fn ledger(&self) -> Ledger {
        let row = self.row;
        let given = |nth: usize| worker((self.nth * 7 + nth) % FLEET.max(row.read.machines));
        let beside = |nth: usize| match nth {
            0 => BESIDE.to_owned(),
            nth => given(nth),
        };
        let state = |file: usize| self.entry(file).state();
        let mut ledger = Ledger::default();
        let files = (0..row.files).map(|file| (self.key("scratch", file), self.entry(file)));
        ledger.files = files.collect::<BTreeMap<_, _>>().into();
        ledger.theirs = self.columns(row.theirs, beside, state);
        ledger.read = self.columns(row.read, given, state);
        ledger.held_by = self.columns(row.held_by, given, |file| hash(self.told_by(file)));
        ledger.sent = self.columns(row.sent, given, |file| vec![hash(self.told_by(file))]);
        ledger.written = self.columns(row.written, given, |file| 4_096 + self.told_by(file));
        let version = Version::default().changed_on(HOME);
        let forgotten = (0..row.forgotten).map(|file| (self.key("gone", file), version.clone()));
        ledger.forgotten = forgotten.collect::<BTreeMap<_, _>>().into();
        let away = (0..row.away).map(|file| (self.key("away", file), state(file)));
        ledger.away = away.collect::<BTreeMap<_, _>>().into();
        let weighed = (0..row.weighed).map(|file| (self.key("scratch", file), 1));
        ledger.weighed = weighed.collect::<BTreeMap<_, _>>().into();
        if row.journey > 0 {
            let line = "- 16 Dec: a line of a journey, about as long as one is.\n";
            ledger.journey = Some(line.repeat(row.journey.div_ceil(line.len()))).into();
        }
        ledger
    }
}
