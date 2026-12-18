//! Sums each call up once it's written down, on a thread of its own, with
//! the summarizer's model in a process of its own (ask.rs) that's started
//! for one call's summary and ended after it, so nothing stays loaded
//! between calls.
//!
//! The model takes most of the laptop's memory and its GPU for minutes,
//! so it minds its manners. It runs only on mains power, waiting for the
//! charger otherwise; never while a call is on, stopping when one starts
//! and trying again once it's over; and holds a delay on sleep while it
//! runs, stopping when the laptop is about to sleep and trying again a
//! while after it wakes. The model's process waits itself for the memory
//! it needs (ask.rs), asking for its room a step at a time before it
//! loads (freed.rs) and loading only once the model's own size is
//! free, so that no program waits on the load for memory it's using.
//! A wait that asked for nothing is looked at again in minutes; one
//! that spent a round of asks and was still short has cost what runs
//! in the background its cache, so the next round comes much later.
//! Neither is counted against the call, since memory comes free by
//! itself. A making begins only with a least memory free (ask.rs), and
//! about every other look finds less, so a first such wait is ordinary
//! and over in minutes: only a call whose rests for memory have come
//! to half an hour is said in a notice that opens its transcript,
//! withdrawn once the summary is made or given up on. One turned back
//! for half an hour more, six hours after that, the daemon says as its
//! own pain.
//!
//! Where there's a program for a smaller model, a call the larger one
//! has no memory for is given to it at once, so its summary comes the
//! same hour and says which model made it. The smaller's room was
//! there far more often on the XPS 14 (in 15 of 22 hours against 3,
//! 2026-12-15), and its picks are the poorer, so every call tries the
//! larger first and waits only where both are short, until the first
//! of the two may be asked again. A round of asks the larger spent is
//! followed by none for the calls after it either, which go to the
//! smaller until that half hour is over. The smaller model failing is
//! no failure of the call, which waits for the larger as it would
//! with no smaller one, turns to the smaller again no sooner than a
//! failed try is tried again, and no more once it has failed as often
//! as a call's own tries.
//!
//! What's waiting is held in memory, and the daemon restarts at every
//! update, so the calls still owed a summary are found again in the
//! book (owed.rs): half a minute after the start, and each half
//! minute nothing is being summed up. That takes up as well a call
//! ended while there was no summarizer, once there's one.
//!
//! A model that fails, as when the GPU runs out, is tried again a few
//! times where it's the only one. Where there's a smaller, a call the
//! larger fails on goes to it at once as one it had no memory for
//! does, and the larger is asked no more for as long as after a round
//! of asks: it died mid-answer four loads of four on the XPS 14
//! (2026-12-15), the same way each time, at the desk's cost. A summary
//! stopped or failed writes nothing, since a summary of part of a call
//! reads as the whole.
//!
//! A call with too little said isn't given to the model, and with no
//! summarizer, a call written down whole is said so in a notice that
//! opens its transcript. What can't be summed up is said in a notice
//! (notices.rs).
//!
//! Long because the one thread minds every manner a summary has, a
//! call, the charger, sleep, memory and a model that fails, and what's
//! kept and told of each, with the cases of each beside it.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use dictation::daemon::now;
use serde_json::{Value, json};

use crate::ask::{ASKS_SPENT, SHORT_OF_MEMORY};
use crate::book::{Book, Record, SUMMARY, Shared, TRANSCRIPT, write_whole};
use crate::hear::Job;
use crate::owed::{self, Owed};
use crate::pain::{self, Pain};
use crate::{filed, notices, said, summary};

/// How often what the summarizer waits on is looked at again.
const LOOK: Duration = Duration::from_secs(5);

/// How long a stop for sleep waits before trying again. The time a
/// laptop is asleep isn't counted, so this runs out a while after it
/// wakes, and the summary is begun again then.
const AFTER_SLEEP: Duration = Duration::from_mins(1);

/// How long a summary that failed, or found too little memory free and
/// asked for none, waits before it's tried again.
const AFTER_FAILING: Duration = Duration::from_mins(5);

/// How long a summary waits whose room's asks were taken and left it
/// short. A round takes the idle cache of everything in the background,
/// 8133 MiB of it in the one measured (2026-12-15), which those
/// programs read back from the disk; every five minutes that would be
/// some 95 GiB an hour evicted for nothing.
const AFTER_ASKING: Duration = Duration::from_mins(30);

/// How long the larger model is asked no more once it has failed a
/// call there's a smaller one to turn to. Its load takes the
/// machine's cache as a round of asks does, so it rests as long as
/// after one: on the XPS 14 four loads of four ended with the GPU out
/// of memory mid-answer (2026-12-15), two of them into the model's
/// whole measured room, and each try after the first cost the desk
/// the same again for nothing. A first figure, as that one is.
const AFTER_DYING: Duration = AFTER_ASKING;

/// How often the book is looked through for calls owed a summary, while
/// none is being summed up: a look reads nothing from the disk.
const TAKE_UP: Duration = Duration::from_secs(30);

/// How many times a summary that failed is tried before it's given up
/// on, and Joel told.
const TRIES: u32 = 3;

/// How long a call's summary has rested for memory before Joel is
/// told it waits. Of nine readings of the memory free as a making began
/// on the XPS 14 (16 and 17 December 2026) four held the least a
/// making begins with, so about every other call's summary waits a
/// look or two; told at once, the notice would say "can take hours"
/// of a wait that's over in minutes. Half an hour is a round of asks'
/// rest, past which the summary no longer comes the same hour.
const TOLD_AFTER: Duration = AFTER_ASKING;

/// How long after Joel is told a call's summary waits for memory the
/// daemon says, as its own pain (pain.rs), that it waits still. A
/// making is turned back under a least memory free and where the idle
/// cache can't be counted on to make its room (ask.rs), and its asks
/// end where what the user touches has waited past a most
/// (freed.rs), each a figure fitted to a few makings on the XPS 14; a
/// summary those still hold back this long is the sign they're wrong
/// for the machine, a bound and no measure. The six hours are by the clock, so they take in
/// the time a call, the charger or sleep held the summary, and a
/// first turn-back after such a stretch is as ordinary as any: it's
/// said only once the rests for memory past them come to `TOLD_AFTER`
/// as well. Only the call being summed up is counted. One queued
/// behind it is told, and counted from then, once it's taken up.
const STILL_AFTER: Duration = Duration::from_hours(6);

/// What the summarizer thread is given and shares.
pub struct Summarizer {
    /// The program that answers prompts, if there's one.
    pub program: Option<PathBuf>,
    /// The program that answers them with a smaller model, asked where
    /// the first has no memory to load its own into or fails, if
    /// there's one.
    pub smaller: Option<PathBuf>,
    /// Whether a call is on, as follow.rs says.
    pub calling: Arc<AtomicBool>,
    /// Where power supplies are, `/sys/class/power_supply`.
    pub power: PathBuf,
    /// What Joel is called in a transcript, so the others are never
    /// called the same.
    pub me: String,
}

/// Why a summary was stopped before it was done.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stop {
    Call,
    Battery,
    Sleep,
}

/// What came of trying to sum a call up once.
enum Tried {
    Summed(String),
    Stopped(Stop),
    /// The model's process found too little memory to load into.
    Short(Short),
    Failed(String),
}

/// How the model's process came to be short of memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Short {
    /// It found too little free, and asked for none.
    Unasked,
    /// It had cache asked for, and was short still.
    Spent,
}

impl Short {
    /// How long the summary waits before its next try.
    const fn waits(self) -> Duration {
        match self {
            Self::Unasked => AFTER_FAILING,
            Self::Spent => AFTER_ASKING,
        }
    }

    /// What the journal says the wait follows.
    const fn said(self) -> &'static str {
        match self {
            Self::Unasked => "no cache asked for",
            Self::Spent => "a round of asks for cache having left it short",
        }
    }
}

/// Why a model is asked no more for a while.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum After {
    /// It was short of memory.
    Short(Short),
    /// It failed. The larger rests after a failure only where the
    /// call had a smaller one to go to; otherwise its failure is the
    /// call's own, and waits as one.
    Failure(Which),
}

impl After {
    /// What the journal says a wait follows.
    const fn said(self) -> &'static str {
        match self {
            Self::Short(short) => short.said(),
            Self::Failure(Which::Larger) => "the larger model having failed",
            Self::Failure(Which::Smaller) => "the smaller model having failed",
        }
    }

    /// Whether a rest after this stands for the next call too: a
    /// round of asks and the larger's failure each cost what runs in
    /// the background its cache, whichever call is next.
    const fn outlasts_its_call(self) -> bool {
        matches!(
            self,
            Self::Short(Short::Spent) | Self::Failure(Which::Larger)
        )
    }
}

/// A model asked no more for a while: until when, and why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rest {
    until: Instant,
    after: After,
}

impl Rest {
    /// A rest that begins now and lasts `waits`.
    fn begun(waits: Duration, after: After) -> Self {
        Self {
            until: Instant::now() + waits,
            after,
        }
    }

    /// This rest, while it isn't over.
    fn standing(self) -> Option<Self> {
        (Instant::now() < self.until).then_some(self)
    }

    /// How many minutes are left of it, a begun one counted whole.
    fn minutes(self) -> u64 {
        let left = self.until.saturating_duration_since(Instant::now());
        left.as_secs().div_ceil(60)
    }

    /// This rest or `other`, whichever is over sooner.
    fn or_sooner(self, other: Self) -> Self {
        if other.until < self.until {
            other
        } else {
            self
        }
    }
}

