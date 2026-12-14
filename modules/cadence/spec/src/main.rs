//! cadence-spec serves Joel's axes to the launcher's Spec place, and what
//! he asked for to its Asked For, as ready rows over the socket systemd
//! holds for it, each watch told only the rows that moved. The shell
//! never rereads a file rewritten each tick (Joel, 2026-11-10: "the
//! daemons need to be the data layer, and they need to serve the
//! launcher"), so this daemon holds the rows.
//!
//! cadence makes them: `cadence axes --served WORDS` reads the axes and
//! prints Spec's rows and headline (../src/axes/spec.rs), so what an axis
//! reads lives in one place. That takes seconds and about half a second of
//! processor, so this asks for it only while something watches Spec, and
//! at most once in five minutes, the pace cadence's own tick keeps, but
//! for the one try after a read that stopped; a watch begun between
//! reads is answered from the rows last made. A read that fails, or
//! finds nothing, heads its place unread, as said below, and cadence
//! says why in the journal, where its processor time goes too. Spec's
//! last rows were once left served by such a read (80ECO2, 2026-11-14,
//! 2768bcbb), before its headline could say it was unread; now they go
//! with it, and only Asked For's stay.
//!
//! Asked For's rows are made the same way, by `cadence axes --asked WORDS
//! [--rank RANK]...` (../src/axes/asked.rs), on their own: watched apart,
//! kept apart and made again after a minute, since they read cadence's
//! own records and the mesh in well under a second, and a pain is heard
//! or closed at any time. They come in Joel's order of importance, which
//! this is given as the day is, a RANK each, and hands on to that read
//! alone. Each place's read has a deadline of its own, past which
//! cadence is stopped with all it started and the place is headed
//! unread, so a Spec read that hangs, on a git lock or a niri that doesn't
//! answer, holds Asked For back for no longer than Spec's deadline. A
//! place whose words say an unread headline, as both places' do, serves
//! it in the last headline's place, so what draws a headline's words
//! and mark and reads no `unread` doesn't go on drawing the last one
//! as read. Asked For's page draws its headline
//! over its rows, so they stay beside it; Spec's rows are a step away
//! from its headline, so they go, where they'd say what was in spec at
//! the last read with nothing over them, and the next read brings them
//! back. A read that stopped is tried again half a minute after it
//! stopped, once, so something passing, as a lock held, doesn't leave
//! a place saying it can't be read for as long as its rows stand; one
//! that stops again waits that out, and a stop from before a place
//! went unwatched and stale isn't counted with one a later watch
//! brings. A place whose words name no unread headline, or
//! can't be read, keeps its own headline with all its rows and says
//! on it, as data alone, that it is unread (`unread`) and why (`why`:
//! `failed`), and keeps on it only who it is, its words and its mark:
//! every count it carried goes, whatever its name, so none is judged as
//! a reading of now by what reads no words, as the agents' Health does.
//! The same is said on a place's headline once nobody watches it and its
//! rows have gone stale (`why`: `stale`), since nothing makes them again
//! until a watch comes; the next read that makes a headline takes it
//! away. So what judges by a headline watches its place by kind, as the
//! launcher does, and pays for its reads while it does: a `get`, and a
//! watch by key, which counts as no watcher, read an unread one once the
//! rows are stale. Stale is by the wall's clock, so a night asleep ages
//! the rows, and while any place waits the loop sleeps half a minute at
//! most, since the clock it sleeps by stands still through a sleep: a
//! headline from before one is looked at within that of waking, to be
//! made again where watched, which takes its read's seconds more, or
//! said unread, and until then is answered as it was.
//! Beside each headline read it serves a record of kind `read`, the
//! second its reading was taken (`made`) and the second it stands until
//! (`until`), so what judges by a headline, as the agents' Health does,
//! can tell one this daemon stopped renewing, hung or asleep, from a
//! reading of now by its own clock. It is never served beside a headline
//! said unread, and is told only to a watch that names its kind, which
//! a cadence-spec from before the kind refuses whole. A watch of it
//! alone counts as no watcher: a reading is made only while a place's
//! rows or headline are watched by kind.
//! The places are read one after the other, Asked For first, so both watched
//! at once see Asked For's rows before Spec's read begins; Asked For
//! watched while a Spec read is already going waits out that read, its
//! seconds.

