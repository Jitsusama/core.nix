//! The agents daemon: follows what each source says of Joel's sessions,
//! makes Agents' rows from all of it in one loop, and serves them to the
//! launcher over the socket systemd holds for it, each watch told only
//! the rows that moved; and does a row's act as the shell asks by it,
//! steering its session through the node (acts.rs); and serves the
//! sessions there are to reopen, keeping what Joel says of them
//! (reopen.rs), what the sessions landed, keeping what of it he has
//! read (landed.rs), and what the sessions answered of his talks,
//! saying where he read it (answered.rs);
//! and says while agents' starts are stopped, letting them start again
//! as the shell asks (`starts_stopped.rs`).
//!
//! Usage: `agents --vocabulary WORDS [--node NODE] --to-do TODO --windows
//! WINDOWS --spend SPEND --orchestrators ORCHESTRATORS --restore RESTORE
//! --kept KEPT --landed LANDED --steer STEER --shells SHELLS [--switched
//! SWITCHED --clone CLONE] [--harness HARNESS] [--switches SWITCHES]
//! [--quests QUESTS] --socket SOCKET`, where WORDS is the launcher's
//! words.json, NODE the mycelium node's socket, TODO the to-do daemon's,
//! WINDOWS the windows daemon's, SPEND spend-watch's collection (its
//! budgets.json and its status.json, for the heartbeat that says the
//! watch runs, read from beside it), ORCHESTRATORS the harness's list of
//! them, RESTORE its list of sessions to reopen, KEPT the daemon's own
//! file of what Joel said of those (where each session's window sat is
//! kept beside it, in arrangement.json, and where those moving onto pi's
//! host sat, in kept-places.json), LANDED its file of the landings he
//! has read (those it saw in a session's presence are kept beside it, in
//! landings-seen.json), STEER the harness's steer folders, which keep each
//! session's talks, SHELLS the launcher's own folders, where it kept them
//! before the daemon did, SWITCHED update-to-main's answer to its last
//! ask and CLONE a clone of core's, which together say what of core's
//! and mycelium's merges run, so a landing of theirs waits for its
//! switch before To Try holds it (carried.rs; the core is kept beside
//! KEPT, in carried.json), and with neither nothing waits; HARNESS is
//! where pi-packages installs the harness, which says the same of its
//! landings; SWITCHES the integration's record of switches, a line each,
//! which says when each of core's merges reached the machine; QUESTS the
//! folder of the quests' own, where a quest kept home is read for its
//! title (`kept_titles`). A machine with no realm runs no node, so it's
//! started with none, and serves the sessions to reopen alone. A check
//! whose shell runs outside its unit adds `--reads-from-any` (read.rs),
//! which the unit never gives. Its help,
//! its failures and its exits take the terminal kit's shape (`help()`).

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc::RecvTimeoutError;
use std::sync::{Arc, RwLock, mpsc};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use terminal_kit::{Exit, Failure, Help};

use agents::acts;
use agents::arrangement::{Arrangement, Still};
use agents::asks;
use agents::cells;
use agents::clock;
use agents::feedback::{self, Landings};
use agents::floor::Floor;
use agents::inputs::Inputs;
use agents::kept_places::KeptPlaces;
use agents::landed::Reading;
use agents::peered::{Answers, Presses, sprouts_for_the_shell};
use agents::read::{self, Reads};
use agents::reopen::Kept;
use agents::row::Words;
use agents::seen::Seen;
use agents::served::{Served, Tier};
use agents::sources::{self, Heard, Paths};
use agents::starts::{self, Keeping};
use agents::starts_stopped;
use agents::tell::{self, Routes};
use agents::turns::{Part, Turns};
use agents::unreached;
use agents::wants::kept::Gave;
use agents::wants::{self, PUT_OFF_FOR_MS, PutOff, Wants};
use agents::watching;
use agents::windows;
use daemon_serve::asks::Domain;
use daemon_serve::serve::{self, Own, Shared};
use serde_json::{Value, json};

