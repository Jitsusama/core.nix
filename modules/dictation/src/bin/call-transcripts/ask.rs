//! The summarizer's language model, loaded in a process of its own that
//! answers prompts until it's told no more, so the daemon can stop it at
//! once, mid-answer, when a call starts or the laptop sleeps, and so its
//! leaving frees every buffer the GPU held, which no cgroup is charged
//! for. A failure in OpenVINO, as when the GPU runs out of memory
//! (`CL_OUT_OF_RESOURCES`), ends this process, never the daemon.
//!
//! It reads a prompt a line, as JSON, `{"prompt": ..., "tokens": n}`,
//! and answers each with a line, `{"answer": ...}`, until its input ends.
//! It loads only when the memory available covers the model with a
//! margin, and otherwise ends with `SHORT_OF_MEMORY`, for the daemon to
//! try again later. Before it loads it makes what it can of the model's
//! own size free (freed.rs), and the journal says what that took and
//! what the load then cost the machine.

use std::io::{BufRead, Write};
use std::path::Path;
use std::time::{Duration, Instant};

use dictation::language::LanguageModel;
use dictation::openvino::Priority;
use serde_json::{Value, json};
use terminal_kit::{Exit, Failure};

use crate::freed::{self, Made, Memory, Reclaimed};

/// What this ends with when there's too little memory to load the model,
/// sysexits' temporary failure, so the daemon knows to wait and ask again.
pub const SHORT_OF_MEMORY: Exit = Exit::TryAgain;

/// The memory that must be available beyond the model's own size, in
/// bytes. A model on the GPU takes about its size on disk in system
/// memory that nothing can swap, and more as it reads; with less than
/// this available beside Gemma 4's 16 GB, the GPU's driver ran out
/// mid-run (2026-11-03).
const MARGIN: u64 = 10 << 30;

/// The memory made free, held by no cache, beyond the model's own size
/// before it loads, in bytes: a step of the room's making, so the load
/// ends with memory still free rather than at the kernel's floor, where
/// every program's allocations wait.
const SPARE: u64 = freed::STEP;

/// Answers prompts with the model in `dir`, as the module's comment says.
///
/// # Errors
///
/// `SHORT_OF_MEMORY` when there's too little memory to load the model,
/// and failed when it doesn't load, a prompt isn't JSON or the model
/// fails to answer.
pub fn serve(dir: &Path) -> Result<(), Failure> {
    let mut model = load(dir).map_err(|unloaded| match unloaded {
        Unloaded::Short(why) => Failure::new(SHORT_OF_MEMORY, why),
        Unloaded::Failed(why) => {
            Failure::new(Exit::Failed, format!("the summarizer didn't load: {why}"))
        }
    })?;
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        let asked: Value = match serde_json::from_str(&line) {
            Ok(asked) => asked,
            Err(why) => {
                return Err(Failure::new(
                    Exit::Failed,
                    format!("a prompt isn't JSON: {why}"),
                ));
            }
        };
        let prompt = asked["prompt"].as_str().unwrap_or_default();
        let tokens = asked["tokens"]
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or(1);
        match model.answer(prompt, tokens) {
            Ok(answer) => {
                let said = writeln!(out, "{}", json!({ "answer": answer }));
                if said.and_then(|()| out.flush()).is_err() {
                    break;
                }
            }
            Err(why) => {
                return Err(Failure::new(
                    Exit::Failed,
                    format!("the summarizer failed to answer: {why}"),
                ));
            }
        }
    }
    Ok(())
}

/// Why the model wasn't loaded.
#[derive(Debug, PartialEq, Eq)]
pub enum Unloaded {
    /// There's too little memory available for it now.
    Short(String),
    /// Loading it failed.
    Failed(String),
}

