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
//! at most once in five minutes, the pace cadence's own tick keeps; a
//! watch begun between reads is answered from the rows last made. A read
//! that fails, or finds nothing, leaves the last rows served rather than
//! an empty Spec (80ECO2, 2026-11-14, 2768bcbb), and cadence says why in
//! the journal, where its processor time goes too.
//!
//! Asked For's rows are made the same way, by `cadence axes --asked WORDS
//! [--rank RANK]...` (../src/axes/asked.rs), on their own: watched apart,
//! kept apart and made again after a minute, since they read cadence's
//! own records and the mesh in well under a second, and a pain is heard
//! or closed at any time. They come in Joel's order of importance, which
//! this is given as the day is, a RANK each, and hands on to that read
//! alone. Each place's read has a deadline of its own, past which
//! cadence is stopped with all it started and the place keeps its last
//! rows, so a Spec read that hangs, on a git lock or a niri that doesn't
//! answer, holds Asked For back for no longer than Spec's deadline. A
//! place whose words say an unread headline, as Asked For's do, serves it
//! over those rows, so a read that stopped vouches for no row it served.
//! One whose words say none, as Spec's, keeps its own headline and says
//! on it, as data alone, that it is unread (`unread`), so a count it
//! carries isn't judged as a reading of now by what reads no words, as
//! the agents' Health does. The same is said on a place's headline once
//! nobody watches it and its rows have gone stale, since nothing makes
//! them again until a watch comes; the next read that makes a headline
//! takes it away.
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
use std::time::{Duration, Instant};

use daemon_serve::asks::Domain;
use daemon_serve::serve::{self, Shared};
use ready_rows::kept::Kept;
use serde_json::{Value, json};
use terminal_kit::{Exit, Failure, Help};

/// The daemon as the launcher knows it: each place's rows and headline.
const DOMAIN: Domain = Domain {
    name: "cadence-spec",
    kinds: &["row", "head"],
    sole: &[],
    named_only: &[],
};