/// The daemon as the launcher knows it: Agents' ready rows, how the
/// mycelium stands together, each session's drawer, and the sessions
/// there are to reopen, with Sessions to Reopen's own words. A landing's
/// drawer is told only to a watch naming it, as the shell does for the
/// few it's about to draw (landed.rs), and a place of the mycelium's,
/// with its headline, only while a watch names it (ready.rs).
const DOMAIN: Domain = Domain {
    name: "agents",
    kinds: &[
        "row",
        "head",
        "summary",
        "drawer",
        "reopen",
        "restoring",
        "to-reopen",
        "recent",
        "landed",
        "landed-drawer",
        "landed-days",
        "try",
        // Served by no record now: the shell stopped reading the closed
        // orchestrators' own records on 14 December 2026. It stays
        // listed while a shell from before that may still be up, which
        // names it among the kinds of its one watch and would have that
        // watch refused whole, its rows with it, were the kind unknown.
        "closed",
        "agent-window",
        "arrangement",
        "kept-places",
        "want",
        wants::kept::ungiven::KIND,
        "talks",
        cells::KIND,
        starts::KIND,
    ],
    sole: &[],
    named_only: &["landed-drawer"],
};

/// What `agents --help` says: each file, socket and folder it reads,
/// as its unit names them.
fn help() -> Help {
    Help::new("agents", "makes Agents' rows ready for the launcher")
        .example(
            "agents --vocabulary FILE --socket FILE",
            "and the rest, as its unit runs it",
        )
        .option("--vocabulary FILE", "the launcher's words")
        .option("--node SOCKET", "mycelium's node, where there's one")
        .option("--to-do SOCKET", "the to-do daemon's")
        .option("--windows SOCKET", "the windows daemon's")
        .option("--spend FILE", "spend-watch's collection")
        .option("--orchestrators FILE", "the harness's orchestrators")
        .option("--restore FILE", "the sessions there are to reopen")
        .option("--kept FILE", "what was said of those, its own")
        .option("--landed FILE", "the landings read, its own")
        .option("--steer FOLDER", "the sessions' inboxes")
        .option("--shells FOLDER", "each shell's own state")
        .option("--switched FILE", "what of core runs, with --clone")
        .option("--clone FOLDER", "core's bare clone, with --switched")
        .option("--harness FOLDER", "where the harness is installed")
        .option("--switches FILE", "the switches made, with --clone")
        .option(
            "--quests FOLDER",
            "the hyphae's own folders, where kept here",
        )
        .option("--map URL", "the realm's map, where the machine serves one")
        .option("--void-with WORDS", "what does a line said into the void")
        .option(read::FROM_ANY, "a check's alone: any program says he read")
        .option("--socket FILE", "where it serves the rows")
        .exit(Exit::Failed, "it couldn't serve or hear its sources")
        .exit(Exit::Config, "the vocabulary couldn't be read")
}

/// This boot, as Linux names it, or none where it isn't said, when no
/// boot's sessions are offered as the last boot's.
const BOOT_ID: &str = "/proc/sys/kernel/random/boot_id";

/// What Joel said of landings, kept beside what he has read, never
/// rewritten, for the daily loop that reads on from where it left off
/// (80ECO2, 2026-11-11), and read as the daemon starts for how each talk
/// of it went.
const FEEDBACK: &str = "feedback.jsonl";

/// Where everything it reads and serves is.
struct Args {
    vocabulary: PathBuf,
    node: Option<PathBuf>,
    to_do: PathBuf,
    windows: PathBuf,
    spend: PathBuf,
    orchestrators: PathBuf,
    restore: PathBuf,
    kept: PathBuf,
    landed: PathBuf,
    steer: PathBuf,
    shells: PathBuf,
    switched: Option<PathBuf>,
    clone: Option<PathBuf>,
    harness: Option<PathBuf>,
    switches: Option<PathBuf>,
    quests: Option<PathBuf>,
    map: Option<String>,
    void: Option<Vec<String>>,
    reads_from_any: bool,
    socket: PathBuf,
}

