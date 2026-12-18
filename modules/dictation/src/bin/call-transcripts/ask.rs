//! The summarizer's language model, loaded in a process of its own that
//! answers prompts until it's told no more, so the daemon can stop it at
//! once, mid-answer, when a call starts or the laptop sleeps, and so its
//! leaving frees every buffer the GPU held, which no cgroup is charged
//! for. A failure in OpenVINO, as when the GPU runs out of memory
//! (`CL_OUT_OF_RESOURCES`), ends this process, never the daemon, and
//! by abort, so it's told first to leave no core (dumps.rs).
//!
//! It reads a prompt a line, as JSON, `{"prompt": ..., "tokens": n}`,
//! and answers each with a line, `{"answer": ...}`, until its input ends.
//! It loads only when the memory available covers the model with a
//! margin, and otherwise ends with `SHORT_OF_MEMORY`, for the daemon to
//! try again later. Before it loads it makes the model's own size and
//! a step to spare free (freed.rs), and the journal says what that took
//! and what the load then cost the machine. The asking takes time, a
//! minute at the most asks, so the memory available is read again after
//! it: a load starts only with the margin the gate passed it by, and
//! with no less, since the driver ran out with less.
//!
//! It loads only into room it has measured: the model's own size free,
//! held by no program and no cache, after the asks. The memory
//! available counts cache the floors keep for what Joel is using, so on
//! a full machine the gate passed, the asks made half the room, and the
//! model loaded all the same, as it was first built to: the driver took
//! the rest from every other program down to the kernel's floor, his
//! desktop stalled, and the answer then failed for want of memory,
//! twice of two (2026-12-15, a room of 7967 and of 13104 MiB where
//! 15650 was wanted). The loads measured before it put the line between
//! 13897 MiB free, where the kernel's Normal zone fell to 259 MiB, and
//! 15347, where it kept 3687; nothing is measured between, so the
//! model's size is a first figure. A load past both gates across which
//! many allocations still wait is the sign to ask for the whole room.
//!
//! So a room the asks couldn't reach is asked for nothing: where the
//! memory free and the idle cache above the floors together come to
//! less than the model, it ends with `SHORT_OF_MEMORY` having cost
//! nothing, to be looked at again in minutes. Where the asks were
//! taken and the room is still short, it ends with `ASKS_SPENT`, and
//! the daemon waits much longer before the next round: a round that
//! falls short has still taken the cache of everything in the
//! background, read back from the disk for nothing. The idle figure
//! can read low: it said 2088 MiB where the asks then gave 8133, so a
//! summary may wait that the asks might have made room for, which is
//! the cost of a wait that takes nothing. The load itself runs under
//! the bar its group is held to, which is lifted if the load outlasts
//! what the bar was measured over (load/bar.rs), and the cache its
//! reads leave of the model's own files is let go as it reads
//! (load/cached.rs).
//!
//! And no room is begun while the memory free is under the least the
//! machine names (`SUMMARIZER_LEAST_FREE`, in MiB, which
//! modules/call-transcripts gives from its one setting): the making is
//! turned back short, having asked for nothing, and looked at again in
//! minutes. Of four makings by hand up to 17 December 2026, the one
//! begun with 630 MiB free stalled Joel's programs 17,704 millionths
//! of a second, with 682 MiB 181,927 in one stretch, with 1340 MiB
//! 1473 and with 1707 MiB 397. Why isn't known: the memory free
//! changes what is asked by one step in seven, and the two that
//! stalled him differ tenfold. So the figure keeps a making from a
//! machine that is tight and explains nothing, and what it costs is a
//! summary that waits until a look finds that much free. A summary
//! still owed hours after its call, every look turned back for it, is
//! the sign to weigh the figure again.
//!
//! And the idle cache is counted on for no more than the share the
//! machine names (`SUMMARIZER_IDLE_COUNTED`, in hundredths, from the
//! same module): a room is begun only where the memory free and that
//! share of the idle cache come to the model. On 17 December 2026 a
//! making begun with 1395 MiB free and 5761 MiB idle, 7156 where the
//! model takes 6234, spent its asks 74 MiB short, loaded nothing,
//! wrote 316 MiB to the swap and stalled Joel's programs 11,584
//! millionths of a second: it could only have loaded had the groups
//! given nearly all they were counted to hold. At four fifths it
//! would have asked for nothing. The share is fitted to that one
//! making and is no measure of what the asks free: of the other four
//! whose lines are kept, the memory free rose by 98, 92, 80 and (the
//! room made whole) 75 hundredths of the idle cache counted. So it's
//! a margin, wrong if makings it turns back would have loaded and
//! cost him little, which only a making by hand told a larger share
//! can show, since one turned back never runs.
//!
//! And no room is begun where the memory free and the file cache the
//! whole machine ranks inactive come to less than the machine names
//! (`SUMMARIZER_LOAD_COVERED`, in MiB, from the same module): the
//! most the load is taken to draw, the model's size in memory no
//! group is charged for and the 2 GiB of its own file that its group
//! may hold under its bar (modules/call-transcripts' barred.nix). On
//! 17 December 2026 a making by hand begun with 2361 MiB free, where
//! 3960 MiB of file cache stood inactive in the machine, had its
//! room made whole by five asks, 7522 MiB free, and its load then
//! took the memory free to 640 MiB and the kernel's Normal zone to
//! 67, three over its least, and stalled Joel's programs 66,234
//! millionths of a second; one begun that day with 1991 MiB free
//! and 8896 inactive loaded and stalled them 1101. The least free
//! and the share both let the first begin. So this is a guard until
//! the load lets its own file's pages go as it reads, after which a
//! load draws the model alone and this turns makings back for
//! nothing: it's derived from what a load may draw and read on that
//! one making, and of the five loads begun at or over the least
//! free it turns back the one that stalled him and, wrongly, one
//! that loaded and stalled him 1473 (1340 MiB free and 5606
//! inactive). It's weighed once, as a making begins, and not again
//! once the machine has made the room: the asks turn inactive cache
//! into memory free, and the two together then say nothing new.
//!
//! On a machine that has root make the room (room.rs, named here by
//! `SUMMARIZER_ROOM`, its socket), that is asked first, since the
//! account's own groups hold too little on a full laptop however they
//! are asked. How it ended is taken as the asks' own ending would be:
//! short or spent turns the load back, and made goes on to the gates
//! above, which read the memory themselves. Root's word is never the
//! load's leave. Where it can't be asked, the account's groups are.
//!
//! Long because more than half of it is its cases, each pinning one
//! way a load is gated, begun or turned back, or one line the journal
//! says of it.

