//! The to-do daemon: what clears each of Joel's to-dos by itself. Every
//! session that needs him writes its quest's to-dos to `mission/waiting`
//! through `mesh_wait`, each saying how it will be known done and ready: a
//! check to run, a signal the machine gives, or only his word. This runs
//! the checks and hears the signals, and writes what it found to
//! `mission/verdicts.json`, which it alone writes: the harness settles a
//! to-do found done and marks one found ready, and For You, through the
//! mycelium node, says each as it stands. That file sits in a folder
//! anything running as the account may write, a command inside the
//! harness's sandbox too, and a file replaced whole can't be closed to
//! one. So it keeps its verdicts in a folder of its own as well (OWN),
//! which a sandbox can be given read-only, writes there first, and
//! reads what was done from there alone as it starts, never from the
//! file anything may write. While what goes by that folder's name is a
//! link, it writes nothing there and takes nothing as done, and goes on
//! judging, answering the shell and writing the file its readers read.
//! Each of the two is written when what was found isn't what the daemon
//! last wrote there, and one that couldn't be is said by itself and
//! tried at the next tick.
//!
//! It holds what it found for the shell too, over a socket in the shell's
//! daemon interface (daemon-serve, Joel's word answered by acts.rs),
//! beside each to-do as its owner wrote it, Joel's own word on it, the
//! looks the agents left him, and what waits counted whole (stream.rs),
//! so the bar's For You mark lights from one record rather than the
//! shell watching three folders; each look done with as For You's
//! History lists it, a row ready to draw (history.rs); and each thing
//! the mycelium's receptors caught and still keep, as a review asked
//! of him (caught.rs). No ask is taken from that socket before the
//! first telling, so a watch never holds less than what stands.
//!
//! A session on another machine writes no file here, so what it has
//! waiting on him it says in its presence, which the mycelium node
//! hands on: given the node's socket (NODE), the daemon follows its
//! sessions and holds each such to-do beside the folder's, judging a
//! boot, a switch or a sign-in one waits on as this machine gives it
//! where the item names this machine, running no check of one, and
//! keeping what it finds of one in memory alone, apart from the
//! folder's (far.rs).
//!
//! Usage: `to-do WAITING VERDICTS SIGNINS CORE [--own OWN] [--root DIR]
//! [--follower UNIT] [--git GIT] [--journalctl JOURNALCTL] [--systemctl
//! SYSTEMCTL] [--node NODE [--far FAR]] [--socket SOCKET [--looks LOOKS] [--settled SETTLED]
//! [--words WORDS] [--rose ROSE] [--caught CAUGHT [--reviews-at PLACE]]]`. ROSE is
//! the file it keeps why each to-do rose in, and which it has listed, so
//! a start of the daemon is no rising; without it they are held in
//! memory alone (rose.rs). CAUGHT is
//! the folder the mycelium's receptors keep their items in, read and
//! never written; PLACE is where a change of the reviews receptor's
//! opens, `https://` and a host's name, none told as opening without it.
//! OWN is a folder it alone writes, its verdicts kept
//! there as `verdicts.json` beside VERDICTS, none kept without it.
//! FAR is the file it keeps each to-do a session on another machine
//! said in, so one stays listed while its session isn't heard; without
//! it they are held in memory alone (far/kept.rs). His clears on such
//! to-dos are kept beside it, as `cleared.json`, and none is taken
//! without it (acts/clear.rs).
//! SOCKET is where it answers, none served without it; LOOKS
//! the harness's folder of looks, each of which it writes as Joel opens
//! or clears it; SETTLED the file of Joel's word, which it writes as he
//! says it; WORDS the launcher's words.json, each to-do
//! worded in it for For You (worded.rs). WAITING is the folder of
//! to-dos, SIGNINS the folder whose files each service's sign-in touches,
//! CORE where core's bare clone is kept. ROOT, `/` by default, is where
//! `/proc/stat`, `/sys` and the system profile are read, so a test can
//! stand in for the machine; UNIT is update-to-main's follower, a user
//! unit, `none` to read no journal. GIT and JOURNALCTL are the daemon's
//! own; SYSTEMCTL, `none` to ask nothing, says the user manager's
//! environment at each check, so a check has the PATH a session's shell
//! has now, rather than the daemon's from before the desktop set it.
//! A check runs only where its owner is said to be outside every sandbox.
//! NODE is the mycelium node's socket, whose sessions it follows, none
//! followed without it.
//!
//! It wakes only for a change: a to-do file, a sign-in, the system
//! profile, a file a to-do waits on, a journal line, a check falling
//! due, a check's run ending, or a look waiting going to History by the
//! clock. With a node followed it wakes at each session the node says
//! too, and judges only where a to-do one on another machine says reads
//! otherwise. A device has no event here, so while a to-do waits on one the
//! devices are read each ten seconds. A folder kept for the shell, the
//! looks' or the one Joel's word is in, tells the shell of its own
//! files and wakes a judging for a name only while a to-do waits on
//! a file toward it: others write beside his word, as the asks put
//! to each quest are kept there, at a rate this one doesn't set. A
//! to-do found done stays done,
//! through a restart too, until it leaves its file, so a check that
//! passed once isn't run again to be taken back.
//!
//! Long because the one loop is here whole: what wakes it, what it holds
//! between wakes, and the folders it hears, each of which only that loop
//! reads; the pieces it calls on are modules of their own.

mod acts;
mod bounded;
mod caught;
mod far;
mod history;
mod interface;
mod judge;
mod laid;
mod looked;
mod owed;
mod pace;
mod rose;
mod sends;
mod session;
mod settle;
mod sources;
mod stream;
mod tells;
mod todo;
mod verdicts;
mod worded;
mod words;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ffi::OsString;
use std::fs;
use std::io::{self, BufRead, BufReader};
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use daemon_serve::serve::{self, Shared};
use daemon_serve::watch;
use inotify::{Inotify, WatchDescriptor, WatchMask, Watches};
use serde_json::json;
use terminal_kit::{Exit, Failure, Help};

use acts::Acts;
use interface::DOMAIN;
use judge::Facts;
use pace::{Pace, Run};
use todo::{Knowing, Sandbox, Signal, ToDo};
use verdicts::{For, State, Verdict};

/// How often the devices are read while a to-do waits on one, in seconds.
const DEVICES_EVERY: i64 = 10;

/// How often, in seconds, the journal is told how many of his dones on
/// far to-dos rest (acts/passed.rs).
const COUNT_EVERY: i64 = 60 * 60;

/// What wakes the daemon: a change to judge again, which runs only a new
/// to-do's check, as a to-do file or a file waited on does; a signal, a
/// sign-in or a switch, which may change what every check finds, so each
/// runs again; or a journal line, which is a signal when it says a
/// switch. A file's folder can be as busy as the runtime folder, so its
/// changes never hurry a check. A check's run, as it ends, is judged at
/// once. A look or Joel's word changes only what the shell is told,
/// unless a to-do waits toward its folder.
enum Woken {
    Changed,
    Said,
    /// A name heard in a folder kept for the shell, or the looks'
    /// folder itself gone or changed, by that folder's watch: judged
    /// only while a to-do waits toward it, which the daemon knows as
    /// it wakes and the thread that hears doesn't.
    Beside(WatchDescriptor),
    /// What the receptors keep changed, or their folder came or went:
    /// told the shell, judging nothing.
    Caught,
    /// What a watch of the node's said, of its sessions or of the
    /// realm's machines: judged only where it changes a to-do a session
    /// on another machine says, since a session's presence is written
    /// every few seconds.
    Far(far::Heard),
    /// What the node's watch of its talks said: read only for how a
    /// session answered a done handed to it (acts/turned.rs).
    Talked(serde_json::Value),
    Signal,
    Journal(String),
    Ran {
        key: String,
        check: String,
        run: Run,
    },
    /// Core's history fetched for the core named, or why it wasn't.
    Fetched {
        core: Option<String>,
        result: Result<(), String>,
    },
}

