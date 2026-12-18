//! Moves a terminal's busy work into the jobs slice, so the shell, pi and
//! editors in that terminal keep the CPU they need while it runs.
//!
//! kitty starts what each window runs in a scope of its own,
//! kitty-<pid>-<n>.scope, at the weight of any other program, so a shell,
//! pi, an editor or a pager answers as quickly as Chrome does. A build
//! started there would share the CPU with Chrome scope by scope, so once
//! a process group has used more than `--busy` milliseconds of CPU a
//! second for `--ticks` seconds running, this moves the whole group into
//! the jobs cgroup, which is idle: it gets every CPU nobody else wants, and
//! what it starts afterwards stays there.
//!
//! Two kinds of group are never moved whole: the one the terminal started,
//! the shell, whose parent is outside the scope, and one whose leader is
//! named by `--keep`, pi say. A heavy process inside one of those, a
//! language server under an editor, is moved alone, with what it started.
//!
//! A scope that `systemd-run --user --scope` makes without a slice lands in
//! the apps' slice too, at an app's CPU, memory floor and disk, even when an
//! agent's shell in jobs started it: one such evaluation held memory
//! pressure near half while Joel's keys came 440 ms late. So a scope there
//! whose first process was started from inside jobs goes back at once to
//! where its starter is, unless it sets limits of its own, which moving it
//! out of the scope would drop. A service made the same way is only said
//! of, since who asked for it can't be seen, as `src/strays.rs` says.
//!
//! Work lands in a few services' cgroups, pi's in jobs.service and a
//! terminal's in awaited.service, each one cgroup for every command written
//! there. systemd-oomd, when swap runs out, ends the whole leaf cgroup that
//! holds the most of it, so it would end every session's builds at once
//! rather than the one that filled swap. Each `--split` cgroup's work, a
//! process tree whose root was written there, goes into a scope of its own,
//! work-<pid>-<start>.scope, once it has run a second, as `SETTLE` says
//! why. systemd drops the scope once it empties. The scopes
//! go in the slice named after `=`, or else the one the unit sits in. Its
//! scopes share that slice's weight, as the work shared the unit's, so a
//! cgroup that sits beside slices of other weights names a slice of its own.
//! A process forked as its tree moved goes to its parent's scope. The
//! unit's own holder stays, so the cgroup is there for the next write.
//!
//! Work under a `--no-real-time` cgroup runs without real time, which
//! `src/real_time.rs` says why and how, and goes first when memory runs
//! out, as `src/oom.rs` says.
//!
//! The threads of each `--quick-name` program under a `--quick` cgroup,
//! Joel's Chrome and Slack in his programs' slice, ask for a short slice, so a
//! woken drawing thread runs sooner under load, as `src/quick.rs` says why
//! and how.
//!
//! Work split into a `--by-quest` slice goes in its quest's slice there,
//! weighted as the `--quests` file says, which `src/quests.rs` says why and
//! how. With `--tiers` and `--parents`, each quest's slice sits inside its
//! tier's, as `src/tiers.rs` says why and how.
//!
//! With `--background`, a window, a `--home` or `--weigh` scope, whose
//! every pi is marked there as one nobody is at runs at `--low-weight`
//! until a mark goes, as `src/low.rs` says why and how.
//!
//! With `--door`, a new Nix evaluation or build under a cgroup waits while
//! memory is short, and through a call `--calls`' pw-dump hears, as
//! `src/door.rs` and `src/calls.rs` say why and how; each `--evaluator`
//! names a program of a place's own that waits as Nix's do, with the verbs
//! it evaluates or builds by. Through such a call,
//! or the hourly test call `--test-call` names,
//! build.slice, jobs.slice and agents.slice are each held to a quarter of
//! the processors, or the share `--brake` gives one, as `src/brake.rs`
//! says why and how; through a call on another of the person's machines,
//! which `--calls-elsewhere`' mycelium hears, build.slice and jobs.slice
//! are, as `src/elsewhere.rs` says. While the machine runs on its
//! battery, jobs-work.slice, agents' work, is held to one processor, as
//! `src/battery.rs` says why and how.
//!
//! With `--ceiling` and `--spare`, a slice's memory ceiling rises from the
//! share it declares while the spared slices don't wait on memory, and comes
//! back at a wait, a call or memory short, as `src/ceiling.rs` says why and
//! how. Near that ceiling, the cache ended work left in a cgroup under the
//! slice is given back, as `src/leftovers.rs` says why and how.
//!
//! With `--revive`, a cgroup gives memory back when the kernel's reclaim
//! thread gives up, after the idle cache each group beside it holds
//! above its floors, but those `--revive-never` names, as
//! `src/revive.rs` says why and how. With `--pain` too, each such give-up
//! is said into the count the agents' harness keeps of the machine's own
//! pains, as `src/pain.rs` and `src/revive/watch.rs` say why and how.
//!
//! With `--orchestrators`, a window holding a session others report to,
//! as the mesh's presence folder there says, keeps a memory floor and is
//! the last systemd-oomd ends, and every other pi gives way first to the
//! kernel's OOM killer, as `src/keep.rs` says why and how.
//!
//! With `--niri` and `--background`, the session window Joel is at, as
//! niri's event stream says, and those he was at in the last minutes, rank
//! as his own programs do, as `src/focus.rs` says why and how. A plain
//! kitty window whose shell attaches a mycelium session holds that
//! session's pi the same way.
//!
//! With `--hosts` and `--background`, each pi host's unit under that
//! prefix ranks as the sessions it holds would in windows of their own, as
//! `src/hosts.rs` says why and how, and with `--conversations` and
//! `--slots` too, so does each unit a host runs one conversation in. With
//! `--hosts` alone, each one's busy
//! work goes to jobs as a terminal's does, as `looked_at` says why.
//!
//! With `--sessions` and `--weigh`, a session's holder found in jobs goes
//! back to a scope of its own in that slice, with the pi it runs, as
//! `src/sessions.rs` says why and how.
//!
//! A pass reads only what may have moved since the last. The processes
//! under a cgroup are walked once for all that ask of it in a pass, over
//! cgroups listed again only where one came or went, as `src/census.rs`
//! says why and how; and what was read of a process, a scope or a file and
//! can't change without a sign is kept as read, with a whole reading each
//! minute behind it: the work put where it goes for the OOM killer
//! (`src/oom.rs`), the processes looked at for a session in jobs
//! (`src/sessions.rs`), the scopes left where they are (`src/left.rs`) and
//! the mesh's presences (`src/keep.rs`), as the door's were already
//! (`src/known.rs`). The windows are weighed whole at a pass's end only
//! while something stirs them, and each fifth pass besides
//! (`src/stirred.rs`).
//!
//! Terminals sit in each `--under` slice: Joel's apps' and, apart from
//! them, the agents' sessions'. A terminal's busy work goes to `--jobs`,
//! or to the cgroup named after `=` in its slice's `--under`, as the
//! agents' sessions' does: their busy work is agents' work, and on 12
//! November, sent where Joel's own goes, about 1,700 groups of it took his
//! polkit answers and his weight, sessions' mycelium holders and pis among
//! them.
//!
//! Its help, refusals and exits are the terminal kit's, and `jobs-sorter
//! --help` names every flag (src/cli.rs): asked wrongly ends 64, and a
//! sorter that can't read or sort the cgroups 1.

mod battery;
mod brake;
mod budget;
mod cache;
mod calls;
mod ceiling;
mod census;
mod cli;
mod door;
mod elsewhere;
mod focus;
mod holds;
mod hosts;
mod joins;
mod keep;
mod kept;
mod kitty;
mod known;
mod left;
mod leftovers;
mod listed;
mod lists;
mod low;
mod oom;
mod own;
mod pain;
mod power;
mod probe;
mod quests;
mod quick;
mod real_time;
mod revive;
mod sessions;
mod stirred;
mod strays;
mod swap_in;
mod tiers;
mod whose;
mod wrote;

use std::collections::{HashMap, HashSet};
use std::ffi::{c_int, c_long};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::rc::Rc;
use std::thread;
use std::time::{Duration, Instant};

use terminal_kit::{Exit, Failure, flags};

/// /proc's CPU times are in `USER_HZ`, which is 100 on every Linux ABI.
const MS_PER_TICK: u64 = 10;

const CGROUPS: &str = "/sys/fs/cgroup";

struct Settings {
    under: Vec<String>,
    homes: Vec<String>,
    keep: Vec<String>,
    jobs: String,
    busy_ms: u64,
    ticks: u32,
    every: Duration,
    split: Vec<String>,
    no_real_time: Vec<String>,
    /// Cgroups whose `quick_names` programs ask for a short slice.
    quick: Vec<String>,
    quick_names: Vec<String>,
    by_quest: Vec<String>,
    quests: Option<PathBuf>,
    tiers: Option<PathBuf>,
    parents: Option<PathBuf>,
    tier_order: tiers::Order,
    background: Option<PathBuf>,
    low_weight: u64,
    weigh: Vec<String>,
    revive: Option<String>,
    /// The slices beside that cgroup never asked for their idle cache.
    revive_never: Vec<String>,
    /// Each script a give-up is said into the machine's count of its
    /// pains by, and the node that runs it (src/pain.rs).
    pain: Vec<(PathBuf, PathBuf)>,
    orchestrators: Option<PathBuf>,
    door: Option<String>,
    /// The programs of a place's own the door weighs as Nix's, each with
    /// its verbs (src/door.rs).
    evaluators: Vec<door::Evaluator>,
    /// The slice whose memory ceiling follows the room, and the ceiling it
    /// declares, as a percentage of memory (src/ceiling.rs).
    ceiling: Option<(String, u64)>,
    /// The slices whose wait on memory brings that ceiling down.
    spare: Vec<String>,
    /// Each cgroup whose every piece of work keeps a page cache of its
    /// own, and the cache each is allowed there, in bytes (src/cache.rs).
    cache_ceiling: Vec<(String, u64)>,
    /// Where those ceilings are listed, and where a hand lifts them.
    cache_ceilings: Option<PathBuf>,
    calls: Option<PathBuf>,
    /// Where the hourly test call names its process while it's on.
    test_call: Option<PathBuf>,
    /// The folder of mycelium nodes' sockets, and the mycelium to ask them.
    calls_elsewhere: Option<(PathBuf, PathBuf)>,
    /// The share of the processors a call holds each slice of brake.rs's
    /// `BRAKED` to, by its place there, as a percentage.
    brake: [u64; brake::BRAKED.len()],
    niri: Option<PathBuf>,
    hosts: Option<String>,
    /// The prefix of the units a host runs each conversation in, and the
    /// folder of the hosts' slots that names each one's session.
    conversations: Option<String>,
    slots: Option<PathBuf>,
    /// The slice a session found in jobs goes back to.
    sessions: Option<String>,
    /// Where each `--under` slice's terminals send their busy work, when
    /// not to `jobs`, in the order the slices were named.
    sends: Vec<Option<String>>,
}

impl Settings {
    /// Each watched slice, with the cgroup its terminals' busy work goes to.
    fn places(&self) -> Vec<(&str, &str)> {
        self.under
            .iter()
            .zip(&self.sends)
            .map(|(slice, sends)| (slice.as_str(), sends.as_deref().unwrap_or(&self.jobs)))
            .collect()
    }

    /// The prefixes of every window's scope: the terminals' (`--home`) and
    /// the sessions' held apart from them (`--weigh`).
    fn windows(&self) -> Vec<String> {
        [self.homes.as_slice(), &self.weigh].concat()
    }
}

/// One process, as /proc/<pid>/stat describes it.
#[derive(Clone, Debug, PartialEq)]
struct Sample {
    pid: u32,
    ppid: u32,
    pgrp: u32,
    comm: String,
    /// Its own CPU time and its waited-for children's, in ticks.
    cpu: u64,
    /// When it started, in ticks since boot.
    start: u64,
}

/// Reads one /proc/<pid>/stat line. The name sits in parentheses and may
/// hold anything, parentheses included, so the fields after it are found
/// from the last ')'.
fn parse_stat(line: &str) -> Option<Sample> {
    let open = line.find('(')?;
    let close = line.rfind(')')?;
    let pid = line[..open].trim().parse().ok()?;
    let comm = line[open + 1..close].to_string();
    let rest: Vec<&str> = line[close + 1..].split_whitespace().collect();
    // rest[0] is the state (field 3), so field n is rest[n - 3].
    let field = |n: usize| -> Option<u64> { rest.get(n - 3)?.parse().ok() };
    Some(Sample {
        pid,
        ppid: u32::try_from(field(4)?).ok()?,
        pgrp: u32::try_from(field(5)?).ok()?,
        comm,
        cpu: field(14)? + field(15)? + field(16)? + field(17)?,
        start: field(22)?,
    })
}

/// The user manager's own cgroup, from this process's: everything up to
/// and including its user@<uid>.service.
fn manager_of(own: &str) -> Option<String> {
    let path = own.lines().find_map(|line| line.strip_prefix("0::"))?;
    let mut root = String::new();
    for part in path.split('/').filter(|part| !part.is_empty()) {
        root.push('/');
        root.push_str(part);
        if part.starts_with("user@") && part.ends_with(".service") {
            return Some(root);
        }
    }
    None
}

/// Some processes to move, and why, for the journal.
#[derive(Debug, PartialEq)]
struct Move {
    pids: Vec<u32>,
    /// The scope and the group or process it was found as, which a
    /// refusal is said once for ([`Sorter::said`]).
    key: (String, u32),
    /// What it is and where from, as the journal names it.
    what: String,
    says: String,
}

/// What it remembers between looks.
#[derive(Default)]
struct Sorter {
    /// Each process's CPU time at the last look.
    seen: HashMap<u32, u64>,
    /// Seconds running each group, or protected process, has been busy.
    busy: HashMap<(String, u32), u32>,
    /// When the last look was, in ticks since boot.
    last: u64,
    /// systemd-run's services already said of.
    told: strays::Told,
    /// Groups and processes whose move to jobs failed, each said once
    /// while it runs: a setuid program's, with cores held.
    refused: HashSet<(String, u32)>,
    /// What's been said of scopes moved back to where they belong.
    returns: Returns,
    /// The list of processes of each scope looked at, kept open
    /// (`src/kept.rs`).
    lists: kept::Kept<PathBuf>,
    /// The stat of each process in them, kept open.
    stats: kept::Kept<u32>,
}

/// What's been said of scopes moved back to where they belong, by name,
/// each forgotten once it's no longer found: a stray to what started it,
/// and a session out of jobs to a scope of its own.
#[derive(Debug, Default)]
struct Returns {
    /// Strays whose move back failed, said once while they stay.
    strays: HashSet<String>,
    /// Sessions whose move into their scope failed, said once while
    /// they stay.
    sessions: HashSet<String>,
    /// Sessions given a scope through systemd, which fills it after it
    /// answers, so one found in jobs again wasn't filled.
    asked: HashSet<String>,
    /// Those asked for and found in jobs again, said once while they stay.
    stuck: HashSet<String>,
    /// Sessions systemd gave no scope, with none there to move into, said
    /// once while they stay.
    unmade: HashSet<String>,
    /// What the looks for sessions read of each process under jobs
    /// (src/sessions.rs).
    in_jobs: sessions::Seen,
    /// The scopes looked at for a stray and left where they are
    /// (src/left.rs).
    left: left::Left,
    /// Each scope's list of processes, read at every look to be told it
    /// stands, kept open as every list read each second is (src/kept.rs).
    lists: kept::Kept<PathBuf>,
}

impl Returns {
    /// Forgets what was said of strays no longer found, so one that comes
    /// back is new.
    fn strays_found(&mut self, names: &HashSet<String>) {
        self.left.begin(names);
        self.strays.retain(|name| names.contains(name));
    }

    /// Forgets what was said of sessions no longer found in jobs.
    fn sessions_found(&mut self, names: &HashSet<String>) {
        for said in [
            &mut self.sessions,
            &mut self.asked,
            &mut self.stuck,
            &mut self.unmade,
        ] {
            said.retain(|name| names.contains(name));
        }
    }

    /// What to say of asking systemd for `name`'s scope: `given` the first
    /// time; `still` once, when it's still in jobs on a later look; and
    /// nothing after, while it stays.
    fn asked(
        &mut self,
        name: &str,
        given: impl FnOnce() -> String,
        still: impl FnOnce() -> String,
    ) -> Option<String> {
        if self.asked.insert(name.to_owned()) {
            return Some(given());
        }
        self.stuck.insert(name.to_owned()).then(still)
    }

    /// What to say of `name` when systemd made it no scope and none was
    /// there: once while it stays, with a mark of its own, so a move into
    /// a scope found later still says why it failed.
    fn unmade(&mut self, name: &str) -> Option<String> {
        self.unmade.insert(name.to_owned()).then(|| {
            format!(
                "Couldn't give {name} its scope back from jobs, as systemd made it none and \
                 none was there. It stays in jobs, and isn't said again while it does."
            )
        })
    }
}

impl Sorter {
    /// Looks at one scope's processes and says what to move. `now` is in
    /// ticks since boot; `span` is the milliseconds since the last look.
    fn look(&mut self, scope: &str, procs: &[Sample], now: u64, settings: &Settings) -> Vec<Move> {
        let span_ms = (now.saturating_sub(self.last) * MS_PER_TICK).max(1);
        let busy_after = settings.busy_ms * span_ms / 1000;
        let used: HashMap<u32, u64> = procs
            .iter()
            .map(|proc| (proc.pid, self.used(proc)))
            .collect();
        let here: HashSet<u32> = procs.iter().map(|proc| proc.pid).collect();

        let mut groups: HashMap<u32, Vec<&Sample>> = HashMap::new();
        for proc in procs {
            groups.entry(proc.pgrp).or_default().push(proc);
        }

        let mut moves = Vec::new();
        let mut still: HashSet<(String, u32)> = HashSet::new();
        for (pgrp, members) in &groups {
            let leader = members.iter().find(|proc| proc.pid == *pgrp);
            let kept = leader.is_some_and(|leader| {
                !here.contains(&leader.ppid) || settings.keep.contains(&leader.comm)
            });
            if !kept {
                let total: u64 = members.iter().map(|proc| used[&proc.pid]).sum();
                let key = (scope.to_string(), *pgrp);
                if total * MS_PER_TICK >= busy_after && self.streak(&key, settings) {
                    // A name is the program's own to choose, so one that
                    // holds a newline can't start a journal line of its own.
                    let name = leader.map_or("a group".to_owned(), |leader| {
                        leader.comm.escape_debug().to_string()
                    });
                    let pids = whole(members, procs);
                    let what = format!(
                        "{name} (process group {pgrp}, {} processes) from {scope}",
                        pids.len()
                    );
                    moves.push(Move {
                        pids,
                        key,
                        says: format!(
                            "Moved {what} to jobs: {} ms of CPU in {span_ms} ms.",
                            total * MS_PER_TICK
                        ),
                        what,
                    });
                } else if total * MS_PER_TICK >= busy_after {
                    still.insert(key);
                }
                continue;
            }
            // One named by `--keep` stays alone too, as a host's git
            // engine does, which pi keeps beside it for its status line.
            for proc in members
                .iter()
                .filter(|proc| proc.pid != *pgrp && !settings.keep.contains(&proc.comm))
            {
                let key = (scope.to_string(), proc.pid);
                if used[&proc.pid] * MS_PER_TICK < busy_after {
                    continue;
                }
                if self.streak(&key, settings) {
                    let what = format!(
                        "{} ({}) and what it started from {scope}",
                        proc.comm.escape_debug(),
                        proc.pid
                    );
                    moves.push(Move {
                        pids: descendants(proc.pid, procs),
                        key,
                        says: format!(
                            "Moved {what} to jobs: {} ms of CPU in {span_ms} ms.",
                            used[&proc.pid] * MS_PER_TICK
                        ),
                        what,
                    });
                } else {
                    still.insert(key);
                }
            }
        }
        // A streak breaks the moment its group or process rests.
        self.busy
            .retain(|key, _| key.0 != scope || still.contains(key));
        // A refusal is forgotten once its group or process has gone from
        // the scope, which a group's key outlives its leader for.
        self.refused
            .retain(|key| key.0 != scope || groups.contains_key(&key.1) || here.contains(&key.1));
        for proc in procs {
            self.seen.insert(proc.pid, proc.cpu);
        }
        moves
    }

    /// The CPU a process has used since the last look, in ticks. One that
    /// started since counts all of its own; one that was there unseen
    /// counts nothing yet, since what it used before is unknown.
    fn used(&self, proc: &Sample) -> u64 {
        match self.seen.get(&proc.pid) {
            Some(before) => proc.cpu.saturating_sub(*before),
            None if proc.start >= self.last => proc.cpu,
            None => 0,
        }
    }

    /// Counts one more busy look for a key, saying whether that's enough.
    fn streak(&mut self, key: &(String, u32), settings: &Settings) -> bool {
        let count = self.busy.entry(key.clone()).or_insert(0);
        *count += 1;
        if *count >= settings.ticks {
            self.busy.remove(key);
            return true;
        }
        false
    }

    /// What to say of `found` once its processes were written as `sent`
    /// says: the move, when any went; when none did, that it failed, once
    /// for each group or process while it runs, since it's tried again
    /// each time it has been busy long enough; and nothing when every one
    /// had ended.
    fn said(&mut self, found: &Move, sent: &Sent) -> Option<String> {
        if sent.moved > 0 {
            self.refused.remove(&found.key);
        }
        let Some((pid, error)) = &sent.failed else {
            return (sent.moved > 0).then(|| found.says.clone());
        };
        if sent.moved > 0 {
            return Some(format!(
                "{} Only {} went: {} stayed where they were, as moving {pid} failed: {error}.",
                found.says, sent.moved, sent.stayed
            ));
        }
        self.refused.insert(found.key.clone()).then(|| {
            format!(
                "Couldn't move {} to jobs, as moving {pid} failed: {error}. It stays where \
                 it is, and isn't said again while it runs, unless some of it moves.",
                found.what
            )
        })
    }

    /// Looks at each scope under each of `under`, moving what's busy into
    /// the `sends` beside it, and says which processes it saw.
    fn sort(
        &mut self,
        under: &[PathBuf],
        sends: &[PathBuf],
        now: u64,
        settings: &Settings,
    ) -> HashSet<u32> {
        let mut alive = HashSet::new();
        let mut scopes = HashSet::new();
        let mut looked = HashSet::new();
        for (slice, jobs) in under.iter().zip(sends) {
            for scope in looked_at(slice, &settings.homes, settings.hosts.as_deref()) {
                let procs = self.sampled_in(&scope);
                alive.extend(procs.iter().map(|proc| proc.pid));
                let name = scope.file_name().unwrap_or_default().to_string_lossy();
                self.move_busy(&name, &procs, jobs, now, settings);
                scopes.insert(name.into_owned());
                looked.insert(scope);
            }
        }
        self.forget_unlooked(&scopes);
        self.lists.keep_only(|scope| looked.contains(scope));
        alive
    }

    /// Each process `scope` lists, as its stat describes it now, the list
    /// and each stat read through files kept open: every second's look
    /// reads the same windows' and hosts' lists and the same processes in
    /// them.
    fn sampled_in(&mut self, scope: &Path) -> Vec<Sample> {
        sampled_through(&mut self.lists, &mut self.stats, scope)
    }

    /// Forgets the refusals of scopes no longer looked at, whose names
    /// a later scope could take.
    fn forget_unlooked(&mut self, scopes: &HashSet<String>) {
        self.refused.retain(|key| scopes.contains(&key.0));
    }

    /// Moves what one scope's look finds busy into `jobs`, saying what
    /// came of each.
    fn move_busy(
        &mut self,
        scope: &str,
        procs: &[Sample],
        jobs: &Path,
        now: u64,
        settings: &Settings,
    ) {
        for says in self.busy_moved(scope, procs, jobs, now, settings) {
            eprintln!("{says}");
        }
    }

    /// What moving what one scope's look finds busy into `jobs` came to,
    /// as the journal says it.
    fn busy_moved(
        &mut self,
        scope: &str,
        procs: &[Sample],
        jobs: &Path,
        now: u64,
        settings: &Settings,
    ) -> Vec<String> {
        let moves = self.look(scope, procs, now, settings);
        if !moves.is_empty() {
            // A scope what moves had started is a stray from now on.
            self.returns.left.forget();
        }
        moves
            .iter()
            .filter_map(|found| self.said(found, &send(jobs, &found.pids)))
            .collect()
    }

    /// Forgets processes that have gone, and notes when this look was.
    fn finish(&mut self, alive: &HashSet<u32>, now: u64) {
        self.seen.retain(|pid, _| alive.contains(pid));
        self.stats.keep_only(|pid| alive.contains(pid));
        self.last = now;
    }
}

/// A group's processes and every process under them in the scope, so
/// what one started in a group of its own, as Nix's ssh to a builder is,
/// goes with it.
fn whole(members: &[&Sample], procs: &[Sample]) -> Vec<u32> {
    let mut found: Vec<u32> = Vec::new();
    for member in members {
        for pid in descendants(member.pid, procs) {
            if !found.contains(&pid) {
                found.push(pid);
            }
        }
    }
    found
}

/// A process and every process under it in the scope.
fn descendants(top: u32, procs: &[Sample]) -> Vec<u32> {
    let mut found = vec![top];
    let mut index = 0;
    while index < found.len() {
        let parent = found[index];
        found.extend(
            procs
                .iter()
                .filter(|proc| proc.ppid == parent && !found.contains(&proc.pid))
                .map(|proc| proc.pid)
                .collect::<Vec<_>>(),
        );
        index += 1;
    }
    found
}

/// A process tree to give a scope of its own: its root, the first process
/// written into the cgroup, and every process under it there.
#[derive(Debug, PartialEq)]
struct Piece {
    root: u32,
    ppid: u32,
    comm: String,
    start: u64,
    pids: Vec<u32>,
}

/// How long a tree runs in its unit's cgroup before it's given a scope of
/// its own. Most commands an agent writes, a git call say, are done within
/// it, and one that ends in the moment between this reading it and systemd
/// making its scope leaves systemd logging that the scope failed to start:
/// 7 did in the minutes after a boot on 7 November, as 57 sessions came
/// back at once. A tree that runs on gets its scope at the next look,
/// which is all the scope is for: oomd ending one tree's work rather than
/// every session's.
const SETTLE: Duration = Duration::from_secs(1);

/// Whether a tree that started at `start` has run for `SETTLE` by `now`,
/// both in ticks since boot. Without a clock, every tree has.
fn settled(start: u64, now: Option<u64>) -> bool {
    let ticks = u64::try_from(SETTLE.as_millis()).unwrap_or(u64::MAX) / MS_PER_TICK;
    now.is_none_or(|now| now.saturating_sub(start) >= ticks)
}

/// The trees in a cgroup, one for each process whose parent is elsewhere,
/// but the unit's own holder.
fn pieces(procs: &[Sample], holder: Option<u32>) -> Vec<Piece> {
    let here: HashSet<u32> = procs.iter().map(|proc| proc.pid).collect();
    procs
        .iter()
        .filter(|proc| Some(proc.pid) != holder && !here.contains(&proc.ppid))
        .map(|root| Piece {
            root: root.pid,
            ppid: root.ppid,
            comm: root.comm.clone(),
            start: root.start,
            pids: descendants(root.pid, procs),
        })
        .collect()
}

/// Those of `pids` still in `cgroup`, as `cgroup_of` reads each again,
/// just before they're moved. A process can leave in the second since the
/// sample, as `systemd-run --scope` does when it puts itself in a scope of
/// its own, and moving it then would take it out of that scope, which
/// systemd ends once it's empty; on 29 October that left a test's
/// `kept.scope` gone and its starter waiting on it for good. This narrows
/// the window to the moment between reading and moving, which the user
/// manager's call can't close.
fn still_in(pids: &[u32], cgroup: &str, cgroup_of: impl Fn(u32) -> Option<String>) -> Vec<u32> {
    let here = format!("/{}", cgroup.trim_start_matches('/'));
    pids.iter()
        .copied()
        .filter(|pid| cgroup_of(*pid).is_some_and(|path| path == here))
        .collect()
}

/// A `--split` value's cgroup, the slice its scopes go in, and its unit.
/// The slice is the one named after `=`, or else the one the unit sits in:
/// jobs-awaited.slice for jobs.slice/jobs-awaited.slice/awaited.service.
/// Its unit is the cgroup's last part.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "a systemd unit's suffix is case-sensitive"
)]
fn slice_and_unit(split: &str) -> Option<(&str, &str, &str)> {
    let (cgroup, named) = match split.split_once('=') {
        Some((cgroup, slice)) => (cgroup, Some(slice)),
        None => (split, None),
    };
    let (path, unit) = cgroup.rsplit_once('/')?;
    let slice = named.or_else(|| path.rsplit('/').next())?;
    slice
        .ends_with(".slice")
        .then_some((cgroup, slice, unit))
        .filter(|_| !unit.is_empty())
}

/// Whether a cgroup path is a scope this made, so a straggler joins it.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "a systemd unit's suffix is case-sensitive"
)]
fn made_here(cgroup: &str) -> bool {
    cgroup
        .rsplit('/')
        .next()
        .is_some_and(|name| name.starts_with("work-") && name.ends_with(".scope"))
}

/// How long a work scope's processes have to end once asked, before
/// systemd kills what's left. They're asked with a hangup as well as
/// SIGTERM, since an interactive shell ignores SIGTERM and ends on a
/// hangup. Without either, a scope took the user manager's 90 s, longer
/// than a reboot waits: on 7 November one bash kept the reboot waiting
/// its whole 60 s, which systemd then forced.
const WORK_STOP: Duration = Duration::from_secs(5);

/// What busctl is given to start a scope named `name` in `slice` around
/// `pids`: the user manager's `StartTransientUnit`, with its description.
/// A command can exit between being read and being moved, and systemd
/// then fails its scope, which would stay in the failed list for good; so
/// a failed scope is unloaded as a finished one is. When only some have
/// exited, systemd moves the rest and logs "PID ... vanished before we could
/// move it" for each one gone: that is this race, and no fault.
///
/// A scope is stopped as `WORK_STOP` says.
fn scope_call(name: &str, slice: &str, description: &str, pids: &[u32]) -> Vec<String> {
    let mut args: Vec<String> = [
        "--user",
        "--quiet",
        "call",
        "org.freedesktop.systemd1",
        "/org/freedesktop/systemd1",
        "org.freedesktop.systemd1.Manager",
        "StartTransientUnit",
        "ssa(sv)a(sa(sv))",
        name,
        "fail",
        "6",
        "Slice",
        "s",
        slice,
        "Description",
        "s",
        description,
        "CollectMode",
        "s",
        "inactive-or-failed",
        "SendSIGHUP",
        "b",
        "true",
        "TimeoutStopUSec",
        "t",
    ]
    .iter()
    .map(|arg| (*arg).to_string())
    .collect();
    args.push(WORK_STOP.as_micros().to_string());
    args.extend(["PIDs".into(), "au".into()]);
    args.push(pids.len().to_string());
    args.extend(pids.iter().map(u32::to_string));
    args.push("0".into());
    args
}

/// The main process systemd knows a unit by, its holder.
fn main_pid(unit: &str) -> Option<u32> {
    let output = Command::new("systemctl")
        .args(["--user", "show", "--property=MainPID", "--value", unit])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let pid: u32 = String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .ok()?;
    (pid != 0).then_some(pid)
}

/// Sets a quest slice's weight, unless it already has it. A failure is
/// said once, apart from the sorter's other failures, and tried again on
/// the next look.
fn weigh(weights: &mut quests::Weights, slice: &str, weight: u64) {
    if weights.unweighed(&[(slice.to_string(), weight)]).is_empty() {
        return;
    }
    match Command::new("busctl")
        .args(quests::weigh_call(slice, weight))
        .stdout(Stdio::null())
        .output()
    {
        Ok(output) if output.status.success() => {
            weights.weighed(slice, weight);
            eprintln!("Weighed {slice} at {weight}.");
        }
        Ok(output) => {
            if weights.first_failure() {
                eprintln!(
                    "Couldn't weigh {slice} at {weight}: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                );
            }
        }
        Err(error) => {
            if weights.first_failure() {
                eprintln!("Couldn't run busctl to weigh {slice}: {error}");
            }
        }
    }
}

/// The windows weighed low: the scopes in the `under` slices whose names
/// start with one of `prefixes`, while every pi in one is marked in `dir`,
/// at `weight`.
struct Windows<'a> {
    under: &'a [PathBuf],
    prefixes: &'a [String],
    dir: &'a Path,
    weight: u64,
    /// niri's focus, when it's followed.
    focus: Option<&'a focus::Following>,
    /// The prefix of the pi hosts' units, when they're ranked.
    hosts: Option<&'a str>,
    /// The prefix of the units a host runs each conversation in, and the
    /// folder of its slots, when they're ranked beside it.
    conversations: Option<(&'a str, &'a Path)>,
    /// The prefixes of the scopes a session window's pi runs in beside it
    /// (`--weigh`), held with the window ([`focus::attached_to`]).
    pis: &'a [String],
}

/// How each window ranks, as last set: its weight, whether it's kept as
/// an orchestrator's, and whether it's held as the one Joel is at.
#[derive(Default)]
struct Ranks {
    weighing: low::Weighing,
    keeping: keep::Keeping,
    holding: holds::Holding,
    /// The windows kept in memory beside those held ([`focus::KEEP`]).
    in_memory: holds::Holding,
    /// Each held or kept window's scope, by niri's id for it, or when it was last
    /// looked for and not found.
    found: HashMap<u64, Result<PathBuf, std::time::Instant>>,
    /// The scope of each held or kept window's pi, by niri's id for it,
    /// with when it was last looked for and how many looks in a row found
    /// none ([`pi_of`]).
    pis: HashMap<u64, (Option<PathBuf>, std::time::Instant, u8)>,
    /// The window with the focus whose memory was last asked back, so
    /// it's asked once each time the focus comes to it ([`swap_in`]).
    reading: Option<u64>,
    /// Each pi host's rank, as last set.
    hosts: hosts::Hosts,
    /// What fitting the units' floors into their slices has said.
    fitting: Fitting,
    /// The sessions viewers attach to that no slot holds, as the looks
    /// before found them, so each is said once while it lasts.
    unslotted: Unslotted,
    /// The orchestrators each pid holds, as the presences last said.
    orchestrating: HashMap<u32, usize>,
    /// The windows Joel was at within [`keep::SPARED_FOR`], by unit, which
    /// keep the account's adjustment for the OOM killer.
    spared: HashSet<String>,
    /// The work put where it goes for the OOM killer (src/oom.rs).
    raised: oom::Raised,
    /// What each cgroup of work had used of the processors when real time
    /// was last looked for in it (`src/real_time.rs`).
    ran: real_time::Ran,
    /// Each such cgroup's cpu.stat, kept open.
    uses: real_time::Uses,
    /// What weighing the windows and ranking the hosts reads of each
    /// window's scope and each host's unit, kept open.
    reads: Reads,
    /// The mesh's presences as last read (src/keep.rs).
    presences: keep::Presences,
    /// Whether Joel is at a window that still waits to be held
    /// ([`focus::waits`]), as the last weigh found.
    unheld: bool,
    /// What last stirred the windows, which says when a pass's end weighs
    /// them whole (src/stirred.rs).
    stirred: stirred::Stirred,
}

/// The windows a sorter before this one held, to give back those not
/// wanted now, and which of them it held with a hard floor, as their
/// memory.min says; none while focus isn't followed, as nothing would
/// give them back ([`holds::Holding::left`]).
fn left_held(
    following: Option<&focus::Following>,
    under: &[PathBuf],
    prefixes: &[String],
    pis: &[String],
) -> holds::Holding {
    if following.is_none() {
        return holds::Holding::default();
    }
    held_before(under, prefixes, pis)
}

/// The holds a sorter before this one left on the window scopes under
/// `under`, as their memory.low and memory.min read, said once, so a
/// count of hard floors after a restart can be checked against the
/// journal.
fn held_before(under: &[PathBuf], prefixes: &[String], pis: &[String]) -> holds::Holding {
    let scopes = under.iter().flat_map(|slice| homes(slice, prefixes));
    let min = |scope: &Path| -> Option<u64> {
        fs::read_to_string(scope.join("memory.min"))
            .ok()
            .and_then(|value| value.trim().parse().ok())
    };
    // memory.low is read as fitting the floors reads it, so the file has one meaning here.
    let holding = holds::Holding::left(scopes, memory_low, min, pis);
    if holding.held() > 0 {
        eprintln!(
            // A held window holds two scopes, its own and its pi's, so these
            // count scopes, and a hard one may be one whose floor can't be read.
            "Took up {} scopes' holds from the sorter before, {} of them hard.",
            holding.held(),
            holding.hard()
        );
    }
    holding
}

/// The windows under `under` whose memory.low reads as a floor the sorter
/// keeps, taken as a sorter before this one's, though only their height
/// says so; said once, and none unless this one keeps windows too, as
/// `--orchestrators` has it do, since only that gives them back.
fn left_kept(keeps: bool, under: &[PathBuf], prefixes: &[String]) -> keep::Keeping {
    if !keeps {
        return keep::Keeping::default();
    }
    let scopes = under.iter().flat_map(|slice| homes(slice, prefixes));
    let keeping = keep::Keeping::left(scopes, memory_low);
    let kept = keeping.floors().count();
    if kept > 0 {
        eprintln!("Took up {kept} windows' floors at the heights the sorter keeps windows at.");
    }
    keeping
}