/// The rests the two models are in.
#[derive(Default)]
struct Rests {
    larger: Option<Rest>,
    smaller: Option<Rest>,
}

impl Rests {
    /// Ends, for the next call, a rest that follows a look that asked
    /// for no cache: another look costs nothing, and memory may have
    /// come free while the last call was summed up. A round of asks
    /// cost what runs in the background its cache, so it's followed by
    /// none whichever call is next, and so did a load of the larger
    /// that then failed. The rest after the smaller's failure ends
    /// with the call as well, whose own count it was.
    fn for_the_next_call(&mut self) {
        for rest in [&mut self.larger, &mut self.smaller] {
            *rest = rest.filter(|rest| rest.after.outlasts_its_call());
        }
    }

    /// Whether a call that waits on these waits for memory: either
    /// model's rest, while it stands, is for want of it. So a call
    /// whose larger model is short and whose smaller then failed is
    /// still told as waiting for memory, which it is, the smaller's
    /// failures being no count of the call's; one whose models both
    /// failed isn't.
    fn for_memory(&self) -> bool {
        [self.larger, self.smaller]
            .into_iter()
            .flatten()
            .filter_map(Rest::standing)
            .any(|rest| matches!(rest.after, After::Short(_)))
    }
}

/// The `rest` a model begins where `tried`, what came of asking it,
/// is that it was short of memory; otherwise its rest is ended, and
/// what came of the try is the turn's own end.
fn rested(rest: &mut Option<Rest>, tried: Tried) -> Result<Rest, Turn> {
    *rest = None;
    match tried {
        Tried::Short(short) => Ok(*rest.insert(Rest::begun(short.waits(), After::Short(short)))),
        Tried::Summed(written) => Err(Turn::Summed(written)),
        Tried::Stopped(stop) => Err(Turn::Stopped(stop)),
        Tried::Failed(why) => Err(Turn::Failed(why)),
    }
}

/// Which of the two models a turn asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Which {
    Larger,
    Smaller,
}

/// What came of one turn of a call at the models.
#[derive(Debug, PartialEq)]
enum Turn {
    Summed(String),
    Stopped(Stop),
    /// Neither model summed it up, and the call waits out this rest,
    /// the first to be over of the models' it may still turn to. It's
    /// over already where the other model's try outlasted it, and
    /// then the next turn, which asks that model, is taken at once.
    Waits(Rest),
    Failed(String),
}

/// How often the models have failed the call being summed up.
#[derive(Debug, Default, PartialEq, Eq)]
struct Failures {
    /// The failures that are the call's own, which it's given up on
    /// after `TRIES` of: each of the larger's, and each of the
    /// smaller's once the larger has failed as well.
    call: u32,
    /// The smaller's, which it's asked no more for this call after
    /// `TRIES` of.
    smaller: u32,
}

/// One turn of a call at the models, each asked through `ask` unless
/// it's in a rest, `smaller` saying whether there's a smaller one. The
/// larger is asked first. Where it's short of memory, or fails, the
/// call goes to the smaller, unless that has failed this call as often
/// as a call's own tries.
///
/// The larger's failure is the call's own, counted in `failed`, and
/// the turn ends as failed unless the smaller then sums the call up.
/// With a smaller to go to, it rests the larger as long as a round of
/// asks does, since the same model tried again died the same way.
///
/// The smaller's failure rests it as long as a failed try waits. Where
/// the larger was only short of memory, it's the call's wait for the
/// larger and no failure of the call, which isn't given up on for a
/// model it was only lent. Where the larger has failed too, nothing
/// the call could wait for comes by itself, so it's the call's own.
fn turn(
    rests: &mut Rests,
    failed: &mut Failures,
    smaller: bool,
    mut ask: impl FnMut(Which) -> Tried,
) -> Turn {
    let lent = smaller && failed.smaller < TRIES;
    let mut died = None;
    let (why, larger) = match rests.larger.and_then(Rest::standing) {
        Some(rest) => (
            format!(
                "is asked no more for {} min, {}",
                rest.minutes(),
                rest.after.said()
            ),
            rest,
        ),
        None => match ask(Which::Larger) {
            Tried::Failed(why) => {
                failed.call += 1;
                rests.larger = None;
                if !lent {
                    return Turn::Failed(why);
                }
                let rest = Rest::begun(AFTER_DYING, After::Failure(Which::Larger));
                rests.larger = Some(rest);
                let said = format!("failed ({why})");
                died = Some(why);
                (said, rest)
            }
            tried => match rested(&mut rests.larger, tried) {
                Ok(rest) => (
                    format!("has no memory to load into, {}", rest.after.said()),
                    rest,
                ),
                Err(ended) => return ended,
            },
        },
    };
    // What the turn ends as where the smaller doesn't sum the call up
    // and the call waits out `rest`: the larger's failure this turn,
    // where there was one.
    let unsummed = |rest| died.map_or(Turn::Waits(rest), Turn::Failed);
    if !lent {
        return unsummed(larger);
    }
    if let Some(smaller) = rests.smaller.and_then(Rest::standing) {
        return unsummed(larger.or_sooner(smaller));
    }
    eprintln!("call-transcripts: the larger model {why}, so the call goes to the smaller one");
    match rested(&mut rests.smaller, ask(Which::Smaller)) {
        Ok(smaller) => unsummed(larger.or_sooner(smaller)),
        Err(Turn::Failed(why)) => {
            failed.smaller += 1;
            eprintln!(
                "call-transcripts: summing up with the smaller model failed ({}): {why}",
                failed.smaller
            );
            let waits = if failed.smaller < TRIES {
                let smaller = Rest::begun(AFTER_FAILING, After::Failure(Which::Smaller));
                larger.or_sooner(*rests.smaller.insert(smaller))
            } else {
                larger
            };
            if larger.after == After::Failure(Which::Larger) {
                failed.call += 1;
                Turn::Failed(why)
            } else {
                Turn::Waits(waits)
            }
        }
        Err(ended) => ended,
    }
}

/// The notice that a call's summary waits for memory, raised once its
/// rests for memory come to `TOLD_AFTER` and withdrawn once the call
/// is summed up or given up on, so it never stays saying so; how long
/// the call has rested for memory, as this run of the daemon counts
/// it, in all and since `STILL_AFTER` after Joel was told; and whether
/// the daemon has said, as it sums this call up, that it waits still.
/// The rests are counted and not the time since the first, so a call
/// held meanwhile by another call or the charger isn't told at the
/// first look after it.
#[derive(Default)]
struct Waiting {
    rested: Duration,
    rested_late: Duration,
    shown: Option<notices::Shown>,
    said_still: bool,
}

impl Waiting {
    /// Takes a wait of the call `record`, as a `rest` of its models'
    /// `rests` begins at `at`. Only a wait for memory counts, whichever
    /// model's it is: Joel is told once it's long, and the daemon says
    /// it, on stderr with the call and as its own pain without, once
    /// it stands long after that. A wait on failures alone is the
    /// failed tries', said as they fail.
    fn waits(&mut self, rests: &Rests, rest: Duration, owed: &mut Owed, record: &Record, at: u64) {
        if !rests.for_memory() {
            return;
        }
        if self.tells(rest, owed, &record.key, at) {
            self.say(record);
        }
        let told = owed.told_it_waits(&record.key, record.ended.unwrap_or(record.started));
        if let Some(hours) = self.still(rest, told, at) {
            eprintln!(
                "call-transcripts: the summary of {} still waits for memory, {hours} h after \
                 Joel was told it waits",
                record.key
            );
            pain::say(Pain::StillWaits);
        }
    }

    /// Whether the daemon says now, as a `rest` for memory begins at
    /// `at`, that the call waits still, and then how many whole hours
    /// it is since Joel was `told` it waits. It's said once as a call
    /// is summed up, where he was told `STILL_AFTER` ago or longer and
    /// the rests for memory begun since then, before this one, come to
    /// `TOLD_AFTER`: so one turn-back after a night asleep says
    /// nothing, and half an hour of them does. `told` is kept across
    /// runs (owed.rs), so a daemon an update restarted says it too,
    /// half an hour of rests into its run, and each run that finds it
    /// so says it once.
    fn still(&mut self, rest: Duration, told: Option<u64>, at: u64) -> Option<u64> {
        let since = Duration::from_millis(at.saturating_sub(told?));
        if since < STILL_AFTER {
            return None;
        }
        let long = self.rested_late >= TOLD_AFTER;
        self.rested_late += rest;
        (long && !std::mem::replace(&mut self.said_still, true)).then_some(since.as_secs() / 3600)
    }

    /// Whether Joel is told now that `call` waits for memory, as a
    /// `rest` for it begins at `at`: where the rests before this one
    /// come to `TOLD_AFTER`, and `owed` holds that he wasn't told of
    /// it before, in this run or an earlier one. `owed` is asked last,
    /// since asking it keeps that he's told.
    fn tells(&mut self, rest: Duration, owed: &mut Owed, call: &str, at: u64) -> bool {
        let long = self.rested >= TOLD_AFTER;
        self.rested += rest;
        long && owed.waits(call, at)
    }

    /// Says the wait, unless it's said already.
    fn say(&mut self, record: &Record) {
        if self.shown.is_some() {
            return;
        }
        let transcript = record.transcript.clone();
        let notice = notices::waits_for_memory(&record.title);
        self.shown = Some(notices::show(&notice, move |chosen| {
            if let ("transcript" | "default", Some(file)) = (chosen, &transcript) {
                notices::open(file);
            }
        }));
    }
}

impl Drop for Waiting {
    fn drop(&mut self) {
        if let Some(shown) = &self.shown {
            shown.withdraw();
        }
    }
}

