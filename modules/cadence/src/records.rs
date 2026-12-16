//! The raw records the card and the watch read, each parsed from the text
//! its source writes, so the parsing is tested without the machine.
//!
//! Long because nearly half of it is the tests of how each record's text
//! is read, each a sample of what its source writes beside the reader
//! it pins: split by record, the readers would sit apart from the
//! formats they share, such as the follower's lines.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

/// One merge to core's main.
#[derive(Debug, Clone, PartialEq)]
pub struct Merge {
    pub sha: String,
    /// When it merged, in seconds since the epoch.
    pub at: i64,
    /// The pull request it merged, when its subject names one.
    pub pr: Option<u32>,
    /// When its branch's last commit was made, which a change's own checks
    /// and review run from.
    pub last_commit: Option<i64>,
    /// The files it changed against main before it.
    pub files: Vec<String>,
}

impl Merge {
    /// What the card calls it.
    #[must_use]
    pub fn name(&self) -> String {
        self.pr
            .map_or_else(|| self.sha.chars().take(8).collect(), |n| format!("#{n}"))
    }

    /// Whether it changed only tests and docs, which no machine runs.
    #[must_use]
    pub fn tests_only(&self) -> bool {
        !self.files.is_empty() && self.files.iter().all(|f| tests_or_docs(f))
    }

    /// Whether all it changed that a machine runs reaches a session by
    /// the harness's install alone: files of core's harness folder that
    /// no system builds from. A switch brings a session none of them, so
    /// the wait for one says nothing of such a merge, and the hour judges
    /// it by the harness installed (`hour/measures/misses/running`).
    #[must_use]
    pub fn install_only(&self) -> bool {
        let mut run = self.files.iter().filter(|f| !tests_or_docs(f)).peekable();
        run.peek().is_some() && run.all(|f| installed(f))
    }

    /// Whether a switch is what puts it on the machine: it changed
    /// something a machine runs, outside what the harness's install alone
    /// brings.
    #[must_use]
    pub fn switched_on(&self) -> bool {
        !self.tests_only() && !self.install_only()
    }

    /// Whether it touched what boots or installs a machine, whose VM tests
    /// run whole before a merge, so its time to merge is measured apart.
    #[must_use]
    pub fn boot(&self) -> bool {
        self.files.iter().any(|f| boot(f))
    }
}

/// What git is asked for the files each merge to main changed, those
/// the merge and main before it differ by, of the merges `since`, the
/// `--since=` word they were listed with, picks: one log for them all,
/// a NUL and a merge's name before its files. A file moved is named
/// where it was and where it went: git's one name for a move, where it
/// went, would read a file moved out of what a system builds as one the
/// harness's install alone brings, and one moved out of a test as never
/// having run. Asked of each merge by a git of its own, the 745 merges
/// of 16 December were 745 gits every tick.
#[must_use]
pub fn changed_each(since: &str) -> [&str; 9] {
    [
        "log",
        "--first-parent",
        "--merges",
        since,
        "--diff-merges=first-parent",
        "--no-renames",
        "--name-only",
        "--format=%x00%H",
        "main",
    ]
}

/// Each merge's files from [`changed_each`]'s log, by the merge's name:
/// a merge that changed no file is there with none.
#[must_use]
pub fn parse_changed(log: &str) -> BTreeMap<String, Vec<String>> {
    log.split('\0')
        .filter_map(|merge| {
            let mut lines = merge.lines().filter(|line| !line.is_empty());
            let sha = lines.next()?.to_owned();
            Some((sha, lines.map(str::to_owned).collect()))
        })
        .collect()
}

/// When each commit was made, by its name, from `git log --format='%H
/// %ct'`.
#[must_use]
pub fn parse_times(log: &str) -> BTreeMap<String, i64> {
    log.lines()
        .filter_map(|line| {
            let (sha, at) = line.split_once(' ')?;
            Some((sha.to_owned(), at.parse().ok()?))
        })
        .collect()
}

/// What git is asked for the merges to main `core` doesn't hold, of
/// those `since`, the `--since=` word they were listed with, picks:
/// each of them `core` doesn't descend from, by name.
#[must_use]
pub fn lacked<'a>(since: &'a str, core: &'a str) -> [&'a str; 8] {
    [
        "log",
        "--first-parent",
        "--merges",
        since,
        "--format=%H",
        "main",
        "--not",
        core,
    ]
}

/// Whether `core` is a commit's name in hex, all git is ever asked of: a
/// look's core is a word from a journal, and one that opens with a dash
/// is an option to git's log, which writes a file where `--output=`
/// says.
fn names_a_commit(core: &str) -> bool {
    !core.is_empty() && core.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// For each of `merges`, the first of `looks`, at or after the merge,
/// whose core holds it. `lacked` says which of the merges a core doesn't
/// hold, none where git couldn't say, and is asked once for each core a
/// look that could count built, however many merges and looks name it;
/// a core it couldn't say of holds nothing, and neither does one that
/// names no commit, which it is never asked of. Asked of each merge and
/// look in turn, a day of 745 merges cost a tick some 1,500 gits that
/// each walked main's history, 14 to 18 s of processor every five
/// minutes (16 December).
#[must_use]
pub fn landed_on(
    merges: &[Merge],
    looks: &[Look],
    mut lacked: impl FnMut(&str) -> Option<BTreeSet<String>>,
) -> Vec<Option<Look>> {
    let mut said: BTreeMap<&str, Option<BTreeSet<String>>> = BTreeMap::new();
    merges
        .iter()
        .map(|merge| {
            looks
                .iter()
                .find(|&look| {
                    look.at >= merge.at
                        && said
                            .entry(look.core.as_str())
                            .or_insert_with(|| {
                                names_a_commit(&look.core)
                                    .then(|| lacked(&look.core))
                                    .flatten()
                            })
                            .as_ref()
                            .is_some_and(|without| !without.contains(&merge.sha))
                })
                .cloned()
        })
        .collect()
}

fn tests_or_docs(path: &str) -> bool {
    path.starts_with("tests/")
        || path.starts_with("docs/")
        || std::path::Path::new(path)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("md"))
        || path.starts_with("check-descriptions/")
        || path == "checks.nix"
        || path.ends_with("/checks.nix")
        || path.contains("/tests/")
        || path.contains("/test/")
}

/// Whether `path` is a file of core's harness folder that no system
/// builds from: `modules/pi/fence-run/harness.nix` copies the rest of
/// the folder into a system's own programs, pi-fence and the reader of a
/// session's log, and holds both to reach none of these folders. They
/// are named, and not the copy, so a folder the harness gains waits on a
/// switch until it is named here, as every merge did before. The days'
/// count of what reached him cuts wider, on purpose: there a merge to
/// any of the folder alone is his install's (`axes/landings/mirror.rs`),
/// since it counts each change once, by the first way it reached him,
/// where this asks whether any of it waits on a switch.
fn installed(path: &str) -> bool {
    const INSTALLED: [&str; 6] = [
        "extensions/",
        "host/",
        "skills/",
        "docs/",
        "packs/",
        "verbs/",
    ];
    path.strip_prefix("harness/")
        .is_some_and(|below| INSTALLED.iter().any(|folder| below.starts_with(folder)))
}