struct Paths {
    waiting: PathBuf,
    verdicts: PathBuf,
    /// The folder it alone writes, where its verdicts are kept first.
    own: Option<PathBuf>,
    signins: PathBuf,
    root: PathBuf,
    /// The harness's looks and the shell's settled.json, for the shell.
    looks: Option<PathBuf>,
    settled: Option<PathBuf>,
    /// The launcher's words, for the shell.
    words: Option<PathBuf>,
    /// The folder the receptors keep their items in, for the shell.
    caught: Option<PathBuf>,
    /// Where a change of the reviews receptor's opens, for the shell.
    reviews_at: Option<String>,
    /// The file the to-dos said on other machines are kept in.
    far: Option<PathBuf>,
    /// The file why each to-do rose is kept in, for the shell.
    rose: Option<PathBuf>,
}

struct Daemon {
    paths: Paths,
    core: sources::Core,
    watches: Watches,
    /// The folders watched for every to-do, never let go, one entry
    /// for each thing a folder is watched for.
    fixed: Vec<WatchDescriptor>,
    /// The watches on the folder of to-dos and the folder of sign-ins,
    /// as last asked for, each with whether its last ask was refused
    /// while the folder stood.
    own: [(WatchDescriptor, bool); 2],
    /// The watches a change on hurries every check, for the thread
    /// that hears: the sign-ins' as it stands now among them.
    signals: Arc<Mutex<Vec<WatchDescriptor>>>,
    /// The folders watched toward each file a to-do waits on, let go once
    /// none does.
    folders: HashMap<PathBuf, WatchDescriptor>,
    /// What it writes its verdicts by, for the thread that hears: a
    /// change to one of those names in its folder wakes nothing,
    /// whatever else watches that folder and by whatever name.
    quiet: Arc<Mutex<Vec<Unheard>>>,
    /// The folders every to-do needs that one waited toward a file in
    /// at the last tick: a name heard in one kept for the shell wakes
    /// a judging only while its folder is here.
    waited: Vec<WatchDescriptor>,
    /// The folders kept for the shell, each as the kernel knew it at
    /// the start, for a tick toward one that can't ask for its watch:
    /// whatever name reaches it, it is that folder for as long as the
    /// one that stood at the start does.
    shells: Vec<(Inode, WatchDescriptor)>,
    /// Its own folder and the file beside's, each as last named, kept
    /// for a tick that can't name one afresh.
    named: [Option<Unheard>; 2],
    facts: Facts,
    follower: sources::Follower,
    /// Each check's runs, by `<key>:done` or `<key>:ready`.
    paces: HashMap<String, Pace>,
    /// When each to-do first reached the state it's in.
    since: HashMap<String, (State, i64)>,
    /// The core the clone was last fetched for, so it's fetched once a
    /// switch.
    fetched: Option<String>,
    /// When fetching it next may be tried, after one failed.
    fetch_again: Option<i64>,
    /// Whether a fetch is under way, on a thread of its own.
    fetching: bool,
    /// What was last found of each to-do, a done one kept as it was.
    found: BTreeMap<String, Verdict>,
    /// What the file beside the to-dos last took, and what its own folder
    /// did: each is written when it doesn't hold what is found, so a
    /// fault at one never has the other written again.
    written: Option<String>,
    kept: Option<String>,
    /// What says the user manager's environment at each check, if anything.
    systemctl: Option<PathBuf>,
    /// Where each check's run is told as it ends.
    tell: Sender<Woken>,
    /// The to-dos sessions on other machines say, as the node's watch
    /// of its sessions last said them (far.rs).
    far: far::Said,
    /// The keys of what was last found that were to-dos of sessions on
    /// other machines, whose verdicts are kept apart from the folder's.
    afar: BTreeSet<String>,
    /// The to-dos as last read, for the shell.
    todos: Vec<ToDo>,
    /// The looks and Joel's word as last read, for the shell.
    beside: stream::Beside,
    /// History's rows of looks, as last made from them.
    history: history::History,
    /// What the receptors keep, as last read, for the shell.
    caught: caught::Caught,
    /// What the shell is told, where a socket is served.
    shared: Option<(Arc<Shared>, Arc<Acts>)>,
    /// The shell's socket, until the first telling: no connection is
    /// taken from it before the records stand, so a watch opened as
    /// the daemon starts waits for them and is never answered with
    /// none held, which a surface would take for every to-do rising.
    listening: Option<UnixListener>,
    /// Why each to-do told rose, and which are listed (rose.rs), where
    /// a socket is served.
    rose: Option<Arc<rose::Rose>>,
    /// The words each to-do is said in for For You, where it's given them.
    words: Option<words::Words>,
    /// When the journal was last told how many of his dones rest
    /// (acts/passed.rs), in seconds of the epoch.
    counted: Option<i64>,
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_secs()).ok())
        .unwrap_or_default()
}

/// Now, in milliseconds, as a look's times are.
fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_millis()).ok())
        .unwrap_or_default()
}

fn signal_words(signal: &Signal) -> String {
    match signal {
        Signal::Boot => "boot".into(),
        Signal::Switch(None) => "switch".into(),
        Signal::Switch(Some(commit)) => format!("switch:{commit}"),
        Signal::Signin(service) => format!("signin:{service}"),
        Signal::Device(name) => format!("device:{name}"),
        Signal::File(path) => format!("file:{}", path.display()),
    }
}

impl Daemon {
    fn profile(&self) -> PathBuf {
        self.paths.root.join("nix/var/nix/profiles/system")
    }

    /// Asks again for the watches on the folders it reads its to-dos
    /// and sign-ins in, adding to what each is heard for: the same
    /// watch where the folder stands, a new one where it was made
    /// again, since the kernel let the old one go with the old folder
    /// or left it on one moved aside. A new one takes the old one's
    /// place: among the fixed, so no to-do leaving lets it go, and for
    /// the sign-ins' among the watches that hurry every check. The old
    /// one is let go, unless something else is still heard by it, so a
    /// folder moved aside wakes nothing more.
    fn watch_its_own(&mut self) {
        let folders = [self.paths.waiting.clone(), self.paths.signins.clone()];
        for (at, folder) in folders.iter().enumerate() {
            // Held while the sign-ins' watch is asked for, so the thread
            // that hears takes no change on a new one for any other.
            let mut signals = self.signals.lock().unwrap_or_else(PoisonError::into_inner);
            let watch = match self.watches.add(folder, own_mask() | WatchMask::MASK_ADD) {
                Ok(watch) => watch,
                // A folder that is gone has no watch to ask for. Where
                // the folder it lies in is heard for the shell, its name
                // made again wakes the tick that asks; elsewhere the
                // next tick asks, whatever wakes it.
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(error) => {
                    // Said once, until an ask is answered: every tick asks.
                    if !self.own[at].1 {
                        let folder = folder.display();
                        eprintln!(
                            "<4>{folder} can't be watched, so nothing in it is heard: {error}"
                        );
                    }
                    self.own[at].1 = true;
                    continue;
                }
            };
            self.own[at].1 = false;
            let old = std::mem::replace(&mut self.own[at].0, watch.clone());
            if old == watch {
                continue;
            }
            if let Some(held) = self.fixed.iter().position(|kept| *kept == old) {
                self.fixed.swap_remove(held);
            }
            self.fixed.push(watch.clone());
            if at == SIGNINS {
                if let Some(held) = signals.iter().position(|kept| *kept == old) {
                    signals.swap_remove(held);
                }
                signals.push(watch);
            }
            let toward = self.folders.values().any(|kept| *kept == old);
            if !toward && !self.fixed.contains(&old) {
                // Gone already where its folder is: nothing to let go.
                let _ = self.watches.remove(old);
            }
        }
    }