use std::io::Read;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, Stdio};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use daemon_serve::asks::Domain;
use daemon_serve::serve::{self, Shared};
use ready_rows::kept::Kept;
use serde_json::{Value, json};
use terminal_kit::{Exit, Failure, Help};

use reading::served;

mod reading;

/// The daemon as the launcher knows it: each place's rows and headline,
/// and when each headline was read (reading.rs), which moves at every
/// read and so is told only to a watch that names it: the launcher's
/// places name rows and headlines, and one that names no kind isn't
/// woken a minute apart by Asked For's. A watch of it alone brings no
/// read ([`reads`]), so what wants a reading watches the headline too.
const DOMAIN: Domain = Domain {
    name: "cadence-spec",
    kinds: &["row", "head", "read"],
    sole: &[],
    named_only: &["read"],
};

/// A place it serves: its name, how cadence is asked for its rows, how
/// long the rows last made stand before a watch has them made again, how
/// long a read may take before it's stopped, whether its rows come in
/// Joel's order, so its read is given each rank, and whether the
/// launcher draws its headline over its rows (`heads_rows`), so the rows
/// last served may stand beside a headline said unread. Spec's rows are
/// a step away from its headline, under a path of names alone (Y2YBTS,
/// 2026-12-14, 3f1c6c15), so beside an unread headline they'd say the
/// last read's judgements with nothing over them.
struct Place {
    name: &'static str,
    flag: &'static str,
    fresh: Duration,
    deadline: Duration,
    ranked: bool,
    heads_rows: bool,
}

/// The places it serves, read in this order: Asked For first, since it
/// takes milliseconds and Spec seconds, so Asked For's first answer never
/// waits out a Spec read begun beside it (round 6 on #6875, F119).
const PLACES: [Place; 2] = [
    Place {
        name: "asked",
        flag: "--asked",
        fresh: Duration::from_mins(1),
        // It reads a few records and the ends of a few sessions' logs.
        deadline: Duration::from_secs(10),
        ranked: true,
        heads_rows: true,
    },
    Place {
        name: "spec",
        flag: "--served",
        fresh: Duration::from_mins(5),
        // It takes seconds, so a minute is a read gone wrong.
        deadline: Duration::from_mins(1),
        ranked: false,
        heads_rows: false,
    },
];

fn help() -> Help {
    Help::new(
        "cadence-spec",
        "serves Joel's axes and what he asked for to the launcher",
    )
    .command(
        "SOCKET CADENCE WORDS [RANK...]",
        "serves on SOCKET the rows CADENCE makes with WORDS, Asked For's in the order \
         each RANK gives, highest first, as cadence's day takes one",
    )
    .example(
        "cadence-spec $XDG_RUNTIME_DIR/daemons/cadence-spec.sock cadence words.json",
        "what its unit runs, on the socket systemd holds",
    )
    .exit(Exit::Failed, "it couldn't listen on SOCKET")
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        let [socket, cadence, words, ranks @ ..] = context.args.as_slice() else {
            return Err(Failure::new(
                Exit::Usage,
                "it takes SOCKET, CADENCE, then WORDS, then any ranks",
            )
            .try_this("cadence-spec --help"));
        };
        serving(
            Path::new(socket),
            &Asking {
                cadence: PathBuf::from(cadence),
                words: PathBuf::from(words),
                ranks: ranks.to_vec(),
            },
        )
    })
}

/// How the rows are asked of cadence: the program, the launcher's words,
/// and each rank of Joel's order, highest first, as cadence's day takes
/// one (`NAME=COVER,COVER`).
struct Asking {
    cadence: PathBuf,
    words: PathBuf,
    ranks: Vec<String>,
}