use std::io::{BufRead, Write};
use std::path::Path;
use std::time::{Duration, Instant};

use dictation::language::LanguageModel;
use dictation::openvino::Priority;
use serde_json::{Value, json};
use terminal_kit::{Exit, Failure};

use crate::dumps;
use crate::freed::{self, Made, Memory, Reclaimed};
use crate::load::{bar, cached};
use crate::room::{self, Rooted};

/// What this ends with when there's too little memory to load the model,
/// sysexits' temporary failure, so the daemon knows to wait and ask again.
pub const SHORT_OF_MEMORY: Exit = Exit::TryAgain;

/// What this ends with when the kernel took its room's asks and there's
/// still too little memory to load the model, sysexits' service
/// unavailable, so the daemon knows a round of asks was spent on it and
/// waits longer before the next.
pub const ASKS_SPENT: Exit = Exit::Unavailable;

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
pub(crate) const SPARE: u64 = freed::STEP;

/// Answers prompts with the model in `dir`, as the module's comment says.
///
/// # Errors
///
/// `SHORT_OF_MEMORY` when there's too little memory to load the model,
/// `ASKS_SPENT` when there still is after its room's asks, and failed
/// when it doesn't load, a prompt isn't JSON or the model fails to
/// answer.
pub fn serve(dir: &Path) -> Result<(), Failure> {
    let mut model = load(dir).map_err(ends_as)?;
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

/// What a model `unloaded` ends this with: the two waits for memory
/// each by a code of its own, which is all the daemon tells them by, and
/// anything else as failed.
fn ends_as(unloaded: Unloaded) -> Failure {
    match unloaded {
        Unloaded::Short(why) => Failure::new(SHORT_OF_MEMORY, why),
        Unloaded::Spent(why) => Failure::new(ASKS_SPENT, why),
        Unloaded::Failed(why) => {
            Failure::new(Exit::Failed, format!("the summarizer didn't load: {why}"))
        }
    }
}

/// Why the model wasn't loaded.
#[derive(Debug, PartialEq, Eq)]
pub enum Unloaded {
    /// There's too little memory available for it now, or too little
    /// free that no ask was taken for.
    Short(String),
    /// There's too little still, after the kernel took its room's asks.
    Spent(String),
    /// Loading it failed.
    Failed(String),
}

/// The model in `dir`, on `SUMMARIZER_DEVICE` (the GPU unless it's set),
/// its compiled model kept in `SUMMARIZER_CACHE`, once the model's size
/// and a margin are available and the model's size is free, its room
/// asked for first, under its group's bar only as long as load/bar.rs
/// holds a load to one, and the cache of its own files let go as it
/// reads them (load/cached.rs).
///
/// # Errors
///
/// When there's too little memory available or free, or it fails to
/// load.
pub fn load(dir: &Path) -> Result<LanguageModel, Unloaded> {
    // Before anything of the model is in this process (dumps.rs).
    if let Err(why) = dumps::leave_none() {
        eprintln!("call-transcripts: the summarizer may leave a core where it dies: {why}");
    }
    let size = size_of(dir).map_err(Unloaded::Failed)?;
    let device = std::env::var("SUMMARIZER_DEVICE").unwrap_or_else(|_| "GPU".to_owned());
    let cache = std::env::var_os("SUMMARIZER_CACHE").map(std::path::PathBuf::from);
    let mut kernel = freed::Kernel::here();
    let socket = std::env::var_os("SUMMARIZER_ROOM");
    let machine = socket
        .as_ref()
        .map(|socket| || room::asked_at(Path::new(socket)));
    load_after(size, &mut kernel, machine, |_| {
        let read: Vec<&Path> = std::iter::once(dir).chain(cache.as_deref()).collect();
        bar::within(bar::HELD_FOR, bar::lift_here, || {
            cached::beside(&read, || {
                LanguageModel::load(dir, &device, cache.as_deref(), Priority::Background)
            })
        })
    })
}

/// What `load` gives of a model of `size` bytes, into `memory`: the
/// machine asked for its room first where `machine` asks it, and then
/// `load_into` whatever the machine said, so its word that the room is
/// made is never the load's leave. A load turned back short after the
/// machine made its room is one whose asks were spent: the machine's
/// cache went for it, and the next try is as far off.
fn load_after<M: Memory, T>(
    size: u64,
    memory: &mut M,
    machine: Option<impl FnOnce() -> Rooted>,
    load: impl FnOnce(&mut M) -> Result<T, String>,
) -> Result<T, Unloaded> {
    let made = match machine {
        Some(ask) => roomed_by(size, memory, ask)?,
        None => false,
    };
    // A room the machine made was weighed for its load's cover as
    // its making began, by this process and by root.
    load_into(size, memory, made, load).map_err(|unloaded| match unloaded {
        Unloaded::Short(why) if made => Unloaded::Spent(format!(
            "{why}; the machine's cache had been asked for its room"
        )),
        other => other,
    })
}

/// Has the machine make a model of `size` bytes its room, by `ask`,
/// where `memory` has enough available and too little of it free, and
/// gives whether it made one: the gate first, as before the account's
/// own asks, so root is asked for no cache a load couldn't follow. A
/// machine that can't be asked, or that makes none now (a round asked
/// too lately, or its time can't be kept or read), turns nothing back:
/// the journal says why, and the account's groups are asked as on a
/// machine with no such making, within their own bounds.
fn roomed_by(
    size: u64,
    memory: &mut dyn Memory,
    ask: impl FnOnce() -> Rooted,
) -> Result<bool, Unloaded> {
    enough(size + MARGIN, memory, "")?;
    let free = memory.free().map_err(|why| unmeasured(&why))?;
    if free >= size + SPARE {
        return Ok(false);
    }
    // Before root is asked, which holds its own makings to the same:
    // a making turned back here costs the machine no round's rest.
    free_to_begin(free, memory)?;
    load_covered(free, memory)?;
    match ask() {
        Rooted::Made => Ok(true),
        Rooted::Short(why) => Err(Unloaded::Short(why)),
        Rooted::Spent(why) => Err(Unloaded::Spent(why)),
        Rooted::Unasked(why) | Rooted::Rested(why) => {
            eprintln!(
                "call-transcripts: the summarizer's room isn't made by the machine, so its \
                 account's groups are asked for it: {why}"
            );
            Ok(false)
        }
    }
}

/// What `load` gives of a model of `size` bytes, into `memory`: the
/// memory available weighed, the room made where the asks can reach
/// it, the memory available weighed again where cache was asked for,
/// since that took time, the memory free held to the model's size, and
/// then the load, with what it cost the machine said whether or not it
/// loaded: a load that fails is the one that went worst. A room
/// `covered` already, its load's cover weighed as the machine began
/// its making, isn't weighed for it again, and where the machine left
/// the model's size free and the step to spare not, no more is asked
/// for on a machine that holds its asks to a wait.
fn load_into<M: Memory, T>(
    size: u64,
    memory: &mut M,
    covered: bool,
    load: impl FnOnce(&mut M) -> Result<T, String>,
) -> Result<T, Unloaded> {
    let needed = size + MARGIN;
    enough(needed, memory, "")?;
    let room = size + SPARE;
    let free = memory.free().map_err(|why| unmeasured(&why))?;
    if free >= room {
        eprintln!("call-transcripts: {}", room_free(room, free));
    } else if covered && free >= size && memory.most_waited().is_ok_and(|most| most > 0) {
        // The machine's asks reach more than the account's, and where
        // they're held to a wait of what the user touches they may
        // have ended for it: asking the account's own groups for the
        // step to spare would begin that wait anew, on a fresh count.
        // A machine that names no most holds no ask to one, and its
        // account's groups are asked for the step as they were.
        eprintln!("call-transcripts: {}", room_left(room, free));
    } else {
        free_to_begin(free, memory)?;
        if !covered {
            load_covered(free, memory)?;
        }
        within_reach(size, free, memory)?;
        let asked = make_room(room, free, memory);
        if asked {
            enough_still(needed, memory)?;
        }
        let free = memory.free().map_err(|why| unmeasured(&why))?;
        if free < size {
            return Err(short_of_the_model(size, free, asked));
        }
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
/// room's asks, which are spent where they aren't. A kernel that
/// passed the gate and can't be read again keeps no summary from its
/// load: the first read stands.
fn enough_still(needed: u64, memory: &mut dyn Memory) -> Result<(), Unloaded> {
    match enough(needed, memory, " after its room's asks") {
        Err(Unloaded::Failed(why)) => {
            eprintln!(
                "call-transcripts: the summarizer goes by the memory available before its \
                 room's asks, not read again after them: {why}"
            );
            Ok(())
        }
        Err(Unloaded::Short(why)) => Err(Unloaded::Spent(why)),
        read => read,
    }
}

/// Why no model loads where the memory free can't be read: a room that
/// can't be measured is one a load would take from other programs.
fn unmeasured(why: &str) -> Unloaded {
    Unloaded::Failed(format!(
        "the memory free isn't read, so its room can't be measured: {why}"
    ))
}

/// Whether a room's making may begin in `memory` with `free` bytes of
/// it free: short, having asked for nothing, where that is under the
/// least the machine names for one to begin with, both figures said so
/// the turns back can be counted; and short as well where what the
/// machine names isn't read, since a making on no figure is the one
/// the setting is there to keep from a tight machine.
pub(crate) fn free_to_begin(free: u64, memory: &mut dyn Memory) -> Result<(), Unloaded> {
    match memory.least_free() {
        Ok(least) if free < least => Err(Unloaded::Short(format!(
            "the summarizer waits for {} MiB free before it makes room, and {} MiB is",
            mib(least),
            mib(free)
        ))),
        Ok(_) => Ok(()),
        Err(why) => Err(Unloaded::Short(format!(
            "the summarizer makes no room, the least memory free one begins with not \
             read: {why}"
        ))),
    }
}

/// Whether a room's making may begin in `memory` with `free` bytes of
/// it free, by what its load may draw: short, having asked for
/// nothing, where the memory free and the machine's inactive file
/// cache come to less than the machine names for the two, all three
/// figures said so the turns back can be counted and read; and short
/// as well where what the machine names isn't read, as a least free
/// that isn't is. A machine that names none holds nothing back and is
/// read for nothing. Inactive cache that can't be read turns nothing
/// back either: the journal says why, and the other gates decide.
pub(crate) fn load_covered(free: u64, memory: &mut dyn Memory) -> Result<(), Unloaded> {
    let least = memory.load_covered().map_err(|why| {
        Unloaded::Short(format!(
            "the summarizer makes no room, what its load must be covered by not read: {why}"
        ))
    })?;
    if least == 0 {
        return Ok(());
    }
    let inactive = match memory.machine_inactive() {
        Ok(inactive) => inactive,
        Err(why) => {
            eprintln!(
                "call-transcripts: the summarizer's load is held to no cover, the machine's \
                 inactive file cache not read: {why}"
            );
            return Ok(());
        }
    };
    if free.saturating_add(inactive) < least {
        return Err(Unloaded::Short(format!(
            "the summarizer waits for {} MiB between the memory free and the machine's \
             inactive file cache before it makes room, and {} MiB is free and {} MiB \
             inactive",
            mib(least),
            mib(free),
            mib(inactive)
        )));
    }
    eprintln!(
        "call-transcripts: {}",
        load_covered_said(least, free, inactive)
    );
    Ok(())
}

/// What the journal says of a making that begins with its load
/// covered: the two figures read and the one they were held to, in
/// bytes, so a making that goes badly all the same can be read
/// against them.
fn load_covered_said(least: u64, free: u64, inactive: u64) -> String {
    format!(
        "the summarizer's load is covered, {} MiB free and {} MiB of file cache inactive \
         in the machine, where the two are to come to {} MiB",
        mib(free),
        mib(inactive),
        mib(least)
    )
}

/// Whether the asks could make a model of `size` bytes its room out of
/// `memory`, `free` bytes of it free now: short, having asked for
/// nothing, where what's free and the idle cache above the floors come
/// to less than the model, the idle cache counted on for the share of
/// it the machine names and said so where that isn't all. Idle cache
/// that can't be read turns nothing back here: the room's making says
/// why it asked for none, and the memory then free decides. A share
/// that isn't read is short as well, as a least free that isn't is.
pub(crate) fn within_reach(size: u64, free: u64, memory: &mut dyn Memory) -> Result<(), Unloaded> {
    let hundredths = memory.idle_counted().map_err(|why| {
        Unloaded::Short(format!(
            "the summarizer makes no room, the share of the idle cache one is counted on \
             to free not read: {why}"
        ))
    })?;
    let Ok(idle) = freed::within_reach(memory) else {
        return Ok(());
    };
    if free.saturating_add(share_of(idle, hundredths)) >= size {
        return Ok(());
    }
    let counted = if hundredths == 100 {
        String::new()
    } else {
        format!(", counted on for {hundredths} hundredths of it,")
    };
    Err(Unloaded::Short(format!(
        "the summarizer waits for {} MiB free to load its model into, and {} MiB is, \
         the {} MiB of idle cache above the floors{counted} too little to make it, so \
         none is asked for",
        mib(size),
        mib(free),
        mib(idle)
    )))
}

/// So many `hundredths` of `bytes`, rounded down.
fn share_of(bytes: u64, hundredths: u64) -> u64 {
    let share = u128::from(bytes) * u128::from(hundredths) / 100;
    u64::try_from(share).unwrap_or(u64::MAX)
}

/// Why no model of `size` bytes loads with `free` bytes free once its
/// room was to be made: spent where the kernel took an ask for it, and
/// short where it took none.
pub(crate) fn short_of_the_model(size: u64, free: u64, asked: bool) -> Unloaded {
    let (unloaded, when): (fn(String) -> Unloaded, _) = if asked {
        (Unloaded::Spent, " after its room's asks")
    } else {
        (Unloaded::Short, ", no ask for its room taken")
    };
    unloaded(format!(
        "the summarizer waits for {} MiB free to load its model into, and {} MiB is{when}",
        mib(size),
        mib(free)
    ))
}

/// Makes what can be of a `room` of bytes free out of `memory`,
/// `before` of them free already, and says in the journal as it begins
/// and what it came to, so a room the daemon cut short shows too.
/// Whether the kernel took an ask, which is what takes time and what
/// costs other programs their cache, is given back.
pub(crate) fn make_room(room: u64, before: u64, memory: &mut dyn Memory) -> bool {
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

/// What the journal says of a room that needs no making.
pub(crate) fn room_free(room: u64, free: u64) -> String {
    format!(
        "the summarizer's room of {} MiB is free already, the memory free {} MiB",
        mib(room),
        mib(free)
    )
}

/// What the journal says of a room the machine made and left short
/// of its step to spare, the model's size being free.
fn room_left(room: u64, free: u64) -> String {
    format!(
        "the summarizer's room of {} MiB is left as the machine left it, the memory free \
         {} MiB, which its model loads into",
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
/// the first was weighed by, how long it took, how long what the user
/// touches waited for memory across the asks and across the one that
/// cost it most, where that was read,
/// and the memory free before and after; where it was left short, by
/// how much and why; and each group that was asked no more, with why. With the line a load
/// ends in, or the line that says why none began, what a summary does
/// to the machine is read from the journal alone.
fn room_said(room: u64, made: &Made, took: Duration) -> String {
    let took = took.as_secs_f64();
    let asks = format!(
        "{} asks, which {} groups met{}, in {took:.1} s{}",
        made.asks,
        made.gave,
        made.idle.map_or_else(String::new, |idle| format!(
            ", of the {} MiB of idle cache above the floors",
            mib(idle)
        )),
        made.waited.map_or_else(String::new, |waited| format!(
            ", what the user touches having waited {waited} millionths of a second for \
             memory across them{}",
            made.dearest.map_or_else(String::new, |dearest| format!(
                " and {dearest} across the one that cost it most"
            ))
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
            "the summarizer has {} MiB of its room of {} MiB free after {asks}, the \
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
pub(crate) fn size_of(dir: &Path) -> Result<u64, String> {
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
        let loaded = load_into(16 * GIB, memory, false, |memory| {
            memory.did.push("load");
            ends
        });
        (loaded, memory.did.clone())
    }

    /// What loading a model of 16 GiB into `memory` gives where the
    /// machine's making of its room ends as `ended` first, and what was
    /// done with the memory in order.
    fn loaded_after(
        memory: &mut Stood,
        ended: Rooted,
    ) -> (Result<&'static str, Unloaded>, Vec<&'static str>) {
        let loaded = load_after(16 * GIB, memory, Some(|| ended), |memory| {
            memory.did.push("load");
            Ok("the model")
        });
        (loaded, memory.did.clone())
    }

    /// What having the machine make a 16 GiB model's room in `memory`
    /// gives where its making ends as `ended`, and whether it was asked.
    fn roomed(memory: &mut Stood, ended: Rooted) -> (Result<bool, Unloaded>, bool) {
        let mut asked = false;
        let gave = roomed_by(16 * GIB, memory, || {
            asked = true;
            ended
        });
        (gave, asked)
    }

    #[test]
    fn the_machine_is_asked_for_a_room_only_where_one_is_short_and_a_load_could_follow() {
        // Free already: the machine's cache is left where it is.
        let mut memory = Stood::with(17 * GIB, 0);
        assert_eq!(roomed(&mut memory, Rooted::Made), (Ok(false), false));
        // Too little available even were the room made: the gate turns
        // the load back before root is asked for anything.
        let mut memory = Stood::with(2 * GIB, 0);
        memory.available = vec![25 * GIB];
        let (gave, asked) = roomed(&mut memory, Rooted::Made);
        assert_eq!(
            gave,
            Err(Unloaded::Short(
                "the summarizer waits for 26 GB available, and 25 GB is".to_owned()
            ))
        );
        assert!(!asked, "root was asked for cache no load could follow");
        // Short of the room with enough available: asked.
        let mut memory = Stood::with(2 * GIB, 0);
        assert_eq!(roomed(&mut memory, Rooted::Made), (Ok(true), true));
    }

    #[test]
    fn how_the_machines_making_ended_turns_the_load_back_as_the_asks_own_ending_would() {
        let short = || "it waits".to_owned();
        let mut memory = Stood::with(2 * GIB, 0);
        assert_eq!(
            roomed(&mut memory, Rooted::Short(short())).0,
            Err(Unloaded::Short(short()))
        );
        assert_eq!(
            roomed(&mut memory, Rooted::Spent(short())).0,
            Err(Unloaded::Spent(short()))
        );
        // A machine that couldn't be asked, or that makes no round now,
        // turns nothing back, and the account's own asks and gates
        // follow as they always did.
        for ended in [Rooted::Unasked(short()), Rooted::Rested(short())] {
            let mut memory = Stood::with(15 * GIB, 4 * GIB);
            let (loaded, did) = loaded_after(&mut memory, ended);
            assert_eq!(loaded, Ok("the model"));
            assert_eq!(
                did.iter().filter(|did| **did == "ask").count(),
                2,
                "the account's groups weren't asked for the room: {did:?}"
            );
        }
    }

    #[test]
    fn the_machines_word_that_the_room_is_made_is_never_the_loads_leave() {
        // Made, and the memory is free: the load follows.
        let mut memory = Stood::with(17 * GIB, 0);
        assert_eq!(
            loaded_after(&mut memory, Rooted::Made).0,
            Ok("the model"),
            "a room free already wasn't loaded into"
        );
        // Made with the model's size free and no more, as where the
        // machine's asks ended for what they cost, on a machine that
        // holds them to a wait: the load follows, and the account's
        // groups are asked for nothing.
        let mut memory = Stood::with(16 * GIB, 4 * GIB);
        memory.most = Ok(2000);
        assert_eq!(loaded_after(&mut memory, Rooted::Made).0, Ok("the model"));
        assert_eq!(
            memory.asked, [0_u64; 0],
            "the account's groups were asked for what the machine had left"
        );
        // The memory free fallen under the model's size since, they
        // are asked, held to that wait anew.
        let mut memory = Stood::with(16 * GIB - 1, 4 * GIB);
        memory.most = Ok(2000);
        assert_eq!(loaded_after(&mut memory, Rooted::Made).0, Ok("the model"));
        assert!(
            !memory.asked.is_empty(),
            "a room the machine left under the model's size wasn't asked for"
        );
        // And a machine that names no most, holding no ask to a wait,
        // has its account's groups asked for the step as before.
        let mut memory = Stood::with(16 * GIB, 4 * GIB);
        assert_eq!(loaded_after(&mut memory, Rooted::Made).0, Ok("the model"));
        assert!(
            !memory.asked.is_empty(),
            "a machine that holds its asks to no wait wasn't asked for the step to spare"
        );
        // Made by its word, and the memory free as short as it was: the
        // gates read it themselves, no load is begun, and the wait is a
        // spent round's, the machine's cache having gone for it.
        let mut memory = Stood::with(2 * GIB, 0);
        let (loaded, did) = loaded_after(&mut memory, Rooted::Made);
        assert_eq!(
            loaded,
            Err(Unloaded::Spent(
                "the summarizer waits for 16384 MiB free to load its model into, and 2048 MiB \
                 is, the 0 MiB of idle cache above the floors too little to make it, so none \
                 is asked for; the machine's cache had been asked for its room"
                    .to_owned()
            ))
        );
        assert!(!did.contains(&"load"), "the load was begun: {did:?}");
        // With no machine to ask, the same shortfall is only short.
        let mut memory = Stood::with(2 * GIB, 0);
        let unasked = load_after(16 * GIB, &mut memory, None::<fn() -> Rooted>, |_| {
            Ok("the model")
        });
        assert!(
            matches!(unasked, Err(Unloaded::Short(_))),
            "a load no machine was asked for ended {unasked:?}"
        );
    }

    #[test]
    fn memory_free_that_cant_be_read_asks_the_machine_for_nothing() {
        let mut memory = Stood::with(2 * GIB, 0);
        memory.unread_free = Some((0, "meminfo is gone".to_owned()));
        let (gave, asked) = roomed(&mut memory, Rooted::Made);
        assert!(matches!(gave, Err(Unloaded::Failed(_))), "gave {gave:?}");
        assert!(!asked, "the machine was asked with the memory free unread");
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
        memory.available = vec![26 * GIB, 26 * GIB - 1, 26 * GIB];
        let (first, _) = loaded_into(&mut memory, Ok("the model"));
        assert!(
            matches!(first, Err(Unloaded::Spent(_))),
            "the first try loaded with too little available, or its asks weren't said \
             spent: {first:?}"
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
    fn a_room_isnt_begun_under_the_least_free_the_machine_names() {
        // A room the asks could make, begun with too little free.
        let mut memory = Stood::with(GIB, 20 * GIB);
        memory.least = 1340 << 20;
        let (loaded, did) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(
            loaded,
            Err(Unloaded::Short(
                "the summarizer waits for 1340 MiB free before it makes room, and 1024 MiB is"
                    .to_owned()
            )),
            "a room was begun with 1024 MiB free on a machine that names 1340, or the \
             turn back isn't the short one that costs no round"
        );
        assert_eq!(did, ["available"], "cache was asked for all the same");
        // Root isn't asked for it either, so no round of its is rested.
        let mut memory = Stood::with(GIB, 20 * GIB);
        memory.least = 1340 << 20;
        let (gave, asked) = roomed(&mut memory, Rooted::Made);
        assert_eq!(
            gave,
            Err(Unloaded::Short(
                "the summarizer waits for 1340 MiB free before it makes room, and 1024 MiB is"
                    .to_owned()
            ))
        );
        assert!(!asked, "root was asked for a room that isn't to be begun");
        // At the least it names, the room is made as before.
        let mut memory = Stood::with(1340 << 20, 20 * GIB);
        memory.least = 1340 << 20;
        let (loaded, _) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(loaded, Ok("the model"));
        assert!(!memory.asked.is_empty(), "no cache was asked for");
        // A room free already is no making, and is held to no least.
        let mut memory = Stood::with(17 * GIB, 0);
        memory.least = 32 * GIB;
        assert_eq!(loaded_into(&mut memory, Ok("the model")).0, Ok("the model"));
        // A figure that can't be read begins none.
        let mut memory = Stood::with(4 * GIB, 20 * GIB);
        memory.unread_least = Some("it says \"lots\"".to_owned());
        let (loaded, did) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(
            loaded,
            Err(Unloaded::Short(
                "the summarizer makes no room, the least memory free one begins with not \
                 read: it says \"lots\""
                    .to_owned()
            ))
        );
        assert_eq!(did, ["available"]);
    }

    #[test]
    fn a_room_isnt_begun_where_the_free_and_the_machines_inactive_cache_dont_cover_its_load() {
        const MIB: u64 = 1 << 20;
        // The makings of 17 December 2026, held to the model's 6234
        // MiB and its group's 2048: what was free and what stood
        // inactive in the machine as each began.
        let begun = |free: u64, inactive: u64| {
            let mut memory = Stood::with(free * MIB, 20 * GIB);
            memory.covered = Ok(8282 * MIB);
            memory.inactive = Ok(inactive * MIB);
            let covered = load_covered(free * MIB, &mut memory);
            assert_eq!(
                memory.asked,
                [] as [u64; 0],
                "weighing a load's cover asked for cache"
            );
            covered
        };
        // The one whose load took the Normal zone to its least.
        assert_eq!(
            begun(2361, 3960),
            Err(Unloaded::Short(
                "the summarizer waits for 8282 MiB between the memory free and the machine's \
                 inactive file cache before it makes room, and 2361 MiB is free and 3960 MiB \
                 inactive"
                    .to_owned()
            )),
            "a room was begun whose load the memory free and the inactive cache didn't \
             cover, or the turn back isn't the short one that costs no round"
        );
        // The one that loaded and cost him little, and the figure
        // itself.
        assert_eq!(begun(1991, 8896), Ok(()));
        assert_eq!(begun(1024, 7258), Ok(()));
        assert!(begun(1024, 7257).is_err(), "a making a MiB short was begun");
        // Its known wrongs: one that loaded and stalled him 1473
        // millionths of a second is turned back too, and one whose
        // room came up 74 MiB short and stalled him 11,584 is begun.
        assert!(
            begun(1340, 5606).is_err(),
            "a making 1336 MiB short of its load's cover was begun"
        );
        assert_eq!(begun(1395, 8605), Ok(()));
        // Through the load: nothing is asked for, and the wait is the
        // short one.
        let mut memory = Stood::with(4 * GIB, 20 * GIB);
        memory.covered = Ok(8282 * MIB);
        memory.inactive = Ok(3960 * MIB);
        let (loaded, did) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(
            loaded,
            Err(Unloaded::Short(
                "the summarizer waits for 8282 MiB between the memory free and the machine's \
                 inactive file cache before it makes room, and 4096 MiB is free and 3960 MiB \
                 inactive"
                    .to_owned()
            ))
        );
        assert_eq!(did, ["available"], "cache was asked for all the same");
        // Root isn't asked for it either, so no round of its is rested.
        let mut memory = Stood::with(4 * GIB, 20 * GIB);
        memory.covered = Ok(8282 * MIB);
        memory.inactive = Ok(3960 * MIB);
        let (gave, asked) = roomed(&mut memory, Rooted::Made);
        assert!(matches!(gave, Err(Unloaded::Short(_))), "gave {gave:?}");
        assert!(!asked, "root was asked for a room that isn't to be begun");
        // Covered, the room is made as before.
        let mut memory = Stood::with(4 * GIB, 20 * GIB);
        memory.covered = Ok(8282 * MIB);
        memory.inactive = Ok(8896 * MIB);
        let (loaded, _) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(loaded, Ok("the model"));
        assert!(!memory.asked.is_empty(), "no cache was asked for");
        // A room free already is no making, and is held to no cover.
        let mut memory = Stood::with(17 * GIB, 0);
        memory.covered = Ok(64 * GIB);
        assert_eq!(loaded_into(&mut memory, Ok("the model")).0, Ok("the model"));
    }

    #[test]
    fn a_machine_that_names_no_cover_or_cant_read_its_cache_turns_no_making_back_for_it() {
        // None named: nothing is held back, whatever stands inactive,
        // and what stands inactive isn't read.
        let mut memory = Stood::with(4 * GIB, 20 * GIB);
        memory.inactive = Err("it was read".to_owned());
        assert_eq!(load_covered(4 * GIB, &mut memory), Ok(()));
        assert_eq!(loaded_into(&mut memory, Ok("the model")).0, Ok("the model"));
        // Inactive cache that can't be read turns nothing back.
        let mut memory = Stood::with(4 * GIB, 20 * GIB);
        memory.covered = Ok(64 * GIB);
        memory.inactive = Err("memory.stat is gone".to_owned());
        assert_eq!(loaded_into(&mut memory, Ok("the model")).0, Ok("the model"));
        // A figure that can't be read begins none.
        let mut memory = Stood::with(4 * GIB, 20 * GIB);
        memory.covered = Err("it says \"plenty\"".to_owned());
        memory.inactive = Ok(64 * GIB);
        let (loaded, did) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(
            loaded,
            Err(Unloaded::Short(
                "the summarizer makes no room, what its load must be covered by not read: it \
                 says \"plenty\""
                    .to_owned()
            ))
        );
        assert_eq!(did, ["available"]);
    }

    #[test]
    fn a_room_the_machine_made_isnt_weighed_for_its_loads_cover_again() {
        // Root made the model's size free and not the step to spare,
        // out of the inactive cache the cover counted: the two now
        // come to less, the account's own asks go on, and the model
        // loads.
        let mut memory = Stood::with(16 * GIB, 2 * GIB);
        memory.covered = Ok(64 * GIB);
        memory.inactive = Ok(0);
        let loaded = load_into(16 * GIB, &mut memory, true, |_| Ok("the model"));
        assert_eq!(
            loaded,
            Ok("the model"),
            "a room the machine had made was turned back for a cover weighed at its begin"
        );
        // With no machine's making before it, the same room waits.
        let mut memory = Stood::with(16 * GIB, 2 * GIB);
        memory.covered = Ok(64 * GIB);
        memory.inactive = Ok(0);
        let loaded = load_into(16 * GIB, &mut memory, false, |_| Ok("the model"));
        assert!(
            matches!(loaded, Err(Unloaded::Short(_))),
            "ended {loaded:?}"
        );
    }

    #[test]
    fn the_journal_says_what_a_load_was_covered_by_as_its_making_begins() {
        assert_eq!(
            load_covered_said(8282 << 20, 1991 << 20, 8896 << 20),
            "the summarizer's load is covered, 1991 MiB free and 8896 MiB of file cache \
             inactive in the machine, where the two are to come to 8282 MiB"
        );
    }

    #[test]
    fn a_room_the_idle_cache_cant_reach_waits_and_asks_for_none() {
        let mut memory = Stood::with(10 * GIB, 5 * GIB);
        let (loaded, did) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(
            loaded,
            Err(Unloaded::Short(
                "the summarizer waits for 16384 MiB free to load its model into, and 10240 \
                 MiB is, the 5120 MiB of idle cache above the floors too little to make \
                 it, so none is asked for"
                    .to_owned()
            )),
            "a model of 16 GiB loaded with 10 GiB free and 5 GiB of idle cache to ask for, \
             taking the rest from what other programs use"
        );
        assert_eq!(
            did,
            ["available"],
            "a summary that waits for a room no ask can make took cache all the same"
        );
    }

    #[test]
    fn a_room_is_begun_only_where_the_share_of_idle_cache_counted_on_reaches_it() {
        // The making of 17 December 2026, a model of 6234 MiB: all the
        // idle cache counted on, as a process told no share does, it
        // is begun.
        const MIB: u64 = 1 << 20;
        let begun = |free: u64, idle: u64, hundredths: u64| {
            let mut memory = Stood::with(free * MIB, idle * MIB);
            memory.counted = Ok(hundredths);
            let reach = within_reach(6234 * MIB, free * MIB, &mut memory);
            assert_eq!(
                memory.asked,
                [] as [u64; 0],
                "weighing a room asked for cache"
            );
            reach
        };
        assert_eq!(begun(1395, 5761, 100), Ok(()));
        // At four fifths it's turned back, both figures said.
        assert_eq!(
            begun(1395, 5761, 80),
            Err(Unloaded::Short(
                "the summarizer waits for 6234 MiB free to load its model into, and 1395 \
                 MiB is, the 5761 MiB of idle cache above the floors, counted on for 80 \
                 hundredths of it, too little to make it, so none is asked for"
                    .to_owned()
            )),
            "a room was begun that the groups had to give nearly all they were counted \
             to hold for, or the turn back isn't the short one that costs no round"
        );
        // The one of 03:13Z that day, which loaded, is begun at four
        // fifths too.
        assert_eq!(begun(1931, 6408, 80), Ok(()));
        // Through the load: nothing is asked for, and the wait is the
        // short one.
        let mut memory = Stood::with(10 * GIB, 7 * GIB);
        memory.counted = Ok(80);
        let (loaded, did) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(
            loaded,
            Err(Unloaded::Short(
                "the summarizer waits for 16384 MiB free to load its model into, and 10240 \
                 MiB is, the 7168 MiB of idle cache above the floors, counted on for 80 \
                 hundredths of it, too little to make it, so none is asked for"
                    .to_owned()
            ))
        );
        assert_eq!(did, ["available"], "cache was asked for all the same");
        // A share that can't be read begins none.
        let mut memory = Stood::with(10 * GIB, 20 * GIB);
        memory.counted = Err("it says \"most\"".to_owned());
        let (loaded, did) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(
            loaded,
            Err(Unloaded::Short(
                "the summarizer makes no room, the share of the idle cache one is counted \
                 on to free not read: it says \"most\""
                    .to_owned()
            ))
        );
        assert_eq!(did, ["available"]);
        // And a room free already is held to no share.
        let mut memory = Stood::with(17 * GIB, 0);
        memory.counted = Err("it says \"most\"".to_owned());
        assert_eq!(loaded_into(&mut memory, Ok("the model")).0, Ok("the model"));
    }

    #[test]
    fn a_room_its_asks_left_short_of_the_model_loads_nothing() {
        let mut memory = Stood::with(10 * GIB, 8 * GIB);
        memory.gives = 3 * GIB;
        let (loaded, did) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(
            loaded,
            Err(Unloaded::Spent(
                "the summarizer waits for 16384 MiB free to load its model into, and 13312 \
                 MiB is after its room's asks"
                    .to_owned()
            )),
            "a model of 16 GiB loaded into the 13 GiB its asks left free, or a round of \
             asks that fell short wasn't said spent, to be waited out the longer"
        );
        assert!(
            !did.contains(&"load"),
            "a load began in a room left short: {did:?}"
        );
    }

    #[test]
    fn a_model_loads_into_its_own_size_free_though_the_step_to_spare_isnt() {
        let mut memory = Stood::with(13 * GIB, 3 * GIB);
        let (loaded, did) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(
            loaded,
            Ok("the model"),
            "the model's own size was free after the asks, and it waited for the step to \
             spare the asks aim at"
        );
        assert_eq!(memory.free, 16 * GIB);
        assert_eq!(did.last(), Some(&"reclaimed"));
    }

    #[test]
    fn a_model_whose_size_is_free_is_still_asked_its_step_to_spare() {
        let mut memory = Stood::with(16 * GIB, 4 * GIB);
        let (loaded, _) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(loaded, Ok("the model"));
        assert_eq!(
            memory.asked,
            [freed::STEP],
            "a model whose own size was free loaded with no ask for the step to spare, \
             so its load ends at the kernel's floor"
        );
    }

    #[test]
    fn each_wait_for_memory_ends_with_a_code_of_its_own_and_a_failure_with_neither() {
        let exit = |unloaded| ends_as(unloaded).exit;
        assert_eq!(
            exit(Unloaded::Short("short".to_owned())),
            SHORT_OF_MEMORY,
            "a wait that asked for nothing isn't told to the daemon as one"
        );
        assert_eq!(
            exit(Unloaded::Spent("spent".to_owned())),
            ASKS_SPENT,
            "a round of asks that fell short isn't told to the daemon, which would ask \
             again in minutes"
        );
        assert_ne!(
            SHORT_OF_MEMORY, ASKS_SPENT,
            "the daemon can't tell a spent round of asks from a wait that asked for none"
        );
        let failed = exit(Unloaded::Failed("failed".to_owned()));
        assert!(
            failed != SHORT_OF_MEMORY && failed != ASKS_SPENT,
            "a model that failed to load ends as a wait for memory, never counted: \
             {failed:?}"
        );
    }

    #[test]
    fn idle_cache_that_cant_be_read_leaves_the_memory_free_to_decide() {
        let mut memory = Stood::with(15 * GIB, 4 * GIB);
        memory.unread_idle = Some("no group".to_owned());
        let (loaded, did) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(
            loaded,
            Err(Unloaded::Short(
                "the summarizer waits for 16384 MiB free to load its model into, and 15360 \
                 MiB is, no ask for its room taken"
                    .to_owned()
            ))
        );
        assert_eq!(did, ["available"]);
        let mut memory = Stood::with(16 * GIB, 4 * GIB);
        memory.unread_idle = Some("no group".to_owned());
        let (loaded, _) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(
            loaded,
            Ok("the model"),
            "a kernel whose groups can't be read kept a model from room that was free"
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
        memory.available = vec![26 * GIB, 26 * GIB - 1];
        let (loaded, did) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(
            loaded,
            Err(Unloaded::Spent(
                "the summarizer waits for 26 GB available, and 25 GB is after its room's asks"
                    .to_owned()
            )),
            "a load began with less beside it than the margin, the room's asks having taken \
             the time in which it went"
        );
        assert_eq!(did, ["available", "ask", "ask", "available"]);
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
    fn a_room_that_cant_be_measured_or_made_is_loaded_into_by_no_model() {
        let unread = "the memory free isn't read, so its room can't be measured: reading \
                      /proc/meminfo: gone";
        let mut memory = Stood::with(15 * GIB, 4 * GIB);
        memory.unread_free = Some((0, "reading /proc/meminfo: gone".to_owned()));
        let (loaded, did) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(loaded, Err(Unloaded::Failed(unread.to_owned())));
        assert_eq!(did, ["available"]);
        let mut memory = Stood::with(15 * GIB, 4 * GIB);
        memory.unread_free = Some((1, "reading /proc/meminfo: gone".to_owned()));
        let (loaded, did) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(
            loaded,
            Err(Unloaded::Failed(unread.to_owned())),
            "a model loaded into a room whose making couldn't be read"
        );
        assert!(!did.contains(&"load"), "{did:?}");
        let mut memory = Stood::with(15 * GIB, 4 * GIB);
        memory.refuses = Some(std::io::ErrorKind::PermissionDenied);
        let (loaded, did) = loaded_into(&mut memory, Ok("the model"));
        assert_eq!(
            loaded,
            Err(Unloaded::Short(
                "the summarizer waits for 16384 MiB free to load its model into, and 15360 \
                 MiB is, no ask for its room taken"
                    .to_owned()
            )),
            "an ask the kernel refused, which took nothing, was said spent, or a model \
             loaded into the room it didn't make"
        );
        assert_eq!(
            did,
            ["available", "ask"],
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
            room_left(17 * GIB, 16 * GIB),
            "the summarizer's room of 17408 MiB is left as the machine left it, the memory \
             free 16384 MiB, which its model loads into"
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
            waited: None,
            dearest: None,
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
            waited: None,
            dearest: None,
            short: Some("no group being left to ask for idle cache".to_owned()),
            out: Vec::new(),
        };
        assert_eq!(
            room_said(17 * GIB, &made, Duration::from_millis(9940)),
            "the summarizer has 10240 MiB of its room of 17408 MiB free after 9 asks, \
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
            "the summarizer has 1024 MiB of its room of 17408 MiB free after 0 asks, \
             which 0 groups met, in 0.0 s, the memory free 1024 MiB before, its groups' idle \
             cache not to be read: no group"
        );
    }

    #[test]
    fn the_journal_says_what_a_rooms_asks_cost_what_the_user_touches() {
        let mut made = Made {
            asks: 5,
            given: 5 * GIB,
            gave: 1,
            idle: Some(9 * GIB),
            before: 12 * GIB,
            after: 17 * GIB,
            waited: Some(412),
            dearest: Some(190),
            short: None,
            out: Vec::new(),
        };
        assert_eq!(
            room_said(17 * GIB, &made, Duration::from_millis(6100)),
            "the summarizer's room of 17408 MiB is free after 5 asks, which 1 groups met, of \
             the 9216 MiB of idle cache above the floors, in 6.1 s, what the user touches \
             having waited 412 millionths of a second for memory across them and 190 across \
             the one that cost it most, the memory free 12288 MiB before and 17408 MiB after",
            "a room's line doesn't say what its asks cost what the user touches, so a live \
             making is no measure of it"
        );
        made.asks = 3;
        made.after = 15 * GIB;
        made.waited = Some(2700);
        made.dearest = None;
        made.short = Some(
            "its asks ended for costing what the user touches more than the 2000 millionths \
             of a second they may"
                .to_owned(),
        );
        assert_eq!(
            room_said(17 * GIB, &made, Duration::from_millis(3300)),
            "the summarizer has 15360 MiB of its room of 17408 MiB free after 3 asks, which \
             1 groups met, of the 9216 MiB of idle cache above the floors, in 3.3 s, what the \
             user touches having waited 2700 millionths of a second for memory across them, \
             the memory free 12288 MiB before, its asks ended for costing what the user \
             touches more than the 2000 millionths of a second they may"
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
