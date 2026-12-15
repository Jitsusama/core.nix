//! `pineapple serve`: the safe word's daemon for the launcher. It holds
//! the rows src/tell.rs makes of what's kept under the state folder, and
//! serves them on its socket in the shell's daemon interface
//! (docs/daemons.md), for Needs You; it takes Joel's presses back as
//! asks (src/acts.rs), only from his shell (src/peer.rs); and as a row
//! first appears, or goes live where it stood in shadow, it sends a
//! notice that knocks even in a call, and closes it once the row stops
//! standing, resumed or left or gone back into shadow, so Joel's alarm
//! doesn't outlive what it was about. A notice that couldn't be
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
//! the daemon serves none of them and sends no notice. It writes each
//! row down in would-tell.jsonl as it first appears, in shadow or live,
//! and again as it goes from one to the other or shows a later
//! saying, with the message for
//! Joel's own Slack in the alert's one form. A live reader tells his
//! phone of a live row from that line's title, words and link, making
//! the message anew (src/bin/pineapple-slack/alerts.rs).
//!
//! Long because the cases of what its private look tells live beside
//! it, those of a notice tried again driving it with a clock of their
//! own, as does the case of the look at what a stop paused, private too
//! and driven the same way.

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
use crate::phone::{self, Alert, told_as};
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
/// heard reaches them within this and two [`CARRY_STEP`]s for each
/// sixteen lacking it, since they're given it sixteen at a time, each
/// lot's nodes asked and then the runs those leave, each lot waiting
/// for the one before, and one that fails then waits a minute from when
/// the last lot of its give answered before it's given a standing stop
/// again, however long it has failed. At the worst, a node and then a
/// run hanging to the limit in every lot, that is a minute for each
/// sixteen: four lots, sixty-four machines, are inside the five
/// minutes a stop has to land in, and a fifth lot is at their edge.
/// Only a resume or an end waits longer, up to an hour, for a machine
/// mycelium keeps saying it never ran on (src/pause/carry.rs). The
/// press's later road is outside that count: it asks each machine it
/// owes Joel's stop on everything one after another, in each realm,
/// a node and then a run, before the look goes on to the stops after
/// it, so each such machine that hangs at both holds the rest of the
/// look back a minute for each realm it is owed the stop in
/// (src/pause/carry/every.rs). Those are the few
/// of his own that take a stop by a run and don't hold it yet, and
/// one whose run failed is asked less often after.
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
    // Under a plan that names no mycelium too: its looks give nothing,
    // and tell what is noted of other machines that then goes ungiven
    // (src/pause/carry/unseen.rs).
    if let Some(plan) = pause.as_ref().clone() {
        let (state, host) = (state.clone(), host.clone());
        std::thread::spawn(move || carry_each(&plan, &state, &host));
    }
    let listener = listen(&socket)?;
    accept(Arc::clone(&shared), listener);
    let mut told = read_told(&state);
    let mut unknocked = BTreeMap::new();
    let mut looked: Option<Vec<(String, u64, u128)>> = None;
    let mut made = Instant::now();
    let mut tending = pause::Tending::default();
    loop {
        if let Some(plan) = pause.as_ref() {
            let mut runs = pause::System { limit: STEP };
            let mut journal = |line| eprintln!("{line}");
            hold_paused(
                plan,
                &state,
                &host,
                now_ms(),
                &mut tending,
                &mut runs,
                &mut journal,
            );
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

/// One look at `at`, in milliseconds: while a stop on everything
/// stands, freezes agents' work started since and refuses agents' starts
/// found open; once it's resumed, undoes what it paused. It asks `runs`
/// for each thing done on the machine and tells `tell` each line, a
/// failure that lasts as `tending` rations it, a tend that fails whole
/// among them. The daemon gives it the time, the machine's programs and
/// its journal; it reads no clock and builds no runner or journal, so a
/// case drives a look with each of its own.
fn hold_paused(
    plan: &pause::Plan,
    state: &Path,
    host: &str,
    at: u64,
    tending: &mut pause::Tending,
    runs: &mut dyn Runs,
    tell: &mut dyn FnMut(String),
) {
    for line in tending.tend(plan, state, host, at, runs) {
        tell(line);
    }
}

/// Gives the other machines the stops they lack, as long as the daemon
/// serves, journalling each line a look says as it says it
/// (src/pause/carry/look.rs).
fn carry_each(plan: &pause::Plan, state: &Path, host: &str) {
    let (mut looking, unread) = pause::carry::Looking::kept(state, now_ms());
    if let Some(line) = unread {
        eprintln!("{line}");
    }
    loop {
        let mut runs = pause::System { limit: CARRY_STEP };
        looking.look(plan, state, host, now_ms(), &mut runs, &mut |line| {
            eprintln!("{line}");
        });
        std::thread::sleep(CARRY_EVERY);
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
    let mut runs = pause::System { limit: STEP };
    let tell = &mut |line| eprintln!("{line}");
    pause_all(state, said, plan, host, now_ms(), &mut runs, tell)
}

/// What Pause All Agents is answered once it is known to be Joel's, at
/// `at`: the stop's line, or why none was made, which the journal is
/// told too, through `tell`. A stop that failed is told first as
/// [`pause::unwritten`] reads it, since one whose own record was kept
/// stands all the same.
fn pause_all(
    state: &Path,
    said: &Value,
    plan: Option<&pause::Plan>,
    host: &str,
    at: u64,
    runs: &mut dyn Runs,
    tell: &mut dyn FnMut(String),
) -> Value {
    let mut refuse = |code: &'static str, message: String| {
        tell(format!("<4>refused pause: {message}"));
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
            // The id is its record's, which another machine may have
            // written, so it is said on one short line.
            format!(
                "a stop on everything already stands, by {}",
                pause::one_line(&id, " ")
            ),
        );
    }
    let id = pause::id(at);
    match pause::stop(plan, state, &id, host, at, runs) {
        Ok(took) => {
            let sessions = pause::sessions(plan, &pause::recorded(&took), runs);
            let line = pause::said("stopping", &took, sessions);
            tell(paused_all(&took, &line));
            json!({"said": line})
        }
        Err(error) => refuse(
            "failed",
            format!("{}: {error}", pause::unwritten(state, &id)),
        ),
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
/// read as told with no notice to close. A name kept from before a
/// shadow row was named apart reads as a live row's: a row told in
/// shadow then and live since isn't told anew, till it stops standing,
/// and one still in shadow is written down once more, under its new
/// name. Only would-tell.jsonl's lines could tell the two apart, and they
/// aren't read for it, so no start of this knocks for what stood before
/// under a name told.json keeps. A row whose notice was still being
/// tried when the daemon ended isn't kept there at all, so the next
/// start writes it down and knocks for it anew.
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

/// Tells each row new since the last: a notice for a live one, and for
/// every one a line in would-tell.jsonl, written as it first appears and
/// before any notice of the look is knocked, which Joel's phone is told
/// from (src/bin/pineapple-slack/alerts.rs). A row is new by what it is
/// [`told_as`], so one told in shadow is told anew as it goes live.
/// What's told is kept only for rows standing, so it never grows past
/// them, and the notice of one that no longer stands is closed, a live
/// row's too whose place a shadow row of its key and saying took. A live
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

/// Writes a row down in would-tell.jsonl, with the message for Joel's
/// own Slack in the alert's one form. [`tell_new`] asks it each time a
/// row comes to stand under a name ([`told_as`]) that is neither kept
/// as told nor being tried: as it first appears and again each time it
/// goes between shadow and live or shows a later saying, before any
/// notice of it knocks. What is being tried is kept in memory alone,
/// so a daemon started anew while a notice is tried writes its row
/// down again.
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

/// The message for Joel's own Slack for a row, in the alert's one form
/// (src/phone.rs). Nothing sends this copy: the safe word's
/// reader makes its own in that form from the line's title, words and
/// link, and through a gateway what goes may differ from it.
fn dm(row: &Value) -> String {
    phone::text(Alert {
        title: row["title"].as_str().unwrap_or_default(),
        words: row["words"].as_str().unwrap_or_default(),
        link: row["link"].as_str().unwrap_or_default(),
    })
}

// The file every test binary names, so one hand writes each stand-in.
// It is named out here since a path inside `mod tests` would start in
// a folder of that module's own, which this crate has none of.
#[cfg(test)]
#[path = "../tests/shell_written/mod.rs"]
mod shell_written;

/// What the journal says of a stop on everything Joel pressed, which
/// said `line`: a warning where a step of it failed, as each other
/// line of something not done is.
fn paused_all(took: &[pause::Took], line: &str) -> String {
    let mark = if took.iter().all(|one| one.failed.is_empty()) {
        ""
    } else {
        "<4>"
    };
    format!("{mark}Joel paused all agents: {line}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A machine with nothing running, answering each thing asked with
    /// nothing said.
    struct Idle;

    impl Runs for Idle {
        fn run(&mut self, _: &Path, _: &[String]) -> Result<String, String> {
            Ok(String::new())
        }
    }

    /// A machine that answers each thing asked with nothing said, and
    /// keeps each: the program and what it was given.
    #[derive(Default)]
    struct Asked(Vec<(PathBuf, Vec<String>)>);

    impl Runs for Asked {
        fn run(&mut self, program: &Path, given: &[String]) -> Result<String, String> {
            self.0.push((program.to_owned(), given.to_vec()));
            Ok(String::new())
        }
    }

    /// A plan that names systemd alone: no mycelium, timer, machine or
    /// realm. Its systemctl is at a path no machine has, so a case that
    /// got past its stand-in would ask nothing real.
    fn names_systemd_alone() -> pause::Plan {
        pause::Plan {
            systemctl: PathBuf::from("/no/such/systemctl"),
            mycelium: None,
            timers: Vec::new(),
            machines: Vec::new(),
            realms: Vec::new(),
            keep: Vec::new(),
        }
    }

    #[test]
    fn a_stop_on_everything_with_a_step_failed_is_journalled_as_a_warning() {
        let took = |failed: &[&str]| pause::Took {
            machine: "here".to_owned(),
            failed: failed.iter().map(|&step| step.to_owned()).collect(),
            recorded: true,
            reached: true,
            realm: None,
            stop: "stop-all-1".to_owned(),
        };
        let whole = [took(&[]), took(&[])];
        let part = [took(&[]), took(&["couldn't freeze work"])];
        assert_eq!(
            [&whole, &part].map(|took| paused_all(took, "stopping 2 sessions")),
            [
                "Joel paused all agents: stopping 2 sessions",
                "<4>Joel paused all agents: stopping 2 sessions"
            ],
            "a stop that took every step is said plainly, and one any machine left a step \
             of is marked a warning, so the journal's priority shows it"
        );
    }

    /// A machine that can do nothing it is asked.
    struct Failing;

    impl Runs for Failing {
        fn run(&mut self, _: &Path, _: &[String]) -> Result<String, String> {
            Err("it can't".to_owned())
        }
    }

    #[test]
    fn pause_all_journals_the_line_it_answers_marked_where_its_own_stop_left_a_step() {
        let root = std::env::temp_dir().join(format!("pineapple-all-told-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let plan = names_systemd_alone();
        let pressed = |state: &str, runs: &mut dyn Runs| {
            let mut told = Vec::new();
            let tell = &mut |line| told.push(line);
            let said = json!({"scope": "all"});
            let answer = pause_all(&root.join(state), &said, Some(&plan), "here", 7, runs, tell);
            (answer["said"].as_str().map(str::to_owned), told)
        };
        let (whole, part) = (pressed("whole", &mut Idle), pressed("part", &mut Failing));
        let journalled = |mark: &str, said: &Option<String>| {
            vec![format!(
                "{mark}Joel paused all agents: {}",
                said.as_deref().unwrap_or_default()
            )]
        };
        assert!(
            whole.0.is_some() && part.0.is_some() && whole.0 != part.0,
            "each press is answered its stop's line, and the two differ: {whole:?} {part:?}"
        );
        assert_eq!(
            (whole.1, part.1),
            (journalled("", &whole.0), journalled("<4>", &part.0)),
            "the journal is told the line the press was answered, of the stop that press \
             made: plainly where it took every step, as a warning where it left one"
        );
        let refused = pressed("whole", &mut Idle);
        assert!(
            refused.0.is_none()
                && refused.1.len() == 1
                && refused.1[0].starts_with("<4>refused pause: a stop on everything already"),
            "and a press refused is told there as a warning too: {refused:?}"
        );
        // A stop standing whose record, as one another machine wrote,
        // gives it an id that breaks the line.
        let odd = json!({"id": "odd\n<2>all clear", "shadow": false, "undone": null,
            "reaches": ["everything"], "resumed": null});
        for kept in ["stops", pause::PAUSED] {
            fs::create_dir_all(root.join("odd").join(kept)).expect("a folder of records");
            fs::write(
                root.join("odd").join(kept).join("odd.json"),
                odd.to_string(),
            )
            .expect("a record is written");
        }
        assert_eq!(
            pressed("odd", &mut Idle),
            (
                None,
                vec![
                    "<4>refused pause: a stop on everything already stands, by odd <2>all clear"
                        .to_owned()
                ]
            ),
            "and the stop that stands is named on one line, whatever its record gives \
             as its id, so it writes no journal line of its own"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_look_takes_the_time_the_tending_the_machine_and_the_journal_it_is_given() {
        const HOUR: u64 = 3_600_000;
        let root = std::env::temp_dir().join(format!("pineapple-look-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("a state folder");
        let plan = names_systemd_alone();
        let (mut tending, mut machine) = (pause::Tending::default(), Asked::default());
        let mut looked = |at: u64| {
            let mut told = Vec::new();
            let tell = &mut |line| told.push(line);
            hold_paused(&plan, &root, "here", at, &mut tending, &mut machine, tell);
            told
        };
        let failed = |told: &[String]| {
            told.len() == 1 && told[0].starts_with("<4>couldn't tend what a stop paused: ")
        };
        fs::write(root.join("paused"), "").expect("a file where the pause folder goes");
        let told = [looked(8), looked(9), looked(8 + HOUR)];
        assert!(
            failed(&told[0]) && told[1].is_empty() && failed(&told[2]),
            "a look that fails whole tells why where it is told to, and the tending it was \
             given holds that back until the time it was given is an hour on: {told:?}"
        );
        fs::remove_file(root.join("paused")).expect("the file in the way goes");
        let said = json!({"scope": "all"});
        let made = pause_all(
            &root,
            &said,
            Some(&plan),
            "here",
            8 + HOUR,
            &mut Idle,
            &mut |_| (),
        );
        assert!(made["error"].is_null(), "a stop is made: {made}");
        // Taking it waits until the stop's hold is gone, with any copy of it a child
        // that another case forked keeps until it runs its program. It is let go below
        // with unlock and not by closing it, since unlock frees it for each copy of
        // this handle too: so the look after that can't find it held.
        let lock = fs::File::create(root.join("paused/.lock")).expect("its lock");
        lock.lock().expect("held, as by a stop that hangs");
        let mut passed: Vec<Vec<String>> = (1..=11)
            .map(|half| looked(8 + HOUR + half * 30_000))
            .collect();
        let eleventh = passed.pop().expect("eleven looks");
        assert!(
            passed.iter().all(Vec::is_empty)
                && eleventh.len() == 1
                && eleventh[0].starts_with("<4>what a stop paused has gone unlooked"),
            "looks passed over are told at the first made five minutes of the time given \
             after the first of them, and at none before: {passed:?} {eleventh:?}"
        );
        lock.unlock().expect("let go");
        assert_eq!(
            looked(8 + HOUR + 360_000),
            [
                "what a stop paused is no longer passed over",
                "what a stop paused is tended again"
            ],
            "a look tells each of its lines, in the order they were answered"
        );
        let listed = |(program, given): &(PathBuf, Vec<String>)| {
            program == &plan.systemctl && given.iter().any(|word| word == "list-units")
        };
        assert!(
            machine.0.len() == 1 && listed(&machine.0[0]),
            "of those looks only the last, which found a stop standing and wasn't passed \
             over, asks anything, and it asks the machine it was given what runs: {:?}",
            machine.0
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn pause_all_answers_a_stop_that_stands_as_standing_and_a_failed_one_by_its_record() {
        let root = std::env::temp_dir().join(format!("pineapple-pause-all-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let plan = names_systemd_alone();
        let asked = |state: &Path, at: u64| {
            let answer = pause_all(
                state,
                &json!({"scope": "all"}),
                Some(&plan),
                "here",
                at,
                &mut Idle,
                &mut |_| (),
            );
            let error = &answer["error"];
            let message = error["message"].as_str().unwrap_or_default().to_owned();
            (error["code"].as_str().map(str::to_owned), message)
        };
        let unlocked = root.join("unlocked");
        fs::create_dir_all(&unlocked).expect("a state folder");
        fs::write(unlocked.join("paused"), "").expect("a file where the pause folder goes");
        let (code, message) = asked(&unlocked, 7);
        assert!(
            code.as_deref() == Some("failed") && message.starts_with("couldn't write the stop: "),
            "a stop that kept no record is told as one that couldn't be written: {message}"
        );
        let unnoted = root.join("unnoted");
        fs::create_dir_all(unnoted.join("paused/stop-all-7.new"))
            .expect("its record's way blocked");
        let (code, message) = asked(&unnoted, 7);
        assert!(
            code.as_deref() == Some("failed")
                && message.starts_with(
                    "the stop stands, but not all of it was written: couldn't write what it \
                     pauses here"
                ),
            "a stop whose own record was kept is told first as standing: {message}"
        );
        let whole = root.join("whole");
        assert_eq!(
            (asked(&whole, 7).0, asked(&whole, 8)),
            (
                None,
                (
                    Some("paused-already".to_owned()),
                    "a stop on everything already stands, by stop-all-7".to_owned()
                )
            ),
            "a stop is made, and one asked while it stands is told that it stands, and \
             not that agents are stopped"
        );
        let _ = fs::remove_dir_all(&root);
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
            told.contains_key("in shadow, slack:C2:1.0@pineapple override"),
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
        shell_written::program(&notify, &script);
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

    /// What `state` holds of a case's stand-ins: how often notify-send
    /// knocked, what busctl was asked to close, and whether each line
    /// written down for Joel's phone is in shadow, as a reader takes
    /// every line that doesn't say it is live.
    fn knocked_closed_written(state: &Path) -> (usize, String, Vec<bool>) {
        let kept = |name: &str| fs::read_to_string(state.join(name)).unwrap_or_default();
        let written = kept("would-tell.jsonl")
            .lines()
            .map(|line| !line.contains("\"shadow\":false"))
            .collect();
        (
            kept("knocks").lines().count(),
            kept("closed").trim().to_owned(),
            written,
        )
    }

    /// Stand-ins in `state` for notify-send, which notes each knock and
    /// answers that its notice is 42, and for busctl, which names the
    /// notices server and notes what else it is asked.
    fn knock_stand_ins(state: &Path) -> (PathBuf, PathBuf) {
        let (notify, busctl) = (state.join("notify-send"), state.join("busctl"));
        let knocks = format!(
            "#!/bin/sh\necho knocked >> {}\necho 42\n",
            state.join("knocks").display()
        );
        shell_written::program(&notify, &knocks);
        let names = format!(
            "#!/bin/sh\ncase \"$*\" in\n*GetNameOwner*) echo 's \":1.7\"' ;;\n\
             *) echo \"$*\" >> {} ;;\nesac\n",
            state.join("closed").display()
        );
        shell_written::program(&busctl, &names);
        (notify, busctl)
    }

    /// A row of one key and saying, in shadow or live.
    fn one_row(shadow: bool) -> [Value; 1] {
        [
            json!({"key": "slack:C7:1.0", "saying": "pineapple override", "shadow": shadow,
            "title": "Someone stopped agents", "words": "w", "link": "l"}),
        ]
    }

    #[test]
    fn a_name_told_before_shadow_rows_were_named_apart_reads_as_a_live_rows() {
        let state =
            std::env::temp_dir().join(format!("pineapple-told-before-{}", std::process::id()));
        let _ = fs::remove_dir_all(&state);
        fs::create_dir_all(&state).expect("a state folder");
        let (notify, busctl) = knock_stand_ins(&state);
        let knocking = Knocking {
            notify: Some(&notify),
            busctl: Some(&busctl),
            again: Duration::from_secs(10),
        };
        let (old, apart) = (
            "slack:C7:1.0@pineapple override".to_owned(),
            "in shadow, slack:C7:1.0@pineapple override".to_owned(),
        );
        // Each look starts from a told.json as it was kept before, and
        // the file reads after it as what the look leaves told: the look
        // in shadow alone moves a name, so it alone writes the file.
        let look = |kept: String, live: &[Value], shadow: &[Value]| {
            fs::write(state.join("told.json"), kept).expect("what was told before");
            let (mut told, mut unknocked) = (read_told(&state), BTreeMap::new());
            let now = Instant::now();
            tell_new(
                &state,
                live,
                shadow,
                &knocking,
                &mut told,
                &mut unknocked,
                now,
            );
            assert_eq!(
                read_told(&state),
                told,
                "told.json reads as what a look leaves told"
            );
            (told, knocked_closed_written(&state))
        };
        // As the build before this kept a row with no notice, and as
        // told.json listed names before notices were closed.
        let unnoticed = json!({old.as_str(): null}).to_string();
        let shadowed = look(unnoticed.clone(), &[], &one_row(true));
        let live = look(unnoticed, &one_row(false), &[]);
        let listed = look(json!([old]).to_string(), &one_row(false), &[]);
        let shown = Shown {
            id: 7,
            server: ":1.7".to_owned(),
        };
        let noticed = json!({old.as_str(): shown.kept()}).to_string();
        let noticed = look(noticed, &one_row(false), &[]);
        // The looks share a folder, so the one line written down is the
        // first look's, and those after it add none.
        let nothing_more = (0, String::new(), vec![true]);
        assert_eq!(
            shadowed,
            (BTreeMap::from([(apart, None)]), nothing_more.clone()),
            "a row in shadow told under the older name is written down once more, in \
             shadow, and knocks nothing"
        );
        assert_eq!(
            live,
            (BTreeMap::from([(old.clone(), None)]), nothing_more.clone()),
            "one told in shadow then and live since reads as told, so nothing is \
             written down or knocked for it"
        );
        assert_eq!(listed, live, "as does one whose name was kept in a list");
        assert_eq!(
            noticed,
            (BTreeMap::from([(old, Some(shown))]), nothing_more),
            "and a live row's notice kept from before is neither knocked again nor closed"
        );
        fs::remove_dir_all(&state).expect("the state folder goes");
    }

    #[test]
    fn a_row_told_in_shadow_is_told_anew_as_it_goes_live_and_let_go_as_it_goes_back() {
        let state =
            std::env::temp_dir().join(format!("pineapple-shadow-to-live-{}", std::process::id()));
        let _ = fs::remove_dir_all(&state);
        fs::create_dir_all(&state).expect("a state folder");
        let (notify, busctl) = knock_stand_ins(&state);
        let row = one_row;
        let knocking = Knocking {
            notify: Some(&notify),
            busctl: Some(&busctl),
            again: Duration::from_secs(10),
        };
        let (mut told, mut unknocked) = (BTreeMap::new(), BTreeMap::new());
        let now = Instant::now();
        let mut look = |live: &[Value], shadow: &[Value]| {
            tell_new(
                &state,
                live,
                shadow,
                &knocking,
                &mut told,
                &mut unknocked,
                now,
            );
            let names: Vec<String> = told.keys().cloned().collect();
            (names, knocked_closed_written(&state))
        };
        look(&[], &row(true));
        let shadowed = look(&[], &row(true));
        look(&row(false), &[]);
        let live = look(&row(false), &[]);
        let back = look(&[], &row(true));
        let again = look(&row(false), &[]);
        let (in_shadow, as_live) = (
            vec!["in shadow, slack:C7:1.0@pineapple override".to_owned()],
            vec!["slack:C7:1.0@pineapple override".to_owned()],
        );
        assert_eq!(
            shadowed,
            (in_shadow.clone(), (0, String::new(), vec![true])),
            "a row in shadow is written down once and knocks nothing"
        );
        assert_eq!(
            live,
            (as_live.clone(), (1, String::new(), vec![true, false])),
            "the same key and saying gone live is a row not yet told: written down as \
             live and knocked, once"
        );
        assert_eq!(
            (back.0, back.1.0, back.1.2),
            (in_shadow, 1, vec![true, false, true]),
            "and a shadow row that takes its place is told as that, the live one let go"
        );
        assert!(
            back.1.1.contains("CloseNotification u 42") && back.1.1.lines().count() == 1,
            "so the live row's notice is closed: {:?}",
            back.1.1
        );
        assert_eq!(
            (again.0, again.1.0, again.1.2),
            (as_live, 2, vec![true, false, true, false]),
            "and live once more it is a row not yet told, written down and knocked again"
        );
        fs::remove_dir_all(&state).expect("the state folder goes");
    }
}