    /// Reads again what the to-dos wait on, each only while one does.
    fn read_facts(&mut self, todos: &[ToDo]) {
        let signals: Vec<&Signal> = todos
            .iter()
            .flat_map(|t| [&t.done_when, &t.ready_when])
            .filter_map(|k| match k {
                Some(Knowing::Signal(signal)) => Some(signal),
                _ => None,
            })
            .collect();
        let stat = fs::read_to_string(self.paths.root.join("proc/stat")).unwrap_or_default();
        self.facts.boot = sources::boot(&stat);
        self.facts.profile = sources::changed(&self.profile());
        self.facts.switches.clone_from(&self.follower.switches);
        self.facts.core.clone_from(&self.follower.core);
        self.facts.signins = sources::signins(&self.paths.signins);
        self.facts.devices = if signals.iter().any(|s| matches!(s, Signal::Device(_))) {
            sources::devices(&self.paths.root.join("sys"))
        } else {
            Vec::new()
        };
        self.facts.files.clear();
        let before: Vec<WatchDescriptor> = self.folders.values().cloned().collect();
        // A folder no to-do waits toward any more is heard for the
        // shell alone. What is heard there while this tick runs is
        // judged after it, by what it found.
        self.waited.clear();
        let mut wanted = Vec::new();
        for signal in &signals {
            if let Signal::File(path) = signal {
                wanted.extend(self.watch_toward(path));
                if let Some(at) = sources::changed(path) {
                    self.facts.files.insert(path.clone(), at);
                }
            }
        }
        self.folders.retain(|folder, _| wanted.contains(folder));
        // A watch no name is kept by any more is let go; one that
        // another name still reaches its folder by stays, and one that
        // has since become a folder's that every to-do needs.
        for watch in before {
            let toward = self.folders.values().any(|kept| *kept == watch);
            if !toward && !self.fixed.contains(&watch) {
                // Gone already where its folder is: nothing to let go.
                let _ = self.watches.remove(watch);
            }
        }
        let commits: Vec<&str> = signals
            .iter()
            .filter_map(|s| match s {
                Signal::Switch(Some(commit)) => Some(commit.as_str()),
                _ => None,
            })
            .collect();
        let at = now();
        let may = self.fetch_again.is_none_or(|again| at >= again);
        if commits.is_empty() {
            self.fetch_again = None;
        } else if self.fetched != self.follower.core && may && !self.fetching {
            // A fetch can take minutes on a slow network, so it runs on a
            // thread of its own and every other to-do is judged meanwhile;
            // a switch's is judged again once it's told.
            let mut wanted: Vec<String> = commits.iter().map(|&c| c.to_owned()).collect();
            wanted.extend(self.follower.core.clone());
            let (core, tell) = (self.follower.core.clone(), self.tell.clone());
            self.fetching = true;
            self.core.clone().fetch_apart(wanted, move |result| {
                let result = result.map_err(|e| e.to_string());
                let _ = tell.send(Woken::Fetched { core, result });
            });
        }
    }

    /// Takes in a fetch as it ends.
    fn fetched(&mut self, core: Option<String>, result: Result<(), String>) {
        self.fetching = false;
        match result {
            Ok(()) => {
                self.fetched = core;
                self.fetch_again = None;
            }
            Err(error) => {
                // Tried again only after the longest wait a check has,
                // rather than on every wake.
                self.fetch_again = Some(now() + pace::LONGEST);
                eprintln!("<4>core's history couldn't be fetched: {error}");
            }
        }
    }

    /// Watches the nearest folder toward `path` that's there, so its
    /// coming is heard however deep it is, answering which. The watch is
    /// added to whatever else watches that folder, and one of the folders
    /// every to-do needs is never let go: it is kept as waited in
    /// instead.
    ///
    /// The kernel is asked at every tick, since a watch stays on the
    /// folder it was put on, whatever becomes of its name: one moved
    /// aside or removed, and made again, is another folder, and the
    /// watch kept for the name gives way to the one on what is there
    /// now. The move is itself heard, and a removal by the watch the
    /// kernel lets go with it, so a tick comes to ask. A folder that
    /// can't be watched now keeps the watch it had, and one kept for
    /// the shell the watch put on it at the start.
    fn watch_toward(&mut self, path: &Path) -> Option<PathBuf> {
        let mask = WatchMask::CREATE
            | WatchMask::MOVED_TO
            | WatchMask::CLOSE_WRITE
            | WatchMask::DELETE
            | WatchMask::MOVED_FROM
            | WatchMask::ATTRIB
            | WatchMask::MOVE_SELF
            | WatchMask::MASK_ADD;
        let mut at = path.parent();
        while let Some(folder) = at {
            if folder.is_dir() {
                let had = || {
                    let kept = self.folders.get(folder).cloned();
                    kept.or_else(|| {
                        let at = inode(folder)?;
                        let shell = self.shells.iter().find(|(shell, _)| *shell == at);
                        shell.map(|(_, watch)| watch.clone())
                    })
                };
                let watch = self.watches.add(folder, mask).ok().or_else(had);
                match watch {
                    Some(watch) if self.fixed.contains(&watch) => {
                        self.folders.remove(folder);
                        if !self.waited.contains(&watch) {
                            self.waited.push(watch);
                        }
                    }
                    Some(watch) => {
                        self.folders.insert(folder.to_owned(), watch);
                    }
                    None => {
                        self.folders.remove(folder);
                    }
                }
                return Some(folder.to_owned());
            }
            at = folder.parent();
        }
        None
    }

    /// Says to the thread that hears what this tick writes its verdicts
    /// by: the file in its own folder, a link in that folder's place
    /// never followed, and the file beside the to-dos, each with the
    /// name it is written through. Each folder is named by a watch, which the
    /// kernel keeps on the folder itself and answers alike for every
    /// name that reaches it, so a folder watched under another name, or
    /// moved into place since the last tick, is known for the one
    /// written in. Told by path, a to-do's writer could have a write
    /// that fails there wake the daemon to write again, with no wait.
    /// Every other name in those folders is heard as ever, so nothing a
    /// to-do waits on there is missed, and a folder every to-do needs
    /// may be one of them.
    fn hush(&mut self) {
        let mask = WatchMask::DELETE_SELF | WatchMask::MASK_ADD;
        // Nothing is written through a link, so none is followed.
        let own = mask | WatchMask::DONT_FOLLOW;
        let files = [
            self.paths
                .own
                .as_deref()
                .map(|own| own.join(verdicts::KEPT)),
            Some(self.paths.verdicts.clone()),
        ];
        for ((named, file), mask) in self.named.iter_mut().zip(files).zip([own, mask]) {
            let Some(file) = file else { continue };
            let writing = verdicts::writing(&file);
            // A folder that can't be named now, as one it may no longer
            // read, keeps the watch last named for it: what is written
            // there still makes its changes on that watch.
            if let (Ok(watch), Some(file), Some(writing)) = (
                self.watches.add(holder(&file), mask),
                file.file_name(),
                writing.file_name(),
            ) {
                *named = Some(Unheard {
                    watch,
                    names: [file.to_owned(), writing.to_owned()],
                });
            }
        }
        let unheard = self.named.iter().flatten().cloned().collect();
        *self.quiet.lock().unwrap_or_else(PoisonError::into_inner) = unheard;
    }

