//! The agents daemon: follows what each source says of Joel's sessions,
//! makes Agents' rows from all of it in one loop, and serves them to the
//! launcher over the socket systemd holds for it, each watch told only
//! the rows that moved; and does a row's act as the shell asks by it,
//! steering its session through the node (acts.rs); and serves the
//! sessions there are to reopen, keeping what Joel says of them
//! (reopen.rs), what the sessions landed, keeping what of it he has
//! read (landed.rs), the closed orchestrators (closed.rs), and what the
//! sessions answered of his talks, saying where he read it (answered.rs);
//! and says while agents' starts are stopped, letting them start again
//! as the shell asks (`starts_stopped.rs`).
//!
//! Usage: `agents --vocabulary WORDS [--node NODE] --to-do TODO --windows
//! WINDOWS --spend SPEND --orchestrators ORCHESTRATORS --restore RESTORE
//! --kept KEPT --landed LANDED --steer STEER --shells SHELLS [--switched
//! SWITCHED --clone CLONE] [--harness HARNESS] [--switches SWITCHES]
//! [--quests QUESTS]
//! --socket SOCKET`, where
//! WORDS is the launcher's
//! words.json, NODE the mycelium node's socket, TODO the to-do daemon's,
//! WINDOWS the windows daemon's, SPEND spend-watch's collection (its
//! budgets.json read from beside it), ORCHESTRATORS the harness's list of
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
//! landings; SWITCHES the
//! integration's record of switches, a line each, which says when each
//! of core's merges reached the machine; QUESTS the folder of the quests'
//! own, where a quest kept home is read for its title (`kept_titles`).
//! A machine with no realm runs no node,
//! so it's started with none, and serves the sessions to reopen alone.
//! Its help, its failures and its exits take the terminal kit's shape
//! (`help()`).

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::mpsc::RecvTimeoutError;
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use terminal_kit::{Exit, Failure, Help};

use agents::acts;
use agents::arrangement::{Arrangement, Still};
use agents::asker;
use agents::asks;
use agents::cells;
use agents::clock;
use agents::feedback::{self, Landings};
use agents::floor::Floor;
use agents::inputs::Inputs;
use agents::kept_places::KeptPlaces;
use agents::landed::Reading;
use agents::makings::Makings;
use agents::offers;
use agents::places;
use agents::reopen::Kept;
use agents::row::Words;
use agents::said::Said;
use agents::seen::Seen;
use agents::served::Served;
use agents::session::Session;
use agents::sources::{self, Heard, Paths};
use agents::sprout;
use agents::starts::{self, Keeping, Starts};
use agents::starts_stopped;
use agents::tell::{self, Routes};
use agents::wants::{self, PUT_OFF_FOR_MS, PutOff, Wants};
use agents::watching;
use daemon_serve::asks::Domain;
use daemon_serve::serve::{self, Own, Shared};
use serde_json::{Value, json};