/// The windows a sorter before this one kept in memory, as their
/// writeback off says, to give back those not wanted now
/// ([`focus::KEEP`]); a held window's is off too, and is wanted while it's
/// held.
fn left_in_memory(
    following: Option<&focus::Following>,
    under: &[PathBuf],
    prefixes: &[String],
) -> holds::Holding {
    if following.is_none() {
        return holds::Holding::default();
    }
    let scopes = under.iter().flat_map(|slice| homes(slice, prefixes));
    holds::Holding::taken_up(scopes, |scope| {
        fs::read_to_string(scope.join("memory.zswap.writeback")).is_ok_and(|on| on.trim() == "0")
    })
}

/// Whether windows Joel left are kept in memory, unless the file at
/// [`focus::KEEP_OFF`] under the account's config folder says not.
fn keeping_in_memory() -> bool {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")));
    config.is_none_or(|config| !config.join(focus::KEEP_OFF).exists())
}

/// How long a window whose scope wasn't found waits to be looked for
/// again, as one just opened may have started nothing yet.
const LOOK_AGAIN: Duration = Duration::from_secs(5);

/// Every window's scope, by its unit, with the app ids its processes were
/// started with.
fn started_with(scopes: &[PathBuf]) -> Vec<(String, Vec<String>)> {
    scopes
        .iter()
        .filter_map(|scope| {
            let unit = scope.file_name()?.to_str()?.to_owned();
            let procs = fs::read_to_string(scope.join("cgroup.procs")).unwrap_or_default();
            let apps = procs
                .lines()
                .filter_map(|pid| fs::read(format!("/proc/{pid}/environ")).ok())
                .filter_map(|environ| focus::app_id(&environ))
                .collect();
            Some((unit, apps))
        })
        .collect()
}

/// Holds the scope of each window Joel is at or was at a moment ago, as
/// niri's focus says, keeps in memory each he was at within
/// [`focus::KEEP`], gives back each that aged out, and says which units
/// are held. A failure is said once, and tried again on the next look.
fn hold_windows(windows: &Windows, ranks: &mut Ranks) -> Vec<String> {
    let Some(following) = windows.focus else {
        ranks.fitting.floored.order.clear();
        ranks.unheld = false;
        return Vec::new();
    };
    let now = std::time::Instant::now();
    let wanted = following.held(now);
    let in_memory = if keeping_in_memory() {
        following.kept(now)
    } else {
        Vec::new()
    };
    let looked_for = |id: &u64| {
        wanted
            .iter()
            .chain(&in_memory)
            .any(|window| window.id == *id)
    };
    ranks.found.retain(|id, _| looked_for(id));
    ranks.pis.retain(|id, _| looked_for(id));
    let mut scopes: Option<Vec<PathBuf>> = None;
    // What each kitty drawing a window not found by its app id says it
    // shows, asked once a look, as its answer runs to megabytes.
    let mut kitties: HashMap<u32, Vec<kitty::Shown>> = HashMap::new();
    let at = following.at().map(|window| window.id);
    let mut looked = Vec::new();
    let each = wanted
        .iter()
        .map(|window| (window, true))
        .chain(in_memory.iter().map(|window| (window, false)));
    for (window, holds) in each {
        let known = match ranks.found.get(&window.id) {
            Some(Ok(scope)) if scope.exists() => Some(scope.clone()),
            Some(Err(when)) if now.saturating_duration_since(*when) < LOOK_AGAIN => None,
            _ => {
                let all = scopes.get_or_insert_with(|| {
                    windows
                        .under
                        .iter()
                        .flat_map(|slice| homes(slice, windows.prefixes))
                        .collect()
                });
                let unit = focus::scope_of(window, &started_with(all), windows.pis)
                    .map(str::to_owned)
                    .or_else(|| {
                        let shown = kitties.entry(window.pid).or_insert_with(|| {
                            kitty::me()
                                .and_then(|me| kitty::ask(window, me).ok())
                                .unwrap_or_default()
                        });
                        kitty::named(window, at == Some(window.id), shown)
                    });
                let scope = all
                    .iter()
                    .find(|scope| {
                        scope.file_name().and_then(|name| name.to_str()) == unit.as_deref()
                    })
                    .cloned();
                ranks.found.insert(window.id, scope.clone().ok_or(now));
                scope
            }
        };
        let pi = pi_of(window, known.as_deref(), windows, &mut ranks.pis, now);
        looked.push((window, holds, known, pi));
    }
    // The window Joel is at, as it was looked at; one he's only just come
    // to isn't looked at until he has stayed.
    let looked_at = looked
        .iter()
        .position(|(window, ..)| Some(window.id) == at)
        .map(|place| {
            let (window, _, own, pi) = &looked[place];
            (place, *window, own.is_some(), pi.is_some())
        });
    let given = focus::given_holds(looked);
    ranks.unheld = at.is_some()
        && looked_at
            .is_none_or(|(place, window, own, pi)| focus::waits(window, given[place].0, own, pi));
    // A window's pi ran in its window's own scope when keeping was
    // measured, on 11 November, so keeping its pi keeps what was.
    let (held, kept) = focus::held_and_kept(given);
    let kept = focus::kept_while(keeping_in_memory(), &held, kept);
    let at = spare(following, now, ranks);
    ranks.fitting.floored.order.clone_from(&held);
    set_holds(&held, &kept, windows.pis, ranks);
    set_in_memory(&kept, ranks);
    read_back(at, ranks);
    held.iter()
        .filter_map(|scope| Some(scope.file_name()?.to_str()?.to_owned()))
        .collect()
}

/// Spares each window Joel was at within [`keep::SPARED_FOR`] whose scopes
/// are found, and says the one he's at if it [`focus::counts`]: a plain
/// kitty with no pi found is given nothing, as a shell alone isn't what
/// he waits on.
fn spare(
    following: &focus::Following,
    now: std::time::Instant,
    ranks: &mut Ranks,
) -> Option<focus::Window> {
    let own = |id: u64| match ranks.found.get(&id) {
        Some(Ok(scope)) => Some(scope.as_path()),
        _ => None,
    };
    let pi = |id: u64| ranks.pis.get(&id).and_then(|(pi, _, _)| pi.as_deref());
    let counted = |window: &focus::Window| focus::counts(window, pi(window.id).is_some());
    let near: Vec<focus::Window> = following
        .within(now, keep::SPARED_FOR)
        .into_iter()
        .filter(|window| counted(window))
        .collect();
    let at = following.at().filter(|window| counted(window));
    ranks.spared = focus::spared(&near, own, pi)
        .into_iter()
        .filter_map(|scope| unit_of(scope).map(str::to_owned))
        .collect();
    at
}

/// The scope of the pi of `window`, whose own scope is `own`, as last
/// found while it stands ([`focus::stands`]), or looked for again. A
/// session's window with none is said once ([`focus::says_alone`]), as a
/// mycelium spelling its command lines anew would leave every pi unheld.
fn pi_of(
    window: &focus::Window,
    own: Option<&Path>,
    windows: &Windows,
    found: &mut HashMap<u64, (Option<PathBuf>, std::time::Instant, u8)>,
    now: std::time::Instant,
) -> Option<PathBuf> {
    let Some(own) = own else {
        found.remove(&window.id);
        return None;
    };
    let last = found.get(&window.id);
    if let Some((pi, when, _)) = last
        && focus::stands(pi.as_deref(), *when, now, Path::exists)
    {
        return pi.clone();
    }
    let before = last.map_or(0, |(_, _, misses)| *misses);
    let pi = beside(own, window.pid, windows);
    let misses = focus::misses(pi.is_some(), before);
    if window.session() && focus::says_alone(misses) {
        eprintln!(
            "Holding {} alone: no pi found beside it.",
            unit_of(own).unwrap_or_default()
        );
    }
    found.insert(window.id, (pi.clone(), now, misses));
    pi
}

/// The scope, in any watched slice, of the pi whose held session a process
/// the window's kitty, `kitty`, started in its scope `own` attaches to or
/// holds ([`focus::kittys_own`]).
fn beside(own: &Path, kitty: u32, windows: &Windows) -> Option<PathBuf> {
    let procs = samples(own);
    let named: Vec<(u32, u32, &str)> = procs
        .iter()
        .map(|proc| (proc.pid, proc.ppid, proc.comm.as_str()))
        .collect();
    let cmdline = |pid: u32| fs::read(format!("/proc/{pid}/cmdline")).ok();
    let ids = focus::window_ids(&named, kitty, cmdline, children);
    focus::pi_scope(&ids, windows.under, windows.pis, Path::exists)
}

/// The processes `pid` started, as each of its threads' children says.
fn children(pid: u32) -> Vec<u32> {
    fs::read_dir(format!("/proc/{pid}/task"))
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|task| fs::read_to_string(task.path().join("children")).ok())
        .flat_map(|children| {
            children
                .split_whitespace()
                .filter_map(|pid| pid.parse().ok())
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Holds each of `held` not held yet and gives back each held no longer,
/// keeping writeback off on one given back that's among `kept`.
fn set_holds(held: &[PathBuf], kept: &[PathBuf], pis: &[String], ranks: &mut Ranks) {
    ranks.holding.keep_only(Path::exists);
    set_holds_by(held, pis, ranks, |unit, hard, scope| {
        let what = if hard.is_some() { "hold" } else { "give back" };
        match Command::new("busctl")
            .args(holds::hold_call(
                unit,
                hard,
                kept.iter().any(|kept| kept == scope),
            ))
            .stdout(Stdio::null())
            .output()
        {
            Ok(output) if output.status.success() => Ok(()),
            Ok(output) => Err(format!(
                "Couldn't {what} {unit}: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            )),
            Err(error) => Err(format!("Couldn't run busctl to {what} {unit}: {error}")),
        }
    });
}

/// Holds each of `held` not held yet and gives back each held no longer
/// through `call`, given each one's unit, the hard floor it's held with or
/// none to give it back, and its scope, and saying why one failed.
fn set_holds_by(
    held: &[PathBuf],
    pis: &[String],
    ranks: &mut Ranks,
    mut call: impl FnMut(&str, Option<u64>, &Path) -> Result<(), String>,
) {
    // A host's give-back that failed leaves its hard floors with the kernel, so they count
    // against the pis' as a pi's own failed give-back does.
    ranks.holding.elsewhere = ranks.hosts.hard_left();
    for (scope, hold) in ranks.holding.changes(held, pis) {
        let unit = scope
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let hard = hold.then(|| ranks.holding.hard_floor(&scope, pis));
        match call(&unit, hard, &scope) {
            Ok(()) => {
                // A failure after this one is said again, so a give-back that keeps failing, as
                // it would leave a hard floor behind, isn't silent.
                ranks.holding.failed = false;
                ranks.holding.done(&scope, hard);
                // An orchestrator's window gave its floor up to this one,
                // so it's kept again from nothing once given back.
                ranks.keeping.done(&unit, keep::Floor::Nothing);
                match hard {
                    Some(0) if holds::hard_for(&scope, pis) > 0 => eprintln!(
                        "Held {unit}, a window Joel is or was just at, with no hard floor while {} \
                         others keep theirs.",
                        focus::MOST
                    ),
                    Some(0) => eprintln!("Held {unit}, a window Joel is or was just at."),
                    Some(hard) => eprintln!(
                        "Held {unit}, a window Joel is or was just at, {} MiB of it hard.",
                        hard >> 20
                    ),
                    None => eprintln!("Gave back {unit}, a window Joel was just at."),
                }
            }
            Err(why) => {
                if !std::mem::replace(&mut ranks.holding.failed, true) {
                    eprintln!("{why}");
                }
            }
        }
    }
}

/// Turns zswap writeback off on each of `kept` that hasn't it off yet,
/// and back on for each kept no longer ([`focus::KEEP`]).
fn set_in_memory(kept: &[PathBuf], ranks: &mut Ranks) {
    ranks.in_memory.keep_only(Path::exists);
    // Keeping a scope in memory holds no floor, so no pi counts here.
    for (scope, keep) in ranks.in_memory.changes(kept, &[]) {
        let unit = scope
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let result = Command::new("busctl")
            .args(holds::keep_call(&unit, keep))
            .stdout(Stdio::null())
            .output();
        match result {
            Ok(output) if output.status.success() => {
                ranks.in_memory.done(&scope, keep.then_some(0));
                // The call is made under a slice that keeps writeback off too, so
                // the window is still let go if that slice's setting is lifted; the
                // log says what the kernel does with it now.
                let above = || holds::kept_above(&scope, |file| fs::read_to_string(file).ok());
                eprintln!("{}", holds::kept_said(&unit, keep, above));
            }
            Ok(output) => {
                if !std::mem::replace(&mut ranks.in_memory.failed, true) {
                    eprintln!(
                        "Couldn't keep {unit} in memory: {}",
                        String::from_utf8_lossy(&output.stderr).trim()
                    );
                }
            }
            Err(error) => {
                if !std::mem::replace(&mut ranks.in_memory.failed, true) {
                    eprintln!("Couldn't run busctl to keep {unit} in memory: {error}");
                }
            }
        }
    }
}

/// Asks, once each time the focus comes to a session window whose scope is
/// found, for the swapped memory of the window and its pis to be read back,
/// through the root unit that may (`src/swap_in.rs`), which checks it all
/// again itself.
fn read_back(at: Option<focus::Window>, ranks: &mut Ranks) {
    let Some(window) = at else {
        ranks.reading = None;
        return;
    };
    if ranks.reading == Some(window.id) {
        return;
    }
    let Some(Ok(scope)) = ranks.found.get(&window.id) else {
        return;
    };
    ranks.reading = Some(window.id);
    let first = fs::read_to_string(scope.join("cgroup.procs"))
        .ok()
        .and_then(|procs| procs.lines().next().map(str::to_owned));
    // The pi's scope is read back by its holder, which carries the app id
    // of the window that started it, as a launcher's window did, where the
    // pi doesn't, so the reader knows it as the window's; a session
    // attached again in another window carries its first one's, and the
    // reader refuses it. The pi goes first, as it's what Joel waits on.
    let pi = ranks
        .pis
        .get(&window.id)
        .and_then(|(pi, _, _)| pi.as_deref())
        .and_then(|pi| started_by(pi, &window.app_id));
    for pid in pi.into_iter().chain(first) {
        start_reading_back(&pid);
    }
}

/// The first process in `scope` started with `app_id`.
fn started_by(scope: &Path, app_id: &str) -> Option<String> {
    fs::read_to_string(scope.join("cgroup.procs"))
        .ok()?
        .lines()
        .find(|pid| {
            fs::read(format!("/proc/{pid}/environ"))
                .ok()
                .and_then(|environ| focus::app_id(&environ))
                .is_some_and(|id| id == app_id)
        })
        .map(str::to_owned)
}

/// A scope's unit, from its path.
fn unit_of(scope: &Path) -> Option<&str> {
    scope.file_name()?.to_str()
}

/// Starts reading back the swapped memory of `pid`'s scope.
fn start_reading_back(pid: &str) {
    let unit = format!("memory-swap-in@{pid}.service");
    match Command::new("systemctl")
        .args(["start", "--no-block", &unit])
        .stdout(Stdio::null())
        .output()
    {
        Ok(output) if output.status.success() => {}
        Ok(output) => eprintln!(
            "Couldn't start {unit}: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ),
        Err(error) => eprintln!("Couldn't run systemctl to start {unit}: {error}"),
    }
}

/// Watches the folder of marks, made if it isn't there yet. Without a
/// watch, which is said, windows keep their weight.
fn watch_marks(dir: &Path) -> Option<low::Watch> {
    fs::create_dir_all(dir)
        .and_then(|()| low::Watch::new(dir))
        .map_err(|error| eprintln!("Can't watch {}: {error}", dir.display()))
        .ok()
}

/// Waits out `every` between passes, weighing the windows each time a mark
/// comes or goes or the focus moves, and at its end while something stirs
/// them, or else on every fifth pass (src/stirred.rs). A mark that goes is
/// a key on its way, so its window is weighed back at once, and the pass
/// still comes on time.
fn rest(watch: &low::Watch, every: Duration, windows: &Windows, ranks: &mut Ranks) {
    let at = std::time::Instant::now() + every;
    loop {
        let left = at.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() || !watch.wait(left) {
            break;
        }
        ranks.stirred.stir();
        weigh_windows(windows, ranks);
    }
    if ranks.unheld {
        ranks.stirred.stir();
    }
    if ranks
        .stirred
        .weighs(running_in(windows, &mut ranks.reads.lists))
    {
        weigh_windows(windows, ranks);
    }
}

/// What runs in the windows' scopes, their pis' and in the hosts' and
/// conversations' units: each one's path and the processes its cgroup
/// lists, in the order of their paths, each list read through a file
/// kept open in `lists`.
fn running_in(windows: &Windows, lists: &mut kept::Kept<PathBuf>) -> String {
    let services = windows.hosts.into_iter().chain(
        windows
            .conversations
            .map(|(conversations, _)| conversations),
    );
    let mut units: Vec<PathBuf> = windows
        .under
        .iter()
        .flat_map(|slice| {
            hosts::named(slice, |name| {
                is_home(name, windows.prefixes)
                    || is_home(name, windows.pis)
                    || services.clone().any(|prefix| hosts::is_unit(name, prefix))
            })
        })
        .collect();
    units.sort();
    units.dedup();
    let mut running = String::new();
    for unit in &units {
        // One gone since it was listed runs nothing, and its going is a
        // change in what runs.
        let listed = lists
            .read(unit.as_path(), || unit.join("cgroup.procs"))
            .unwrap_or_default();
        running.push_str(&unit.to_string_lossy());
        running.push(' ');
        running.push_str(listed);
        running.push('\n');
    }
    lists.keep_only(|unit| units.binary_search(unit).is_ok());
    running
}

/// Whether one of `pis` started within `low::STARTING_FOR` of `now`, in
/// ticks since boot.
fn starting(pis: &[Sample], now: u64) -> bool {
    let ticks = u64::try_from(low::STARTING_FOR.as_millis()).unwrap_or(u64::MAX) / MS_PER_TICK;
    pis.iter()
        .any(|proc| now.saturating_sub(proc.start) < ticks)
}

/// Weighs each window high while Joel is at it or a pi in it starts, low
/// while every pi in it is marked, and back once none of those holds. A
/// failure is said once, and tried again on the next look.
fn weigh_windows(windows: &Windows, ranks: &mut Ranks) {
    let held = hold_windows(windows, ranks);
    let Windows {
        under,
        prefixes,
        dir,
        weight,
        focus: _,
        hosts: _,
        conversations: _,
        pis: _,
    } = *windows;
    if let Some(prefix) = windows.hosts {
        rank_hosts(windows, prefix, &held, ranks);
    }
    let weighing = &mut ranks.weighing;
    let reads = &mut ranks.reads;
    let now = uptime_ticks();
    let windows: Vec<(String, u64)> = under
        .iter()
        .flat_map(|slice| homes(slice, prefixes))
        .filter_map(|scope| {
            let unit = scope.file_name()?.to_str()?.to_owned();
            let pis: Vec<Sample> = reads
                .samples(&scope)
                .into_iter()
                .filter(|proc| proc.comm == "pi")
                .collect();
            let starting = now.is_some_and(|now| starting(&pis, now));
            let running: Vec<u32> = pis.iter().map(|proc| proc.pid).collect();
            let marked = |pid: u32| dir.join(pid.to_string()).exists();
            let wanted = if held.contains(&unit) {
                focus::WEIGHT
            } else {
                low::wanted(&running, starting, marked, weight)
            };
            Some((unit, wanted))
        })
        .collect();
    reads.forget_unread();
    weighing.keep_only(
        &windows
            .iter()
            .map(|(unit, _)| unit.clone())
            .collect::<Vec<_>>(),
    );
    for (unit, wanted) in weighing.changes(&windows) {
        match Command::new("busctl")
            .args(low::weigh_call(&unit, wanted))
            .stdout(Stdio::null())
            .output()
        {
            Ok(output) if output.status.success() => {
                weighing.weighed(&unit, wanted);
                eprintln!("Weighed {unit} at {wanted}.");
            }
            Ok(output) => {
                if !std::mem::replace(&mut weighing.failed, true) {
                    eprintln!(
                        "Couldn't weigh {unit} at {wanted}: {}",
                        String::from_utf8_lossy(&output.stderr).trim()
                    );
                }
            }
            Err(error) => {
                if !std::mem::replace(&mut weighing.failed, true) {
                    eprintln!("Couldn't run busctl to weigh {unit}: {error}");
                }
            }
        }
    }
}

/// Ranks each pi host's unit under `prefix`, and each conversation's unit
/// beside it, as its conversations would rank in windows, from the
/// windows `held` as ones Joel is at, the windows showing each, and the
/// orchestrators last counted. A failure is said once, and tried again on
/// the next look.
fn rank_hosts(windows: &Windows, prefix: &str, held: &[String], ranks: &mut Ranks) {
    let units: Vec<PathBuf> = windows
        .under
        .iter()
        .flat_map(|slice| {
            let mut found = hosts::units(slice, prefix);
            if let Some((conversations, _)) = windows.conversations {
                found.extend(hosts::units(slice, conversations));
            }
            found
        })
        .collect();
    let Joined {
        viewers,
        shown,
        unslotted,
    } = {
        let reads = std::cell::RefCell::new(&mut ranks.reads);
        let lines = |scope: &Path| reads.borrow_mut().command_lines(scope);
        viewers_and_shown(windows, prefix, held, &units, &lines)
    };
    say_unslotted(&mut ranks.unslotted, unslotted);
    let shares = shares(ranks.holding.hard(), &ranks.hosts, &units, &viewers);
    let now = std::time::Instant::now();
    let total = memory_total();
    let mut seen = Vec::new();
    let mut ranked = Vec::new();
    for path in units {
        let Some(unit) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let procs: Vec<(u32, u32)> = ranks
            .reads
            .samples(&path)
            .iter()
            .map(|proc| (proc.pid, proc.ppid))
            .collect();
        // An empty unit is a host stopping, so it's left until it starts again.
        if procs.is_empty() {
            continue;
        }
        // One with two roots, as a command its started process left behind makes, still holds
        // what a window shows and the orchestrators its roots run, so every root is counted, and
        // the doubt said once.
        let roots = hosts::roots(&procs);
        let pid = hosts::host_of(&procs);
        if pid.is_none() && ranks.hosts.unclear.insert(unit.to_owned()) {
            eprintln!("Ranking {unit} by all its roots: no one process in it started it.");
        }
        seen.push(unit.to_owned());
        let own = own_of(unit, pid, now, total, ranks);
        let (orchestrators, marked) = hosts::counted(&roots, &ranks.orchestrating, |root| {
            windows.dir.join(root.to_string()).exists()
        });
        let signs = hosts::Signs {
            viewed: viewers.iter().filter(|viewed| *viewed == unit).count(),
            held: shares.get(unit).copied().unwrap_or(0),
            shown: shown.iter().filter(|viewed| *viewed == unit).count(),
            orchestrators,
            marked,
            current: holds::current(&path),
            keeps_its_work: joins::keeps_its_work(
                unit,
                windows
                    .conversations
                    .map(|(conversations, _)| conversations),
            ),
        };
        let rank = hosts::wanted(&own, signs, windows.weight);
        ranked.push(Ranked {
            path: path.clone(),
            asked: rank.floor,
            rank,
            signs,
            own: own.floor,
            own_hard: own.hard,
            writeback: own.writeback,
        });
    }
    fit_ranked(&mut ranked, windows.prefixes, ranks, now);
    let control =
        kitty::me().map(|uid| PathBuf::from(format!("/run/user/{uid}/systemd/user.control")));
    give_ranks(ranked, &mut ranks.hosts, control.as_deref());
    let conversations = windows
        .conversations
        .map(|(conversations, _)| conversations);
    take_back_left_settings(
        control.as_deref(),
        prefix,
        conversations,
        &seen,
        &mut ranks.hosts,
    );
    ranks.hosts.keep_only(&seen);
}

/// Takes back the settings the sorter gave units under `prefix` or
/// `conversations` that no longer run, in the runtime control folder,
/// `control` ([`sweep`]), asking systemctl.
fn take_back_left_settings(
    control: Option<&Path>,
    prefix: &str,
    conversations: Option<&str>,
    seen: &[String],
    hosts: &mut hosts::Hosts,
) {
    let prefixes: Vec<&str> = std::iter::once(prefix).chain(conversations).collect();
    // systemctl answers for every unit even as it leaves with a failure for those not active,
    // so what it says is read whatever its status; an answer short of a unit is refused below.
    let ask = |units: &[String]| {
        let mut asked = Command::new("systemctl")
            .args(own::is_active_call(units))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| format!("couldn't run systemctl: {error}"))?;
        let mut out = asked
            .stdout
            .take()
            .ok_or_else(|| "systemctl gave no output to read".to_owned())?;
        let reading = thread::spawn(move || {
            let mut answer = Vec::new();
            io::Read::read_to_end(&mut out, &mut answer).map(|_| answer)
        });
        // It runs on the look that ranks the units Joel is at, so it's stopped past its time.
        let deadline = std::time::Instant::now() + own::ASK_WITHIN;
        loop {
            match asked.try_wait() {
                Ok(Some(_)) => break,
                Ok(None) if std::time::Instant::now() < deadline => {
                    thread::sleep(Duration::from_millis(20));
                }
                _ => {
                    let _ = asked.kill();
                    let _ = asked.wait();
                    return Err(format!(
                        "systemctl didn't answer within {:?}",
                        own::ASK_WITHIN
                    ));
                }
            }
        }
        let answer = reading
            .join()
            .map_err(|_| "reading systemctl's answer failed".to_owned())?
            .map_err(|error| format!("couldn't read systemctl's answer: {error}"))?;
        Ok(String::from_utf8_lossy(&answer).into_owned())
    };
    let now = std::time::Instant::now();
    sweep(control, &prefixes, seen, hosts, now, ask);
}

/// Takes back the settings in `control` the sorter gave units under
/// `prefixes` that no longer run, which systemd keeps after a unit stops
/// ([`own::left_behind`]): on the first look, those of every unit not
/// `seen` running, and after it, those of the units ranked before that
/// have gone ([`hosts::Hosts::leave`]), as `ask` says of them all in one
/// call. A unit seen has processes, so it runs and isn't asked after.
/// One systemctl says hasn't stopped is asked after again a while later,
/// until it has. Each unit's settings taken back are forgotten, so it's
/// ranked afresh should it start again. A sweep that can't ask is said
/// once and tried again a while later.
fn sweep(
    control: Option<&Path>,
    prefixes: &[&str],
    seen: &[String],
    hosts: &mut hosts::Hosts,
    now: std::time::Instant,
    ask: impl FnOnce(&[String]) -> Result<String, String>,
) {
    hosts.leave(seen, now);
    let due = |later: &HashMap<String, std::time::Instant>, unit: &String| {
        later.get(unit).is_some_and(|due| now >= *due)
    };
    if hosts.sweep.done
        && hosts.sweep.pending.is_empty()
        && !hosts.sweep.later.values().any(|due| now >= *due)
    {
        return;
    }
    if hosts.sweep.held_off.is_some_and(|until| now < until) {
        return;
    }
    let mut say = |why: String| {
        if !std::mem::replace(&mut hosts.sweep.failed, true) {
            eprintln!("Couldn't take back the settings stopped units left: {why}.");
        }
    };
    let Some(control) = control else {
        say("no user id to find the runtime control folder by".to_owned());
        return;
    };
    let left: Vec<String> = match own::left_behind(control, prefixes) {
        Ok(units) => units
            .into_iter()
            .filter(|unit| !seen.contains(unit))
            .collect(),
        Err(error) => {
            say(format!("couldn't read {}: {error}", control.display()));
            return;
        }
    };
    let asked: Vec<String> = left
        .iter()
        .filter(|unit| {
            !hosts.sweep.done
                || hosts.sweep.pending.contains_key(*unit)
                || due(&hosts.sweep.later, unit)
        })
        .cloned()
        .collect();
    // A unit gone with no settings of the sorter's left has nothing to take back.
    hosts.sweep.pending.retain(|unit, _| asked.contains(unit));
    hosts.sweep.later.retain(|unit, _| left.contains(unit));
    if !asked.is_empty() {
        let answer = ask(&asked);
        let Some(states) = answer
            .as_deref()
            .ok()
            .and_then(|stdout| own::states(stdout, asked.len()))
        else {
            say(answer.err().unwrap_or_else(|| {
                format!(
                    "systemctl didn't say whether each of {} units runs",
                    asked.len()
                )
            }));
            hosts.sweep.held_off = Some(now + own::ASK_AGAIN_AFTER);
            return;
        };
        hosts.sweep.held_off = None;
        // Each name was read from a folder anyone in the account can make, so it's said quoted,
        // and a line or a quote in it can't pass for a line of the sorter's own.
        for (unit, state) in asked.into_iter().zip(states) {
            match state {
                own::Active::Stopped => {
                    let (taken, error) = own::forget(control, &unit);
                    hosts.forget(&unit);
                    hosts.sweep.later.remove(&unit);
                    match error {
                        None => {
                            eprintln!(
                                "Took back the {taken} settings {unit:?} left when it stopped."
                            );
                        }
                        Some(error) => {
                            if hosts.sweep.unswept.insert(unit.clone()) {
                                eprintln!(
                                    "Couldn't take back all the settings {unit:?} left, {taken} \
                                     taken: {error}."
                                );
                            }
                        }
                    }
                }
                // systemd keeps a failed unit loaded, its settings' files listed, until it's
                // reset, so they stay.
                own::Active::Failed => {
                    hosts.sweep.pending.remove(&unit);
                    hosts.sweep.later.insert(unit, now + own::ASK_AGAIN_AFTER);
                }
                own::Active::Runs => {
                    hosts.sweep.later.insert(unit, now + own::ASK_AGAIN_AFTER);
                }
            }
        }
    }
    hosts.sweep.done = true;
    hosts.sweep.failed = false;
}

/// Gives each of the `ranked` units the rank it was fitted to, when it
/// differs from the one `hosts` last gave it, through busctl, saying once
/// when it can't ([`give_ranks_by`]). Each unit whose rank lands has its
/// folder in `control`, the runtime control folder, marked as holding
/// settings the sorter set ([`own::mark`]), so they're taken back once it
/// stops, and a mark that can't be left is said once.
fn give_ranks(ranked: Vec<Ranked>, hosts: &mut hosts::Hosts, control: Option<&Path>) {
    give_ranks_marking(ranked, hosts, control, |unit, rank| {
        match Command::new("busctl")
            .args(hosts::rank_call(unit, rank))
            .stdout(Stdio::null())
            .output()
        {
            Ok(output) if output.status.success() => Ok(()),
            Ok(output) => Err(format!(
                "Couldn't rank {unit}: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            )),
            Err(error) => Err(format!("Couldn't run busctl to rank {unit}: {error}")),
        }
    });
}

/// What [`give_ranks`] does with the ranks `call` gives: each that lands has its unit's folder in
/// `control` marked, so its settings are taken back once the sorter stops, and one that fails
/// leaves it as it was.
fn give_ranks_marking(
    ranked: Vec<Ranked>,
    hosts: &mut hosts::Hosts,
    control: Option<&Path>,
    mut call: impl FnMut(&str, &hosts::Rank) -> Result<(), String>,
) {
    let mut unmarked = None;
    let mut marked = false;
    give_ranks_by(ranked, hosts, |unit, rank| {
        call(unit, rank)?;
        match control.map(|control| own::mark(control, unit)) {
            Some(Ok(())) => marked = true,
            Some(Err(error)) => {
                unmarked.get_or_insert(format!("{unit:?}: {error}"));
            }
            None => {}
        }
        Ok(())
    });
    // A failure after a mark that was left is said again.
    let still = unmarked.is_some() || (hosts.sweep.unmarked && !marked);
    let said = std::mem::replace(&mut hosts.sweep.unmarked, still);
    if let Some(why) = unmarked
        && !said
    {
        eprintln!("Couldn't mark the settings the sorter set on {why}, so they'll stay.");
    }
}

/// Gives each of the `ranked` units the rank it was fitted to, when it
/// differs from the one `hosts` last gave it, with `call`, which says why
/// when it can't; that is said once. Those giving back hard floors go
/// first, and once one not failing already fails, none after it is given
/// more than it keeps: its floors stay with the kernel, and the shares
/// were given as if they had gone, so a fourth would hold until the next
/// look counted them ([`shares`]).
fn give_ranks_by(
    mut ranked: Vec<Ranked>,
    hosts: &mut hosts::Hosts,
    mut call: impl FnMut(&str, &hosts::Rank) -> Result<(), String>,
) {
    let name = |ranked: &Ranked| {
        ranked
            .path
            .file_name()
            .and_then(|name| name.to_str())
            .map(str::to_owned)
    };
    ranked.sort_by_key(|unit| {
        name(unit).is_some_and(|name| unit.signs.held > hosts.last_held(&name))
    });
    let mut kept_back = false;
    for mut unit in ranked {
        let Some(name) = name(&unit) else {
            continue;
        };
        let before = hosts.last_held(&name);
        if kept_back && unit.signs.held > before {
            unit.signs.held = before;
            unit.rank.hard = unit
                .own_hard
                .saturating_add(u64::try_from(before).unwrap_or(u64::MAX) * holds::HARD);
        }
        // A failing unit is asked again each look though its rank is the one it was set: capped
        // at what it keeps while failing, it may never differ, and would never land.
        let failing = hosts.kept(&name).is_some();
        if !failing && !hosts.changed(&name, &unit.rank) {
            continue;
        }
        // A unit this sorter never set may keep what a call before left it, which its memory.min
        // says, should its first call here fail.
        let kept = || {
            let min = fs::read_to_string(unit.path.join("memory.min"))
                .ok()
                .and_then(|min| min.trim().parse().ok());
            if holds::in_agents(&unit.path) {
                hosts::kept_hard(min, unit.own_hard)
            } else {
                0
            }
        };
        match call(&name, &unit.rank) {
            Ok(()) => {
                let Ranked {
                    rank, signs, asked, ..
                } = unit;
                // A floor fitted short says what it would have been, so a unit Joel is at
                // left without one shows in the journal.
                let short = if rank.floor < asked {
                    format!(" of the {asked} it would have")
                } else {
                    String::new()
                };
                eprintln!(
                    "Ranked {name} at weight {}, floor {}{short}, hard {}: {} windows Joel's at \
                     of {} showing it, {} orchestrators.",
                    rank.weight,
                    rank.floor,
                    rank.hard,
                    signs.viewed,
                    signs.shown,
                    signs.orchestrators
                );
                // A failure after this one is said again, as a hard floor that can't be given
                // back would otherwise stay silent.
                hosts.failed = false;
                hosts.done(&name, rank, signs.held);
            }
            Err(why) => {
                // Only a unit not failing already: one that was is counted in the shares at what
                // it keeps. What it keeps is read once `fail` has noted it, which for a unit this
                // sorter never set is what the kernel says, not the none it was known to hold.
                hosts.fail(&name, kept);
                kept_back |= !failing && unit.signs.held < hosts.last_held(&name);
                if !std::mem::replace(&mut hosts.failed, true) {
                    eprintln!("{why}");
                }
            }
        }
    }
}

/// A host's or conversation's unit as ranked, before its floor is fitted
/// into what its slice has left.
struct Ranked {
    path: PathBuf,
    rank: hosts::Rank,
    /// The floor it would have before it's fitted.
    asked: u64,
    signs: hosts::Signs,
    /// The floor its unit file sets.
    own: u64,
    /// The hard floor its unit file sets.
    own_hard: u64,
    /// Whether its unit file leaves writeback to the disk's swap on.
    writeback: bool,
}

/// How many of the others an overrun line names ([`Fitting::overran`]),
/// so a slice with many children still says it in one line.
const SAID: usize = 5;

/// What fitting the units' floors into their slices ([`fit_floors`]) has
/// said, so each is said once while it lasts.
#[derive(Default)]
struct Fitting {
    /// The slices whose floor couldn't be read to fit their units' floors
    /// into.
    unfitted: HashSet<String>,
    /// The slices whose others claimed past the room the units Joel is at
    /// left them ([`Fitting::overran`]).
    overrun: HashSet<String>,
    /// The slices whose units Joel is at were short while the sorter floored
    /// windows in them ([`Fitting::filled`]).
    filled: HashSet<String>,
    /// Each window's claim at its peak within the minute.
    peaks: budget::Peaks,
    /// The scopes the sorter floors itself, as of this look.
    floored: Floored,
}

/// The scopes the sorter floors itself: the windows it holds, each with its
/// pi, and those keep.rs keeps. Both claim first within the windows' joint
/// cap, those it holds ahead of those it keeps ([`claims`]): those it holds
/// are up to twice [`focus::MOST`] scopes, and more while a give-back
/// fails, and those it keeps are every window running a pi, so neither is
/// bounded by its count.
#[derive(Debug, Default)]
struct Floored {
    held: HashSet<PathBuf>,
    /// Those focus wants held this look, in its order: the window Joel is
    /// at first, each with its pi after it ([`hold_windows`]), one whose
    /// hold failed among them.
    order: Vec<PathBuf>,
    /// Those keep.rs keeps, by unit, each with the floor it set.
    kept: HashMap<String, u64>,
}

impl Floored {
    /// Takes this look's floors from what `holding` holds and `keeping`
    /// keeps.
    fn take(&mut self, holding: &holds::Holding, keeping: &keep::Keeping) {
        self.held.clone_from(holding.scopes());
        self.kept = keeping
            .floors()
            .map(|(unit, floor)| (unit.to_owned(), floor))
            .collect();
    }

    /// The floor keep.rs set `scope`, if it keeps it.
    fn kept(&self, scope: &Path) -> Option<u64> {
        scope
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| self.kept.get(name).copied())
    }

    /// Whether the sorter floors `scope` itself, holding or keeping it.
    fn floors(&self, scope: &Path) -> bool {
        self.held.contains(scope) || self.kept(scope).is_some()
    }

    /// The most `scope` claims within the windows' cap: a window's floor for
    /// one held or only named, and for one keep.rs keeps and nothing holds,
    /// the floor keep.rs set it, so a memory.low raised past that since, by
    /// whatever runs in the scope, claims the rest past the cap.
    fn bound(&self, scope: &Path) -> u64 {
        match self.kept(scope) {
            Some(floor) if !self.held.contains(scope) => floor,
            _ => focus::FLOOR,
        }
    }
}

impl Fitting {
    /// What to say of `slice` when the windows the sorter floors itself
    /// claim `windows` of its floor `low`, their peaks of the last minute
    /// within the windows' cap, while `given` of the `wants` the
    /// units Joel is at would add fits: with no stray past the room,
    /// [`Fitting::overran`] says nothing, and the units' floors would fall
    /// unsaid. Said once, when they're short by a [`budget::STEP`] or more,
    /// and again only once all they'd add fits and they're short again;
    /// units short with no window floored say nothing, since the line is
    /// about the sorter's floors. It says what those claim beside what fits
    /// the units, not that one left the other short, since windows only
    /// named and the units' own floors take from the same room. What fits
    /// is fit's offer, which a unit's floor never passes: one with no floor
    /// set yet takes it, and one with a floor keeps it while that fits and
    /// is raised only to what a step less room fits ([`budget::steady`]).
    fn filled(
        &mut self,
        slice: &str,
        windows: u64,
        low: u64,
        given: u64,
        wants: u64,
    ) -> Option<String> {
        if given >= wants {
            self.filled.remove(slice);
            return None;
        }
        if windows == 0
            || given.saturating_add(budget::STEP) > wants
            || !self.filled.insert(slice.to_owned())
        {
            return None;
        }
        Some(format!(
            "The windows the sorter floors in {slice} claim {} MiB of its {} MiB floor, while {} \
             MiB of the {} MiB the units Joel is at would add fits.",
            windows >> 20,
            low >> 20,
            given >> 20,
            wants >> 20
        ))
    }

    /// What to say of `slice` when the others beside its units, `strays`,
    /// each by name with its claim, claim more in all, `claimed`, than the
    /// room the units Joel is at `left` them: the sorter can't trim what
    /// they claim, so the slice is claimed past its floor and the kernel
    /// shares it among every child again, the windows too. Said once, and
    /// again only once they fit by a [`budget::STEP`] and overrun again, so
    /// others hovering at the edge don't say it on every crossing. Each is
    /// named quoted, the first [`SAID`] of them, since a child's name is
    /// whatever started it chose, and a window the sorter floors itself,
    /// claiming past the windows' cap as a stray does, is said to be one,
    /// so the reader looks to the sorter's floors rather than a stranger,
    /// held or kept, and is said to be past the windows' cap or raised
    /// past its floor, since either leaves it a stray's claim, and a floor
    /// can be raised by anything the account runs. The rest the sorter
    /// can't trim.
    fn overran(
        &mut self,
        slice: &str,
        strays: &[(String, u64)],
        claimed: u64,
        left: u64,
    ) -> Option<String> {
        if claimed.saturating_add(budget::STEP) <= left {
            self.overrun.remove(slice);
            return None;
        }
        if claimed <= left || !self.overrun.insert(slice.to_owned()) {
            return None;
        }
        let named: Vec<&(String, u64)> = strays.iter().filter(|(_, claim)| *claim > 0).collect();
        let mut which: Vec<String> = named
            .iter()
            .take(SAID)
            .map(|(name, claim)| {
                let scope = Path::new(slice).join(name);
                // A kept window nothing holds claims within the cap no more than the floor
                // keep.rs set it, and no more than the cap has left, so what it claims past the
                // cap is the rest of that floor once the cap fills, or something raising it.
                // A held one is bounded by a window's floor too, so what it claims past the
                // cap is the same: the cap full, or something raising its floor.
                let whose = if self.floored.held.contains(&scope) {
                    ", a window the sorter holds, past the windows' cap or raised past its floor"
                } else if self.floored.kept(&scope).is_some() {
                    ", a window the sorter keeps, past the windows' cap or raised past its floor"
                } else {
                    ""
                };
                format!("{name:?} {} MiB{whose}", claim >> 20)
            })
            .collect();
        if named.len() > SAID {
            which.push(format!("and {} more", named.len() - SAID));
        }
        Some(format!(
            "The others in {slice} claim {} MiB, past the {} MiB the units Joel is at leave \
             them, so its floor is shared among every child again, the windows too: {}.",
            claimed >> 20,
            left >> 20,
            which.join(", ")
        ))
    }
}

/// What the children of `slice` beside the units at `mine` claim of its
/// floor `low`: the room the windows, those under `prefixes`, leave the
/// units; each other's claim by name, fitted after the units Joel is at
/// ([`fit_floors`]); and how much of that room the windows the sorter
/// floors itself take, so a window only named, which anything may start,
/// isn't said to be the sorter's ([`Fitting::filled`]).
fn claims(
    slice: &Path,
    low: u64,
    prefixes: &[String],
    mine: &[&Path],
    floored: &Floored,
    peaks: &mut budget::Peaks,
    now: std::time::Instant,
) -> (u64, Vec<(String, u64)>, u64) {
    // Only the windows' floors are taken first: any agent can start a scope here with a floor
    // of max, which would leave the units Joel is at none.
    let scopes = homes(slice, prefixes);
    let (mut windows, others): (Vec<PathBuf>, Vec<PathBuf>) = fs::read_dir(slice)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir() && !mine.contains(&path.as_path()))
        .partition(|path| scopes.contains(path));
    // A child that can't be read has most likely just gone, so it claims nothing, while a unit
    // that can't be read counts as holding its whole floor (`fit_floors`).
    let claim = |path: &PathBuf| {
        let name = path.file_name()?.to_string_lossy().into_owned();
        Some((name, holds::current(path)?, memory_low(path)?))
    };
    // Every scope counts as a window by its name, and together they claim no more than
    // focus::MOST windows at focus::FLOOR, the share the slice's floor is sized for: first
    // those the sorter holds, a window and its pi each, so up to twice focus::MOST and more
    // while a give-back fails; then those keep.rs keeps, every window running a pi; then those
    // named alone. Those held come in focus's order, the window Joel is at and its pi first,
    // and a hold only a failed give-back left after this look's; the rest come by name, so a
    // look's order is the next one's. Past that they claim as strays do, after the units Joel
    // is at, and aren't held: an agent naming scopes as windows and asking for max would
    // otherwise take the units' floors, or push the sorter's own floors out. Each window
    // claims what it held at its peak within the minute, so a window paging out doesn't hand
    // the units room it takes back a look later, but never past its floor now: one the sorter
    // has let go claims its new floor at once. Its peak is bounded after it's read, so a window
    // kept since it was only named claims its kept floor at once, not the window's floor it
    // peaked at.
    //
    // Within what keep.rs keeps, an orchestrator's window, kept at a gigabyte and oomd's avoid,
    // comes before a plain pi's half gigabyte. Each claims no more than the floor keep.rs set
    // it (Floored::bound).
    //
    // The order decides only which windows claim within the cap and which past it, where
    // Fitting::overran names them: the units' floors are trimmed by the cap or by what the
    // windows claim, whichever is less, in any order. The windows keep the
    // floors they were set, so once the children together are protected past the slice's own
    // floor, the kernel shares that floor among them by their protected usage, whatever this
    // order says. Fitting::overran says when what the others claim passes what the units Joel
    // is at leave.
    // Only a scope the sorter holds takes its place in focus's order: one whose hold failed
    // this look is in the order but not held, and sorts among the unheld as any other does,
    // rather than ahead of what keep.rs keeps.
    windows.sort_by_cached_key(|path| {
        let held = floored.held.contains(path);
        (
            !held,
            floored
                .order
                .iter()
                .position(|wanted| held && wanted == path)
                .unwrap_or(usize::MAX),
            std::cmp::Reverse(floored.kept(path).unwrap_or(0)),
            path.clone(),
        )
    });
    let mut left = focus::FLOOR.saturating_mul(u64::try_from(focus::MOST).unwrap_or(u64::MAX));
    let mut kept = Vec::new();
    let mut ours = 0u64;
    let mut strays: Vec<(String, u64)> = Vec::new();
    for path in &windows {
        let Some((name, current, floor)) = claim(path) else {
            continue;
        };
        let claims = current.min(floor);
        let peak = peaks
            .hold(&path.display().to_string(), claims, now)
            .min(floored.bound(path))
            .min(floor);
        let held = peak.min(left);
        left -= held;
        kept.push(held);
        if floored.floors(path) {
            ours = ours.saturating_add(held);
        }
        strays.push((name, claims.saturating_sub(held)));
    }
    let room = budget::room(low, kept.into_iter().map(|held| (held, held)));
    strays.splice(
        0..0,
        others
            .iter()
            .filter_map(claim)
            .map(|(name, current, floor)| (name, current.min(floor))),
    );
    (room, strays, ours)
}

/// Fits the `ranked` units' floors ([`fit_floors`]) beside the scopes the
/// sorter floors itself as `ranks` holds and keeps them this look.
fn fit_ranked(
    ranked: &mut [Ranked],
    prefixes: &[String],
    ranks: &mut Ranks,
    now: std::time::Instant,
) {
    ranks.fitting.floored.take(&ranks.holding, &ranks.keeping);
    fit_floors(ranked, prefixes, &ranks.hosts, &mut ranks.fitting, now);
}

/// Fits the floors the `ranked` units would be given into what each one's
/// slice has left once the windows beside them keep theirs ([`budget`]),
/// each against the floor `hosts` last set on it: first the units Joel is
/// at, then what the others beside them claim, then the rest. So the
/// windows Joel types in, those under `prefixes`, keep theirs whole while
/// those others fit in what the units Joel is at leave; past it the
/// kernel shares the slice's floor among every child again. What the
/// others claim past what the units Joel is at leave is said once
/// ([`Fitting::overran`]), as is those units being short beside the windows
/// the sorter floors ([`Fitting::filled`]). Each window claims its peak of the last
/// minute at `now` ([`budget::Peaks`]). A slice whose floor can't be read is left
/// as ranked, and said once, as `fitting` remembers.
fn fit_floors(
    ranked: &mut [Ranked],
    prefixes: &[String],
    hosts: &hosts::Hosts,
    fitting: &mut Fitting,
    now: std::time::Instant,
) {
    fitting.peaks.forget_before(now);
    let mut slices: Vec<PathBuf> = ranked
        .iter()
        .filter_map(|unit| unit.path.parent().map(Path::to_path_buf))
        .collect();
    slices.sort();
    slices.dedup();
    // A slice this look doesn't fit forgets it overran, so its next overrun is said.
    let fitted: HashSet<String> = slices.iter().map(|s| s.display().to_string()).collect();
    fitting.overrun.retain(|slice| fitted.contains(slice));
    fitting.filled.retain(|slice| fitted.contains(slice));
    for slice in slices {
        let name = slice.display().to_string();
        let Some(low) = memory_low(&slice) else {
            if fitting.unfitted.insert(name) {
                eprintln!(
                    "Ranking the units in {} unfitted: its memory.low can't be read.",
                    slice.display()
                );
            }
            continue;
        };
        fitting.unfitted.remove(&name);
        let mine: Vec<usize> = (0..ranked.len())
            .filter(|&at| ranked[at].path.parent() == Some(slice.as_path()))
            .collect();
        let paths: Vec<&Path> = mine.iter().map(|&at| ranked[at].path.as_path()).collect();
        let (room, strays, ours) = claims(
            &slice,
            low,
            prefixes,
            &paths,
            &fitting.floored,
            &mut fitting.peaks,
            now,
        );
        let claimed = strays
            .iter()
            .fold(0u64, |sum, (_, claim)| sum.saturating_add(*claim));
        let signs: Vec<hosts::Signs> = mine.iter().map(|&at| ranked[at].signs).collect();
        let order: Vec<usize> = budget::order(&signs)
            .into_iter()
            .map(|at| mine[at])
            .collect();
        // A unit whose memory can't be read counts as holding its whole floor.
        let mut wanted: Vec<budget::Wanted> = order
            .iter()
            .map(|&at| budget::Wanted {
                own: ranked[at].own,
                added: ranked[at].rank.floor.saturating_sub(ranked[at].own),
                current: ranked[at].signs.current.unwrap_or(u64::MAX),
            })
            .collect();
        // What the others claim is fitted after the units Joel is at and before the rest.
        let viewed = order
            .iter()
            .take_while(|&&at| ranked[at].signs.viewed > 0)
            .count();
        wanted.insert(
            viewed,
            budget::Wanted {
                own: 0,
                added: claimed,
                current: 0,
            },
        );
        let mut fitted = budget::fit(&wanted, room);
        let mut margin = budget::fit(&wanted, room.saturating_sub(budget::STEP));
        // Weighed against the room the units Joel is at leave them, not what fit gave them,
        // which is never more than they claim, so the mark could never clear.
        let left = budget::left_after(&wanted, room, &fitted[..viewed]);
        fitted.remove(viewed);
        margin.remove(viewed);
        if let Some(line) = fitting.overran(&name, &strays, claimed, left) {
            eprintln!("{line}");
        }
        let given = fitted[..viewed]
            .iter()
            .fold(0u64, |sum, &add| sum.saturating_add(add));
        let wants = wanted[..viewed]
            .iter()
            .fold(0u64, |sum, unit| sum.saturating_add(unit.added));
        if let Some(line) = fitting.filled(&name, ours.min(low), low, given, wants) {
            eprintln!("{line}");
        }
        for ((&at, fitted), margin) in order.iter().zip(fitted).zip(margin) {
            let unit = &mut ranked[at];
            let last = unit
                .path
                .file_name()
                .and_then(|name| hosts.floor_set(&name.to_string_lossy()))
                .map(|floor| floor.saturating_sub(unit.own));
            unit.rank.floor = unit
                .own
                .saturating_add(budget::steady(fitted, margin, last));
            unit.rank.writeback = hosts::writeback(unit.writeback, &unit.signs, unit.rank.floor);
        }
    }
}

/// The soft floor the cgroup at `path` keeps, as its memory.low says, with
/// `max` read as the most there is; none when it can't be read.
fn memory_low(path: &Path) -> Option<u64> {
    let text = fs::read_to_string(path.join("memory.low")).ok()?;
    match text.trim() {
        "max" => Some(u64::MAX),
        number => number.parse().ok(),
    }
}

/// The settings `unit`, started by `pid` when one process did, holds of
/// its own, read with `systemctl cat` once a minute and again when its
/// host restarts. An instance's are its template's, so they're read once
/// for them all and kept while any instance runs (`Hosts::keep_only`),
/// rather than read for each every minute.
fn own_of(
    unit: &str,
    pid: Option<u32>,
    now: std::time::Instant,
    total: u64,
    ranks: &mut Ranks,
) -> own::Own {
    let template = own::template(unit);
    let source = template.as_deref().unwrap_or(unit);
    let reader = if template.is_some() {
        0
    } else {
        pid.unwrap_or(0)
    };
    ranks.hosts.own(source, reader, now, || {
        let output = Command::new("systemctl")
            .args(["--user", "cat", "--", source])
            .stderr(Stdio::null())
            .output()
            .ok()?;
        output
            .status
            .success()
            .then(|| own::own(&String::from_utf8_lossy(&output.stdout), total))
    })
}

/// How many hard floors each of `units` keeps for the `viewers` in the
/// windows Joel is at: the held windows' are shared out across every
/// unit, after the `pis` held hard (`set_holds`), to units in agents.slice
/// alone, whose own hard floor backs them. A unit whose last rank call
/// failed keeps what it was set with until one lands ([`hosts::Hosts::kept`]),
/// so those count against every other unit's, and it's given no more
/// than it keeps: whether its next call lands or fails, the kernel then
/// keeps at most [`focus::MOST`] across them all.
fn shares(
    pis: usize,
    hosts: &hosts::Hosts,
    units: &[PathBuf],
    viewers: &[String],
) -> HashMap<String, usize> {
    let in_agents: Vec<String> = viewers
        .iter()
        .filter(|unit| {
            units.iter().any(|path| {
                path.file_name().and_then(|name| name.to_str()) == Some(unit.as_str())
                    && holds::in_agents(path)
            })
        })
        .cloned()
        .collect();
    let (failing, others): (Vec<String>, Vec<String>) = in_agents
        .into_iter()
        .partition(|unit| hosts.kept(unit).is_some());
    let mut given = holds::shares(pis + hosts.hard_left(), &others);
    for unit in failing {
        let kept = hosts.kept(&unit).unwrap_or(0);
        let share = given.entry(unit).or_insert(0);
        if *share < kept {
            *share += 1;
        }
    }
    given
}

/// What windows' viewers join ([`viewers_and_shown`]).
struct Joined {
    /// The unit for each viewer in a window held, in the order they're held.
    viewers: Vec<String>,
    /// The unit for each viewer in any window.
    shown: Vec<String>,
    /// Each host's key and session a viewer attaches to that no slot holds,
    /// though the host runs conversations apart, so its host is joined in
    /// its place ([`unslotted_session`]).
    unslotted: Vec<(String, String)>,
}

/// The units among `units` each window `held` shows, and each window
/// shows at all, one for each viewer in it, in the order the windows are
/// held, as `cmdlines` gives each scope's processes' words. A window
/// showing a conversation that runs in a unit of its own gives that unit
/// what it gives, and its host nothing.
fn viewers_and_shown(
    windows: &Windows,
    prefix: &str,
    held: &[String],
    units: &[PathBuf],
    cmdlines: &impl Fn(&Path) -> Vec<Vec<String>>,
) -> Joined {
    let names: HashSet<&str> = units
        .iter()
        .filter_map(|path| path.file_name()?.to_str())
        .collect();
    let joins = |words: &[String]| {
        joins::unit_of(words, prefix, windows.conversations, |unit| {
            names.contains(unit)
        })
    };
    let viewing = focus::viewing(held.iter().map(String::as_str), windows.pis);
    let viewers = viewing
        .iter()
        .flat_map(|unit| windows.under.iter().map(move |slice| slice.join(unit)))
        .flat_map(|scope| cmdlines(&scope))
        .filter_map(|words| joins(&words))
        .collect();
    // Every window's viewers, a held one's among them.
    let showing: Vec<(Vec<String>, String)> = windows
        .under
        .iter()
        .flat_map(|slice| homes(slice, windows.prefixes))
        .filter(|scope| {
            scope
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|unit| !focus::runs_a_pi(unit, windows.pis))
        })
        .flat_map(|scope| cmdlines(&scope))
        .filter_map(|words| {
            let unit = joins(&words)?;
            Some((words, unit))
        })
        .collect();
    let mut unslotted: Vec<(String, String)> = showing
        .iter()
        .filter_map(|(words, unit)| unslotted_session(words, unit, windows.conversations, &names))
        .collect();
    let shown = showing.into_iter().map(|(_, unit)| unit).collect();
    unslotted.sort();
    unslotted.dedup();
    Joined {
        viewers,
        shown,
        unslotted,
    }
}

/// The host's key and session a viewer's `words` attach to, as the journal
/// may say them, when it joined its host's `unit` though some of `names`
/// are that host's live conversation units and no slot of the host's holds
/// the session: the conversation Joel views goes unranked.
fn unslotted_session(
    words: &[String],
    unit: &str,
    conversations: Option<(&str, &Path)>,
    names: &HashSet<&str>,
) -> Option<(String, String)> {
    let (conversations, slots) = conversations?;
    if joins::keeps_its_work(unit, Some(conversations)) {
        return None;
    }
    let (key, session) = joins::session(words)?;
    let theirs = format!("{conversations}{key}@");
    if !names.iter().any(|name| name.starts_with(&theirs)) {
        return None;
    }
    // A slot that holds the session though its unit isn't live is a
    // conversation parked, or starting, since the host writes the slot
    // before its unit: that's its life, not drift.
    if joins::conversation(words, conversations, slots, |_| true).is_some() {
        return None;
    }
    // The words are the process's own to choose, so neither starts a
    // journal line of its own nor fills it: the cap counts what the journal
    // gets, escapes and all, and stops before an escape it can't fit whole.
    let said = |word: &str| {
        let mut said = String::new();
        for escaped in word.chars().map(|char| char.escape_debug().to_string()) {
            if said.chars().count() + escaped.chars().count() > SAID_MOST {
                break;
            }
            said.push_str(&escaped);
        }
        said
    };
    Some((said(&key), said(&session)))
}

/// The most of a viewer's host key or session said in the journal, in
/// characters: a session is a 36-character UUID.
const SAID_MOST: usize = 64;

/// How long every look must find a session unslotted before it's said.
const UNSLOTTED_FOR: std::time::Duration = std::time::Duration::from_secs(5);

/// The unslotted sessions the looks before found, each a host's key and a
/// session.
#[derive(Default)]
struct Unslotted {
    /// Those the last look found, each with when the looks first found it,
    /// every look since finding it too.
    last: HashMap<(String, String), std::time::Instant>,
    /// Those said, and found by every look since.
    said: HashSet<(String, String)>,
}

impl Unslotted {
    /// From this look's `now`, taken `at`, the sessions to say are
    /// unslotted and those said before that no longer are. A session is
    /// said once every look has found it for [`UNSLOTTED_FOR`], so a slot
    /// read as the host rewrites it isn't said, however fast marks bring
    /// looks; and once, until it clears.
    fn look(&mut self, now: Vec<(String, String)>, at: std::time::Instant) -> UnslottedSaid {
        let now: HashMap<(String, String), std::time::Instant> = now
            .into_iter()
            .map(|session| {
                let since = self.last.get(&session).copied().unwrap_or(at);
                (session, since)
            })
            .collect();
        let mut missing: Vec<_> = now
            .iter()
            .filter(|(session, since)| {
                at.duration_since(**since) >= UNSLOTTED_FOR && !self.said.contains(*session)
            })
            .map(|(session, _)| session.clone())
            .collect();
        let mut found: Vec<_> = self
            .said
            .iter()
            .filter(|session| !now.contains_key(*session))
            .cloned()
            .collect();
        missing.sort();
        found.sort();
        self.said.retain(|session| now.contains_key(session));
        self.said.extend(missing.iter().cloned());
        self.last = now;
        (missing, found)
    }
}

/// The sessions a look says are unslotted, and those it says no longer are.
type UnslottedSaid = (Vec<(String, String)>, Vec<(String, String)>);

/// Says what this look found of the unslotted sessions `said` holds.
fn say_unslotted(said: &mut Unslotted, now: Vec<(String, String)>) {
    let (missing, found) = said.look(now, std::time::Instant::now());
    for (key, session) in missing {
        eprintln!(
            "Ranking host {key} in place of session {session}'s conversation: no slot holds \
             the session."
        );
    }
    // A session drops out once a slot holds it, no window shows it, or its host runs no
    // conversation unit at all, where the host is still ranked for it, as a host running its
    // conversations itself always is; so the line names all three rather than a rank changed.
    for (key, session) in found {
        eprintln!(
            "Session {session} of host {key} no longer goes unranked: a slot holds it, no window \
             shows it, or its host runs no conversation units."
        );
    }
}

/// What weighing the windows and ranking the hosts reads, each file kept
/// open (`src/kept.rs`) from one weigh to the next: the list of processes
/// of each window's scope and each host's unit, and each process's stat
/// and command line. A weigh reads the same thirty units and the
/// processes in them as the one before, some twenty times a minute on
/// 18 December, and found each of some hundred files by its path, opened,
/// read and closed it every time.
#[derive(Default)]
struct Reads {
    /// Each unit's list of processes, which the look for what stirs
    /// reads too, and keeps to the units there are ([`running_in`]).
    lists: kept::Kept<PathBuf>,
    stats: kept::Kept<u32>,
    words: kept::Kept<u32>,
    /// The processes read of since [`Reads::forget_unread`].
    read: HashSet<u32>,
}

impl Reads {
    /// Each process `scope` lists, as its stat describes it now.
    fn samples(&mut self, scope: &Path) -> Vec<Sample> {
        let procs = sampled_through(&mut self.lists, &mut self.stats, scope);
        self.read.extend(procs.iter().map(|proc| proc.pid));
        procs
    }

    /// The words of each process in `scope`, from its command line.
    fn command_lines(&mut self, scope: &Path) -> Vec<Vec<String>> {
        let procs = self.samples(scope);
        let words = &mut self.words;
        procs
            .into_iter()
            .filter_map(|proc| {
                let path = || PathBuf::from(format!("/proc/{}/cmdline", proc.pid));
                // One that ended since its stat was read says nothing.
                let line = words.bytes(&proc.pid, path)?;
                let words = line.split(|byte| *byte == 0);
                Some(
                    words
                        .map(|word| String::from_utf8_lossy(word).into_owned())
                        .collect(),
                )
            })
            .collect()
    }

    /// Closes the stat and the command line of each process nothing has
    /// read of since this was last asked, as one that has ended.
    fn forget_unread(&mut self) {
        let read = std::mem::take(&mut self.read);
        self.stats.keep_only(|pid| read.contains(pid));
        self.words.keep_only(|pid| read.contains(pid));
    }
}

/// Each process `scope` lists, as its stat describes it now, its list read
/// through a file kept open in `lists` and each stat through one in
/// `stats`.
fn sampled_through(
    lists: &mut kept::Kept<PathBuf>,
    stats: &mut kept::Kept<u32>,
    scope: &Path,
) -> Vec<Sample> {
    // One gone since it was listed runs nothing.
    let Some(listed) = lists.read(scope, || scope.join("cgroup.procs")) else {
        return Vec::new();
    };
    listed
        .lines()
        .filter_map(|pid| pid.parse::<u32>().ok())
        .filter_map(|pid| {
            // One that ended since it was listed is no longer there.
            let stat = stats.read(&pid, || PathBuf::from(format!("/proc/{pid}/stat")))?;
            parse_stat(stat)
        })
        .collect()
}

/// The machine's memory in bytes, as /proc/meminfo says, which a floor
/// given as a percentage is of; none when it can't be read.
fn memory_total() -> u64 {
    fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|text| {
            let line = text.lines().find(|line| line.starts_with("MemTotal:"))?;
            let kib: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
            kib.checked_mul(1024)
        })
        .unwrap_or(0)
}

/// What ranks a pi's quest: the tier each quest is in, and the tiers'
/// order.
struct Ranking<'a> {
    weights: &'a quests::Weights,
    order: &'a tiers::Order,
}

impl Ranking<'_> {
    /// How many tiers below the first `quest` sits; a session on no quest
    /// is unranked.
    fn rank(&self, quest: Option<&str>) -> usize {
        let tier = quest.and_then(|quest| self.weights.tier_of(quest));
        self.order.rank(tier.unwrap_or(tiers::UNRANKED))
    }
}