    /// Runs every check that's due at once, each on a thread of its own,
    /// so one slow check holds up no other. A to-do found done, or whose
    /// owner isn't said to be outside every sandbox, runs none.
    fn run_due(&mut self, todos: &[ToDo], at: i64) {
        let mut keys = Vec::new();
        for todo in todos
            .iter()
            .filter(|t| t.judged() && t.sandbox == Sandbox::Open)
        {
            if self
                .found
                .get(&todo.key)
                .is_some_and(|v| v.state == State::Done)
            {
                continue;
            }
            let ready = todo.ready_when.as_ref().filter(|_| !todo.ready);
            for (knowing, of) in [(todo.done_when.as_ref(), For::Done), (ready, For::Ready)] {
                let Some(Knowing::Check(check)) = knowing else {
                    continue;
                };
                let key = format!("{}:{}", todo.key, of.name());
                self.paces
                    .entry(key.clone())
                    .and_modify(|p| {
                        if p.check != *check {
                            *p = Pace::new(check, at);
                        }
                    })
                    .or_insert_with(|| Pace::new(check, at));
                keys.push(key);
            }
        }
        // A check no longer run, as one whose to-do was said ready, found
        // done, or given to a person or a sandbox, lets its pace go: one
        // kept would stay due, so the daemon would wake for it at once,
        // over and over, judging every to-do without ever waiting.
        self.paces.retain(|key, _| keys.contains(key));
        for key in keys {
            let Some(pace) = self.paces.get_mut(&key).filter(|p| p.due(at)) else {
                continue;
            };
            pace.start();
            let check = pace.check.clone();
            let tell = self.tell.clone();
            let systemctl = self.systemctl.clone();
            thread::spawn(move || {
                let session = systemctl
                    .as_deref()
                    .and_then(session::environment)
                    .unwrap_or_default();
                let run = pace::run(&check, &session);
                let _ = tell.send(Woken::Ran { key, check, run });
            });
        }
    }

    /// Takes in a check's run as it ends, unless its to-do has gone or its
    /// check was changed while it ran.
    fn took(&mut self, key: &str, check: &str, run: Run) {
        if let Some(pace) = self.paces.get_mut(key).filter(|p| p.check == check) {
            pace.ran(run, now());
        }
    }

    /// Judges `knowing` for `todo`, a check by its last run.
    fn judged(
        &mut self,
        todo: &ToDo,
        knowing: &Knowing,
        of: For,
        at: i64,
    ) -> Option<(bool, serde_json::Value)> {
        match knowing {
            Knowing::Person => None,
            Knowing::Check(check) if todo.sandbox != Sandbox::Open => {
                Some((false, verdicts::refused(of, check, todo.sandbox)))
            }
            Knowing::Check(check) => {
                let key = format!("{}:{}", todo.key, of.name());
                let pace = self
                    .paces
                    .entry(key)
                    .or_insert_with(|| Pace::new(check, at));
                // Nothing is said of a check until its first run ends.
                let last = pace.last.as_ref()?;
                Some((last.passed(), verdicts::by_check(of, pace)))
            }
            Knowing::Signal(signal) => {
                let found = judge::heard(signal, todo.raised, &self.facts, &self.core);
                let how = verdicts::by_signal(of, &signal_words(signal), &found);
                Some((found.is_ok(), how))
            }
        }
    }

    /// Writes what was found, where it isn't what was last written, but
    /// for what was found of the to-dos in `afar`, those sessions on
    /// other machines say.
    fn write(&mut self, found: &BTreeMap<String, Verdict>, afar: &BTreeSet<String>) {
        // Only what is found of the folder's goes in a file: the harness
        // here reads it for its own to-dos, and a done read back from it
        // as the daemon starts is taken as the folder's.
        let mut written = found.clone();
        written.retain(|key, _| !afar.contains(key));
        let text = verdicts::file(&written);
        self.hush();
        // Its own folder first, then the file every reader reads,
        // whatever came of the first. One that couldn't be written is
        // tried again at the next tick, whatever that finds.
        if let Some(own) = self.paths.own.as_deref()
            && self.kept.as_deref() != Some(text.as_str())
        {
            self.kept = match verdicts::write_own(own, &text) {
                Ok(()) => Some(text.clone()),
                Err(error) => {
                    eprintln!("<3>the verdicts couldn't be written: {error}");
                    None
                }
            };
        }
        if self.written.as_deref() != Some(text.as_str()) {
            self.written = match verdicts::write_beside(&self.paths.verdicts, &text) {
                Ok(()) => Some(text),
                Err(error) => {
                    eprintln!("<3>the verdicts couldn't be written: {error}");
                    None
                }
            };
        }
    }

    /// Judges every to-do, and writes the verdicts if they changed.
    /// Answers when it next must wake, while a check or a device waits.
    fn tick(&mut self) -> Option<i64> {
        // Before either folder is read, so what lands in one made again
        // after the read is heard; and before any watch toward a waited
        // file, which adds to these.
        self.watch_its_own();
        // Each file the last look read is looked for by its name too, so a
        // listing taken as one is renamed over never loses it.
        let known: BTreeSet<&str> = self.todos.iter().map(|t| t.file.as_str()).collect();
        let known: Vec<&str> = known.into_iter().collect();
        let here = todo::in_folder_knowing(&self.paths.waiting, &known).into_iter();
        let mut todos: Vec<ToDo> = here
            .map(|todo| todo.judged_at(|named| self.far.judges(named)))
            .collect();
        // A key the folder says is the folder's: one kept of a session
        // that says it no longer is let go, never to come back as the
        // folder's settles.
        self.far.ceded(&todos);
        self.tell_afar();
        let far = far::beside(self.far.todos(), &todos);
        let afar: BTreeSet<String> = far.iter().map(|todo| todo.key.clone()).collect();
        todos.extend(far);
        self.read_facts(&todos);
        let at = now();
        self.run_due(&todos, at);
        let mut found = BTreeMap::new();
        for todo in todos.iter().filter(|t| t.judged()) {
            // What was found of a key is its sayer's: a done found of one a
            // session elsewhere said never stands for the folder's to-do
            // that takes its key, which that session could name at will,
            // nor the folder's for one said elsewhere once it leaves.
            let same = afar.contains(&todo.key) == self.afar.contains(&todo.key);
            if !same {
                self.since.remove(&todo.key);
            }
            let kept = self.found.get(&todo.key).filter(|_| same);
            if let Some(kept) = kept.filter(|v| v.state == State::Done) {
                found.insert(todo.key.clone(), kept.clone());
                continue;
            }
            let done = match todo.done_when.clone() {
                Some(knowing) => self.judged(todo, &knowing, For::Done, at),
                None => None,
            };
            let verdict = if let Some((true, how)) = done {
                (State::Done, how)
            } else {
                let ready = match todo.ready_when.clone().filter(|_| !todo.ready) {
                    Some(knowing) => self.judged(todo, &knowing, For::Ready, at),
                    None => None,
                };
                match (ready, done) {
                    (Some((true, how)), _) => (State::Ready, how),
                    (Some((false, how)), _) | (None, Some((false, how))) => (State::Waiting, how),
                    _ => continue,
                }
            };
            let (state, how) = verdict;
            let since = match self.since.get(&todo.key) {
                Some((was, since)) if *was == state => *since,
                _ => at,
            };
            self.since.insert(todo.key.clone(), (state, since));
            found.insert(
                todo.key.clone(),
                Verdict {
                    state,
                    at: since,
                    how,
                },
            );
        }
        // A to-do gone from its file takes its runs and its verdict.
        // One whose check hasn't yet run once keeps its run going.
        self.since.retain(|key, _| found.contains_key(key));
        self.paces.retain(|key, _| {
            key.rsplit_once(':')
                .is_some_and(|(key, _)| todos.iter().any(|t| t.key == key))
        });
        self.write(&found, &afar);
        self.found = found;
        self.afar = afar;
        self.todos = todos;
        self.tell_shell();
        let todos = &self.todos;
        let found = &self.found;
        let checks = self
            .paces
            .iter()
            .filter(|(key, _)| {
                key.rsplit_once(':')
                    .is_none_or(|(todo, _)| found.get(todo).is_none_or(|v| v.state != State::Done))
            })
            .filter_map(|(_, p)| p.next());
        let devices = (!self.facts.devices.is_empty()
            || todos.iter().any(|t| {
                [&t.done_when, &t.ready_when]
                    .iter()
                    .any(|k| matches!(k, Some(Knowing::Signal(Signal::Device(_)))))
            }))
        .then_some(at + DEVICES_EVERY);
        checks
            .chain(devices)
            .chain(self.fetch_again)
            .chain(self.history.due())
            .chain(self.counted.map(|counted| counted + COUNT_EVERY))
            .min()
    }