/// What it was started with, every path named.
///
/// # Errors
///
/// Asked wrongly, 64, naming the first flag it needs and wasn't given.
fn args(args: &[String]) -> Result<Args, Failure> {
    let said = |flag: &str| {
        let at = args.iter().position(|one| one == flag)?;
        args.get(at + 1).cloned()
    };
    let named = |flag: &str| said(flag).map(PathBuf::from);
    let needed = |flag: &str| {
        named(flag).ok_or_else(|| {
            Failure::new(Exit::Usage, format!("agents needs {flag}")).try_this("agents --help")
        })
    };
    Ok(Args {
        vocabulary: needed("--vocabulary")?,
        node: named("--node"),
        to_do: needed("--to-do")?,
        windows: needed("--windows")?,
        spend: needed("--spend")?,
        orchestrators: needed("--orchestrators")?,
        restore: needed("--restore")?,
        kept: needed("--kept")?,
        landed: needed("--landed")?,
        steer: needed("--steer")?,
        shells: needed("--shells")?,
        switched: named("--switched"),
        clone: named("--clone"),
        harness: named("--harness"),
        switches: named("--switches"),
        quests: named("--quests"),
        map: said("--map"),
        void: agents::void::words_of(said("--void-with").as_deref()),
        reads_from_any: args.iter().any(|one| one == read::FROM_ANY),
        socket: needed("--socket")?,
    })
}

/// What the shell says of one session, by its address alone, handed `told`
/// to the daemon's loop. Joel opened its drawer at `now`, so he's read
/// what it answered him, if anything (`heard`). Or of the windows here on
/// one another machine runs: its join ended by no act of Joel's, its
/// window shutting under it at `now`, which is then offered to reopen
/// (`join-shut`), or one joined it, which is offered no more (`joined`);
/// what's offered is read from the node's own record of it, so no ask
/// says the words Reopen runs. None for any other ask.
fn by_address(said: &Value, now: i64, told: &mpsc::Sender<Heard>) -> Option<Value> {
    let ask = ["heard", "join-shut", "joined"]
        .into_iter()
        .find(|ask| said["ask"] == *ask)?;
    let Some(address) = said["address"].as_str().filter(|one| !one.is_empty()) else {
        return Some(json!({"error": {"code": "not-an-ask",
            "message": format!("a {ask} names no `address`")}}));
    };
    let heard = match ask {
        "heard" => Heard::Opened(address.to_owned(), now),
        "joined" => Heard::Joined(address.to_owned()),
        _ => Heard::JoinShut(address.to_owned(), now),
    };
    let _ = told.send(heard);
    Some(json!({ask: address}))
}