/// Keeps each window holding an orchestrator, as `dir`'s presences name
/// them, gives back each that no longer holds one, and puts each pi at
/// the adjustment it wants, by its quest's tier as `ranking` says. A
/// failure is said once, and tried again on the next look.
fn keep_windows(
    under: &[PathBuf],
    prefixes: &[String],
    dir: &Path,
    ranking: &Ranking,
    ranks: &mut Ranks,
) {
    let Ranks {
        keeping,
        holding,
        orchestrating,
        spared,
        presences,
        reads,
        ..
    } = ranks;
    let Ok(boot) = fs::read_to_string("/proc/sys/kernel/random/boot_id") else {
        return;
    };
    let proc = Path::new("/proc");
    let runs = |pid: u32| proc.join(pid.to_string()).exists();
    let presences = presences.read(dir);
    let orchestrators = keep::orchestrators(&presences, boot.trim(), runs);
    let quests = keep::quests(&presences, boot.trim(), runs);
    // A host holds many sessions under its one pid, so it's counted by
    // each, for `rank_hosts`.
    *orchestrating = hosts::orchestrating(&presences, boot.trim(), runs);
    let mut warned = keeping.failed;
    let windows: Vec<(String, keep::Floor)> = under
        .iter()
        .flat_map(|slice| homes(slice, prefixes))
        .filter_map(|scope| {
            let unit = scope.file_name()?.to_str()?.to_owned();
            let pis: Vec<u32> = reads
                .samples(&scope)
                .into_iter()
                .filter(|sample| sample.comm == "pi")
                .map(|sample| sample.pid)
                .collect();
            let joels = spared.contains(&unit);
            for &pid in &pis {
                let wanted = keep::adjustment(
                    joels || orchestrators.contains(&pid),
                    ranking.rank(quests.get(&pid).map(String::as_str)),
                );
                keep::adjust(proc, pid, wanted, &mut warned);
            }
            let orchestrates = pis.iter().any(|pid| orchestrators.contains(pid));
            Some((unit, keep::floor_of(pis.len(), orchestrates)))
        })
        .collect();
    keeping.failed = warned;
    keeping.keep_only(
        &windows
            .iter()
            .map(|(unit, _)| unit.clone())
            .collect::<Vec<_>>(),
    );
    // A window held as one Joel is at has a floor over an orchestrator's,
    // and is kept again once it's given back.
    for (unit, floor) in keeping
        .changes(&windows)
        .into_iter()
        .filter(|(unit, _)| !holding.holds(unit))
    {
        match Command::new("busctl")
            .args(keep::keep_call(&unit, floor))
            .stdout(Stdio::null())
            .output()
        {
            Ok(output) if output.status.success() => {
                keeping.done(&unit, floor);
                let says = match floor {
                    keep::Floor::Orchestrator => "an orchestrator's window",
                    keep::Floor::Pi => "a pi's window, softly",
                    keep::Floor::Nothing => "which runs no pi",
                };
                let did = if floor == keep::Floor::Nothing {
                    "Gave back"
                } else {
                    "Kept"
                };
                eprintln!("{did} {unit}, {says}.");
            }
            Ok(output) => {
                if !std::mem::replace(&mut keeping.failed, true) {
                    eprintln!(
                        "Couldn't keep {unit}: {}",
                        String::from_utf8_lossy(&output.stderr).trim()
                    );
                }
            }
            Err(error) => {
                if !std::mem::replace(&mut keeping.failed, true) {
                    eprintln!("Couldn't run busctl to keep {unit}: {error}");
                }
            }
        }
    }
}

/// Gives each piece of work in one split cgroup a scope of its own, in
/// its quest's slice when its slice is sorted by quest. A tree that left
/// before its scope began is no loss; anything else is said once.
fn split(
    root: &Path,
    manager: &str,
    value: &str,
    (holder, reads): (&mut Option<u32>, &mut Reads),
    by_quest: Option<&mut quests::Weights>,
    warned: &mut bool,
) {
    let Some((cgroup, slice, unit)) = slice_and_unit(value) else {
        return;
    };
    let mut by_quest = by_quest;
    let procs = reads.samples(&root.join(cgroup));
    if holder.is_none_or(|pid| !procs.iter().any(|proc| proc.pid == pid)) {
        *holder = main_pid(unit);
    }
    let now = uptime_ticks();
    for mut piece in pieces(&procs, *holder) {
        if !settled(piece.start, now) {
            continue;
        }
        piece.pids = still_in(&piece.pids, cgroup, |pid| cgroup_of(pid, manager));
        if piece.pids.is_empty() {
            continue;
        }
        if let Some(parent) = cgroup_of(piece.ppid, manager).filter(|path| made_here(path)) {
            sent_warned(
                &root.join(parent.trim_start_matches('/')),
                &piece.pids,
                warned,
            );
            continue;
        }
        // A tree that has ended, or one run as another account, has no
        // environment to read, and then names no quest or session: it
        // goes in the slice for no quest and its line says it was unread,
        // or empty for one that has ended but isn't yet reaped.
        let environ = fs::read(format!("/proc/{}/environ", piece.root)).ok();
        let placed = by_quest
            .as_deref()
            .zip(environ.as_deref())
            .and_then(|(weights, environ)| weights.place(slice, environ));
        let unlisted = by_quest
            .as_deref()
            .and_then(|weights| weights.unlisted(slice));
        let into = placed
            .as_ref()
            .map(|(quest, _)| quest.as_str())
            .or(unlisted.as_deref())
            .unwrap_or(slice);
        let name = format!("work-{}-{}.scope", piece.root, piece.start);
        // systemd says the description in the journal as the scope starts,
        // so the program's name, which the work chose, is escaped there too.
        let description = format!(
            "{} ({}), work from {unit}",
            piece.comm.escape_debug(),
            piece.root
        );
        // Read before the scope is asked for, so a parent that ends while
        // the call waits on systemd is still said as it was.
        let line = scoped_line(&piece, &name, into, unit, environ.as_deref(), manager);
        let result = Command::new("busctl")
            .args(scope_call(&name, into, &description, &piece.pids))
            .stdout(Stdio::null())
            .output();
        match result {
            Ok(output) if output.status.success() => {
                eprintln!("{line}");
                // Once the scope has brought the slice into being.
                if let (Some(weights), Some((quest, weight))) = (by_quest.as_deref_mut(), &placed) {
                    weigh(weights, quest, *weight);
                }
            }
            // A tree whose processes have all gone has nothing to move.
            Ok(_)
                if piece
                    .pids
                    .iter()
                    .all(|pid| !Path::new(&format!("/proc/{pid}")).exists()) => {}
            Ok(output) if !*warned => {
                eprintln!(
                    "Couldn't give {} ({}) a scope of its own: {}",
                    piece.comm.escape_debug(),
                    piece.root,
                    String::from_utf8_lossy(&output.stderr).trim()
                );
                *warned = true;
            }
            Err(error) if !*warned => {
                eprintln!("Couldn't run busctl: {error}");
                *warned = true;
            }
            _ => {}
        }
    }
}

/// The journal's line saying whose work the scope `name` holds, the
/// session and quest `environ` names and the parent the tree was started
/// from (`src/whose.rs`), so the next spike's scopes name their sessions.
fn scoped_line(
    piece: &Piece,
    name: &str,
    into: &str,
    unit: &str,
    environ: Option<&[u8]>,
    manager: &str,
) -> String {
    // A parent that has ended has no name to read, and the line then says
    // so; one whose name isn't UTF-8 is there all the same.
    let comm = fs::read(format!("/proc/{}/comm", piece.ppid))
        .ok()
        .map(|comm| whose::program(&comm));
    let cgroup = cgroup_of(piece.ppid, manager);
    let parent = whose::Parent {
        pid: piece.ppid,
        comm: comm.as_deref(),
        cgroup: cgroup.as_deref(),
    };
    let scope = whose::Scope {
        comm: &piece.comm,
        root: piece.root,
        name,
        into,
        unit,
    };
    whose::said(&scope, &parent, environ)
}

/// The kernel's time on a 64-bit machine, as `clock_gettime` writes it.
#[repr(C)]
struct Time {
    seconds: c_long,
    nanoseconds: c_long,
}

/// The clock a process's start is told by: the time since the machine
/// started, its sleep counted, which is what /proc/uptime says.
const CLOCK_BOOTTIME: c_int = 7;

unsafe extern "C" {
    fn clock_gettime(clock: c_int, time: *mut Time) -> c_int;
}

/// How long the machine has been up, in the ticks a process's start is
/// told in. The kernel's clock is asked, which needs no file: on 18
/// December /proc/uptime was opened and read four times a second, once
/// for each scope a pass asked the age of.
fn uptime_ticks() -> Option<u64> {
    let mut time = Time {
        seconds: 0,
        nanoseconds: 0,
    };
    // SAFETY: `time` outlives the call, which writes nothing else.
    if unsafe { clock_gettime(CLOCK_BOOTTIME, &raw mut time) } != 0 {
        return None;
    }
    let seconds = u64::try_from(time.seconds).ok()?;
    let nanoseconds = u64::try_from(time.nanoseconds).ok()?;
    Some((seconds * 1000 + nanoseconds / 1_000_000) / MS_PER_TICK)
}

fn samples(scope: &Path) -> Vec<Sample> {
    // One gone since it was listed runs nothing.
    let Some(text) = kept::text(scope.join("cgroup.procs")) else {
        return Vec::new();
    };
    sampled(&text)
}

/// Each process a cgroup's cgroup.procs lists, as `listed` reads, as its
/// stat line describes it now.
fn sampled(listed: &str) -> Vec<Sample> {
    listed
        .lines()
        .filter_map(|pid| kept::text(format!("/proc/{pid}/stat")))
        .filter_map(|line| parse_stat(&line))
        .collect()
}

/// Whether a cgroup of this name is a scope under one of `prefixes`.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "a systemd unit's suffix is case-sensitive"
)]
fn is_home(name: &str, prefixes: &[String]) -> bool {
    name.ends_with(".scope") && prefixes.iter().any(|home| name.starts_with(home))
}

/// The scopes under `under` whose names start with one of `prefixes`.
fn homes(under: &Path, prefixes: &[String]) -> Vec<PathBuf> {
    hosts::named(under, |name| is_home(name, prefixes))
}

/// What's looked at for busy work under `under`: each terminal's scope
/// under a `homes` prefix, and each pi host's unit under the `hosts` one.
/// A host runs every command its conversations start in its own unit,
/// which oomd avoids, until something moves it: from 00:19 on 15 November
/// three evaluations there held 22 GB, agents.slice stalled at its
/// ceiling, Joel's typing into his sessions with it, and oomd ended 38
/// small units beside them, holders and mycelium's node, freeing nothing.
fn looked_at(under: &Path, prefixes: &[String], hosts: Option<&str>) -> Vec<PathBuf> {
    hosts::named(under, |name| {
        is_home(name, prefixes) || hosts.is_some_and(|prefix| hosts::is_unit(name, prefix))
    })
}