    /// Reads the looks and Joel's word again, as inotify says they changed.
    fn read_beside(&mut self) {
        self.beside
            .read(self.paths.looks.as_deref(), self.paths.settled.as_deref());
        self.history.looks_changed();
    }

    /// Reads what the receptors keep again, as inotify says it changed.
    fn read_caught(&mut self) {
        if let Some(folder) = &self.paths.caught {
            self.caught.read(folder);
        }
    }

    /// Takes an answer of the node's watches (far.rs), telling the
    /// journal what there is to tell of it, and says whether the to-dos
    /// read otherwise by it.
    fn heard_afar(&mut self, heard: &far::Heard) -> bool {
        let held = self.far.holds().clone();
        let moved = self.far.took(heard);
        // His done on the folder's is owed the session that has its
        // to-do's hypha loaded, so one loading or leaving it is told.
        let moved = moved | acts::reheld(&held, self.far.holds(), &self.todos);
        self.tell_afar();
        // A session elsewhere said again is reached: a done owed it is
        // sent sooner.
        if let Some((_, acts)) = &self.shared {
            for address in self.far.spoke(heard) {
                acts.reached(&address);
            }
        }
        moved
    }

    /// Takes an answer of the node's watch of its talks: each session's
    /// word on a done handed to it, taken or turned back, which wakes
    /// the loop itself where a row stands again by it.
    fn heard_talks(&self, answer: &serde_json::Value) {
        let Some((_, acts)) = &self.shared else {
            return;
        };
        for (address, id, receipt) in acts::receipts(answer) {
            acts.receipt(&address, &id, &receipt);
        }
    }

    /// Tells the journal what there is to tell of the to-dos said on
    /// other machines: what went wrong at warning, and each that came,
    /// is kept or went as news.
    fn tell_afar(&mut self) {
        for line in self.far.told() {
            eprintln!("<4>{line}");
        }
        for line in self.far.news() {
            eprintln!("<6>{line}");
        }
    }

    /// Tells the shell every record as it stands, where a socket is
    /// served; only those that changed reach a watch. History's rows are
    /// told only where the launcher's words are, which say them, and the
    /// journal of each look that left what waits either way (left.rs).
    fn tell_shell(&mut self) {
        let Some((shared, acts)) = &self.shared else {
            return;
        };
        let sources = json!({
            "waiting": stream::standing(self.paths.waiting.is_dir()),
            "looks": self.beside.looks_standing,
            "settled": self.beside.settled_standing,
            "caught": self.caught.standing(),
        });
        // His word on a to-do a session elsewhere said is the daemon's
        // own to keep, never the file's, and each such to-do says who
        // says it (acts.rs).
        let afar = self
            .todos
            .iter()
            .filter(|todo| self.afar.contains(&todo.key));
        let afar = afar.map(|todo| (todo.key.clone(), acts::sayer(&todo.item)));
        let afar: acts::Afar = afar.collect();
        // A done resting for a session that has ended goes to the one
        // that says that saying as its own, before his word is read;
        // and each done that stands is kept beside its to-do.
        // One that still rests is owed the session that has its
        // to-do's hypha loaded and says no such to-do (acts/passed.rs).
        // His done on the folder's is owed its session too, so each
        // is weighed among the to-dos of both (acts/home.rs); one
        // borne on is moved in the file, which is then read again.
        let (all, filed) = acts.carry(&afar, &self.todos, self.far.holds());
        if filed {
            self.beside.read(None, self.paths.settled.as_deref());
        }
        self.far.answered(&acts.answered());
        let settled = acts.word(&self.beside.settled, &afar);
        let mut records = stream::records(
            &self.todos,
            &self.found,
            &self.beside.looks,
            &settled,
            self.words.as_ref(),
        );
        let (looks, words) = (&self.beside.looks, self.words.as_ref());
        records.extend(self.history.records(looks, words, now_ms()));
        for line in self.history.left() {
            eprintln!("{line}");
        }
        records.extend(self.caught.records(jiff::Timestamp::now()));
        acts.tell(&mut records, &afar);
        // After the telling, which forgets each mark whose to-do stands
        // turned back no longer.
        self.far.turned(&acts.turned());
        // Last of all, so why a to-do rose is read from its record as
        // it is told, his word and each mark on it.
        if let Some(rose) = &self.rose {
            let at = u64::try_from(now_ms()).unwrap_or_default();
            for line in rose.stamp(&mut records, at) {
                eprintln!("{line}");
            }
        }
        shared.change(records, sources);
        if let Some(listener) = self.listening.take() {
            serve::accept(Arc::clone(shared), listener);
        }
        // Once the to-dos are told, so what rests is as that telling
        // left it.
        let at = now();
        if self
            .counted
            .is_none_or(|counted| at >= counted + COUNT_EVERY)
        {
            self.counted = Some(at);
            let now = u64::try_from(now_ms()).unwrap_or_default();
            for line in (acts.resting(&all, now).into_iter()).chain(acts.awaiting(now)) {
                eprintln!("{line}");
            }
        }
    }

    /// A signal may change what a check finds, so each runs again.
    fn hurry(&mut self) {
        let at = now();
        for pace in self.paces.values_mut() {
            pace.hurry(at);
        }
    }
}

