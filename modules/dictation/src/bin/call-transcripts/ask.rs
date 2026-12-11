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
//! margin, and once the model's own size is free, which it makes room
//! for itself first (freed.rs); otherwise it ends with
//! `SHORT_OF_MEMORY`, for the daemon to try again later.

use std::io::{BufRead, Write};
use std::path::Path;
use std::time::{Duration, Instant};

use dictation::language::LanguageModel;
use dictation::openvino::Priority;
use serde_json::{Value, json};
use terminal_kit::{Exit, Failure};

use crate::freed::{self, Made, Memory, Unmade};

/// What this ends with when there's too little memory to load the model,
/// sysexits' temporary failure, so the daemon knows to wait and ask again.
pub const SHORT_OF_MEMORY: Exit = Exit::TryAgain;

/// The memory that must be available beyond the model's own size, in
/// bytes. A model on the GPU takes about its size on disk in system
/// memory that nothing can swap, and more as it reads; with less than
/// this available beside Gemma 4's 16 GB, the GPU's driver ran out
/// mid-run (2026-11-03).
const MARGIN: u64 = 10 << 30;

/// The memory that must be free, held by no cache, beyond the model's
/// own size before it loads, in bytes: a step of the room's making, so
/// the load ends with memory still free rather than at the kernel's
/// floor, where every program's allocations wait.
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
    /// There's too little memory free for it now.
    Short(String),
    /// Loading it failed.
    Failed(String),
}

/// The model in `dir`, on `SUMMARIZER_DEVICE` (the GPU unless it's set),
/// its compiled model kept in `SUMMARIZER_CACHE`, once there's room: the
/// model's size and a margin available, and then the model's size made
/// free.
///
/// # Errors
///
/// When there's too little memory free, or it fails to load.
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
    make_room(size, &mut freed::Kernel::here())?;
    let device = std::env::var("SUMMARIZER_DEVICE").unwrap_or_else(|_| "GPU".to_owned());
    let cache = std::env::var_os("SUMMARIZER_CACHE").map(std::path::PathBuf::from);
    LanguageModel::load(dir, &device, cache.as_deref(), Priority::Background)
        .map_err(Unloaded::Failed)
}

/// Makes the room a model of `size` bytes loads into, its size and
/// [`SPARE`] free, out of `memory`, and says in the journal what it
/// took.
fn make_room(size: u64, memory: &mut dyn Memory) -> Result<(), Unloaded> {
    let room = size + SPARE;
    let began = Instant::now();
    match freed::make(room, memory) {
        Ok(made) => {
            eprintln!(
                "call-transcripts: {}",
                room_made(room, &made, began.elapsed())
            );
            Ok(())
        }
        Err(Unmade::Short(why)) => Err(Unloaded::Short(why)),
        Err(Unmade::Failed(why)) => Err(Unloaded::Failed(why)),
    }
}

/// What the journal says of a room made: how many asks it took, how
/// long, and the memory free before and after, so what a load does to
/// the machine is read from the journal alone.
fn room_made(room: u64, made: &Made, took: Duration) -> String {
    format!(
        "the summarizer's room of {} MiB is free after {} asks of its group's idle cache in \
         {:.1} s, the memory free {} MiB before and {} MiB after",
        room >> 20,
        made.asks,
        took.as_secs_f64(),
        made.before >> 20,
        made.after >> 20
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
        assert_eq!(make_room(16 * GIB, &mut memory), Ok(()));
        assert_eq!(
            memory.asked,
            [freed::STEP],
            "a model as large as the memory free loads with a step to spare"
        );
        let mut memory = Stood::with(17 * GIB, 4 * GIB);
        assert_eq!(make_room(16 * GIB, &mut memory), Ok(()));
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
        };
        assert_eq!(
            room_made(17 * GIB, &made, Duration::from_millis(7240)),
            "the summarizer's room of 17408 MiB is free after 6 asks of its group's idle cache \
             in 7.2 s, the memory free 11264 MiB before and 17413 MiB after"
        );
    }

    #[test]
    fn room_that_cant_be_made_waits_and_a_kernel_that_wont_be_asked_fails() {
        let mut memory = Stood::with(GIB, GIB);
        assert!(
            matches!(make_room(16 * GIB, &mut memory), Err(Unloaded::Short(_))),
            "too little cache to make the room didn't end short of memory, to be tried again"
        );
        let mut memory = Stood::with(GIB, 40 * GIB);
        memory.refuses = Some(std::io::ErrorKind::PermissionDenied);
        assert!(
            matches!(make_room(16 * GIB, &mut memory), Err(Unloaded::Failed(_))),
            "an ask the kernel refused didn't fail, so it would be waited on for good"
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