/// A place it serves: its name, how cadence is asked for its rows, how
/// long the rows last made stand before a watch has them made again, how
/// long a read may take before it's stopped, and whether its rows come
/// in Joel's order, so its read is given each rank.
struct Place {
    name: &'static str,
    flag: &'static str,
    fresh: Duration,
    deadline: Duration,
    ranked: bool,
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
    },
    Place {
        name: "spec",
        flag: "--served",
        fresh: Duration::from_mins(5),
        // It takes seconds, so a minute is a read gone wrong.
        deadline: Duration::from_mins(1),
        ranked: false,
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
    let mut kept: [Kept; 2] = Default::default();
    let mut last: [Option<Instant>; 2] = [None; 2];
    loop {
        let mut waits: [Option<Duration>; 2] = [None; 2];
        for (at, place) in PLACES.iter().enumerate() {
            let watched = shared.watches("row", place.name) || shared.watches("head", place.name);
            let since = last[at].map(|made| made.elapsed());
            let moved = match look(watched, since, place.fresh) {
                Look::Read => {
                    last[at] = Some(Instant::now());
                    read(&mut kept[at], asking, place)
                }
                Look::Unread => unread_kept(&mut kept[at]),
                Look::Leave => false,
            };
            // Handed as soon as this place moves, before the next
            // place's read, so Asked For isn't held back by Spec's;
            // every place's rows are handed at once, since a record
            // left out is told as gone.
            if moved {
                let all = kept.iter().flat_map(Kept::all).cloned().collect();
                shared.change(all, json!({}));
            }
            let since = last[at].map(|made| made.elapsed());
            waits[at] = waiting(watched, since, place.fresh);
        }
        let wait = soonest(waits);
        // Woken as a watch begins or ends, else when the soonest rows
        // watched go stale.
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

/// What a look at a place does: its rows made again, its headline said
/// unread, or nothing.
#[derive(Debug, PartialEq)]
enum Look {
    Read,
    Unread,
    Leave,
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

/// Says on the headline `kept` holds, as data alone, that it is unread,
/// answering whether that moved what's served: not where it says so
/// already, or where no headline is kept. Its words and its mark are
/// left, so the launcher's place reads as it did, beside the rows last
/// served.
fn unread_kept(kept: &mut Kept) -> bool {
    let head = kept
        .all()
        .find(|record| record["kind"] == "head" && record["head"].is_object())
        .cloned();
    head.is_some_and(|mut head| {
        head["head"]["unread"] = json!(true);
        let rows = last_rows(kept);
        !kept.take(rows, vec![head]).is_empty()
    })
}

/// How long to sleep before looking at a place again, given whether it's
/// watched, how long ago its rows were last made and how long they stand;
/// none to sleep until a watch begins or ends. Rows nobody watches are
/// looked at once more, as they go stale, for their headline to be said
/// unread, and then left: waking for stale ones would find nothing to do
/// and, with nothing left to wait, wake again at once, spinning a core
/// until a watch came.
fn waiting(watched: bool, since: Option<Duration>, fresh: Duration) -> Option<Duration> {
    match since {
        Some(since) if !watched => fresh.checked_sub(since).filter(|left| !left.is_zero()),
        since => watched.then(|| since.map_or(fresh, |since| fresh.saturating_sub(since))),
    }
}

/// The soonest of each place's waits, so no place watched goes stale while
/// another's longer wait is slept; none where no place is watched.
fn soonest(waits: [Option<Duration>; 2]) -> Option<Duration> {
    waits.into_iter().flatten().min()
}

/// Reads `place` of cadence into its own `kept`, headed unread in its
/// own words where cadence made nothing of it, saying whether what it
/// serves moved. A place headed in another's words would serve over that
/// place's own headline, as a failed Spec read heading Asked For unread
/// would (review of #6875, 151).
fn read(kept: &mut Kept, asking: &Asking, place: &Place) -> bool {
    took(kept, made(asking, place), || {
        unread_head(&asking.words, place.name)
    })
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
/// the headline saying its list is unread (`unread`) is served beside the
/// last rows it served, if any: a place that waits on its headline, as
/// Asked For does, stops asking (round 5, F91), and one whose rows say
/// what's late doesn't go on saying it in normal colours from a read that
/// stopped (#6875's eighth round, 147). A place whose words say no unread
/// headline, as Spec's don't, or whose words can't be read, keeps all it
/// served and says on its own headline that it is unread, as data.
fn took(kept: &mut Kept, made: Option<Made>, unread: impl FnOnce() -> Option<Value>) -> bool {
    let Some(Made { rows, head }) = made else {
        return match unread() {
            Some(head) => {
                let rows = last_rows(kept);
                !kept.take(rows, vec![head]).is_empty()
            }
            None => unread_kept(kept),
        };
    };
    let rows = rows.unwrap_or_else(|| last_rows(kept));
    !kept.take(rows, vec![head]).is_empty()
}

/// The headline saying a place's list is unread, in the launcher's words
/// for it (`<place>:head`'s unread), as cadence says it; none where those
/// words don't say one, as Spec's don't, or can't be read. It says
/// `unread` as data, as cadence's own does, since its mark is the one a
/// headline with something out wears.
fn unread_head(words: &Path, place: &str) -> Option<Value> {
    // Words that can't be read serve no unread headline, and the place keeps
    // what it served, as one whose words say none does; the journal says why.
    let read: Value = std::fs::read(words)
        .map_err(|error| error.to_string())
        .and_then(|bytes| serde_json::from_slice(&bytes).map_err(|error| error.to_string()))
        .map_err(|why| eprintln!("cadence-spec: {}'s words: {why}", words.display()))
        .ok()?;
    let id = format!("{place}:head");
    let thing = read["things"]
        .as_array()?
        .iter()
        .find(|thing| thing["id"] == id.as_str())?;
    let said = thing["said"]["unread"].as_str()?;
    let key = format!("head:{place}");
    Some(json!({"key": key, "kind": "head",
        "head": {"key": key, "place": place, "said": said, "glyph": "failed", "unread": true}}))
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
/// it failed, read nothing or ran past the place's deadline, so the last
/// rows stay. cadence's own words on why go to the journal, since its
/// stderr is this daemon's.
fn made(asking: &Asking, place: &Place) -> Option<Made> {
    let mut command = asked_of(asking, place);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    let printed = match within(&mut command, place.deadline) {
        Ok(printed) => printed,
        Err(why) => {
            eprintln!("cadence-spec: {why}; {} keeps its last rows", place.name);
            return None;
        }
    };
    let rows = parsed(&printed, place.name);
    if rows.is_none() {
        eprintln!(
            "cadence-spec: cadence's rows didn't read as rows; {} keeps its last",
            place.name
        );
    }
    rows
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
mod tests;
