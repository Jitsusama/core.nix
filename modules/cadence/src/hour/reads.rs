//! What the hour read from disk, said in one line as it ends, so a run is
//! judged from its journal with no sampler beside it: on 18 December the
//! hour's 4,092 MiB in 21 s was found only by sampling each of its
//! programs by hand as it ran. Linux counts a process's reads in
//! `/proc/self/io`, and adds to them those of each program it ran and
//! waited for as it takes that program's end, so the one count holds the
//! hour's gits and journalctls with its own. What was read while each
//! main was read (`mains.rs`) is said beside it, since those walks were
//! the most of that hour, and what was read while the session logs were,
//! the most of what the program read itself.

use std::fs;
use std::sync::Mutex;

use super::mains::Read;

/// Where Linux counts what this process read.
const COUNTS: &str = "/proc/self/io";

/// What Linux counts a process to have read, in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Counts {
    /// What was fetched from disk for it.
    from_disk: u64,
    /// What it asked to read, whether or not memory already held it.
    asked: u64,
}

/// The counts in `text`, as `/proc/self/io` writes them, a name and a
/// number a line; none where either is missing.
fn counts(text: &str) -> Option<Counts> {
    let count = |name: &str| {
        text.lines().find_map(|line| {
            line.strip_prefix(name)?
                .strip_prefix(':')?
                .trim()
                .parse()
                .ok()
        })
    };
    Some(Counts {
        from_disk: count("read_bytes")?,
        asked: count("rchar")?,
    })
}

/// What Linux counts this process to have read so far, its ended
/// programs' reads among them; none where it doesn't say.
fn counted() -> Option<Counts> {
    // A kernel that doesn't count a process's reads, or keeps the file
    // from it, leaves the amount unsaid, which the hour's line says.
    let text = fs::read_to_string(COUNTS).ok()?;
    counts(&text)
}

/// What this process has read from disk so far, in bytes, its ended
/// programs' reads among them; none where Linux doesn't say.
pub fn from_disk() -> Option<u64> {
    Some(counted()?.from_disk)
}

/// One main's reads in this run: what its reader calls it, how many
/// times it was read, the most its reads did and what was read from disk
/// while they ran.
#[derive(Debug, PartialEq, Eq)]
struct Main {
    name: String,
    times: usize,
    most: String,
    weight: u8,
    from_disk: u64,
}

/// The mains read in this run, in the order first read.
static MAINS: Mutex<Vec<Main>> = Mutex::new(Vec::new());

/// How a main was `read`, in the line's words, and how much it weighs
/// against another read of the same main: the line says the heaviest.
fn how(read: &Read) -> (String, u8) {
    match read {
        Read::AsKept => ("as kept".to_owned(), 0),
        Read::On(1) => ("on by 1 commit".to_owned(), 1),
        Read::On(commits) => (format!("on by {commits} commits"), 1),
        Read::Whole => ("whole".to_owned(), 2),
        Read::Again(_) => ("whole again".to_owned(), 3),
    }
}

/// Notes that the main its reader calls `name` was read as `read`, the
/// process having read `before` from disk as the read began.
pub fn of_a_main(name: &str, read: &Read, before: Option<u64>) {
    let from_disk = from_disk()
        .zip(before)
        .map_or(0, |(after, before)| after.saturating_sub(before));
    // A lock another thread broke still holds the reads noted so far.
    let mut mains = MAINS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    note(&mut mains, name, read, from_disk);
}

/// Adds a read of the main called `name` to `mains`.
fn note(mains: &mut Vec<Main>, name: &str, read: &Read, from_disk: u64) {
    let (most, weight) = how(read);
    if let Some(main) = mains.iter_mut().find(|main| main.name == name) {
        main.times += 1;
        main.from_disk += from_disk;
        if weight > main.weight {
            (main.most, main.weight) = (most, weight);
        }
    } else {
        mains.push(Main {
            name: name.to_owned(),
            times: 1,
            most,
            weight,
            from_disk,
        });
    }
}

/// The other reads of this run the line names, each with what was read
/// from disk while it ran, in the order first read.
static OTHERS: Mutex<Vec<(String, u64)>> = Mutex::new(Vec::new());

/// Notes that the read the line calls `name` has ended, the process
/// having read `before` from disk as it began.
pub fn of(name: &str, before: Option<u64>) {
    let from_disk = from_disk()
        .zip(before)
        .map_or(0, |(after, before)| after.saturating_sub(before));
    // A lock another thread broke still holds the reads noted so far.
    let mut others = OTHERS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    add(&mut others, name, from_disk);
}

/// Adds `from_disk` to what `others` holds for the read called `name`.
fn add(others: &mut Vec<(String, u64)>, name: &str, from_disk: u64) {
    if let Some((_, so_far)) = others.iter_mut().find(|(known, _)| known == name) {
        *so_far += from_disk;
    } else {
        others.push((name.to_owned(), from_disk));
    }
}

