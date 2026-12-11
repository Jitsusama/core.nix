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
//! what the load then cost the machine. The asking takes time, a minute
//! at the most asks, so the memory available is read again after it:
//! a load starts only with the margin the gate passed it by, less a
//! step of the room's, so a figure that only wavers at the gate's edge
//! turns no summary back. One turned back there has asked for cache
//! and not loaded, which is weighed against a load begun with too
//! little beside it: that one fails, and a third failure is the
//! summary's last, where this one waits and finds the room it made
//! still free at its next try unless other programs took it.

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
    let device = std::env::var("SUMMARIZER_DEVICE").unwrap_or_else(|_| "GPU".to_owned());
    let cache = std::env::var_os("SUMMARIZER_CACHE").map(std::path::PathBuf::from);
    load_into(size, &mut freed::Kernel::here(), |_| {
        LanguageModel::load(dir, &device, cache.as_deref(), Priority::Background)
    })
}

/// What `load` gives of a model of `size` bytes, into `memory`: the
/// memory available weighed, the room made, the memory available
/// weighed again where cache was asked for, since that took time, and
/// then the load, with what it cost the machine said whether or not it
/// loaded: a load that fails is the one that went worst.
fn load_into<M: Memory, T>(
    size: u64,
    memory: &mut M,
    load: impl FnOnce(&mut M) -> Result<T, String>,
) -> Result<T, Unloaded> {
    let needed = size + MARGIN;
    enough(needed, memory, "")?;
    if make_room(size, memory) {
        enough_still(needed - SPARE, memory)?;
    }
    let before = memory.reclaimed();
    let began = Instant::now();
    let loaded = load(memory);
    eprintln!(
        "call-transcripts: {}",
        load_ended(&loaded, began.elapsed(), memory, before)
    );
    loaded.map_err(Unloaded::Failed)
}

/// What the journal says of a load that ended as `loaded` in `took`,
/// with the memory free and what reclaim has cost read from `memory`
/// after it, against what it had cost `before`.
fn load_ended<T>(
    loaded: &Result<T, String>,
    took: Duration,
    memory: &mut dyn Memory,
    before: Result<Reclaimed, String>,
) -> String {
    let free = memory.free();
    load_said(loaded.is_ok(), took, free, before, memory.reclaimed())
}

/// Whether `needed` bytes are available in `memory`, said as short
/// with `when` it was read where they aren't.
fn enough(needed: u64, memory: &mut dyn Memory, when: &str) -> Result<(), Unloaded> {
    let available = memory.available().map_err(Unloaded::Failed)?;
    if available < needed {
        return Err(Unloaded::Short(format!(
            "the summarizer waits for {} GB available, and {} GB is{when}",
            needed >> 30,
            available >> 30
        )));
    }
    Ok(())
}

/// Whether `needed` bytes are available in `memory` still, after the
/// room's asks: a step less than the gate asked for, since the figure
/// moves by less between two reads with nothing changed. A kernel that
/// passed the gate and can't be read again keeps no summary from its
/// load: the first read stands.
fn enough_still(needed: u64, memory: &mut dyn Memory) -> Result<(), Unloaded> {
    match enough(needed, memory, " after its room's asks") {
        Err(Unloaded::Failed(why)) => {
            eprintln!(
                "call-transcripts: the summarizer loads on the memory available before its \
                 room's asks, not read again after them: {why}"
            );
            Ok(())
        }
        read => read,
    }
}

/// Makes what can be of the room a model of `size` bytes loads into,
/// its size and [`SPARE`] free, out of `memory`, and says in the journal
/// as it begins and what it came to, so a room the daemon cut short
/// shows too. The model loads after it either way; whether the kernel
/// took an ask, which is what takes time, is given back.
fn make_room(size: u64, memory: &mut dyn Memory) -> bool {
    let room = size + SPARE;
    let before = match memory.free() {
        Ok(before) => before,
        Err(why) => {
            eprintln!("call-transcripts: {}", room_unmade(room, &why));
            return false;
        }
    };
    if before >= room {
        eprintln!("call-transcripts: {}", room_free(room, before));
        return false;
    }
    eprintln!("call-transcripts: {}", room_begun(room, before));
    let began = Instant::now();
    let made = freed::make(room, before, memory);
    eprintln!(
        "call-transcripts: {}",
        room_said(room, &made, began.elapsed())
    );
    made.asks > 0
}

const fn mib(bytes: u64) -> u64 {
    bytes >> 20
}