/// What the daemon answers of its own, beside its records: what the shell
/// says, handed `told` to the daemon's loop, and a row's act, done by
/// asking the node at `node`, refused where there's none, and a line Joel
/// tells whoever `routes` says hears it. Joel's feedback on one of
/// `landings` is kept in the file at `kept`. An answer goes to the one
/// of `wants` its session asks. `pressed` is the surface the shell,
/// proved the sender of an ask, says a key pressed it on (peered.rs),
/// which an act steered says the node.
fn own(
    told: mpsc::Sender<Heard>,
    node: Option<PathBuf>,
    routes: Routes,
    (landings, wants): (Landings, Wants),
    kept: PathBuf,
) -> Answers {
    Arc::new(move |said, pressed| {
        // What Joel says of the sessions to reopen: Not Now on the last
        // boot's, or Forget on one of them.
        if said["ask"] == "put-off" {
            let _ = told.send(Heard::PutOff);
            return Some(json!({"put-off": true}));
        }
        // The session is named by pi's id for it as `session`, since `id`
        // is the ask's own.
        if said["ask"] == "forget" {
            let Some(id) = said["session"].as_str().filter(|id| !id.is_empty()) else {
                return Some(json!({"error": {"code": "not-an-ask",
                    "message": "a forget names no `session`"}}));
            };
            let _ = told.send(Heard::Forget(id.to_owned()));
            return Some(json!({"forgot": id}));
        }
        // Where the windows of sessions moving onto pi's host sat, all of
        // them, as the shell says each time one's kept or let go.
        if said["ask"] == "keep-places" {
            let Some(kept) = KeptPlaces::said(&said["places"]) else {
                return Some(json!({"error": {"code": "not-an-ask",
                    "message": "a keep-places names no `places`, each a place by a session"}}));
            };
            let count = kept.places.len();
            let _ = told.send(Heard::KeepPlaces(kept));
            return Some(json!({"kept": count}));
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_millis());
        // That he read a landing is answered by the connection it came
        // on, since only the launcher may say so (read.rs).
        if let Some(answer) = by_address(said, i64::try_from(now).unwrap_or(0), &told) {
            return Some(answer);
        }
        // What a line told, a want answered or a row's act changes comes
        // back through the node's watches, so the loop is told he asked,
        // and makes the rows at once for a moment after (floor.rs): as
        // the ask comes, and again once the node has taken it, since the
        // node is given five seconds to answer and his moment, counted
        // from the ask alone, could be over before it had.
        if said["ask"] == "tell" {
            let _ = told.send(Heard::Asked);
            let answer = tell::answer(said, &routes, node.as_deref(), now);
            if answer.get("sent").is_some_and(node_took) {
                let _ = told.send(Heard::Asked);
            }
            return Some(answer);
        }
        // Joel's words on a landing, sent to whoever landed it, and the
        // line kept of a talk told the loop, whose drawer says how it went.
        if said["ask"] == "feedback" {
            let (answer, line) =
                feedback::answer(said, &landings, &routes, node.as_deref(), &kept, now);
            if let Some(line) = line.filter(|line| line["by"] == "talk") {
                let _ = told.send(Heard::FedBack(line));
            }
            return Some(answer);
        }
        // Joel's Not Now on the ask a session's row showed him, refused
        // once it asks anew: kept for an hour, which the want's record
        // says, ringing for nothing.
        if let Some(named) = wants.put_off(said) {
            return Some(match named {
                Ok((known, sum)) => {
                    let _ = told.send(Heard::PutOffWant(known.clone(), sum, now));
                    json!({"putOff": known, "forMs": u64::try_from(PUT_OFF_FOR_MS).unwrap_or(0)})
                }
                Err(why) => json!({"error": {"code": "not-an-ask", "message": why}}),
            });
        }
        if said["ask"] == "answer" {
            let _ = told.send(Heard::Asked);
        }
        // His answer to what a session asks while it is unheard is kept
        // for when it says the ask again, never steered at it now.
        if let Some(kept) = wants.kept_answer_by(said, node.as_deref(), now, pressed) {
            return Some(match kept {
                Ok((address, answer)) => {
                    let at = i64::try_from(now).unwrap_or(0);
                    let _ = told.send(Heard::KeptAnswer(address.clone(), answer, at));
                    json!({"kept": address})
                }
                Err(refused) => unreached::said(said, refused),
            });
        }
        if let Some(answered) = wants.answer_by(said, node.as_deref(), now, pressed) {
            if node_took(&answered) {
                let _ = told.send(Heard::Asked);
            }
            // One the node wouldn't hand on is kept, never refused him.
            let on = (now, pressed);
            return Some(unreached::kept(&wants, said, answered, on, &told));
        }
        // Words for a session this machine only hears of go nowhere:
        // the node hands such a session a pick alone.
        if let Some(refused) = wants::relayed::talk_refused(said, &routes) {
            return Some(refused);
        }
        acts::steer_for(said, (&landings, &routes), now).map(|steer| {
            let _ = told.send(Heard::Asked);
            let answer = match &node {
                Some(node) => acts::done_by(steer, node, pressed),
                None => acts::nodeless(steer),
            };
            if node_took(&answer) {
                let _ = told.send(Heard::Asked);
            }
            answer
        })
    })
}

/// Whether the node may have taken the ask `answer` is to: it answered
/// with no error, or was sent it and fell silent, so what came of it may
/// yet come back through its watches.
fn node_took(answer: &Value) -> bool {
    answer
        .get("error")
        .is_none_or(|error| error["code"] == "unanswered")
}