/// Serves on `socket` for as long as the program runs.
fn serving(socket: &Path, asking: &Asking) -> Result<(), Failure> {
    let started = Instant::now();
    let shared = Shared::new(DOMAIN, Box::new(|_| None));
    let (wake, woken) = mpsc::channel();
    shared.on_watches(Box::new(move || {
        let _ = wake.send(());
    }));
    let listener = serve::listen(socket).map_err(|why| {
        Failure::new(
            Exit::Failed,
            format!("it can't listen on {}", socket.display()),
        )
        .because(why.to_string())
    })?;
    serve::accept(Arc::clone(&shared), listener);
    // Health reads a daemon's start to ready from this line.
    eprintln!(
        "cadence-spec: ready in {} ms",
        started.elapsed().as_millis()
    );
    let watched = |place: &Place| reads(|kind| shared.watches(kind, place.name));
    let mut stood: [Stood; 2] = Default::default();
    loop {
        for (at, place) in PLACES.iter().enumerate() {
            let now = (watched(place), SystemTime::now());
            let asked = |kept: &mut Kept| {
                let took = read(kept, asking, place, now.1);
                if let Some(line) = newly_unread(place.name, took) {
                    eprintln!("{line}");
                }
                took
            };
            let (_, moved) = looked(&mut stood[at], now, place.fresh, asked, SystemTime::now);
            // Handed as soon as this place moves, before the next
            // place's read, so Asked For isn't held back by Spec's;
            // every place's rows are handed at once, since a record
            // left out is told as gone.
            if moved {
                let all = stood.iter().flat_map(|stood| stood.kept.all());
                shared.change(all.cloned().collect(), json!({}));
            }
        }
        // Each place's wait is worked out once every place was looked
        // at, so a place's long read doesn't leave another's wait as it
        // was before that read began.
        let now = SystemTime::now();
        let wait = soonest([0, 1].map(|at| {
            let place = &PLACES[at];
            wait_of(&stood[at], (watched(place), now), place.fresh)
        }));
        // Woken as a watch begins or ends, else when the soonest rows
        // go stale, or a nap on: to be made again where watched, and to
        // have their headline said unread where not.
        let ended = match wait {
            Some(wait) => matches!(
                woken.recv_timeout(wait),
                Err(mpsc::RecvTimeoutError::Disconnected)
            ),
            None => woken.recv().is_err(),
        };
        if ended {
            return Ok(());
        }
    }
}

/// A place as it stands: what it serves, and when its rows were last
/// made, by the clock on the wall, which counts the time a machine
/// sleeps, where the clock a wait runs on stands still through it and a
/// headline from before a night's sleep would read as minutes old; and
/// whether the last look at it said its headline unread (`settled`),
/// after which nothing of it is waited for until a watch comes; and how
/// many reads in a row made nothing of it (`stops`). A read that
/// stopped is stamped when it stopped, since the try after it is timed
/// from then, where rows made are stamped when their read began.
#[derive(Default)]
struct Stood {
    kept: Kept,
    made: Option<SystemTime>,
    settled: bool,
    stops: u32,
}

/// How soon a read that stopped is tried again, once: the loop's own
/// nap, so the try costs no wake of its own.
const RETRY: Duration = NAP;

impl Stood {
    /// How long what it serves stands before it is looked at again:
    /// `fresh`, but [`RETRY`] at most after the first read in a row
    /// that made nothing, so a read stopped by something passing, as a
    /// lock held or a busy minute past its deadline, is tried again in
    /// half a minute, where its headline would say it can't be read
    /// for all of `fresh`. A second in a row waits `fresh` out, so a
    /// cadence that stays broken isn't run back to back.
    fn stands(&self, fresh: Duration) -> Duration {
        if self.stops == 1 {
            fresh.min(RETRY)
        } else {
            fresh
        }
    }
}

/// How long to sleep before looking at `stood` again, as [`waiting`]
/// says, by a moment read after every place was looked at.
fn wait_of(stood: &Stood, (watched, now): (bool, SystemTime), fresh: Duration) -> Option<Duration> {
    let stands = stood.stands(fresh);
    waiting(watched, age(stood.made, now), stands, stood.settled)
}

/// How long ago `made` was at `now`: none where never, and where the
/// clock has gone back behind it, which reads as rows never made.
fn age(made: Option<SystemTime>, now: SystemTime) -> Option<Duration> {
    made.and_then(|made| now.duration_since(made).ok())
}

/// What a look at a place does: its rows made again, its headline said
/// unread, or nothing.
#[derive(Debug, PartialEq)]
enum Look {
    Read,
    Unread,
    Leave,
}