/// What came of a try whose summary `summed` so and whose model's
/// process ended with `code`: a summary whatever the process then did,
/// and otherwise what the process said of memory by how it ended, or a
/// failure.
fn tried(summed: Result<String, String>, code: Option<i32>) -> Tried {
    let ended_with = |exit: terminal_kit::Exit| code == Some(i32::from(exit.code()));
    match summed {
        Ok(written) => Tried::Summed(written),
        Err(_) if ended_with(SHORT_OF_MEMORY) => Tried::Short(Short::Unasked),
        Err(_) if ended_with(ASKS_SPENT) => Tried::Short(Short::Spent),
        Err(why) => Tried::Failed(why),
    }
}

/// The calls to sum up: those whose keys come as they end or are asked
/// for again, those waiting their turn, and what's owed (owed.rs); and
/// the rests one call's tries leave the models in for the next.
struct Calls<'a> {
    keys: &'a Receiver<String>,
    queued: Vec<String>,
    owed: Owed,
    rests: Rests,
}

impl Calls<'_> {
    /// Takes a key that came: asked for, so no longer given up on, and
    /// queued unless it is already or is the call being summed up.
    fn came(&mut self, key: String, summing: Option<&str>) {
        self.owed.asked(&key, now());
        if !self.queued.contains(&key) && summing != Some(key.as_str()) {
            self.queued.push(key);
        }
    }

    /// Queues the calls `book` shows are owed a summary at `now`, while
    /// none is queued. With no `summarizer` nothing is taken up, so a
    /// call ended without one is owed its summary once there's one, and
    /// is said to be written down as it ends alone, not at every start.
    fn take_up(&mut self, summarizer: bool, book: &Book, now: u64) {
        if !summarizer || !self.queued.is_empty() {
            return;
        }
        self.queued = self.owed.take_up(book, now);
        for key in &self.queued {
            eprintln!("call-transcripts: {key} is owed a summary, and is taken up");
        }
    }

    /// Keeps, for the runs after this one, what became of the call
    /// `key` at `now`.
    fn settle(&mut self, key: &str, ended: Ended, now: u64) {
        match ended {
            Ended::Settled => self.owed.summed(key, now),
            Ended::GivenUp { can_pass } => self.owed.gave_up(key, now, can_pass),
            Ended::Closed => {}
        }
    }
}

/// What became of a call the summarizer was given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ended {
    /// It's summed up, or will be asked for again by itself.
    Settled,
    /// It was given up on, and Joel told, for a cause that can pass or
    /// one that can't.
    GivenUp { can_pass: bool },
    /// No more keys can come, the daemon ending.
    Closed,
}

/// Sums up every call whose key comes, and every call the book shows
/// is owed a summary, until no more can come.
pub fn run(summarizer: &Summarizer, book: &Shared, keys: &Receiver<String>, again: &Sender<Job>) {
    let mut calls = Calls {
        keys,
        queued: Vec::new(),
        owed: Owed::read(owed::file(), now()),
        rests: Rests::default(),
    };
    loop {
        calls.take_up(summarizer.program.is_some(), &book.lock(), now());
        if calls.queued.is_empty() {
            match keys.recv_timeout(TAKE_UP) {
                Ok(key) => calls.came(key, None),
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
        while let Ok(key) = keys.try_recv() {
            calls.came(key, None);
        }
        let key = calls.queued.remove(0);
        if let Some(program) = &summarizer.program {
            let ended = sum_up(summarizer, program, book, &key, &mut calls, again);
            calls.settle(&key, ended, now());
            if ended == Ended::Closed {
                return;
            }
        } else if let Ok((record, _)) = readable(book, &key, again) {
            written_down(&record);
        }
    }
}

/// The call's record and transcript, when it's to be given to the model.
/// A transcript that can't be read can't pass, so it offers no Try
/// Again; a call with too little said is told so, with no model asked;
/// and one whose file holds a summary already is summed up, since a call
/// can be asked about twice as it's rejoined, and a rejoin with more
/// said writes it again with none.
fn readable(book: &Shared, key: &str, again: &Sender<Job>) -> Result<(Record, String), Ended> {
    let record = book.lock().record(key).cloned().ok_or(Ended::Settled)?;
    let file = record.transcript.clone().ok_or(Ended::Settled)?;
    let read = std::fs::read_to_string(file);
    if read
        .as_ref()
        .is_ok_and(|file| filed::summary(file).is_some())
    {
        eprintln!("call-transcripts: {key} is summed up already");
        return Err(Ended::Settled);
    }
    match read.map(|text| filed::transcript(&text).to_owned()) {
        Ok(text) => match said::in_place_of_a_summary(&text) {
            Some(written) => {
                eprintln!("call-transcripts: {key} isn't summed up: {written}");
                Err(keep(book, &record, written, &text, again))
            }
            None => Ok((record, text)),
        },
        Err(why) => {
            let why = format!("Its transcript can't be read: {why}");
            not_summed_up(&record, &why, false, again);
            Err(Ended::GivenUp { can_pass: false })
        }
    }
}

/// Sums the call `key` up, waiting as the manners say and trying again
/// after a stop or a failure, keys that come meanwhile being queued. It
/// waits too while the call is written, rejoined, and reads the
/// transcript again for each try, so a try is of the whole call as it
/// stands.
fn sum_up(
    summarizer: &Summarizer,
    program: &Path,
    book: &Shared,
    call: &str,
    calls: &mut Calls,
    again: &Sender<Job>,
) -> Ended {
    let mut failed = Failures::default();
    let mut not_before = Instant::now();
    let mut waiting = Waiting::default();
    let mut held = None;
    calls.rests.for_the_next_call();
    loop {
        // Waiting, on a call, the charger or a time, takes the keys that
        // come meanwhile, so none is lost. What it waits on other than
        // a time is said once as the wait begins: a model's rest is
        // said as it's set, and the minutes after a failed try or a
        // sleep by the line that says the try failed or stopped.
        loop {
            let written = book.lock().record(call).is_some_and(|now| now.transcribing);
            let holds = held_by(summarizer.stop(), written);
            if let Some(what) = begun(holds, held) {
                eprintln!("call-transcripts: the summary of {call} waits for {what}");
            }
            held = holds;
            if held.is_none() && Instant::now() >= not_before {
                break;
            }
            match calls.keys.recv_timeout(LOOK) {
                Ok(key) => calls.came(key, Some(call)),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return Ended::Closed,
            }
        }
        let (record, text) = match readable(book, call, again) {
            Ok(read) => read,
            Err(ended) => return ended,
        };
        eprintln!("call-transcripts: summing up {call}");
        let them = record.them(&summarizer.me);
        let smaller = summarizer.smaller.as_deref();
        let turned = turn(&mut calls.rests, &mut failed, smaller.is_some(), |which| {
            let (program, how) = match (which, smaller) {
                (Which::Smaller, Some(smaller)) => (smaller, summary::HOW_MADE_BY_THE_SMALLER),
                _ => (program, summary::HOW_MADE),
            };
            told(summarizer.try_once(program, how, &record.title, them.as_deref(), &text))
        });
        match turned {
            Turn::Summed(written) => return keep(book, &record, &written, &text, again),
            Turn::Stopped(stop) => {
                eprintln!("call-transcripts: summing up stopped, {stop:?}");
                if stop == Stop::Sleep {
                    not_before = Instant::now() + AFTER_SLEEP;
                }
            }
            Turn::Waits(rest) => {
                // Until the first of the models may be asked again,
                // which is now where its rest is over already. Only a
                // wait for memory is told in the notice, whichever
                // model's it is: a wait on failures alone is the
                // failed tries', told if the call is given up on.
                if let Some(rest) = rest.standing() {
                    eprintln!(
                        "call-transcripts: summing up waits {} min{}, {}",
                        rest.minutes(),
                        if matches!(rest.after, After::Short(_)) {
                            " for memory"
                        } else {
                            ""
                        },
                        rest.after.said()
                    );
                    let whole = Duration::from_mins(rest.minutes());
                    waiting.waits(&calls.rests, whole, &mut calls.owed, &record, now());
                    not_before = rest.until;
                }
            }
            Turn::Failed(why) => {
                let failures = failed.call;
                eprintln!("call-transcripts: summing up failed ({failures}): {why}");
                if failures >= TRIES {
                    not_summed_up(&record, &why, true, again);
                    return Ended::GivenUp { can_pass: true };
                }
                not_before = Instant::now() + AFTER_FAILING;
            }
        }
    }
}

/// What a call's summary waits for before it's begun, apart from a
/// time, as the journal says it: the summarizer's `stop`, or the call
/// being `written` still, rejoined.
const fn held_by(stop: Option<Stop>, written: bool) -> Option<&'static str> {
    match (stop, written) {
        (Some(Stop::Call), _) => Some("the call that's on to end"),
        (Some(Stop::Battery), _) => Some("the charger"),
        (Some(Stop::Sleep), _) => Some("the laptop to wake"),
        (None, true) => Some("the call to be written down"),
        (None, false) => None,
    }
}

/// What a wait `holds` for, where that isn't what it was `held` for a
/// look ago: the wait has begun or changed, so it's said, once, and
/// not again at each look while it stands.
fn begun(holds: Option<&'static str>, held: Option<&'static str>) -> Option<&'static str> {
    holds.filter(|_| holds != held)
}

impl Summarizer {
    /// Why the summarizer mustn't run now, if it mustn't.
    fn stop(&self) -> Option<Stop> {
        if self.calling.load(Ordering::SeqCst) {
            Some(Stop::Call)
        } else if !on_mains(&self.power) {
            Some(Stop::Battery)
        } else {
            None
        }
    }