/// The model in `dir`, on `SUMMARIZER_DEVICE` (the GPU unless it's set),
/// its compiled model kept in `SUMMARIZER_CACHE`, once the model's size
/// and a margin are available, and with what can be of the model's size
/// made free first.
///
/// # Errors
///
/// When there's too little memory available, or it fails to load.
pub fn load(dir: &Path) -> Result<LanguageModel, Unloaded> {
    let size = size_of(dir).map_err(Unloaded::Failed)?;
    let needed = size + MARGIN;
    let meminfo = std::fs::read_to_string("/proc/meminfo")
        .map_err(|why| Unloaded::Failed(format!("reading /proc/meminfo: {why}")))?;
    let available = available(&meminfo).unwrap_or(0);
    if available < needed {
        return Err(Unloaded::Short(format!(
            "the summarizer waits for {} GB available, and {} GB is",
            needed >> 30,
            available >> 30
        )));
    }
    let mut kernel = freed::Kernel::here();
    make_room(size, &mut kernel);
    let device = std::env::var("SUMMARIZER_DEVICE").unwrap_or_else(|_| "GPU".to_owned());
    let cache = std::env::var_os("SUMMARIZER_CACHE").map(std::path::PathBuf::from);
    let before = kernel.reclaimed();
    let began = Instant::now();
    let model = LanguageModel::load(dir, &device, cache.as_deref(), Priority::Background)
        .map_err(Unloaded::Failed)?;
    eprintln!(
        "call-transcripts: {}",
        loaded(began.elapsed(), kernel.free(), before, kernel.reclaimed())
    );
    Ok(model)
}

/// Makes what can be of the room a model of `size` bytes loads into,
/// its size and [`SPARE`] free, out of `memory`, and says in the journal
/// what that came to. The model loads after it either way.
fn make_room(size: u64, memory: &mut dyn Memory) {
    let room = size + SPARE;
    let began = Instant::now();
    let made = freed::make(room, memory);
    eprintln!(
        "call-transcripts: {}",
        room_said(room, made, began.elapsed())
    );
}

/// What the journal says of a room: how many asks it took, how long,
/// and the memory free before and after; where it was left short, by
/// how much and why; and where nothing is known of it, why. With the
/// line a load ends in, what a summary does to the machine is read
/// from the journal alone.
fn room_said(room: u64, made: Result<Made, String>, took: Duration) -> String {
    let mib = |bytes: u64| bytes >> 20;
    let took = took.as_secs_f64();
    match made {
        Ok(Made {
            asks,
            before,
            after,
            short: None,
        }) => format!(
            "the summarizer's room of {} MiB is free after {asks} asks of its group's idle \
             cache in {took:.1} s, the memory free {} MiB before and {} MiB after",
            mib(room),
            mib(before),
            mib(after)
        ),
        Ok(Made {
            asks,
            before,
            after,
            short: Some(why),
        }) => format!(
            "the summarizer loads with {} MiB of its room of {} MiB free after {asks} asks of \
             its group's idle cache in {took:.1} s, the memory free {} MiB before, {why}",
            mib(after),
            mib(room),
            mib(before)
        ),
        Err(why) => format!(
            "the summarizer loads with its room of {} MiB unmade: {why}",
            mib(room)
        ),
    }
}

/// What the journal says once the model is loaded: how long the load
/// took, the memory then free, and what reclaim cost every program on
/// the machine across it, the allocations that waited in it and the
/// pages scanned for them, which is how a room that didn't hold shows.
fn loaded(
    took: Duration,
    free: Result<u64, String>,
    before: Result<Reclaimed, String>,
    after: Result<Reclaimed, String>,
) -> String {
    let free = free.map_or_else(
        |why| format!("not read ({why})"),
        |free| format!("{} MiB", free >> 20),
    );
    let cost = match (before, after) {
        (Ok(before), Ok(after)) => format!(
            "{} allocations having waited in reclaim and {} pages been scanned for them \
             across it",
            after.stalls.saturating_sub(before.stalls),
            after.scanned.saturating_sub(before.scanned)
        ),
        (Err(why), _) | (_, Err(why)) => format!("what reclaim cost across it not read ({why})"),
    };
    format!(
        "the summarizer loaded in {:.1} s, the memory free {free} after, {cost}",
        took.as_secs_f64()
    )
}

/// The bytes of the files in `dir`, which a linkFarm holds as links.
fn size_of(dir: &Path) -> Result<u64, String> {
    let read = |why: std::io::Error| format!("reading {}: {why}", dir.display());
    let mut size = 0;
    for entry in std::fs::read_dir(dir).map_err(read)? {
        size += std::fs::metadata(entry.map_err(read)?.path())
            .map_err(read)?
            .len();
    }
    Ok(size)
}