/// The hour's line of what it read, for its journal as it ends.
#[must_use]
pub fn said() -> String {
    let mains = MAINS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let others = OTHERS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    line(counted(), &mains, &others)
}

/// `bytes` in MiB, to the tenth under it.
fn mib(bytes: u64) -> String {
    let tenths = bytes.saturating_mul(10) / (1 << 20);
    format!("{}.{}", tenths / 10, tenths % 10)
}

/// The line for `counts`, the `mains` read and the `others` it names,
/// opening with the words a reader of the journal finds it by.
fn line(counts: Option<Counts>, mains: &[Main], others: &[(String, u64)]) -> String {
    let mut line = match counts {
        Some(Counts { from_disk, asked }) => format!(
            "the hour read from disk {} MiB of the {} MiB it asked for (read_bytes {from_disk}, \
             rchar {asked}), the programs it ran among them",
            mib(from_disk),
            mib(asked),
        ),
        None => format!("the hour read from disk an amount {COUNTS} didn't say"),
    };
    let each: Vec<String> = mains
        .iter()
        .map(|main| {
            let times = match main.times {
                1 => String::new(),
                times => format!(" of {times} reads"),
            };
            format!(
                "{} {} MiB ({}{times})",
                main.name,
                mib(main.from_disk),
                main.most
            )
        })
        .collect();
    if !each.is_empty() {
        line.push_str("; while each main was read: ");
        line.push_str(&each.join(", "));
    }
    let each: Vec<String> = others
        .iter()
        .map(|(name, from_disk)| format!("{name} {} MiB", mib(*from_disk)))
        .collect();
    if !each.is_empty() {
        line.push_str("; while these were read: ");
        line.push_str(&each.join(", "));
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_counts_are_read_as_linux_writes_them() {
        let text = "rchar: 997123456\nwchar: 12\nsyscr: 9\nsyscw: 1\nread_bytes: 327574323\n\
                    write_bytes: 4096\ncancelled_write_bytes: 0\n";
        assert_eq!(
            counts(text),
            Some(Counts {
                from_disk: 327_574_323,
                asked: 997_123_456,
            }),
            "what was fetched from disk and what was asked for were read as one another"
        );
        assert_eq!(
            counts("rchar: 5\nwrite_bytes: 7\n"),
            None,
            "a count Linux didn't write was read from another's line"
        );
    }

    #[test]
    fn the_line_says_both_counts_and_each_main_by_its_heaviest_read() {
        let mut mains = Vec::new();
        note(&mut mains, "world", &Read::AsKept, 0);
        note(&mut mains, "world", &Read::On(213), 3 << 20);
        note(&mut mains, "world", &Read::AsKept, 1 << 19);
        note(
            &mut mains,
            "core",
            &Read::Again("why".to_owned()),
            150 << 20,
        );
        note(&mut mains, "harness", &Read::On(1), 0);
        let counts = Counts {
            from_disk: 327_574_323,
            asked: 997_123_456,
        };
        let mut others = Vec::new();
        add(&mut others, "the writer's logs", 12 << 20);
        add(&mut others, "the sessions' calls", 1 << 20);
        add(&mut others, "the writer's logs", 1 << 19);
        assert_eq!(
            line(Some(counts), &mains, &others),
            "the hour read from disk 312.3 MiB of the 950.9 MiB it asked for (read_bytes \
             327574323, rchar 997123456), the programs it ran among them; while each main was \
             read: world 3.5 MiB (on by 213 commits of 3 reads), core 150.0 MiB (whole again), \
             harness 0.0 MiB (on by 1 commit); while these were read: the writer's logs 12.5 \
             MiB, the sessions' calls 1.0 MiB"
        );
        assert_eq!(
            line(None, &[], &[]),
            "the hour read from disk an amount /proc/self/io didn't say",
            "an hour whose counts didn't read said a figure, or named a main it read none of"
        );
    }

    #[test]
    fn a_read_the_line_names_is_noted_as_it_ends() {
        let before = from_disk().expect("Linux counts this process's reads");
        of("a case's own read", Some(before));
        let others = OTHERS.lock().expect("the reads noted");
        assert!(
            others.iter().any(|(name, _)| name == "a case's own read"),
            "a read that ended wasn't noted for the hour's line: {others:?}"
        );
    }

    #[test]
    fn a_main_read_adds_what_was_read_from_disk_since_it_began() {
        let before = from_disk().expect("Linux counts this process's reads");
        of_a_main("a-case's-own", &Read::Whole, Some(before));
        let mains = MAINS.lock().expect("the mains noted");
        let noted = mains.iter().find(|main| main.name == "a-case's-own");
        assert_eq!(
            noted.map(|main| (main.times, main.most.as_str())),
            Some((1, "whole")),
            "a main read wasn't noted for the hour's line"
        );
    }
}