/// One look at a place, watched or not, at a moment: its rows made
/// again by `read`, its headline said unread, or nothing, as [`look`]
/// says, answering what was done and whether what's served moved. A
/// read that stopped is stamped by `ended`, the moment after it: a read
/// may take longer to stop than the try after it waits, so one timed
/// from the read's start came as the stop did, two hung reads back to
/// back (round 000345, F1). A stop is counted with those before it,
/// but not with one from before the place was left unwatched until its
/// rows went stale and stayed so for all of `fresh`: a stop hours old
/// would leave the first one a new watch meets untried.
fn looked(
    stood: &mut Stood,
    (watched, now): (bool, SystemTime),
    fresh: Duration,
    read: impl FnOnce(&mut Kept) -> Took,
    ended: impl FnOnce() -> SystemTime,
) -> (Look, bool) {
    let since = age(stood.made, now);
    let did = look(watched, since, stood.stands(fresh));
    let apart = stood.settled && since.is_none_or(|since| since >= fresh);
    stood.settled = did == Look::Unread;
    let moved = match did {
        Look::Read => {
            stood.made = Some(now);
            let took = read(&mut stood.kept);
            if took.stopped {
                let before = if apart { 0 } else { stood.stops };
                stood.stops = before.saturating_add(1);
                stood.made = Some(ended());
            } else {
                stood.stops = 0;
            }
            took.moved
        }
        Look::Unread => unread_kept(&mut stood.kept, "stale"),
        Look::Leave => false,
    };
    (did, moved)
}

/// What to do with a place now, given whether it's watched, how long ago
/// its rows were last made and how long they stand: stale or never made,
/// they're made again where something watches, and where nothing does
/// the headline kept is said unread, since it's no reading of now and
/// nothing makes it one until a watch comes.
fn look(watched: bool, since: Option<Duration>, fresh: Duration) -> Look {
    match (since.is_none_or(|since| since >= fresh), watched) {
        (true, true) => Look::Read,
        (true, false) => Look::Unread,
        (false, _) => Look::Leave,
    }
}

/// What a headline said unread may say: who it is, its words and its
/// mark, with the hue the mark is drawn in. All else it carried goes, a
/// count above all: left beside the word that it is unread, what forgot
/// to ask that would take the last count as now. Naming what stays, and
/// not what goes, takes off a count cadence comes to add without its
/// being named here; so a field the launcher comes to draw a headline
/// by is named here, or one said unread is drawn without it.
const UNREAD_SAYS: [&str; 5] = ["key", "place", "said", "glyph", "hue"];

/// Says on `head`, a headline's own fields, as data alone, that it is
/// unread and `why`, and takes off all an unread one may not say. One
/// unread already keeps the why it bears where it only went stale
/// after.
fn unread_said(head: &mut Value, why: &str) {
    let bears = head["why"]
        .as_str()
        .filter(|_| head["unread"] == true && why == "stale")
        .map(str::to_owned);
    if let Some(fields) = head.as_object_mut() {
        fields.retain(|name, _| UNREAD_SAYS.contains(&name.as_str()));
    }
    head["unread"] = json!(true);
    head["why"] = json!(bears.as_deref().unwrap_or(why));
}

/// Says on the headline `kept` holds that it is unread and `why`, as
/// [`unread_said`] does, answering whether that moved what's served:
/// not where it says so already, or where no headline is kept, before
/// anything is made again. Its words and its mark are left, so the
/// launcher's place reads as it did, beside the rows last served.
fn unread_kept(kept: &mut Kept, why: &str) -> bool {
    let head = kept
        .all()
        .find(|record| record["kind"] == "head" && record["head"].is_object())
        .cloned();
    head.is_some_and(|before| {
        let mut head = before.clone();
        unread_said(&mut head["head"], why);
        head != before && {
            let rows = last_rows(kept);
            !kept.take(rows, vec![head]).is_empty()
        }
    })
}

/// How long to sleep before looking at a place again, given whether it's
/// watched, how long ago its rows were last made, how long they stand,
/// and whether the look just made said its headline unread (`settled`);
/// none to sleep until a watch begins or ends. Rows nobody watches are
/// woken for until a look has said so: as they go stale, and at once
/// where they went stale since the look, which read the clock before
/// this did, or have no age the look didn't settle, as where the clock
/// went back behind their making between the two. Once said they are
/// left: waking for them would find nothing to do and, with nothing
/// left to wait, wake again at once, spinning a core until a watch
/// came. A wake at once can't do that: the look it brings says them
/// unread and settles them.
fn waiting(
    watched: bool,
    since: Option<Duration>,
    fresh: Duration,
    settled: bool,
) -> Option<Duration> {
    if watched {
        return Some(since.map_or(fresh, |since| fresh.saturating_sub(since)));
    }
    (!settled).then(|| since.map_or(Duration::ZERO, |since| fresh.saturating_sub(since)))
}

