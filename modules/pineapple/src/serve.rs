//! `pineapple serve`: the safe word's daemon for the launcher. It holds
//! the rows src/tell.rs makes of what's kept under the state folder, and
//! serves them on its socket in the shell's daemon interface
//! (docs/daemons.md), for Needs You; it takes Joel's presses back as
//! asks (src/acts.rs), only from his shell (src/peer.rs); and as a row
//! first appears, it sends a notice that knocks even in a call, and
//! closes it once the row stops standing, resumed or left, so Joel's
//! alarm doesn't outlive what it was about. A notice that couldn't be
//! sent, as while the notices server starts again, is sent again every
//! few looks for two minutes, so a stop said then still knocks.
//!
//! It takes Joel's Pause All Agents the same way, as the ask `pause`, and
//! while that stop stands it freezes agents' work started since, each
//! time it looks; once the stop is resumed, however, it undoes what the
//! stop paused (src/pause.rs).
//!
//! On a thread of its own, it gives each other machine running agents
//! every live stop the readers keep here, its resume, and its end once
//! it is kept here no longer (src/pause/carry.rs), so a stop said in Slack or on GitHub holds the
//! sessions there too; a machine slow to answer never holds up a row.
//!
//! While the safe word is in shadow, every stop and alert is too, and
//! the daemon serves none of them and sends no notice: it writes each row
//! it would have shown, once, to would-tell.jsonl, with the message it
//! would send to Joel's own Slack, which nothing sends yet either.
//!
//! Long because the cases of a notice tried again drive its private look
//! with a clock of their own, so they live beside it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use daemon_serve::asks::Domain;
use daemon_serve::serve::{Shared, accept, listen};
use serde_json::{Value, json};

use crate::acts::{self, Refused};
use crate::pause::{self, Runs};
use crate::peer::{Peer, may_act};
use crate::phone::{self, Alert};
use crate::record;
use crate::tell::{self, KIND};
use crate::vocabulary::Words;

/// The daemon as its clients know it.
const DOMAIN: Domain = Domain {
    name: "pineapple",
    kinds: &[KIND],
    sole: &[],
    named_only: &[],
};

/// How often what's kept is looked at for a change, unless a test says
/// otherwise: a fixed wait, since nothing here is told of a write, and
/// two seconds puts a stop in front of Joel well inside the five minutes
/// a stop has to land in, for a look at four files' sizes and times.
pub const EVERY: Duration = Duration::from_secs(2);

/// How often the rows are made again however nothing moved, so an alert
/// a week old goes.
const REMADE: Duration = Duration::from_secs(60);

/// How long a live row's notice that couldn't be sent is sent again:
/// long enough for the notices server to start again, as at a switch.
/// Its row still stands in Needs You after, and Joel's phone is told
/// whether or not it knocked.
const KNOCK_FOR: Duration = Duration::from_secs(120);

/// How many looks pass between tries of a notice that couldn't be sent,
/// so a notices server that's gone isn't asked at every look.
const KNOCK_LOOKS: u32 = 8;

/// How long notify-send is given before it's ended, so a notices server
/// that never answers can't hold up the look that freezes agents' work
/// while a stop stands. One ended at its limit may have shown its notice,
/// so the next try can show a second: one too many beats none.
const KNOCK_LIMIT: Duration = Duration::from_secs(5);

/// What the daemon is started with.
#[derive(Debug)]
pub struct Serving {
    /// The socket it listens on, unless systemd hands it one.
    pub socket: PathBuf,
    /// The state folder: stops/, decisions.jsonl, acted.jsonl and what
    /// it writes itself.
    pub state: PathBuf,
    /// The launcher's vocabulary, the rows' words.
    pub words: Words,
    /// notify-send, to knock with; none sends no notice.
    pub notify: Option<PathBuf>,
    /// busctl, to close a notice with once its row stops standing; none
    /// leaves it for Joel to dismiss.
    pub busctl: Option<PathBuf>,
    /// How often it looks for a change.
    pub every: Duration,
    /// What a stop on everything Joel asks for here pauses; none, and his
    /// Pause All Agents is refused.
    pub pause: Option<pause::Plan>,
    /// This machine's name, as Joel is told of it.
    pub host: String,
}

/// Every ask a press makes, Pause All Agents's beside the rows'.
const ASKS: [&str; 6] = ["resume", "widen", "stop", "approve", "dismiss", PAUSE];

/// The ask Pause All Agents makes.
const PAUSE: &str = "pause";

/// How long each step of a pause is given, so it answers the launcher in
/// time however a machine named fails to.
const STEP: Duration = Duration::from_secs(6);

/// How often the other machines are given the stops they lack: a stop
/// heard reaches them within this and a [`CARRY_STEP`] for each sixteen
/// lacking it, since they're given it sixteen at a time, each lot waiting
/// for the one before, and one that fails then waits a minute from when
/// the last lot of its give answered before it's given a standing stop
/// again, however long it has failed; for a mesh of
/// tens of machines, well inside the five minutes a stop has to land in.
/// Only a resume or an end waits longer, up to an hour, for a machine
/// mycelium keeps saying it never ran on (src/pause/carry.rs).
const CARRY_EVERY: Duration = Duration::from_secs(5);

/// How long each machine is given to take a stop, longer than a pause's
/// step since nobody waits on its answer.
const CARRY_STEP: Duration = Duration::from_secs(30);

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| {
            u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
        })
}