/// Hands the node each answer of Joel's kept for a session that was
/// unheard as he gave it and says its ask again at `ms` (wants/kept.rs),
/// on a thread of its own, since the node is given five seconds to
/// answer; the loop hears how each went (`Heard::WantGiven`). One the
/// node may have taken is held taken (`node_took`), so no session is
/// handed his answer twice. With no node none is handed, and each
/// stays kept.
///
/// One for a session that is heard and asks it no more goes as a talk
/// of words (kept.rs's `settled`), by [`kept_steer`].
fn give_kept(inputs: &Inputs, node: Option<&Path>, to: &mpsc::Sender<Heard>, ms: i64) {
    let Some(node) = node else {
        return;
    };
    for give in inputs.kept_wants.to_give(ms) {
        let (node, to) = (node.to_owned(), to.clone());
        thread::spawn(move || {
            let now = u128::try_from(ms).unwrap_or(0);
            // One for a session this machine only hears of goes by
            // the node's interface, as its press did (wants/relayed.rs).
            let afar = wants::relayed::of(&give.record).is_some();
            let gave = match kept_steer(&give, now) {
                Err(why) => Gave::Refused(why),
                Ok(steer) if afar => {
                    let steer = wants::relayed::asked_on(steer, give.surface);
                    unreached::gave_afar(&acts::done(Ok(steer), &node))
                }
                Ok(steer) => unreached::gave(&acts::done_by(Ok(steer), &node, give.surface)),
            };
            let _ = to.send(Heard::WantGiven(give.address, gave));
        });
    }
}

/// The node's ask for an answer kept, as it is handed at `now`: a talk
/// where what is kept says his answer in words, which answers no ask
/// of its session's, and else his answer to the ask kept, held to and
/// naming the raising that ask says (wants.rs's `handed_of`).
///
/// A talk that says when he gave its words (`at`, kept.rs's `to_give`)
/// is his words alone to a line its session says again, and is dated
/// then: the harness counts a steer from the earliest of its `at`, its
/// file's name and now, so it ends the want as a line he typed does
/// and none raised after he wrote. His words kept for another raising
/// go as his answer naming it, dated the same. Only what is kept
/// dates a steer: one asked at the socket is said now (`steer_of`).
fn kept_steer(give: &wants::kept::Give, now: u128) -> Result<Value, String> {
    let mut steer = acts::steer_of(&give.ask, now)
        .or_else(|| wants::handed_of(&give.ask, &give.record, now))
        .unwrap_or_else(|| Err("what is kept of it is no answer".to_owned()))?;
    if give.ask["at"].is_string() {
        steer["steer"]["at"] = give.ask["at"].clone();
    }
    Ok(steer)
}

/// The launcher opening on Agents asks the daemon nothing: its watch,
/// paced while it's shut, is kept on with no pace. That's Joel looking,
/// so the loop hears it as his and makes what the floor still owed
/// (floor.rs): the rows he reads and acts on are then a making old, not
/// up to a second, and what he does next that the shell sends the node
/// itself, a wake or Deal With It, shows at once inside his three
/// seconds. The shell drops the pace for a program walking the launcher
/// from outside too, so a walk lifts the floor as he does, until the
/// shell tells the daemon of his acts and an opening need lift nothing.
/// What the watch held back is told before this making, and what the
/// launcher takes of the two as an opening's rows being made is its own
/// to say (Steady.js's making).
fn openings_for_the_shell(shared: &Shared, told: mpsc::Sender<Heard>) {
    shared.on_unpaced(Box::new(move || {
        let _ = told.send(Heard::Unpaced);
    }));
}

/// Follows the windows daemon: its windows, its workspaces, and Screens'
/// rows alone, for what each screen is, since a place names its screen
/// by that rather than by a connector a dock can change.
fn follow_windows(windows: &Path, to: &mpsc::Sender<Heard>) {
    sources::follow(windows.to_owned(), "window", Heard::Windows, to.clone());
    sources::follow(
        windows.to_owned(),
        "workspace",
        Heard::Workspaces,
        to.clone(),
    );
    sources::follow_asking(
        windows.to_owned(),
        json!({"kind": "row", "place": "displays"}),
        Heard::Screens,
        to.clone(),
    );
}

/// How long the loop waits at `at` for something to be said: a minute at
/// most, or less where places are to be kept once the windows are still,
/// a making owed is held by the floor between them (floor.rs), or a
/// want's hour, a landing's day, a want's ride through its machine's
/// redial or Joel's day ends ([`clock::wait_for`]), or the places are
/// `owed` a making from machines' measures they were held back from.
type Waits<'a> = (&'a Still, &'a Floor, Option<Duration>);
fn wait((still, floor, owed): Waits, inputs: &Inputs, at: Instant) -> Duration {
    let now = clock::now_ms();
    let ms = i64::try_from(now).unwrap_or(i64::MAX);
    clock::wait_for(
        [still.wait(at), floor.wait(at)].into_iter().flatten().min(),
        &[
            owed,
            inputs.put_off.wait(now),
            inputs.kept_wants.wait(ms),
            inputs.landed_due(ms),
            inputs.rides_end(ms),
            clock::day_ends_in(ms),
        ],
    )
}