    /// Sums the call up once with a model of its own, holding off sleep
    /// while it does, the summary saying `how` it was made.
    fn try_once(
        &self,
        program: &Path,
        how: &str,
        title: &str,
        them: Option<&str>,
        text: &str,
    ) -> Tried {
        let sleep = match Sleep::hold() {
            Ok(sleep) => sleep,
            Err(why) => return Tried::Failed(why),
        };
        let mut model = match Model::start(program) {
            Ok(model) => model,
            Err(why) => return Tried::Failed(why),
        };
        let mut stopped = None;
        let mut asked = (0, 0);
        let summed = summary::summarize_as(
            &mut |prompt, tokens| {
                asked = (asked.0 + 1, prompt.len());
                model.ask(prompt, tokens, &mut || {
                    let stop = self
                        .stop()
                        .or_else(|| sleep.coming().then_some(Stop::Sleep));
                    stopped = stopped.or(stop);
                    stop.is_some()
                })
            },
            how,
            title,
            Some(&self.me),
            them,
            text,
        );
        if let Some(stop) = stopped {
            // Killed at once, mid-answer, so the GPU is free before the
            // call needs it or the laptop sleeps.
            drop(model);
            return Tried::Stopped(stop);
        }
        let tried = tried(summed, model.end());
        if let (Tried::Failed(_), Some(sent)) = (&tried, last_sent(asked.0, asked.1)) {
            eprintln!("call-transcripts: the summarizer's try failed after {sent}");
        }
        tried
    }
}

/// A try as it ended, a failed one said to the journal as the daemon's
/// own failure, whichever model's it was and however it failed. One
/// that waits for memory or was stopped is no failure.
fn told(tried: Tried) -> Tried {
    if matches!(tried, Tried::Failed(_)) {
        pain::say(Pain::SummaryFailed);
    }
    tried
}

/// The last of a call's questions a try sent its model, and how long
/// that one was, for the journal alone, or nothing where none was
/// sent. The questions come in one order, so two failures after the
/// same one are the call's or the model's doing, and after different
/// ones the machine's. The first is sent while the model still loads,
/// so a failure after it may be the load's: "the summarizer loaded
/// in" having been said or not tells the two apart.
fn last_sent(question: u32, bytes: usize) -> Option<String> {
    (question > 0).then(|| format!("its question {question}, of {bytes} bytes, was sent"))
}

/// Whether the laptop runs from the wall: a supply in `power` says it's
/// online, or none says either way, as on a machine with no battery.
pub fn on_mains(power: &Path) -> bool {
    let Ok(supplies) = std::fs::read_dir(power) else {
        return true;
    };
    let online: Vec<String> = supplies
        .filter_map(|supply| std::fs::read_to_string(supply.ok()?.path().join("online")).ok())
        .collect();
    online.is_empty() || online.iter().any(|said| said.trim() == "1")
}

/// The summarizer's model, in its own process.
struct Model {
    child: Child,
    input: Option<ChildStdin>,
    answers: Receiver<String>,
}

impl Model {
    fn start(program: &Path) -> Result<Self, String> {
        let mut child = Command::new(program)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|why| format!("{} wouldn't start: {why}", program.display()))?;
        let input = child.stdin.take();
        let output = child.stdout.take().ok_or("the summarizer has no output")?;
        let (said, answers) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines() {
                let Ok(line) = line else { break };
                if said.send(line).is_err() {
                    break;
                }
            }
        });
        Ok(Self {
            child,
            input,
            answers,
        })
    }

    /// The model's answer to `prompt`, at most `tokens` long, given up on
    /// as soon as `stop` says to.
    fn ask(
        &mut self,
        prompt: &str,
        tokens: usize,
        stop: &mut dyn FnMut() -> bool,
    ) -> Result<String, String> {
        if stop() {
            return Err("stopped".to_owned());
        }
        let input = self.input.as_mut().ok_or("the summarizer has ended")?;
        writeln!(input, "{}", json!({ "prompt": prompt, "tokens": tokens }))
            .and_then(|()| input.flush())
            .map_err(|why| format!("the summarizer ended: {why}"))?;
        loop {
            match self.answers.recv_timeout(Duration::from_secs(1)) {
                Ok(line) => {
                    let answer: Value = serde_json::from_str(&line)
                        .map_err(|why| format!("the summarizer's answer isn't JSON: {why}"))?;
                    return Ok(answer["answer"].as_str().unwrap_or_default().to_owned());
                }
                Err(RecvTimeoutError::Timeout) if stop() => return Err("stopped".to_owned()),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => {
                    return Err("the summarizer ended before it answered".to_owned());
                }
            }
        }
    }

    /// Lets the model go, told it's asked no more, which it hears once
    /// it's done answering; gives how its process ended.
    fn end(mut self) -> Option<i32> {
        drop(self.input.take());
        self.child.wait().ok()?.code()
    }
}

impl Drop for Model {
    /// Ends the model's process at once, mid-answer or not; one that
    /// already ended is only reaped.
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// A delay on sleep held through logind while the summarizer runs, and
/// the word that sleep is coming, from logind's `PrepareForSleep`.
struct Sleep {
    /// systemd-inhibit, holding the delay until its input ends.
    held: Child,
    /// gdbus, saying each of logind's signals a line.
    heard: Child,
    coming: Arc<AtomicBool>,
}

impl Sleep {
    fn hold() -> Result<Self, String> {
        let held = Command::new("systemd-inhibit")
            .args([
                "--what=sleep",
                "--mode=delay",
                "--who=Calls",
                "--why=Summing up a call",
                "cat",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .map_err(|why| format!("systemd-inhibit wouldn't start: {why}"))?;
        let mut heard = Command::new("gdbus")
            .args([
                "monitor",
                "--system",
                "--dest",
                "org.freedesktop.login1",
                "--object-path",
                "/org/freedesktop/login1",
            ])
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|why| format!("gdbus wouldn't start: {why}"))?;
        let output = heard.stdout.take().ok_or("gdbus has no output")?;
        let coming = Arc::new(AtomicBool::new(false));
        let told = Arc::clone(&coming);
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines() {
                let Ok(line) = line else { break };
                if sleeps(&line) {
                    told.store(true, Ordering::SeqCst);
                }
            }
        });
        Ok(Self {
            held,
            heard,
            coming,
        })
    }

    /// Whether logind has said the laptop is about to sleep.
    fn coming(&self) -> bool {
        self.coming.load(Ordering::SeqCst)
    }
}

impl Drop for Sleep {
    fn drop(&mut self) {
        // Its input ending ends cat, and systemd-inhibit lets the delay go.
        drop(self.held.stdin.take());
        let _ = self.held.wait();
        let _ = self.heard.kill();
        let _ = self.heard.wait();
    }
}

/// Whether a line of gdbus's is logind saying the laptop is about to
/// sleep, rather than that it's woken.
fn sleeps(line: &str) -> bool {
    line.contains("org.freedesktop.login1.Manager.PrepareForSleep (true")
}

/// Says a call couldn't be summed up, and why, offering Try Again when
/// the cause can pass and the transcript either way.
fn not_summed_up(record: &Record, why: &str, can_pass: bool, again: &Sender<Job>) {
    eprintln!("call-transcripts: {} wasn't summed up: {why}", record.key);
    pain::say(Pain::NotSummed);
    let notice = notices::not_summed_up(&record.title, why, can_pass);
    let (key, again) = (record.key.clone(), again.clone());
    let transcript = record.transcript.clone();
    notices::show(&notice, move |chosen| match chosen {
        "again" => {
            let _ = again.send(Job::SumUp { key });
        }
        "transcript" => {
            if let Some(file) = transcript {
                notices::open(&file);
            }
        }
        _ => {}
    });
}

/// Writes `written` as the call's summary, over its transcript in its
/// one file, says it's ready, and puts it in the call's record. The
/// transcript is read and the file written under the book's lock, as
/// the transcript writes it, so neither loses what the other wrote.
///
/// A summary is kept only while the transcript is still `summed`, the
/// one it was made from, since one of part of a call reads as the whole.
/// A call rejoined meanwhile is summed up again once it ends, or once
/// it's found it can't be recorded (follow.rs); one that went on, its
/// rejoin over before this summary was done, is asked about again now.
/// A summary.md from before goes, the file holding the summary now. A
/// disk with no room can pass, as room is made, so failing to write
/// offers Try Again.
fn keep(book: &Shared, record: &Record, written: &str, summed: &str, again: &Sender<Job>) -> Ended {
    match filed_away(book, record, written, summed) {
        Filed::Rejoined => eprintln!(
            "call-transcripts: {} was rejoined while summed up",
            record.key
        ),
        Filed::WentOn => {
            eprintln!("call-transcripts: {} went on while summed up", record.key);
            let key = record.key.clone();
            let _ = again.send(Job::SumUp { key });
        }
        Filed::Failed { why, can_pass } => {
            not_summed_up(record, &why, can_pass, again);
            return Ended::GivenUp { can_pass };
        }
        Filed::Kept => {
            eprintln!("call-transcripts: {} summed up", record.key);
            tell(&record.title, written, &record.folder.join(TRANSCRIPT));
        }
    }
    Ended::Settled
}

/// What became of a summary [`filed_away`] was given.
#[derive(Debug, PartialEq, Eq)]
enum Filed {
    /// The call is on again, rejoined, and is summed up once it ends.
    Rejoined,
    /// The call went on after the summary was made, and is summed up
    /// again.
    WentOn,
    /// The call's file couldn't be read or written, for the reason given;
    /// a disk with no room can pass, as room is made, but a file that
    /// can't be read can't, as [`readable`] says.
    Failed { why: String, can_pass: bool },
    /// The summary is in the call's file and its record.
    Kept,
}