/// The longest the loop sleeps while any place waits: the clock a wait
/// is slept by stands still while the machine sleeps, so a wait slept
/// whole would leave rows from before a night asleep served as read for
/// what was left of it after waking, to a watcher too.
const NAP: Duration = Duration::from_secs(30);

/// The soonest of each place's waits, a nap at most, so no place's rows
/// go stale unlooked at while another's longer wait is slept; none
/// where no place waits on anything.
fn soonest(waits: [Option<Duration>; 2]) -> Option<Duration> {
    let soonest = waits.into_iter().flatten().min();
    soonest.map(|wait| wait.min(NAP))
}

/// What a read of a place came to: whether what it serves moved, and
/// whether the read stopped, cadence having made nothing of the place.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Took {
    moved: bool,
    stopped: bool,
}

/// Reads `place` of cadence into its own `kept`, headed unread in its
/// own words where cadence made nothing of it, saying what the read
/// came to. A place headed in another's words would serve over that
/// place's own headline, as a failed Spec read heading Asked For unread
/// would (review of #6875, 151). A headline read is served beside its
/// reading, taken at `at`, when the read began ([`served`]).
fn read(kept: &mut Kept, asking: &Asking, place: &Place, at: SystemTime) -> Took {
    let unread = || unread_head(&asking.words, place.name);
    served(kept, made(asking, place), unread, place, at)
}

/// Whether a place is read for what watches it, given whether anything
/// watches a kind of it: for its rows or its headline, and not for its
/// reading alone, which is of the headline and made with it.
fn reads(watches: impl Fn(&str) -> bool) -> bool {
    watches("row") || watches("head")
}

/// The journal's line for a read that newly heads `place` unread, none
/// for any other. It is said only where it is so: a read that stopped
/// moves what's served by nothing but heading the place unread, in its
/// words or on the headline it kept, and moves nothing where that was
/// said already, so a cadence that stays broken says it once.
fn newly_unread(place: &str, took: Took) -> Option<String> {
    (took.stopped && took.moved).then(|| format!("cadence-spec: {place}'s headline is said unread"))
}

/// What cadence made of a place: its rows in the order shown, or none
/// where it said to keep the last, and its headline as a whole record.
#[derive(Debug, PartialEq)]
struct Made {
    rows: Option<Vec<Value>>,
    head: Value,
}

/// Whether what cadence made of a place moved what it serves, taken into
/// that place's own `kept`: its rows, or the last it served where it said
/// keep, beside its new headline. Where cadence made nothing of a place,
/// the headline saying its list is unread (`unread`) is served: a place
/// that waits on its headline, as Asked For does, stops asking (round 5,
/// F91), and one whose rows say what's late doesn't go on saying it in
/// normal colours from a read that stopped (#6875's eighth round, 147).
/// It is served beside the last rows the place served where the
/// launcher draws the headline over them (`beside`), and alone where it
/// doesn't, as Spec's rows would say «in spec» and how many are out
/// from the last read a step away from the headline that says it can't
/// be read (round 000339, F20 and F25). A place whose words name no
/// unread headline, which neither place's are, or whose words can't be
/// read, keeps all it served and says on its own headline that it is
/// unread, as data, with why. A headline cadence made that says it is
/// unread is held to what an unread one may say, as one kept is. One
/// that gives no why is said as none read: a default for a headline
/// neither `--served` nor `--asked` prints, since each gives its why
/// (none read, and failed where the misses can't be read whole).
fn took(
    kept: &mut Kept,
    made: Option<Made>,
    unread: impl FnOnce() -> Option<Value>,
    beside: bool,
) -> bool {
    let Some(Made { rows, mut head }) = made else {
        return match unread() {
            Some(head) => {
                let rows = if beside { last_rows(kept) } else { Vec::new() };
                !kept.take(rows, vec![head]).is_empty()
            }
            None => unread_kept(kept, "failed"),
        };
    };
    if head["head"]["unread"] == true {
        let why = head["head"]["why"].as_str().unwrap_or("none read");
        let why = why.to_owned();
        unread_said(&mut head["head"], &why);
    }
    let rows = rows.unwrap_or_else(|| last_rows(kept));
    // A headline read keeps the reading served beside the last, until
    // this read's is put in its place (reading.rs), so the reading is
    // never told as gone and back; one said unread lets it go.
    let mut beside = vec![head];
    if beside[0]["head"]["unread"] != true {
        beside.extend(kept.all().find(|kept| kept["kind"] == "read").cloned());
    }
    !kept.take(rows, beside).is_empty()
}