/// Reads the follower's journal, a line at a time, into `woken`.
fn follow_journal(journalctl: PathBuf, unit: String, woken: Sender<Woken>) {
    thread::spawn(move || {
        // The follower is a user unit, so it's in the account's journal.
        let child = Command::new(journalctl)
            .args([
                "--user",
                "-u",
                &unit,
                "-o",
                "short-unix",
                "--no-pager",
                "-f",
                "-n",
                "all",
            ])
            .args(["--since", "30 days ago"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();
        let Ok(mut child) = child else {
            eprintln!("<4>the follower's journal couldn't be read");
            return;
        };
        if let Some(out) = child.stdout.take() {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                if woken.send(Woken::Journal(line)).is_err() {
                    break;
                }
            }
        }
        let _ = child.wait();
    });
}

/// A folder as the kernel knows it, by its device and its number
/// there, whatever name reaches it.
type Inode = (u64, u64);

fn inode(folder: &Path) -> Option<Inode> {
    // One that can't be asked after is no folder known here.
    let known = fs::metadata(folder).ok()?;
    Some((known.dev(), known.ino()))
}

/// A folder whose changes only the shell is told of, all of them or only
/// those to the file named.
struct Told {
    folder: PathBuf,
    watch: WatchDescriptor,
    only: Option<OsString>,
    /// The names there of the folders the daemon reads its to-dos and
    /// sign-ins in, each heard as a change: made again, the shell is
    /// told it stands.
    own: Vec<OsString>,
}

/// A folder the daemon writes verdicts in, as the watch the kernel
/// keeps on it, and the two names it writes by there: the file's, and
/// the one it is written through.
#[derive(Clone)]
struct Unheard {
    watch: WatchDescriptor,
    names: [OsString; 2],
}

/// The folder `file` is written in: the one the daemon runs in for a
/// bare name, which has no folder part to watch.
fn holder(file: &Path) -> &Path {
    match file.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder,
        _ => Path::new("."),
    }
}

/// Hears every change inotify says, into `woken`: one in `signals`, the
/// sign-ins' and the system profiles' folders as the daemon last
/// watched them, and one in `told`, the
/// looks' folder and Joel's word, apart from every other; and none to
/// a name in `quiet`, what the daemon writes its verdicts by, whatever
/// else the folder it is in is heard for. A name in a folder in
/// `told` is said with that folder's watch, for the daemon to judge
/// only while a to-do waits toward a file there.
fn hear(
    mut inotify: Inotify,
    signals: Arc<Mutex<Vec<WatchDescriptor>>>,
    told: Vec<Told>,
    quiet: Arc<Mutex<Vec<Unheard>>>,
    woken: Sender<Woken>,
) {
    thread::spawn(move || {
        let mut buffer = [0; 4096];
        while let Ok(events) = inotify.read_events_blocking(&mut buffer) {
            let mut signal = false;
            let mut said = false;
            let mut changed = false;
            let mut beside: Vec<WatchDescriptor> = Vec::new();
            // As the tick that wrote last said them, which is before it
            // wrote, so its own writes are never ahead of this.
            let quiet = quiet.lock().unwrap_or_else(PoisonError::into_inner).clone();
            // As the tick that last asked for the sign-ins' watch left them.
            let signals = signals
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone();
            for event in events {
                // A watch let go says so, with no name, and is heard as
                // any change: for a folder every to-do needs it is the
                // one word that the folder went, and for one the daemon
                // let go itself it costs a tick that finds nothing new.
                let its_own = quiet.iter().any(|unheard| {
                    unheard.watch == event.wd
                        && event
                            .name
                            .is_some_and(|name| unheard.names.iter().any(|n| n == name))
                });
                if its_own {
                    continue;
                }
                // A folder watched for one file alone, as Joel's word's,
                // tells the shell of that file only, and the looks' of
                // every name. Either may hold a file a to-do waits on,
                // as the verdicts are written beside his word, so a name
                // there is said with its folder, to wake a judging while
                // one waits toward it. Otherwise none does: others write
                // there, at a rate this one doesn't set. His word's
                // folder itself gone or changed has no name, and is
                // heard as any change; the looks' is said as a name
                // there is, so a tick watches what is there now while
                // a to-do waits in it. The name of a folder the daemon
                // itself reads is a change too, whoever waits.
                let for_the_shell = told.iter().find(|t| t.watch == event.wd);
                if signals.contains(&event.wd) {
                    signal = true;
                } else if let Some(told) = for_the_shell {
                    let only = told.only.as_deref();
                    said |= only.is_none_or(|only| event.name == Some(only));
                    let own = |name| told.own.iter().any(|own| own == name);
                    if event.name.is_some_and(own) || (event.name.is_none() && only.is_some()) {
                        changed = true;
                    } else if !beside.contains(&event.wd) {
                        beside.push(event.wd.clone());
                    }
                } else {
                    changed = true;
                }
            }
            let sent = [
                (changed, Woken::Changed),
                (signal, Woken::Signal),
                (said, Woken::Said),
            ]
            .into_iter()
            .filter(|(heard, _)| *heard)
            .map(|(_, woke)| woke)
            .chain(beside.into_iter().map(Woken::Beside))
            .try_for_each(|woke| woken.send(woke));
            if sent.is_err() {
                break;
            }
        }
    });
}

/// Where the sign-ins' watch is kept among the daemon's `own`.
const SIGNINS: usize = 1;

/// What is heard in a folder the daemon reads or tells the shell of.
fn own_mask() -> WatchMask {
    WatchMask::CLOSE_WRITE
        | WatchMask::MOVED_TO
        | WatchMask::MOVED_FROM
        | WatchMask::DELETE
        | WatchMask::CREATE
        | WatchMask::ATTRIB
}

/// The programs the daemon runs itself, apart from the checks' PATH.
struct Tools {
    git: PathBuf,
    journalctl: PathBuf,
    systemctl: Option<PathBuf>,
}

/// The sockets it's given: its own, where it answers the shell, and the
/// mycelium node's, whose sessions it follows.
struct Sockets {
    socket: Option<PathBuf>,
    node: Option<PathBuf>,
}

/// Follows the realm's node at `node` for the to-dos sessions on other
/// machines say (far.rs): its sessions, and its machines. Where the
/// shell is served, his done on such a to-do is handed to its session
/// through that node too (sends.rs), and his clears on them are kept
/// beside the file `paths` names for them, in one of the acts' own,
/// read here so they stand before the first is told (acts/clear.rs).
/// The owner of each to-do he cleared is told so through it
/// (tells.rs).
fn follow_node(node: PathBuf, tell: &Sender<Woken>, acts: Option<&Arc<Acts>>, paths: &Paths) {
    if let Some(acts) = acts {
        acts.sending(sends::Sends::through(node.clone(), waking(tell)));
        acts.laying(laid::Lays::through(node.clone()));
        acts.telling(tells::Tells::through(node.clone(), waking(tell)));
        if let Some(kept) = &paths.far {
            acts.clearing(kept.with_file_name("cleared.json"));
        }
    }
    // Its sessions are asked for only what is read of one here, so a
    // session's every beat is a few bytes to read (far/read.rs).
    let sessions = |answer| Woken::Far(far::Heard::Sessions(answer));
    watch::follow_asking(node.clone(), far::read::asked(), sessions, tell.clone());
    // Its talks, where a session says how it took a done handed to it:
    // followed only where his done is sent at all.
    if acts.is_some() {
        watch::follow(node.clone(), "talk", Woken::Talked, tell.clone());
    }
    // Its machines are said whole once and then only as one comes,
    // goes or is named otherwise, which is all that says which of
    // them this one is: a machine's measures move each few seconds,
    // and none of them is read here.
    let machines = |answer| Woken::Far(far::Heard::Machines(answer));
    let named = json!({"kind": "machine", "when": ["name"]});
    watch::follow_asking(node, named, machines, tell.clone());
}