/// The daemon as the launcher knows it: Agents' ready rows, how its
/// sessions stand together, each session's drawer, and the sessions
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
        "closed",
        "agent-window",
        "arrangement",
        "kept-places",
        "want",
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
            "the quests' own folders, where kept here",
        )
        .option("--map URL", "the realm's map, where the machine serves one")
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
/// of `wants` its session asks.
fn own(
    told: mpsc::Sender<Heard>,
    node: Option<PathBuf>,
    routes: Routes,
    (landings, wants): (Landings, Wants),
    kept: PathBuf,
) -> Own {
    Box::new(move |said| {
        // The shell says whether the screen is shared, as Quiet.qml knows
        // it from niri's casts, so no amount is served while it is.
        if said["ask"] == "sharing" {
            let sharing = said["sharing"].as_bool().unwrap_or(false);
            let _ = told.send(Heard::Sharing(sharing));
            return Some(json!({"sharing": sharing}));
        }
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
        // Joel reads landings, by their keys, as he opens one or its drawer.
        if said["ask"] == "read" {
            let Some(keys) = said["keys"].as_array() else {
                return Some(json!({"error": {"code": "not-an-ask",
                    "message": "a read names no `keys`"}}));
            };
            let keys: Vec<String> = keys
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect();
            let count = keys.len();
            let _ = told.send(Heard::Read(keys, i64::try_from(now).unwrap_or(0)));
            return Some(json!({"read": count}));
        }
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
        if let Some(answered) = wants.answer(said, node.as_deref(), now) {
            if node_took(&answered) {
                let _ = told.send(Heard::Asked);
            }
            return Some(answered);
        }
        acts::steer_of(said, now).map(|steer| {
            let _ = told.send(Heard::Asked);
            let answer = match &node {
                Some(node) => acts::done(steer, node),
                None => json!({"error": {"code": "unsteered",
                    "message": "this machine runs no node to steer it through"}}),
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

/// Start New Work, where it can begin, whether the cloud can take it, and
/// Let Them Start, asked of
/// `node` only for the shell, told apart by the connection each came on,
/// so no agent lifts the stop Joel put on their starts or reads his
/// places; what the node says of the starts once they're let start is
/// `stood` at once, rather than at the next poll. Feedback, a sprout,
/// the places and letting them start wait on the node, so none holds up
/// an ask after it. Each start the shell names by a
/// token is kept on disk before the node is asked, its end before the
/// shell hears it, and its told before that's answered, until the shell
/// says it told Joel its end (starts.rs), so neither a restart of the
/// shell nor one of this daemon ends it untold or tells it twice. The
/// loop is told each change, to serve the starts' records anew.
fn sprouts_for_the_shell(
    shared: &Shared,
    node: Option<PathBuf>,
    keeping: Keeping,
    told: mpsc::Sender<Heard>,
    (stood, words): (Arc<starts_stopped::Told>, Said),
) {
    shared.peered(
        &[
            sprout::ASK,
            places::ASK,
            offers::ASK,
            starts::TOLD,
            starts::KEPT,
            starts_stopped::ASK,
        ],
        Box::new(move |said, stream| {
            if said["ask"] == places::ASK {
                return Some(places::answer(|| asker::the_shell(stream), node.as_deref()));
            }
            if said["ask"] == offers::ASK {
                return Some(offers::answer(|| asker::the_shell(stream), node.as_deref()));
            }
            if said["ask"] == starts_stopped::ASK {
                let (answer, now) =
                    starts_stopped::answer(asker::the_shell(stream), node.as_deref(), &words);
                if let Some(now) = now {
                    stood.tell(now);
                }
                return Some(answer);
            }
            // Whether the change reached the disk: a start or its end is
            // answered either way, the shell being told as it would be with
            // no file, but a told isn't taken, so the shell sends it again
            // rather than a restart serving it a second time.
            let keep = |change: &dyn Fn(&mut Starts)| {
                let kept = keeping.change(change);
                if let Err(why) = &kept {
                    eprintln!("agents: can't keep {}: {why}", starts::FILE);
                }
                let _ = told.send(Heard::StartsMoved);
                kept
            };
            if said["ask"] == starts::KEPT {
                return Some(json!({"kept": keeping.kept(&starts::told_of(said))}));
            }
            let asker = asker::the_shell(stream);
            if said["ask"] == starts::TOLD {
                return Some(match asker {
                    Ok(()) => {
                        let tokens = starts::told_of(said);
                        match keep(&|kept: &mut Starts| kept.told(&tokens)) {
                            Ok(()) => json!({"told": tokens.len()}),
                            Err(why) => json!({"error": {"code": "unkept",
                                "message": format!("can't keep {}: {why}", starts::FILE)}}),
                        }
                    }
                    Err(why) => json!({"error": {"code": "untold", "message": why}}),
                });
            }
            // Only the shell's are kept, so no other program fills the file.
            let token = asker.as_ref().ok().and_then(|()| starts::token_of(said));
            if let Some(token) = &token {
                let at = clock::now_ms();
                let _ = keep(&|kept: &mut Starts| kept.begun(token, at));
            }
            let answer = sprout::answer(said, asker, node.as_deref());
            if let Some(token) = &token {
                let _ = keep(&|kept: &mut Starts| kept.ended(token, &answer));
            }
            Some(answer)
        }),
    );
    // Told asks the shell's systemd who the shell is, as a sprout does.
    // An answer waits on the node up to acts.rs's PATIENCE, so queued
    // behind the shell's other acts it could come back after the Talk lets
    // a second go (TalkAnswers.js's SENT_STANDS_MS).
    shared.slow(&[
        "answer",
        "feedback",
        sprout::ASK,
        places::ASK,
        offers::ASK,
        starts::TOLD,
        starts_stopped::ASK,
    ]);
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
        let _ = told.send(Heard::Asked);
    }));
}

/// Follows the node: every kind of record it holds that Agents reads.
/// Its sessions are followed with how their watch stands, so what was in
/// reach is stamped as the node hangs up (sources.rs's `sessions_stand`).
fn follow_node(node: &Path, to: &mpsc::Sender<Heard>) {
    sources::follow_standing(
        node.to_owned(),
        json!({"kind": "session"}),
        Heard::Sessions,
        Heard::SessionsStand,
        to.clone(),
    );
    sources::follow(node.to_owned(), "job", Heard::Jobs, to.clone());
    sources::follow(node.to_owned(), "quest", Heard::Quests, to.clone());
    sources::follow(node.to_owned(), "talk", Heard::Talks, to.clone());
    sources::follow(node.to_owned(), "team", Heard::Teams, to.clone());
    sources::follow(node.to_owned(), "network", Heard::Networks, to.clone());
    sources::follow(node.to_owned(), "carry", Heard::Carries, to.clone());
    sources::follow(node.to_owned(), "landing", Heard::Landings, to.clone());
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
/// redial or Joel's day ends ([`clock::wait_for`]).
fn wait((still, floor): (&Still, &Floor), inputs: &Inputs, at: Instant) -> Duration {
    let now = clock::now_ms();
    let ms = i64::try_from(now).unwrap_or(i64::MAX);
    clock::wait_for(
        [still.wait(at), floor.wait(at)].into_iter().flatten().min(),
        &[
            inputs.put_off.wait(now),
            inputs.landed_due(ms),
            inputs.rides_end(ms),
            clock::day_ends_in(ms),
        ],
    )
}

/// Everything said, waiting for it as long as [`wait`] says; none once
/// that wait ends, and an error once nothing can be said any more.
fn hear(
    heard: &mpsc::Receiver<Heard>,
    waits: (&Still, &Floor),
    inputs: &Inputs,
) -> Result<Vec<Heard>, RecvTimeoutError> {
    let first = match heard.recv_timeout(wait(waits, inputs, Instant::now())) {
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
fn started(words: Words, paths: &Paths, starts: Keeping) -> Inputs {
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
    let starts_said = words.starts.clone();
    let routes = Routes::default();
    let landings = Landings::default();
    let wants = Wants::default();
    // Kept beside what Joel has read, never rewritten, for the daily loop
    // that reads on from where it left off (80ECO2, 2026-11-11).
    let kept = args.landed.with_file_name(FEEDBACK);
    let own = own(
        to.clone(),
        args.node.clone(),
        routes.clone(),
        (landings.clone(), wants.clone()),
        kept,
    );
    let (shared, asks) = asks::shared(DOMAIN, own, (&args.kept, args.node.as_deref()), &to);
    // Read before the socket listens, so a shell's first ask of which are
    // kept is answered from them, though no record is served yet.
    let keeping = Keeping::read(&args.kept.with_file_name(starts::FILE), clock::now_ms());
    sprouts_for_the_shell(
        &shared,
        args.node.clone(),
        keeping.clone(),
        to.clone(),
        (Arc::clone(&starts_told), starts_said),
    );
    openings_for_the_shell(&shared, to.clone());
    let mut mycelium = watching::follow(&shared, to.clone(), asks, &args.steer);
    listening(&shared, &args.socket)?;
    if let Some(node) = args.node {
        follow_node(&node, &to);
        starts_stopped::follow(node.clone(), starts_told);
    }
    sources::follow(args.to_do, "to-do", Heard::ToDos, to.clone());
    follow_windows(&args.windows, &to);
    let paths = Paths {
        budgets: args.spend.with_file_name("budgets.json"),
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
    follow_files(&paths, to)?;
    let mut inputs = started(words, &paths, keeping);
    // Told of no map, or of an empty one, it offers none to open.
    inputs.map = args.map.filter(|map| !map.is_empty());
    let mut served = Served::default();
    let mut held_landed = Rc::clone(served.landed());
    let mut still = Still::default();
    let mut makings = Makings::from(Instant::now());
    let mut floor = Floor::default();
    while let Ok(said) = hear(&heard, (&still, &floor), &inputs) {
        // The rows are made again only once something they read may have
        // moved, or a time came due, as a want put off needs Joel again:
        // the node says each live session again as its presence is
        // written, and making them at each kept the daemon at 57 to 85%
        // of a core (perf, 2026-12-02).
        let ms = i64::try_from(clock::now_ms()).unwrap_or(i64::MAX);
        let began = Instant::now();
        // What the fleet says of itself is made at most once a second;
        // what Joel asks, and all that's heard just after, at once.
        let heard = (&mut still, &mut floor);
        let Some(ahead) = inputs.weighed(said, heard, &paths, (began, ms)) else {
            // A place's own rows are owed as its watch begins, all the same.
            mycelium.serve_moved(&shared, &inputs);
            continue;
        };
        let moved = served.take(inputs.made());
        let any_moved = !moved.is_empty();
        // The landings are read again only once they were made again, and
        // only what moved is told: 4,997 of them, read and cloned at every
        // move, kept the daemon at 49% of a core (perf, 2026-11-16). Made
        // again while no served record moved, feedback holds them as they
        // were; the newest are kept even so, freeing the older set rather
        // than holding two of about 3 MB each.
        if !Rc::ptr_eq(&held_landed, served.landed()) {
            held_landed = Rc::clone(served.landed());
            if !moved.is_empty() {
                landings.hold(held_landed.iter());
            }
        }
        if !moved.is_empty() {
            // Each thing asked that is new here says so, with how long
            // after it began it came (wants.rs's reached).
            for line in wants.hold(served.but_landed(), ms) {
                eprintln!("{line}");
            }
            shared.mend(moved.changed, &moved.gone, json!({}));
        }
        // A quest can change whom a line reaches with no row moving. No
        // window's record is among Landed's, so those aren't read.
        routes.hold(
            inputs.sessions.records().map(|(_, one)| Session(one)),
            inputs.quests.records().map(|(_, one)| one),
            served.but_landed(),
        );
        mycelium.serve(&shared, &inputs);
        makings.made(began.elapsed(), any_moved, ahead);
        if let Some(line) = makings.said(Instant::now()) {
            eprintln!("{line}");
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod sprouts;