/// Serves until it's stopped.
///
/// # Errors
///
/// Why the socket couldn't be listened on.
pub fn serve(serving: Serving) -> std::io::Result<()> {
    let Serving {
        socket,
        state,
        words,
        notify,
        busctl,
        every,
        pause,
        host,
    } = serving;
    let words = Arc::new(words);
    let pause = Arc::new(pause);
    let shared = Shared::new(DOMAIN, Box::new(|_| None));
    let (poke, poked) = mpsc::channel::<()>();
    {
        let state = state.clone();
        let words = Arc::clone(&words);
        let pause = Arc::clone(&pause);
        let host = host.clone();
        shared.slow(&[PAUSE]);
        shared.peered(
            &ASKS,
            Box::new(move |said, stream| {
                let answer = if said["ask"] == PAUSE {
                    paused(&state, said, stream, pause.as_ref().as_ref(), &host)
                } else {
                    pressed(&state, said, stream, &words)
                };
                // Looked at again at once, so the row a press changed is
                // told without waiting for the next look.
                let _ = poke.send(());
                Some(answer)
            }),
        );
    }
    shared.change(Vec::new(), json!({"stops": "answering"}));
    if let Some(plan) = pause
        .as_ref()
        .clone()
        .filter(|plan| plan.mycelium.is_some())
    {
        let (state, host) = (state.clone(), host.clone());
        std::thread::spawn(move || carry_each(&plan, &state, &host));
    }
    let listener = listen(&socket)?;
    accept(Arc::clone(&shared), listener);
    let mut told = read_told(&state);
    let mut unknocked = BTreeMap::new();
    let mut looked: Option<Vec<(String, u64, u128)>> = None;
    let mut made = Instant::now();
    loop {
        if let Some(plan) = pause.as_ref() {
            hold_paused(plan, &state, &host);
        }
        let mark = mark(&state);
        // Looked at each time while a notice is to be sent again, so its
        // next try isn't left for a change.
        if looked.as_ref() != Some(&mark) || made.elapsed() >= REMADE || !unknocked.is_empty() {
            let rows = tell::rows(&tell::kept(&state), now_ms(), &words);
            let (served, shadow): (Vec<Value>, Vec<Value>) =
                rows.into_iter().partition(|row| row["shadow"] == false);
            let knocking = Knocking {
                notify: notify.as_deref(),
                busctl: busctl.as_deref(),
                again: every.saturating_mul(KNOCK_LOOKS),
            };
            tell_new(
                &state,
                &served,
                &shadow,
                &knocking,
                &mut told,
                &mut unknocked,
                Instant::now(),
            );
            shared.change(served, json!({"stops": "answering"}));
            looked = Some(mark);
            made = Instant::now();
        }
        // Woken early by a press; a closed channel can't happen while the
        // daemon serves, and would only mean looking at the usual pace.
        let _ = poked.recv_timeout(every);
    }
}

/// While a stop on everything stands, freezes agents' work started since;
/// once it's resumed, undoes what it paused. Each is journalled.
fn hold_paused(plan: &pause::Plan, state: &Path, host: &str) {
    let mut runs = pause::System { limit: STEP };
    match pause::tend(plan, state, host, now_ms(), &mut runs) {
        Ok(tended) => {
            if !tended.froze.is_empty() {
                eprintln!(
                    "paused agents' work started since: {}",
                    tended.froze.join(", ")
                );
            }
            if !tended.took.is_empty() {
                eprintln!("{}", pause::said("resuming", &tended.took, None));
            }
        }
        Err(error) => eprintln!("<4>couldn't tend what a stop paused: {error}"),
    }
}

/// Gives the other machines the stops they lack, as long as the daemon
/// serves, journalling each it gave or couldn't, as [`Told`] says, and why
/// the machines couldn't all be listed each time that changes, not each
/// time it looks.
fn carry_each(plan: &pause::Plan, state: &Path, host: &str) {
    let mut carrier = pause::carry::Carrier::kept(state, now_ms()).unwrap_or_else(|error| {
        eprintln!(
            "<4>couldn't read how long each machine waits to be given a stop again, so each \
             is tried at once: {error}"
        );
        pause::carry::Carrier::default()
    });
    let mut told = Told::default();
    let mut unlisted = Vec::new();
    let mut unkept = String::new();
    // A wait read as now goes back on disk before the first look, which
    // may run its lots for minutes, so a restart within it takes the wait
    // up where it stood rather than beginning it again.
    keep_waits(&mut carrier, state, &mut unkept);
    loop {
        let mut runs = pause::System { limit: CARRY_STEP };
        let at = now_ms();
        told.read_as_now(at);
        let (gives, listing) = carrier.carry(plan, state, host, at, &mut runs);
        if listing != unlisted {
            for why in &listing {
                eprintln!(
                    "<4>couldn't list every machine to give a stop: {}",
                    pause::one_line(why, "; ")
                );
            }
            unlisted = listing;
        }
        for one in gives {
            if told.tells(&one, at) {
                let wait = carrier
                    .again_in(&one.machine, one.gift, &one.name)
                    .unwrap_or(0);
                eprintln!("{}", carried_line(&one, wait));
            }
        }
        keep_waits(&mut carrier, state, &mut unkept);
        std::thread::sleep(CARRY_EVERY);
    }
}

/// Keeps how long each machine waits under `state`, journalling why it
/// couldn't when that differs from `unkept`, the last reason told.
fn keep_waits(carrier: &mut pause::carry::Carrier, state: &Path, unkept: &mut String) {
    let keeping = match carrier.keep(state) {
        Ok(()) => String::new(),
        Err(error) => error.to_string(),
    };
    if keeping != *unkept && !keeping.is_empty() {
        eprintln!(
            "<4>couldn't keep how long each machine waits, so a restart takes up the waits \
             last kept, or none, rather than these: {keeping}"
        );
    }
    *unkept = keeping;
}

/// How long a failure that lasts goes untold once told, in milliseconds:
/// an hour, so a machine gone that still lacks a standing stop, tried
/// each minute, costs the journal a line an hour rather than sixty, as
/// 38 gone cloud rooms cost it 38 lines a minute on 5 Dec.
const TELL_AGAIN_MS: u64 = 3_600_000;

/// How many ways of failing one machine and stop are told within an hour,
/// so words that change at every try, a count or a time among them, or
/// that flip between a hang and a refusal, cost a few lines an hour, not
/// one a try.
const TELLS_AN_HOUR: usize = 4;