fn boot(path: &str) -> bool {
    const AREAS: [&str; 11] = [
        "boot",
        "initrd",
        "kernel",
        "disk",
        "luks",
        "tpm",
        "secure-boot",
        "install",
        "stick",
        "greeter",
        "lock",
    ];
    path.starts_with("hardware/")
        || path == "flake.lock"
        || path.starts_with("modules/nix-offload")
        || path
            .strip_prefix("modules/")
            .is_some_and(|rest| AREAS.iter().any(|area| rest.starts_with(area)))
}

/// Merges from `git log --first-parent --merges --format='%H %ct %P %s'`:
/// the sha, when it merged, its two parents and its subject, with neither
/// the last commit's time nor the files filled in.
#[must_use]
pub fn parse_merges(log: &str) -> Vec<(Merge, String, String)> {
    log.lines()
        .filter_map(|line| {
            let mut words = line.splitn(5, ' ');
            let sha = words.next()?.to_owned();
            let at = words.next()?.parse().ok()?;
            let main = words.next()?.to_owned();
            let branch = words.next()?.to_owned();
            let subject = words.next().unwrap_or_default();
            let pr = subject
                .split_once('#')
                .and_then(|(_, rest)| rest.split(|c: char| !c.is_ascii_digit()).next())
                .and_then(|digits| digits.parse().ok());
            let merge = Merge {
                sha,
                at,
                pr,
                last_commit: None,
                files: Vec::new(),
            };
            Some((merge, main, branch))
        })
        .collect()
}

/// One look the follower took at main: a switch, or a build that came out
/// as what the machine already runs, which puts a merge on as surely.
#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    pub at: i64,
    /// The core it built.
    pub core: String,
    /// Whether it switched the machine, rather than finding it unchanged.
    pub switched: bool,
}

/// The follower's state now, from its journal.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Follower {
    pub looks: Vec<Look>,
    /// When its newest ask began, while it hasn't ended.
    pub going: Option<i64>,
    /// Whether its newest answer put a switch off for a meeting or a call,
    /// a wait chosen rather than a fault.
    pub meeting: bool,
    /// When the first of the updates failing since the last that ended
    /// well failed, and why the newest did, while none has ended well.
    pub failed: Option<(i64, String)>,
    /// When an update was refused for a daemon whose restart waits for a
    /// hold, and why, until an update ends otherwise. The follower asks no
    /// more after one, so only a person's ask with a hold sent moves the
    /// machine on.
    pub held: Option<(i64, String)>,
}

/// How update-to-main's refusal for a daemon whose restart waits for a hold
/// begins, as its update.rs says it (`NEEDS_HOLD`).
pub const NEEDS_HOLD: &str = "switching would change";

/// A line update-to-main writes as it goes, saying the step it reached.
#[derive(Deserialize)]
struct Said {
    step: Option<String>,
    followed: Option<Followed>,
    why: Option<String>,
}

#[derive(Deserialize)]
struct Followed {
    core: Option<String>,
}

/// The core an ask names, from the rest of a journal line after its stamp:
/// only where its message opens with `asking at` (a stamp of its own
/// before it allowed), so a line quoting another's words, as a door's why
/// may, isn't read as an ask, and only the `core@` head, so a system
/// named after it isn't read as part of the core.
fn asked_core(rest: &str) -> Option<&str> {
    let (_, said) = rest.split_once(": ")?;
    let heads = said
        .strip_prefix("asking at ")
        .or_else(|| said.split_once(' ')?.1.strip_prefix("asking at "))?;
    heads
        .split_whitespace()
        .find_map(|head| head.strip_prefix("core@"))
}

/// The follower's looks from `journalctl -u update-to-main-follows -o
/// short-unix`. An ask names the core main stood at, as `asking at
/// [@<zone commit>] core@<sha>`, and the step that ends it names the core it
/// built, which wins: main can move between the two.
#[must_use]
pub fn parse_follower(journal: &str) -> Follower {
    let mut follower = Follower::default();
    let mut asked: Option<(i64, String)> = None;
    for line in journal.lines() {
        let Some((stamp, rest)) = line.split_once(' ') else {
            continue;
        };
        let Ok(at) = stamp.parse::<f64>() else {
            continue;
        };
        #[expect(clippy::cast_possible_truncation, reason = "a time in seconds")]
        let at = at as i64;
        if let Some(core) = asked_core(rest) {
            asked = Some((at, core.to_owned()));
            follower.going = Some(at);
            continue;
        }
        let Some(brace) = rest.find('{') else {
            continue;
        };
        if rest.contains("a meeting or a call") {
            follower.meeting = true;
        } else if rest[brace..].contains("\"step\"") {
            follower.meeting = false;
        }
        let Ok(step) = serde_json::from_str::<Said>(&rest[brace..]) else {
            continue;
        };
        match step.step.as_deref() {
            Some("done" | "unchanged") => {
                follower.failed = None;
                follower.held = None;
            }
            Some("failed") => {
                let first = follower.failed.as_ref().map_or(at, |(first, _)| *first);
                follower.failed = Some((first, step.why.clone().unwrap_or_default()));
                follower.held = None;
            }
            Some("refused") => {
                if let Some(why) = step.why.as_ref().filter(|why| why.starts_with(NEEDS_HOLD)) {
                    follower.held = Some((at, why.clone()));
                }
            }
            _ => {}
        }
        let ended = matches!(
            step.step.as_deref(),
            Some("done" | "unchanged" | "failed" | "refused")
        );
        if let Some((_, core)) = asked.as_ref().filter(|_| ended) {
            let built = step
                .followed
                .and_then(|f| f.core)
                .unwrap_or_else(|| core.clone());
            match step.step.as_deref() {
                Some("done") => follower.looks.push(Look {
                    at,
                    core: built,
                    switched: true,
                }),
                Some("unchanged") => follower.looks.push(Look {
                    at,
                    core: built,
                    switched: false,
                }),
                _ => {}
            }
            asked = None;
            follower.going = None;
        }
    }
    follower
}