/// Where a scope's work goes back to: the cgroup of the process that
/// started it, outside the scope, when that sits in `jobs` or under it.
/// Paths are the user manager's, as /proc/<pid>/cgroup gives them below it.
fn returns_to(
    procs: &[Sample],
    cgroup_of: impl Fn(u32) -> Option<String>,
    jobs: &str,
) -> Option<String> {
    let here: HashSet<u32> = procs.iter().map(|proc| proc.pid).collect();
    let inside = format!("{jobs}/");
    procs
        .iter()
        .filter(|proc| !here.contains(&proc.ppid))
        .filter_map(|proc| cgroup_of(proc.ppid))
        .find(|cgroup| cgroup == jobs || cgroup.starts_with(&inside))
}

/// Whether a cgroup holds only systemd's defaults for what a scope may set:
/// no memory ceiling, quota, weight of its own or disk limit. Its task
/// limit isn't asked, since systemd gives every scope one.
fn unlimited(read: impl Fn(&str) -> Option<String>) -> bool {
    let reads = |file: &str, unset: &str| read(file).is_none_or(|value| value.trim() == unset);
    reads("memory.max", "max")
        && reads("memory.high", "max")
        && reads("memory.swap.max", "max")
        && reads("cpu.weight", "100")
        && reads("io.max", "")
        && read("cpu.max").is_none_or(|value| value.split_whitespace().next() == Some("max"))
}

/// Every scope under `under` but the windows': the terminals' and the
/// sessions' held apart from them. A session's scope is Joel's window
/// whoever opened it: after the 16:28 reboot on 13 November, agents
/// reopened the windows from jobs, and 65 holders were moved back there,
/// leaving 46 window pis at jobs' weight and the OOM killer's first pick.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "a systemd unit's suffix is case-sensitive"
)]
fn strays(under: &Path, homes: &[String]) -> Vec<PathBuf> {
    hosts::named(under, |name| {
        name.ends_with(".scope") && !homes.iter().any(|home| name.starts_with(home))
    })
}

/// A process's cgroup below the user manager's, or `None` outside it.
fn cgroup_of(pid: u32, manager: &str) -> Option<String> {
    let text = fs::read_to_string(format!("/proc/{pid}/cgroup")).ok()?;
    let path = text.lines().find_map(|line| line.strip_prefix("0::"))?;
    path.strip_prefix(manager).map(str::to_owned)
}

/// What writing processes into a cgroup came to.
#[derive(Debug, Default)]
struct Sent {
    /// How many went.
    moved: usize,
    /// How many stayed, failing rather than having ended.
    stayed: usize,
    /// The first that failed, and why. With cores held, one holding
    /// capabilities its mover lacks, a setuid program's, is refused a
    /// move onto other cores; a cgroup that has gone fails every one.
    failed: Option<(u32, io::Error)>,
}

/// Writes each process into the cgroup `into`. One that has exited since
/// is no loss, so it counts as neither moved nor stayed.
fn send(into: &Path, pids: &[u32]) -> Sent {
    sent_by(pids, |pid| {
        fs::write(into.join("cgroup.procs"), format!("{pid}\n"))
    })
}

/// What writing each process with `write` came to, as [`send`] counts it.
fn sent_by(pids: &[u32], mut write: impl FnMut(u32) -> io::Result<()>) -> Sent {
    let mut sent = Sent::default();
    for pid in pids {
        match write(*pid) {
            Ok(()) => sent.moved += 1,
            Err(error) if error.raw_os_error() == Some(3) => {}
            Err(error) => {
                sent.stayed += 1;
                sent.failed.get_or_insert((*pid, error));
            }
        }
    }
    sent
}

/// Writes `pids` into `into`, saying the first failure in the sorter's
/// life of the moves that split a cgroup, which say nothing of what went.
fn sent_warned(into: &Path, pids: &[u32], warned: &mut bool) {
    let sent = send(into, pids);
    if let Some((pid, error)) = &sent.failed
        && !*warned
    {
        eprintln!("Couldn't move {pid} into {}: {error}", into.display());
        *warned = true;
    }
}

/// What to say of moving `name`'s processes back out of jobs, as `sent`
/// says they went: `moved` of how many went, when any did, and why some
/// stayed; when none went, `refused` of why, once while `name` stays in
/// `failed`; and nothing when every one had ended.
fn returned(
    failed: &mut HashSet<String>,
    name: &str,
    sent: &Sent,
    moved: impl FnOnce(String) -> String,
    refused: impl FnOnce(String) -> String,
) -> Option<String> {
    if sent.moved > 0 {
        failed.remove(name);
    }
    let Some((pid, error)) = &sent.failed else {
        return (sent.moved > 0).then(|| moved(format!("{} processes", sent.moved)));
    };
    let why = format!("moving {pid} failed: {error}");
    if sent.moved > 0 {
        return Some(moved(format!(
            "{} of {} processes, as {why}",
            sent.moved,
            sent.moved + sent.stayed
        )));
    }
    failed.insert(name.to_owned()).then(|| refused(why))
}

fn settings(mut args: impl Iterator<Item = String>) -> Result<Settings, Failure> {
    let wrongly = |why: &str| cli::wrongly("jobs-sorter", why);
    let mut settings = unset();
    while let Some(flag) = args.next() {
        let mut value = || {
            args.next()
                .ok_or_else(|| wrongly(&format!("{flag} needs a value")))
        };
        match flag.as_str() {
            "--under" => {
                let given = value()?;
                let (slice, sends) = match given.split_once('=') {
                    Some((slice, sends)) => (slice.to_owned(), Some(sends.to_owned())),
                    None => (given, None),
                };
                settings.under.push(slice);
                settings.sends.push(sends);
            }
            "--home" => settings.homes.push(value()?),
            "--keep" => settings.keep.push(value()?),
            "--jobs" => settings.jobs = value()?,
            "--split" => settings.split.push(value()?),
            "--no-real-time" => settings.no_real_time.push(value()?),
            "--quick" => settings.quick.push(value()?),
            "--quick-name" => settings.quick_names.push(value()?),
            "--by-quest" => settings.by_quest.push(value()?),
            "--quests" => settings.quests = Some(PathBuf::from(value()?)),
            "--tiers" => settings.tiers = Some(PathBuf::from(value()?)),
            "--parents" => settings.parents = Some(PathBuf::from(value()?)),
            "--tier-order" => {
                settings.tier_order = tiers::Order::new(&value()?).map_err(|why| wrongly(&why))?;
            }
            "--background" => settings.background = Some(PathBuf::from(value()?)),
            "--weigh" => settings.weigh.push(value()?),
            "--revive" => settings.revive = Some(value()?),
            "--revive-never" => {
                let slice = slice_from("--revive-never", &value()?)?;
                settings.revive_never.push(slice);
            }
            "--pain" => settings.pain.push(pain_from(&value()?)?),
            "--door" => settings.door = Some(value()?),
            "--evaluator" => settings.evaluators.push(evaluator_from(&value()?)?),
            "--ceiling" => settings.ceiling = Some(ceiling_from(&value()?)?),
            "--spare" => settings.spare.push(slice_from("--spare", &value()?)?),
            "--cache-ceiling" => {
                settings.cache_ceiling.push(cache_ceiling_from(&value()?)?);
            }
            "--cache-ceilings" => settings.cache_ceilings = Some(PathBuf::from(value()?)),
            "--calls" => settings.calls = Some(PathBuf::from(value()?)),
            "--test-call" => settings.test_call = Some(PathBuf::from(value()?)),
            "--calls-elsewhere" => settings.calls_elsewhere = Some(elsewhere_from(&value()?)?),
            "--brake" => {
                let (place, share) = brake_from(&value()?)?;
                settings.brake[place] = share;
            }
            "--niri" => settings.niri = Some(PathBuf::from(value()?)),
            "--hosts" => settings.hosts = Some(value()?),
            "--conversations" => settings.conversations = Some(value()?),
            "--slots" => settings.slots = Some(PathBuf::from(value()?)),
            "--sessions" => settings.sessions = Some(value()?),
            "--orchestrators" => settings.orchestrators = Some(PathBuf::from(value()?)),
            "--low-weight" => settings.low_weight = number(&value()?, "--low-weight is a weight")?,
            "--busy" => settings.busy_ms = number(&value()?, "--busy is ms")?,
            "--ticks" => settings.ticks = number(&value()?, "--ticks is a count")?,
            "--every" => {
                settings.every = Duration::from_millis(number(&value()?, "--every is ms")?);
            }
            _ => {
                return Err(
                    flags::unknown("flag", &flag, &cli::flags()).try_this("jobs-sorter --help")
                );
            }
        }
    }
    if settings.under.is_empty() {
        settings.under.push("app.slice".into());
        settings.sends.push(None);
    }
    if settings.homes.is_empty() {
        settings.homes.push("kitty-".into());
    }
    paired(settings)
}

/// The settings before any flag is read.
fn unset() -> Settings {
    Settings {
        under: Vec::new(),
        homes: Vec::new(),
        keep: Vec::new(),
        jobs: "jobs.slice/jobs.service".into(),
        busy_ms: 500,
        ticks: 2,
        every: Duration::from_millis(1000),
        split: Vec::new(),
        no_real_time: Vec::new(),
        quick: Vec::new(),
        quick_names: Vec::new(),
        by_quest: Vec::new(),
        quests: None,
        tiers: None,
        parents: None,
        tier_order: tiers::Order::default(),
        background: None,
        low_weight: 10,
        weigh: Vec::new(),
        revive: None,
        revive_never: Vec::new(),
        pain: Vec::new(),
        orchestrators: None,
        door: None,
        evaluators: Vec::new(),
        ceiling: None,
        spare: Vec::new(),
        cache_ceiling: Vec::new(),
        cache_ceilings: None,
        calls: None,
        test_call: None,
        calls_elsewhere: None,
        brake: brake::SHARES,
        niri: None,
        hosts: None,
        conversations: None,
        slots: None,
        sessions: None,
        sends: Vec::new(),
    }
}

/// The settings, refused when a flag is given without the one it needs.
fn paired(settings: Settings) -> Result<Settings, Failure> {
    let wrongly = |why: &str| cli::wrongly("jobs-sorter", why);
    if settings.quick.is_empty() != settings.quick_names.is_empty() {
        return Err(wrongly(
            "--quick names where programs ask for a short slice, and --quick-name which",
        ));
    }
    // The kernel keeps a process's name to 15 bytes, so a longer one could
    // never be matched and would leave that program unasked unseen.
    if settings.quick_names.iter().any(|name| name.len() > 15) {
        return Err(wrongly(
            "--quick-name is a program's name as the kernel keeps it, at most 15 bytes",
        ));
    }
    // A group leader's name is the kernel's too, so a longer one would
    // match none, and its program be moved whole as if nothing kept it.
    if settings.keep.iter().any(|name| name.len() > 15) {
        return Err(wrongly(
            "--keep is a group leader's name as the kernel keeps it, at most 15 bytes",
        ));
    }
    if settings.sessions.is_some() && settings.weigh.is_empty() {
        return Err(wrongly(
            "--sessions names a session's scope by a --weigh prefix, and none is given",
        ));
    }
    // A conversation's unit is found from its session's slot, and ranked beside its host's.
    if settings.conversations.is_some() != settings.slots.is_some()
        || (settings.conversations.is_some() && settings.hosts.is_none())
    {
        return Err(wrongly(
            "--conversations ranks a host's conversations' units beside --hosts, by --slots",
        ));
    }
    // The test call is heard beside the calls pw-dump hears, and alone
    // would brake nothing, unseen.
    if settings.test_call.is_some() && settings.calls.is_none() {
        return Err(wrongly(
            "--test-call is heard beside --calls' pw-dump, and none is given",
        ));
    }
    // A slice never asked is one beside the cgroup that revives, and
    // alone would leave nothing unasked, unseen.
    if !settings.revive_never.is_empty() && settings.revive.is_none() {
        return Err(wrongly(
            "--revive-never names a slice beside the --revive cgroup, and none is given",
        ));
    }
    if let (Some(revive), false) = (&settings.revive, settings.revive_never.is_empty()) {
        // The groups asked are those beside the cgroup that revives,
        // so beside one a level down a slice's name matches none of
        // them, and the line that says it is never asked would be
        // said of a name that took no effect.
        if revive.contains('/') {
            return Err(wrongly(&format!(
                "--revive-never names a slice beside the --revive cgroup, directly under \
                 the account's, and {revive} is not there"
            )));
        }
        // Named never asked, the cgroup that revives would be left
        // out of the groups asked for idle cache and still be asked
        // for the rest, with a line that says its share is left to
        // the kernel.
        if settings.revive_never.contains(revive) {
            return Err(wrongly(&format!(
                "--revive-never names a slice beside the --revive cgroup, and {revive} is \
                 that cgroup"
            )));
        }
    }
    // The one pain said so far is the give-up the reviver reads, so a
    // script alone would be run for nothing, unseen.
    if !settings.pain.is_empty() && settings.revive.is_none() {
        return Err(wrongly(
            "--pain says the give-ups the --revive cgroup is asked at, and none is given",
        ));
    }
    // A ceiling that nothing's wait could bring down would only ever rise.
    if settings.ceiling.is_some() == settings.spare.is_empty() {
        return Err(wrongly(
            "--ceiling lifts a slice's memory ceiling while the --spare slices don't wait",
        ));
    }
    // A ceiling listed nowhere is one a stop can't lift, and a list alone
    // would name nothing.
    if settings.cache_ceiling.is_empty() == settings.cache_ceilings.is_some() {
        return Err(wrongly(
            "--cache-ceiling holds each piece of work's cache, and --cache-ceilings lists them",
        ));
    }
    // A unit under two of them would be given two ceilings, one written
    // over the other at each look.
    let held: Vec<&Path> = settings
        .cache_ceiling
        .iter()
        .map(|(cgroup, _)| Path::new(cgroup.as_str()))
        .collect();
    let twice = held.iter().enumerate().any(|(at, cgroup)| {
        held.iter()
            .enumerate()
            .any(|(other, under)| at != other && cgroup.starts_with(under))
    });
    if twice {
        return Err(wrongly(
            "--cache-ceiling names each cgroup once, and none inside another it names",
        ));
    }
    Ok(settings)
}

/// `--cache-ceiling`'s value, a cgroup and the cache each piece of work
/// in it is allowed, given in MiB and kept in bytes, or the refusal
/// saying what it is.
fn cache_ceiling_from(given: &str) -> Result<(String, u64), Failure> {
    let refused = || {
        cli::wrongly(
            "jobs-sorter",
            format!(
                "--cache-ceiling is a cgroup, =, then the page cache each piece of work in it \
                 is allowed in MiB, such as jobs.slice/jobs-work.slice=4096, not {given}"
            ),
        )
    };
    let (cgroup, allowed) = given.split_once('=').ok_or_else(refused)?;
    let allowed = allowed
        .parse::<u64>()
        .ok()
        .and_then(|mib| mib.checked_mul(1 << 20))
        .filter(|allowed| *allowed > 0)
        .ok_or_else(refused)?;
    if !a_slices_cgroup(cgroup) {
        return Err(refused());
    }
    Ok((cgroup.to_owned(), allowed))
}

/// Whether `cgroup` names a slice's cgroup under the account's manager's,
/// as `--cache-ceiling` and a lift of its ceilings each take one.
fn a_slices_cgroup(cgroup: &str) -> bool {
    let named = cgroup.rsplit('/').next().is_some_and(|slice| {
        slice
            .strip_suffix(".slice")
            .is_some_and(|stem| !stem.is_empty())
    });
    named && !cgroup.starts_with('/')
}

/// Lifts each cache ceiling the list in `folder` names for a piece of
/// work under `cgroup`, the one `--cache-ceiling` named, in the
/// account's manager's cgroup, found as `run` finds it: what the
/// sorter's unit runs as it stops (src/cache.rs).
fn lift_cache_ceilings(cgroup: &str, folder: &str) -> Result<(), Failure> {
    if !a_slices_cgroup(cgroup) {
        return Err(cli::wrongly(
            "jobs-sorter lift-cache-ceilings",
            format!(
                "jobs-sorter lift-cache-ceilings takes the cgroup --cache-ceiling named, such \
                 as jobs.slice/jobs-work.slice, not {cgroup}"
            ),
        ));
    }
    let unfound = |why: String| {
        Failure::new(
            Exit::Failed,
            "jobs-sorter couldn't find the account's cgroup to lift cache ceilings in",
        )
        .because(why)
    };
    let own =
        fs::read_to_string("/proc/self/cgroup").map_err(|error| unfound(error.to_string()))?;
    let manager =
        manager_of(&own).ok_or_else(|| unfound("not running under a user manager".to_owned()))?;
    let base = Path::new(CGROUPS)
        .join(manager.trim_start_matches('/'))
        .join(cgroup);
    let (lifted, of) = cache::lift_listed(Path::new(folder), &base);
    eprintln!(
        "Lifted {lifted} of the {of} cache ceilings listed in {folder} for work under {}.",
        base.display()
    );
    Ok(())
}

/// Starts holding each piece of work to a page cache of its own under
/// `root`, where `settings` ask it (src/cache.rs): the tiers' slices in
/// that cgroup hold pieces, and are none themselves, where the sorter
/// ranks work into tiers. What it gives back says whether the ceilings
/// are still looked at.
fn hold_caches(root: &Path, settings: &Settings) -> Vec<cache::Tender> {
    let Some(folder) = &settings.cache_ceilings else {
        return Vec::new();
    };
    let ranked = settings.tiers.is_some() && settings.parents.is_some();
    settings
        .cache_ceiling
        .iter()
        .map(|(cgroup, allowed)| {
            let slice = cgroup.rsplit('/').next().unwrap_or(cgroup);
            // Named for each cgroup's own slice, so only the one work is
            // ranked under has any: a slice beside it holds no tier's.
            let tiers = if ranked {
                settings
                    .tier_order
                    .names()
                    .chain([tiers::UNRANKED])
                    .filter_map(|tier| tiers::slice_for(slice, tier))
                    .collect()
            } else {
                Vec::new()
            };
            let places = cache::Places {
                base: root.join(cgroup),
                tiers,
                folder: folder.clone(),
            };
            cache::watch(places, *allowed)
        })
        .collect()
}

/// `--ceiling`'s value, a slice and the ceiling it declares as a
/// percentage of memory under the most it's ever given, or the refusal
/// saying what it is.
fn ceiling_from(given: &str) -> Result<(String, u64), Failure> {
    let refused = || {
        cli::wrongly(
            "jobs-sorter",
            format!(
                "--ceiling is a slice, =, then its ceiling as a percentage under {}",
                ceiling::TOP
            ),
        )
    };
    let (slice, percent) = given.split_once('=').ok_or_else(refused)?;
    let slice = slice_from("--ceiling", slice)?;
    let percent = percent.strip_suffix('%').unwrap_or(percent);
    match percent.parse::<u64>() {
        Ok(percent) if (1..ceiling::TOP).contains(&percent) => Ok((slice, percent)),
        _ => Err(refused()),
    }
}

/// `--evaluator`'s value, a program of a place's own and the verbs it
/// evaluates or builds by, or the refusal saying what it is.
fn evaluator_from(given: &str) -> Result<door::Evaluator, Failure> {
    door::Evaluator::told(given).ok_or_else(|| {
        cli::wrongly(
            "jobs-sorter",
            format!(
                "--evaluator is a program's name, =, then the verbs it evaluates or builds by \
                 split at commas, such as dex=eval,build, not {given}"
            ),
        )
    })
}

/// The place in brake.rs's `BRAKED` of the slice `--brake` names, and the
/// share of the processors a call holds it to: a whole percentage from 1
/// to 100, of a slice a call brakes and no other.
fn brake_from(given: &str) -> Result<(usize, u64), Failure> {
    let refused = || {
        let braked: Vec<&str> = brake::BRAKED.iter().map(|(_, slice)| *slice).collect();
        cli::wrongly(
            "jobs-sorter",
            format!(
                "--brake is a slice a call brakes ({}), =, then the share of the processors \
                 it's held to as a percentage from 1 to 100, not {given}",
                braked.join(", ")
            ),
        )
    };
    let (slice, percent) = given.split_once('=').ok_or_else(refused)?;
    let place = brake::BRAKED
        .iter()
        .position(|(_, braked)| *braked == slice)
        .ok_or_else(refused)?;
    let percent = percent.strip_suffix('%').unwrap_or(percent);
    match percent.parse::<u64>() {
        Ok(percent) if (1..=100).contains(&percent) => Ok((place, percent)),
        _ => Err(refused()),
    }
}

/// A slice `flag` names, read from the account's own cgroup, so one name
/// ending `.slice`: one with a `/` or `..` would be read from elsewhere,
/// and systemd nests one with a `-` inside another, where it isn't read.
fn slice_from(flag: &str, given: &str) -> Result<String, Failure> {
    let name = given.strip_suffix(".slice").unwrap_or_default();
    if name.is_empty() || name.contains(['/', '-']) || name.starts_with('.') {
        return Err(cli::wrongly(
            "jobs-sorter",
            format!(
                "{flag} names a slice directly under the account's, such as jobs.slice, \
                 not {given}"
            ),
        ));
    }
    Ok(given.to_owned())
}

/// `--calls-elsewhere`'s value, the nodes' sockets' folder and the
/// mycelium to ask them, or the refusal saying what it is.
fn elsewhere_from(given: &str) -> Result<(PathBuf, PathBuf), Failure> {
    let (sockets, mycelium) = given.split_once('=').ok_or_else(|| {
        cli::wrongly(
            "jobs-sorter",
            "--calls-elsewhere is the sockets' folder, =, then mycelium",
        )
    })?;
    Ok((PathBuf::from(sockets), PathBuf::from(mycelium)))
}

/// `--pain`'s value, the harness's script that takes a program's pain
/// and the node that runs it, or the refusal saying what it is.
fn pain_from(given: &str) -> Result<(PathBuf, PathBuf), Failure> {
    match given.split_once('=') {
        Some((script, node)) if !script.is_empty() && !node.is_empty() => {
            Ok((PathBuf::from(script), PathBuf::from(node)))
        }
        _ => Err(cli::wrongly(
            "jobs-sorter",
            "--pain is the harness's own-pain script, =, then the node that runs it",
        )),
    }
}

/// A flag's value read as a number, or the refusal saying what it is.
fn number<T: std::str::FromStr>(value: &str, what: &str) -> Result<T, Failure> {
    value.parse().map_err(|_| cli::wrongly("jobs-sorter", what))
}

#[cfg(test)]
mod settings_tests {
    use super::{brake, braked_for, settings};
    use std::path::Path;

    fn given(words: &str) -> Vec<String> {
        settings(words.split_whitespace().map(str::to_owned))
            .unwrap()
            .under
    }

    // The help's flags and the flags settings parses are two lists, so a
    // flag added to the help alone would be offered and then refused.
    #[test]
    fn every_flag_its_help_names_is_one_it_takes() {
        for flag in crate::cli::flags() {
            if let Err(refused) = settings([flag.to_owned(), "1".to_owned()].into_iter()) {
                assert!(
                    !refused.what.starts_with("no flag called"),
                    "jobs-sorter's help names {flag}, but it refuses it as unknown"
                );
            }
        }
    }

    #[test]
    fn a_cache_ceiling_is_a_cgroup_with_its_cache_in_mib_and_is_listed_somewhere() {
        let parsed = |words: &str| settings(words.split_whitespace().map(str::to_owned));
        let got = parsed(
            "--cache-ceiling jobs.slice/jobs-work.slice=4096 --cache-ceilings /run/user/1/sorter",
        )
        .expect("a cgroup, its cache and where they're listed");
        assert_eq!(
            got.cache_ceiling,
            [("jobs.slice/jobs-work.slice".to_owned(), 4096 << 20)]
        );
        let both = parsed(
            "--cache-ceiling jobs.slice/jobs-work.slice=4096 --cache-ceiling \
             background.slice=2048 --cache-ceilings /run/user/1/sorter",
        )
        .expect("two cgroups, each with a cache of its own");
        assert_eq!(
            both.cache_ceiling,
            [
                ("jobs.slice/jobs-work.slice".to_owned(), 4096 << 20),
                ("background.slice".to_owned(), 2048 << 20)
            ]
        );
        for twice in [
            "--cache-ceiling background.slice=4096 --cache-ceiling background.slice=2048",
            "--cache-ceiling jobs.slice=4096 --cache-ceiling jobs.slice/jobs-work.slice=2048",
            "--cache-ceiling jobs.slice/jobs-work.slice=4096 --cache-ceiling jobs.slice=2048",
        ] {
            assert!(
                parsed(&format!("{twice} --cache-ceilings /run/x")).is_err(),
                "{twice} was taken, where a unit would be given two ceilings"
            );
        }
        assert_eq!(
            got.cache_ceilings.as_deref(),
            Some(Path::new("/run/user/1/sorter"))
        );
        for alone in [
            "--cache-ceiling jobs.slice/jobs-work.slice=4096",
            "--cache-ceilings /run/user/1/sorter",
        ] {
            assert!(
                parsed(alone).is_err(),
                "{alone} was taken alone, where a stop could lift nothing or nothing is held"
            );
        }
        for wrong in [
            "jobs.slice/jobs-work.slice",
            "jobs.slice/jobs-work.slice=0",
            "jobs.slice/jobs-work.slice=4G",
            "jobs.slice/jobs.service=4096",
            "/jobs.slice/jobs-work.slice=4096",
            "=4096",
        ] {
            assert!(
                parsed(&format!("--cache-ceiling {wrong} --cache-ceilings /run/x")).is_err(),
                "{wrong} was taken for a slice's cgroup and a cache in MiB"
            );
        }
    }

    #[test]
    fn the_slices_never_asked_are_named_beside_the_cgroup_that_revives_and_not_alone() {
        let parsed = |words: &str| settings(words.split_whitespace().map(str::to_owned));
        let got =
            parsed("--revive jobs.slice --revive-never app.slice --revive-never session.slice")
                .expect("a cgroup that revives and two slices never asked");
        assert_eq!(
            got.revive_never,
            ["app.slice", "session.slice"],
            "each slice named is kept, in the order given"
        );
        assert!(
            parsed("--revive-never app.slice").is_err(),
            "a slice never asked was taken with no cgroup that revives beside it, where it \
             would leave nothing unasked, unseen"
        );
        for wrong in ["app.slice/chrome.scope", "app", "app-chrome.slice"] {
            assert!(
                parsed(&format!("--revive jobs.slice --revive-never {wrong}")).is_err(),
                "{wrong} was taken for a slice right under the user's service, where it \
                 would match no group that is asked and leave the slice meant asked, unseen"
            );
        }
        let refused = |words: &str| parsed(words).err().map(|refused| refused.what);
        assert_eq!(
            refused("--revive jobs.slice --revive-never app.slice --revive-never jobs.slice")
                .as_deref(),
            Some(
                "--revive-never names a slice beside the --revive cgroup, and jobs.slice is \
                 that cgroup"
            ),
            "the cgroup that revives was taken for a slice never asked, which would leave \
             its idle cache unasked as a group while all the rest comes off it"
        );
        assert_eq!(
            refused("--revive jobs.slice/jobs-work.slice --revive-never app.slice").as_deref(),
            Some(
                "--revive-never names a slice beside the --revive cgroup, directly under \
                 the account's, and jobs.slice/jobs-work.slice is not there"
            ),
            "a slice never asked was taken beside a cgroup that revives a level down, \
             where the groups asked are those inside jobs.slice and the name matches none: \
             the line would say app.slice is never asked while nothing took effect"
        );
        assert!(
            parsed("--revive jobs.slice/jobs-work.slice").is_ok(),
            "a cgroup that revives a level down is taken where no slice is named never asked"
        );
    }

    #[test]
    fn the_reviver_the_sorter_runs_counts_idle_cache_by_the_lists_it_is_handed() {
        use crate::lists::Lists;
        let parsed = |words: &str| settings(words.split_whitespace().map(str::to_owned));
        // A node that gave up, 99 pages short of its high watermark, so
        // the ask is the least, 64 MiB.
        let gave_up = "Node 0, zone Normal\n  pages free 1\n        high 100\n  \
                       node_unreclaimable: 1\n";
        for (name, lists, asked) in [
            ("generations", Lists::Generations, "67108864"),
            ("older", Lists::Older, "67108864 swappiness=0"),
        ] {
            let own = crate::tests::own_dir(&format!("revive-counts-{name}"));
            let jobs = own.0.join("jobs.slice");
            std::fs::create_dir(&jobs).unwrap();
            // 200 MiB of cache read twice, none of it on the inactive list.
            let stat = "file 209715200\nfile_mapped 0\nfile_dirty 0\nfile_writeback 0\n\
                        inactive_file 0\nactive_file 209715200\n";
            std::fs::write(jobs.join("memory.stat"), stat).unwrap();
            let zoneinfo = own.0.join("zoneinfo");
            std::fs::write(&zoneinfo, gave_up).unwrap();
            let mut reviver =
                super::reviver(&own.0, &parsed("--revive jobs.slice").unwrap(), lists)
                    .expect("a reviver for the cgroup the settings name");
            let mut journal = Vec::new();
            reviver.turn(&zoneinfo, std::time::Instant::now(), &mut journal);
            assert_eq!(
                std::fs::read_to_string(jobs.join("memory.reclaim"))
                    .ok()
                    .as_deref(),
                Some(asked),
                "the reviver the sorter runs, handed {lists:?}, asked as if it counted the \
                 jobs slice's idle cache by other lists: {}",
                String::from_utf8_lossy(&journal)
            );
        }
    }

    #[test]
    fn the_count_of_idle_cache_is_said_at_the_start_where_the_sorter_asks_for_any() {
        let parsed = |words: &str| settings(words.split_whitespace().map(str::to_owned)).unwrap();
        let own = crate::tests::own_dir("lists-said");
        let switch = own.0.join("enabled");
        std::fs::write(&switch, "0x0000\n").unwrap();
        let line = format!(
            "Idle cache is counted on both the kernel's lists, the active with the inactive: \
             its multi-gen LRU is off ({} reads 0x0000).",
            switch.display()
        );
        for asks in [
            "--revive jobs.slice",
            "--ceiling jobs.slice=19 --spare app.slice",
        ] {
            assert_eq!(
                super::ranked_by(&parsed(asks), &switch),
                (crate::lists::Lists::Older, Some(line.clone())),
                "a sorter given {asks} didn't take the older lists' count and say so"
            );
        }
        assert_eq!(
            super::ranked_by(&parsed("--jobs jobs.slice"), &switch),
            (crate::lists::Lists::Older, None),
            "a sorter that asks for no idle cache said how it counts it"
        );
    }

    #[test]
    fn the_reviver_the_sorter_runs_is_handed_the_cgroup_and_the_slices_never_asked() {
        let parsed = |words: &str| settings(words.split_whitespace().map(str::to_owned));
        let own = crate::tests::own_dir("revive-handed");
        let jobs = own.0.join("jobs.slice");
        std::fs::create_dir(&jobs).unwrap();
        let generations = crate::lists::Lists::Generations;
        assert!(
            super::reviver(&own.0, &parsed("--jobs jobs.slice").unwrap(), generations).is_none(),
            "a sorter told of no cgroup that revives was given a reviver"
        );
        let told = "--revive jobs.slice --revive-never app.slice --revive-never session.slice";
        let mut reviver = super::reviver(&own.0, &parsed(told).unwrap(), generations)
            .expect("a reviver for the cgroup the settings name");
        // A node that gave up, 99 pages short of its high watermark.
        let zoneinfo = own.0.join("zoneinfo");
        let gave_up = "Node 0, zone Normal\n  pages free 1\n        high 100\n  \
                       node_unreclaimable: 1\n";
        std::fs::write(&zoneinfo, gave_up).unwrap();
        let mut journal = Vec::new();
        reviver.turn(&zoneinfo, std::time::Instant::now(), &mut journal);
        let journal = String::from_utf8(journal).unwrap();
        assert!(
            journal.lines().any(|line| line
                == "No idle cache is asked of app.slice or session.slice when kswapd gives \
                    up: the sorter is told never to ask them, and their share is left to \
                    the kernel's own reclaim."),
            "the reviver the sorter runs wasn't handed the slices its settings name as \
             never asked, so the two that hold what Joel touches would be asked first, \
             holding the most: {journal}"
        );
        assert!(
            jobs.join("memory.reclaim").is_file(),
            "the reviver the sorter runs asked nothing of the cgroup its settings name, \
             under the account's own: {journal}"
        );
    }

    #[test]
    fn an_evaluator_takes_a_programs_name_and_its_verbs() {
        let parsed = |words: &str| settings(words.split_whitespace().map(str::to_owned));
        let got = parsed("--evaluator dex=eval,build --evaluator wharf=make")
            .ok()
            .map(|got| got.evaluators);
        let told = ["dex=eval,build", "wharf=make"].map(crate::door::Evaluator::told);
        assert_eq!(
            got.map(|got| got.into_iter().map(Some).collect()),
            Some(told.to_vec())
        );
        assert!(
            parsed("").is_ok_and(|got| got.evaluators.is_empty()),
            "an evaluator was named by no flag"
        );
        for wrong in [
            "--evaluator dex",
            "--evaluator dex=",
            "--evaluator =eval",
            "--evaluator /bin/dex=eval",
            "--evaluator dex=--eval",
        ] {
            let why = parsed(wrong).err().map(|refused| refused.what);
            assert!(
                why.as_deref()
                    .is_some_and(|why| why.contains("such as dex=eval,build")),
                "{wrong}: {why:?}"
            );
        }
    }

    #[test]
    fn a_ceiling_takes_its_slice_and_percentage_and_needs_a_slice_to_spare() {
        let parsed = |words: &str| settings(words.split_whitespace().map(str::to_owned));
        let got = parsed("--ceiling jobs.slice=26% --spare app.slice --spare agents.slice")
            .expect("a ceiling and what it spares");
        assert_eq!(got.ceiling, Some(("jobs.slice".to_owned(), 26)));
        assert_eq!(got.spare, ["app.slice", "agents.slice"]);
        assert!(
            parsed("--ceiling jobs.slice=26 --spare app.slice").is_ok(),
            "a bare percentage is taken too"
        );
        for wrong in [
            "--ceiling jobs.slice=26",
            "--spare app.slice",
            "--ceiling jobs.slice --spare app.slice",
            "--ceiling jobs.slice=0 --spare app.slice",
            "--ceiling jobs.slice=50 --spare app.slice",
            "--ceiling =26 --spare app.slice",
            "--ceiling jobs-work.slice=26 --spare app.slice",
            "--ceiling ../jobs.slice=26 --spare app.slice",
            "--ceiling jobs=26 --spare app.slice",
            "--ceiling jobs.slice=26 --spare /app.slice",
            "--ceiling jobs.slice=26 --spare ..slice",
        ] {
            assert!(parsed(wrong).is_err(), "{wrong} was taken");
        }
    }

    #[test]
    fn a_brakes_share_is_taken_for_a_slice_a_call_brakes_alone() {
        let parsed = |words: &str| settings(words.split_whitespace().map(str::to_owned));
        assert_eq!(
            parsed("").map(|got| got.brake).ok(),
            Some([25, 25, 25]),
            "with no --brake each slice isn't held to a quarter"
        );
        assert_eq!(
            parsed("--brake agents.slice=12% --brake jobs.slice=100 --brake build.slice=1")
                .map(|got| got.brake)
                .ok(),
            Some([100, 1, 12]),
            "a share given a slice, from 1 to 100, wasn't that slice's alone"
        );
        for wrong in [
            "--brake agents.slice",
            "--brake agents.slice=0",
            "--brake agents.slice=101",
            "--brake agents.slice=quarter",
            "--brake app.slice=25",
            "--brake =25",
        ] {
            let refused = parsed(wrong);
            assert!(
                refused.as_ref().is_err_and(|refused| refused
                    .what
                    .contains("jobs.slice, build.slice, agents.slice")),
                "{wrong} was taken, or refused without naming the slices a call brakes"
            );
        }
    }

    #[test]
    fn the_test_calls_brake_is_said_as_its_own() {
        // What is said names the slices from what was set, never from the
        // calls again, so the line can't name a slice left free.
        let said =
            |here, testing, there| braked_for(brake::wanted(here, testing, there), here, there);
        assert_eq!(
            said(false, true, false),
            "Braked builds, jobs and agents, the hourly test call on"
        );
        assert_eq!(
            said(true, true, false),
            "Braked builds, jobs and agents, a call on",
            "a call of Joel's beside the test call was said as the test call"
        );
        assert_eq!(
            said(false, false, true),
            "Braked builds and jobs, a call on another machine",
            "a call on another machine was said to brake the agents, which it doesn't"
        );
        assert_eq!(
            said(false, true, true),
            "Braked builds, jobs and agents, a call on another machine",
            "the agents the test call brakes beside a call elsewhere went unsaid"
        );
        assert_eq!(
            said(false, false, false),
            "Let go of builds, jobs and agents, no call on"
        );
        assert_eq!(
            braked_for([true, false, false], true, false),
            "Braked jobs, a call on",
            "a slice not set was said braked"
        );
    }

    #[test]
    fn the_test_call_is_heard_only_beside_the_calls() {
        let parsed = |words: &str| settings(words.split_whitespace().map(str::to_owned));
        let got = parsed("--calls /bin/pw-dump --test-call /run/user/1000/test-call")
            .expect("the test call beside the calls");
        assert_eq!(
            got.test_call.as_deref(),
            Some(Path::new("/run/user/1000/test-call"))
        );
        assert!(
            parsed("--test-call /run/user/1000/test-call").is_err(),
            "the test call was taken with no calls to hear it beside"
        );
    }