/// Everything said, waiting for it as long as [`wait`] says; none once
/// that wait ends, and an error once nothing can be said any more. The
/// inputs are read only to say how long to wait and never through the
/// wait, so nothing that would write them stands behind a minute of it.
fn hear(
    heard: &mpsc::Receiver<Heard>,
    (still, floor, places): (&Still, &Floor, &watching::Places),
    inputs: &RwLock<Inputs>,
) -> Result<Vec<Heard>, RecvTimeoutError> {
    let at = Instant::now();
    let long = {
        let inputs = watching::read(inputs);
        wait((still, floor, places.due(&inputs, at)), &inputs, at)
    };
    let first = match heard.recv_timeout(long) {
        Ok(first) => Some(first),
        Err(RecvTimeoutError::Timeout) => None,
        Err(gone) => return Err(gone),
    };
    let mut said: Vec<Heard> = first.into_iter().collect();
    // Everything said meanwhile is taken before the rows are made, so
    // sources speaking at once make the rows once.
    while let Ok(more) = heard.try_recv() {
        said.push(more);
    }
    Ok(said)
}

/// The inputs as the daemon starts: what it keeps read from its own
/// files, or from the shell's where it has kept none yet.
fn started(words: Words, paths: &Paths, kept: (Keeping, wants::kept::Kept)) -> Inputs {
    let (starts, kept_wants) = kept;
    // What the reading of the wants put off left out is said here, the
    // once it is read: nothing else tells why one he put off rang again.
    let put_off = paths.kept.with_file_name(wants::PUT_OFF_FILE);
    let (put_off, left_out) = PutOff::read_noting(&put_off, clock::now_ms());
    for line in left_out {
        eprintln!("{line}");
    }
    Inputs {
        words,
        boot: std::fs::read_to_string(BOOT_ID)
            .map(|id| id.trim().to_owned())
            .unwrap_or_default(),
        kept: Kept::read(&paths.kept),
        missions: agents::delivered::Kept::beside(&paths.orchestrators),
        home: std::env::var("HOME").unwrap_or_default(),
        read: Reading::read(&paths.landed).unwrap_or_else(|| Reading::from_shell(&paths.shells)),
        arrangement: Arrangement::read(&paths.arrangement)
            .unwrap_or_else(|| Arrangement::from_shell(&paths.shells)),
        portals_open: std::env::var_os("XDG_RUNTIME_DIR")
            .map(std::path::PathBuf::from)
            .filter(|runtime| runtime.is_absolute())
            .map(|runtime| runtime.join(agents::portals::FOLDER))
            .unwrap_or_default(),
        processes: "/proc".into(),
        kept_places: KeptPlaces::read(&paths.kept_places)
            .unwrap_or_else(|| KeptPlaces::from_shell(&paths.shells)),
        fed_back: feedback::kept(&paths.landed.with_file_name(FEEDBACK)),
        seen: Seen::read(&Seen::beside(&paths.landed)),
        put_off,
        kept_wants,
        starts,
        ..Inputs::default()
    }
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        serve(args(&context.args)?)
    })
}

/// The launcher's words at `path`, or 78 when they can't be read.
fn vocabulary(path: &Path) -> Result<Words, Failure> {
    std::fs::read_to_string(path)
        .map_err(|why| why.to_string())
        .and_then(|text| Words::from_vocabulary(&text).map_err(|why| why.to_string()))
        .map_err(|why| {
            Failure::new(
                Exit::Config,
                format!("agents can't read the vocabulary {}", path.display()),
            )
            .because(why)
        })
}

/// Takes the shell's connections on the daemon's socket from here on.
///
/// # Errors
///
/// 1 when it can't listen on its socket.
fn listening(shared: &Arc<Shared>, socket: &Path) -> Result<(), Failure> {
    let listener = serve::listen(socket).map_err(|why| {
        Failure::new(
            Exit::Failed,
            format!("agents can't listen on {}", socket.display()),
        )
        .because(why.to_string())
    })?;
    serve::accept(Arc::clone(shared), listener);
    Ok(())
}