/// Writes `written` into the call's one file and record, under the
/// book's lock, as [`keep`] says, and says what became of it, leaving
/// [`keep`] to tell Joel.
fn filed_away(book: &Shared, record: &Record, written: &str, summed: &str) -> Filed {
    let file = record.folder.join(TRANSCRIPT);
    let mut book = book.lock();
    let now = book.record(&record.key).cloned();
    // Rejoined and on, it's summed up once it ends, even before it's
    // said anything more.
    if now.as_ref().is_some_and(|now| now.transcribing) {
        return Filed::Rejoined;
    }
    let title = now.as_ref().map_or(&record.title, |now| &now.title);
    let text = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        Err(why) => {
            let why = format!("{} couldn't be read: {why}", file.display());
            return Filed::Failed {
                why,
                can_pass: false,
            };
        }
    };
    let Some(whole) = filed::summed(&text, title, written, summed) else {
        return Filed::WentOn;
    };
    if let Err(why) = write_whole(&file, &whole) {
        let why = format!("{} couldn't be written: {why}", file.display());
        return Filed::Failed {
            why,
            can_pass: true,
        };
    }
    let before = record.folder.join(SUMMARY);
    if let Err(why) = std::fs::remove_file(&before)
        && why.kind() != std::io::ErrorKind::NotFound
    {
        eprintln!("call-transcripts: removing {}: {why}", before.display());
    }
    if let Some(now) = now {
        book.put(Record {
            summary: filed::summary(&whole),
            ..now
        });
    }
    Filed::Kept
}

/// Says a call is written down, with no summarizer to sum it up, in a
/// notice that opens its transcript.
fn written_down(record: &Record) {
    eprintln!(
        "call-transcripts: {} is written down, with no summary",
        record.key
    );
    let transcript = record.transcript.clone();
    notices::show(&notices::written_down(&record.title), move |chosen| {
        if let ("transcript" | "default", Some(file)) = (chosen, &transcript) {
            notices::open(file);
        }
    });
}