/// Every update's look at main from `journalctl -u update-to-main.service -o
/// short-unix`, whoever asked for it. The service ends each update with a
/// done or unchanged step naming the core it followed, the follower's and a
/// person's alike, while the follower's own journal holds only its asks.
/// On 9 November a switch by hand with a hold given put three merges on at
/// 19:59, and a card read from the follower alone said none had a switch.
#[must_use]
pub fn parse_looks(journal: &str) -> Vec<Look> {
    let mut looks = Vec::new();
    for line in journal.lines() {
        let Some((stamp, rest)) = line.split_once(' ') else {
            continue;
        };
        let (Ok(at), Some(brace)) = (stamp.parse::<f64>(), rest.find('{')) else {
            continue;
        };
        let Ok(step) = serde_json::from_str::<Said>(&rest[brace..]) else {
            continue;
        };
        let switched = match step.step.as_deref() {
            Some("done") => true,
            Some("unchanged") => false,
            _ => continue,
        };
        let Some(core) = step.followed.and_then(|f| f.core) else {
            continue;
        };
        #[expect(clippy::cast_possible_truncation, reason = "a time in seconds")]
        let at = at as i64;
        looks.push(Look { at, core, switched });
    }
    looks
}

/// The look a boot took: when the machine booted at `boot_at` into
/// `booted`, the system an update was switching to when it was cut short,
/// that update's core went on at the boot. On 14 November Joel rebooted
/// at 22:22 mid-switch to core 7679bd7c, the update never wrote done, and
/// the card listed six merges running on his machine as not on yet.
#[must_use]
pub fn boot_look(journal: &str, booted: &str, boot_at: i64) -> Option<Look> {
    let mut asked: Option<&str> = None;
    let mut into = None;
    for line in journal.lines() {
        let Some((stamp, rest)) = line.split_once(' ') else {
            continue;
        };
        // short-unix stamps carry microseconds; whole seconds will do.
        let Ok(at) = stamp.split('.').next().unwrap_or(stamp).parse::<i64>() else {
            continue;
        };
        if let Some((_, core)) = rest.split_once("asks for an update with core at ") {
            asked = Some(core.trim());
        } else if let Some((_, system)) = rest.split_once("switching to system configuration ")
            && system.trim() == booted
            && at < boot_at
        {
            into = asked;
        }
    }
    into.map(|core| Look {
        at: boot_at,
        core: core.to_owned(),
        switched: true,
    })
}

/// When the machine booted, from `/proc/stat`'s `btime`.
#[must_use]
pub fn boot_time(stat: &str) -> Option<i64> {
    stat.lines()
        .find_map(|line| line.strip_prefix("btime "))?
        .trim()
        .parse()
        .ok()
}

impl Follower {
    /// Takes every update's looks, from the service's journal, over the
    /// follower's own, which are some of them. A hold the follower met
    /// before the newest look is over: only a person's ask with a hold sent
    /// moves the machine on after one, and that look is it. None at all
    /// keeps the follower's: an account outside the groups that read the
    /// system's journal is told nothing, and its follower still knows its own.
    pub fn saw(&mut self, looks: Vec<Look>) {
        if looks.is_empty() {
            return;
        }
        let newest = looks.iter().map(|look| look.at).max();
        if let (Some((held, _)), Some(newest)) = (&self.held, newest)
            && *held < newest
        {
            self.held = None;
        }
        self.looks = looks;
    }
}

/// One run nix-offload sent to a builder.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct Run {
    pub at: i64,
    #[serde(default)]
    pub on: String,
    #[serde(default)]
    pub seconds: f64,
    /// How long it waited for room on a builder, when recorded.
    pub waited: Option<f64>,
    #[serde(default)]
    pub status: i64,
    /// What it built from: `github:<owner>/<repo>/<commit>` for a pinned
    /// commit, `.` for a checkout as it stood.
    #[serde(default)]
    pub flake: String,
    /// What it was asked to build: most often checks, as
    /// `checks.x86_64-linux.<name>`, but any attribute or derivation, such
    /// as run-subtests' `legacyPackages.x86_64-linux.subtests`.
    #[serde(default)]
    pub attributes: Vec<String>,
}

impl Run {
    /// Whether it ran on a VM builder.
    #[must_use]
    pub fn vm(&self) -> bool {
        self.on.contains("vm")
    }
}

/// The runs in `there.jsonl` since `since`, a line that isn't one skipped.
#[must_use]
pub fn parse_runs(text: &str, since: i64) -> Vec<Run> {
    text.lines()
        .filter_map(|line| serde_json::from_str::<Run>(line).ok())
        .filter(|run| run.at >= since)
        .collect()
}

/// A pressure file's `some` average over five minutes, in percent.
#[must_use]
pub fn avg300(pressure: &str) -> Option<f64> {
    pressure
        .lines()
        .find(|line| line.starts_with("some"))?
        .split_whitespace()
        .find_map(|field| field.strip_prefix("avg300="))?
        .parse()
        .ok()
}

/// The account's service manager's cgroup, from a process's own
/// `/proc/self/cgroup` line: the folder under `/sys/fs/cgroup` that holds
/// the slices Joel's apps and session run in, beside the agents' jobs.
#[must_use]
pub fn account(cgroup: &str) -> Option<String> {
    let path = cgroup.lines().find_map(|line| line.strip_prefix("0::"))?;
    let end = path.find(".service").filter(|_| path.contains("/user@"))?;
    Some(format!("/sys/fs/cgroup{}", &path[..end + ".service".len()]))
}

/// Memory available and swap in use, in GiB, from `/proc/meminfo`.
#[must_use]
pub fn memory(meminfo: &str) -> (f64, f64) {
    let kib = |name: &str| -> f64 {
        meminfo
            .lines()
            .find_map(|line| line.strip_prefix(name))
            .and_then(|rest| rest.trim_start_matches(':').split_whitespace().next())
            .and_then(|n| n.parse::<f64>().ok())
            .unwrap_or(0.0)
    };
    let gib = 1024.0 * 1024.0;
    let available = kib("MemAvailable") / gib;
    let swap = (kib("SwapTotal") - kib("SwapFree")) / gib;
    (available, swap)
}

/// When the newest machine-wide out-of-memory kill was, from the kernel's
/// journal as `journalctl -k -o short-unix` writes it, leaving out a
/// cgroup's own limit, which kills inside it and restarts no week.
#[must_use]
pub fn last_machine_oom_kill(kernel: &str) -> Option<i64> {
    kernel
        .lines()
        .filter(|line| line.contains("oom-kill:") && !line.contains("CONSTRAINT_MEMCG"))
        .filter_map(|line| line.split_once(' ')?.0.parse::<f64>().ok())
        .map(|at| {
            #[expect(clippy::cast_possible_truncation, reason = "a time in seconds")]
            let at = at as i64;
            at
        })
        .max()
}

/// The net's place from its `state.json`: the head its round tests, and
/// true, or between rounds the last head it saw, and false.
#[must_use]
pub fn net_round(state: &str) -> Option<(String, bool)> {
    #[derive(Deserialize)]
    struct State {
        round: Option<String>,
        seen: Option<String>,
    }
    let state = serde_json::from_str::<State>(state).ok()?;
    match state.round {
        Some(round) => Some((round, true)),
        None => state.seen.map(|seen| (seen, false)),
    }
}