/// What the journal was told within the hour of each machine failing to
/// take a stop, by the machine and the stop's name, where a give that
/// couldn't be noted here goes by no machine.
#[derive(Default)]
struct Told {
    last: BTreeMap<(String, String), Telling>,
}

/// What failed for one machine and stop, and each line told of it within
/// the hour, as the journal shows it, with when.
struct Telling {
    gift: pause::carry::Gift,
    said: Vec<(String, u64)>,
}

impl Told {
    /// Reads each line told later than `at`, as before the clock was
    /// stepped back, as told at `at`, as the carrier reads its failures.
    /// It runs at every look, whether or not anything fails in it, and at
    /// each telling too, so a failure tried only hourly is told again an
    /// hour from the step, not an hour from its next try. A clock that
    /// comes forward again then shortens each such hour by the step, so
    /// each line the step outlasts is told once more at its next try.
    fn read_as_now(&mut self, at: u64) {
        for telling in self.last.values_mut() {
            for (_, when) in &mut telling.said {
                *when = (*when).min(at);
            }
        }
    }

    /// Whether `one`, tried at `at`, is journalled: each give that worked,
    /// and a failure when what failed has changed, or when its line, as
    /// [`pause::one_line`] makes it, wasn't told within the hour and fewer
    /// than [`TELLS_AN_HOUR`] were. A give that worked starts its machine
    /// and stop afresh, and what was told an hour ago is forgotten, so a
    /// stop gone or a machine no longer listed holds nothing for long. A
    /// line told ahead of the clock is read as told at the look after, by
    /// [`Told::read_as_now`], which it runs itself as well.
    fn tells(&mut self, one: &pause::carry::Carried, at: u64) -> bool {
        self.read_as_now(at);
        let key = (one.machine.clone(), one.name.clone());
        let Some(why) = &one.failed else {
            self.last.remove(&key);
            return true;
        };
        self.last.retain(|_, telling| {
            telling
                .said
                .retain(|(_, when)| at < when.saturating_add(TELL_AGAIN_MS));
            !telling.said.is_empty()
        });
        let line = pause::one_line(why, "; ");
        let telling = self.last.entry(key).or_insert_with(|| Telling {
            gift: one.gift,
            said: Vec::new(),
        });
        if telling.gift != one.gift {
            telling.gift = one.gift;
            telling.said.clear();
        }
        let fresh = telling.said.len() < TELLS_AN_HOUR
            && !telling.said.iter().any(|(said, _)| *said == line);
        if fresh {
            telling.said.push((line, at));
        }
        fresh
    }
}

/// The journal line for `one`, given or not, where one that couldn't be
/// given is tried again `wait` milliseconds after it failed. It is one
/// short line whatever the machine said there or calls itself, each part
/// made plain by [`pause::one_line`], so a far machine's output can't
/// write journal lines, or priorities, of its own here.
fn carried_line(one: &pause::carry::Carried, wait: u64) -> String {
    let what = one.gift.said();
    let machine = pause::one_line(&one.machine, " ");
    let name = pause::one_line(&one.name, " ");
    match &one.failed {
        None => format!("gave {machine} {what} {name}"),
        Some(why) if one.machine.is_empty() => {
            format!("<4>gave {what} {name}, but {}", pause::one_line(why, "; "))
        }
        Some(why) => format!(
            "<4>couldn't give {machine} {what} {name}, tried again in {}, told again \
             hourly while it fails the same way: {}",
            waited(wait),
            pause::one_line(why, "; ")
        ),
    }
}

/// How long a machine waits to be tried again, said in whole minutes
/// rounded up, as a journal line says it: "a minute", "8 minutes" or
/// "an hour".
fn waited(ms: u64) -> String {
    const MINUTE_MS: u64 = 60_000;
    if ms == pause::carry::AGAIN_MOST_MS {
        return "an hour".to_owned();
    }
    match ms.div_ceil(MINUTE_MS).max(1) {
        1 => "a minute".to_owned(),
        minutes => format!("{minutes} minutes"),
    }
}

/// Joel's Pause All Agents, refused unless it comes from his own shell:
/// `{"ask": "pause", "scope": "all"}`, answered `{"said": <line>}`.
fn paused(
    state: &Path,
    said: &Value,
    stream: &std::os::unix::net::UnixStream,
    plan: Option<&pause::Plan>,
    host: &str,
) -> Value {
    if let Err(refused) = from_joel(PAUSE, stream) {
        return refused.answer();
    }
    let refuse = |code: &'static str, message: String| {
        eprintln!("<4>refused pause: {message}");
        Refused { code, message }.answer()
    };
    if said["scope"] != "all" {
        return refuse("bad-scope", "Pause All Agents pauses all".to_owned());
    }
    let Some(plan) = plan else {
        return refuse("no-plan", "this machine names nothing to pause".to_owned());
    };
    if let Some(id) = pause::stands(state) {
        return refuse(
            "paused-already",
            format!("agents are already stopped, by {id}"),
        );
    }
    let at = now_ms();
    let mut runs = pause::System { limit: STEP };
    match pause::stop(plan, state, &pause::id(at), host, at, &mut runs) {
        Ok(took) => {
            let sessions = pause::sessions(plan, &pause::recorded(&took), &mut runs);
            let line = pause::said("stopping", &took, sessions);
            eprintln!("Joel paused all agents: {line}");
            json!({"said": line})
        }
        Err(error) => refuse("failed", format!("couldn't write the stop: {error}")),
    }
}