/// The headline saying a place's list is unread, in the launcher's words
/// for it (`<place>:head`'s unread), as cadence says it; none where those
/// words don't say one or can't be read. It says
/// `unread` as data, and why, as cadence's own does, since its mark is
/// the one a headline with something out wears.
fn unread_head(words: &Path, place: &str) -> Option<Value> {
    // Words that can't be read, or name no unread headline for the
    // place, serve none, and the place keeps what it served with its
    // last words, which the launcher draws as read; the journal says
    // why either way, since the checks hold both out of this tree and
    // only a damaged file brings them.
    let read: Value = std::fs::read(words)
        .map_err(|error| error.to_string())
        .and_then(|bytes| serde_json::from_slice(&bytes).map_err(|error| error.to_string()))
        .map_err(|why| eprintln!("cadence-spec: {}'s words: {why}", words.display()))
        .ok()?;
    let id = format!("{place}:head");
    let things = read["things"].as_array().map_or(&[][..], Vec::as_slice);
    let thing = things.iter().find(|thing| thing["id"] == id.as_str());
    let Some(said) = thing.and_then(|thing| thing["said"]["unread"].as_str()) else {
        let words = words.display();
        eprintln!("cadence-spec: {words}'s words name no unread headline for {place}");
        return None;
    };
    let key = format!("head:{place}");
    Some(json!({"key": key, "kind": "head",
        "head": {"key": key, "place": place, "said": said, "glyph": "failed", "unread": true,
            "why": "failed"}}))
}

/// The rows a place last served, in their order, to serve again beside a
/// new headline, as when Asked For's list is unread (round 4, F57).
fn last_rows(kept: &Kept) -> Vec<Value> {
    let mut rows: Vec<&Value> = kept
        .all()
        .filter(|record| record["kind"] == "row")
        .map(|record| &record["row"])
        .collect();
    rows.sort_by_key(|row| row["order"].as_i64());
    rows.into_iter().cloned().collect()
}

/// A place's rows and headline as cadence makes them now, or none where
/// it failed, read nothing or ran past the place's deadline, so the
/// place is headed unread. cadence's own words on why go to the
/// journal, since its stderr is this daemon's, and this says beside
/// them what becomes of the place's rows ([`rows_after`]).
fn made(asking: &Asking, place: &Place) -> Option<Made> {
    let mut command = asked_of(asking, place);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    let printed = match within(&mut command, place.deadline) {
        Ok(printed) => printed,
        Err(why) => {
            eprintln!("cadence-spec: {why}; {}", rows_after(place));
            return None;
        }
    };
    let rows = parsed(&printed, place.name);
    if rows.is_none() {
        let after = rows_after(place);
        eprintln!("cadence-spec: cadence's rows didn't read as rows; {after}");
    }
    rows
}

/// What the journal says becomes of `place`'s rows when a read made
/// nothing of it: they stay where the launcher draws the headline over
/// them, and go where it doesn't, as [`took`] serves them.
fn rows_after(place: &Place) -> String {
    let name = place.name;
    if place.heads_rows {
        format!("{name} keeps its last rows")
    } else {
        format!("{name} serves no rows until a read makes them")
    }
}

/// cadence as it's asked for `place`'s rows: by the place's flag and the
/// launcher's words, then, for a place whose rows come in Joel's order,
/// each rank of it.
fn asked_of(asking: &Asking, place: &Place) -> Command {
    let mut command = Command::new(&asking.cadence);
    command.arg("axes").arg(place.flag).arg(&asking.words);
    if place.ranked {
        for rank in &asking.ranks {
            command.arg("--rank").arg(rank);
        }
    }
    command
}