    #[test]
    fn quick_takes_its_cgroups_and_names_and_neither_alone() {
        let got = settings(
            "--quick app.slice --quick-name chrome --quick-name slack"
                .split_whitespace()
                .map(str::to_owned),
        )
        .expect("both are given");
        assert_eq!(got.quick, ["app.slice"], "where they ask");
        assert_eq!(got.quick_names, ["chrome", "slack"], "who asks");
        for alone in ["--quick app.slice", "--quick-name chrome"] {
            assert!(
                settings(alone.split_whitespace().map(str::to_owned)).is_err(),
                "{alone} alone is refused"
            );
        }
        assert!(
            settings(
                "--quick app.slice --quick-name google-chrome-st"
                    .split_whitespace()
                    .map(str::to_owned)
            )
            .is_err(),
            "a name longer than the kernel keeps, which nothing could match, is refused"
        );
    }

    #[test]
    fn a_keep_is_a_name_of_no_more_bytes_than_the_kernel_keeps() {
        let parsed = |words: &str| settings(words.split_whitespace().map(str::to_owned));
        let longest = "fifteen-bytes-a";
        assert_eq!(longest.len(), 15, "the longest name the kernel keeps");
        let got = parsed(&format!("--keep pi --keep {longest}"))
            .expect("names the kernel keeps whole are taken");
        assert_eq!(got.keep, ["pi", longest], "who is never moved whole");
        // Sixteen bytes in sixteen letters, and sixteen in eight: the kernel
        // counts a name's bytes.
        for longer in ["sixteen-bytes-ab", "éééééééé"] {
            assert_eq!(longer.len(), 16, "a byte more than the kernel keeps");
            let Err(refusal) = parsed(&format!("--keep pi --keep {longer}")) else {
                panic!(
                    "--keep {longer}, a name longer than the kernel keeps, which no group \
                     leader's could match, was taken"
                );
            };
            assert_eq!(
                refusal.what,
                "--keep is a group leader's name as the kernel keeps it, at most 15 bytes",
                "--keep {longer} was refused for another reason"
            );
        }
    }

    #[test]
    fn a_pain_is_said_by_a_script_and_its_node_beside_the_cgroup_that_revives() {
        let parsed = |words: &str| settings(words.split_whitespace().map(str::to_owned));
        let got = parsed(
            "--revive jobs.slice --pain /one/own-pain.ts=/bin/node --pain /two/own-pain.ts=node",
        )
        .expect("each script with its node is taken, beside --revive");
        assert_eq!(
            got.pain,
            [
                (
                    Path::new("/one/own-pain.ts").into(),
                    Path::new("/bin/node").into()
                ),
                (
                    Path::new("/two/own-pain.ts").into(),
                    Path::new("node").into()
                ),
            ],
            "each account's script and node, in the order given"
        );
        assert!(
            parsed("--revive jobs.slice").unwrap().pain.is_empty(),
            "a sorter told of no script says no pain"
        );
        for halved in ["/one/own-pain.ts", "/one/own-pain.ts=", "=/bin/node"] {
            let Err(refusal) = parsed(&format!("--revive jobs.slice --pain {halved}")) else {
                panic!("--pain {halved}, which names no script or no node, was taken");
            };
            assert_eq!(
                refusal.what,
                "--pain is the harness's own-pain script, =, then the node that runs it",
                "--pain {halved} was refused for another reason"
            );
        }
        let Err(refusal) = parsed("--pain /one/own-pain.ts=/bin/node") else {
            panic!("--pain with no --revive, which would say nothing unseen, was taken");
        };
        assert_eq!(
            refusal.what,
            "--pain says the give-ups the --revive cgroup is asked at, and none is given",
            "--pain alone was refused for another reason"
        );
    }

    #[test]
    fn conversations_take_their_slots_beside_the_hosts_and_neither_alone() {
        let got = settings(
            "--hosts pi-host- --conversations pi-conversation- --slots /run/pi-host"
                .split_whitespace()
                .map(str::to_owned),
        )
        .expect("all three are given");
        assert_eq!(got.conversations.as_deref(), Some("pi-conversation-"));
        assert_eq!(got.slots, Some(std::path::PathBuf::from("/run/pi-host")));
        for alone in [
            "--hosts pi-host- --conversations pi-conversation-",
            "--hosts pi-host- --slots /run/pi-host",
            "--conversations pi-conversation- --slots /run/pi-host",
        ] {
            assert!(
                settings(alone.split_whitespace().map(str::to_owned)).is_err(),
                "{alone} is refused"
            );
        }
    }

    #[test]
    fn the_apps_slice_is_watched_when_none_is_named() {
        assert_eq!(given(""), ["app.slice"]);
    }

    #[test]
    fn every_slice_named_is_watched() {
        assert_eq!(
            given("--under app.slice --under agents.slice"),
            ["app.slice", "agents.slice"],
            "a slice named with --under isn't watched"
        );
    }

    #[test]
    fn a_session_goes_back_only_where_a_prefix_can_name_its_scope() {
        let words = |line: &str| {
            line.split_whitespace()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        };
        let named = settings(words("--sessions agents.slice --weigh mycelium-pi-").into_iter());
        assert_eq!(
            named.map(|given| given.sessions),
            Ok(Some("agents.slice".to_owned()))
        );
        assert!(
            settings(words("--sessions agents.slice").into_iter()).is_err(),
            "a session's scope was to be named with no prefix to name it by"
        );
    }

    #[test]
    fn an_agents_terminal_sends_its_work_where_agents_work_goes() {
        let sorted = settings(
            "--under app.slice --under agents.slice=jobs.slice/jobs.service \
             --jobs jobs.slice/jobs-awaited.slice/awaited.service"
                .split_whitespace()
                .map(str::to_owned),
        )
        .unwrap();
        assert_eq!(
            sorted.places(),
            [
                ("app.slice", "jobs.slice/jobs-awaited.slice/awaited.service"),
                ("agents.slice", "jobs.slice/jobs.service"),
            ],
            "an agent's terminal's busy work went where Joel's own goes, or his went elsewhere"
        );
    }
}

/// Moves each stray scope under `under` back to what started it,
/// forgetting the failures said of those no longer found.
fn return_strays(
    under: &[PathBuf],
    windows: &[String],
    root: &Path,
    manager: &str,
    slice: &str,
    returns: &mut Returns,
) {
    let mut found: Vec<PathBuf> = under
        .iter()
        .flat_map(|under| strays(under, windows))
        .collect();
    found.sort();
    returns
        .lists
        .keep_only(|scope| found.binary_search(scope).is_ok());
    let names = found
        .iter()
        .map(|scope| {
            scope
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    returns.strays_found(&names);
    for scope in &found {
        return_stray(scope, root, manager, slice, returns);
    }
}

/// Moves a scope that work in `slice` started, with no memory ceiling of
/// its own, back to the cgroup of what started it. One looked at and left
/// where it is isn't read again while it lists the same processes, as
/// src/left.rs says why and for how long.
fn return_stray(scope: &Path, root: &Path, manager: &str, slice: &str, returns: &mut Returns) {
    let name = scope.file_name().unwrap_or_default().to_string_lossy();
    // A scope that ended since it was listed has no file, and holds no process to send back.
    let listed = returns
        .lists
        .read(scope, || scope.join("cgroup.procs"))
        .unwrap_or_default();
    if returns.left.stands(&name, listed) {
        return;
    }
    let listed = listed.to_owned();
    let procs = sampled(&listed);
    if procs.is_empty() {
        return;
    }
    let back = if unlimited(|file| fs::read_to_string(scope.join(file)).ok()) {
        returns_to(&procs, |pid| cgroup_of(pid, manager), slice)
    } else {
        None
    };
    let Some(back) = back else {
        if left::settled(procs.iter().map(|proc| proc.start), uptime_ticks()) {
            returns.left.leave(&name, &listed);
        }
        return;
    };
    let pids: Vec<u32> = procs.iter().map(|proc| proc.pid).collect();
    let sent = send(&root.join(back.trim_start_matches('/')), &pids);
    let says = returned(
        &mut returns.strays,
        &name,
        &sent,
        |went| format!("Moved {name} ({went}) back to {back}, which started it."),
        |why| {
            format!(
                "Couldn't move {name} back to {back}, which started it, as {why}. It stays \
                 where it is, and isn't said again while it does."
            )
        },
    );
    if let Some(says) = says {
        eprintln!("{says}");
    }
}

/// Gives each session found under the jobs slice a scope of its own in
/// `--sessions`' slice, named by the first `--weigh` prefix, or moves it
/// into the one it has there already.
fn return_sessions(
    root: &Path,
    settings: &Settings,
    census: &mut census::Census,
    returns: &mut Returns,
) {
    let (Some(slice), Some(prefix)) = (&settings.sessions, settings.weigh.first()) else {
        return;
    };
    let jobs = settings.jobs.split('/').next().unwrap_or(&settings.jobs);
    // Without a clock every process reads as young, and is read.
    let now = uptime_ticks().unwrap_or(0);
    let procs = returns
        .in_jobs
        .look(&census.pids_under(&root.join(jobs)), now, |pid| {
            parse_stat(&kept::text(format!("/proc/{pid}/stat"))?)
        });
    let cmdline = |pid: u32| kept::bytes(format!("/proc/{pid}/cmdline"));
    let found = sessions::found(&procs, &settings.keep, cmdline);
    let names: HashSet<String> = found
        .iter()
        .map(|(id, _)| format!("{prefix}{id}.scope"))
        .collect();
    returns.sessions_found(&names);
    for (id, pids) in found {
        let name = format!("{prefix}{id}.scope");
        let scope = root.join(slice).join(&name);
        // A holder in jobs naming a session whose scope holds its holder
        // already is an agent's, which would be held as Joel's pi is.
        let there = samples(&scope)
            .into_iter()
            .filter_map(|proc| cmdline(proc.pid));
        if sessions::held_already(there, &id) {
            continue;
        }
        let made = Command::new("busctl")
            .args(sessions::scope_call(&name, slice, &pids))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success());
        let says = if made {
            returns.asked(
                &name,
                || {
                    format!(
                        "Asked systemd to give {name} ({} processes) its scope back in \
                         {slice}, from jobs.",
                        pids.len()
                    )
                },
                || {
                    format!(
                        "{name} is still in jobs after systemd was asked for its scope in \
                         {slice}, so some of it didn't go; systemd's journal of the scope says \
                         why. It's tried again each time, and isn't said again while it stays."
                    )
                },
            )
        } else if scope.join("cgroup.procs").exists() {
            returned(
                &mut returns.sessions,
                &name,
                &send(&scope, &pids),
                |went| format!("Gave {name} ({went}) its scope back in {slice}, from jobs."),
                |why| {
                    format!(
                        "Couldn't give {name} its scope back in {slice}, as {why}. It stays in \
                         jobs, and isn't said again while it does."
                    )
                },
            )
        } else {
            returns.unmade(&name)
        };
        if let Some(says) = says {
            eprintln!("{says}");
        }
    }
}

/// Follows niri's focus with `niri`, waking `watch` as it moves. Windows
/// are weighed and held as the marks' watch wakes, so niri's focus is
/// followed only beside it.
fn follow_focus(niri: Option<&Path>, watch: Option<&mut low::Watch>) -> Option<focus::Following> {
    match (niri, watch) {
        (Some(niri), Some(watch)) => {
            let waker = watch
                .waker()
                .map_err(|error| eprintln!("The focus can't wake the sorter: {error}"))
                .ok();
            Some(focus::Following::start(niri, waker))
        }
        (Some(_), None) => {
            eprintln!("--niri needs --background, so no window is held for focus.");
            None
        }
        _ => None,
    }
}

/// Weighs each quest's slice under each of the `bases` that isn't yet weighed as
/// its quest's priority says.
fn weigh_quests(weights: &mut quests::Weights, bases: &[String]) {
    let Some(look) = weights.look(bases) else {
        return;
    };
    // Said in the journal, so each move between tiers can be found later.
    for (quest, before, now) in look.moves {
        eprintln!("{quest} moved from the {before} tier to {now}.");
    }
    for (slice, weight) in look.unweighed {
        weigh(weights, &slice, weight);
    }
}

/// The quests' weights, ranked into tiers when both files are given.
fn weights_from(settings: &Settings) -> quests::Weights {
    let mut weights = quests::Weights::new(settings.quests.clone().unwrap_or_default());
    match (&settings.tiers, &settings.parents) {
        (Some(heads), Some(parents)) => {
            weights.rank_by(tiers::Tiers::new(heads.clone(), parents.clone()));
        }
        (None, None) => {}
        _ => eprintln!("--tiers needs --parents, and --parents --tiers, so no hypha is ranked."),
    }
    weights
}

/// What [`rank_for_memory`] looks over.
struct Looking<'a> {
    settings: &'a Settings,
    root: &'a Path,
    under: &'a [PathBuf],
    windows: &'a [String],
    weights: &'a quests::Weights,
}

/// Whether the kernel holds the slices asked, and whether a failure to
/// ask was said, apart from the sorter's other failures so one can't hide
/// another.
struct Quick {
    heard: bool,
    warned: bool,
}

/// Has Joel's `--quick-name` programs ask for a short slice, until the
/// kernel is found to hold none.
fn ask_quick(
    settings: &Settings,
    root: &Path,
    manager: &str,
    windows: &[String],
    census: &mut census::Census,
    quick: &mut Quick,
) {
    if !quick.heard {
        return;
    }
    for cgroup in &settings.quick {
        let asking = quick::Asking {
            quick: cgroup,
            pids: &census.pids_under(&root.join(cgroup)),
            manager,
            names: &settings.quick_names,
            windows,
        };
        quick.heard &= quick::ask(&asking, &mut quick.warned);
    }
    if !quick.heard {
        eprintln!("This kernel holds no slice a thread asks for, so none is asked again.");
    }
}

/// Puts each pi and each piece of work where it goes for the kernel's
/// OOM killer, by tier, keeping orchestrators' windows, and takes real
/// time from work.
fn rank_for_memory(
    looking: &Looking,
    census: &mut census::Census,
    ranks: &mut Ranks,
    warned: &mut bool,
) {
    let settings = looking.settings;
    if let Some(dir) = &settings.orchestrators {
        let ranking = Ranking {
            weights: looking.weights,
            order: &settings.tier_order,
        };
        keep_windows(looking.under, looking.windows, dir, &ranking, ranks);
    }
    let found: Vec<(PathBuf, Rc<[census::Found]>)> = settings
        .no_real_time
        .iter()
        .map(|cgroup| {
            let dir = looking.root.join(cgroup);
            let found = census.under(&dir);
            (dir, found)
        })
        .collect();
    let listing = found
        .iter()
        .map(|(dir, found)| (&**dir, by_cgroup(found).map(|(cgroup, _)| cgroup).collect()));
    let uses = &mut ranks.uses;
    let ran = ranks
        .ran
        .since(listing, real_time::SPARED, |cgroup| uses.of(cgroup));
    uses.keep_only(|cgroup| ranks.ran.holds(cgroup));
    for (dir, found) in &found {
        let pids: Vec<u32> = by_cgroup(found)
            .filter(|(cgroup, _)| ran.contains(cgroup))
            .flat_map(|(_, listed)| listed.iter().map(|(pid, _)| *pid))
            .collect();
        real_time::take(&pids, dir, warned);
    }
    let work: Vec<census::Found> = found
        .iter()
        .flat_map(|(_, found)| found.iter().cloned())
        .collect();
    ranks.raised.raise(
        Path::new("/proc"),
        &work,
        &settings.tier_order,
        &settings.by_quest,
        warned,
    );
}

/// What a walk `found`, a cgroup at a time with the processes it lists:
/// a walk says a cgroup's together, each sharing its path, so a thousand
/// processes are told apart by which path they hold, not by its letters.
fn by_cgroup(found: &[census::Found]) -> impl Iterator<Item = (&Path, &[census::Found])> {
    found
        .chunk_by(|one, next| Rc::ptr_eq(&one.1, &next.1))
        .map(|listed| (&*listed[0].1, listed))
}

/// Where each watched slice's terminals send their busy work, under the
/// account's cgroup, each said once and refused when it doesn't exist.
fn sends_from(root: &Path, settings: &Settings) -> Result<Vec<PathBuf>, String> {
    let places = settings.places();
    let sends: Vec<PathBuf> = places.iter().map(|(_, sends)| root.join(sends)).collect();
    if let Some(gone) = sends
        .iter()
        .find(|jobs| !jobs.join("cgroup.procs").exists())
    {
        return Err(format!("{} doesn't exist", gone.display()));
    }
    for (under, sends) in places {
        eprintln!(
            "Sorting busy work from {under} ({}*) into {sends}.",
            settings.homes.join("*, ")
        );
    }
    Ok(sends)
}

/// The reviver `settings` ask for, where they name a cgroup that
/// revives: one for that cgroup under the account's own at `root`,
/// which never asks the slices they name so. It is made here, apart
/// from `run`, which wants a user manager's cgroup to run at all, so
/// a case can hold that the names reach the reviver, and `lists`, by
/// which it counts idle cache.
fn reviver(root: &Path, settings: &Settings, lists: lists::Lists) -> Option<revive::Reviver> {
    let cgroup = settings.revive.as_ref()?;
    Some(revive::watching(&root.join(cgroup), &settings.revive_never).counting(lists))
}

/// The lists the kernel whose switch is the file at `switch` ranks pages
/// by, which say what a group counts of idle cache (src/lists.rs): read
/// as the sorter starts, for the reviver and the giver of ended work's
/// cache alike, with the line that names the count taken where
/// `settings` have either ask. Each of the two reads the switch again at
/// its looks (`lists::Followed`).
fn ranked_by(settings: &Settings, switch: &Path) -> (lists::Lists, Option<String>) {
    let (lists, line) = lists::Lists::read(switch);
    let asks = settings.revive.is_some() || settings.ceiling.is_some();
    (lists, asks.then_some(line))
}

/// Starts the sorter's two askers for idle cache under `root`, each
/// where `settings` have it: the reviver and the giver of ended work's
/// cache, both counting by `lists`, as read at the start, and by what
/// the kernel's switch reads at each of their looks after. The reviver
/// says the give-ups it meets by the settings' `--pain` (src/pain.rs).
fn ask_for_idle_cache(root: &Path, settings: &Settings, lists: lists::Lists) {
    let ranked = lists::Followed::from(Path::new(lists::SWITCH), lists);
    if let Some(reviver) = reviver(root, settings, lists) {
        let pain = pain::Pain::by(settings.pain.clone());
        revive::watch(reviver, lists, ranked.clone(), pain);
    }
    if let Some((held_down, _)) = &settings.ceiling {
        leftovers::watch(&root.join(held_down), lists, ranked);
    }
}

/// Splits each of the settings' `--split` cgroups, in the `account` given
/// as its manager's cgroup and its manager's name, into a scope for each
/// piece of work, by quest where its slice is one of those ranked so; each
/// cgroup keeps its holder in `holders`, in the settings' order.
fn split_each(
    settings: &Settings,
    account: (&Path, &str),
    (holders, reads): (&mut [Option<u32>], &mut Reads),
    weights: &mut quests::Weights,
    warned: &mut bool,
) {
    let (root, manager) = account;
    for (cgroup, holder) in settings.split.iter().zip(holders.iter_mut()) {
        let quest_slices = slice_and_unit(cgroup)
            .is_some_and(|(_, slice, _)| settings.by_quest.iter().any(|base| base == slice));
        let by_quest = quest_slices.then_some(&mut *weights);
        split(root, manager, cgroup, (holder, reads), by_quest, warned);
    }
    reads.forget_unread();
}

/// Begins the walk the rest of a pass reads, once what was split has
/// moved: the `door`'s cgroup under `root` first, whole, which answers
/// each cgroup under it that the pass asks of after (src/census.rs).
fn walk_anew(census: &mut census::Census, root: &Path, door: Option<&str>) {
    census.begin();
    if let Some(door) = door {
        census.under(&root.join(door));
    }
}

fn run(settings: &Settings) -> Result<(), String> {
    let own = fs::read_to_string("/proc/self/cgroup").map_err(|e| e.to_string())?;
    let manager = manager_of(&own).ok_or("not running under a user manager")?;
    let root = Path::new(CGROUPS).join(manager.trim_start_matches('/'));
    let under: Vec<PathBuf> = settings
        .under
        .iter()
        .map(|slice| root.join(slice))
        .collect();
    let slice = format!(
        "/{}",
        settings.jobs.split('/').next().unwrap_or(&settings.jobs)
    );
    let sends = sends_from(&root, settings)?;
    let (lists, counted) = ranked_by(settings, Path::new(lists::SWITCH));
    if let Some(line) = counted {
        eprintln!("{line}");
    }
    ask_for_idle_cache(&root, settings, lists);
    let tenders = hold_caches(&root, settings);
    let mut sorter = Sorter {
        last: uptime_ticks().unwrap_or(0),
        ..Sorter::default()
    };
    let mut warned = false;
    let mut quick = Quick {
        heard: true,
        warned: false,
    };
    let mut holders: Vec<Option<u32>> = vec![None; settings.split.len()];
    // What splitting reads each second of the units it splits, the same
    // three lists and the processes in them, kept open.
    let mut splitting = Reads::default();
    let mut weights = weights_from(settings);
    let mut pass: u32 = 0;
    let windows = settings.windows();
    let mut watch = settings.background.as_deref().and_then(watch_marks);
    let following = follow_focus(settings.niri.as_deref(), watch.as_mut());
    let mut ranks = Ranks {
        holding: left_held(following.as_ref(), &under, &windows, &settings.weigh),
        in_memory: left_in_memory(following.as_ref(), &under, &windows),
        keeping: left_kept(settings.orchestrators.is_some(), &under, &windows),
        ..Ranks::default()
    };
    let mut doorway = doorway_from(settings, &root);
    let mut census = census::Census::default();
    loop {
        match (&watch, &settings.background) {
            (Some(watch), Some(dir)) => {
                let windows = Windows {
                    under: &under,
                    prefixes: &windows,
                    dir,
                    weight: settings.low_weight,
                    focus: following.as_ref(),
                    hosts: settings.hosts.as_deref(),
                    conversations: settings
                        .conversations
                        .as_deref()
                        .zip(settings.slots.as_deref()),
                    pis: &settings.weigh,
                };
                rest(watch, settings.every, &windows, &mut ranks);
            }
            _ => thread::sleep(settings.every),
        }
        // A ceiling nobody moves is a program held in swap: ending here has
        // the unit lift every one listed and start the sorter again.
        cache::looked_at(&tenders, Instant::now())?;
        let now = uptime_ticks().ok_or("can't read /proc/uptime")?;
        let alive = sorter.sort(&under, &sends, now, settings);
        let returns = &mut sorter.returns;
        return_strays(&under, &windows, &root, &manager, &slice, returns);
        census.begin();
        if pass.is_multiple_of(sessions::EVERY) {
            return_sessions(&root, settings, &mut census, returns);
        }
        sorter.told.say(&under);
        // After the terminals' work is moved, so what moved is split too.
        weigh_quests(&mut weights, &settings.by_quest);
        let account = (root.as_path(), manager.as_str());
        let split = (holders.as_mut_slice(), &mut splitting);
        split_each(settings, account, split, &mut weights, &mut warned);
        walk_anew(&mut census, &root, settings.door.as_deref());
        if pass.is_multiple_of(real_time::EVERY) {
            let looking = Looking {
                settings,
                root: &root,
                under: &under,
                windows: &windows,
                weights: &weights,
            };
            rank_for_memory(&looking, &mut census, &mut ranks, &mut warned);
        }
        if pass.is_multiple_of(quick::EVERY) {
            ask_quick(settings, &root, &manager, &windows, &mut census, &mut quick);
        }
        let door = settings.door.as_deref();
        watch_door(&mut doorway, &root, door, &mut census, now);
        brake_for_calls(&mut doorway, &root);
        hold_on_battery(&mut doorway, &root);
        follow_room(&mut doorway, &root, settings);
        pass = pass.wrapping_add(1);
        sorter.finish(&alive, now);
    }
}

/// The door as `run` starts it: hearing calls here and on the person's
/// other machines, with the brake found where an earlier run left it
/// under `root`, the account's manager's cgroup.
fn doorway_from(settings: &Settings, root: &Path) -> Doorway {
    let mut doorway = Doorway::new(settings.calls.as_deref(), settings.test_call.as_deref());
    doorway.door = door::Door::told(settings.evaluators.clone());
    doorway.elsewhere = settings
        .calls_elsewhere
        .as_ref()
        .map(|(sockets, mycelium)| elsewhere::Elsewhere::follow(sockets, mycelium));
    doorway.shares = settings.brake;
    doorway.power = Some(power::Power::follow(Path::new(power::SUPPLIES)));
    doorway.brake = brake::Brake::found(
        |place| braked_cpu_max(place, root),
        brake::quotas(doorway.processors, settings.brake),
    );
    doorway
}

/// The door, and the calls it keeps more room through when it hears them.
struct Doorway {
    door: door::Door,
    calls: Option<calls::Calls>,
    /// The calls on the person's other machines, which brake builds and
    /// jobs here too, though the door keeps no room for them.
    elsewhere: Option<elsewhere::Elsewhere>,
    /// Where builds, jobs and agents stand braked for a call
    /// (src/brake.rs).
    brake: brake::Brake,
    /// The share of the processors a call holds each of them to, as a
    /// percentage.
    shares: [u64; brake::BRAKED.len()],
    /// How many processors those shares are of, asked once as the door
    /// is made: asking reads the sorter's own cgroup and the quota of
    /// each cgroup above it, nine files, which every look did to be told
    /// the same.
    processors: usize,
    /// Whether the machine runs on its battery, as a thread follows it
    /// (src/power.rs), and none in a door that follows nothing.
    power: Option<power::Power>,
    /// Where agents' work stands held for the battery (src/battery.rs).
    battery: battery::Hold,
    /// Where jobs' memory ceiling stands (src/ceiling.rs).
    ceiling: ceiling::Ceiling,
    /// Whether memory's pressure couldn't be read when last looked at, so
    /// the pace's stall gate going off is said once, not every look.
    unstalled: bool,
    /// Whether a spared slice's pressure couldn't be read when last looked
    /// at, so the ceiling held down for it is said once.
    unspared: bool,
    /// What of the ceiling's own reads couldn't be read when last looked
    /// at, so the ceiling standing still, or not rising, is said once.
    ceiling_read: CeilingRead,
    /// What was read of each process under the door at the last look
    /// (src/known.rs).
    known: known::Known,
    /// The command lines the door reads at every look, kept open.
    words: known::Words,
}

/// How the ceiling's own reads went at the last look.
#[derive(Clone, Copy, PartialEq)]
enum CeilingRead {
    /// Everything it needs was read.
    Whole,
    /// The machine's memory couldn't be, so the ceiling stands still.
    NoMemory,
    /// What its slice holds couldn't be, so the ceiling doesn't rise.
    NoHolding,
}

impl Doorway {
    /// A door that hears calls through `pw_dump`, when there's one, and
    /// the hourly test call through `test_call`.
    fn new(pw_dump: Option<&Path>, test_call: Option<&Path>) -> Doorway {
        Doorway {
            door: door::Door::default(),
            calls: pw_dump.map(|pw_dump| calls::Calls::follow(pw_dump, test_call)),
            elsewhere: None,
            brake: brake::Brake::default(),
            shares: brake::SHARES,
            processors: thread::available_parallelism().map_or(1, usize::from),
            power: None,
            battery: battery::Hold::default(),
            ceiling: ceiling::Ceiling::default(),
            unstalled: false,
            unspared: false,
            ceiling_read: CeilingRead::Whole,
            known: known::Known::default(),
            words: known::Words::default(),
        }
    }
}