/// Hears the files the rows are made from, or fails with 1, and the
/// sessions' inboxes, without which only talks not yet taken go unshown.
fn follow_files(paths: &Paths, to: mpsc::Sender<Heard>) -> Result<(), Failure> {
    if let Err(why) = sources::follow_inboxes(&paths.steer, to.clone()) {
        eprintln!(
            "agents: can't hear the sessions' inboxes, so talks not yet taken go unshown: {why}"
        );
    }
    sources::follow_files(paths, to).map_err(|why| {
        Failure::new(Exit::Failed, "agents can't hear the files it reads").because(why.to_string())
    })
}

/// What the daemon's socket answers by, as `serve` wires `answers`: what
/// serves its own asks, unpressed, with the places' among them, what
/// keeps the places' own (asks.rs), and the answers a press is given,
/// each keeping whom he spoke to.
fn answered_by(
    answers: Answers,
    (kept, node): (&Path, Option<&Path>),
    to: &mpsc::Sender<Heard>,
) -> (Arc<Shared>, Arc<asks::Asks>, Answers) {
    let unpressed = Arc::clone(&answers);
    let own: Own = Box::new(move |said| unpressed(said, None));
    let (shared, asks) = asks::shared(DOMAIN, own, (kept, node), to);
    let pressed = asks.pressing(answers);
    (shared, asks, pressed)
}