/// Whether the process on `stream` is Joel's own shell, or the refusal
/// saying why not.
fn from_joel(verb: &str, stream: &std::os::unix::net::UnixStream) -> Result<(), Refused> {
    let peer = match Peer::of(stream) {
        Ok(peer) => peer,
        Err(error) => {
            eprintln!("<4>refused {verb} from a process it couldn't name: {error}");
            return Err(Refused {
                code: "no-peer",
                message: format!("the process asking can't be named: {error}"),
            });
        }
    };
    if !may_act(&peer.cgroup, &peer.exe) {
        eprintln!(
            "<4>refused {verb} from pid {} ({}), which isn't Joel's shell",
            peer.pid, peer.exe
        );
        return Err(Refused {
            code: "not-joel",
            message: "only Joel's own launcher may act on a stop".to_owned(),
        });
    }
    Ok(())
}

/// A press, refused unless it comes from Joel's own shell.
fn pressed(
    state: &Path,
    said: &Value,
    stream: &std::os::unix::net::UnixStream,
    words: &Words,
) -> Value {
    let verb = said["ask"].as_str().unwrap_or_default();
    if let Err(refused) = from_joel(verb, stream) {
        return refused.answer();
    }
    match acts::press(state, said, now_ms(), words) {
        Ok(done) => {
            eprintln!("Joel pressed {verb} on {}", said["key"]);
            done
        }
        Err(refused) => {
            eprintln!("<4>refused {verb}: {}", refused.message);
            refused.answer()
        }
    }
}

/// What's kept, by each file's name, size and time, so a change to any
/// of them is seen: what each other machine was given of a stop too, so
/// a row names one that couldn't take it as soon as it's known.
fn mark(state: &Path) -> Vec<(String, u64, u128)> {
    let one = |path: &Path| {
        let meta = fs::metadata(path).ok();
        let size = meta.as_ref().map_or(0, fs::Metadata::len);
        let at = meta
            .and_then(|meta| meta.modified().ok())
            .and_then(|at| at.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |at| at.as_nanos());
        (path.to_string_lossy().into_owned(), size, at)
    };
    let mut marked: Vec<_> = ["decisions.jsonl", "acted.jsonl"]
        .iter()
        .map(|name| one(&state.join(name)))
        .collect();
    for folder in ["stops", pause::carry::CARRIED] {
        let files = fs::read_dir(state.join(folder))
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| one(&entry.path()));
        marked.extend(files);
    }
    marked.sort();
    marked
}

/// A notice on screen: the number it was given, and the notices server
/// that gave it, by its name on the bus. The number means that notice only
/// while the same server runs, since one started again, as each switch
/// starts the shell again, numbers its notices from the start (2RCBOJ).
#[derive(Debug, Clone, PartialEq, Eq)]
struct Shown {
    id: u32,
    server: String,
}

impl Shown {
    fn kept(&self) -> Value {
        json!({"id": self.id, "server": self.server})
    }

    fn read(kept: &Value) -> Option<Self> {
        Some(Self {
            id: u32::try_from(kept["id"].as_u64()?).ok()?,
            server: kept["server"].as_str()?.to_owned(),
        })
    }
}