/// Says a call's summary is ready, in a notice whose Read It opens it.
fn tell(title: &str, written: &str, file: &Path) {
    // The summary's first quote, or its first line when it has none,
    // without a bullet's marker, since a notice's line is no list; a
    // heading only repeats the notice's own.
    let lines = || written.lines().map(str::trim).filter(|l| !l.is_empty());
    let first = lines()
        .find(|line| line.starts_with("- "))
        .or_else(|| lines().find(|line| !line.starts_with('#')))
        .unwrap_or_default()
        .trim_start_matches(['-', '*', ' '])
        .to_owned();
    let file = file.to_owned();
    notices::show(&notices::summed_up(title, &first), move |chosen| {
        if chosen == "read" {
            notices::open(&file);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unheard;

    fn supplies(online: &[(&str, &str)]) -> tempfile::TempDir {
        let power = tempfile::tempdir().unwrap();
        for (name, said) in online {
            let supply = power.path().join(name);
            std::fs::create_dir(&supply).unwrap();
            std::fs::write(supply.join("online"), said).unwrap();
        }
        power
    }

    const SAID: &str = "# Transcript\n\n**Joel**, 0:00: Can we move it?\n";
    const SUMMED: &str = "# Planning\n\n- Joel: \"move it\" [0:00]";
    const MINUTE: u64 = 60 * 1000;
    const HOUR: u64 = 60 * MINUTE;

    /// A call that ended, in a folder of its own under `calls`, written
    /// down with its summary still to come and a summary.md left from
    /// before beside it, and the book holding it.
    fn ended(calls: &Path) -> (Shared, Record) {
        let record = Record {
            key: "call:e1".to_owned(),
            title: "Planning".to_owned(),
            started: 10,
            ended: Some(20),
            event: Some("e1".to_owned()),
            person: None,
            account: None,
            people: Vec::new(),
            known: None,
            folder: calls.join("call-e1"),
            transcript: None,
            opening: None,
            summary: None,
            transcribing: false,
        };
        let mut book = crate::book::Book::default();
        book.put(record.clone());
        let file = filed::whole("Planning", None, SAID);
        std::fs::write(record.folder.join(TRANSCRIPT), file).unwrap();
        std::fs::write(record.folder.join(SUMMARY), "# Planning\n\n- old\n").unwrap();
        (Shared::new(book), record)
    }

    fn file(record: &Record) -> String {
        std::fs::read_to_string(record.folder.join(TRANSCRIPT)).unwrap()
    }

    #[test]
    fn a_summary_of_the_whole_call_goes_in_its_file_and_record_and_summary_md_goes() {
        let calls = tempfile::tempdir().unwrap();
        let (book, record) = ended(calls.path());
        let summed = filed::transcript(&file(&record)).to_owned();
        assert_eq!(filed_away(&book, &record, SUMMED, &summed), Filed::Kept);
        assert_eq!(
            filed::summary(&file(&record)).as_deref(),
            Some("- Joel: \"move it\" [0:00]"),
            "the file holds the summary"
        );
        assert_eq!(
            filed::transcript(&file(&record)),
            summed,
            "over the same words"
        );
        assert!(
            !record.folder.join(SUMMARY).exists(),
            "summary.md from before is removed"
        );
        let held = book.lock().record(&record.key).unwrap().summary.clone();
        assert_eq!(
            held.as_deref(),
            Some("- Joel: \"move it\" [0:00]"),
            "the record holds it"
        );
        let (again, _asked) = mpsc::channel();
        assert_eq!(
            readable(&book, &record.key, &again).err(),
            Some(Ended::Settled),
            "a call summed up already, asked about twice, was given to the model again, \
             or given up on"
        );
    }

    #[test]
    fn a_summary_of_a_call_rejoined_or_gone_on_is_not_kept() {
        let calls = tempfile::tempdir().unwrap();
        let (book, record) = ended(calls.path());
        let before = file(&record);
        let summed = filed::transcript(&before).to_owned();
        let went_on = "## Transcript\n\n**Joel**, 0:00: Can we move it to Friday?\n";
        assert_eq!(
            filed_away(&book, &record, SUMMED, went_on),
            Filed::WentOn,
            "summed from words the call has since gone past"
        );
        assert_eq!(file(&record), before, "a call gone on keeps its file");
        let (again, asked) = mpsc::channel();
        assert_eq!(
            keep(&book, &record, SUMMED, went_on, &again),
            Ended::Settled,
            "a call gone on, asked about again by itself, was given up on"
        );
        assert!(
            matches!(asked.try_recv(), Ok(Job::SumUp { key }) if key == record.key),
            "a call gone on wasn't asked to be summed up again"
        );
        let rejoined = Record {
            transcribing: true,
            ..record.clone()
        };
        book.lock().put(rejoined);
        assert_eq!(
            keep(&book, &record, SUMMED, &summed, &again),
            Ended::Settled,
            "a rejoined call, summed up once it ends, was given up on"
        );
        assert!(
            asked.try_recv().is_err(),
            "a rejoined call was asked about before its end"
        );
        assert_eq!(filed_away(&book, &record, SUMMED, &summed), Filed::Rejoined);
        assert_eq!(file(&record), before, "a rejoined call keeps its file");
        assert!(
            record.folder.join(SUMMARY).exists(),
            "summary.md stays until a summary takes its place"
        );
    }

    #[test]
    fn a_call_mostly_not_heard_keeps_that_in_place_of_a_summary() {
        let calls = tempfile::tempdir().unwrap();
        let (book, record) = ended(calls.path());
        let file = record.folder.join(TRANSCRIPT);
        let record = Record {
            transcript: Some(file.clone()),
            ..record
        };
        book.lock().put(record.clone());
        let (again, _asked) = mpsc::channel();
        let kept = |said: &str| {
            std::fs::write(&file, filed::whole("Planning", None, said)).unwrap();
            assert_eq!(
                readable(&book, &record.key, &again).err(),
                Some(Ended::Settled),
                "a call with too little heard was given to the model, or given up on"
            );
            filed::summary(&std::fs::read_to_string(&file).unwrap())
        };
        // As the daemon writes it: the note opens the Transcript section.
        let part = unheard::and(None, 0).note();
        let greetings = format!(
            "# Transcript\n\n{part}\n\n**Joel**, 0:01: Hello? Hello.\n\n\
             **Others**, 0:04: Hi. Thank you.\n"
        );
        assert_eq!(
            kept(&greetings).as_deref(),
            Some(said::TOO_LITTLE_HEARD),
            "a call the speech model failed on was kept as one where little was said"
        );
        let none = unheard::and(None, 0).note_with_none_heard();
        assert_eq!(
            kept(&format!("# Transcript\n\n{none}\n")).as_deref(),
            Some(said::NOTHING_HEARD),
            "a call with no line heard was kept as one where part was"
        );
    }

    #[test]
    fn a_file_that_cant_be_read_is_said_to_be_unread() {
        let calls = tempfile::tempdir().unwrap();
        let (book, record) = ended(calls.path());
        std::fs::remove_file(record.folder.join(TRANSCRIPT)).unwrap();
        let Filed::Failed { why, can_pass } = filed_away(&book, &record, SUMMED, SAID) else {
            panic!("a missing file can't take a summary");
        };
        assert!(why.contains("couldn't be read"), "said as unread: {why}");
        assert!(!can_pass, "a file that can't be read offered Try Again");
        let unread = Record {
            transcript: Some(record.folder.join(TRANSCRIPT)),
            ..record
        };
        book.lock().put(unread);
        let (again, _asked) = mpsc::channel();
        let before = pain::said().len();
        assert_eq!(
            readable(&book, "call:e1", &again).err(),
            Some(Ended::GivenUp { can_pass: false }),
            "a call whose transcript can't be read is tried again by itself"
        );
        assert_eq!(
            pain::said()[before..],
            [Pain::NotSummed],
            "a call given up on wasn't said once as the daemon's own failure"
        );
    }

    #[test]
    fn a_try_that_failed_is_said_as_the_daemons_own_failure_and_no_other_ending_is() {
        let before = pain::said().len();
        for unfailed in [
            Tried::Summed("- A line.".to_owned()),
            Tried::Stopped(Stop::Call),
            Tried::Stopped(Stop::Battery),
            Tried::Stopped(Stop::Sleep),
            Tried::Short(Short::Unasked),
            Tried::Short(Short::Spent),
        ] {
            let _ = told(unfailed);
        }
        assert!(
            pain::said()[before..].is_empty(),
            "a try that summed up, was stopped or waits for memory was said as a failure"
        );
        let _ = told(Tried::Failed("it died".to_owned()));
        assert_eq!(
            pain::said()[before..],
            [Pain::SummaryFailed],
            "a try that failed wasn't said once as the daemon's own failure"
        );
    }

    /// The calls to sum up, none queued, keeping what's told in `file`
    /// for a run that began at `began`.
    fn calls<'a>(keys: &'a Receiver<String>, file: &Path, began: u64) -> Calls<'a> {
        Calls {
            keys,
            queued: Vec::new(),
            owed: Owed::read(Some(file.to_owned()), began),
            rests: Rests::default(),
        }
    }

    #[test]
    fn what_became_of_a_call_is_kept_for_the_runs_after() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("summaries.json");
        let (book, record) = ended(folder.path());
        book.lock().put(Record {
            transcript: Some(record.folder.join(TRANSCRIPT)),
            ..record
        });
        let (_asks, keys) = mpsc::channel();
        let now = 20 + 3 * MINUTE;
        let owed_after = |began: u64| {
            let mut next = calls(&keys, &file, began);
            next.take_up(true, &book.lock(), began + MINUTE);
            next.queued
        };
        let mut run = calls(&keys, &file, 0);
        run.take_up(false, &book.lock(), now);
        assert_eq!(
            run.queued,
            <[&str; 0]>::default(),
            "with no summarizer, every call of the week is said to be written down \
             at each start"
        );
        run.take_up(true, &book.lock(), now);
        assert_eq!(run.queued, ["call:e1"]);
        run.settle("call:e1", Ended::GivenUp { can_pass: false }, now);
        assert_eq!(
            owed_after(now),
            <[&str; 0]>::default(),
            "a call given up on is tried, and Joel told, again after a restart"
        );
        run.came("call:e1".to_owned(), None);
        assert_eq!(
            owed_after(now),
            ["call:e1"],
            "a call asked for again stays given up on for the runs after"
        );
        run.settle("call:e1", Ended::GivenUp { can_pass: true }, now);
        run.settle("call:e1", Ended::Settled, now);
        assert_eq!(
            std::fs::read_to_string(&file).unwrap(),
            "{}",
            "a call summed up is still kept as given up on"
        );
    }

    #[test]
    fn how_the_models_process_ended_says_what_a_summary_waits_for() {
        let ended = "the summarizer ended before it answered".to_owned();
        let with = |exit: terminal_kit::Exit| Some(i32::from(exit.code()));
        assert!(
            matches!(
                tried(Err(ended.clone()), with(SHORT_OF_MEMORY)),
                Tried::Short(Short::Unasked)
            ),
            "a model that waits for memory, having asked for none, was a failure or \
             waited as a round of asks does"
        );
        assert!(
            matches!(
                tried(Err(ended.clone()), with(ASKS_SPENT)),
                Tried::Short(Short::Spent)
            ),
            "a round of asks that left the room short is asked again in five minutes, \
             or counted as a failure"
        );
        assert!(
            matches!(
                tried(Err(ended.clone()), with(terminal_kit::Exit::Failed)),
                Tried::Failed(_)
            ),
            "a model that failed waits as one short of memory does, uncounted"
        );
        assert!(
            matches!(tried(Err(ended), None), Tried::Failed(_)),
            "a model a signal ended wasn't a failure"
        );
        assert!(
            matches!(
                tried(Ok("- a summary".to_owned()), with(ASKS_SPENT)),
                Tried::Summed(_)
            ),
            "a summary made was lost to how its model's process then ended"
        );
    }

    /// A summary, a failure and the two shortages, as a model's try
    /// ends in them.
    fn summed() -> Tried {
        Tried::Summed("- a quote".to_owned())
    }

    fn failed() -> Tried {
        Tried::Failed("it died".to_owned())
    }

    fn looked() -> Tried {
        Tried::Short(Short::Unasked)
    }

    fn spent() -> Tried {
        Tried::Short(Short::Spent)
    }

    /// One turn at models whose tries end as `larger` and `smaller`
    /// say, with no smaller model where `smaller` is none: what came of
    /// it, and which were asked, in their order.
    fn turned_with(
        rests: &mut Rests,
        failed: &mut Failures,
        larger: fn() -> Tried,
        smaller: Option<fn() -> Tried>,
    ) -> (Turn, Vec<Which>) {
        let mut asked = Vec::new();
        let turn = turn(rests, failed, smaller.is_some(), |which| {
            asked.push(which);
            match (which, smaller) {
                (Which::Smaller, Some(smaller)) => smaller(),
                _ => larger(),
            }
        });
        (turn, asked)
    }

    /// One such turn with both models, of a call neither has failed.
    fn turned(
        rests: &mut Rests,
        larger: fn() -> Tried,
        smaller: fn() -> Tried,
    ) -> (Turn, Vec<Which>) {
        turned_with(rests, &mut Failures::default(), larger, Some(smaller))
    }

    /// What a turn ends as that the larger model's failure ended.
    fn died() -> Turn {
        Turn::Failed("it died".to_owned())
    }

    #[test]
    fn a_model_short_of_memory_rests_and_one_that_ended_otherwise_doesnt() {
        let mut rest = None;
        let begun = rested(&mut rest, spent()).expect("a round of asks that fell short isn't one");
        assert_eq!(rest, Some(begun), "the rest begun isn't the model's");
        assert_eq!(
            (begun.after, begun.minutes()),
            (After::Short(Short::Spent), 30),
            "a round of asks isn't followed by half an hour's rest"
        );
        assert_eq!(begun.standing(), Some(begun), "a rest just begun is over");
        for (tried, ended) in [
            (summed(), Turn::Summed("- a quote".to_owned())),
            (failed(), Turn::Failed("it died".to_owned())),
            (Tried::Stopped(Stop::Call), Turn::Stopped(Stop::Call)),
        ] {
            let mut rest = Some(begun);
            assert_eq!(
                rested(&mut rest, tried),
                Err(ended),
                "what came of a try that wasn't short of memory isn't the turn's end"
            );
            assert_eq!(
                rest, None,
                "a model that wasn't short of memory is kept in its rest"
            );
        }
        let over = Rest::begun(Duration::ZERO, After::Short(Short::Spent));
        assert_eq!(over.standing(), None, "a rest that's over still stands");
        assert_eq!(
            (begun.or_sooner(over), over.or_sooner(begun)),
            (over, over),
            "the later of two rests is the one over sooner"
        );
    }

    #[test]
    fn the_next_call_looks_again_after_a_look_and_spends_no_round_after_a_round() {
        let rest = |minutes, short| Some(Rest::begun(Duration::from_mins(minutes), short));
        let mut rests = Rests {
            larger: rest(30, After::Short(Short::Spent)),
            smaller: rest(5, After::Short(Short::Unasked)),
        };
        rests.for_the_next_call();
        assert_eq!(
            rests.smaller, None,
            "a look that asked for nothing keeps the next call from looking"
        );
        assert!(
            rests.larger.is_some(),
            "a round of asks is followed by another for the next call in the queue"
        );
        rests.smaller = rest(5, After::Failure(Which::Smaller));
        rests.for_the_next_call();
        assert_eq!(
            rests.smaller, None,
            "the smaller model's failure for one call keeps the next from it"
        );
    }

    #[test]
    fn every_call_asks_the_larger_model_first_and_the_smaller_only_where_that_didnt_sum_it_up() {
        use Which::{Larger, Smaller};
        let fresh = |larger, smaller| turned(&mut Rests::default(), larger, smaller);
        assert_eq!(
            fresh(summed, failed),
            (Turn::Summed("- a quote".to_owned()), vec![Larger]),
            "a call the larger model summed up was the smaller's too"
        );
        let spent_smaller = || Failures {
            call: 0,
            smaller: TRIES,
        };
        for (mut failed_so_far, smaller) in [
            (Failures::default(), None),
            (spent_smaller(), Some(summed as fn() -> Tried)),
        ] {
            // In a rest that's over, as a wait leaves it.
            let over = Rest::begun(Duration::ZERO, After::Failure(Larger));
            let mut rests = Rests {
                larger: Some(over),
                smaller: None,
            };
            assert_eq!(
                turned_with(&mut rests, &mut failed_so_far, failed, smaller),
                (died(), vec![Larger]),
                "with no smaller model to turn to, the larger's failure isn't the turn's end"
            );
            assert_eq!(
                (failed_so_far.call, rests.larger),
                (1, None),
                "a failure with no smaller model to turn to isn't the call's own, tried \
                 again as soon as a failed try is"
            );
        }
        assert_eq!(
            fresh(|| Tried::Stopped(Stop::Call), summed),
            (Turn::Stopped(Stop::Call), vec![Larger]),
            "a summary stopped for a call went to the smaller model"
        );
        for short in [looked as fn() -> Tried, spent] {
            assert_eq!(
                fresh(short, summed),
                (Turn::Summed("- a quote".to_owned()), vec![Larger, Smaller]),
                "a call the larger model had no memory for isn't the smaller's"
            );
        }
        let mut rests = Rests::default();
        let (turn, asked) = turned_with(&mut rests, &mut Failures::default(), spent, None);
        assert_eq!(
            (Some(turn), asked),
            (rests.larger.map(Turn::Waits), vec![Larger]),
            "with no smaller model, a call the larger is short for doesn't wait out its rest"
        );
    }

    #[test]
    fn a_failed_try_says_the_last_question_it_sent_and_nothing_of_one_where_none_was() {
        assert_eq!(
            last_sent(41, 5230).as_deref(),
            Some("its question 41, of 5230 bytes, was sent"),
            "a try that failed doesn't say how far it had got"
        );
        assert_eq!(
            last_sent(0, 0),
            None,
            "a try that sent nothing says it failed after a question"
        );
    }

    #[test]
    fn a_wait_is_said_as_it_begins_or_changes_and_not_at_each_look_while_it_stands() {
        let (charger, call) = (Some("the charger"), Some("the call that's on to end"));
        assert_eq!(
            [
                begun(charger, None),
                begun(charger, charger),
                begun(call, charger),
                begun(None, call),
                begun(None, None),
            ],
            [charger, None, call, None, None],
            "a wait is said at each look, or one that begins or changes isn't said"
        );
    }

    #[test]
    fn a_wait_for_memory_is_told_once_its_rests_come_to_half_an_hour_and_once_only() {
        let told = |rests: &[Duration], owed: &mut Owed| {
            let mut waiting = Waiting::default();
            let each = rests
                .iter()
                .map(|rest| waiting.tells(*rest, owed, "call:e1", 0));
            each.collect::<Vec<_>>()
        };
        let mut owed = Owed::read(None, 0);
        assert_eq!(
            told(&[Short::Unasked.waits(); 8], &mut owed),
            [false, false, false, false, false, false, true, false],
            "a wait for memory is told at its first look, which with a least memory free \
             to begin with is about every other call's and over in minutes; or one whose \
             looks have come to half an hour isn't told, or is told again"
        );
        assert_eq!(
            told(&[Short::Spent.waits(); 2], &mut Owed::read(None, 0)),
            [false, true],
            "a call short after a round of asks and short again at the next isn't told"
        );
        assert_eq!(
            told(&[Short::Spent.waits(); 3], &mut owed),
            [false, false, false],
            "a call Joel was told waits is told again by the daemon's next run"
        );
    }

    #[test]
    fn a_call_turned_back_half_an_hour_more_six_hours_after_joel_was_told_is_said_once() {
        let half = Short::Spent.waits();
        let mut waiting = Waiting::default();
        let looks = [
            (None, 9 * HOUR),
            (Some(HOUR), 7 * HOUR - 1),
            (Some(HOUR), 7 * HOUR),
            (Some(HOUR), 7 * HOUR + 30 * MINUTE),
            (Some(HOUR), 8 * HOUR),
        ];
        assert_eq!(
            looks.map(|(told, at)| waiting.still(half, told, at)),
            [None, None, None, Some(6), None],
            "a call Joel wasn't told waits, or was told under six hours ago, is said to \
             wait still or counted as resting since; or one is said at its first \
             turn-back six hours on, isn't at the next, or is said twice"
        );
        // Looks five minutes apart from six hours on: said at the
        // seventh, the six rests before it coming to the half hour.
        let short = Short::Unasked.waits();
        let mut waiting = Waiting::default();
        let said: Vec<_> = (0..8)
            .map(|look| waiting.still(short, Some(0), 6 * HOUR + look * 5 * MINUTE))
            .collect();
        assert_eq!(
            said,
            [None, None, None, None, None, None, Some(6), None],
            "a call still waiting isn't said once its rests six hours on come to half an hour"
        );
    }

    /// The rests of a call whose one model is short of memory, a round
    /// of asks spent, and of one whose models both failed.
    fn short_and_failed() -> (Rests, Rests) {
        let short = Rest::begun(AFTER_ASKING, After::Short(Short::Spent));
        let dead = Rest::begun(AFTER_DYING, After::Failure(Which::Larger));
        let failed = Rest::begun(AFTER_FAILING, After::Failure(Which::Smaller));
        (
            Rests {
                larger: Some(short),
                smaller: None,
            },
            Rests {
                larger: Some(dead),
                smaller: Some(failed),
            },
        )
    }

    #[test]
    fn a_wait_for_memory_is_told_in_half_an_hour_and_said_as_a_pain_six_hours_after() {
        let calls = tempfile::tempdir().unwrap();
        let (_, record) = ended(calls.path());
        let (short, _) = short_and_failed();
        let mut owed = Owed::read(None, 0);
        let mut waiting = Waiting::default();
        let before = pain::said().len();
        let rest = Short::Spent.waits();
        // A look each half hour: told at the second, six hours on from
        // that at the fourteenth, and said at the fifteenth, half an
        // hour of rests past them.
        let said: Vec<_> = (0..16)
            .map(|look| {
                waiting.waits(&short, rest, &mut owed, &record, look * 30 * MINUTE);
                pain::said().len() - before
            })
            .collect();
        assert_eq!(
            said,
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1],
            "a call turned back for memory still, six hours after Joel was told it \
             waits, isn't said as the daemon's own pain, or is said early or twice"
        );
        assert_eq!(owed.told_it_waits(&record.key, 0), Some(30 * MINUTE));
        assert_eq!(pain::said()[before..], [Pain::StillWaits]);
    }

    #[test]
    fn a_wait_on_failed_tries_alone_is_neither_told_nor_said_however_long_it_lasts() {
        let calls = tempfile::tempdir().unwrap();
        let (_, record) = ended(calls.path());
        let (_, failed) = short_and_failed();
        let mut owed = Owed::read(None, 0);
        let mut waiting = Waiting::default();
        let before = pain::said().len();
        let rest = Short::Spent.waits();
        for look in 0..16 {
            waiting.waits(&failed, rest, &mut owed, &record, look * 30 * MINUTE);
        }
        assert_eq!(
            (owed.told_it_waits(&record.key, 0), waiting.rested),
            (None, Duration::ZERO),
            "a call that waits on its models' failed tries is told as waiting for memory"
        );
        assert!(
            pain::said()[before..].is_empty(),
            "a call that waits on its models' failed tries is said to wait still for memory"
        );
    }

    #[test]
    fn a_daemon_started_meanwhile_says_a_call_waits_still_half_an_hour_into_its_run() {
        let calls = tempfile::tempdir().unwrap();
        let state = tempfile::tempdir().unwrap();
        let file = state.path().join("summaries.json");
        let (_, record) = ended(calls.path());
        let (short, _) = short_and_failed();
        let rest = Short::Spent.waits();
        {
            let mut owed = Owed::read(Some(file.clone()), 0);
            let mut waiting = Waiting::default();
            for look in 0..2 {
                waiting.waits(&short, rest, &mut owed, &record, look * 30 * MINUTE);
            }
        }
        // The next run begins seven hours on, as after a night asleep
        // and an update: its first turn-back says nothing.
        let mut owed = Owed::read(Some(file), 7 * HOUR);
        let mut waiting = Waiting::default();
        let before = pain::said().len();
        let said: Vec<_> = (0..3)
            .map(|look| {
                let at = 7 * HOUR + look * 30 * MINUTE;
                waiting.waits(&short, rest, &mut owed, &record, at);
                pain::said().len() - before
            })
            .collect();
        assert_eq!(
            said,
            [0, 1, 1],
            "a run that finds a call told to wait in an earlier one doesn't say it waits \
             still, says so at its first turn-back, or says it twice"
        );
    }

    #[test]
    fn a_call_waits_for_memory_where_either_model_is_short_of_it_and_not_where_both_failed() {
        use Which::{Larger, Smaller};
        let spent = Rest::begun(AFTER_ASKING, After::Short(Short::Spent));
        let failed = Rest::begun(AFTER_FAILING, After::Failure(Smaller));
        let dead = Rest::begun(AFTER_DYING, After::Failure(Larger));
        let over = Rest::begun(Duration::ZERO, After::Short(Short::Unasked));
        let waits = |larger, smaller| Rests { larger, smaller }.for_memory();
        assert_eq!(
            [
                waits(Some(spent), Some(failed)),
                waits(Some(dead), Some(spent)),
                waits(Some(dead), Some(failed)),
                waits(Some(over), Some(failed)),
                waits(None, None),
            ],
            [true, true, false, false, false],
            "a call whose model is short isn't told as waiting for memory, or one is whose \
             models both failed or whose short model's rest is over"
        );
    }

    #[test]
    fn what_a_summary_waits_for_before_it_begins_is_said_and_nothing_where_it_waits_for_none() {
        assert_eq!(
            held_by(Some(Stop::Battery), true),
            Some("the charger"),
            "a summary off the charger isn't said to wait for it"
        );
        assert_eq!(
            held_by(Some(Stop::Call), false),
            Some("the call that's on to end"),
            "a summary held by a call isn't said to wait for its end"
        );
        assert_eq!(
            held_by(None, true),
            Some("the call to be written down"),
            "a summary of a call still written isn't said to wait for it"
        );
        assert_eq!(
            held_by(None, false),
            None,
            "a summary nothing holds is said to wait"
        );
    }

    #[test]
    fn a_call_the_larger_model_fails_on_goes_to_the_smaller_and_the_larger_is_asked_no_more() {
        use Which::{Larger, Smaller};
        let mut rests = Rests::default();
        let mut failed_so_far = Failures::default();
        assert_eq!(
            turned_with(&mut rests, &mut failed_so_far, failed, Some(summed)),
            (Turn::Summed("- a quote".to_owned()), vec![Larger, Smaller]),
            "a call the larger model failed on isn't the smaller's"
        );
        let rest = rests
            .larger
            .expect("a larger model that failed is in no rest");
        assert_eq!(
            (rest.after, rest.minutes(), failed_so_far.call),
            (After::Failure(Larger), 30, 1),
            "a larger model that failed doesn't rest half an hour for it, or its \
             failure isn't the call's own"
        );
        rests.for_the_next_call();
        assert_eq!(
            rests.larger,
            Some(rest),
            "the next call asks a larger model that failed the last one"
        );
        assert_eq!(
            turned(&mut rests, summed, summed),
            (Turn::Summed("- a quote".to_owned()), vec![Smaller]),
            "a larger model that failed is asked again inside its rest"
        );
    }

    #[test]
    fn a_call_the_larger_failed_on_and_the_smaller_didnt_sum_up_is_failed_and_waits_for_none() {
        use Which::{Larger, Smaller};
        // The smaller short of memory, asked or in its rest already.
        let resting = Rest::begun(Duration::from_mins(5), After::Short(Short::Unasked));
        for (smaller, asked) in [(None, vec![Larger, Smaller]), (Some(resting), vec![Larger])] {
            let mut rests = Rests {
                larger: None,
                smaller,
            };
            let mut failed_so_far = Failures::default();
            assert_eq!(
                turned_with(&mut rests, &mut failed_so_far, failed, Some(looked)),
                (died(), asked),
                "a call the larger failed on, the smaller short of memory, waits for \
                 memory and isn't failed"
            );
            assert_eq!(
                failed_so_far,
                Failures {
                    call: 1,
                    smaller: 0
                },
                "the larger's failure isn't counted once, as the call's own"
            );
        }
    }

    #[test]
    fn a_call_both_models_fail_is_given_up_on_after_one_load_of_the_larger() {
        use Which::{Larger, Smaller};
        let mut rests = Rests::default();
        let mut failed_so_far = Failures::default();
        let first = turned_with(&mut rests, &mut failed_so_far, failed, Some(failed));
        assert_eq!(
            (first, failed_so_far.call),
            ((died(), vec![Larger, Smaller]), 2),
            "each model's failure isn't the call's own where both failed"
        );
        // The smaller's rest over, as the failed try's wait leaves it.
        rests.smaller = None;
        let second = turned_with(&mut rests, &mut failed_so_far, summed, Some(failed));
        assert_eq!(
            (second, failed_so_far.call),
            ((died(), vec![Smaller]), TRIES),
            "a call both models fail isn't given up on at the smaller's second failure, \
             or loads the larger again first"
        );
    }

    #[test]
    fn a_call_the_smaller_is_spent_for_waits_out_the_rest_of_the_larger_that_failed() {
        use Which::Larger;
        let mut failed_so_far = Failures {
            call: 1,
            smaller: TRIES,
        };
        let resting = Rest::begun(AFTER_DYING, After::Failure(Larger));
        let mut rests = Rests {
            larger: Some(resting),
            smaller: None,
        };
        assert_eq!(
            turned_with(&mut rests, &mut failed_so_far, summed, Some(summed)),
            (Turn::Waits(resting), Vec::new()),
            "a call with only a larger model that failed to turn to doesn't wait out its rest"
        );
        assert_eq!(
            After::Failure(Larger).said(),
            "the larger model having failed",
            "the journal says a wait on the larger's failure is a wait for something else"
        );
    }

    #[test]
    fn a_round_of_asks_is_followed_by_none_for_the_calls_after_and_a_look_by_another() {
        use Which::{Larger, Smaller};
        let mut rests = Rests::default();
        let _ = turned(&mut rests, looked, summed);
        rests.for_the_next_call();
        assert_eq!(
            turned(&mut rests, summed, failed).1,
            vec![Larger],
            "a look that asked for nothing kept the next call from the larger model"
        );
        let _ = turned(&mut rests, spent, summed);
        rests.for_the_next_call();
        assert_eq!(
            turned(&mut rests, summed, summed),
            (Turn::Summed("- a quote".to_owned()), vec![Smaller]),
            "the larger model spent a round of asks for the call after one it spent"
        );
    }

    #[test]
    fn a_call_both_models_are_short_for_waits_out_the_first_rest_and_asks_neither_in_it() {
        let mut rests = Rests::default();
        let (first, _) = turned(&mut rests, spent, looked);
        let Turn::Waits(waits) = first else {
            panic!("a call neither model had memory for doesn't wait: {first:?}");
        };
        assert_eq!(
            (Some(waits), waits.after, waits.minutes()),
            (rests.smaller, After::Short(Short::Unasked), 5),
            "the call waits out the larger's half hour, where the smaller looks again \
             in five minutes"
        );
        assert_eq!(
            turned(&mut rests, summed, summed),
            (Turn::Waits(waits), Vec::new()),
            "a model in its rest was asked, or the call waits out another rest"
        );
    }

    #[test]
    fn a_call_waits_out_the_larger_models_rest_where_the_smaller_ones_ends_no_sooner() {
        // Each rests five minutes, the larger's begun first: so it's the
        // larger's a call is told to wait out, which is over already
        // where the smaller's try outlasted it, and then is no wait.
        for smaller in [failed as fn() -> Tried, looked] {
            let mut rests = Rests::default();
            let (turn, _) = turned(&mut rests, looked, smaller);
            assert!(
                rests.smaller.is_some(),
                "a smaller model that failed or fell short is in no rest"
            );
            assert_eq!(
                Some(turn),
                rests.larger.map(Turn::Waits),
                "the call waits out the smaller's rest, though the larger's is over first"
            );
        }
    }

    #[test]
    fn the_smaller_models_failure_is_the_calls_wait_and_after_three_it_is_asked_no_more() {
        use Which::{Larger, Smaller};
        let mut failures = Failures::default();
        let mut rests = Rests::default();
        let (first, asked) = turned_with(&mut rests, &mut failures, looked, Some(failed));
        assert_eq!(
            (Some(first), asked, failures.smaller),
            (rests.larger.map(Turn::Waits), vec![Larger, Smaller], 1),
            "a call that waited for the larger model is failed by the smaller's failure"
        );
        let rested = rests
            .smaller
            .expect("a smaller model that failed is in no rest");
        assert_eq!(
            (rested.after, rested.minutes()),
            (After::Failure(Which::Smaller), 5),
            "a smaller model that failed is asked again sooner than a failed try is"
        );
        for count in 2..=TRIES {
            // Each rest over, as a wait leaves them.
            rests = Rests::default();
            let (turn, asked) = turned_with(&mut rests, &mut failures, looked, Some(failed));
            assert_eq!(
                (Some(turn), asked, failures.smaller),
                (rests.larger.map(Turn::Waits), vec![Larger, Smaller], count),
                "the smaller model's failure {count} isn't the call's wait"
            );
        }
        assert_eq!(
            (rests.smaller, failures.call),
            (None, 0),
            "a smaller model the call turns to no more is left in a rest, or its \
             failures are the call's own though the larger was only short"
        );
        rests = Rests::default();
        let (turn, asked) = turned_with(&mut rests, &mut failures, looked, Some(summed));
        assert_eq!(
            (Some(turn), asked),
            (rests.larger.map(Turn::Waits), vec![Larger]),
            "a call the smaller model failed {TRIES} times still turns to it"
        );
    }

    #[test]
    fn a_round_of_asks_that_fell_short_waits_six_times_as_long_as_a_look_that_asked_none() {
        assert_eq!(
            Short::Unasked.waits(),
            Duration::from_mins(5),
            "a look that asked for nothing costs nothing, so it's looked at again soon"
        );
        assert_eq!(
            Short::Spent.waits(),
            Duration::from_mins(30),
            "a round of asks takes the background's cache, and one every five minutes \
             would evict some 95 GiB an hour for nothing"
        );
        assert_ne!(
            Short::Unasked.said(),
            Short::Spent.said(),
            "the journal doesn't say which wait a try earned"
        );
    }

    #[test]
    fn a_charger_plugged_in_is_mains_power() {
        let power = supplies(&[("AC", "1\n"), ("ucsi-source-psy-1", "0\n")]);
        assert!(on_mains(power.path()));
    }

    #[test]
    fn every_charger_unplugged_is_battery() {
        let power = supplies(&[("AC", "0\n"), ("ucsi-source-psy-1", "0\n")]);
        assert!(!on_mains(power.path()));
    }

    #[test]
    fn a_machine_with_no_charger_runs_from_the_wall() {
        let power = supplies(&[]);
        std::fs::create_dir(power.path().join("BAT0")).unwrap();
        assert!(on_mains(power.path()));
        assert!(on_mains(&power.path().join("nowhere")));
    }

    #[test]
    fn logind_saying_sleep_is_coming_is_heard_and_waking_isnt() {
        assert!(sleeps(
            "/org/freedesktop/login1: org.freedesktop.login1.Manager.PrepareForSleep (true,)"
        ));
        assert!(!sleeps(
            "/org/freedesktop/login1: org.freedesktop.login1.Manager.PrepareForSleep (false,)"
        ));
    }
}