/// One of the net's holds on switching, from its `hold.json`: the test
/// a merge broke, and the merge by its pull request where the net found
/// one, and by its commit where the hold names it. The net reverts
/// nothing and tells the break to whoever merged since, so a hold says
/// no word of a revert and stands until its test passes again; the
/// words a net that reverted wrote are read no more, since no machine
/// runs one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetHold {
    pub at: i64,
    pub test: String,
    pub bad_pr: Option<u64>,
    /// The merge's commit, its first nine letters and digits, where the
    /// hold names one that reads as a commit.
    pub bad: Option<String>,
}

/// The most of a held test's name that is kept, in characters: a check
/// on main names it, and its name goes whole into the alarm's key and
/// its words.
const TEST_AT_MOST: usize = 120;

/// The holds that stop switches, the one a switch reads first, from
/// `hold`, the text of the net's `hold.json`. The net keeps them as one:
/// the first with the next as an object under its `behind`, and so on,
/// those that let switches through last. Read as the first alone, a
/// second break held behind it was said to no one until the first was
/// mended. One whose search couldn't tell which merge broke its test,
/// or whose merge the machine already runs, lets switches through and
/// is no hold on them: read as one, it was said to keep every merge off
/// the machine. One naming no test, or not when it began, is passed
/// over, and those behind it still read. None where `hold` is no JSON
/// object: text that can't be read says neither that main is held nor
/// that it is not, and read as no hold it ended a standing hold's
/// question as mended.
#[must_use]
pub fn net_holds(hold: &str) -> Option<Vec<NetHold>> {
    use serde_json::Value;
    let mut holds = Vec::new();
    let first = serde_json::from_str::<Value>(hold).ok();
    let mut next = Some(first.filter(Value::is_object)?);
    // The chain is parsed text, so it ends.
    while let Some(hold) = next.filter(Value::is_object) {
        let stops = hold["unsettled"] != true && hold["already_runs"] != true;
        let named = (hold["at"].as_i64(), hold["test"].as_str());
        if let (true, (Some(at), Some(test))) = (stops, named) {
            let bad = hold["bad"].as_str().filter(|bad| {
                (7..=64).contains(&bad.len()) && bad.bytes().all(|b| b.is_ascii_hexdigit())
            });
            holds.push(NetHold {
                at,
                test: test.chars().take(TEST_AT_MOST).collect(),
                bad_pr: hold["bad_pr"].as_u64(),
                bad: bad.map(|bad| bad.chars().take(9).collect()),
            });
        }
        next = hold.get("behind").cloned();
    }
    Some(holds)
}

/// The net's holds as its `hold.json` was `read`: none held where no
/// file is there, since the net writes it whole and removes it once no
/// hold stops switches, and why they went unread where the read failed
/// any other way, its text is no JSON object, or it names no hold that
/// stops switches. The net keeps the file only while its first hold
/// stops them, so one there that names none wasn't read as the net
/// wrote it: read as the net holding nothing, an object cadence
/// couldn't make a hold of ended every standing hold's question as
/// mended.
///
/// # Errors
///
/// Fails, saying why, when the file is there and couldn't be read as
/// the net's holds.
pub fn net_holds_read(read: std::io::Result<String>) -> Result<Vec<NetHold>, String> {
    match read {
        Ok(text) => match net_holds(&text) {
            None => Err("it holds no JSON object".to_owned()),
            Some(holds) if holds.is_empty() => Err(NAMES_NO_HOLD.to_owned()),
            Some(holds) => Ok(holds),
        },
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(err) => Err(err.to_string()),
    }
}

/// Why a `hold.json` that is there and names no hold cadence can read
/// as stopping switches went unread.
const NAMES_NO_HOLD: &str = "it names no hold that stops switches";

/// What the net's `hold.json` said of main at one read. Unread is
/// neither held nor not, so each reader says which it takes it as:
/// handed on as no holds, an unread tick said a merge a hold kept off
/// the machine as a switch stuck, and every reader had to remember a
/// second field to know better.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NetHolds {
    /// The holds that stop switches, the one a switch reads first: none
    /// where the net holds nothing.
    Read(Vec<NetHold>),
    /// Why they couldn't be read, after the file they are kept in.
    Unread(String),
}

impl Default for NetHolds {
    fn default() -> Self {
        Self::Read(Vec::new())
    }
}

impl NetHolds {
    /// The holds as the file at `path` was `read` (see
    /// [`net_holds_read`]), its path before why where they went unread,
    /// so whoever is told can look at the file.
    #[must_use]
    pub fn read_from(path: &std::path::Path, read: std::io::Result<String>) -> Self {
        match net_holds_read(read) {
            Ok(holds) => Self::Read(holds),
            Err(why) => Self::Unread(format!("{}: {why}", path.display())),
        }
    }

    /// The holds, where they were read.
    #[must_use]
    pub fn known(&self) -> Option<&[NetHold]> {
        match self {
            Self::Read(holds) => Some(holds),
            Self::Unread(_) => None,
        }
    }

    /// Why the holds went unread, where they did.
    #[must_use]
    pub fn unread(&self) -> Option<&str> {
        match self {
            Self::Read(_) => None,
            Self::Unread(why) => Some(why),
        }
    }
}