/// What wakes the loop to tell the shell Joel's word again, for one
/// that no file's watch tells (acts.rs).
fn waking(tell: &Sender<Woken>) -> acts::Wake {
    let said = tell.clone();
    Box::new(move || drop(said.send(Woken::Said)))
}

/// What serves the shell: what it is told, what answers his word on
/// it, why each to-do rose, and the socket it asks at.
type Served = (Arc<Shared>, Arc<Acts>, Arc<rose::Rose>, UnixListener);

/// What serves the shell at `socket`: what it is told, what answers
/// his word on it, and why each to-do rose, which answers a rising
/// noticed before every other ask of the daemon's own. The socket is
/// held and nothing is taken from it yet: the first telling does that
/// ([`Daemon::tell_shell`]).
fn serving(socket: &Path, paths: &Paths, tell: &Sender<Woken>) -> io::Result<Served> {
    let acts = Acts::new(paths.settled.clone(), paths.looks.clone(), waking(tell));
    let rose = rose::Rose::keeping(paths.rose.clone(), waking(tell));
    let shared = Shared::new(DOMAIN, rose.own(acts.own()));
    Ok((shared, acts, rose, serve::listen(socket)?))
}

fn run(
    paths: Paths,
    core: PathBuf,
    follower: Option<String>,
    tools: Tools,
    sockets: Sockets,
) -> io::Result<()> {
    fs::create_dir_all(&paths.waiting)?;
    fs::create_dir_all(&paths.signins)?;
    let inotify = Inotify::init()?;
    let mut watches = inotify.watches();
    let mask = own_mask();
    let waiting = watches.add(&paths.waiting, mask)?;
    let signins = watches.add(&paths.signins, mask)?;
    let mut signals = vec![signins.clone()];
    let profiles = paths.root.join("nix/var/nix/profiles");
    if profiles.is_dir() {
        signals.push(watches.add(&profiles, WatchMask::CREATE | WatchMask::MOVED_TO)?);
    }
    let mut fixed = signals.clone();
    fixed.push(waiting.clone());
    let signals = Arc::new(Mutex::new(signals));
    let told = watch_for_the_shell(&paths, &mut watches, mask)?;
    fixed.extend(told.iter().map(|t| t.watch.clone()));
    let shells = told
        .iter()
        .filter_map(|t| Some((inode(&t.folder)?, t.watch.clone())));
    let shells = shells.collect();
    let (tell, woken): (Sender<Woken>, Receiver<Woken>) = mpsc::channel();
    let served = match &sockets.socket {
        Some(socket) => Some(serving(socket, &paths, &tell)?),
        None => None,
    };
    let rose = served.as_ref().map(|served| Arc::clone(&served.2));
    let served = served.map(|(shared, acts, _, held)| ((shared, acts), held));
    let (shared, listening) = served.unzip();
    let vocabulary = paths.words.as_deref().and_then(words::Words::in_file);
    let quiet = Arc::new(Mutex::new(Vec::new()));
    let heard = Arc::clone(&signals);
    hear(inotify, heard, told, Arc::clone(&quiet), tell.clone());
    if let Some(unit) = follower {
        follow_journal(tools.journalctl, unit, tell.clone());
    }
    if let Some(node) = sockets.node {
        follow_node(node, &tell, shared.as_ref().map(|(_, acts)| acts), &paths);
    }
    let heard = caught::Caught::default().opening_reviews_at(paths.reviews_at.clone());
    if let Some(folder) = &paths.caught {
        let tell = tell.clone();
        let deaf = heard.deafness();
        caught::follow(folder.clone(), deaf, move || {
            tell.send(Woken::Caught).is_ok()
        })?;
    }
    // What was found done before a restart stays done, but for a done
    // from before its to-do was raised: that is of an earlier to-do of
    // its name, as a folder left behind for a while holds. Judged here
    // alone, so a done found in this run is never turned away. The
    // harness always says when a to-do was raised; one that doesn't
    // say keeps its done.
    let mut found = verdicts::done_before(paths.own.as_deref(), &paths.verdicts);
    for todo in todo::in_folder(&paths.waiting) {
        let before = |raised| found.get(&todo.key).is_some_and(|v| v.at < raised);
        if todo.raised.is_some_and(before) {
            found.remove(&todo.key);
        }
    }
    // Those kept of sessions on other machines stand from the start,
    // before the node is heard (far/kept.rs).
    let far = (paths.far.clone()).map_or_else(far::Said::default, far::Said::keeping);
    // His done on one of them is his word again before the first is
    // told, so a row he answered never comes back with a start.
    if let Some((_, acts)) = &shared {
        acts.restored(&far.dones(), far.marks());
    }
    let mut daemon = Daemon {
        paths,
        core: sources::Core {
            folder: core,
            git: tools.git,
        },
        watches,
        fixed,
        own: [(waiting, false), (signins, false)],
        signals,
        folders: HashMap::new(),
        quiet,
        waited: Vec::new(),
        shells,
        named: [None, None],
        facts: Facts::default(),
        follower: sources::Follower::default(),
        paces: HashMap::new(),
        since: HashMap::new(),
        fetched: None,
        fetch_again: None,
        fetching: false,
        found,
        written: None,
        kept: None,
        systemctl: tools.systemctl,
        tell,
        far,
        afar: BTreeSet::new(),
        todos: Vec::new(),
        beside: stream::Beside::default(),
        history: history::History::default(),
        caught: heard,
        shared,
        listening,
        rose,
        words: vocabulary,
        counted: None,
    };
    daemon.read_beside();
    daemon.read_caught();
    wake(&mut daemon, &woken)
}

/// Watches what only the shell is told of: the looks' folder, and the
/// folder of Joel's word, for its file alone.
fn watch_for_the_shell(
    paths: &Paths,
    watches: &mut Watches,
    mask: WatchMask,
) -> io::Result<Vec<Told>> {
    let mut told = Vec::new();
    if let Some(looks) = &paths.looks {
        fs::create_dir_all(looks)?;
        told.push(Told {
            folder: looks.clone(),
            watch: watches.add(looks, mask)?,
            only: None,
            own: Vec::new(),
        });
    }
    if let Some(settled) = &paths.settled
        && let (Some(folder), Some(name)) = (settled.parent(), settled.file_name())
    {
        fs::create_dir_all(folder)?;
        told.push(Told {
            folder: folder.to_owned(),
            watch: watches.add(folder, mask)?,
            only: Some(name.to_owned()),
            own: Vec::new(),
        });
    }
    for told in &mut told {
        let there = [&paths.waiting, &paths.signins].into_iter();
        let there = there.filter(|own| own.parent() == Some(&told.folder));
        let names = there.filter_map(|own| own.file_name()).map(OsString::from);
        told.own = names.collect();
    }
    Ok(told)
}