/// What `command` printed, where it ended well within `deadline`; else
/// why not, the command stopped where it ran past. Its output is read as
/// it comes, so a long answer can't fill the pipe and hold it up, and
/// waited for no longer than the deadline, so a child of its own still
/// holding the pipe can't either. It runs in a process group of its own,
/// so stopping it stops what it started too: cadence's hangs are in its
/// own `git` and `niri msg`, which would otherwise be left running, one
/// more on each read that hung (round 2, F21). Its group is stopped once
/// it ends too, however it ended, before it's reaped, so nothing it left
/// keeps running or holds the pipe (round 3, F35).
fn within(command: &mut Command, deadline: Duration) -> Result<Vec<u8>, String> {
    let program = command.get_program().to_string_lossy().into_owned();
    let mut child = command
        .process_group(0)
        .spawn()
        .map_err(|why| format!("{program} couldn't run: {why}"))?;
    let Some(mut out) = child.stdout.take() else {
        let _ = stopped(&mut child);
        return Err("its output wasn't kept".to_owned());
    };
    let (sent, reading) = mpsc::channel();
    thread::spawn(move || {
        let mut printed = Vec::new();
        let _ = sent.send(out.read_to_end(&mut printed).map(|_| printed));
    });
    let started = Instant::now();
    loop {
        match ended(&child) {
            Ok(false) if started.elapsed() < deadline => thread::sleep(Duration::from_millis(20)),
            Ok(false) => {
                let _ = stopped(&mut child);
                return Err(format!(
                    "{program} ran past {} s, so it was stopped",
                    deadline.as_secs()
                ));
            }
            Ok(true) => break,
            Err(why) => {
                let _ = stopped(&mut child);
                return Err(format!("{program} couldn't be waited on: {why}"));
            }
        }
    }
    let status = stopped(&mut child).map_err(|why| format!("{program} wasn't reaped: {why}"))?;
    if !status.success() {
        return Err(format!("cadence ended {status}"));
    }
    match reading.recv_timeout(output_wait(deadline, started.elapsed())) {
        Ok(Ok(printed)) => Ok(printed),
        Ok(Err(why)) => Err(format!("cadence's output couldn't be read: {why}")),
        Err(_) => Err(format!(
            "cadence's output stayed open past {} s",
            deadline.as_secs()
        )),
    }
}

/// How long to wait for a read's output once it ended at `elapsed` and its
/// group was stopped and reaped: what's left of `deadline`, but never less
/// than a moment. Nothing can still hold the pipe then, so its end is on
/// its way, and a read that ended just inside its deadline is kept rather
/// than said to have held its output open past it (review of #6875, 154).
fn output_wait(deadline: Duration, elapsed: Duration) -> Duration {
    deadline
        .saturating_sub(elapsed)
        .max(Duration::from_millis(100))
}

/// Whether `child` has ended, seen without reaping it, so the number of
/// the group it leads stays its own until its group is stopped.
fn ended(child: &Child) -> std::io::Result<bool> {
    // SAFETY: siginfo_t is plain data, for which all zeroes is a value.
    let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
    // SAFETY: a plain system call on the child's own number, `info` ours
    // and as large as it asks; WNOWAIT leaves the child to be reaped.
    let asked = unsafe {
        libc::waitid(
            libc::P_PID,
            child.id(),
            &raw mut info,
            libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
        )
    };
    if asked != 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: waitid filled `info`, whose si_pid is 0 while none ended.
    Ok(unsafe { info.si_pid() } != 0)
}

/// Stops `child` and everything it started, its whole process group, and
/// reaps it, so nothing it left is a zombie, saying how it ended.
fn stopped(child: &mut Child) -> std::io::Result<std::process::ExitStatus> {
    if let Ok(group) = libc::pid_t::try_from(child.id()) {
        // SAFETY: a plain system call, to the group the child leads
        // (process_group(0)), signalled before the child is reaped, so its
        // number can't have gone to another.
        unsafe { libc::kill(-group, libc::SIGKILL) };
    }
    child.wait()
}

/// The rows and headline in what cadence printed for `place`, the
/// headline as the whole record served beside the rows, its fields under
/// its kind, as every place's reader reads one (ReadyRows.qml's held);
/// served bare, Spec's head read as nothing (Y2YBTS, 2026-11-14). Where
/// it says `keep` in place of rows, the last rows stay beside the new
/// headline.
fn parsed(printed: &[u8], place: &str) -> Option<Made> {
    let mut made: Value = serde_json::from_slice(printed).ok()?;
    let head = made.get_mut("head").filter(|head| head.is_object())?.take();
    let rows = if made["keep"] == true {
        None
    } else {
        Some(made.get_mut("rows")?.as_array_mut().map(std::mem::take)?)
    };
    let key = format!("head:{place}");
    Some(Made {
        rows,
        head: json!({"key": key, "kind": "head", "head": head}),
    })
}

#[cfg(test)]
mod read_tests;
#[cfg(test)]
mod stopped_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tried_tests;