/// The memory the kernel says a new program could have, in bytes, idle
/// cache it would have to give up first among it.
fn available(meminfo: &str) -> Option<u64> {
    freed::said(meminfo, "MemAvailable:")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::freed::stand_in::{GIB, Stood};

    #[test]
    fn the_memory_available_is_read_in_bytes() {
        let meminfo = "MemTotal:       65536000 kB\nMemFree:         1000 kB\n\
                       MemAvailable:   27262976 kB\n";
        assert_eq!(available(meminfo), Some(26 << 30));
    }

    #[test]
    fn a_models_room_is_its_size_and_a_step_more_made_free() {
        let mut memory = Stood::with(16 * GIB, 4 * GIB);
        make_room(16 * GIB, &mut memory);
        assert_eq!(
            memory.asked,
            [freed::STEP],
            "a model as large as the memory free loads with a step to spare"
        );
        let mut memory = Stood::with(17 * GIB, 4 * GIB);
        make_room(16 * GIB, &mut memory);
        assert!(
            memory.asked.is_empty(),
            "cache was asked for with the room free: {:?}",
            memory.asked
        );
    }

    #[test]
    fn the_journal_says_what_a_room_took() {
        let made = Made {
            asks: 6,
            before: 11 * GIB,
            after: 17 * GIB + (5 << 20),
            short: None,
        };
        assert_eq!(
            room_said(17 * GIB, Ok(made), Duration::from_millis(7240)),
            "the summarizer's room of 17408 MiB is free after 6 asks of its group's idle cache \
             in 7.2 s, the memory free 11264 MiB before and 17413 MiB after"
        );
    }

    #[test]
    fn the_journal_says_how_short_a_room_was_left_and_why() {
        let made = Made {
            asks: 9,
            before: GIB,
            after: 10 * GIB,
            short: Some("its group having given the idle cache it could".to_owned()),
        };
        assert_eq!(
            room_said(17 * GIB, Ok(made), Duration::from_millis(9950)),
            "the summarizer loads with 10240 MiB of its room of 17408 MiB free after 9 asks of \
             its group's idle cache in 9.9 s, the memory free 1024 MiB before, its group \
             having given the idle cache it could"
        );
        assert_eq!(
            room_said(
                17 * GIB,
                Err("reading /proc/meminfo: gone".to_owned()),
                Duration::ZERO
            ),
            "the summarizer loads with its room of 17408 MiB unmade: reading /proc/meminfo: gone"
        );
    }

    #[test]
    fn the_journal_says_what_a_load_cost_the_machine() {
        let before = Reclaimed {
            stalls: 24_568,
            scanned: 5_000_000,
        };
        let after = Reclaimed {
            stalls: 44_254,
            scanned: 6_108_491,
        };
        assert_eq!(
            loaded(
                Duration::from_millis(48_040),
                Ok(2 * GIB),
                Ok(before),
                Ok(after)
            ),
            "the summarizer loaded in 48.0 s, the memory free 2048 MiB after, 19686 allocations \
             having waited in reclaim and 1108491 pages been scanned for them across it"
        );
        assert_eq!(
            loaded(
                Duration::from_secs(48),
                Err("/proc/meminfo says no MemFree".to_owned()),
                Ok(before),
                Err("reading /proc/vmstat: gone".to_owned())
            ),
            "the summarizer loaded in 48.0 s, the memory free not read (/proc/meminfo says no \
             MemFree) after, what reclaim cost across it not read (reading /proc/vmstat: gone)"
        );
    }

    #[test]
    fn memory_not_said_is_none() {
        assert_eq!(available("MemTotal: 1 kB\n"), None);
    }

    #[test]
    fn a_models_size_is_its_files_through_their_links() {
        let dir = tempfile::tempdir().unwrap();
        let files = tempfile::tempdir().unwrap();
        std::fs::write(files.path().join("weights"), [0u8; 300]).unwrap();
        std::os::unix::fs::symlink(files.path().join("weights"), dir.path().join("weights"))
            .unwrap();
        std::fs::write(dir.path().join("config"), [0u8; 12]).unwrap();
        assert_eq!(size_of(dir.path()), Ok(312));
    }
}