/// Holds builds, jobs and agents each to its share of the processors
/// while a call is on here or the hourly test call is (src/calls.rs),
/// builds and jobs alone while one is on another of the person's machines
/// (src/elsewhere.rs), and once it ends gives each back the quota another
/// laid on it before the call or through it, or none, as src/brake.rs
/// says. A slice that couldn't be set is
/// tried again once it has waited, and one found let go mid-call is set
/// again; `account` is the account's manager's cgroup.
fn brake_for_calls(doorway: &mut Doorway, account: &Path) {
    let now = std::time::Instant::now();
    let (here, there) = calling(doorway, now);
    let testing = doorway.calls.as_ref().is_some_and(calls::Calls::testing);
    let wanted = brake::wanted(here, testing, there);
    let quotas = brake::quotas(doorway.processors, doorway.shares);
    let read = |place| braked_cpu_max(place, account);
    let lost = doorway.brake.check(read, wanted, quotas, now);
    let due = doorway.brake.due(wanted, now);
    for place in lost.iter().filter(|place| !due.contains(place)) {
        eprintln!(
            "Found {} let go again mid-call, so it's braked again once {} s have passed.",
            brake::BRAKED[*place].1,
            brake::AGAIN.as_secs()
        );
    }
    if due.is_empty() {
        return;
    }
    for place in due {
        let (manager, slice) = brake::BRAKED[place];
        let calling = wanted[place];
        let held = read(place);
        let stood = doorway
            .brake
            .stood(place, calling, quotas[place], held.as_deref());
        let quota = brake::quota_for(calling, quotas[place], stood);
        let set = Command::new("busctl")
            .args(brake::quota_call(manager, slice, quota))
            .stdout(Stdio::null())
            .output();
        match set {
            Ok(output) if output.status.success() => {
                doorway.brake.set(place, calling);
                if lost.contains(&place) {
                    eprintln!("Found {slice} let go mid-call, and braked it again.");
                }
                if let (false, Some(stood)) = (calling, stood) {
                    eprintln!(
                        "Put {slice} back to the quota another laid on it, before the call \
                         or through it: {stood} microseconds of processor time a second."
                    );
                }
            }
            // A failure is counted from when busctl gave up, as the ceiling's
            // is, so a set that timed out waits its whole time.
            Ok(output) => {
                doorway
                    .brake
                    .failed(place, calling, std::time::Instant::now());
                eprintln!(
                    "Couldn't set {slice}'s quota for a call: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                );
            }
            Err(error) => {
                doorway
                    .brake
                    .failed(place, calling, std::time::Instant::now());
                eprintln!("Couldn't run busctl to set {slice}'s quota for a call: {error}");
            }
        }
    }
    if doorway.brake.stands(wanted) {
        eprintln!("{}.", braked_for(wanted, here, there));
    }
}

/// Holds agents' work, jobs-work.slice, to one processor while the
/// machine runs on its battery, and at the charger gives it back the
/// quota another laid on it, or none, as src/battery.rs says; `account`
/// is the account's manager's cgroup. A set that failed, and a hold
/// found let go, wait before the next.
fn hold_on_battery(doorway: &mut Doorway, account: &Path) {
    let on_battery = doorway.power.as_ref().is_some_and(power::Power::on_battery);
    let (manager, slice) = battery::HELD;
    // A slice not made yet has no cpu.max, and is held once it has.
    let cpu_max = fs::read_to_string(account.join("jobs.slice").join(slice).join("cpu.max")).ok();
    let now = std::time::Instant::now();
    let Some(quota) = doorway.battery.step(on_battery, cpu_max.as_deref(), now) else {
        return;
    };
    let set = Command::new("busctl")
        .args(brake::quota_call(manager, slice, quota))
        .stdout(Stdio::null())
        .output();
    // Counted from when busctl gave up, as the brake's sets are.
    let now = std::time::Instant::now();
    match set {
        Ok(output) if output.status.success() => eprintln!("{}.", doorway.battery.set(now)),
        Ok(output) => {
            doorway.battery.failed(now);
            eprintln!(
                "Couldn't set {slice}'s quota for the battery: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
        Err(error) => {
            doorway.battery.failed(now);
            eprintln!("Couldn't run busctl to set {slice}'s quota for the battery: {error}");
        }
    }
}

/// The slices of brake.rs's `BRAKED` as the journal names them, by their
/// places there, in the order it says them.
const NAMED: [(usize, &str); brake::BRAKED.len()] = [(1, "builds"), (0, "jobs"), (2, "agents")];

/// The slices `wanted` names, as a sentence lists them.
fn listed(wanted: [bool; brake::BRAKED.len()]) -> String {
    let names: Vec<&str> = NAMED
        .iter()
        .filter(|(place, _)| wanted[*place])
        .map(|(_, name)| *name)
        .collect();
    match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        Some((last, _)) => (*last).to_owned(),
        None => String::new(),
    }
}

/// What the journal says of the brake as it comes to stand: the slices
/// it holds, read from `wanted`, what was set, so the line names no
/// slice left free, and why, a call `here`, one `there` on another
/// machine, or neither, which is the hourly test call, so its brake is
/// never read as one of Joel's calls.
fn braked_for(wanted: [bool; brake::BRAKED.len()], here: bool, there: bool) -> String {
    if !wanted.contains(&true) {
        let all = listed([true; brake::BRAKED.len()]);
        return format!("Let go of {all}, no call on");
    }
    let why = if here {
        "a call on"
    } else if there {
        "a call on another machine"
    } else {
        "the hourly test call on"
    };
    format!("Braked {}, {why}", listed(wanted))
}

/// Whether a call is on `now`, here and on another of the person's
/// machines.
fn calling(doorway: &mut Doorway, now: std::time::Instant) -> (bool, bool) {
    let here = doorway.calls.as_mut().is_some_and(|calls| calls.on(now));
    let there = doorway
        .elsewhere
        .as_ref()
        .is_some_and(|elsewhere| elsewhere.on(now));
    (here, there)
}

/// Lifts the `--ceiling` slice's memory ceiling while the `--spare` slices
/// don't wait on memory, and brings it back once one does, as
/// src/ceiling.rs says; `account` is the account's manager's cgroup.
fn follow_room(doorway: &mut Doorway, account: &Path, settings: &Settings) {
    let Some((slice, percent)) = &settings.ceiling else {
        return;
    };
    let meminfo = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let room = match room(account, slice, &settings.spare, &meminfo) {
        Ok(room) => room,
        Err(unread) => {
            if doorway.ceiling_read != CeilingRead::NoMemory {
                eprintln!("Can't read {unread}, so {slice}'s memory ceiling stands where it is.");
            }
            doorway.ceiling_read = CeilingRead::NoMemory;
            return;
        }
    };
    if !room.unread.is_empty() && !doorway.unspared {
        eprintln!(
            "Can't read how long {} waited on memory, so {slice}'s ceiling comes back to what \
             it declares and doesn't rise.",
            room.unread.join(", ")
        );
    }
    doorway.unspared = !room.unread.is_empty();
    let read = if room.current.is_none() {
        CeilingRead::NoHolding
    } else {
        CeilingRead::Whole
    };
    if read == CeilingRead::NoHolding && doorway.ceiling_read != read {
        eprintln!("Can't read what {slice} holds, so its ceiling doesn't rise, but can fall.");
    }
    doorway.ceiling_read = read;
    let now = std::time::Instant::now();
    let (here, there) = calling(doorway, now);
    let look = ceiling::Look {
        total: room.total,
        available: room.available,
        // What can't be read counts as holding nothing, which never fills
        // the ceiling, so it doesn't rise on it; a fall needs none of it.
        current: room.current.unwrap_or(0),
        waiting: room.waiting(),
        calling: here || there,
        high: room.high,
    };
    let least = ceiling::least(room.total, *percent);
    let Some((high, why)) = doorway.ceiling.wanted(&look, least, now) else {
        return;
    };
    // Which slice waited, since one waiting on its own ceiling holds jobs
    // down as surely as one jobs crowds, and which couldn't be read, since
    // that brings it down too though nothing may be waiting.
    let why = match why {
        ceiling::Why::Waiting => fell_for(&room.waited, &room.unread),
        why => why.said().to_owned(),
    };
    let set = Command::new("busctl")
        .args(ceiling::high_call(slice, high))
        .stdout(Stdio::null())
        .output();
    match set {
        Ok(output) if output.status.success() => {
            doorway.ceiling.set(high);
            eprintln!("Set {slice}'s memory ceiling to {} MiB, {why}.", high >> 20);
        }
        // A failure is counted from when busctl gave up, not from the look,
        // so a set that timed out waits its whole time before it's tried
        // again rather than none of it.
        Ok(output) => {
            doorway.ceiling.failed(std::time::Instant::now());
            eprintln!(
                "Couldn't set {slice}'s memory ceiling: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
        Err(error) => {
            doorway.ceiling.failed(std::time::Instant::now());
            eprintln!("Couldn't run busctl to set {slice}'s memory ceiling: {error}");
        }
    }
}

/// What a look at the ceiling's slice found, less whether a call is on.
#[derive(Debug, PartialEq)]
struct Room {
    /// The machine's memory.
    total: u64,
    /// The memory available, as the kernel counts it.
    available: u64,
    /// What the slice holds now, when it can be read.
    current: Option<u64>,
    /// The slice's ceiling as its `memory.high` reads, when it can be read.
    high: Option<u64>,
    /// The spared slices that waited on memory past `ceiling::WAITING`.
    waited: Vec<String>,
    /// The spared slices whose wait couldn't be read, which count as
    /// waiting, so the ceiling never rises on what it can't see.
    unread: Vec<String>,
}

impl Room {
    /// Whether a spared slice waited, or may have: one whose wait couldn't
    /// be read counts, so the ceiling never rises on what it can't see.
    fn waiting(&self) -> bool {
        !self.waited.is_empty() || !self.unread.is_empty()
    }
}

/// What a look at `slice` and the `spare` slices under the account's
/// cgroup `account` finds, `meminfo` being /proc/meminfo, or that the
/// machine's memory couldn't be read. A spared slice with
/// no cgroup holds nothing, since systemd makes a slice's cgroup only
/// while something runs in it, so it has nothing to wait for.
fn room(account: &Path, slice: &str, spare: &[String], meminfo: &str) -> Result<Room, String> {
    let (Some(total), Some(available)) = (door::total(meminfo), door::available(meminfo)) else {
        return Err("the machine's memory".to_owned());
    };
    let current = fs::read_to_string(account.join(slice).join("memory.current"))
        .ok()
        .and_then(|text| text.trim().parse().ok());
    let high = fs::read_to_string(account.join(slice).join("memory.high"))
        .ok()
        .as_deref()
        .and_then(ceiling::high);
    let mut room = Room {
        total,
        available,
        current,
        high,
        waited: Vec::new(),
        unread: Vec::new(),
    };
    for spared in spare {
        // The cgroup is looked for only once its wait can't be read, so one
        // that goes between the two is taken as gone rather than unread.
        let cgroup = account.join(spared);
        let pressure = fs::read_to_string(cgroup.join("memory.pressure"));
        if pressure.is_err()
            && fs::metadata(&cgroup).is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
        {
            continue;
        }
        match pressure.ok().as_deref().and_then(ceiling::waited) {
            Some(waited) if waited < ceiling::WAITING => {}
            Some(_) => room.waited.push(spared.clone()),
            None => room.unread.push(spared.clone()),
        }
    }
    Ok(room)
}

/// Why the ceiling fell for spared slices: those that `waited` on memory,
/// and those whose wait was `unread`.
fn fell_for(waited: &[String], unread: &[String]) -> String {
    let waiting =
        (!waited.is_empty()).then(|| format!("{} waiting on memory", waited.join(" and ")));
    let unknown = (!unread.is_empty()).then(|| format!("no wait read for {}", unread.join(" or ")));
    match (waiting, unknown) {
        (Some(waiting), Some(unknown)) => format!("{waiting}, and {unknown}"),
        (Some(said), None) | (None, Some(said)) => said,
        (None, None) => ceiling::Why::Waiting.said().to_owned(),
    }
}

/// What the cpu.max of the slice at `place` in brake.rs's `BRAKED` reads,
/// `account` being the account's manager's cgroup.
fn braked_cpu_max(place: usize, account: &Path) -> Option<String> {
    fs::read_to_string(brake::cgroup(place, Path::new(CGROUPS), account).join("cpu.max")).ok()
}

/// Ranks new heavy starts under `cgroup` in `root` behind other work, when
/// there's a door, while memory is short, and holds them while it's
/// shorter still or a call is on, as src/door.rs says, `uptime` ticks since
/// boot.
fn watch_door(
    doorway: &mut Doorway,
    root: &Path,
    cgroup: Option<&str>,
    census: &mut census::Census,
    uptime: u64,
) {
    let Some(cgroup) = cgroup.map(|cgroup| root.join(cgroup)) else {
        return;
    };
    let meminfo = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let (Some(total), Some(free)) = (door::total(&meminfo), door::available(&meminfo)) else {
        return;
    };
    let now = std::time::Instant::now();
    let stalled = door::stalled(&fs::read_to_string("/proc/pressure/memory").unwrap_or_default());
    if stalled.is_none() && !doorway.unstalled {
        eprintln!(
            "Can't read memory's pressure from /proc/pressure/memory, so paced starts aren't \
             held for a stall."
        );
    }
    doorway.unstalled = stalled.is_none();
    let machine = door::Machine {
        total,
        free,
        calling: doorway.calls.as_mut().is_some_and(|calls| calls.on(now)),
        stalled: stalled.unwrap_or(0.0),
    };
    let words = &mut doorway.words;
    let read = doorway.known.look(
        census.under(&cgroup).iter().cloned(),
        uptime,
        doorway.door.evaluators(),
        |pid| Some(parse_stat(&kept::text(format!("/proc/{pid}/stat"))?)?.start),
        |pid| words.of(Path::new("/proc"), pid),
    );
    words.keep_read_again(&read, uptime);
    // A table that can't be read names no lock waited on, so a held start
    // waits for its room as any other does.
    let locks = || fs::read_to_string("/proc/locks").unwrap_or_default();
    let blocking = doorway.door.blocking(locks);
    let coming: Vec<door::Coming> = read
        .iter()
        .map(|seen| {
            let known::Seen {
                pid,
                start,
                words,
                scope,
                heavy,
            } = seen;
            let heavy = *heavy;
            door::Coming {
                pid: *pid,
                start: *start,
                // Only heavy work's words are weighed again, and none
                // read as no work at all.
                words: if heavy {
                    words.split_whitespace().collect()
                } else {
                    Vec::new()
                },
                scope,
                // Only heavy work is weighed by what its scope holds, and
                // asked whether it lands a switch.
                memory: if heavy { door::memory(scope) } else { 0 },
                first: heavy
                    && fs::read(format!("/proc/{pid}/environ"))
                        .is_ok_and(|environ| door::marked_first(&environ)),
                frozen: heavy
                    && fs::read(scope.join("cgroup.freeze"))
                        .is_ok_and(|state| state.starts_with(b"1")),
                blocking: blocking.contains(pid),
            }
        })
        .collect();
    for done in doorway.door.look(&coming, machine, now, uptime, door::act) {
        match done {
            door::Done::Held(pid) => {
                door::tell(pid, machine);
                let call = if machine.calling { ", a call on" } else { "" };
                eprintln!("Held {pid} at the door, with {free} bytes available{call}.");
            }
            door::Done::Paced(pid) => {
                door::tell_paced(pid);
                eprintln!(
                    "Held {pid} at the door for its turn, with starts paced and memory full {}% \
                     over a minute.",
                    machine.stalled
                );
            }
            door::Done::LetIn(pid) => eprintln!("Let {pid} in."),
            door::Done::Unranked(pid) => eprintln!(
                "Let {pid} in unranked, as its rank couldn't be set, so the rest that waited as \
                 long come in one each {} s.",
                door::SPACED.as_secs()
            ),
            door::Done::Lifted(scope) => eprintln!(
                "Lifted the memory cap on {}, as it has ramped with room and no call on.",
                scope.display()
            ),
            door::Done::Ranked(pid, high) => eprintln!(
                "Let {pid} in behind other work, its memory held under {high} bytes, with \
                 {free} bytes available."
            ),
        }
    }
}

fn main() -> ExitCode {
    terminal_kit::main(
        &cli::help(),
        env!("CARGO_PKG_VERSION"),
        |context| match context.args.split_first() {
            Some((first, rest)) if first == "probe" => {
                let beat =
                    probe::every(rest).map_err(|why| cli::wrongly("jobs-sorter probe", why))?;
                probe::run(beat)
            }
            Some((first, rest)) if first == "swap-in" => {
                eprintln!("{}", swap_in::main(rest)?);
                Ok(())
            }
            Some((first, rest)) if first == "lift-cache-ceilings" => {
                let [cgroup, folder] = rest else {
                    return Err(cli::wrongly(
                        "jobs-sorter lift-cache-ceilings",
                        "jobs-sorter lift-cache-ceilings takes the cgroup the pieces of work are \
                         under and the folder the sorter lists their ceilings in",
                    ));
                };
                lift_cache_ceilings(cgroup, folder)
            }
            _ => {
                let settings = settings(context.args.iter().cloned())?;
                run(&settings).map_err(|why| {
                    Failure::new(Exit::Failed, "jobs-sorter couldn't sort the cgroups").because(why)
                })
            }
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kernels_clock_says_how_long_the_machine_has_been_up_as_its_file_does() {
        let file = fs::read_to_string("/proc/uptime").unwrap();
        let seconds: f64 = file.split_whitespace().next().unwrap().parse().unwrap();
        let asked = uptime_ticks().unwrap();
        let apart = asked.abs_diff(seconds.round().to_string().parse::<u64>().unwrap() * 100);
        assert!(apart < 300, "{asked} ticks asked, {seconds} s read");
    }

    #[test]
    fn a_look_at_the_room_counts_a_wait_unread_as_waiting_and_an_empty_slice_as_none() {
        let account = std::env::temp_dir().join(format!("room-{}", std::process::id()));
        let meminfo = "MemTotal:       65000000 kB\nMemAvailable:   30000000 kB\n";
        let spare = ["app.slice", "session.slice", "agents.slice", "idle.slice"].map(str::to_owned);
        let pressure = |avg10: &str| {
            format!(
                "some avg10={avg10} avg60=0.00 avg300=0.00 total=1\n\
                 full avg10=0.00 avg60=0.00 avg300=0.00 total=0\n"
            )
        };
        let _ = fs::remove_dir_all(&account);
        assert_eq!(
            room(&account, "jobs.slice", &spare, meminfo),
            Ok(Room {
                total: 65_000_000 * 1024,
                available: 30_000_000 * 1024,
                current: None,
                high: None,
                waited: Vec::new(),
                unread: Vec::new(),
            }),
            "a slice that can't be read kept the ceiling from falling, or was counted"
        );
        assert_eq!(
            room(&account, "jobs.slice", &spare, ""),
            Err("the machine's memory".to_owned())
        );
        let jobs = account.join("jobs.slice");
        fs::create_dir_all(&jobs).unwrap();
        fs::write(jobs.join("memory.current"), "17088724992\n").unwrap();
        fs::write(jobs.join("memory.high"), "17393516544\n").unwrap();
        for (spared, wait) in [
            ("app.slice", Some("0.10")),
            ("session.slice", Some("0.09")),
            ("agents.slice", None),
        ] {
            fs::create_dir_all(account.join(spared)).unwrap();
            if let Some(avg10) = wait {
                fs::write(
                    account.join(spared).join("memory.pressure"),
                    pressure(avg10),
                )
                .unwrap();
            }
        }
        let looked = room(&account, "jobs.slice", &spare, meminfo);
        let _ = fs::remove_dir_all(&account);
        assert_eq!(
            looked,
            Ok(Room {
                total: 65_000_000 * 1024,
                available: 30_000_000 * 1024,
                current: Some(17_088_724_992),
                high: Some(17_393_516_544),
                // A tenth of a percent is waiting; idle.slice has no cgroup.
                waited: vec!["app.slice".to_owned()],
                unread: vec!["agents.slice".to_owned()],
            }),
            "a spared slice's wait was misread, or an empty slice counted as waiting"
        );
        let unread_alone = Room {
            waited: Vec::new(),
            ..looked.unwrap()
        };
        assert!(
            unread_alone.waiting(),
            "a spared slice whose wait couldn't be read didn't hold the ceiling down"
        );
        assert!(
            !Room {
                unread: Vec::new(),
                ..unread_alone
            }
            .waiting(),
            "a room with nothing waiting held the ceiling down"
        );
    }

    /// The windows `under` these slices by their scopes' and their pis'
    /// `prefixes`, on a machine whose hosts run conversations with their
    /// `slots`, the marks in `dir` and no focus followed.
    fn hosted<'a>(
        under: &'a [PathBuf],
        prefixes: (&'a [String], &'a [String]),
        dir: &'a Path,
        slots: &'a Path,
    ) -> Windows<'a> {
        Windows {
            under,
            prefixes: prefixes.0,
            dir,
            weight: 100,
            focus: None,
            hosts: Some("pi-host-"),
            conversations: Some(("pi-conversation-", slots)),
            pis: prefixes.1,
        }
    }

    #[test]
    fn viewers_join_in_the_order_their_windows_are_held_and_only_a_session_no_slot_holds_is_found()
    {
        let root = std::env::temp_dir().join(format!("viewers-{}", std::process::id()));
        let slice = root.join("agents.slice");
        for scope in [
            "kitty-1-1.scope",
            "kitty-1-2.scope",
            "kitty-1-3.scope",
            "kitty-1-4.scope",
            "kitty-1-5.scope",
            "mycelium-pi-x.scope",
        ] {
            fs::create_dir_all(slice.join(scope)).unwrap();
        }
        let slots = root.join("slots");
        let host = slots.join("a.d");
        fs::create_dir_all(&host).unwrap();
        // s1 runs in its slot's unit; s7's slot outlives its unit, parked or starting.
        fs::write(host.join("s1.json"), r#"{"session": {"sessionId": "s1"}}"#).unwrap();
        fs::write(host.join("s9.json"), r#"{"session": {"sessionId": "s7"}}"#).unwrap();
        let attach = |host: &str, session: &str| {
            ["mycelium", "attach", "--host", host, "--session", session]
                .map(str::to_owned)
                .to_vec()
        };
        // A pi's scope holds its agents' commands, which may spell themselves as a viewer.
        let cmdlines = |scope: &Path| match scope.file_name().and_then(|name| name.to_str()) {
            Some("kitty-1-1.scope") => vec![attach("a", "s2")],
            Some("kitty-1-2.scope") => vec![attach("c", "s3")],
            Some("kitty-1-3.scope") => vec![attach("b", "s4")],
            Some("kitty-1-4.scope") => vec![attach("a", "s1"), attach("a", "s7")],
            // A second window on s2, and a session spelled to start a journal line.
            Some("kitty-1-5.scope") => vec![attach("a", "s2"), attach("a", "x\nRanked")],
            // No slot holds s5 and a runs conversations apart, so only being a pi's keeps it out.
            Some("mycelium-pi-x.scope") => vec![attach("a", "s5")],
            _ => Vec::new(),
        };
        let units: Vec<PathBuf> = [
            "pi-host-a.service",
            "pi-host-b.service",
            "pi-host-c.service",
            "pi-host-d.service",
            "pi-conversation-a@s1.service",
        ]
        .map(|unit| slice.join(unit))
        .to_vec();
        let under = [slice.clone()];
        let prefixes = ["kitty-", "mycelium-pi-"].map(str::to_owned);
        let pis = ["mycelium-pi-".to_owned()];
        let windows = hosted(&under, (&prefixes, &pis), &root, &slots);
        // Neither the scopes' names nor the order they were made in, so only `held` gives it.
        let held = [
            "kitty-1-2.scope",
            "mycelium-pi-x.scope",
            "kitty-1-1.scope",
            "kitty-1-3.scope",
        ]
        .map(str::to_owned);
        let joined = viewers_and_shown(&windows, "pi-host-", &held, &units, &cmdlines);
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(
            joined.viewers,
            [
                "pi-host-c.service",
                "pi-host-a.service",
                "pi-host-b.service"
            ],
            "the held windows' viewers join in the order they're held, the pi's scope passed over"
        );
        assert!(
            joined
                .shown
                .contains(&"pi-conversation-a@s1.service".to_owned()),
            "a viewer of a conversation in its slot's unit shows that unit, got {:?}",
            joined.shown
        );
        assert_eq!(
            joined.unslotted,
            [
                ("a".to_owned(), "s2".to_owned()),
                ("a".to_owned(), "x\\nRanked".to_owned())
            ],
            "only sessions no slot holds are found, s2 once for its two windows, and a session's \
             newline can't start a journal line; s1 runs in its unit, s7's slot holds it, and \
             s5's viewer is a pi's own agent"
        );
    }

    #[test]
    fn what_runs_in_the_windows_and_hosts_changes_as_a_process_or_a_unit_comes() {
        let root = std::env::temp_dir().join(format!("running-{}", std::process::id()));
        let slice = root.join("agents.slice");
        let units = [
            "kitty-1-1.scope",
            "mycelium-pi-x.scope",
            "pi-host-a.service",
            "pi-conversation-a@s1.service",
            "work-9-9.scope",
        ];
        for unit in units {
            fs::create_dir_all(slice.join(unit)).unwrap();
            fs::write(slice.join(unit).join("cgroup.procs"), "7\n").unwrap();
        }
        let under = [slice.clone()];
        let prefixes = ["kitty-".to_owned()];
        let pis = ["mycelium-pi-".to_owned()];
        let windows = hosted(&under, (&prefixes, &pis), &root, &root);
        let mut lists = kept::Kept::default();
        let mut running_in = || running_in(&windows, &mut lists);
        let before = running_in();
        assert_eq!(before, running_in(), "the same while nothing moves");
        fs::write(slice.join("work-9-9.scope/cgroup.procs"), "7\n8\n").unwrap();
        assert_eq!(before, running_in(), "work's scope is none of them");
        let mut seen = vec![before];
        for unit in &units[..4] {
            fs::write(slice.join(unit).join("cgroup.procs"), "7\n8\n").unwrap();
            let now = running_in();
            assert!(!seen.contains(&now), "a process started in {unit}");
            seen.push(now);
        }
        fs::create_dir_all(slice.join("pi-host-b.service")).unwrap();
        let now = running_in();
        fs::remove_dir_all(&root).unwrap();
        assert!(!seen.contains(&now), "a host's unit came, empty as yet");
    }

    #[test]
    fn a_said_session_is_cut_to_its_most_once_escaped_and_never_inside_an_escape() {
        let session = "\n".repeat(SAID_MOST);
        let words = ["mycelium", "attach", "--host", "a", "--session", &session]
            .map(str::to_owned)
            .to_vec();
        let names: HashSet<&str> = ["pi-conversation-a@s1.service"].into_iter().collect();
        let slots = std::env::temp_dir().join(format!("no-slots-{}", std::process::id()));
        let conversations = Some(("pi-conversation-", slots.as_path()));
        let (_, said) = unslotted_session(&words, "pi-host-a.service", conversations, &names)
            .expect("no slot holds the session");
        assert_eq!(
            said,
            "\\n".repeat(SAID_MOST / 2),
            "the journal gets at most {SAID_MOST} characters, in whole escapes"
        );
    }

    #[test]
    fn an_unslotted_session_is_said_only_once_it_has_stayed_so_for_a_while() {
        let x = ("a".to_owned(), "x".to_owned());
        let mut unslotted = Unslotted::default();
        let start = std::time::Instant::now();
        let at = |millis| start + std::time::Duration::from_millis(millis);
        let looks: Vec<_> = [0, 1, 2, 4_999, 5_000, 6_000]
            .into_iter()
            .map(|millis| unslotted.look(vec![x.clone()], at(millis)))
            .collect();
        let none = (vec![], vec![]);
        assert_eq!(
            looks,
            [
                none.clone(),
                none.clone(),
                none.clone(),
                none.clone(),
                (vec![x.clone()], vec![]),
                none,
            ],
            "looks milliseconds apart, as a burst of marks makes them, could all fall in one \
             rewrite of a slot, so a session is said only once every look has found it for \
             {UNSLOTTED_FOR:?}"
        );
    }

    #[test]
    fn an_unslotted_session_is_said_once_and_again_when_it_clears() {
        let x = ("a".to_owned(), "x".to_owned());
        let y = ("a".to_owned(), "y".to_owned());
        let mut unslotted = Unslotted::default();
        let start = std::time::Instant::now();
        let mut look = 0;
        let looks: Vec<_> = [
            vec![x.clone()],
            vec![x.clone(), y.clone()],
            vec![x.clone()],
            vec![],
            vec![x.clone()],
            vec![x.clone()],
        ]
        .into_iter()
        .map(|now| {
            look += 1;
            unslotted.look(now, start + UNSLOTTED_FOR * look)
        })
        .collect();
        let none = (vec![], vec![]);
        assert_eq!(
            looks,
            [
                none.clone(),
                (vec![x.clone()], vec![]),
                none.clone(),
                (vec![], vec![x.clone()]),
                none,
                (vec![x.clone()], vec![]),
            ],
            "a session found by looks spanning {UNSLOTTED_FOR:?} is said once, said cleared \
             when it goes, and said again when it comes back; y, for one look, is never said"
        );
    }

    /// A runtime control folder under the temporary folder named for `name`, holding each of
    /// `units`' folders with the six files systemd writes for the sorter's settings, and
    /// the sorter's mark.
    fn control_with(name: &str, units: &[&str]) -> PathBuf {
        let control = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&control);
        for unit in units {
            let folder = control.join(format!("{unit}.d"));
            fs::create_dir_all(&folder).expect("a unit's folder");
            for file in [
                "50-CPUWeight.conf",
                "50-MemoryLow.conf",
                "50-MemoryZSwapWriteback.conf",
                "50-ManagedOOMPreference.conf",
                "50-MemoryMin.conf",
                "50-IOWeight.conf",
            ] {
                fs::write(folder.join(file), "[Service]\n").expect("a setting's file");
            }
            own::mark(&control, unit).expect("the sorter's mark");
        }
        control
    }

    #[test]
    fn a_sweep_asks_once_after_the_units_not_running_and_again_after_those_still_stopping() {
        let unit = |name: &str| format!("pi-conversation-w@{name}.service");
        let control = control_with(
            "sweep-asks-once",
            &[
                &unit("runs"),
                &unit("gone"),
                &unit("stopping"),
                &unit("failed"),
                &unit("old"),
            ],
        );
        let mut hosts = hosts::Hosts::default();
        let rank = hosts::wanted(&own::Own::default(), hosts::Signs::default(), 10);
        for name in ["runs", "gone", "stopping", "failed"] {
            hosts.done(&unit(name), rank.clone(), 0);
        }
        let seen = [unit("runs")];
        let mut asked: Vec<Vec<String>> = Vec::new();
        let mut states = HashMap::from([
            (unit("gone"), "inactive"),
            (unit("stopping"), "deactivating"),
            (unit("failed"), "failed"),
            (unit("old"), "inactive"),
        ]);
        let look = |hosts: &mut hosts::Hosts,
                    states: &HashMap<String, &str>,
                    asked: &mut Vec<Vec<String>>| {
            let ask = |units: &[String]| {
                asked.push(units.to_vec());
                let lines: Vec<&str> = units
                    .iter()
                    .map(|unit| *states.get(unit).unwrap_or(&"active"))
                    .collect();
                Ok(lines.join("\n"))
            };
            let prefixes = ["pi-conversation-", "pi-host-"];
            sweep(
                Some(&control),
                &prefixes,
                &seen,
                hosts,
                std::time::Instant::now(),
                ask,
            );
            // As `rank_hosts` does after it.
            hosts.keep_only(&seen);
        };
        look(&mut hosts, &states, &mut asked);
        let there = |name: &str| control.join(format!("{}.d", unit(name))).exists();
        assert_eq!(
            asked,
            [[unit("failed"), unit("gone"), unit("old"), unit("stopping")]],
            "one call asks after every unit with the sorter's settings that isn't seen running"
        );
        assert_eq!(
            ["runs", "gone", "stopping", "failed", "old"].map(there),
            [true, false, true, true, false],
            "only the stopped units' settings go: a failed one's stay for systemd, which keeps \
             it loaded"
        );
        assert!(
            hosts.changed(&unit("gone"), &rank) && !hosts.changed(&unit("runs"), &rank),
            "a unit whose settings went is forgotten, so its return is ranked afresh"
        );
        states.insert(unit("stopping"), "inactive");
        look(&mut hosts, &states, &mut asked);
        assert_eq!(
            asked[1..],
            [[unit("stopping")]],
            "a unit that left still stopping is asked after again, alone"
        );
        assert!(!there("stopping"), "and once stopped its settings go");
        look(&mut hosts, &states, &mut asked);
        assert_eq!(
            asked.len(),
            2,
            "with none left to ask after, nothing is asked"
        );
        let _ = fs::remove_dir_all(&control);
    }

    #[test]
    fn a_unit_not_yet_stopped_when_first_asked_is_asked_again_until_it_is() {
        // A unit still stopping when the sorter starts, or failed and kept loaded until it's
        // reset, isn't one the sorter ranked, so nothing else would ever ask after it again.
        for first in ["deactivating\n", "failed\n"] {
            let gone = "pi-host-work-gone.service".to_owned();
            let control = control_with("sweep-not-yet-stopped", &[&gone]);
            let mut hosts = hosts::Hosts::default();
            let start = std::time::Instant::now();
            let again = own::ASK_AGAIN_AFTER;
            let mut asks = 0;
            let looks = [
                (Duration::ZERO, first, true),
                (again / 2, "inactive\n", false),
                (again, first, true),
                (again * 2, "inactive\n", true),
                (again * 3, "inactive\n", false),
            ];
            for (after, answer, asked) in looks {
                let before = asks;
                let ask = |_: &[String]| {
                    asks += 1;
                    Ok(answer.to_owned())
                };
                sweep(
                    Some(&control),
                    &["pi-host-"],
                    &[],
                    &mut hosts,
                    start + after,
                    ask,
                );
                assert_eq!(
                    asks > before,
                    asked,
                    "asked at {after:?} after a first look that found it {first:?}"
                );
            }
            let left = control.join(format!("{gone}.d")).exists();
            let _ = fs::remove_dir_all(&control);
            assert!(
                !left,
                "its settings went once it stopped, after a first look found it {first:?}"
            );
        }
    }

    #[test]
    fn a_sweep_that_cant_ask_says_so_once_and_is_tried_again() {
        let gone = "pi-host-work-gone.service".to_owned();
        let control = control_with("sweep-cant-ask", &[&gone]);
        let mut hosts = hosts::Hosts::default();
        let start = std::time::Instant::now();
        let mut asks = 0;
        // Each look: how long after the first it comes, what systemctl says, and whether it's
        // asked at all: after a failed ask, not again until ASK_AGAIN_AFTER has passed.
        let again = own::ASK_AGAIN_AFTER;
        let looks = [
            (Duration::ZERO, Err("no bus".to_owned()), true),
            (again / 2, Ok("inactive\n".to_owned()), false),
            (again, Ok(String::new()), true),
            (again * 2, Ok("inactive\n".to_owned()), true),
        ];
        for (after, answer, asked) in looks {
            let before = asks;
            let ask = |_: &[String]| {
                asks += 1;
                answer.clone()
            };
            let swept = hosts.sweep.done;
            let said = hosts.sweep.failed;
            sweep(
                Some(&control),
                &["pi-host-"],
                &[],
                &mut hosts,
                start + after,
                ask,
            );
            assert_eq!(
                asks > before,
                asked,
                "asked at {after:?} after a first look whose ask failed"
            );
            assert!(
                swept
                    || hosts.sweep.done
                        == (asked && answer.as_deref().is_ok_and(|answer| !answer.is_empty())),
                "a sweep counts as done only once systemctl answers for every unit: {answer:?}"
            );
            assert!(
                !said || hosts.sweep.failed || hosts.sweep.done,
                "a failure said stays said until an ask works, so it's said once: {answer:?}"
            );
        }
        assert_eq!(
            asks, 3,
            "a sweep that couldn't ask is tried again, held off a while"
        );
        assert!(
            !hosts.sweep.failed,
            "and the failure is said again once one works"
        );
        assert!(
            !control.join(format!("{gone}.d")).exists(),
            "the settings went once it could ask"
        );
        let _ = fs::remove_dir_all(&control);
    }

    #[test]
    fn only_units_in_agents_slice_take_a_hard_floors_share() {
        let units = ["/cg/agents.slice/a.service", "/cg/app.slice/b.service"].map(PathBuf::from);
        let viewers = ["b.service", "a.service"].map(str::to_owned);
        assert_eq!(
            shares(2, &hosts::Hosts::default(), &units, &viewers),
            HashMap::from([("a.service".to_owned(), 1)]),
            "the unit in app.slice takes no share, nor the one floor left"
        );
    }

    /// What the kernel keeps hard, by unit, after one of `rank_hosts`'s looks over `units`: each
    /// unit is given its share from `shares` and its rank through `give_ranks_by`, as
    /// `rank_hosts` gives them, and a call `lands` says fails leaves the kernel with what it
    /// kept before.
    fn hard_look(
        holding: &holds::Holding,
        hosts: &mut hosts::Hosts,
        kernel: &mut HashMap<String, usize>,
        units: &[PathBuf],
        viewers: &[&str],
        lands: impl Fn(&str) -> bool,
    ) {
        let viewers: Vec<String> = viewers.iter().map(|unit| (*unit).to_owned()).collect();
        let given = shares(holding.hard(), hosts, units, &viewers);
        let ranked = units
            .iter()
            .filter_map(|path| {
                let unit = path.file_name()?.to_str()?;
                let signs = hosts::Signs {
                    viewed: viewers.iter().filter(|viewer| *viewer == unit).count(),
                    held: given.get(unit).copied().unwrap_or(0),
                    ..hosts::Signs::default()
                };
                let rank = hosts::wanted(&own::Own::default(), signs, 10);
                Some(Ranked {
                    path: path.clone(),
                    asked: rank.floor,
                    rank,
                    signs,
                    own: 0,
                    own_hard: 0,
                    writeback: true,
                })
            })
            .collect();
        give_ranks_by(ranked, hosts, |unit, rank| {
            if !lands(unit) {
                return Err(format!("{unit}'s call fails"));
            }
            let hard = usize::try_from(rank.hard / holds::HARD).expect("a count of floors");
            kernel.insert(unit.to_owned(), hard);
            Ok(())
        });
    }

    #[test]
    fn at_most_three_hard_floors_hold_across_pis_and_hosts_while_a_hosts_call_fails() {
        let units = ["a.service", "b.service"].map(|unit| Path::new("/cg/agents.slice").join(unit));
        let pis = ["mycelium-pi-".to_owned()];
        let pi = PathBuf::from("/cg/agents.slice/mycelium-pi-1.scope");
        let all = |_: &str| true;
        let not_a = |unit: &str| unit != "a.service";
        // Each case: whether a pi holds hard, the viewers while every call lands, the viewers
        // after, while a's calls fail, and the floors that hold on the second look of those,
        // once a is counted as failing: no fewer than what a keeps leaves, so b isn't kept from
        // its share for as long as a's calls fail.
        let cases: [(bool, &[&str], &[&str], usize); 6] = [
            (
                false,
                &["a.service", "a.service"],
                &["b.service", "b.service", "a.service"],
                3,
            ),
            (
                false,
                &["a.service", "a.service"],
                &["a.service", "b.service", "b.service"],
                3,
            ),
            (
                false,
                &["a.service"; 3],
                &["b.service", "a.service", "a.service"],
                3,
            ),
            (false, &["a.service"; 3], &["b.service", "b.service"], 3),
            (
                false,
                &["a.service", "b.service", "b.service"],
                &["a.service", "a.service", "a.service", "b.service"],
                2,
            ),
            (
                true,
                &["a.service", "a.service"],
                &["a.service", "b.service"],
                3,
            ),
        ];
        for (pi_held, before, after, full) in cases {
            let mut holding = holds::Holding::default();
            if pi_held {
                holding.done(&pi, Some(holds::HARD));
            }
            let mut hosts = hosts::Hosts::default();
            let mut kernel = HashMap::new();
            hard_look(&holding, &mut hosts, &mut kernel, &units, before, all);
            // Three looks with a's calls failing, a pi held beside them from the third as
            // `set_holds` gives it its floor, counting what a's failed calls left, then two with
            // a's calls landing again.
            for look in 1..=5 {
                if look == 3 {
                    holding.elsewhere = hosts.hard_left();
                    let another = PathBuf::from("/cg/agents.slice/mycelium-pi-2.scope");
                    let hard = holding.hard_floor(&another, &pis);
                    holding.done(&another, Some(hard));
                }
                let lands = |unit: &str| look > 3 || not_a(unit);
                hard_look(&holding, &mut hosts, &mut kernel, &units, after, lands);
                let kept = holding.hard() + kernel.values().sum::<usize>();
                assert!(
                    look != 2 || kept == full,
                    "{kept} hard floors hold at the second look a's calls fail, not {full}, a \
                     pi held hard {pi_held}, viewers {before:?} then {after:?}: {kernel:?}"
                );
                assert!(
                    kept <= focus::MOST,
                    "{kept} hard floors hold at look {look}, a's calls failing up to the third, a \
                     pi held hard {pi_held} and another from the third, viewers {before:?} then \
                     {after:?}: {kernel:?}"
                );
            }
        }
    }

    #[test]
    fn a_pi_is_held_with_no_hard_floor_while_a_hosts_failed_give_back_keeps_them_all() {
        let pis = ["mycelium-pi-".to_owned()];
        let pi = PathBuf::from("/cg/agents.slice/mycelium-pi-1.scope");
        let mut ranks = Ranks::default();
        // A host this sorter never set, whose give-back fails, keeps every hard floor.
        ranks.hosts.fail("a.service", || focus::MOST);
        let mut given = Vec::new();
        set_holds_by(
            std::slice::from_ref(&pi),
            &pis,
            &mut ranks,
            |unit, hard, _| {
                given.push((unit.to_owned(), hard));
                Ok(())
            },
        );
        assert_eq!(
            given,
            [("mycelium-pi-1.scope".to_owned(), Some(0))],
            "a pi Joel is at is held, but with none of the floors the failing host keeps"
        );
        assert_eq!(ranks.holding.hard(), 0, "so no pi counts as holding one");
    }

    #[test]
    fn a_rank_that_lands_leaves_the_mark_and_one_that_fails_none() {
        let control = std::env::temp_dir().join(format!("ranks-mark-{}", std::process::id()));
        let _ = fs::remove_dir_all(&control);
        for unit in ["a.service", "b.service"] {
            fs::create_dir_all(control.join(format!("{unit}.d"))).unwrap();
        }
        let ranked = ["a.service", "b.service"]
            .map(|unit| {
                let rank = hosts::wanted(&own::Own::default(), hosts::Signs::default(), 10);
                Ranked {
                    path: Path::new("/cg/agents.slice").join(unit),
                    asked: rank.floor,
                    rank,
                    signs: hosts::Signs::default(),
                    own: 0,
                    own_hard: 0,
                    writeback: true,
                }
            })
            .into();
        let mut hosts = hosts::Hosts::default();
        give_ranks_marking(ranked, &mut hosts, Some(&control), |unit, _| {
            if unit == "b.service" {
                Err(format!("{unit}'s call fails"))
            } else {
                Ok(())
            }
        });
        let marked = ["a.service", "b.service"]
            .map(|unit| control.join(format!("{unit}.d")).join(own::MARK).exists());
        let _ = fs::remove_dir_all(&control);
        assert_eq!(
            marked,
            [true, false],
            "a landed rank marks its unit's settings to be taken back, and a failed one doesn't"
        );
    }

    #[test]
    fn a_give_back_is_asked_before_a_gain_whichever_unit_comes_first() {
        // b, which gains every floor, comes before a, which gives them back, as systemd may
        // list them: were b asked first, it would take them while a's give-back fails.
        let units = ["b.service", "a.service"].map(|unit| Path::new("/cg/agents.slice").join(unit));
        let holding = holds::Holding::default();
        let mut hosts = hosts::Hosts::default();
        let mut kernel = HashMap::new();
        let viewers = ["a.service"; 3];
        hard_look(&holding, &mut hosts, &mut kernel, &units, &viewers, |_| {
            true
        });
        let viewers = ["b.service"; 3];
        hard_look(
            &holding,
            &mut hosts,
            &mut kernel,
            &units,
            &viewers,
            |unit| unit != "a.service",
        );
        let kept: usize = kernel.values().sum();
        assert!(
            kept <= focus::MOST,
            "{kept} hard floors hold once b, listed first, gains while a's give-back fails: \
             {kernel:?}"
        );
    }

    #[test]
    fn a_host_whose_gain_failed_is_asked_again_until_it_lands() {
        let units = [Path::new("/cg/agents.slice/a.service").to_path_buf()];
        // Three pis hold every hard floor while Joel is at a, so a is ranked with none.
        let mut full = holds::Holding::default();
        for pi in 1..=focus::MOST {
            full.done(
                Path::new(&format!("/cg/agents.slice/mycelium-pi-{pi}.scope")),
                Some(holds::HARD),
            );
        }
        let mut hosts = hosts::Hosts::default();
        let mut kernel = HashMap::new();
        let viewers = ["a.service"];
        hard_look(&full, &mut hosts, &mut kernel, &units, &viewers, |_| true);
        // The pis give theirs back and a's call to gain one fails once; capped at what it keeps
        // while failing, its rank no longer differs from the one it was set, yet it must be
        // asked again, or it never leaves failing and never gains its floor.
        let empty = holds::Holding::default();
        hard_look(&empty, &mut hosts, &mut kernel, &units, &viewers, |_| false);
        for _ in 0..2 {
            hard_look(&empty, &mut hosts, &mut kernel, &units, &viewers, |_| true);
        }
        assert_eq!(
            kernel.get("a.service"),
            Some(&1),
            "a's floor never landed once its calls did: {kernel:?}"
        );
    }

    #[test]
    fn a_restarted_sorters_failed_give_back_holds_back_those_after_it() {
        let units = ["a.service", "b.service"].map(|unit| Path::new("/cg/agents.slice").join(unit));
        let holding = holds::Holding::default();
        // A sorter just started never set a, whose memory.min can't be read here, so it counts
        // as keeping all three the kernel may hold, as one before it may have left them.
        let mut hosts = hosts::Hosts::default();
        let mut kernel = HashMap::from([("a.service".to_owned(), focus::MOST)]);
        let viewers = ["b.service"; 3];
        hard_look(
            &holding,
            &mut hosts,
            &mut kernel,
            &units,
            &viewers,
            |unit| unit != "a.service",
        );
        let kept: usize = kernel.values().sum();
        assert!(
            kept <= focus::MOST,
            "{kept} hard floors hold once a restarted sorter's give-back from a failed: {kernel:?}"
        );
    }

    fn settings() -> Settings {
        Settings {
            under: vec!["app.slice".into()],
            homes: vec!["kitty-".into()],
            keep: vec!["pi".into(), "git-engine".into()],
            jobs: "jobs.slice/jobs.service".into(),
            busy_ms: 500,
            ticks: 2,
            every: Duration::from_millis(1000),
            split: vec!["jobs.slice/jobs.service".into()],
            no_real_time: vec!["jobs.slice/jobs-work.slice".into()],
            quick: Vec::new(),
            quick_names: Vec::new(),
            by_quest: vec!["jobs-work.slice".into()],
            quests: None,
            tiers: None,
            parents: None,
            tier_order: tiers::Order::default(),
            background: None,
            low_weight: 10,
            weigh: Vec::new(),
            orchestrators: None,
            door: None,
            evaluators: Vec::new(),
            ceiling: None,
            spare: Vec::new(),
            calls: None,
            test_call: None,
            calls_elsewhere: None,
            brake: brake::SHARES,
            niri: None,
            hosts: None,
            conversations: None,
            slots: None,
            sessions: None,
            sends: vec![None],
            // No reviver, and so no slice it never asks, as before any flag.
            ..unset()
        }
    }

    #[expect(clippy::similar_names, reason = "named as /proc names them")]
    fn proc(pid: u32, ppid: u32, pgrp: u32, comm: &str, cpu: u64) -> Sample {
        Sample {
            pid,
            ppid,
            pgrp,
            comm: comm.into(),
            cpu,
            start: 0,
        }
    }

    /// A terminal: zsh (started by kitty, pid 1), pi under it, and a build.
    fn window(build_cpu: u64, pi_cpu: u64) -> Vec<Sample> {
        vec![
            proc(10, 1, 10, "zsh", 5),
            proc(20, 10, 20, "pi", pi_cpu),
            proc(30, 10, 30, "make", 1),
            proc(31, 30, 30, "cc1", build_cpu),
        ]
    }

    /// Runs looks a second apart, each with the processes it's given.
    fn looks(sorter: &mut Sorter, frames: &[Vec<Sample>]) -> Vec<Vec<Move>> {
        let settings = settings();
        frames
            .iter()
            .map(|procs| {
                let now = sorter.last + 100;
                let moves = sorter.look("kitty-1-1.scope", procs, now, &settings);
                sorter.finish(&procs.iter().map(|proc| proc.pid).collect(), now);
                moves
            })
            .collect()
    }

    #[test]
    fn a_pi_counts_as_starting_for_thirty_seconds() {
        let mut pi = proc(20, 1, 20, "pi", 0);
        pi.start = 10_000;
        assert!(starting(&[pi.clone()], 10_000));
        assert!(starting(&[pi.clone()], 12_999));
        assert!(!starting(&[pi.clone()], 13_000));
        assert!(!starting(&[], 10_000));
    }

    #[test]
    fn a_stat_line_is_read_past_a_name_with_parentheses() {
        let line = "1234 (we (ird) name) S 1 1234 1234 0 -1 4194560 100 0 0 0 \
                    70 30 5 2 20 0 1 0 98765 1000 100";
        let sample = parse_stat(line).unwrap();
        assert_eq!(sample.pid, 1234);
        assert_eq!(sample.comm, "we (ird) name");
        assert_eq!((sample.ppid, sample.pgrp), (1, 1234));
        assert_eq!(sample.cpu, 107);
        assert_eq!(sample.start, 98765);
    }

    #[test]
    fn the_manager_is_found_in_the_cgroup_path() {
        let own = "0::/user.slice/user-1000.slice/user@1000.service/session.slice/x.service\n";
        assert_eq!(
            manager_of(own).as_deref(),
            Some("/user.slice/user-1000.slice/user@1000.service")
        );
        assert_eq!(manager_of("0::/system.slice/x.service\n"), None);
    }

    #[test]
    fn a_build_busy_for_two_seconds_moves_whole() {
        let mut sorter = Sorter::default();
        let moves = looks(&mut sorter, &[window(0, 0), window(90, 1), window(180, 2)]);
        assert!(moves[0].is_empty() && moves[1].is_empty());
        assert_eq!(moves[2].len(), 1);
        let mut pids = moves[2][0].pids.clone();
        pids.sort_unstable();
        assert_eq!(pids, vec![30, 31]);
    }

    /// What writing `moved` processes and refusing `stayed` came to.
    fn sent(moved: usize, stayed: usize) -> Sent {
        Sent {
            moved,
            stayed,
            failed: (stayed > 0).then(|| (31, io::Error::from_raw_os_error(13))),
        }
    }

    /// A folder of a test's own, removed when it ends, however it ends.
    pub(crate) struct OwnDir(pub(crate) PathBuf);

    impl Drop for OwnDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// A folder of this test's own, refused rather than reused if its
    /// name is there already.
    pub(crate) fn own_dir(name: &str) -> OwnDir {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("{name}-{}-{nanos}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        OwnDir(dir)
    }

    #[test]
    fn a_units_processes_and_their_words_are_read_the_same_at_every_weigh() {
        let unit = own_dir("reads");
        let this = std::process::id();
        fs::write(unit.0.join("cgroup.procs"), format!("{this}\n")).unwrap();
        let mut reads = Reads::default();
        for weigh in 0..3 {
            let pids: Vec<u32> = reads.samples(&unit.0).iter().map(|proc| proc.pid).collect();
            assert_eq!(pids, [this], "at weigh {weigh}");
            let lines = reads.command_lines(&unit.0);
            assert_eq!(lines.len(), 1, "one command line at weigh {weigh}");
            assert!(
                lines[0][0].contains("jobs_sorter"),
                "this case's own program at weigh {weigh}: {lines:?}"
            );
            reads.forget_unread();
        }
        fs::write(unit.0.join("cgroup.procs"), "").unwrap();
        assert_eq!(reads.samples(&unit.0), Vec::new(), "one that left is read");
        assert_eq!(reads.command_lines(&unit.0), Vec::<Vec<String>>::new());
    }

    #[test]
    fn a_fall_for_a_wait_unread_says_so_rather_than_waiting() {
        let names = |slices: &[&str]| slices.iter().map(|&it| it.to_owned()).collect::<Vec<_>>();
        assert_eq!(
            fell_for(&[], &names(&["app.slice"])),
            "no wait read for app.slice",
            "a slice whose wait couldn't be read was said to wait on memory"
        );
        assert_eq!(
            fell_for(&names(&["session.slice"]), &names(&["app.slice"])),
            "session.slice waiting on memory, and no wait read for app.slice",
            "a fall for both didn't say which waited and which was unread"
        );
        assert_eq!(
            fell_for(&names(&["app.slice", "session.slice"]), &[]),
            "app.slice and session.slice waiting on memory",
            "a fall for waits alone wasn't said as before"
        );
    }

    #[test]
    fn sending_counts_what_went_and_names_the_first_that_failed() {
        let own = own_dir("sent");
        let into = &own.0;
        let went = send(into, &[30, 31]);
        assert_eq!((went.moved, went.stayed), (2, 0));
        assert!(
            went.failed.is_none(),
            "a move that went names no failure: {:?}",
            went.failed
        );
        let gone = send(&into.join("gone"), &[30, 31]);
        assert_eq!((gone.moved, gone.stayed), (0, 2));
        assert_eq!(gone.failed.as_ref().map(|(pid, _)| *pid), Some(30));
    }

    #[test]
    fn a_process_that_ended_counts_as_neither_moved_nor_stayed() {
        let sent = sent_by(&[30, 31, 32], |pid| match pid {
            30 => Err(io::Error::from_raw_os_error(3)),
            31 => Err(io::Error::from_raw_os_error(13)),
            _ => Ok(()),
        });
        assert_eq!((sent.moved, sent.stayed), (1, 1));
        assert_eq!(sent.failed.as_ref().map(|(pid, _)| *pid), Some(31));
    }

    #[test]
    fn a_busy_move_is_said_once_it_went_and_its_failure_once() {
        let mut sorter = Sorter::default();
        let settings = settings();
        let own = own_dir("jobs");
        let jobs = own.0.clone();
        let gone = jobs.join("gone");
        let busy = |sorter: &mut Sorter, frame: &[Sample], into: &Path| {
            let now = sorter.last + 100;
            let says = sorter.busy_moved("kitty-1-1.scope", frame, into, now, &settings);
            sorter.finish(&frame.iter().map(|proc| proc.pid).collect(), now);
            says
        };
        busy(&mut sorter, &window(0, 0), &jobs);
        busy(&mut sorter, &window(90, 1), &gone);
        let refused = busy(&mut sorter, &window(180, 2), &gone);
        assert!(
            refused.len() == 1 && refused[0].starts_with("Couldn't move make"),
            "a failed move says it failed: {refused:?}"
        );
        busy(&mut sorter, &window(270, 3), &gone);
        let again = busy(&mut sorter, &window(360, 4), &gone);
        assert!(again.is_empty(), "a failure said again: {again:?}");
        busy(&mut sorter, &window(450, 5), &jobs);
        let moved = busy(&mut sorter, &window(540, 6), &jobs);
        assert!(
            moved.len() == 1 && moved[0].starts_with("Moved make"),
            "a move that went says it moved: {moved:?}"
        );
    }

    #[test]
    fn a_refusal_is_forgotten_once_its_scope_is_no_longer_looked_at() {
        let mut sorter = Sorter::default();
        let moves = looks(&mut sorter, &[window(0, 0), window(90, 1), window(180, 2)]);
        let found = &moves[2][0];
        assert!(
            sorter.said(found, &sent(0, 2)).is_some(),
            "a first refusal is said"
        );
        let settings = settings();
        let now = sorter.last + 100;
        sorter.look(
            "kitty-2-1.scope",
            &[proc(40, 1, 40, "zsh", 1)],
            now,
            &settings,
        );
        assert_eq!(
            sorter.said(found, &sent(0, 2)),
            None,
            "another scope's look forgot it"
        );
        sorter.forget_unlooked(&HashSet::from([
            "kitty-1-1.scope".to_owned(),
            "kitty-2-1.scope".to_owned(),
        ]));
        assert_eq!(
            sorter.said(found, &sent(0, 2)),
            None,
            "a scope still looked at lost its refusal"
        );
        sorter.forget_unlooked(&HashSet::from(["kitty-2-1.scope".to_owned()]));
        assert!(
            sorter.said(found, &sent(0, 2)).is_some(),
            "a scope no longer looked at kept its refusal"
        );
    }

    #[test]
    fn a_return_says_how_many_went_and_a_failure_once_while_it_stays() {
        let mut failed = HashSet::new();
        let says = |went: String| format!("Moved ({went})");
        let refused = |why: String| format!("Refused, as {why}");
        assert_eq!(
            returned(&mut failed, "a", &sent(3, 0), says, refused).as_deref(),
            Some("Moved (3 processes)")
        );
        assert_eq!(returned(&mut failed, "a", &sent(0, 0), says, refused), None);
        let first = returned(&mut failed, "a", &sent(0, 2), says, refused);
        assert_eq!(
            first.as_deref(),
            Some("Refused, as moving 31 failed: Permission denied (os error 13)")
        );
        assert_eq!(
            returned(&mut failed, "a", &sent(0, 2), says, refused),
            None,
            "a failure said twice"
        );
        let some = returned(&mut failed, "a", &sent(1, 1), says, refused).unwrap();
        assert!(
            some.starts_with("Moved (1 of 2 processes, as moving 31"),
            "{some}"
        );
        assert!(
            returned(&mut failed, "a", &sent(0, 2), says, refused).is_some(),
            "a failure after a move that went is said again"
        );
        returned(&mut failed, "a", &sent(2, 0), says, refused);
        assert!(
            returned(&mut failed, "a", &sent(0, 2), says, refused).is_some(),
            "a failure after a move that all went is said again"
        );
    }

    #[test]
    fn a_return_gone_from_jobs_is_forgotten() {
        let mut returns = Returns::default();
        let refused = |why: String| why;
        let none = HashSet::new();
        assert!(
            returned(&mut returns.strays, "s", &sent(0, 1), |w| w, refused).is_some(),
            "a stray's first failure is said"
        );
        returns.strays_found(&HashSet::from(["s".to_owned()]));
        assert_eq!(
            returned(&mut returns.strays, "s", &sent(0, 1), |w| w, refused),
            None,
            "a stray still found was said again"
        );
        returns.strays_found(&none);
        assert!(
            returned(&mut returns.strays, "s", &sent(0, 1), |w| w, refused).is_some(),
            "a stray that went kept its failure"
        );
        let ask = |returns: &mut Returns| {
            returns.asked("pi-1.scope", || "given".to_owned(), || "still".to_owned())
        };
        ask(&mut returns);
        ask(&mut returns);
        for set in [&mut returns.sessions, &mut returns.unmade] {
            set.insert("pi-1.scope".to_owned());
            set.insert("pi-2.scope".to_owned());
        }
        returns.asked.insert("pi-2.scope".to_owned());
        returns.stuck.insert("pi-2.scope".to_owned());
        returns.sessions_found(&HashSet::from(["pi-2.scope".to_owned()]));
        let kept: HashSet<String> = HashSet::from(["pi-2.scope".to_owned()]);
        for (which, set) in [
            ("sessions", &returns.sessions),
            ("asked", &returns.asked),
            ("stuck", &returns.stuck),
            ("unmade", &returns.unmade),
        ] {
            assert_eq!(set, &kept, "{which} kept the wrong sessions");
        }
        returns.sessions_found(&none);
        assert_eq!(
            ask(&mut returns).as_deref(),
            Some("given"),
            "a session that left jobs was remembered"
        );
    }

    #[test]
    fn a_move_counts_what_stayed_not_what_it_left() {
        let mut sorter = Sorter::default();
        let three = |cpu: u64| {
            let mut procs = window(cpu, 0);
            // What make started in a group of its own, as Nix's ssh is.
            procs.push(proc(32, 30, 32, "ssh", 0));
            procs
        };
        let moves = looks(&mut sorter, &[three(0), three(90), three(180)]);
        let found = &moves[2][0];
        assert!(
            found.what.contains("3 processes"),
            "a group names what it takes, its own group's two and what they started: {}",
            found.what
        );
        // One went, one failed, and one had ended.
        let some = sorter.said(found, &sent(1, 1)).unwrap();
        assert!(
            some.ends_with(
                "Only 1 went: 1 stayed where they were, as moving 31 failed: \
                 Permission denied (os error 13)."
            ),
            "{some}"
        );
    }

    #[test]
    fn a_session_with_no_scope_leaves_a_later_failure_to_be_said() {
        let mut returns = Returns::default();
        assert!(
            returns.unmade("pi-1.scope").is_some(),
            "a session with no scope is said"
        );
        assert_eq!(
            returns.unmade("pi-1.scope"),
            None,
            "said again while it stays"
        );
        assert!(
            returned(
                &mut returns.sessions,
                "pi-1.scope",
                &sent(0, 1),
                |w| w,
                |w| w
            )
            .is_some(),
            "a failure into a scope found later went unsaid"
        );
    }

    #[test]
    fn a_name_with_a_newline_stays_on_its_line() {
        let mut sorter = Sorter::default();
        let forged = |cpu: u64| {
            let mut procs = window(cpu, 0);
            procs[2].comm = "make\nMoved".into();
            procs
        };
        let moves = looks(&mut sorter, &[forged(0), forged(90), forged(180)]);
        let found = &moves[2][0];
        assert!(
            !found.says.contains('\n') && found.says.starts_with("Moved make\\nMoved ("),
            "a name broke its line: {:?}",
            found.says
        );
    }

    #[test]
    fn a_session_still_in_jobs_after_its_scope_is_asked_for_is_said_once() {
        let mut returns = Returns::default();
        let ask = |returns: &mut Returns| {
            returns.asked("pi-1.scope", || "given".to_owned(), || "still".to_owned())
        };
        assert_eq!(ask(&mut returns).as_deref(), Some("given"));
        assert_eq!(ask(&mut returns).as_deref(), Some("still"));
        assert_eq!(ask(&mut returns), None, "said again while it stays");
        assert!(
            returned(
                &mut returns.sessions,
                "pi-1.scope",
                &sent(0, 1),
                |w| w,
                |w| w
            )
            .is_some(),
            "a move's failure went unsaid after the session was said to be still in jobs"
        );
    }

    #[test]
    fn a_kept_groups_busy_process_is_refused_once_while_it_runs() {
        let mut sorter = Sorter::default();
        // node (21), under pi (20), whom the settings keep, with a name
        // that tries to start a line of its own.
        let busy = |cpu: u64| {
            let mut procs = window(0, 0);
            procs.push(proc(21, 20, 20, "node\nMoved", cpu));
            procs
        };
        let moves = looks(&mut sorter, &[busy(0), busy(90), busy(180)]);
        let found = &moves[2][0];
        assert_eq!(found.key.1, 21);
        assert!(
            !found.says.contains('\n') && found.what.starts_with("node\\nMoved (21)"),
            "a kept group's process broke its line: {:?}",
            found.says
        );
        assert!(
            sorter.said(found, &sent(0, 1)).is_some(),
            "a first refusal is said"
        );
        looks(&mut sorter, &[busy(270)]);
        assert_eq!(
            sorter.said(found, &sent(0, 1)),
            None,
            "said again while it runs"
        );
        looks(&mut sorter, &[window(0, 0)]);
        assert!(
            sorter.said(found, &sent(0, 1)).is_some(),
            "a refusal outlived its process"
        );
    }

    #[test]
    fn a_move_says_so_only_when_a_process_went() {
        let mut sorter = Sorter::default();
        let moves = looks(&mut sorter, &[window(0, 0), window(90, 1), window(180, 2)]);
        let found = &moves[2][0];
        assert_eq!(
            sorter.said(found, &sent(2, 0)).as_deref(),
            Some(found.says.as_str())
        );
        assert_eq!(
            sorter.said(found, &sent(0, 0)),
            None,
            "every process had ended"
        );
        let some = sorter.said(found, &sent(1, 1)).unwrap();
        assert!(
            some.starts_with(&found.says) && some.contains("1 stayed where they were"),
            "a move that took only some says how many stayed: {some}"
        );
    }

    #[test]
    fn a_move_that_goes_lets_a_later_refusal_be_said() {
        let mut sorter = Sorter::default();
        let moves = looks(&mut sorter, &[window(0, 0), window(90, 1), window(180, 2)]);
        let found = &moves[2][0];
        assert!(
            sorter.said(found, &sent(0, 2)).is_some(),
            "a first refusal is said"
        );
        let some = sorter.said(found, &sent(1, 1)).unwrap();
        assert!(some.contains("1 stayed where they were"), "{some}");
        assert!(
            sorter.said(found, &sent(0, 2)).is_some(),
            "a refusal after a move that went is said again"
        );
        sorter.said(found, &sent(2, 0));
        assert!(
            sorter.said(found, &sent(0, 2)).is_some(),
            "a refusal after a move that all went is said again"
        );
    }

    #[test]
    fn a_refusal_outlives_its_groups_leader() {
        let mut sorter = Sorter::default();
        let moves = looks(&mut sorter, &[window(0, 0), window(90, 1), window(180, 2)]);
        let found = &moves[2][0];
        assert!(
            sorter.said(found, &sent(0, 1)).is_some(),
            "a first refusal is said"
        );
        // make (30) has ended; cc1 (31) runs on in its group.
        let leaderless = vec![proc(10, 1, 10, "zsh", 5), proc(31, 1, 30, "cc1", 270)];
        looks(&mut sorter, &[leaderless]);
        assert_eq!(
            sorter.said(found, &sent(0, 1)),
            None,
            "said again without its leader"
        );
    }

    #[test]
    fn a_refused_move_is_said_once_while_its_group_runs() {
        let mut sorter = Sorter::default();
        let moves = looks(&mut sorter, &[window(0, 0), window(90, 1), window(180, 2)]);
        let found = &moves[2][0];
        let first = sorter.said(found, &sent(0, 2)).unwrap();
        assert!(
            first.starts_with("Couldn't move make (process group 30, 2 processes)")
                && first.contains("moving 31 failed"),
            "a refusal names the group and why: {first}"
        );
        assert_eq!(
            sorter.said(found, &sent(0, 2)),
            None,
            "said again while it runs"
        );
        looks(&mut sorter, &[window(270, 3)]);
        assert_eq!(
            sorter.said(found, &sent(0, 2)),
            None,
            "forgotten while it runs"
        );
        looks(&mut sorter, &[vec![proc(10, 1, 10, "zsh", 5)]]);
        assert!(
            sorter.said(found, &sent(0, 2)).is_some(),
            "a group that ended and came back is said of again"
        );
    }

    #[test]
    fn a_build_that_rests_starts_its_count_again() {
        let mut sorter = Sorter::default();
        let moves = looks(
            &mut sorter,
            &[window(0, 0), window(90, 0), window(90, 0), window(180, 0)],
        );
        assert!(moves.iter().all(Vec::is_empty));
    }

    #[test]
    fn a_short_burst_stays() {
        let mut sorter = Sorter::default();
        let moves = looks(&mut sorter, &[window(0, 0), window(90, 0), window(95, 0)]);
        assert!(moves.iter().all(Vec::is_empty));
    }

    #[test]
    fn the_shell_and_pi_never_move() {
        let busy = |cpu: u64| vec![proc(10, 1, 10, "zsh", cpu), proc(20, 10, 20, "pi", cpu)];
        let mut sorter = Sorter::default();
        let moves = looks(&mut sorter, &[busy(0), busy(90), busy(180), busy(270)]);
        assert!(moves.iter().all(Vec::is_empty));
    }

    #[test]
    fn a_hosts_commands_are_looked_at_beside_the_terminals() {
        let slice = std::env::temp_dir().join(format!("jobs-sorter-hosts-{}", std::process::id()));
        for unit in [
            "kitty-1-1.scope",
            "pi-host-work-background.service",
            "sessions-kitty.service",
            "mycelium.service",
        ] {
            fs::create_dir_all(slice.join(unit)).expect("a unit's folder");
        }
        let mut looked: Vec<String> = looked_at(&slice, &["kitty-".into()], Some("pi-host-"))
            .iter()
            .filter_map(|path| Some(path.file_name()?.to_str()?.to_owned()))
            .collect();
        looked.sort_unstable();
        let _ = fs::remove_dir_all(&slice);
        assert_eq!(
            looked,
            ["kitty-1-1.scope", "pi-host-work-background.service"],
            "a host's unit is looked at as a terminal's scope is, and nothing else is"
        );
    }

    // From 00:19 on 15 November a host's command evaluated in the host's
    // own unit, its shell's parent outside it, as the harness's kept
    // command wrapper leaves it, while the host and its git engine idled.
    #[test]
    fn a_hosts_busy_command_moves_whole_and_the_host_stays() {
        let frame = |cpu: u64| {
            vec![
                proc(10, 1, 10, "node", 1),
                proc(11, 10, 10, "git-engine", cpu),
                proc(21, 20, 20, "tee", 0),
                proc(22, 20, 20, "bash", 0),
                proc(23, 22, 20, "nix", cpu),
                proc(24, 23, 24, "ssh", 0),
            ]
        };
        let mut sorter = Sorter::default();
        let moves = looks(&mut sorter, &[frame(0), frame(90), frame(180)]);
        assert_eq!(moves[2].len(), 1, "one move: {:?}", moves[2]);
        let mut pids = moves[2][0].pids.clone();
        pids.sort_unstable();
        assert_eq!(
            pids,
            [21, 22, 23, 24],
            "the command goes whole, what it started in a group of its own with it, \
             and the host and its busy git engine stay"
        );
    }

    #[test]
    fn a_heavy_process_under_pi_moves_alone_with_its_children() {
        let frame = |cpu: u64| {
            vec![
                proc(10, 1, 10, "zsh", 0),
                proc(20, 10, 20, "pi", 0),
                proc(21, 20, 20, "tsserver", cpu),
                proc(22, 21, 20, "typings", 0),
                proc(23, 20, 20, "git", 0),
            ]
        };
        let mut sorter = Sorter::default();
        let moves = looks(&mut sorter, &[frame(0), frame(90), frame(180)]);
        assert_eq!(moves[2].len(), 1);
        assert_eq!(moves[2][0].pids, vec![21, 22]);
    }

    #[test]
    fn a_process_first_seen_counts_only_after_a_look() {
        // pid 31 was running before this look and is seen for the first
        // time with a lot of CPU behind it, all of which may be old.
        let mut sorter = Sorter {
            last: 1000,
            ..Sorter::default()
        };
        let mut old = window(5000, 0);
        for proc in &mut old {
            proc.start = 10;
        }
        let moves = looks(&mut sorter, &[old.clone()]);
        assert_eq!(moves[0], [] as [Move; 0]);
        assert_eq!(sorter.busy.len(), 0);
    }

    /// An agent's shell in jobs (pid 5) ran `systemd-run --scope`, whose
    /// command (40) started a child (41) inside the scope.
    fn scope() -> Vec<Sample> {
        vec![proc(40, 5, 40, "nix", 0), proc(41, 40, 40, "nix", 0)]
    }

    #[test]
    fn a_scope_started_from_jobs_goes_back_to_its_starter() {
        let back = returns_to(
            &scope(),
            |pid| (pid == 5).then(|| "/jobs.slice/jobs.service".to_owned()),
            "/jobs.slice",
        );
        assert_eq!(back.as_deref(), Some("/jobs.slice/jobs.service"));
    }

    #[test]
    fn a_restart_counts_the_hard_floors_memory_min_shows_on_pis_alone() {
        let slice = std::env::temp_dir()
            .join(format!("held-before-{}", std::process::id()))
            .join("agents.slice");
        let hard = (holds::HARD).to_string();
        // Each scope a sorter before held, with its memory.min, or none where it can't be read.
        for (scope, min) in [
            ("kitty-1-9.scope", Some("0")),
            ("mycelium-pi-1.scope", Some(hard.as_str())),
            ("kitty-2-9.scope", Some(hard.as_str())),
            ("mycelium-pi-2.scope", Some("0")),
            ("kitty-3-9.scope", Some(hard.as_str())),
            ("mycelium-pi-3.scope", None),
            ("kitty-4-9.scope", Some(hard.as_str())),
        ] {
            let dir = slice.join(scope);
            fs::create_dir_all(&dir).unwrap();
            // A floor of max was set by someone else, so it isn't a hold to take up.
            let low = if scope == "kitty-4-9.scope" {
                "max".to_owned()
            } else {
                focus::FLOOR.to_string()
            };
            fs::write(dir.join("memory.low"), low).unwrap();
            if let Some(min) = min {
                fs::write(dir.join("memory.min"), min).unwrap();
            }
        }
        let prefixes = ["kitty-".to_owned(), "mycelium-pi-".to_owned()];
        let holding = held_before(
            std::slice::from_ref(&slice),
            &prefixes,
            &["mycelium-pi-".to_owned()],
        );
        fs::remove_dir_all(slice.parent().unwrap()).unwrap();
        assert_eq!(
            holding.held(),
            6,
            "every scope with the floor is taken up, and not the one whose floor is max"
        );
        assert_eq!(
            holding.hard(),
            2,
            "the pi whose memory.min shows a floor and the one whose can't be read, not the \
             windows' own scopes or the pi held soft"
        );
    }

    #[test]
    fn the_unit_joel_is_at_is_fitted_first_into_what_the_slices_floor_leaves() {
        const MIB: u64 = 1 << 20;
        let slice = std::env::temp_dir()
            .join(format!("fit-floors-{}", std::process::id()))
            .join("agents.slice");
        // Each child as what it holds and its floor: a window, a scope any agent could start
        // with a floor of max, and the two units, whose floors as set last look must not count
        // against them.
        for (child, current, low) in [
            ("kitty-1-1.scope", 1024 * MIB, "2147483648".to_owned()),
            ("run-u7.scope", 2048 * MIB, "max".to_owned()),
            ("pi-host-a.service", 2048 * MIB, (4096 * MIB).to_string()),
            (
                "pi-conversation-b@1.service",
                2048 * MIB,
                (4096 * MIB).to_string(),
            ),
        ] {
            let dir = slice.join(child);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("memory.current"), current.to_string()).unwrap();
            fs::write(dir.join("memory.low"), low).unwrap();
        }
        fs::write(slice.join("memory.low"), (4096 * MIB).to_string()).unwrap();
        let ranked_at = |unit: &str, own: u64, floor: u64, signs: hosts::Signs| Ranked {
            path: slice.join(unit),
            rank: hosts::Rank {
                weight: 100,
                floor,
                hard: 0,
                writeback: hosts::writeback(true, &signs, floor),
                preference: "none".to_owned(),
            },
            asked: floor,
            signs,
            own,
            own_hard: 0,
            writeback: true,
        };
        let shown = hosts::Signs {
            shown: 1,
            current: Some(2048 * MIB),
            ..hosts::Signs::default()
        };
        let viewed = hosts::Signs { viewed: 1, ..shown };
        let mut ranked = [
            ranked_at("pi-host-a.service", 0, 512 * MIB, shown),
            ranked_at("pi-conversation-b@1.service", 256 * MIB, 2304 * MIB, viewed),
        ];
        let mut fitting = Fitting::default();
        fit_floors(
            &mut ranked,
            &["kitty-".to_owned()],
            &hosts::Hosts::default(),
            &mut fitting,
            std::time::Instant::now(),
        );
        fs::remove_dir_all(slice.parent().unwrap()).unwrap();
        assert_eq!(
            [ranked[0].rank.floor, ranked[1].rank.floor],
            [0, 2304 * MIB],
            "of the 3 GiB the window leaves, the unit Joel is at keeps its whole floor, ahead of \
             the scope no window holds, and the unit only shown gets none"
        );
        assert!(
            fitting.overrun.contains(&slice.display().to_string()),
            "the scope claims its 2 GiB of the 768 MiB left, past the slice's floor, which is said"
        );
        assert!(
            !ranked[1].rank.writeback,
            "the unit Joel is at, fitting under its floor, has writeback off"
        );
    }

    #[test]
    fn others_claiming_past_the_room_left_them_are_said_once_each_time() {
        const MIB: u64 = 1 << 20;
        let mut fitting = Fitting::default();
        let strays = [
            ("run-u7.scope".to_owned(), 2048 * MIB),
            ("run-u8.scope".to_owned(), 0),
        ];
        let said = fitting.overran("agents.slice", &strays, 2048 * MIB, 768 * MIB);
        assert_eq!(
            said.as_deref(),
            Some(
                "The others in agents.slice claim 2048 MiB, past the 768 MiB the units Joel is at \
                 leave them, so its floor is shared among every child again, the windows too: \
                 \"run-u7.scope\" 2048 MiB."
            ),
            "it says which children overran, quoted, and by how much"
        );
        assert_eq!(
            fitting.overran("agents.slice", &strays, 2048 * MIB, 768 * MIB),
            None,
            "and once while it lasts"
        );
        assert_eq!(
            fitting.overran("agents.slice", &strays, 767 * MIB, 768 * MIB),
            None,
            "others fitting in what's left say nothing"
        );
        assert_eq!(
            fitting.overran("agents.slice", &strays, 2048 * MIB, 768 * MIB),
            None,
            "others hovering within a step of the edge don't say it again on each crossing"
        );
        fitting.overran("agents.slice", &strays, 704 * MIB, 768 * MIB);
        assert!(
            fitting
                .overran("agents.slice", &strays, 2048 * MIB, 768 * MIB)
                .is_some(),
            "once they fit by a step and overrun again, it's said again"
        );
        let many: Vec<(String, u64)> = (0..9)
            .map(|n| (format!("run-u{n}.scope"), 256 * MIB))
            .collect();
        let said = Fitting::default()
            .overran("agents.slice", &many, 2304 * MIB, 768 * MIB)
            .unwrap_or_default();
        assert!(
            said.ends_with("\"run-u4.scope\" 256 MiB, and 4 more."),
            "a long list of others was said whole: {said}"
        );
    }

    #[test]
    fn the_units_joel_is_at_short_beside_the_sorters_own_floors_are_said_once() {
        const MIB: u64 = 1 << 20;
        let mut fitting = Fitting::default();
        assert_eq!(
            fitting
                .filled("agents.slice", 6144 * MIB, 6348 * MIB, 0, 512 * MIB)
                .as_deref(),
            Some(
                "The windows the sorter floors in agents.slice claim 6144 MiB of its 6348 MiB \
                 floor, while 0 MiB of the 512 MiB the units Joel is at would add fits."
            ),
            "the units Joel is at short beside the sorter's own floors are said, with no \
             stray past the room"
        );
        assert_eq!(
            fitting.filled("agents.slice", 6144 * MIB, 6348 * MIB, 0, 512 * MIB),
            None,
            "and once while it lasts"
        );
        assert_eq!(
            Fitting::default().filled("agents.slice", 6144 * MIB, 6348 * MIB, 500 * MIB, 512 * MIB),
            None,
            "units given all but less than a step say nothing"
        );
        assert!(
            Fitting::default()
                .filled("agents.slice", 6144 * MIB, 6348 * MIB, 448 * MIB, 512 * MIB)
                .is_some(),
            "units short by a step weren't said"
        );
        fitting.filled("agents.slice", 6144 * MIB, 6348 * MIB, 512 * MIB, 512 * MIB);
        assert!(
            fitting
                .filled("agents.slice", 6144 * MIB, 6348 * MIB, 0, 512 * MIB)
                .is_some(),
            "once they're given all they'd add and are short again, it's said again"
        );
        assert_eq!(
            Fitting::default().filled("agents.slice", 0, 6348 * MIB, 0, 512 * MIB),
            None,
            "units short with no window the sorter floors were said, though the line is about \
             its floors"
        );
    }

    #[test]
    fn an_overrun_says_which_of_the_others_are_the_sorters_own_floors() {
        const MIB: u64 = 1 << 20;
        let mut fitting = Fitting::default();
        fitting
            .floored
            .kept
            .insert("kitty-2-14.scope".to_owned(), keep::PI_FLOOR);
        fitting
            .floored
            .held
            .insert(PathBuf::from("agents.slice/kitty-3-1.scope"));
        let strays = [
            ("kitty-2-14.scope".to_owned(), 512 * MIB),
            ("kitty-3-1.scope".to_owned(), 1024 * MIB),
            ("run-u7.scope".to_owned(), 1024 * MIB),
        ];
        let said = fitting
            .overran("agents.slice", &strays, 2560 * MIB, 768 * MIB)
            .unwrap_or_default();
        assert!(
            said.ends_with(
                "\"kitty-2-14.scope\" 512 MiB, a window the sorter keeps, past the windows' cap \
                 or raised past its floor, \
                 \"kitty-3-1.scope\" \
                 1024 MiB, a window the sorter holds, past the windows' cap or raised past \
                 its floor, \"run-u7.scope\" 1024 MiB."
            ),
            "the sorter's own floors past the windows' cap aren't named as strangers: {said}"
        );
    }

    #[test]
    fn others_that_shrink_well_inside_the_room_left_them_clear_the_overrun_mark() {
        const MIB: u64 = 1 << 20;
        let unit = "pi-conversation-b@1.service";
        let stray = "run-u1.service";
        let slice = slice_with(
            "fit-clears",
            2048 * MIB,
            &[(unit, 512 * MIB, "0"), (stray, 2048 * MIB, "max")],
        );
        let viewed = hosts::Signs {
            viewed: 1,
            current: Some(512 * MIB),
            ..hosts::Signs::default()
        };
        let mut fitting = Fitting::default();
        let mut marked = Vec::new();
        for stray_mib in [2048, 256, 2048] {
            fs::write(
                slice.join(stray).join("memory.current"),
                (stray_mib * MIB).to_string(),
            )
            .unwrap();
            let mut ranked = [ranked_in(&slice, unit, 0, 512 * MIB, viewed)];
            fit_floors(
                &mut ranked,
                &["kitty-".to_owned()],
                &hosts::Hosts::default(),
                &mut fitting,
                std::time::Instant::now(),
            );
            marked.push(!fitting.overrun.is_empty());
        }
        fs::remove_dir_all(slice.parent().unwrap()).unwrap();
        assert_eq!(
            marked,
            [true, false, true],
            "others that fit with room to spare kept the overrun mark, so their next overrun \
             went unsaid"
        );
    }

    #[test]
    fn a_slice_left_out_of_a_look_forgets_it_overran() {
        const MIB: u64 = 1 << 20;
        let unit = "pi-conversation-b@1.service";
        let slice = slice_with("fit-forget", 2048 * MIB, &[(unit, 512 * MIB, "0")]);
        let mut fitting = Fitting::default();
        fitting.overrun.insert("/elsewhere/agents.slice".to_owned());
        let viewed = hosts::Signs {
            viewed: 1,
            current: Some(512 * MIB),
            ..hosts::Signs::default()
        };
        let mut ranked = [ranked_in(&slice, unit, 0, 512 * MIB, viewed)];
        fit_floors(
            &mut ranked,
            &["kitty-".to_owned()],
            &hosts::Hosts::default(),
            &mut fitting,
            std::time::Instant::now(),
        );
        fs::remove_dir_all(slice.parent().unwrap()).unwrap();
        assert!(
            fitting.overrun.is_empty(),
            "a slice no look fits still counts as overrun, so its next overrun goes unsaid: {:?}",
            fitting.overrun
        );
    }

    /// The floors `fit_floors` gives the units in `slice`, each as ranked by `units`, at each of
    /// `looks`, after `before` changes the slice for that look, in MiB.
    fn floors_over(
        slice: &Path,
        units: &[(&str, u64, hosts::Signs)],
        looks: &[u64],
        before: impl Fn(u64),
    ) -> Vec<Vec<u64>> {
        let mut fitting = Fitting::default();
        let start = std::time::Instant::now();
        looks
            .iter()
            .map(|&secs| {
                before(secs);
                let mut ranked: Vec<Ranked> = units
                    .iter()
                    .map(|&(unit, floor, signs)| ranked_in(slice, unit, 0, floor, signs))
                    .collect();
                fit_floors(
                    &mut ranked,
                    &["kitty-".to_owned()],
                    &hosts::Hosts::default(),
                    &mut fitting,
                    start + Duration::from_secs(secs),
                );
                ranked.iter().map(|unit| unit.rank.floor >> 20).collect()
            })
            .collect()
    }

    #[test]
    fn a_window_given_back_its_floor_gives_the_units_its_room_at_once() {
        const MIB: u64 = 1 << 20;
        let unit = "pi-conversation-b@1.service";
        let slice = slice_with(
            "fit-lowered",
            3072 * MIB,
            &[
                ("kitty-1-1.scope", 2048 * MIB, "2147483648"),
                (unit, 2048 * MIB, "0"),
            ],
        );
        let viewed = hosts::Signs {
            viewed: 1,
            current: Some(2048 * MIB),
            ..hosts::Signs::default()
        };
        let floors = floors_over(&slice, &[(unit, 2560 * MIB, viewed)], &[0, 30], |secs| {
            if secs == 30 {
                fs::write(
                    slice.join("kitty-1-1.scope/memory.low"),
                    (512 * MIB).to_string(),
                )
                .unwrap();
            }
        });
        fs::remove_dir_all(slice.parent().unwrap()).unwrap();
        assert_eq!(
            floors,
            [[1024], [2560]],
            "a window whose floor the sorter lowered still claimed its old peak"
        );
    }

    #[test]
    fn what_a_window_claims_past_a_windows_floor_is_a_strays_claim_and_not_held() {
        const MIB: u64 = 1 << 20;
        let (viewed_unit, shown_unit) = ("pi-conversation-b@1.service", "pi-host-a.service");
        let slice = slice_with(
            "fit-past",
            6144 * MIB,
            &[
                ("kitty-9-9.scope", 3072 * MIB, "max"),
                (viewed_unit, 2048 * MIB, "0"),
                (shown_unit, 2048 * MIB, "0"),
            ],
        );
        let shown = hosts::Signs {
            shown: 1,
            current: Some(2048 * MIB),
            ..hosts::Signs::default()
        };
        let viewed = hosts::Signs { viewed: 1, ..shown };
        let units = [
            (viewed_unit, 2048 * MIB, viewed),
            (shown_unit, 2048 * MIB, shown),
        ];
        let floors = floors_over(&slice, &units, &[0, 30], |secs| {
            if secs == 30 {
                fs::write(
                    slice.join("kitty-9-9.scope/memory.current"),
                    (2048 * MIB).to_string(),
                )
                .unwrap();
            }
        });
        fs::remove_dir_all(slice.parent().unwrap()).unwrap();
        assert_eq!(
            floors[0],
            [2048, 1024],
            "the 1 GiB the window claims past a window's floor wasn't fitted after the unit Joel \
             is at and before the rest"
        );
        assert_eq!(
            floors[1],
            [2048, 2048],
            "what the window claimed past a window's floor was held for a minute, as a \
             window's own is, though a stray's never is"
        );
    }

    #[test]
    fn within_the_cap_held_and_kept_floors_claim_ahead_of_scopes_only_named() {
        const MIB: u64 = 1 << 20;
        let held = ["kitty-1-1.scope", "mycelium-pi-1.scope"];
        let named = [
            "kitty-0-1.scope",
            "kitty-0-2.scope",
            "kitty-0-3.scope",
            "kitty-0-4.scope",
        ];
        let children: Vec<(&str, u64, &str)> = held
            .iter()
            .map(|&name| (name, 1024 * MIB, "max"))
            .chain(named.iter().map(|&name| (name, 2048 * MIB, "max")))
            .chain([("kitty-1-9.scope", 512 * MIB, "536870912")])
            .collect();
        let slice = slice_with("fit-floored-first", 32768 * MIB, &children);
        let floored = Floored {
            held: held.iter().map(|name| slice.join(name)).collect(),
            order: Vec::new(),
            kept: [("kitty-1-9.scope".to_owned(), keep::PI_FLOOR)].into(),
        };
        let (room, strays, _) = claimed(&slice, 32768 * MIB, &["kitty-", "mycelium-pi-"], &floored);
        let past = past_the_cap(&strays);
        assert_eq!(
            room,
            32768 * MIB - focus::FLOOR * focus::MOST as u64,
            "the windows together took the units Joel is at more than the cap"
        );
        // 2 GiB held and 512 MiB kept leave the named 3.5 GiB of the cap: all
        // of the first, 1.5 GiB of the second, and none of the rest.
        assert_eq!(
            past,
            ["kitty-0-2.scope", "kitty-0-3.scope", "kitty-0-4.scope"],
            "a held or kept floor didn't claim within the cap ahead of scopes only named as \
             windows, or those weren't capped by name"
        );
    }

    // Held scopes are a window and its pi, so up to twice focus::MOST, and
    // more while a give-back fails: left outside the cap, six at their floor
    // would take 12 GiB ahead of the units Joel is at, against a cap of 6 GiB
    // sized to fit the slice's floor. It guards the cap; main never lacked it.
    #[test]
    fn held_floors_past_the_cap_claim_after_the_units_joel_is_at() {
        const MIB: u64 = 1 << 20;
        let held = [
            "kitty-1-1.scope",
            "mycelium-pi-1.scope",
            "kitty-1-2.scope",
            "mycelium-pi-2.scope",
            "kitty-1-3.scope",
            "mycelium-pi-3.scope",
        ];
        let children: Vec<(&str, u64, &str)> =
            held.iter().map(|&name| (name, 2048 * MIB, "max")).collect();
        let slice = slice_with("fit-held-capped", 32768 * MIB, &children);
        let floored = Floored {
            held: held.iter().map(|name| slice.join(name)).collect(),
            order: Vec::new(),
            kept: HashMap::new(),
        };
        let (room, strays, _) = claimed(&slice, 32768 * MIB, &["kitty-", "mycelium-pi-"], &floored);
        assert_eq!(
            room,
            32768 * MIB - focus::FLOOR * focus::MOST as u64,
            "held floors took the units Joel is at more than the windows' cap"
        );
        let past: u64 = strays.iter().map(|(_, claim)| claim).sum();
        assert_eq!(
            past,
            focus::FLOOR * focus::MOST as u64,
            "what the held floors claim past the cap isn't claimed after the units"
        );
    }

    // Past the cap, the held floors that claim first are those focus holds
    // first, the window Joel is at and its pi, not the first by name, and a
    // hold only a failed give-back left claims after this look's.
    #[test]
    fn held_floors_claim_within_the_cap_in_focus_order_with_stale_holds_last() {
        const MIB: u64 = 1 << 20;
        let order = [
            "kitty-1-3.scope",
            "mycelium-pi-3.scope",
            "kitty-1-1.scope",
            "mycelium-pi-1.scope",
        ];
        let stale = "kitty-1-0.scope";
        let children: Vec<(&str, u64, &str)> = order
            .iter()
            .chain([&stale])
            .map(|&name| (name, 2048 * MIB, "max"))
            .collect();
        let slice = slice_with("fit-held-in-order", 32768 * MIB, &children);
        let floored = Floored {
            held: order
                .iter()
                .chain([&stale])
                .map(|name| slice.join(name))
                .collect(),
            order: order.iter().map(|name| slice.join(name)).collect(),
            kept: HashMap::new(),
        };
        let (_, strays, ours) = claimed(&slice, 32768 * MIB, &["kitty-", "mycelium-pi-"], &floored);
        let past = past_the_cap(&strays);
        assert_eq!(
            past,
            ["mycelium-pi-1.scope", stale],
            "the cap's three floors didn't go to the first three focus holds, or a stale hold \
             came before this look's"
        );
        assert_eq!(
            ours,
            3 * 2048 * MIB,
            "the floors the sorter holds within the cap weren't counted as its own"
        );
    }

    // A window focus wanted held whose hold failed this look is in focus's
    // order but not held, so it claims among the unheld, after what keep.rs
    // keeps, rather than by its place in the order: here it asked for max
    // itself, as anything naming a scope as a window may.
    #[test]
    fn a_window_whose_hold_failed_claims_after_what_keep_rs_keeps() {
        const MIB: u64 = 1 << 20;
        let held = ["kitty-1-1.scope", "kitty-1-4.scope"];
        let failed = "kitty-1-2.scope";
        let slice = slice_with(
            "fit-hold-failed",
            32768 * MIB,
            &[
                (held[0], 2048 * MIB, "max"),
                (held[1], 2048 * MIB, "max"),
                (failed, 2048 * MIB, "max"),
                ("kitty-1-3.scope", 512 * MIB, "536870912"),
            ],
        );
        let floored = Floored {
            held: held.iter().map(|name| slice.join(name)).collect(),
            order: [held[0], failed, held[1]]
                .iter()
                .map(|name| slice.join(name))
                .collect(),
            kept: [("kitty-1-3.scope".to_owned(), keep::PI_FLOOR)].into(),
        };
        let (_, strays, _) = claimed(&slice, 32768 * MIB, &["kitty-"], &floored);
        let past = past_the_cap(&strays);
        // The held take 4 GiB of the 6, the kept one its half gigabyte, and
        // the window whose hold failed what's left, so only it claims past.
        assert_eq!(
            past,
            [failed],
            "a window whose hold failed claimed by its place in focus's order, ahead of the one \
             keep.rs keeps"
        );
    }

    // Held and kept floors together past the cap: the held fill it first, so
    // the one keep.rs keeps is what claims after the units Joel is at.
    #[test]
    fn a_kept_floor_beside_held_ones_filling_the_cap_claims_after_the_units() {
        const MIB: u64 = 1 << 20;
        let held = ["kitty-1-1.scope", "kitty-1-2.scope", "kitty-1-3.scope"];
        let children: Vec<(&str, u64, &str)> = held
            .iter()
            .map(|&name| (name, 2048 * MIB, "max"))
            .chain([("kitty-1-0.scope", 512 * MIB, "536870912")])
            .collect();
        let slice = slice_with("fit-held-and-kept", 32768 * MIB, &children);
        let floored = Floored {
            held: held.iter().map(|name| slice.join(name)).collect(),
            order: held.iter().map(|name| slice.join(name)).collect(),
            kept: [("kitty-1-0.scope".to_owned(), keep::PI_FLOOR)].into(),
        };
        let (_, strays, _) = claimed(&slice, 32768 * MIB, &["kitty-"], &floored);
        let past = past_the_cap(&strays);
        assert_eq!(
            past,
            ["kitty-1-0.scope"],
            "a kept floor came before the held ones within the cap"
        );
    }

    // keep.rs floors every window running a pi, however many there are, so
    // what it keeps can't claim ahead of the units Joel is at without a
    // bound: on 21 November 17 of his 20 windows ran a pi.
    #[test]
    fn the_floors_keep_rs_keeps_claim_first_within_the_cap_however_many() {
        const MIB: u64 = 1 << 20;
        let kept: Vec<String> = (10..30).map(|n| format!("kitty-2-{n}.scope")).collect();
        let children: Vec<(&str, u64, &str)> = kept
            .iter()
            .map(|name| (name.as_str(), 512 * MIB, "536870912"))
            .chain([("kitty-0-1.scope", 2048 * MIB, "max")])
            .collect();
        let slice = slice_with("fit-kept-capped", 32768 * MIB, &children);
        let floored = Floored {
            held: HashSet::new(),
            order: Vec::new(),
            kept: kept
                .iter()
                .map(|name| (name.clone(), keep::PI_FLOOR))
                .collect(),
        };
        let (room, strays, _) = claimed(&slice, 32768 * MIB, &["kitty-"], &floored);
        let past = past_the_cap(&strays);
        assert_eq!(
            room,
            32768 * MIB - focus::FLOOR * focus::MOST as u64,
            "the floors keep.rs keeps took the units Joel is at more than the windows' cap"
        );
        assert_eq!(
            past.len(),
            9,
            "twelve kept floors fit the cap, and the rest and the named scope claim after the \
             units: {past:?}"
        );
        assert!(
            past.contains(&"kitty-0-1.scope"),
            "a scope only named as a window came before the floors keep.rs keeps: {past:?}"
        );
    }

    // A kept window's place in the cap is earned by the floor keep.rs set it,
    // so one whose memory.low was raised past that since, by whatever runs in
    // it, claims the rest after the units Joel is at, as a stray would.
    #[test]
    fn a_kept_floor_claims_within_the_cap_no_more_than_keep_rs_set_it() {
        const MIB: u64 = 1 << 20;
        let slice = slice_with(
            "fit-kept-raised",
            32768 * MIB,
            &[
                ("kitty-1-9.scope", 2048 * MIB, "max"),
                ("kitty-0-1.scope", 2048 * MIB, "max"),
            ],
        );
        let floored = Floored {
            held: HashSet::new(),
            order: Vec::new(),
            kept: [("kitty-1-9.scope".to_owned(), keep::PI_FLOOR)].into(),
        };
        let (room, strays, ours) = claimed(&slice, 32768 * MIB, &["kitty-"], &floored);
        assert_eq!(
            ours,
            keep::PI_FLOOR,
            "the sorter's own were said to take what a window only named claims"
        );
        let past: Vec<(&str, u64)> = strays
            .iter()
            .filter(|(_, claim)| *claim > 0)
            .map(|(name, claim)| (name.as_str(), claim / MIB))
            .collect();
        assert_eq!(
            past,
            [("kitty-1-9.scope", 1536)],
            "the kept window claimed within the cap past the 512 MiB keep.rs set it"
        );
        assert_eq!(
            room,
            32768 * MIB - 2560 * MIB,
            "the cap held the kept window's 512 MiB and the named window's 2 GiB"
        );
    }

    // The minute's peak is bounded after it's read, so a window only named a look ago, its peak
    // a whole window's floor, claims no more than its kept floor once keep.rs keeps it.
    #[test]
    fn a_window_kept_since_its_peak_claims_its_kept_floor_at_once() {
        const MIB: u64 = 1 << 20;
        let slice = slice_with(
            "fit-kept-since",
            32768 * MIB,
            &[("kitty-1-9.scope", 2048 * MIB, "max")],
        );
        let mut peaks = budget::Peaks::default();
        let now = std::time::Instant::now();
        let prefixes = ["kitty-".to_owned()];
        claims(
            &slice,
            32768 * MIB,
            &prefixes,
            &[],
            &Floored::default(),
            &mut peaks,
            now,
        );
        let floored = Floored {
            kept: [("kitty-1-9.scope".to_owned(), keep::PI_FLOOR)].into(),
            ..Floored::default()
        };
        let later = now + std::time::Duration::from_secs(1);
        let (room, _, _) = claims(
            &slice,
            32768 * MIB,
            &prefixes,
            &[],
            &floored,
            &mut peaks,
            later,
        );
        fs::remove_dir_all(slice.parent().unwrap()).unwrap();
        assert_eq!(
            room,
            32768 * MIB - keep::PI_FLOOR,
            "a window kept since its peak claimed the window's floor it peaked at"
        );
    }

    // At agents.slice's own floor, a tenth of 62 GiB, a held window holding past a window's
    // floor with its memory.low raised claims that floor first and the rest as strays do.
    #[test]
    fn a_held_window_claims_no_more_than_a_windows_floor() {
        const MIB: u64 = 1 << 20;
        let slice = slice_with(
            "fit-held-past",
            6348 * MIB,
            &[("kitty-3-1.scope", 3072 * MIB, "max")],
        );
        let floored = Floored {
            held: [slice.join("kitty-3-1.scope")].into(),
            order: vec![slice.join("kitty-3-1.scope")],
            kept: HashMap::new(),
        };
        let (room, strays, _) = claimed(&slice, 6348 * MIB, &["kitty-"], &floored);
        assert_eq!(
            strays,
            [("kitty-3-1.scope".to_owned(), 1024 * MIB)],
            "the held window claimed first past a window's floor"
        );
        assert_eq!(
            room,
            (6348 - 2048) * MIB,
            "the held window's floor didn't come out of the units' room"
        );
    }

    // Within the kept tier an orchestrator's window, kept at a gigabyte and
    // oomd's avoid, comes ahead of a plain pi's, whatever their names.
    #[test]
    fn within_the_kept_tier_an_orchestrators_window_claims_first() {
        const MIB: u64 = 1 << 20;
        let held = ["kitty-3-1.scope", "kitty-3-2.scope", "mycelium-pi-3.scope"];
        let children: Vec<(&str, u64, &str)> = [
            (held[0], 2048 * MIB, "max"),
            (held[1], 2048 * MIB, "max"),
            (held[2], 1024 * MIB, "max"),
            ("kitty-1-1.scope", 512 * MIB, "536870912"),
            ("kitty-1-2.scope", 1024 * MIB, "1073741824"),
        ]
        .into();
        let slice = slice_with("fit-kept-orchestrator", 32768 * MIB, &children);
        let floored = Floored {
            held: held.iter().map(|name| slice.join(name)).collect(),
            order: held.iter().map(|name| slice.join(name)).collect(),
            kept: [
                ("kitty-1-1.scope".to_owned(), keep::PI_FLOOR),
                ("kitty-1-2.scope".to_owned(), keep::FLOOR),
            ]
            .into(),
        };
        let (_, strays, _) = claimed(&slice, 32768 * MIB, &["kitty-", "mycelium-pi-"], &floored);
        let past: Vec<(&str, u64)> = strays
            .iter()
            .filter(|(_, claim)| *claim > 0)
            .map(|(name, claim)| (name.as_str(), claim / MIB))
            .collect();
        // The held take 5 GiB of the 6 GiB cap, so the gigabyte left goes to
        // the orchestrator's window whole and the pi's claims after the units.
        assert_eq!(
            past,
            [("kitty-1-1.scope", 512)],
            "a plain pi's kept window claimed ahead of an orchestrator's by name"
        );
    }

    // The unit Joel is at is fitted beside a window only this look keeps: fitted against the
    // last look's floors, or none, the kept window would claim its whole 2 GiB of the cap.
    #[test]
    fn a_look_fits_the_floors_beside_what_the_sorter_holds_and_keeps_now() {
        const MIB: u64 = 1 << 20;
        let unit = "pi-conversation-b@1.service";
        let slice = slice_with(
            "fit-wired",
            4096 * MIB,
            &[
                ("kitty-1-1.scope", 2048 * MIB, "max"),
                ("kitty-1-2.scope", 2048 * MIB, "max"),
                (unit, 0, "0"),
            ],
        );
        let mut ranks = Ranks::default();
        let held = slice.join("kitty-1-1.scope");
        ranks.holding.done(&held, Some(0));
        ranks.keeping.done("kitty-1-2.scope", keep::Floor::Pi);
        let viewed = hosts::Signs {
            viewed: 1,
            current: Some(0),
            ..hosts::Signs::default()
        };
        let mut ranked = [ranked_in(&slice, unit, 0, 2048 * MIB, viewed)];
        fit_ranked(
            &mut ranked,
            &["kitty-".to_owned()],
            &mut ranks,
            std::time::Instant::now(),
        );
        fs::remove_dir_all(slice.parent().unwrap()).unwrap();
        assert_eq!(
            ranked[0].rank.floor / MIB,
            1536,
            "the unit wasn't fitted beside the 512 MiB this look keeps the window at"
        );
        assert!(
            ranks.fitting.floored.held.contains(&held),
            "the look didn't take the scopes the sorter holds now"
        );
    }

    #[test]
    fn scopes_named_as_windows_claim_no_more_than_the_windows_the_sorter_holds() {
        const MIB: u64 = 1 << 20;
        let unit = "pi-conversation-b@1.service";
        let slice = slice_with(
            "fit-windows",
            8192 * MIB,
            &[
                ("kitty-1-1.scope", 2048 * MIB, "max"),
                ("kitty-1-2.scope", 2048 * MIB, "max"),
                ("kitty-1-3.scope", 2048 * MIB, "max"),
                ("kitty-1-4.scope", 2048 * MIB, "max"),
                (unit, 2048 * MIB, "0"),
            ],
        );
        let viewed = hosts::Signs {
            viewed: 1,
            current: Some(2048 * MIB),
            ..hosts::Signs::default()
        };
        let floors = floors_over(&slice, &[(unit, 2048 * MIB, viewed)], &[0], |_| {});
        fs::remove_dir_all(slice.parent().unwrap()).unwrap();
        assert_eq!(
            floors,
            [[2048]],
            "four scopes named as windows took the unit's floor, though the sorter holds at \
             most {} windows",
            focus::MOST
        );
    }

    /// A slice under the temporary folder, named for `name`, with the floor `low` and each of
    /// `children` as its name, what it holds and its memory.low.
    fn slice_with(name: &str, low: u64, children: &[(&str, u64, &str)]) -> PathBuf {
        let slice = std::env::temp_dir()
            .join(format!("{name}-{}", std::process::id()))
            .join("agents.slice");
        let _ = fs::remove_dir_all(&slice);
        for (child, current, floor) in children {
            let dir = slice.join(child);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("memory.current"), current.to_string()).unwrap();
            fs::write(dir.join("memory.low"), floor).unwrap();
        }
        fs::write(slice.join("memory.low"), low.to_string()).unwrap();
        slice
    }

    /// What `claims` gives `slice` at the floor `low`, its windows named by `prefixes`, where
    /// the sorter runs nothing of its own there and no peak was read before. The slice's folder
    /// is gone once it answers.
    fn claimed(
        slice: &Path,
        low: u64,
        prefixes: &[&str],
        floored: &Floored,
    ) -> (u64, Vec<(String, u64)>, u64) {
        let prefixes: Vec<String> = prefixes.iter().map(|&prefix| prefix.to_owned()).collect();
        let claimed = claims(
            slice,
            low,
            &prefixes,
            &[],
            floored,
            &mut budget::Peaks::default(),
            std::time::Instant::now(),
        );
        fs::remove_dir_all(slice.parent().unwrap()).unwrap();
        claimed
    }

    /// The names of the `strays` that claim after the units Joel is at.
    fn past_the_cap(strays: &[(String, u64)]) -> Vec<&str> {
        strays
            .iter()
            .filter(|(_, claim)| *claim > 0)
            .map(|(name, _)| name.as_str())
            .collect()
    }

    /// `unit` in `slice` as ranked with its unit file's floor `own`, the floor `floor` before
    /// it's fitted, and `signs`, its writeback as that floor gives it.
    fn ranked_in(slice: &Path, unit: &str, own: u64, floor: u64, signs: hosts::Signs) -> Ranked {
        Ranked {
            path: slice.join(unit),
            rank: hosts::Rank {
                weight: 100,
                floor,
                hard: 0,
                writeback: hosts::writeback(true, &signs, floor),
                preference: "none".to_owned(),
            },
            asked: floor,
            signs,
            own,
            own_hard: 0,
            writeback: true,
        }
    }

    #[test]
    fn a_unit_joel_is_at_trimmed_under_what_it_holds_writes_back_again() {
        const MIB: u64 = 1 << 20;
        let slice = slice_with(
            "fit-writeback",
            2048 * MIB,
            &[
                ("kitty-1-1.scope", 1024 * MIB, "2147483648"),
                ("pi-host-a.service", 512 * MIB, "0"),
                ("pi-conversation-b@1.service", 2048 * MIB, "0"),
            ],
        );
        let shown = hosts::Signs {
            shown: 1,
            current: Some(512 * MIB),
            ..hosts::Signs::default()
        };
        let viewed = hosts::Signs {
            viewed: 1,
            current: Some(2048 * MIB),
            ..shown
        };
        let mut ranked = [
            ranked_in(&slice, "pi-host-a.service", 0, 512 * MIB, shown),
            ranked_in(&slice, "pi-conversation-b@1.service", 0, 2048 * MIB, viewed),
        ];
        assert!(
            !ranked[1].rank.writeback,
            "the unit Joel is at holds no more than the floor it asks, so starts with writeback off"
        );
        fit_floors(
            &mut ranked,
            &["kitty-".to_owned()],
            &hosts::Hosts::default(),
            &mut Fitting::default(),
            std::time::Instant::now(),
        );
        fs::remove_dir_all(slice.parent().unwrap()).unwrap();
        assert_eq!(
            ranked[1].rank.floor,
            1024 * MIB,
            "it's trimmed to the room the window leaves"
        );
        assert!(
            ranked[1].rank.writeback,
            "holding past the floor it's fitted to, it writes back again"
        );
    }

    #[test]
    fn a_floor_set_last_look_within_a_step_is_kept_less_the_units_own() {
        const MIB: u64 = 1 << 20;
        let unit = "pi-conversation-b@1.service";
        let slice = slice_with(
            "fit-last",
            4096 * MIB,
            &[
                ("kitty-1-1.scope", 1024 * MIB, "2147483648"),
                (unit, 2048 * MIB, "0"),
            ],
        );
        let viewed = hosts::Signs {
            viewed: 1,
            current: Some(2048 * MIB),
            ..hosts::Signs::default()
        };
        let own = 256 * MIB;
        // The 3 GiB the window leaves, less what the unit holds of its own floor, fits 2816 MiB
        // of the 4 GiB it would add; a step less, 2752.
        let mut hosts = hosts::Hosts::default();
        let last = own + 2752 * MIB;
        let mut set = ranked_in(&slice, unit, own, last, viewed).rank;
        set.floor = last;
        hosts.done(unit, set, 0);
        let mut ranked = [ranked_in(&slice, unit, own, own + 4096 * MIB, viewed)];
        fit_floors(
            &mut ranked,
            &["kitty-".to_owned()],
            &hosts,
            &mut Fitting::default(),
            std::time::Instant::now(),
        );
        let mut fresh = [ranked_in(&slice, unit, own, own + 4096 * MIB, viewed)];
        fit_floors(
            &mut fresh,
            &["kitty-".to_owned()],
            &hosts::Hosts::default(),
            &mut Fitting::default(),
            std::time::Instant::now(),
        );
        fs::remove_dir_all(slice.parent().unwrap()).unwrap();
        assert_eq!(
            fresh[0].rank.floor,
            own + 2816 * MIB,
            "with nothing set before, the unit is given all that fits"
        );
        assert_eq!(
            ranked[0].rank.floor, last,
            "a floor set within a step of what fits is kept, its own floor counted once"
        );
    }

    #[test]
    fn a_scope_named_like_a_window_claims_no_more_than_a_windows_floor() {
        const MIB: u64 = 1 << 20;
        let unit = "pi-conversation-b@1.service";
        // A scope any agent could start, named as a window, holding 3 GiB under a floor of max.
        let slice = slice_with(
            "fit-window-max",
            4096 * MIB,
            &[
                ("kitty-9-9.scope", 3072 * MIB, "max"),
                (unit, 2048 * MIB, "0"),
            ],
        );
        let viewed = hosts::Signs {
            viewed: 1,
            current: Some(2048 * MIB),
            ..hosts::Signs::default()
        };
        let mut ranked = [ranked_in(&slice, unit, 0, focus::FLOOR, viewed)];
        fit_floors(
            &mut ranked,
            &["kitty-".to_owned()],
            &hosts::Hosts::default(),
            &mut Fitting::default(),
            std::time::Instant::now(),
        );
        fs::remove_dir_all(slice.parent().unwrap()).unwrap();
        assert_eq!(
            ranked[0].rank.floor,
            focus::FLOOR,
            "the unit Joel is at keeps its floor: past a window's own, the scope claims as a \
             stray does, after it"
        );
    }

    #[test]
    fn a_window_paging_out_gives_the_units_its_room_only_after_a_minute() {
        const MIB: u64 = 1 << 20;
        let unit = "pi-conversation-b@1.service";
        let slice = slice_with(
            "fit-peak",
            3072 * MIB,
            &[
                ("kitty-1-1.scope", 2048 * MIB, "2147483648"),
                (unit, 2048 * MIB, "0"),
            ],
        );
        let viewed = hosts::Signs {
            viewed: 1,
            current: Some(2048 * MIB),
            ..hosts::Signs::default()
        };
        let mut fitting = Fitting::default();
        let start = std::time::Instant::now();
        let mut floors = Vec::new();
        for (secs, window) in [(0, 2048), (30, 512), (61, 512)] {
            fs::write(
                slice.join("kitty-1-1.scope/memory.current"),
                (window * MIB).to_string(),
            )
            .unwrap();
            let mut ranked = [ranked_in(&slice, unit, 0, 2048 * MIB, viewed)];
            let now = start + Duration::from_secs(secs);
            fit_floors(
                &mut ranked,
                &["kitty-".to_owned()],
                &hosts::Hosts::default(),
                &mut fitting,
                now,
            );
            floors.push(ranked[0].rank.floor / MIB);
        }
        fs::remove_dir_all(slice.parent().unwrap()).unwrap();
        assert_eq!(
            floors,
            [1024, 1024, 2048],
            "the window's dip inside the minute keeps the unit's floor where it was, and once \
             the minute is out the unit grows into the room"
        );
    }

    #[test]
    fn a_sessions_scope_is_never_a_stray_whoever_started_it() {
        let under = std::env::temp_dir().join(format!("windows-stay-{}", std::process::id()));
        for scope in [
            "kitty-1-1.scope",
            "mycelium-pi-815d37ae.scope",
            "run-u7.scope",
        ] {
            fs::create_dir_all(under.join(scope)).unwrap();
        }
        let given = super::settings(
            "--under agents.slice --weigh mycelium-pi-"
                .split_whitespace()
                .map(str::to_owned),
        )
        .unwrap();
        let found = strays(&under, &given.windows());
        fs::remove_dir_all(&under).unwrap();
        assert_eq!(
            found,
            [under.join("run-u7.scope")],
            "a window's scope was taken for work that strayed from jobs, or a stray was missed"
        );
    }

    #[test]
    fn a_scope_started_from_a_terminal_stays() {
        let starter = |pid: u32| (pid == 5).then(|| "/app.slice/kitty-1-1.scope".to_owned());
        assert_eq!(returns_to(&scope(), starter, "/jobs.slice"), None);
        let lookalike = |pid: u32| (pid == 5).then(|| "/jobs.slicer/x.service".to_owned());
        assert_eq!(returns_to(&scope(), lookalike, "/jobs.slice"), None);
    }

    #[test]
    fn a_scope_with_limits_of_its_own_is_left_alone() {
        let defaults = |file: &str| match file {
            "cpu.max" => Some("max 100000\n".to_owned()),
            "cpu.weight" => Some("100\n".to_owned()),
            "io.max" => Some(String::new()),
            "pids.max" => Some("76479\n".to_owned()),
            _ => Some("max\n".to_owned()),
        };
        assert!(unlimited(defaults));
        assert!(unlimited(|_| None));
        let capped = |file: &str| (file == "memory.max").then(|| "1073741824\n".to_owned());
        assert!(!unlimited(capped));
        let quota = |file: &str| (file == "cpu.max").then(|| "50000 100000\n".to_owned());
        assert!(!unlimited(quota));
    }

    #[test]
    fn only_what_is_still_in_the_cgroup_is_moved() {
        // 41 put itself in a scope of its own since the sample; 42 exited.
        let now = |pid: u32| match pid {
            40 | 43 => Some("/jobs.slice/jobs.service".to_owned()),
            41 => Some("/app.slice/kept.scope".to_owned()),
            _ => None,
        };
        assert_eq!(
            still_in(&[40, 41, 42, 43], "jobs.slice/jobs.service", now),
            [40, 43]
        );
        let lookalike = |_| Some("/jobs.slice/jobs.service-x".to_owned());
        assert_eq!(
            still_in(&[40], "jobs.slice/jobs.service", lookalike),
            [] as [u32; 0]
        );
    }

    #[test]
    fn a_group_whose_leader_left_can_still_move() {
        let frame = |cpu: u64| vec![proc(10, 1, 10, "zsh", 0), proc(31, 1, 30, "cc1", cpu)];
        let mut sorter = Sorter::default();
        let moves = looks(&mut sorter, &[frame(0), frame(90), frame(180)]);
        assert_eq!(moves[2].len(), 1);
        assert_eq!(moves[2][0].pids, vec![31]);
    }

    // jobs.service as two sessions' commands leave it: the holder, a shell
    // pi 900 wrote there with the build it started, a subagent's pi with
    // its own shell, and an orphan the user manager took in.
    fn jobs_service() -> Vec<Sample> {
        vec![
            proc(5, 2, 5, "sleep", 0),
            proc(40, 900, 40, "bash", 1),
            proc(41, 40, 40, "cargo", 90),
            proc(42, 41, 40, "rustc", 300),
            proc(50, 901, 50, "pi", 20),
            proc(51, 50, 51, "bash", 1),
            proc(60, 2, 60, "git", 5),
        ]
    }

    #[test]
    fn each_command_written_into_jobs_is_a_piece_with_what_it_started() {
        let pieces = pieces(&jobs_service(), Some(5));
        let trees: Vec<(u32, Vec<u32>)> = pieces
            .iter()
            .map(|piece| (piece.root, piece.pids.clone()))
            .collect();
        assert_eq!(
            trees,
            vec![(40, vec![40, 41, 42]), (50, vec![50, 51]), (60, vec![60])]
        );
        assert_eq!(pieces[0].comm, "bash");
        assert_eq!(pieces[0].ppid, 900);
    }

    #[test]
    fn a_tree_gets_its_scope_once_it_has_run_a_second() {
        assert!(!settled(1000, Some(1000)));
        assert!(!settled(1000, Some(1099)));
        assert!(settled(1000, Some(1100)));
        assert!(settled(1000, None));
    }

    #[test]
    fn the_holder_stays_however_it_looks() {
        let roots: Vec<u32> = pieces(&jobs_service(), Some(5))
            .iter()
            .map(|piece| piece.root)
            .collect();
        assert!(!roots.contains(&5), "{roots:?}");
        // An orphan shares the holder's parent, so only the unit's word
        // tells them apart.
        assert!(roots.contains(&60), "{roots:?}");
    }

    #[test]
    fn a_work_scope_goes_in_the_slice_its_unit_is_in() {
        assert_eq!(
            slice_and_unit("jobs.slice/jobs.service"),
            Some(("jobs.slice/jobs.service", "jobs.slice", "jobs.service"))
        );
        assert_eq!(
            slice_and_unit("jobs.slice/jobs-awaited.slice/awaited.service"),
            Some((
                "jobs.slice/jobs-awaited.slice/awaited.service",
                "jobs-awaited.slice",
                "awaited.service"
            ))
        );
        assert_eq!(slice_and_unit("jobs.service"), None);
        assert_eq!(slice_and_unit("jobs.slice/"), None);
    }

    #[test]
    fn a_work_scope_goes_in_the_slice_named_for_it() {
        assert_eq!(
            slice_and_unit("jobs.slice/jobs.service=jobs-work.slice"),
            Some(("jobs.slice/jobs.service", "jobs-work.slice", "jobs.service"))
        );
        assert_eq!(slice_and_unit("jobs.slice/jobs.service=work"), None);
    }

    #[test]
    fn only_its_own_scopes_take_a_straggler() {
        assert!(made_here("/jobs.slice/work-40-1234.scope"));
        assert!(made_here("/jobs.slice/jobs-awaited.slice/work-7-1.scope"));
        assert!(!made_here("/jobs.slice/jobs.service"));
        assert!(!made_here("/app.slice/kitty-1-2.scope"));
        assert!(!made_here("/jobs.slice/work-40-1234.scope/inner"));
    }

    #[test]
    fn a_scopes_line_reads_its_parent_from_the_process_table() {
        // This test's own process stands in for a live parent, and a pid
        // past the kernel's most for one that has gone. Its cgroup is
        // whatever the runner gives it, none on a machine without the
        // unified hierarchy, and a manager it isn't under stands for a
        // parent outside the account.
        let pid = std::process::id();
        let piece = |ppid| Piece {
            root: 10,
            ppid,
            comm: "sh".to_owned(),
            start: 1,
            pids: vec![10],
        };
        let comm = whose::program(&fs::read(format!("/proc/{pid}/comm")).unwrap());
        let own = cgroup_of(pid, "");
        let outside = ", outside the account or its cgroup unread";
        let line = |manager| {
            scoped_line(
                &piece(pid),
                "work-10-1.scope",
                "j.slice",
                "jobs.service",
                Some(b"PI_SESSION_ID=s1\0PI_QUEST=QEST-1\0".as_slice()),
                manager,
            )
        };
        let started = format!(
            "Gave \"sh\" (10) work-10-1.scope in j.slice, from jobs.service, started by \"{}\" \
             ({pid})",
            comm.escape_default()
        );
        let claims = "; its environment names session s1, quest QEST-1.";
        let inside = own.as_ref().map_or_else(
            || outside.to_owned(),
            |own| format!(" in \"{}\"", whose::shortened(own).escape_default()),
        );
        assert_eq!(line(""), format!("{started}{inside}{claims}"));
        assert_eq!(
            line("/no-manager-here"),
            format!("{started}{outside}{claims}")
        );
        let gone = scoped_line(
            &piece(u32::MAX),
            "work-10-1.scope",
            "j.slice",
            "jobs.service",
            None,
            "",
        );
        assert_eq!(
            gone,
            format!(
                "Gave \"sh\" (10) work-10-1.scope in j.slice, from jobs.service, started by {}, \
                 since gone; its environment was unread.",
                u32::MAX
            )
        );
    }

    #[test]
    fn a_scope_is_asked_for_with_its_slice_every_process_a_short_stop_and_no_trace_if_it_fails() {
        let args = scope_call("work-40-7.scope", "jobs.slice", "bash (40)", &[40, 41, 42]);
        let tail: Vec<&str> = args[6..].iter().map(String::as_str).collect();
        assert_eq!(
            tail,
            vec![
                "StartTransientUnit",
                "ssa(sv)a(sa(sv))",
                "work-40-7.scope",
                "fail",
                "6",
                "Slice",
                "s",
                "jobs.slice",
                "Description",
                "s",
                "bash (40)",
                "CollectMode",
                "s",
                "inactive-or-failed",
                "SendSIGHUP",
                "b",
                "true",
                "TimeoutStopUSec",
                "t",
                "5000000",
                "PIDs",
                "au",
                "3",
                "40",
                "41",
                "42",
                "0",
            ]
        );
        assert_eq!(&args[..3], ["--user", "--quiet", "call"]);
    }
}