/// Judges, then waits for what's heard or a check falling due, and judges
/// again, for as long as anything can be heard.
fn wake(daemon: &mut Daemon, woken: &Receiver<Woken>) -> io::Result<()> {
    let mut next = daemon.tick();
    loop {
        let wait = next.map(|at| Duration::from_secs(u64::try_from(at - now()).unwrap_or(0)));
        let first = match wait {
            Some(wait) => woken.recv_timeout(wait),
            None => woken.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        let first = match first {
            Ok(woke) => Some(woke),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => {
                return Err(io::Error::other("nothing is heard any more"));
            }
        };
        // A deadline passed is due whatever was heard meanwhile, so
        // names nothing waits on, however fast they come, hold off no
        // check.
        let due = first.is_none() || next.is_some_and(|at| at <= now());
        // Everything already said is taken in before judging once.
        let mut signalled = false;
        let mut judge = false;
        let mut said = false;
        let mut caught = false;
        for woke in first.into_iter().chain(woken.try_iter()) {
            let woke = match woke {
                Woken::Far(heard) => {
                    judge |= daemon.heard_afar(&heard);
                    continue;
                }
                other => other,
            };
            judge |= match &woke {
                Woken::Said | Woken::Caught | Woken::Talked(_) => false,
                Woken::Beside(folder) => daemon.waited.contains(folder),
                _ => true,
            };
            said |= matches!(woke, Woken::Said);
            caught |= matches!(woke, Woken::Caught);
            signalled |= match woke {
                Woken::Journal(line) => daemon.follower.read(&line),
                Woken::Signal => true,
                Woken::Changed | Woken::Said | Woken::Beside(_) | Woken::Caught | Woken::Far(_) => {
                    false
                }
                Woken::Talked(answer) => {
                    daemon.heard_talks(&answer);
                    false
                }
                Woken::Ran { key, check, run } => {
                    daemon.took(&key, &check, run);
                    false
                }
                Woken::Fetched { core, result } => {
                    daemon.fetched(core, result);
                    false
                }
            };
        }
        if signalled {
            daemon.hurry();
        }
        if said {
            daemon.read_beside();
        }
        if caught {
            daemon.read_caught();
        }
        // A look, Joel's word or what a receptor keeps is told the shell
        // alone, judging nothing, a look or his word unless a to-do
        // waits toward its folder; a check falling due
        // wakes with nothing said, and is judged. Another name nothing
        // waits on changes nothing the shell is told.
        if judge || due {
            next = daemon.tick();
        } else if said || caught {
            daemon.tell_shell();
            next = next.into_iter().chain(daemon.history.due()).min();
        }
    }
}

/// What `to-do --help` says, as its unit runs it.
fn help() -> Help {
    Help::new("to-do", "finds what clears each of Joel's to-dos by itself")
        .example(
            "to-do WAITING VERDICTS SIGNINS CORE --socket SOCKET",
            "and the rest, as its unit runs it",
        )
        .option(
            "--own OWN",
            "a folder it alone writes, its verdicts kept there too",
        )
        .option(
            "--root DIR",
            "where the machine's files are read, / by default",
        )
        .option(
            "--follower UNIT",
            "update-to-main's follower, none to read no journal",
        )
        .option("--git GIT", "the git it runs")
        .option("--journalctl JOURNALCTL", "the journalctl it runs")
        .option(
            "--systemctl SYSTEMCTL",
            "the systemctl it asks, none to ask nothing",
        )
        .option(
            "--node NODE",
            "the mycelium node's socket, for to-dos said on other machines",
        )
        .option(
            "--far FAR",
            "the file it keeps those to-dos in, with --node",
        )
        .option("--socket SOCKET", "where it answers the shell")
        .option("--looks LOOKS", "the harness's looks, with --socket")
        .option(
            "--settled SETTLED",
            "the file of Joel's word, with --socket",
        )
        .option("--words WORDS", "the launcher's words, with --socket")
        .option(
            "--rose ROSE",
            "the file it keeps why each to-do rose in, with --socket",
        )
        .option(
            "--caught CAUGHT",
            "the folder the receptors keep their items in, with --socket",
        )
        .option(
            "--reviews-at PLACE",
            "where the reviews receptor's changes open, with --caught",
        )
        .exit(Exit::Usage, "it wasn't given its four folders and files")
        .exit(Exit::Failed, "it couldn't hear its folders or serve")
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        serve(&context.args)
    })
}

/// Finds and serves until it's stopped, as its `args` say.
///
/// # Errors
///
/// 64 without its four folders and files, and 1 when it can't hear
/// them or serve.
fn serve(args: &[String]) -> Result<(), Failure> {
    let mut positional = Vec::new();
    let mut root = PathBuf::from("/");
    let mut socket = None;
    let mut node = None;
    let mut own = None;
    let mut far = None;
    let mut looks = None;
    let mut settled = None;
    let mut words = None;
    let mut rose = None;
    let mut caught = None;
    let mut reviews_at = None;
    let mut follower = Some("update-to-main-follows".to_owned());
    let mut tools = Tools {
        git: PathBuf::from("git"),
        journalctl: PathBuf::from("journalctl"),
        systemctl: Some(PathBuf::from("systemctl")),
    };
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--root" => root = rest.next().map_or(root, PathBuf::from),
            "--git" => tools.git = rest.next().map_or(tools.git, PathBuf::from),
            "--journalctl" => {
                tools.journalctl = rest.next().map_or(tools.journalctl, PathBuf::from);
            }
            "--systemctl" => {
                tools.systemctl = rest.next().filter(|s| *s != "none").map(PathBuf::from);
            }
            "--follower" => {
                follower = rest.next().filter(|u| *u != "none").cloned();
            }
            "--socket" => socket = rest.next().map(PathBuf::from),
            "--node" => node = rest.next().map(PathBuf::from),
            "--own" => own = rest.next().map(PathBuf::from),
            "--far" => far = rest.next().map(PathBuf::from),
            "--looks" => looks = rest.next().map(PathBuf::from),
            "--settled" => settled = rest.next().map(PathBuf::from),
            "--words" => words = rest.next().map(PathBuf::from),
            "--rose" => rose = rest.next().map(PathBuf::from),
            "--caught" => caught = rest.next().map(PathBuf::from),
            "--reviews-at" => {
                // Held here, so a row never opens at what is no page.
                reviews_at = Some(
                    rest.next()
                        .and_then(|said| caught::place(said))
                        .ok_or_else(|| {
                            Failure::new(
                                Exit::Usage,
                                "to-do's --reviews-at wants https:// and a host's name",
                            )
                            .try_this("to-do --reviews-at https://changes.example")
                        })?,
                );
            }
            _ => positional.push(PathBuf::from(arg)),
        }
    }
    let [waiting, verdicts, signins, core] = positional.as_slice() else {
        return Err(Failure::new(
            Exit::Usage,
            "to-do needs its waiting, verdicts, sign-ins and core",
        )
        .try_this("to-do --help"));
    };
    let paths = Paths {
        waiting: waiting.clone(),
        verdicts: verdicts.clone(),
        own,
        signins: signins.clone(),
        root,
        // What only the shell is told of is read only where it's served.
        looks: looks.filter(|_| socket.is_some()),
        settled: settled.filter(|_| socket.is_some()),
        words: words.filter(|_| socket.is_some()),
        rose: rose.filter(|_| socket.is_some()),
        caught: caught.filter(|_| socket.is_some()),
        reviews_at: reviews_at.filter(|_| socket.is_some()),
        // What a session elsewhere said is heard only through a node.
        far: far.filter(|_| node.is_some()),
    };
    run(
        paths,
        core.clone(),
        follower,
        tools,
        Sockets { socket, node },
    )
    .map_err(|error| Failure::new(Exit::Failed, "to-do stopped").because(error.to_string()))
}