/// What the journal says of a room nothing is known of.
fn room_unmade(room: u64, why: &str) -> String {
    format!(
        "the summarizer loads with its room of {} MiB unmade: {why}",
        mib(room)
    )
}

/// What the journal says of a room that needs no making.
fn room_free(room: u64, free: u64) -> String {
    format!(
        "the summarizer's room of {} MiB is free already, the memory free {} MiB",
        mib(room),
        mib(free)
    )
}

/// What the journal says as a room's making begins.
fn room_begun(room: u64, free: u64) -> String {
    format!(
        "the summarizer makes its room of {} MiB, the memory free {} MiB",
        mib(room),
        mib(free)
    )
}

/// What the journal says of a room once made: how many asks it took
/// and how many groups met one, the idle cache above the floors that
/// the first was weighed by, how long it took, and the memory free
/// before and after; where it was left short, by how much and why; and
/// each group that was asked no more, with why. With the line a load
/// ends in, what a summary does to the machine is read from the
/// journal alone.
fn room_said(room: u64, made: &Made, took: Duration) -> String {
    let took = took.as_secs_f64();
    let asks = format!(
        "{} asks, which {} groups met{}, in {took:.1} s",
        made.asks,
        made.gave,
        made.idle.map_or_else(String::new, |idle| format!(
            ", of the {} MiB of idle cache above the floors",
            mib(idle)
        ))
    );
    let room = match &made.short {
        None => format!(
            "the summarizer's room of {} MiB is free after {asks}, the memory free {} MiB \
             before and {} MiB after",
            mib(room),
            mib(made.before),
            mib(made.after)
        ),
        Some(why) => format!(
            "the summarizer loads with {} MiB of its room of {} MiB free after {asks}, the \
             memory free {} MiB before, {why}",
            mib(made.after),
            mib(room),
            mib(made.before)
        ),
    };
    made.out.iter().fold(room, |said, why| {
        format!("{said}; {why}, so it was asked no more")
    })
}