/// Serves the rows until the sources it hears from are gone.
///
/// # Errors
///
/// 78 when the vocabulary can't be read, and 1 when it can't listen on
/// its socket or hear the files it reads.
fn serve(args: Args) -> Result<(), Failure> {
    let words = vocabulary(&args.vocabulary)?;
    if let Some(quests) = args.quests.clone() {
        agents::kept_titles::kept_in(quests);
    }
    let (to, heard) = mpsc::channel();
    // What the poll and Let Them Start last told of agents' starts, so
    // each tells only what moved since either.
    let starts_told = Arc::new(starts_stopped::Told::new(to.clone()));
    let routes = Routes::default();
    let landings = Landings::default();
    let wants = Wants::default();
    // Kept beside what Joel has read, never rewritten, for the daily loop
    // that reads on from where it left off (80ECO2, 2026-11-11).
    let kept = args.landed.with_file_name(FEEDBACK);
    let answers = own(
        to.clone(),
        args.node.clone(),
        routes.clone(),
        (landings.clone(), wants.clone()),
        kept,
    );
    let (shared, asks, pressed) = answered_by(answers, (&args.kept, args.node.as_deref()), &to);
    // Read before the socket listens, so a shell's first ask of which are
    // kept is answered from them, though no record is served yet.
    let (keeps, reads) = Reads::with_keeps(&args.kept, landings.clone(), args.reads_from_any);
    sprouts_for_the_shell(
        &shared,
        args.node.clone(),
        keeps.0.clone(),
        (to.clone(), reads),
        (Arc::clone(&starts_told), words.starts.clone()),
        Presses::by_the_shell(pressed),
        args.void.clone(),
    );
    openings_for_the_shell(&shared, to.clone());
    let mut mycelium = watching::follow(&shared, to.clone(), asks, &args.steer);
    listening(&shared, &args.socket)?;
    // Borrowed, and the loop's ear kept below, for handing the node his
    // kept answers as the rows are made (`give_kept`).
    if let Some(node) = &args.node {
        agents::node::follow(node, &to);
        starts_stopped::follow(node.clone(), starts_told);
    }
    sources::follow(args.to_do, "to-do", Heard::ToDos, to.clone());
    follow_windows(&args.windows, &to);
    let paths = Paths {
        budgets: args.spend.with_file_name("budgets.json"),
        status: args.spend.with_file_name("status.json"),
        spend: args.spend,
        orchestrators: args.orchestrators,
        restore: args.restore,
        arrangement: args.kept.with_file_name("arrangement.json"),
        kept_places: args.kept.with_file_name("kept-places.json"),
        carried: args.kept.with_file_name("carried.json"),
        kept: args.kept,
        switched: args.switched,
        clone: args.clone,
        harness: args.harness,
        switches: args.switches,
        landed: args.landed,
        steer: args.steer,
        shells: args.shells,
    };
    follow_files(&paths, to.clone())?;
    let mut inputs = started(words, &paths, keeps);
    // Told of no map, or of an empty one, it offers none to open.
    inputs.map = args.map.filter(|map| !map.is_empty());
    // Shared for reading, so a search is answered beside the loop as it
    // makes (watching.rs's `holding`); only the weighing writes them.
    let inputs = mycelium.holding(inputs);
    let mut served = Served::default();
    let mut held_landed = Arc::clone(served.landed());
    let (mut still, mut floor) = (Still::default(), Floor::default());
    let mut turns = Turns::from(Instant::now());
    while let Ok(said) = hear(&heard, (&still, &floor, &mycelium), &inputs) {
        // The rows are made again only once something they read may have
        // moved, or a time came due, as a want put off needs Joel again:
        // the node says each live session again as its presence is
        // written, and making them at each kept the daemon at 57 to 85%
        // of a core (perf, 2026-12-02).
        let ms = i64::try_from(clock::now_ms()).unwrap_or(i64::MAX);
        let began = turns.turned(Instant::now());
        // What the fleet says of itself is made at most once a second,
        // how its sessions do whole only as a watch is next told of it,
        // a row they bring with the rows alone until then; what Joel
        // asks, and all that's heard just after, at once.
        let heard = (&mut still, floor.paced_by(&shared));
        // What was heard is weighed with the inputs held for writing, the
        // one time a search waits on the loop: it makes none of the rows.
        // All that follows reads them, beside whatever search is asked.
        let (made, inputs) = mycelium.weighed_in(&inputs, said, heard, &paths, (began, ms));
        give_kept(&inputs, args.node.as_deref(), &to, ms);
        turns.weighed(&inputs.weighing, Instant::now());
        // A drawer is made only while a watch names it, so one first
        // named is drawn here, before any making (served_drawn.rs).
        served.draw_named(&shared, |keys| inputs.drawers_of(keys, clock::now_ms()));
        let Some(ahead) = made else {
            // A place's own rows are owed as its watch begins, all the
            // same; what sessions said that is left to a watch's pace
            // is made for the places as after the making it once had.
            let places = inputs.weighing.left && mycelium.serve(&shared, &inputs)
                || !inputs.weighing.left && mycelium.serve_moved(&shared, &inputs);
            turns.places_alone(places, Instant::now());
            continue;
        };
        let moved = served.take(turns.timed(Part::Making, || inputs.made_by(&mut floor, &served)));
        turns.made(&moved, (ahead, floor.last()), Instant::now());
        // The landings are read again only once they were made again, and
        // only what moved is told: 4,997 of them, read and cloned at every
        // move, kept the daemon at 49% of a core (perf, 2026-11-16). Made
        // again while no served record moved, feedback holds them as they
        // were; the newest are kept even so, freeing the older set rather
        // than holding two of about 3 MB each.
        if !Arc::ptr_eq(&held_landed, served.landed()) {
            held_landed = Arc::clone(served.landed());
            if !moved.is_empty() {
                landings.hold(held_landed.iter());
            }
        }
        let windows = moved.holds(windows::KIND);
        if !moved.is_empty() {
            // Each thing asked that is new here says so, with how long
            // after it began it came (wants.rs's reached).
            for line in wants.hold(served.but_landed(), ms) {
                eprintln!("{line}");
            }
            shared.mend(moved.changed, &moved.gone, json!({}));
        }
        turns.lap(Part::Telling, Instant::now());
        // A quest can change whom a line reaches with no row moving. A
        // light making is made for how sessions held do alone, which
        // decides whom none reaches (tell.rs), so only a window's
        // record it moved has them held again.
        if floor.tier() != Tier::Light || windows {
            inputs.routed(&routes, &served);
        }
        turns.lap(Part::Routes, Instant::now());
        turns.places(mycelium.serve(&shared, &inputs), Instant::now());
    }
    Ok(())
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod sprouts;

#[cfg(test)]
#[path = "main_pressed_tests.rs"]
mod pressed;

#[cfg(test)]
#[path = "main_bid_tests.rs"]
mod bid;