/// When the net last found a hold on the machine starting nothing, from
/// its `held.json`, which it writes each time it looks and leaves once the
/// hold ends, so its `at` is when the hold was last seen standing.
#[must_use]
pub fn net_held(held: &str) -> Option<i64> {
    serde_json::from_str::<serde_json::Value>(held).ok()?["at"].as_i64()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The net's file as it writes it: each hold an object, the next
    /// under the one before's `behind`.
    #[test]
    fn the_nets_holds_are_read_down_their_chain_each_with_its_test_and_its_merge() {
        let hold = |at: i64, test: &str, bad: &str, pr: Option<u64>| NetHold {
            at,
            test: test.into(),
            bad_pr: pr,
            bad: Some(bad.into()),
        };
        let kept = serde_json::json!({
            "at": 1_794_024_062, "test": "vm-a", "bad": "c2100f3a9e51b7", "bad_pr": 20591,
            "since": "ab12", "failed_at": "cd34", "already_runs": false,
            "behind": {
                "at": 1_794_024_500, "test": "vm-b", "bad": "0123456789abcdef",
                "bad_pr": null, "already_runs": false,
                "behind": {
                    "test": "vm-nameless-when", "bad": "feedfacefeed",
                    "behind": {
                        "at": 1_794_025_000, "test": "vm-c", "bad": "abcdef012",
                        "bad_pr": 20602,
                        "behind": {
                            "at": 1_794_025_100, "test": "vm-d", "bad": null,
                            "unsettled": true,
                            "behind": {
                                "at": 1_794_025_200, "test": "vm-e", "bad": "abcdef012",
                                "bad_pr": 20602, "already_runs": true,
                            },
                        },
                    },
                },
            },
        });
        assert_eq!(
            net_holds(&kept.to_string()).unwrap_or_default(),
            [
                hold(1_794_024_062, "vm-a", "c2100f3a9", Some(20591)),
                hold(1_794_024_500, "vm-b", "012345678", None),
                hold(1_794_025_000, "vm-c", "abcdef012", Some(20602)),
            ],
            "a hold behind the first went unread, or one that lets switches through, or \
             names not when it began, was read as a hold on them"
        );
        assert_eq!(
            net_held("{\"at\":1794602830,\"why\":\"a reboot\"}"),
            Some(1_794_602_830),
            "when the net last found the machine held wasn't read"
        );
        assert_eq!(net_held(""), None, "no hold seen was read as one");
    }

    /// What a hold says of its merge and its test is another's words:
    /// kept only where it reads as what it's said to be.
    #[test]
    fn a_hold_keeps_only_what_reads_as_a_commit_a_pull_request_and_a_tests_name() {
        // What reads as no commit isn't said as one, whether words, too
        // few letters and digits or too many, and words where the pull
        // request's number goes name none.
        let long = "a".repeat(65);
        for bad in ["merge it", "c2100f", long.as_str()] {
            let odd = serde_json::json!({"at": 1, "test": "vm-a", "bad": bad, "bad_pr": "7"});
            assert_eq!(
                net_holds(&odd.to_string()).unwrap_or_default(),
                [NetHold {
                    at: 1,
                    test: "vm-a".into(),
                    bad_pr: None,
                    bad: None,
                }],
                "{bad:?} is no commit, or \"7\" no pull request, and was kept as the merge"
            );
        }
        // A test's name goes whole into a key and a sentence, so only
        // its first hundred and twenty characters are kept.
        let wordy = serde_json::json!({"at": 1, "test": "v".repeat(121)});
        assert_eq!(
            net_holds(&wordy.to_string()).map(|holds| holds[0].test.clone()),
            Some("v".repeat(120)),
            "a test's name was kept past a hundred and twenty characters"
        );
        // What sits under `behind` as a list is no hold of the net's, and
        // the hold before it still reads.
        let listed = serde_json::json!({
            "at": 1, "test": "vm-a", "behind": [{"at": 2, "test": "vm-b"}],
        });
        assert_eq!(
            net_holds(&listed.to_string()).unwrap_or_default(),
            [NetHold {
                at: 1,
                test: "vm-a".into(),
                bad_pr: None,
                bad: None,
            }],
            "a list under `behind` was read as a hold, or hid the hold before it"
        );
        // The words of a net that reverted change nothing now.
        let reverting = "{\"at\":1,\"test\":\"vm-a\",\"bad_pr\":7,\"revert_commit\":null,\
                         \"revert_again\":false,\"reverting\":true}";
        assert_eq!(
            net_holds(reverting).unwrap_or_default(),
            [NetHold {
                at: 1,
                test: "vm-a".into(),
                bad_pr: Some(7),
                bad: None,
            }],
            "a hold of a net that reverted wasn't read as a hold"
        );
    }

    /// Read as no hold, a file torn or shut for one tick ended a standing
    /// hold's question as mended, and its key stayed said for a week.
    #[test]
    fn holds_that_cant_be_read_are_unread_and_only_no_file_is_no_hold() {
        // A first hold that lets switches through leaves none that stop them.
        let lets = "{\"at\":1,\"test\":\"vm-a\",\"bad\":null,\"unsettled\":true}";
        for none in ["{}", "{\"at\":1,\"bad_pr\":7}", lets] {
            assert_eq!(
                net_holds(none),
                Some(Vec::new()),
                "{none:?} was read as a hold on switches, or as unread"
            );
        }
        // Text that is no object says neither held nor not: read as no
        // hold, a torn file ended a standing hold's question as mended.
        for torn in ["", "[]", "{\"at\":1,\"test\":\"vm-a\"", "null", "7"] {
            assert_eq!(
                net_holds(torn),
                None,
                "{torn:?} was read as the net's holds"
            );
        }
        // No file is the net holding nothing; any other failed read, or
        // text that is no object, is unread with its reason.
        let gone = std::io::Error::from(std::io::ErrorKind::NotFound);
        let shut = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
        assert_eq!(net_holds_read(Err(gone)), Ok(Vec::new()));
        assert_eq!(
            net_holds_read(Ok("[]".to_owned())),
            Err("it holds no JSON object".to_owned())
        );
        // The net keeps the file only while its first hold stops
        // switches: one there that names none wasn't read as it wrote it.
        for none in ["{}", "{\"at\":1.5,\"test\":\"vm-a\"}", lets] {
            assert_eq!(
                net_holds_read(Ok(none.to_owned())),
                Err("it names no hold that stops switches".to_owned()),
                "a hold.json there, {none:?}, naming no hold that stops switches, read as \
                 the net holding nothing"
            );
        }
        let path = std::path::Path::new("/state/net/hold.json");
        let closed = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
        let unread = NetHolds::read_from(path, Err(closed));
        assert!(
            unread.known().is_none()
                && unread
                    .unread()
                    .is_some_and(|why| why.starts_with("/state/net/hold.json: ") && why.len() > 22),
            "holds that couldn't be read don't say their file and why: {unread:?}"
        );
        let held = NetHolds::read_from(path, Ok("{\"at\":1,\"test\":\"vm-a\"}".to_owned()));
        assert!(
            held.unread().is_none() && held.known().is_some_and(|holds| holds.len() == 1),
            "a hold read wasn't handed on as read: {held:?}"
        );
        assert_eq!(
            NetHolds::default().known(),
            Some(&[][..]),
            "with nothing said, the net was read as holding or unread"
        );
        assert!(
            net_holds_read(Err(shut)).is_err_and(|why| !why.is_empty()),
            "a hold.json that couldn't be opened read as no hold, or gave no reason"
        );
    }

    #[test]
    fn a_merge_reads_its_pull_request_and_parents() {
        let merges = parse_merges("abc 1700 p1 p2 Merge pull request #2066 from x/y\n");
        let (merge, main, branch) = &merges[0];
        assert_eq!((merge.pr, merge.at), (Some(2066), 1700));
        assert_eq!((main.as_str(), branch.as_str()), ("p1", "p2"));
    }

    #[test]
    fn a_merge_of_docs_alone_is_tests_only() {
        let merge = Merge {
            sha: "a".into(),
            at: 0,
            pr: None,
            last_commit: None,
            files: vec!["docs/delivery.md".into(), "modules/x/checks.nix".into()],
        };
        assert!(merge.tests_only(), "docs alone are tests only: {merge:?}");
        assert!(!merge.boot(), "docs alone aren't boot");
    }

    #[test]
    fn a_file_moved_out_of_what_a_system_builds_still_waits_on_a_switch() {
        use crate::axes::landings::mirror::tests::git;
        let root = tempfile::tempdir().expect("a scratch folder");
        let dir = root.path();
        let (was, went) = ("harness/lib/a.ts", "harness/extensions/a.ts");
        std::fs::create_dir_all(dir.join("harness/lib")).expect("a folder made");
        std::fs::create_dir_all(dir.join("harness/extensions")).expect("a folder made");
        std::fs::write(dir.join(was), "export const a = 1;\n").expect("a file written");
        git(dir, &["init", "-q", "-b", "main"]);
        git(dir, &["add", was]);
        git(dir, &["commit", "-q", "-m", "the first"]);
        // The move is a branch's, merged, as each change to main is, and
        // a merge that changes no file follows it.
        git(dir, &["checkout", "-q", "-b", "moves"]);
        git(dir, &["mv", was, went]);
        git(dir, &["commit", "-q", "-m", "moved"]);
        git(dir, &["checkout", "-q", "main"]);
        git(dir, &["merge", "-q", "--no-ff", "-m", "the move", "moves"]);
        let moved = git(dir, &["rev-parse", "HEAD"]);
        git(dir, &["checkout", "-q", "-b", "nothing"]);
        git(dir, &["commit", "-q", "--allow-empty", "-m", "nothing"]);
        git(dir, &["checkout", "-q", "main"]);
        git(dir, &["merge", "-q", "--no-ff", "-m", "nothing", "nothing"]);
        let empty = git(dir, &["rev-parse", "HEAD"]);
        // A stamp of nine digits: git reads `@0` as now, which keeps a
        // merge only where the log is asked in the second it was made.
        let log = git(dir, &changed_each("--since=@100000000"));
        let mut files = parse_changed(&log);
        assert_eq!(
            files.remove(&empty),
            Some(Vec::new()),
            "a merge that changed no file wasn't in the one log with none: {log:?}"
        );
        let merge = Merge {
            sha: moved.clone(),
            at: 0,
            pr: None,
            last_commit: None,
            files: files
                .remove(&moved)
                .unwrap_or_else(|| panic!("the merge of the move, {moved}, isn't in {log:?}")),
        };
        assert!(
            files.is_empty(),
            "the log named more than main's two merges"
        );
        assert_eq!(
            merge.files,
            [went, was],
            "a file moved wasn't named where it was and where it went"
        );
        assert!(
            merge.switched_on(),
            "a merge that took a file out of what a system builds waited on no switch"
        );
    }

    #[test]
    fn each_merge_s_files_are_read_from_the_one_log_by_the_merge_s_name() {
        let files = parse_changed("\0aa\n\nx/y.rs\nz.md\n\n\0bb\n\0cc\n\nw\n");
        let of = |sha: &str| files.get(sha).map(|files| files.join(" "));
        assert_eq!(
            (of("aa"), of("bb"), of("cc"), files.len()),
            (
                Some("x/y.rs z.md".into()),
                Some(String::new()),
                Some("w".into()),
                3
            ),
            "each merge's files weren't read under its own name"
        );
    }

    #[test]
    fn a_commit_s_time_is_read_by_its_name_and_a_line_that_gives_none_is_passed_over() {
        let times = parse_times("aa 100\nbb\ncc soon\ndd 7\n");
        assert_eq!(
            times.into_iter().collect::<Vec<_>>(),
            [("aa".to_owned(), 100), ("dd".to_owned(), 7)]
        );
    }

    fn merged(sha: &str, at: i64) -> Merge {
        Merge {
            sha: sha.into(),
            at,
            pr: None,
            last_commit: None,
            files: Vec::new(),
        }
    }

    fn looked(at: i64, core: &str) -> Look {
        Look {
            at,
            core: core.into(),
            switched: true,
        }
    }

    // On 16 December the day held 745 merges, and a tick asked git of
    // each merge and look in turn: some 1,500 gits that each walked
    // main's history, 14 to 18 s of processor every five minutes.
    #[test]
    fn a_core_is_asked_of_once_however_many_merges_and_looks_name_it() {
        let merges: Vec<Merge> = (0..40).map(|n| merged(&format!("m{n}"), 100 + n)).collect();
        let looks: Vec<Look> = (0..60)
            .map(|n| looked(200 + n, if n < 30 { "aaaa" } else { "bbbb" }))
            .collect();
        let mut asked = Vec::new();
        // The first core holds the first ten merges, the second them all.
        let on = landed_on(&merges, &looks, |core| {
            asked.push(core.to_owned());
            let held = if core == "aaaa" { 10 } else { merges.len() };
            Some(merges[held..].iter().map(|m| m.sha.clone()).collect())
        });
        assert_eq!(
            asked,
            ["aaaa", "bbbb"],
            "a core wasn't asked of exactly once for the day's 40 merges and 60 looks"
        );
        assert!(
            on[..10].iter().all(|look| look.as_ref() == Some(&looks[0]))
                && on[10..]
                    .iter()
                    .all(|look| look.as_ref() == Some(&looks[30])),
            "a merge wasn't on from the first look of the first core that holds it: {on:?}"
        );
    }

    #[test]
    fn a_merge_is_on_from_the_first_look_at_or_after_it_whose_core_holds_it() {
        let merges = [merged("last", 500), merged("new", 300), merged("old", 100)];
        let looks = [
            looked(50, "c0"),
            looked(100, "c1"),
            looked(250, "c2"),
            looked(300, "c3"),
            looked(400, "c4"),
        ];
        let mut asked = Vec::new();
        let on = landed_on(&merges, &looks, |core| {
            asked.push(core.to_owned());
            let without: &[&str] = match core {
                "c1" => &["old", "new", "last"],
                "c2" | "c3" => &["new", "last"],
                _ => &["last"],
            };
            Some(without.iter().map(|&sha| sha.to_owned()).collect())
        });
        assert_eq!(
            on,
            [None, Some(looks[4].clone()), Some(looks[2].clone())],
            "a merge wasn't on from the first look at or after it whose core holds it"
        );
        assert_eq!(
            asked,
            ["c3", "c4", "c1", "c2"],
            "a core was asked of that no look at or after a merge built, or one was asked \
             of twice"
        );
    }

    // A look's core is a word from a journal. Handed to git's log, one
    // that opens with a dash is an option, and `--output=` writes a
    // file.
    #[test]
    fn a_core_git_couldnt_say_of_holds_nothing_and_one_naming_no_commit_is_never_asked_of() {
        let merges = [merged("m", 100)];
        let looks = [
            looked(100, "--output=written"),
            looked(110, ""),
            looked(120, "main"),
            looked(130, "dead"),
            looked(140, "beef"),
        ];
        let mut asked = Vec::new();
        let on = landed_on(&merges, &looks, |core| {
            asked.push(core.to_owned());
            (core == "beef").then(BTreeSet::new)
        });
        assert_eq!(
            asked,
            ["dead", "beef"],
            "git was asked of a core that names no commit, or not of each that does"
        );
        assert_eq!(
            on,
            [Some(looks[4].clone())],
            "a core git couldn't say of, or one naming no commit, held the merge"
        );
    }

    #[test]
    fn a_merge_to_the_harness_no_system_builds_waits_on_no_switch() {
        let of = |files: &[&str]| Merge {
            sha: "a".into(),
            at: 0,
            pr: None,
            last_commit: None,
            files: files.iter().map(|f| (*f).to_owned()).collect(),
        };
        for (files, what) in [
            (&["harness/extensions/a.ts"][..], "an extension"),
            (
                &["harness/host/a.ts", "harness/tests/a.test.ts", "docs/a.md"][..],
                "the host's program, with its test and a doc",
            ),
            (&["harness/skills/a/run.sh"][..], "a skill"),
            (&["harness/docs/a.svg"][..], "a drawing in its docs"),
            (&["harness/packs/a.json"][..], "a pack"),
            (&["harness/verbs/a.ts"][..], "a verb"),
        ] {
            let merge = of(files);
            assert!(
                merge.install_only() && !merge.switched_on(),
                "a merge to {what} waited on a switch, which brings a session none of it"
            );
        }
        for (files, what) in [
            (&["harness/lib/a.ts"][..], "what pi-fence is built from"),
            (&["harness/scripts/a.ts"][..], "a script a system may build"),
            (
                &["harness/extensions/a.ts", "modules/pi/home.nix"][..],
                "the harness and the rest of core",
            ),
            (&["harnesses/a.ts"][..], "a folder beside the harness"),
        ] {
            let merge = of(files);
            assert!(
                !merge.install_only() && merge.switched_on(),
                "a merge to {what} waited on no switch, though one brings it"
            );
        }
        // What no folder named holds waits on a switch, as every merge
        // did, until a head names it: a switch may bring it.
        for (files, what) in [
            (&["harness/hosts/a.ts"][..], "a folder the harness gained"),
            (&["harness/tsconfig.json"][..], "a file at the folder's top"),
        ] {
            let merge = of(files);
            assert!(
                !merge.install_only() && merge.switched_on(),
                "a merge to {what}, which nothing says the install alone brings, waited on \
                 no switch"
            );
        }
        for (files, what) in [
            (&["harness/docs/a.md"][..], "the harness's docs alone"),
            (&[][..], "no file"),
        ] {
            let merge = of(files);
            assert!(
                !merge.install_only(),
                "a merge of {what} read as one the install brings"
            );
        }
    }

    #[test]
    fn a_merge_to_the_kernel_or_the_lock_is_boot() {
        for path in [
            "modules/kernel/package.nix",
            "flake.lock",
            "hardware/x/default.nix",
        ] {
            let merge = Merge {
                sha: "a".into(),
                at: 0,
                pr: None,
                last_commit: None,
                files: vec![path.into()],
            };
            assert!(merge.boot(), "{path}");
        }
    }

    #[test]
    fn an_ask_is_read_only_from_a_line_that_opens_with_it() {
        let door =
            "1.0 h u[1]: asking nothing: door ended exit status: 1: \"asking at @x core@aa\"\n";
        assert_eq!(
            parse_follower(door).going,
            None,
            "a door's quoted why was read as an ask"
        );
        let elsewhere = "1.0 h u[1]: asking at @ab core@cd system@/nix/store/x-system\n";
        assert_eq!(asked_core(elsewhere.split_once(' ').unwrap().1), Some("cd"));
        assert_eq!(
            parse_follower(elsewhere).going,
            Some(1),
            "an ask for a system wasn't read"
        );
        let stamped = "1.0 h u[1]: 2026-12-05T07:00:00Z asking at @ab core@cd\n";
        assert_eq!(
            parse_follower(stamped).going,
            Some(1),
            "a stamped ask wasn't read"
        );
    }

    const JOURNAL: &str = "\
100.5 host update-to-main[1]: asking at @033663e08dd3 core@032dbeb6ecdb
101.0 host update-to-main[1]: {\"step\":\"fetching\"}
102.0 host update-to-main[1]: {\"step\":\"building\",\"commit\":\"ab\"}
200.0 host update-to-main[1]: {\"step\":\"done\",\"commit\":\"ab\",\"followed\":{\"core\":\"bebf965b8b6c\"}}
300.0 host update-to-main[1]: asking at core@be57b747568f
301.0 host update-to-main[1]: {\"step\":\"unchanged\",\"commit\":\"ab\"}
400.0 host update-to-main[1]: asking at core@ffff
";

    #[test]
    fn a_look_names_the_core_it_built_over_the_one_it_asked_at() {
        let follower = parse_follower(JOURNAL);
        assert_eq!(
            follower.looks,
            vec![
                Look {
                    at: 200,
                    core: "bebf965b8b6c".into(),
                    switched: true
                },
                Look {
                    at: 301,
                    core: "be57b747568f".into(),
                    switched: false
                },
            ]
        );
    }

    const SERVICE: &str = "\
100.0 host update-to-main[4]: uid 1000 asks for an update
200.0 host update-to-main[4]: {\"step\":\"done\",\"commit\":\"ab\",\"followed\":{\"core\":\"bebf965b8b6c\"}}
301.0 host update-to-main[4]: {\"step\":\"unchanged\",\"commit\":\"ab\",\"followed\":{\"core\":\"be57b747568f\"}}
450.0 host update-to-main[4]: {\"step\":\"building\",\"commit\":\"cd\"}
500.0 host update-to-main[4]: {\"step\":\"done\",\"commit\":\"cd\",\"restart\":\"its kernel changed\",\"followed\":{\"core\":\"b508914f6b44\"}}
600.0 host update-to-main[4]: {\"step\":\"done\",\"commit\":\"cd\"}
";

    #[test]
    fn a_switch_by_hand_is_a_look_as_the_followers_are() {
        let mut follower = parse_follower(JOURNAL);
        follower.held = Some((420, "switching would change its kernel".into()));
        follower.saw(parse_looks(SERVICE));
        let looks: Vec<_> = follower.looks.iter().map(|l| (l.at, l.switched)).collect();
        assert_eq!(
            looks,
            vec![(200, true), (301, false), (500, true)],
            "every ended update naming its core is a look, once, and only those"
        );
        assert_eq!(
            follower.looks[2].core, "b508914f6b44",
            "the switch by hand names the core it followed"
        );
        assert_eq!(follower.held, None, "a hold before the newest look stood");
    }

    /// The update Joel's 22:22 reboot cut short on 14 November, as
    /// `journalctl -u update-to-main.service -o short-unix` wrote it, with
    /// its store path's hash made up, as no source of core names a real one.
    const CUT_SHORT: &str = "\
1794712715.101982 host update-to-main[4411]: uid 1000 asks for an update with core at 7679bd7c04a0
1794712792.864540 host nixos[1033143]: switching to system configuration /nix/store/77777777777777777777777777777777-nixos-system-host-26.11.20261112.2074cc6
1794712973.200710 host systemd[1]: Stopped Updates the machine to its repository's main when asked.
";

    #[test]
    fn a_boot_into_the_system_a_cut_short_switch_built_puts_its_core_on() {
        let booted = concat!(
            "/nix/store/77777777777777777777777777777777-",
            "nixos-system-host-26.11.20261112.2074cc6"
        );
        assert_eq!(
            boot_time("cpu  1 2 3\nbtime 1794712989\nprocesses 9\n"),
            Some(1_794_712_989),
            "the boot's time"
        );
        assert_eq!(
            boot_look(CUT_SHORT, booted, 1_794_712_989),
            Some(Look {
                at: 1_794_712_989,
                core: "7679bd7c04a0".into(),
                switched: true
            }),
            "the 22:22 boot put core 7679bd7c on"
        );
        assert_eq!(
            boot_look(CUT_SHORT, "/nix/store/another-system", 1_794_712_989),
            None,
            "a boot into some other system says nothing of that core"
        );
        assert_eq!(
            boot_look(CUT_SHORT, booted, 1_794_712_700),
            None,
            "a boot before the switch began isn't one into it"
        );
    }

    #[test]
    fn a_hold_after_the_newest_look_stands_and_no_looks_keep_the_followers() {
        let mut follower = parse_follower(JOURNAL);
        follower.held = Some((700, "switching would change its kernel".into()));
        follower.saw(parse_looks(SERVICE));
        assert!(
            follower.held.is_some(),
            "a hold met after the newest look was dropped"
        );
        let mut follower = parse_follower(JOURNAL);
        follower.saw(Vec::new());
        assert_eq!(
            follower.looks,
            parse_follower(JOURNAL).looks,
            "a journal that says nothing took the follower's looks away"
        );
    }

    #[test]
    fn an_ask_with_no_end_yet_is_going() {
        assert_eq!(parse_follower(JOURNAL).going, Some(400));
    }

    #[test]
    fn failures_in_a_row_count_from_the_first_until_one_ends_well() {
        let failed = |at: u32, why: &str| {
            format!("{at}.0 h u[1]: {{\"step\":\"failed\",\"commit\":\"ab\",\"why\":\"{why}\"}}\n")
        };
        let mut journal = format!("{}{}", failed(10, "no builder"), failed(20, "dropped"));
        assert_eq!(
            parse_follower(&journal).failed,
            Some((10, "dropped".to_owned()))
        );
        journal.push_str("30.0 h u[1]: {\"step\":\"done\",\"commit\":\"ab\"}\n");
        assert_eq!(parse_follower(&journal).failed, None);
    }

    #[test]
    fn a_refusal_for_a_held_daemon_stands_until_an_update_ends() {
        let refused = |at: u32, why: &str| {
            format!("{at}.0 h u[1]: {{\"step\":\"refused\",\"why\":\"{why}\"}}\n")
        };
        let held = "switching would change jitsusama's sessions-kitty.service, which waits";
        let mut journal = refused(10, held);
        assert_eq!(parse_follower(&journal).held, Some((10, held.to_owned())));
        journal.push_str(&refused(20, "a call is on"));
        assert_eq!(
            parse_follower(&journal).held,
            Some((10, held.to_owned())),
            "a refusal for being busy leaves the hold standing"
        );
        journal.push_str("30.0 h u[1]: {\"step\":\"done\",\"commit\":\"ab\"}\n");
        assert_eq!(parse_follower(&journal).held, None);
    }

    #[test]
    fn a_switch_put_off_for_a_call_is_a_meeting() {
        let journal = "1.0 h u[1]: asking at core@aa\n2.0 h u[1]: {\"step\":\"waiting\",\"why\":\"a meeting or a call\"}\n";
        assert!(parse_follower(journal).meeting, "put off for a call");
    }

    #[test]
    fn runs_before_the_window_and_lines_that_arent_runs_are_left_out() {
        let text = "{\"at\":5,\"on\":\"nix-offload-vm\",\"seconds\":60,\"waited\":30,\"status\":0}\n\
                    not json\n{\"at\":1,\"on\":\"nix-offload\",\"seconds\":9,\"status\":1}\n";
        let runs = parse_runs(text, 2);
        assert_eq!(runs.len(), 1);
        assert!(runs[0].vm(), "not a VM's run: {:?}", runs[0]);
        assert_eq!(runs[0].waited, Some(30.0));
    }

    #[test]
    fn cpu_pressure_reads_the_some_line() {
        let text = "some avg10=1.00 avg60=2.00 avg300=45.50 total=1\nfull avg10=0 avg60=0 avg300=9 total=0\n";
        assert_eq!(avg300(text), Some(45.5));
    }

    #[test]
    fn the_account_is_read_from_a_jobs_own_cgroup() {
        let line = "0::/user.slice/user-1000.slice/user@1000.service/jobs.slice/jobs.service\n";
        assert_eq!(
            account(line).as_deref(),
            Some("/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service")
        );
        assert_eq!(account("0::/system.slice/cadence.service\n"), None);
    }

    #[test]
    fn memory_reads_available_and_swap_used() {
        let text = "MemTotal: 100 kB\nMemAvailable: 2097152 kB\nSwapTotal: 4194304 kB\nSwapFree: 3145728 kB\n";
        assert_eq!(memory(text), (2.0, 1.0));
    }

    #[test]
    fn a_cgroups_own_kill_isnt_the_machines() {
        let text = "5.0 k: x invoked oom-killer\n9.0 k: oom-kill:constraint=CONSTRAINT_MEMCG,task=a\n\
                    7.5 k: oom-kill:constraint=CONSTRAINT_NONE,task=b\n";
        assert_eq!(last_machine_oom_kill(text), Some(7));
        assert_eq!(last_machine_oom_kill(""), None);
    }

    #[test]
    fn the_nets_round_is_read_when_testing_and_what_it_saw_between() {
        assert_eq!(
            net_round("{\"round\":\"cb5b\",\"seen\":\"61b0\"}"),
            Some(("cb5b".into(), true)),
            "a round's head wasn't read"
        );
        assert_eq!(
            net_round("{\"passed\":\"61b0\",\"seen\":\"7ee4\"}"),
            Some(("7ee4".into(), false)),
            "between rounds, what the net last saw wasn't read"
        );
        assert_eq!(
            net_round("{\"passed\":\"61b0\"}"),
            None,
            "a head came of nothing"
        );
    }
}