/// What the journal says once the model is loaded, or has failed to
/// load: how long that took, the memory then free, and what reclaim
/// cost every program on the machine across it, the allocations that
/// waited in it and the pages direct reclaim scanned, which is how a
/// room that didn't hold shows.
fn load_said(
    loaded: bool,
    took: Duration,
    free: Result<u64, String>,
    before: Result<Reclaimed, String>,
    after: Result<Reclaimed, String>,
) -> String {
    let free = free.map_or_else(
        |why| format!("not read ({why})"),
        |free| format!("{} MiB", mib(free)),
    );
    let cost = match (before, after) {
        (Ok(before), Ok(after)) => format!(
            "{} allocations having waited in reclaim and {} pages been scanned by direct \
             reclaim across it",
            after.stalls.saturating_sub(before.stalls),
            after.scanned.saturating_sub(before.scanned)
        ),
        (Err(why), _) | (_, Err(why)) => format!("what reclaim cost across it not read ({why})"),
    };
    let loaded = if loaded {
        "the summarizer loaded in"
    } else {
        "the summarizer's load failed after"
    };
    format!(
        "{loaded} {:.1} s, the memory free {free} after, {cost}",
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::freed::stand_in::{GIB, Stood};

    /// What loading a model of 16 GiB into `memory` gives, the load
    /// itself ending as `ends`, and what was done with the memory in
    /// order.
    fn loaded_into(
        memory: &mut Stood,
        ends: Result<&'static str, String>,
    ) -> (Result<&'static str, Unloaded>, Vec<&'static str>) {
        let loaded = load_into(16 * GIB, memory, |memory| {
            memory.did.push("load");
            ends
        });
        (loaded, memory.did.clone())
    }

    #[test]
    fn a_model_loads_once_enough_is_available_its_room_made_and_enough_available_still() {
        let mut memory = Stood::with(15 * GIB, 4 * GIB);
        let (loaded, did) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(loaded, Ok("the model"));
        assert_eq!(
            did,
            [
                "available",
                "ask",
                "ask",
                "available",
                "reclaimed",
                "load",
                "reclaimed"
            ],
            "the room wasn't made between the gate and the load, or the load's cost was \
             counted from before the room's own asks"
        );
        assert_eq!(
            memory.asked,
            [freed::STEP; 2],
            "a model loads into its size and a step to spare, made free"
        );
    }

    #[test]
    fn a_summary_turned_back_after_its_asks_finds_its_room_free_at_the_next_try() {
        let mut memory = Stood::with(15 * GIB, 4 * GIB);
        memory.available = vec![26 * GIB, 25 * GIB - 1, 26 * GIB];
        let (first, _) = loaded_into(&mut memory, Ok("the model"));
        assert!(
            matches!(first, Err(Unloaded::Short(_))),
            "the first try loaded with too little available: {first:?}"
        );
        let (second, did) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(second, Ok("the model"));
        assert_eq!(
            did,
            [
                "available",
                "ask",
                "ask",
                "available",
                "available",
                "reclaimed",
                "load",
                "reclaimed"
            ],
            "the second try asked again for a room the first had made"
        );
    }

    #[test]
    fn a_room_free_already_is_asked_for_nothing_and_the_gate_read_once() {
        let mut memory = Stood::with(17 * GIB, 4 * GIB);
        let (loaded, did) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(loaded, Ok("the model"));
        assert_eq!(did, ["available", "reclaimed", "load", "reclaimed"]);
    }

    #[test]
    fn too_little_available_waits_and_asks_for_no_cache() {
        let mut memory = Stood::with(15 * GIB, 4 * GIB);
        memory.available = vec![26 * GIB - 1];
        let (loaded, did) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(
            loaded,
            Err(Unloaded::Short(
                "the summarizer waits for 26 GB available, and 25 GB is".to_owned()
            ))
        );
        assert_eq!(
            did,
            ["available"],
            "a summary that waits, to be tried again every five minutes, took cache each time"
        );
    }

    #[test]
    fn memory_taken_while_the_room_was_made_waits_as_the_gate_would_have() {
        let mut memory = Stood::with(15 * GIB, 4 * GIB);
        memory.available = vec![26 * GIB, 25 * GIB - 1];
        let (loaded, did) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(
            loaded,
            Err(Unloaded::Short(
                "the summarizer waits for 25 GB available, and 24 GB is after its room's asks"
                    .to_owned()
            )),
            "a load began with gibibytes less beside it than the margin, the room's asks \
             having taken the time in which they went"
        );
        assert_eq!(did, ["available", "ask", "ask", "available"]);
        let mut memory = Stood::with(15 * GIB, 4 * GIB);
        memory.available = vec![26 * GIB, 25 * GIB];
        let (loaded, _) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(
            loaded,
            Ok("the model"),
            "a figure that wavered at the gate's edge turned back a summary the gate passed"
        );
    }

    #[test]
    fn what_a_load_cost_is_read_after_it_against_what_was_read_before() {
        let mut memory = Stood::with(17 * GIB, 4 * GIB);
        memory.cost = Reclaimed {
            stalls: 100,
            scanned: 5000,
        };
        let before = memory.reclaimed();
        memory.cost = Reclaimed {
            stalls: 140,
            scanned: 14000,
        };
        memory.free = 3 * GIB;
        let failed: Result<(), String> = Err("CL_OUT_OF_RESOURCES".to_owned());
        assert_eq!(
            load_ended(&failed, Duration::from_secs(31), &mut memory, before),
            "the summarizer's load failed after 31.0 s, the memory free 3072 MiB after, 40 \
             allocations having waited in reclaim and 9000 pages been scanned by direct \
             reclaim across it"
        );
        let before = memory.reclaimed();
        assert!(
            load_ended(&Ok(()), Duration::from_secs(31), &mut memory, before)
                .starts_with("the summarizer loaded in 31.0 s, "),
            "a load that ended well is said as one that failed"
        );
    }

    #[test]
    fn memory_available_that_cant_be_read_again_after_the_asks_keeps_no_model_from_loading() {
        let mut memory = Stood::with(15 * GIB, 4 * GIB);
        memory.unread_available = Some((1, "reading /proc/meminfo: gone".to_owned()));
        let (loaded, did) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(
            loaded,
            Ok("the model"),
            "a summary the gate passed failed on a second read the gate never made before"
        );
        assert_eq!(did.last(), Some(&"reclaimed"));
        let mut memory = Stood::with(15 * GIB, 4 * GIB);
        memory.unread_available = Some((0, "reading /proc/meminfo: gone".to_owned()));
        let (loaded, did) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(
            loaded,
            Err(Unloaded::Failed("reading /proc/meminfo: gone".to_owned())),
            "a gate that can't be read let a model load"
        );
        assert_eq!(did, ["available"]);
    }

    #[test]
    fn a_load_that_fails_says_so_after_what_it_cost_is_read() {
        let mut memory = Stood::with(17 * GIB, 4 * GIB);
        let (loaded, did) = loaded_into(&mut memory, Err("CL_OUT_OF_RESOURCES".to_owned()));
        assert_eq!(
            loaded,
            Err(Unloaded::Failed("CL_OUT_OF_RESOURCES".to_owned()))
        );
        assert_eq!(
            did.last(),
            Some(&"reclaimed"),
            "what the load that went worst cost the machine was left unread"
        );
    }

    #[test]
    fn a_room_that_cant_be_known_or_made_keeps_no_model_from_loading() {
        let mut memory = Stood::with(15 * GIB, 4 * GIB);
        memory.unread_free = Some((0, "reading /proc/meminfo: gone".to_owned()));
        let (loaded, did) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(loaded, Ok("the model"));
        assert_eq!(did, ["available", "reclaimed", "load", "reclaimed"]);
        let mut memory = Stood::with(15 * GIB, 4 * GIB);
        memory.refuses = Some(std::io::ErrorKind::PermissionDenied);
        let (loaded, did) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(loaded, Ok("the model"));
        assert_eq!(
            did,
            ["available", "ask", "reclaimed", "load", "reclaimed"],
            "an ask the kernel refused, which took no time, had the gate read again"
        );
    }

    #[test]
    fn the_journal_says_a_room_as_its_making_begins_or_why_it_doesnt() {
        assert_eq!(
            room_begun(17 * GIB, GIB),
            "the summarizer makes its room of 17408 MiB, the memory free 1024 MiB"
        );
        assert_eq!(
            room_free(17 * GIB, 18 * GIB),
            "the summarizer's room of 17408 MiB is free already, the memory free 18432 MiB"
        );
        assert_eq!(
            room_unmade(17 * GIB, "reading /proc/meminfo: gone"),
            "the summarizer loads with its room of 17408 MiB unmade: reading /proc/meminfo: gone"
        );
    }

    #[test]
    fn the_journal_says_what_a_room_took() {
        let made = Made {
            asks: 6,
            given: 6 * GIB,
            gave: 2,
            idle: Some(9 * GIB),
            before: 11 * GIB,
            after: 17 * GIB + (5 << 20),
            short: None,
            out: vec![
                "agents.slice's floor was taken from across an ask of it".to_owned(),
                "jobs.slice gave less than it was asked for".to_owned(),
            ],
        };
        assert_eq!(
            room_said(17 * GIB, &made, Duration::from_millis(7240)),
            "the summarizer's room of 17408 MiB is free after 6 asks, which 2 groups met, of \
             the 9216 MiB of idle cache above the floors, in 7.2 s, the memory free 11264 MiB \
             before and 17413 MiB after; agents.slice's floor was taken from across an ask \
             of it, so it was asked no more; jobs.slice gave less than it was asked for, so \
             it was asked no more"
        );
    }

    #[test]
    fn the_journal_says_how_short_a_room_was_left_and_why() {
        let mut made = Made {
            asks: 9,
            given: 9 * GIB,
            gave: 3,
            idle: Some(9 * GIB + GIB / 2),
            before: GIB,
            after: 10 * GIB,
            short: Some("no group being left to ask for idle cache".to_owned()),
            out: Vec::new(),
        };
        assert_eq!(
            room_said(17 * GIB, &made, Duration::from_millis(9940)),
            "the summarizer loads with 10240 MiB of its room of 17408 MiB free after 9 asks, \
             which 3 groups met, of the 9728 MiB of idle cache above the floors, in 9.9 s, \
             the memory free 1024 MiB before, no group being left to ask for idle cache"
        );
        made.asks = 0;
        made.gave = 0;
        made.idle = None;
        made.after = GIB;
        made.short = Some("its groups' idle cache not to be read: no group".to_owned());
        assert_eq!(
            room_said(17 * GIB, &made, Duration::ZERO),
            "the summarizer loads with 1024 MiB of its room of 17408 MiB free after 0 asks, \
             which 0 groups met, in 0.0 s, the memory free 1024 MiB before, its groups' idle \
             cache not to be read: no group"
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
            load_said(
                true,
                Duration::from_millis(48_040),
                Ok(2 * GIB),
                Ok(before),
                Ok(after)
            ),
            "the summarizer loaded in 48.0 s, the memory free 2048 MiB after, 19686 allocations \
             having waited in reclaim and 1108491 pages been scanned by direct reclaim across \
             it"
        );
        assert_eq!(
            load_said(
                false,
                Duration::from_secs(48),
                Err("/proc/meminfo says no MemFree".to_owned()),
                Ok(before),
                Err("reading /proc/vmstat: gone".to_owned())
            ),
            "the summarizer's load failed after 48.0 s, the memory free not read \
             (/proc/meminfo says no MemFree) after, what reclaim cost across it not read \
             (reading /proc/vmstat: gone)"
        );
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