/// What was told, each with the notice it put on screen, if one it can
/// close. A list, as told.json was kept before notices were closed, is
/// read as told with no notice to close.
fn read_told(state: &Path) -> BTreeMap<String, Option<Shown>> {
    let kept = fs::read_to_string(state.join("told.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok());
    match kept {
        Some(Value::Array(keys)) => keys
            .iter()
            .filter_map(Value::as_str)
            .map(|key| (key.to_owned(), None))
            .collect(),
        Some(Value::Object(told)) => told
            .into_iter()
            .map(|(key, shown)| (key, Shown::read(&shown)))
            .collect(),
        _ => BTreeMap::new(),
    }
}

/// The programs a notice is sent and closed with, and how long passes
/// between tries of one that couldn't be sent.
struct Knocking<'a> {
    notify: Option<&'a Path>,
    busctl: Option<&'a Path>,
    again: Duration,
}

/// What a row is told as: its key and the saying it shows, so an alert
/// dismissed and then said again in its thread is told again.
fn told_as(row: &Value) -> String {
    format!(
        "{}@{}",
        row["key"].as_str().unwrap_or_default(),
        row["saying"].as_str().unwrap_or_default()
    )
}

/// Tells each row new since the last: a notice for a live one, and for
/// every one a line in would-tell.jsonl, written as it first appears and
/// before any notice of the look is knocked, which Joel's phone is told
/// from (src/bin/pineapple-slack/alerts.rs).
/// What's told is kept only for rows standing, so it never grows past
/// them, and the notice of one that no longer stands is closed. A live
/// row whose notice couldn't be sent isn't told yet: `unknocked` keeps
/// when it was first and last tried, and it's tried again each time
/// `knocking.again` has passed, until [`KNOCK_FOR`] has since the first,
/// then told as unknocked, its journal saying so. `now` is this look's.
fn tell_new(
    state: &Path,
    served: &[Value],
    shadow: &[Value],
    knocking: &Knocking,
    told: &mut BTreeMap<String, Option<Shown>>,
    unknocked: &mut BTreeMap<String, Tried>,
    now: Instant,
) {
    let standing: BTreeSet<String> = served.iter().chain(shadow).map(told_as).collect();
    unknocked.retain(|key, _| standing.contains(key));
    let before = told.len();
    told.retain(|key, shown| {
        let stands = standing.contains(key);
        if let (false, Some(shown), Some(busctl)) = (stands, shown.as_ref(), knocking.busctl) {
            close(busctl, shown);
        }
        stands
    });
    let mut moved = told.len() != before;
    // Every new row is written down first, so Joel's phone is held up by
    // no notices server slow to answer, for this row or one before it.
    let mut written = BTreeSet::new();
    for row in served.iter().chain(shadow) {
        let key = told_as(row);
        if !told.contains_key(&key) && !unknocked.contains_key(&key) && written.insert(key) {
            write_down(state, row, row["shadow"] == false);
        }
    }
    for row in served.iter().chain(shadow) {
        let key = told_as(row);
        if told.contains_key(&key) {
            continue;
        }
        let tried = unknocked.get(&key).copied();
        if tried.is_some_and(|tried| now.duration_since(tried.last) < knocking.again) {
            continue;
        }
        let live = row["shadow"] == false;
        let knock = match knocking.notify {
            Some(program) if live => Some(notice(program, row)),
            _ => None,
        };
        let said = row["key"].as_str().unwrap_or_default();
        let first = tried.map_or(now, |tried| tried.first);
        if let (Some(Ok(_)), Some(_)) = (&knock, tried) {
            eprintln!(
                "<6>a notice was sent on a try {} s after its first: {said}",
                now.duration_since(first).as_secs()
            );
        }
        if let Some(Err(why)) = &knock {
            if now.duration_since(first) < KNOCK_FOR {
                if tried.is_none() {
                    eprintln!(
                        "<4>a notice couldn't be sent, so it's sent again for {} s: {said}: \
                         {why}",
                        KNOCK_FOR.as_secs()
                    );
                }
                unknocked.insert(key, Tried { first, last: now });
                continue;
            }
            eprintln!(
                "<3>a notice couldn't be sent in {} s, so it's let go; its row still stands \
                 in Needs You: {said}: {why}",
                KNOCK_FOR.as_secs()
            );
        }
        unknocked.remove(&key);
        let shown = match (knock, knocking.busctl) {
            (Some(Ok(Some(id))), Some(busctl)) => server(busctl).map(|server| Shown { id, server }),
            _ => None,
        };
        told.insert(key, shown);
        moved = true;
    }
    if moved {
        let kept: serde_json::Map<String, Value> = told
            .iter()
            .map(|(key, shown)| (key.clone(), shown.as_ref().map_or(Value::Null, Shown::kept)))
            .collect();
        let written = state.join("told.new");
        let saved = fs::write(&written, Value::Object(kept).to_string())
            .and_then(|()| fs::rename(&written, state.join("told.json")));
        if let Err(error) = saved {
            eprintln!("<4>couldn't keep what it told: {error}");
        }
    }
}

/// When a live row's notice that couldn't be sent was first tried, and
/// when last.
#[derive(Clone, Copy, Debug)]
struct Tried {
    first: Instant,
    last: Instant,
}

/// Writes a row down in would-tell.jsonl as it first appears, with the
/// message Joel's phone is told.
fn write_down(state: &Path, row: &Value, live: bool) {
    let would = json!({
        "at": now_ms(),
        "key": row["key"],
        "saying": row["saying"],
        "shadow": !live,
        "title": row["title"],
        "words": row["words"],
        "link": row["link"],
        "dm": dm(row),
    });
    if let Err(error) = record::append(&state.join("would-tell.jsonl"), &would) {
        eprintln!("<4>couldn't write what it would tell: {error}");
    }
}

/// Knocks: a notice that sounds even while notices are held or Joel is in
/// a call, which the notices daemon gives this category (2RCBOJ). It
/// answers the number the notice was given, which closes it, or why it
/// couldn't be sent within [`KNOCK_LIMIT`].
fn notice(notify: &Path, row: &Value) -> Result<Option<u32>, String> {
    let title = row["title"].as_str().unwrap_or_default();
    let body = format!(
        "{}\n{}",
        unmarked(row["words"].as_str().unwrap_or_default()),
        unmarked(row["link"].as_str().unwrap_or_default())
    );
    let args: Vec<String> = [
        "--urgency=critical",
        "--category=pineapple.stop",
        "--app-name=pineapple",
        "--print-id",
        // Ends the options, so words said that open with `--` are shown
        // rather than taken as one.
        "--",
        title,
        &body,
    ]
    .iter()
    .map(|arg| (*arg).to_owned())
    .collect();
    let mut runs = pause::System { limit: KNOCK_LIMIT };
    runs.run(notify, &args)
        .map(|printed| printed.trim().parse().ok())
}

/// Text a notice's body shows as it was said: the notices server reads a
/// body as markup, so a comment's own tags or entities would otherwise be
/// drawn as links and styles, or read as other characters.
fn unmarked(said: &str) -> String {
    said.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// The notices server's name on the bus now, which changes whenever it
/// starts again.
fn server(busctl: &Path) -> Option<String> {
    let asked = Command::new(busctl)
        .args([
            "--user",
            "call",
            "org.freedesktop.DBus",
            "/org/freedesktop/DBus",
            "org.freedesktop.DBus",
            "GetNameOwner",
            "s",
            "org.freedesktop.Notifications",
        ])
        .output();
    match asked {
        // busctl says a string as `s ":1.42"`.
        Ok(output) if output.status.success() => String::from_utf8_lossy(&output.stdout)
            .trim()
            .strip_prefix("s ")
            .map(|name| name.trim_matches('"').to_owned())
            .filter(|name| !name.is_empty()),
        Ok(output) => {
            eprintln!("<5>no notices server on the bus: {}", output.status);
            None
        }
        Err(error) => {
            eprintln!("<4>couldn't run busctl: {error}");
            None
        }
    }
}

/// Closes a notice by its number, as its sender may, once what it knocked
/// for no longer stands, but only while the server that numbered it still
/// runs: a number from one since started again would close another
/// program's notice. One the notices daemon has already let go is refused,
/// which changes nothing.
fn close(busctl: &Path, shown: &Shown) {
    let Shown { id, server: gave } = shown;
    if server(busctl).as_ref() != Some(gave) {
        eprintln!("<6>notice {id} went with the notices server that showed it");
        return;
    }
    let closed = Command::new(busctl)
        .args([
            "--user",
            "call",
            "org.freedesktop.Notifications",
            "/org/freedesktop/Notifications",
            "org.freedesktop.Notifications",
            "CloseNotification",
            "u",
            &id.to_string(),
        ])
        .output();
    match closed {
        Ok(output) if output.status.success() => {}
        Ok(output) => eprintln!("<5>notice {id} wasn't closed: {}", output.status),
        Err(error) => eprintln!("<4>couldn't run busctl: {error}"),
    }
}

/// The message Joel's own Slack is sent for a row, in the alert's one
/// form (src/phone.rs), which the safe word's reader sends.
fn dm(row: &Value) -> String {
    phone::text(Alert {
        title: row["title"].as_str().unwrap_or_default(),
        words: row["words"].as_str().unwrap_or_default(),
        link: row["link"].as_str().unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wait_is_said_in_whole_minutes_rounded_up() {
        let said: Vec<String> = [0, 60_000, 60_001, 480_000, 1_920_000, 3_600_000]
            .into_iter()
            .map(waited)
            .collect();
        assert_eq!(
            said,
            [
                "a minute",
                "a minute",
                "2 minutes",
                "8 minutes",
                "32 minutes",
                "an hour"
            ],
            "as the journal says how long a machine waits to be tried again"
        );
    }

    #[test]
    fn a_far_machines_words_and_name_are_journalled_on_one_short_line() {
        let failed = |machine: &str, why: &str| pause::carry::Carried {
            name: "joel-1".to_owned(),
            machine: machine.to_owned(),
            gift: pause::carry::Gift::Stop,
            failed: Some(why.to_owned()),
        };
        let why = "mycelium: nowhere\n<3>forged\r\n\u{1b}[2Kwiped\0\u{85}\u{202e}\u{2028}\
                   \u{200b}(exit status: 255)";
        assert_eq!(
            carried_line(&failed("mac\u{2066}\nfake", why), pause::carry::AGAIN_MS),
            "<4>couldn't give mac fake the stop joel-1, tried again in a minute, told \
             again hourly while it fails the same way: mycelium: nowhere; <3>forged; \
             [2Kwiped; (exit status: 255)",
            "every control character a far machine says is a break, never a line, and so \
             is each that turns the line around or hides as it's read"
        );

        let wide = "\u{e9}";
        let flood = format!(
            "{}<0>forged{} (exit status: 255)",
            wide.repeat(30_000),
            wide.repeat(30_000)
        );
        let line = carried_line(&failed(&wide.repeat(60_000), &flood), 0);
        assert!(
            line.chars().count() < 1_000
                && !line.contains("<0>")
                && line.ends_with("(exit status: 255)"),
            "a part past the bound keeps its start and its end, its exit status, and \
             nothing between, so journald never cuts a record of its own at a place the \
             machine chose: {} characters",
            line.chars().count()
        );

        let unnoted = failed("", "couldn't note it\n<0>forged");
        assert_eq!(
            carried_line(&unnoted, 0),
            "<4>gave the stop joel-1, but couldn't note it; <0>forged",
            "a give that couldn't be noted here is one line too"
        );

        let given = pause::carry::Carried {
            failed: None,
            ..failed("x\n<3>forged", "")
        };
        assert_eq!(
            carried_line(&given, 0),
            "gave x <3>forged the stop joel-1",
            "a machine's name is one line though it took what it was given"
        );
    }

    #[test]
    fn a_part_past_the_bound_keeps_its_start_and_end_by_character() {
        let wide = "\u{e9}";
        assert_eq!(
            pause::one_line(&wide.repeat(pause::SAID_MOST), " "),
            wide.repeat(pause::SAID_MOST),
            "a part at the bound is kept whole"
        );
        assert_eq!(
            pause::one_line(&wide.repeat(pause::SAID_MOST + 1), " "),
            format!("{} ... {}", wide.repeat(300), wide.repeat(100)),
            "one past it is cut between characters, never inside one"
        );
    }

    /// What giving `gift` of the stop `joel-1` to a machine gone came to,
    /// failing for `why` where there is one.
    fn one(gift: pause::carry::Gift, why: Option<&str>) -> pause::carry::Carried {
        pause::carry::Carried {
            name: "joel-1".to_owned(),
            machine: "gone".to_owned(),
            gift,
            failed: why.map(str::to_owned),
        }
    }

    #[test]
    fn a_failure_that_lasts_is_told_once_an_hour_and_each_change_at_once() {
        let mut told = Told::default();
        let stop = pause::carry::Gift::Stop;
        let nowhere = one(stop, Some("nowhere (exit status: 255)"));
        assert!(told.tells(&nowhere, 0), "a failure is told");
        assert!(!told.tells(&nowhere, 1), "and not again at once");
        assert!(
            told.tells(&one(stop, None), 2),
            "a give that worked is told"
        );
        assert!(
            told.tells(&nowhere, 3),
            "and the same failure after it is told afresh, since the machine took it between"
        );
        assert!(
            told.tells(
                &pause::carry::Carried {
                    name: "joel-2".to_owned(),
                    ..nowhere.clone()
                },
                4
            ),
            "another stop failing the same way on the same machine is told too"
        );
    }

    #[test]
    fn words_that_change_at_every_try_are_told_a_few_times_an_hour() {
        let mut told = Told::default();
        let stop = |why: &str| one(pause::carry::Gift::Stop, Some(why));
        let (hung, nowhere) = (
            stop("no answer in 30 s"),
            stop("nowhere (exit status: 255)"),
        );
        let flipping: Vec<bool> = (0..6)
            .map(|minute| {
                let which = if minute % 2 == 0 { &hung } else { &nowhere };
                told.tells(which, minute * 60_000)
            })
            .collect();
        assert_eq!(
            flipping,
            [true, true, false, false, false, false],
            "a machine that hangs one try and refuses the next is told each way once"
        );

        let mut told = Told::default();
        let counting: Vec<bool> = (0..6)
            .map(|minute| told.tells(&stop(&format!("try {minute} failed")), minute * 60_000))
            .collect();
        assert_eq!(
            counting,
            [true, true, true, true, false, false],
            "words that count each try are told {TELLS_AN_HOUR} times within the hour"
        );
        assert!(
            told.tells(&stop("try 60 failed"), TELL_AGAIN_MS),
            "and again once the hour is out"
        );

        let mut told = Told::default();
        let tail = "x".repeat(1_000);
        assert!(
            told.tells(&stop(&format!("a{tail}")), 0),
            "a long failure is told the first time"
        );
        let mut cut_away = tail.clone();
        cut_away.replace_range(500..501, "y");
        assert!(
            !told.tells(&stop(&format!("a{cut_away}")), 1),
            "words that differ only where the line cuts them read the same, so aren't told"
        );

        let mut told = Told::default();
        let unnoted = pause::carry::Carried {
            machine: String::new(),
            ..stop(
                "couldn't note what was given under the state folder's carried/, so it is kept \
                 in mind until that takes a write, and a restart before then may leave a \
                 resume or an end ungiven: No space left on device (os error 28)",
            )
        };
        assert!(
            told.tells(&unnoted, 0),
            "a give that couldn't be noted is told"
        );
        assert!(
            !told.tells(&unnoted, 5_000),
            "and not again at the next look while the state folder stays full"
        );
    }

    #[test]
    fn a_failure_told_while_the_clock_ran_ahead_is_told_again_an_hour_from_now() {
        let nowhere = one(pause::carry::Gift::Stop, Some("nowhere (exit status: 255)"));

        // A telling alone reads the line as now, should the look's own
        // reading ever be lost.
        let mut told = Told::default();
        assert!(
            told.tells(&nowhere, 3 * TELL_AGAIN_MS),
            "a failure is told while the clock reads three hours ahead"
        );
        assert!(
            !told.tells(&nowhere, 5_000),
            "it isn't told again in the first try after the step"
        );
        assert!(
            told.tells(&nowhere, 5_000 + TELL_AGAIN_MS),
            "a try after the step reads it as told then, so it is told again an hour on, \
             not three hours on"
        );

        // A look alone, with no try between, reads it as now too, so a
        // resume backed off to the hour is told at its next try.
        let mut told = Told::default();
        told.tells(&nowhere, 3 * TELL_AGAIN_MS);
        told.read_as_now(5_000);
        assert!(
            !told.tells(&nowhere, 5_000 + TELL_AGAIN_MS - 1),
            "it isn't told again within the hour from the look after the step"
        );
        assert!(
            told.tells(&nowhere, 5_000 + TELL_AGAIN_MS),
            "the look after the step reads it as told then, so it is told again an hour \
             from the look, not an hour from its next try"
        );
    }

    #[test]
    fn a_failure_told_hourly_starts_afresh_with_a_new_gift() {
        let mut told = Told::default();
        let stop = pause::carry::Gift::Stop;
        let nowhere = one(stop, Some("nowhere (exit status: 255)"));
        let minutes: Vec<u64> = (0..=120).map(|minute| minute * 60_000).collect();
        let tellings: Vec<u64> = minutes
            .iter()
            .copied()
            .filter(|at| told.tells(&nowhere, *at))
            .collect();
        assert_eq!(
            tellings,
            [0, TELL_AGAIN_MS, 2 * TELL_AGAIN_MS],
            "a stop a gone machine fails each minute is told once an hour"
        );

        let at = 2 * TELL_AGAIN_MS + 60_000;
        assert!(
            told.tells(&one(stop, Some("no answer in 30 s")), at),
            "new words are told at once"
        );
        assert!(
            told.tells(
                &one(pause::carry::Gift::Resume, Some("no answer in 30 s")),
                at
            ),
            "and so is a new gift"
        );
        assert!(
            told.tells(&one(stop, None), at),
            "a give that worked is told"
        );
        assert!(
            told.tells(&nowhere, at + 1),
            "and a failure after it is told afresh"
        );
    }

    #[test]
    fn a_notice_that_cant_be_sent_is_tried_again_then_told_unknocked() {
        let state =
            std::env::temp_dir().join(format!("pineapple-unknocked-{}", std::process::id()));
        let _ = fs::remove_dir_all(&state);
        fs::create_dir_all(&state).expect("a state folder");
        let row = |key: &str, shadow: bool| {
            json!({"key": key, "saying": "pineapple override", "shadow": shadow,
                "title": "Someone stopped agents", "words": "w", "link": "l"})
        };
        let gone = state.join("no-notify-send");
        let knocking = Knocking {
            notify: Some(&gone),
            busctl: None,
            again: Duration::from_secs(10),
        };
        let (mut told, mut unknocked) = (BTreeMap::new(), BTreeMap::new());
        let (live, shadow) = ([row("slack:C1:1.0", false)], [row("slack:C2:1.0", true)]);
        let lives = |told: &BTreeMap<String, Option<Shown>>| {
            told.contains_key("slack:C1:1.0@pineapple override")
        };
        let would = state.join("would-tell.jsonl");
        let written = || {
            fs::read_to_string(&would)
                .unwrap_or_default()
                .lines()
                .filter(|line| line.contains("slack:C1:1.0"))
                .map(str::to_owned)
                .collect::<Vec<_>>()
        };
        let start = Instant::now();
        tell_new(
            &state,
            &live,
            &shadow,
            &knocking,
            &mut told,
            &mut unknocked,
            start,
        );
        assert!(!lives(&told), "not told while it may yet knock: {told:?}");
        assert!(
            told.contains_key("slack:C2:1.0@pineapple override"),
            "a shadow row is told at once: {told:?}"
        );
        assert_eq!(unknocked.len(), 1, "kept to try again: {unknocked:?}");
        let first = written();
        assert_eq!(
            first.len(),
            1,
            "written down at once, for Joel's phone: {first:?}"
        );
        assert!(
            first[0].contains("\"shadow\":false"),
            "as live, though its knock didn't go: {first:?}"
        );
        let soon = start + Duration::from_secs(5);
        tell_new(
            &state,
            &live,
            &shadow,
            &knocking,
            &mut told,
            &mut unknocked,
            soon,
        );
        assert!(!lives(&told), "not tried again before its pace: {told:?}");
        assert_eq!(
            unknocked["slack:C1:1.0@pineapple override"].last, start,
            "nor tried"
        );
        let late = start + KNOCK_FOR;
        tell_new(
            &state,
            &live,
            &shadow,
            &knocking,
            &mut told,
            &mut unknocked,
            late,
        );
        assert!(lives(&told), "told once tried for long enough: {told:?}");
        assert!(unknocked.is_empty(), "and not tried again: {unknocked:?}");
        assert_eq!(written(), first, "and written down only the once");
        let kept = fs::read_to_string(state.join("told.json")).unwrap_or_default();
        assert!(kept.contains("slack:C1:1.0@"), "and kept as told: {kept}");
        fs::remove_dir_all(&state).expect("the state folder goes");
    }

    #[test]
    fn a_notice_sent_on_a_later_try_is_told_and_written_down_once() {
        let state =
            std::env::temp_dir().join(format!("pineapple-knocked-late-{}", std::process::id()));
        let _ = fs::remove_dir_all(&state);
        fs::create_dir_all(&state).expect("a state folder");
        // A program that answers any words it's given, standing in for
        // notify-send once the notices server is back. It's run by its own
        // path: a program built to be many reads the name it's run by, so
        // a link naming it notify-send wouldn't answer.
        let answers = std::env::var_os("PATH")
            .and_then(|path| {
                std::env::split_paths(&path)
                    .map(|dir| dir.join("true"))
                    .find(|program| program.is_file())
            })
            .expect("a true on PATH");
        let missing = state.join("notify-send");
        let knocking = Knocking {
            notify: Some(&missing),
            busctl: None,
            again: Duration::from_secs(10),
        };
        let (mut told, mut unknocked) = (BTreeMap::new(), BTreeMap::new());
        let live = [
            json!({"key": "slack:C4:1.0", "saying": "pineapple override",
            "shadow": false, "title": "Someone stopped agents", "words": "w", "link": "l"}),
        ];
        let start = Instant::now();
        tell_new(
            &state,
            &live,
            &[],
            &knocking,
            &mut told,
            &mut unknocked,
            start,
        );
        assert_eq!(unknocked.len(), 1, "kept to try again: {unknocked:?}");
        let back = Knocking {
            notify: Some(&answers),
            ..knocking
        };
        let later = start + Duration::from_secs(10);
        tell_new(&state, &live, &[], &back, &mut told, &mut unknocked, later);
        assert!(
            told.contains_key("slack:C4:1.0@pineapple override") && unknocked.is_empty(),
            "told once a later try knocks: {told:?} {unknocked:?}"
        );
        let written = fs::read_to_string(state.join("would-tell.jsonl")).unwrap_or_default();
        assert_eq!(
            written.lines().count(),
            1,
            "written down only at its first look: {written}"
        );
        fs::remove_dir_all(&state).expect("the state folder goes");
    }

    #[test]
    fn a_look_writes_every_new_row_down_before_it_knocks_any() {
        use std::os::unix::fs::PermissionsExt;
        let state =
            std::env::temp_dir().join(format!("pineapple-written-first-{}", std::process::id()));
        let _ = fs::remove_dir_all(&state);
        fs::create_dir_all(&state).expect("a state folder");
        let would = state.join("would-tell.jsonl");
        // Knocks only once both rows are written down, so a knock run
        // before either is refused and kept to try again.
        let notify = state.join("notify-send");
        let script = format!(
            "#!/bin/sh\ncase $(cat {}) in *slack:C5:1.0*slack:C6:1.0*) exit 0 ;; esac\nexit 1\n",
            would.display()
        );
        fs::write(&notify, script).expect("a stand-in is written");
        fs::set_permissions(&notify, fs::Permissions::from_mode(0o755)).expect("it runs");
        let knocking = Knocking {
            notify: Some(&notify),
            busctl: None,
            again: Duration::from_secs(10),
        };
        let row = |key: &str| {
            json!({"key": key, "saying": "pineapple override", "shadow": false,
                "title": "Someone stopped agents", "words": "w", "link": "l"})
        };
        let (mut told, mut unknocked) = (BTreeMap::new(), BTreeMap::new());
        let live = [
            row("slack:C5:1.0"),
            row("slack:C6:1.0"),
            row("slack:C5:1.0"),
        ];
        let now = Instant::now();
        tell_new(
            &state,
            &live,
            &[],
            &knocking,
            &mut told,
            &mut unknocked,
            now,
        );
        assert!(
            told.len() == 2 && unknocked.is_empty(),
            "each knocked at its first try, both written down by then: {told:?} {unknocked:?}"
        );
        let written = fs::read_to_string(&would).unwrap_or_default();
        assert_eq!(
            written.lines().count(),
            2,
            "a row standing twice is written down once: {written}"
        );
        fs::remove_dir_all(&state).expect("the state folder goes");
    }

    #[test]
    fn a_live_notice_with_no_notify_send_to_knock_is_told_at_once() {
        let state =
            std::env::temp_dir().join(format!("pineapple-unknockable-{}", std::process::id()));
        let _ = fs::remove_dir_all(&state);
        fs::create_dir_all(&state).expect("a state folder");
        let quiet = Knocking {
            notify: None,
            busctl: None,
            again: Duration::from_secs(10),
        };
        let (mut told, mut unknocked) = (BTreeMap::new(), BTreeMap::new());
        let other = [
            json!({"key": "slack:C3:1.0", "saying": "pineapple override",
            "shadow": false, "title": "Someone stopped agents", "words": "w", "link": "l"}),
        ];
        tell_new(
            &state,
            &other,
            &[],
            &quiet,
            &mut told,
            &mut unknocked,
            Instant::now(),
        );
        assert!(
            told.contains_key("slack:C3:1.0@pineapple override") && unknocked.is_empty(),
            "with no notify-send, a live row is told at once: {told:?}"
        );
        fs::remove_dir_all(&state).expect("the state folder goes");
    }
}
