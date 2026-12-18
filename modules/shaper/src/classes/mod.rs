//! Which cgroups belong to which class, and the nftables sets that say so.
//!
//! nftables matches a socket's cgroup by its ID at a depth from the root
//! (`socket cgroupv2 level N @set`), and a cgroup's ID changes each time
//! its slice or unit is made again, so the sets are refilled from the
//! cgroup tree as it stands. nft takes a cgroup by its path and looks the ID
//! up itself, so the sets are written as paths.
//!
//! Long because its tests, over half of it, walk each set a cgroup can land
//! in and the one transaction that refills them all.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

use crate::first;

pub mod agents;
pub mod refresh;
pub mod sent;

/// The sets the table declares, each with the depth its rule matches at.
/// The depths count from /sys/fs/cgroup: build.slice is 1,
/// system.slice/nix-daemon.service 2, an account's jobs.slice 4
/// (user.slice/user-1000.slice/user@1000.service/jobs.slice), and a unit
/// in its app.slice 5.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sets {
    /// The system's work: Nix's builds and machines.
    pub bulk1: Vec<String>,
    /// The Nix daemon itself, which downloads what builds need, where a
    /// system keeps it in system.slice; nixpkgs runs it in build.slice,
    /// which bulk1 already covers.
    pub bulk2: Vec<String>,
    /// Each account's work: jobs (timed work inside it), background, the
    /// builds it sends away in offload, its containers in user.slice and
    /// its machines.
    pub bulk4: Vec<String>,
    /// The shaper's own pings, which must measure the connection, not its
    /// queue.
    pub voice2: Vec<String>,
    /// Each account's apps, whose UDP to anything but 443 is a call, as is
    /// anything they send Meet's media servers.
    pub app4: Vec<String>,
    /// Each account's mycelium nodes, one for each realm it joins, whose
    /// straight sends, their tunnels to other machines, go by agents'
    /// class. Only the nodes' own units (`is_node`): the sessions and
    /// hosted conversations beside them in agents.slice keep their classes.
    pub node5: Vec<String>,
    /// Each account's agents.slice, so what its units send that no set
    /// names is counted, beside Joel's own in best effort (shaper node
    /// tunnels round 3's F32).
    pub agents4: Vec<String>,
    /// Why an account's agents.slice couldn't be listed for its nodes,
    /// where it couldn't, which would leave their tunnels in Joel's class
    /// unseen (shaper node tunnels round 3's F35).
    pub unlisted: Vec<String>,
    /// Programs that are calls through and through: Tuple's daemon.
    pub video5: Vec<String>,
    /// The work Joel waits on at a terminal, which the slices keep inside
    /// jobs and ahead of the rest of it: it goes at an app's pace, not
    /// bulk's.
    pub awaited5: Vec<String>,
    /// The relay that carries agents' model calls, inside background but
    /// ahead of the rest of it: a model call is a turn some agent waits
    /// on, and as bulk inside a held VPN it waited behind uploads until
    /// the origin gave up on it.
    pub models5: Vec<String>,
    /// The windows in an account's apps whose pi sessions run turns nobody
    /// typed, which `untyped` finds.
    pub bulk5: Vec<String>,
    /// The windows and hosts whose pi sessions run a turn a person typed,
    /// which `typed` finds: each packet they send goes as best effort, even
    /// on a connection a turn nobody typed opened as bulk, but for what
    /// `typed_video5` sends as video first.
    pub typed5: Vec<String>,
    /// The same windows and hosts while no call may be on (`place_typed`):
    /// what their model calls send goes as video, as far as shaper.nft's
    /// meter lets each connection, and the rest falls to `typed5`.
    /// What pi marks bulk stays bulk. A set of their own, so that Tuple's
    /// `video5` stays the call's alone.
    pub typed_video5: Vec<String>,
    /// The protocols whose every packet from an app goes as video, which
    /// `calling` gives: UDP while a call is on, and none otherwise.
    pub calling: Vec<String>,
    /// The work in jobs a session has put first, which `first::find` finds,
    /// by its depth: 5 to 8, since nft matches a cgroup at one depth.
    pub first: first::Firsts,
}

/// Whether nft reads `name`, between quotes in root's script, as the one
/// name it is: a cgroup's name is chosen by whoever made it, and jobs is
/// the account's own to make cgroups in, so a quote or a line in one would
/// otherwise be read as commands. The characters systemd names units with,
/// and the slashes between them, are all a cgroup the shaper sorts needs.
pub fn sayable(name: &str) -> bool {
    let plain = |c: char| c.is_ascii_alphanumeric() || "._@:/-\\".contains(c);
    !name.is_empty() && name.chars().all(plain)
}

/// The `calling` set's members: while a call is on, an app's UDP is the
/// call's, wherever it goes, even to 443, where it would otherwise pass
/// for a page's QUIC.
pub fn calling(on: bool) -> Vec<String> {
    if on { vec!["udp".into()] } else { Vec::new() }
}

const SYSTEM_BULK: [&str; 2] = ["build.slice", "machine.slice"];
const ACCOUNT_BULK: [&str; 5] = [
    "jobs.slice",
    "background.slice",
    "offload.slice",
    "user.slice",
    "machine.slice",
];
const CALLS: [&str; 1] = ["app.slice/tuple.service"];
const AWAITED: [&str; 1] = ["jobs.slice/jobs-awaited.slice"];
/// The model relay's unit, as modules/model-relay/home.nix names it.
const MODELS: [&str; 1] = ["background.slice/model-relay-agents.service"];

/// Reads the classes' cgroups from a cgroup tree mounted at `root`. Only
/// cgroups that exist are named, since nft refuses a path it can't find.
pub fn read(root: &Path) -> Sets {
    let exists = |path: &str| root.join(path).is_dir();
    let mut sets = Sets::default();
    for slice in SYSTEM_BULK {
        if exists(slice) {
            sets.bulk1.push(slice.to_string());
        }
    }
    for (path, set) in [
        ("system.slice/nix-daemon.service", &mut sets.bulk2),
        ("system.slice/shaper.service", &mut sets.voice2),
    ] {
        if exists(path) {
            set.push(path.to_string());
        }
    }
    // The recorder's probes measure the connection too, so they go first.
    let recorder = "system.slice/shaper-record.service";
    if exists(recorder) {
        sets.voice2.push(recorder.to_string());
    }
    for manager in managers(root) {
        for slice in ACCOUNT_BULK {
            let path = format!("{manager}/{slice}");
            if exists(&path) {
                sets.bulk4.push(path);
            }
        }
        let apps = format!("{manager}/app.slice");
        if exists(&apps) {
            sets.app4.push(apps);
        }
        let agents = format!("{manager}/agents.slice");
        if exists(&agents) {
            match nodes(root, &agents) {
                Ok(found) => sets.node5.extend(found),
                Err(why) => sets.unlisted.push(why),
            }
            sets.agents4.push(agents);
        }
        for (cgroups, set) in [
            (&CALLS, &mut sets.video5),
            (&AWAITED, &mut sets.awaited5),
            (&MODELS, &mut sets.models5),
        ] {
            for cgroup in cgroups {
                let path = format!("{manager}/{cgroup}");
                if exists(&path) {
                    set.push(path);
                }
            }
        }
    }
    sets
}

/// A pi session in an account's apps: its process, the unit it runs in
/// there, and the folder where the harness keeps a file named for each pi
/// running a turn a person typed, while it runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pid: u32,
    unit: String,
    typed: PathBuf,
}

/// The units pi hosts run as (modules/pi/host.nix), `pi-host-<realm>-<kind>`,
/// each one node process holding many pi conversations.
const HOSTS: &str = "pi-host-";

/// Whether a process named `comm` in the unit `unit` sends a pi session's
/// requests: a pi's own, or a pi host's. A host is node, not pi, and on 11
/// November K7's hosted liveness audit (gap 16) found its conversations'
/// uploads going best effort even while none of them was typed. The
/// harness keeps a host's typed file while a turn a person typed holds any
/// conversation in it, so it reads as a pi's.
fn is_session(comm: &str, unit: &str) -> bool {
    let host = || {
        unit.rsplit('/').next().is_some_and(|name| {
            name.starts_with(HOSTS)
                && Path::new(name)
                    .extension()
                    .is_some_and(|ext| ext == "service")
        })
    };
    comm == "pi" || (comm == "node" && host())
}

/// Only direct children of these slices can pass `session_unit`. A task
/// may move or appear twice while cgroup.procs is read, so deduplicate
/// and still ask proc where each candidate actually lives.
fn candidates(root: &Path) -> Option<Vec<u32>> {
    let mut pids = Vec::new();
    let users = managers(root);
    if users.is_empty() {
        return None;
    }
    for manager in users {
        for slice in ["app.slice", "agents.slice"] {
            let units = match fs::read_dir(root.join(&manager).join(slice)) {
                Ok(units) => units,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(_) => return None,
            };
            for entry in units {
                let unit = entry.ok()?;
                if unit.file_type().ok()?.is_dir() {
                    // An unreadable list sends the whole scan back to proc,
                    // so a unit that just went cannot hide other sessions.
                    let members = fs::read_to_string(unit.path().join("cgroup.procs")).ok()?;
                    for pid in members.lines() {
                        pids.push(pid.parse().ok()?);
                    }
                }
            }
        }
    }
    pids.sort_unstable();
    pids.dedup();
    Some(pids)
}

/// Every pi, and every pi host, running in a unit of an account's
/// app.slice or agents.slice, where the agents' windows and the hosts run,
/// read from `proc`, with its typed folder under `run`, the accounts'
/// runtime folders. About 30 sessions, each sending its whole conversation
/// at every turn, filled the upload ahead of the turn Joel had typed and
/// waited on. A pi elsewhere is sorted by its slice already.
pub fn sessions(root: &Path, proc: &Path, run: &Path) -> Vec<Session> {
    let mut found = Vec::new();
    let pids = candidates(root).unwrap_or_else(|| {
        fs::read_dir(proc)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| entry.file_name().to_str()?.parse().ok())
            .collect()
    });
    for pid in pids {
        let dir = proc.join(pid.to_string());
        let Ok(comm) = fs::read_to_string(dir.join("comm")) else {
            continue;
        };
        let comm = comm.trim();
        // The names is_session takes, checked first so no other process's cgroup is read;
        // is_session still decides which node is a host's.
        if (comm == "pi" || comm == "node")
            && let Some((unit, uid)) = fs::read_to_string(dir.join("cgroup"))
                .ok()
                .as_deref()
                .and_then(session_unit)
            && is_session(comm, &unit)
        {
            found.push(Session {
                pid,
                unit,
                typed: run.join(uid).join("pi/typed"),
            });
        }
    }
    found.sort_by_key(|session| session.pid);
    found
}

/// The unit of an account's app.slice or agents.slice a process's cgroup
/// file names, and the account's uid, or none for any cgroup else.
fn session_unit(cgroup: &str) -> Option<(String, String)> {
    let path = cgroup.lines().find_map(|line| line.strip_prefix("0::/"))?;
    let parts: Vec<&str> = path.split('/').collect();
    let [
        "user.slice",
        account,
        manager,
        "app.slice" | "agents.slice",
        unit,
    ] = parts[..]
    else {
        return None;
    };
    let uid = account.strip_prefix("user-")?.strip_suffix(".slice")?;
    (manager == format!("user@{uid}.service") && !unit.is_empty())
        .then(|| (path.to_string(), uid.to_string()))
}

/// The units under `root` whose every pi session runs a turn nobody
/// typed. A unit where one is typed stays an app's, and one that has gone
/// is left out, since nft refuses a path it can't find. The typed files
/// are read afresh each time, so a typed turn leaves bulk at the next
/// step.
#[cfg(test)]
pub fn untyped(root: &Path, sessions: &[Session]) -> Vec<String> {
    by_typing(root, sessions).0
}

/// The units under `root` where a pi session runs a turn a person typed.
/// pi keeps its connection to the model's server open between turns, and
/// a connection keeps the class it was given, so without this a turn typed
/// after one nobody typed went as bulk on the connection that one opened.
#[cfg(test)]
pub fn typed(root: &Path, sessions: &[Session]) -> Vec<String> {
    by_typing(root, sessions).1
}

/// Puts the units running a typed turn, `typed`, where their packets go:
/// their model calls as video while no call may be on, as `on_a_call`
/// says, and the rest as best effort. Agents' model calls go as best
/// effort to the same origin a typed turn reaches, and CAKE shares one
/// host flow by flow, so beside the relay's many connections a typed turn
/// would have had about one flow's part of it (model calls ahead round
/// 1's F17). While a call may be on, the call goes first, as it always
/// does. `on_a_call` is the call's `may_be_on_for_typed`, not the
/// `calling` set, which empties once calls-heard has been silent for a
/// minute though the call may go on (model calls ahead round 2's F29).
/// They're in `typed5` either way, so what `typed_video5`'s meter holds
/// out of video goes as best effort rather than keeping the video it had.
pub fn place_typed(sets: &mut Sets, typed: Vec<String>, on_a_call: bool) {
    sets.typed_video5 = if on_a_call { Vec::new() } else { typed.clone() };
    sets.typed5 = typed;
}

/// The units with no typed turn, then those with one: the sessions fill
/// `bulk5` with the first each step, and `place_typed` puts the second.
pub fn by_typing(root: &Path, sessions: &[Session]) -> (Vec<String>, Vec<String>) {
    // Read the marker just once. A turn beginning between two reads
    // could otherwise put the same unit in both sets.
    let mut typed: BTreeMap<&str, bool> = BTreeMap::new();
    for session in sessions {
        *typed.entry(&session.unit).or_default() |=
            session.typed.join(session.pid.to_string()).exists();
    }
    let mut bulk = Vec::new();
    let mut lifted = Vec::new();
    for (unit, on) in typed {
        if root.join(unit).is_dir() {
            let set = if on { &mut lifted } else { &mut bulk };
            set.push(unit.to_string());
        }
    }
    (bulk, lifted)
}

/// The mycelium nodes in an account's agents.slice, `agents`: each unit
/// there that `is_node` names, sorted, or why it couldn't be listed.
fn nodes(root: &Path, agents: &str) -> Result<Vec<String>, String> {
    let units = fs::read_dir(root.join(agents)).map_err(|e| format!("{agents}: {e}"))?;
    let mut found: Vec<String> = units
        .flatten()
        .filter(|unit| unit.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|unit| unit.file_name().to_string_lossy().to_string())
        .filter(|name| is_node(name))
        .map(|name| format!("{agents}/{name}"))
        .collect();
    found.sort();
    Ok(found)
}

/// Whether a unit of agents.slice is a mycelium node, as
/// modules/mycelium/home.nix names them: mycelium.service for the home
/// realm and mycelium-<realm>.service for each further one. A second node
/// left out sent its tunnels by Joel's class, sized from his own lane
/// (shaper node tunnels round 2's F1). mycelium-balance.service only reads
/// how the realm's machines are loaded, and the sessions a node holds run
/// in scopes, so neither is one.
fn is_node(unit: &str) -> bool {
    unit == "mycelium.service"
        || unit
            .strip_prefix("mycelium-")
            .and_then(|rest| rest.strip_suffix(".service"))
            .is_some_and(|realm| !realm.is_empty() && realm != "balance")
}

/// Every account's user manager: user.slice/user-<uid>.slice/user@<uid>.service.
pub fn managers(root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let Ok(accounts) = fs::read_dir(root.join("user.slice")) else {
        return found;
    };
    for account in accounts.flatten() {
        let name = account.file_name().to_string_lossy().to_string();
        let Some(uid) = name
            .strip_prefix("user-")
            .and_then(|n| n.strip_suffix(".slice"))
        else {
            continue;
        };
        let manager = format!("user.slice/{name}/user@{uid}.service");
        if root.join(&manager).is_dir() {
            found.push(manager);
        }
    }
    found.sort();
    found
}

/// The links the shaper holds, and the addresses they reach without the
/// router, which it leaves unshaped, and the marks its VPNs' own packets
/// carry on them, which it counts. Of the links, the VPNs' are named again
/// alone, so what the model relay sends inside them is counted apart.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Local {
    pub links: Vec<String>,
    pub vpn_links: Vec<String>,
    pub v4: Vec<String>,
    pub v6: Vec<String>,
    pub marks: Vec<String>,
}

impl Sets {
    /// Walk the cgroup sets in transaction order so the same paths
    /// identify a replacement and tell nft what to install.
    fn groups(&self, mut fill: impl FnMut(&str, &[String])) {
        fill("bulk1", &self.bulk1);
        fill("bulk2", &self.bulk2);
        fill("bulk4", &self.bulk4);
        fill("voice2", &self.voice2);
        fill("app4", &self.app4);
        fill("node5", &self.node5);
        fill("agents4", &self.agents4);
        fill("video5", &self.video5);
        for (n, set) in self.first.iter().enumerate() {
            fill(&format!("first{}", n + first::DEPTH), set);
        }
        fill("awaited5", &self.awaited5);
        fill("models5", &self.models5);
        fill("bulk5", &self.bulk5);
        fill("typed5", &self.typed5);
        fill("typed_video5", &self.typed_video5);
    }

    /// A service started again can have the same path but a different
    /// cgroup. Its inode is the kernel's cgroup ID on our 64-bit machines.
    pub fn ids(&self, root: &Path) -> Option<Vec<u64>> {
        use std::os::unix::fs::MetadataExt;
        let mut ids = Some(Vec::new());
        self.groups(|_, paths| {
            for path in paths.iter().filter(|p| sayable(p)) {
                let Ok(group) = fs::metadata(root.join(path)) else {
                    ids = None;
                    return;
                };
                if let Some(found) = &mut ids {
                    found.push(group.ino());
                }
            }
        });
        ids
    }
}

/// One nft transaction that empties each set and fills it again, so nft
/// applies all of it or none.
pub fn transaction(table: &str, sets: &Sets, local: &Local) -> String {
    let mut out = String::new();
    let mut fill = |name: &str, elements: &[String], quote: bool| {
        let _ = writeln!(out, "flush set inet {table} {name}");
        let items: Vec<String> = elements
            .iter()
            .filter(|e| !quote || sayable(e))
            .map(|e| if quote { format!("\"{e}\"") } else { e.clone() })
            .collect();
        if !items.is_empty() {
            let _ = writeln!(
                out,
                "add element inet {table} {name} {{ {} }}",
                items.join(", ")
            );
        }
    };
    sets.groups(|name, paths| fill(name, paths, true));
    fill("calling", &sets.calling, false);
    fill("vpns", &local.marks, false);
    fill("vpnlinks", &local.vpn_links, true);
    fill("local4", &local.v4, false);
    fill("local6", &local.v6, false);
    fill("uplinks", &local.links, true);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A cgroup tree of the test's own, gone once the test ends, even when
    /// it fails: the tests' `$TMPDIR` can be a quest's scratch, where a
    /// folder left behind stays until the quest ends.
    struct Tree(PathBuf);

    impl std::ops::Deref for Tree {
        type Target = Path;

        fn deref(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Tree {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn tree(dirs: &[&str]) -> Tree {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("shaper-classes-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for dir in dirs {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        Tree(root)
    }

    #[test]
    fn a_tree_goes_when_its_test_ends() {
        let root = tree(&["system.slice"]);
        let made = root.to_path_buf();
        drop(root);
        assert!(
            !made.exists(),
            "dropping the tree left {} behind",
            made.display()
        );
    }

    const ACCOUNT: &str = "user.slice/user-1000.slice/user@1000.service";

    #[test]
    fn the_systems_work_is_bulk() {
        let root = tree(&[
            "build.slice",
            "machine.slice",
            "system.slice/nix-daemon.service",
        ]);
        let sets = read(&root);
        assert_eq!(sets.bulk1, ["build.slice", "machine.slice"]);
        assert_eq!(sets.bulk2, ["system.slice/nix-daemon.service"]);
    }

    #[test]
    fn the_shapers_probes_and_the_recorders_go_first() {
        let root = tree(&[
            "system.slice/shaper.service",
            "system.slice/shaper-record.service",
        ]);
        let sets = read(&root);
        assert_eq!(
            sets.voice2,
            [
                "system.slice/shaper.service",
                "system.slice/shaper-record.service"
            ]
        );
    }

    #[test]
    fn an_accounts_work_is_bulk_and_its_apps_are_not() {
        let root = tree(&[
            "user.slice/user-1000.slice/user@1000.service/jobs.slice/jobs.service",
            "user.slice/user-1000.slice/user@1000.service/background.slice",
            "user.slice/user-1000.slice/user@1000.service/offload.slice",
            "user.slice/user-1000.slice/user@1000.service/app.slice/tuple.service",
            "user.slice/user-1000.slice/user@1000.service/session.slice",
            "user.slice/user-1000.slice/user@1000.service/agents.slice/mycelium.service",
            "user.slice/user-1000.slice/user@1000.service/agents.slice/mycelium-other.service",
            "user.slice/user-1000.slice/user@1000.service/agents.slice/mycelium-balance.service",
            "user.slice/user-1000.slice/user@1000.service/agents.slice/mycelium-pi-a.scope",
            "user.slice/user-1000.slice/user@1000.service/agents.slice/pi-conversation-a@b.service",
        ]);
        let sets = read(&root);
        assert_eq!(
            sets.bulk4,
            [
                format!("{ACCOUNT}/jobs.slice"),
                format!("{ACCOUNT}/background.slice"),
                format!("{ACCOUNT}/offload.slice")
            ]
        );
        assert_eq!(sets.app4, [format!("{ACCOUNT}/app.slice")]);
        assert_eq!(
            sets.node5,
            [
                format!("{ACCOUNT}/agents.slice/mycelium-other.service"),
                format!("{ACCOUNT}/agents.slice/mycelium.service"),
            ],
            "a node was left out, or a unit that isn't one was named"
        );
        assert_eq!(sets.agents4, [format!("{ACCOUNT}/agents.slice")]);
        assert!(sets.unlisted.is_empty(), "{:?}", sets.unlisted);
        assert_eq!(sets.video5, [format!("{ACCOUNT}/app.slice/tuple.service")]);
    }

    // An agents.slice that couldn't be listed named no node, and their
    // tunnels went by Joel's class unseen (shaper node tunnels round 3's
    // F35); now it says why.
    #[test]
    fn an_agents_slice_that_can_t_be_listed_says_why() {
        let root = tree(&[]);
        let why = nodes(&root, "gone/agents.slice").expect_err("a missing slice listed");
        assert!(why.starts_with("gone/agents.slice: "), "{why}");
    }

    #[test]
    fn the_work_joel_waits_on_is_named_apart_from_the_rest_of_jobs() {
        let root = tree(&[
            &format!("{ACCOUNT}/jobs.slice/jobs-awaited.slice/awaited.service"),
            &format!("{ACCOUNT}/jobs.slice/jobs.service"),
        ]);
        let sets = read(&root);
        assert_eq!(
            sets.awaited5,
            [format!("{ACCOUNT}/jobs.slice/jobs-awaited.slice")]
        );
        assert_eq!(sets.bulk4, [format!("{ACCOUNT}/jobs.slice")]);
    }

    #[test]
    fn the_model_relay_is_named_apart_from_the_rest_of_background() {
        let root = tree(&[
            &format!("{ACCOUNT}/background.slice/model-relay-agents.service"),
            &format!("{ACCOUNT}/background.slice/other.service"),
        ]);
        let sets = read(&root);
        assert_eq!(
            sets.models5,
            [format!(
                "{ACCOUNT}/background.slice/model-relay-agents.service"
            )],
            "the relay wasn't named for its own set"
        );
        assert_eq!(
            sets.bulk4,
            [format!("{ACCOUNT}/background.slice")],
            "the rest of background wasn't left as bulk"
        );
    }

    #[test]
    fn a_typed_turn_goes_as_video_until_a_call_is_on() {
        let window = format!("{ACCOUNT}/app.slice/pi-window.service");
        let tuple = format!("{ACCOUNT}/app.slice/tuple.service");
        let mut sets = Sets {
            video5: vec![tuple.clone()],
            ..Sets::default()
        };
        place_typed(&mut sets, vec![window.clone()], false);
        assert_eq!(
            sets.typed_video5,
            std::slice::from_ref(&window),
            "with no call on, a typed turn wasn't put ahead of the model calls"
        );
        assert_eq!(
            sets.typed5,
            std::slice::from_ref(&window),
            "past its video's meter a typed turn's connection had no best effort to fall to"
        );
        assert_eq!(
            sets.video5,
            std::slice::from_ref(&tuple),
            "a typed turn went in the call's own set"
        );
        place_typed(&mut sets, vec![window.clone()], true);
        assert_eq!(
            sets.typed5,
            [window],
            "during a call a typed turn left best effort"
        );
        assert!(
            sets.typed_video5.is_empty(),
            "a typed turn went as video beside a call: {sets:?}"
        );
        assert_eq!(sets.video5, [tuple], "the call's own set was changed");
    }

    /// The rules nixos.nix loads, which match the sets' members.
    const RULES: &str = include_str!("../../shaper.nft");

    /// RULES a rule to a line, without its comments and blank lines.
    fn rule_lines() -> Vec<&'static str> {
        RULES
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .collect()
    }

    /// Where in `rules` the first rule starting `what` is.
    fn rule_at(rules: &[&str], what: &str) -> usize {
        rules
            .iter()
            .position(|rule| rule.starts_with(what))
            .unwrap_or_else(|| panic!("no rule starts {what}"))
    }

    // A typed turn goes as video for what its model calls send, not for all
    // a window's tools send: its rule jumps to chain typed, which sends a
    // connection as video only as far as a meter of its own lets it, ending
    // classify there, and what it doesn't send there returns to the typed5
    // rule's best effort.
    // A long context is about a megabyte, and pi's turns run to a few,
    // images and all, so the meter's burst is between the two, and it
    // refills while a call waits on its answer. What marks itself bulk is
    // read before either, so a pi host's turns nobody typed stay bulk beside
    // a typed one.
    #[test]
    fn a_typed_turn_s_video_is_metered_and_read_after_what_marks_itself_bulk() {
        let rules = rule_lines();
        let at = |what: &str| rule_at(&rules, what);
        assert_eq!(
            rules[at("socket cgroupv2 level 5 @typed_video5")],
            "socket cgroupv2 level 5 @typed_video5 jump typed",
            "a typed turn's video isn't metered by chain typed"
        );
        let typed = &rules[at("chain typed {") + 1..];
        let typed = &typed[..typed.iter().position(|rule| *rule == "}").expect("its end")];
        let meter = typed
            .iter()
            .find(|rule| rule.starts_with("update @typed_calls"))
            .and_then(|rule| rule.strip_prefix("update @typed_calls { ct id limit rate "))
            .and_then(|rest| rest.strip_suffix(" bytes } goto typed_video"))
            .and_then(|rest| rest.split_once(" kbytes/second burst "))
            .and_then(|(rate, burst)| {
                Some((rate.parse::<u64>().ok()?, burst.parse::<u64>().ok()?))
            });
        let Some((rate, burst)) = meter else {
            panic!("a typed turn's video isn't metered for each connection: {typed:#?}")
        };
        assert!(
            (1_000_000..=8 * 1024 * 1024).contains(&burst),
            "a typed turn's connection may send {burst} bytes as video at once, not a model call's"
        );
        assert!(
            (64..=1024).contains(&rate),
            "a typed turn's video refills at {rate} KB/s, not over a call's answer"
        );
        assert_eq!(
            typed,
            [
                "ct id @typed_held meta length > 1000 update @typed_held { ct id } return",
                "ct id @typed_held return",
                "ct reply bytes >= 16777216 return",
                typed[3],
                "add @typed_held { ct id }",
            ],
            "a typed turn's connection past its meter isn't held out of video while it sends"
        );
        let video = &rules[at("chain typed_video {") + 1..];
        assert_eq!(
            video[..3],
            ["jump video", "accept", "}"],
            "a typed turn's video returns to classify, whose typed5 rule sends it as best effort"
        );
        assert_eq!(
            rules[at("socket cgroupv2 level 5 @typed5")],
            "socket cgroupv2 level 5 @typed5 goto best",
            "past its meter a typed turn's connection doesn't fall to best effort"
        );
        assert!(
            at("socket cgroupv2 level 5 @typed_video5") < at("socket cgroupv2 level 5 @typed5"),
            "a typed turn's best effort is read before its video"
        );
        for cs1 in ["ip dscp cs1 goto bulk", "ip6 dscp cs1 goto bulk"] {
            assert!(
                at(cs1) < at("socket cgroupv2 level 5 @typed_video5"),
                "a typed turn's video is read before what marks itself bulk ({cs1})"
            );
        }
    }

    // The build's check leaves out every cgroup rule, so only this pins the
    // nodes' (shaper node tunnels round 2's F7): their set is of units, at
    // level 5, and read after the sessions, the relay, typed turns and the
    // home network, so it takes nothing they sort; it sends the nodes'
    // straight sends as bulk, counted, and a call's class stays as it was.
    // What's left of agents.slice is counted after it, and a node's
    // packet never reaches that count.
    #[test]
    fn a_node_s_tunnels_go_as_bulk_after_everything_sorted_before() {
        let rules = rule_lines();
        let at = |what: &str| rule_at(&rules, what);
        assert_eq!(
            rules[at("set node5 ")],
            "set node5 { typeof socket cgroupv2 level 5; }"
        );
        let jump = at("socket cgroupv2 level 5 @node5");
        assert_eq!(rules[jump], "socket cgroupv2 level 5 @node5 goto agents");
        // Below the rule that keeps a connection's class, a tunnel marked
        // best before a restart would keep best for good (shaper node
        // tunnels round 3's F22).
        assert_eq!(
            rules[jump + 1..jump + 3],
            [
                "socket cgroupv2 level 4 @agents4 counter name \"agentsleft\"",
                "ct mark and 0x07000000 != 0 return",
            ],
            "the nodes' rule isn't read just before the rest of agents.slice is counted \
             and a connection keeps its class"
        );
        assert_eq!(
            rules[at("set agents4 ")],
            "set agents4 { typeof socket cgroupv2 level 4; }"
        );
        for before in [
            "ip daddr @local4 goto local",
            "ip6 daddr @local6 goto local",
            "socket cgroupv2 level 5 @awaited5",
            "socket cgroupv2 level 5 @models5",
            "socket cgroupv2 level 5 @typed_video5",
            "socket cgroupv2 level 5 @typed5",
        ] {
            assert!(at(before) < jump, "the nodes' rule is read before {before}");
        }
        let agents = &rules[at("chain agents {") + 1..];
        assert_eq!(
            agents[..6],
            [
                "ct mark and 0x07000000 == 0x03000000 return",
                "ct mark and 0x07000000 == 0x04000000 return",
                "oifname != @vpnlinks oifname @uplinks counter name \"nodesent\" goto node",
                "ct mark and 0x07000000 != 0 return",
                "goto best",
                "}",
            ],
            "chain agents doesn't keep a call's class, send the rest as the nodes' counted, \
             and end classify"
        );
    }

    // A node's tunnel sent straight is bulk marked the nodes' own, which
    // postrouting sends to the nodes' class rather than agents' bulk: there
    // the split sized it from agents' wait, and on 29 November held it to
    // about 1 Mbit/s. Its rule comes after Wi-Fi's CS1, so the radio still
    // sends it as background, and before bulk's, which would take it; a
    // call's class on a node's connection keeps Joel's lane.
    #[test]
    fn a_node_s_tunnel_goes_to_the_nodes_class_as_bulk() {
        let rules = rule_lines();
        let at = |what: &str| rule_at(&rules, what);
        let node = &rules[at("chain node {") + 1..];
        assert_eq!(
            node[..2],
            ["ct mark set ct mark and 0xe8ffffff or 0x11000000", "}"],
            "chain node doesn't mark its connection bulk and the nodes' own"
        );
        let to_class = at("ct mark and 0x17000000 == 0x11000000");
        assert_eq!(
            rules[to_class],
            format!(
                "ct mark and 0x17000000 == 0x11000000 meta priority set {} return",
                crate::lanes::NODE_CLASS
            ),
            "a node's bulk doesn't go to the nodes' class"
        );
        assert!(
            at("ct mark and 0x07000000 == 0x01000000 ip6 dscp cs0") < to_class,
            "a node's bulk leaves before Wi-Fi's CS1 marks it background"
        );
        assert!(
            to_class < at("ct mark and 0x07000000 == 0x01000000 meta priority set 2:1"),
            "agents' bulk takes a node's tunnel before the nodes' class can"
        );
        assert!(
            at("chain postrouting {") < to_class,
            "the nodes' class isn't given where a packet leaves"
        );
    }

    #[test]
    fn an_account_with_no_relay_names_none() {
        let root = tree(&[&format!("{ACCOUNT}/background.slice")]);
        assert!(
            read(&root).models5.is_empty(),
            "a relay that isn't running was named, which nft would refuse"
        );
    }

    #[test]
    fn every_account_is_read() {
        let root = tree(&[
            "user.slice/user-1000.slice/user@1000.service/jobs.slice",
            "user.slice/user-1001.slice/user@1001.service/jobs.slice",
            "user.slice/user-1002.slice/session-3.scope",
        ]);
        let sets = read(&root);
        assert_eq!(sets.bulk4.len(), 2);
    }

    /// A process in a stand-in for /proc, named `comm`, in `cgroup`.
    fn process(proc: &Path, pid: u32, comm: &str, cgroup: &str) {
        let dir = proc.join(pid.to_string());
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("comm"), format!("{comm}\n")).unwrap();
        fs::write(dir.join("cgroup"), format!("0::/{cgroup}\n")).unwrap();
    }

    #[test]
    fn only_direct_members_of_app_and_agent_units_need_their_names_read() {
        let app = format!("{ACCOUNT}/app.slice/kitty.scope");
        let host = format!("{ACCOUNT}/agents.slice/{HOSTS}42.service");
        let jobs = format!("{ACCOUNT}/jobs.slice/job.scope");
        let root = tree(&[&app, &host, &jobs]);
        let proc = root.join("proc");
        let run = root.join("run");
        process(&proc, 10, "pi", &app);
        process(&proc, 20, "node", &host);
        process(&proc, 30, "pi", &jobs);
        fs::write(root.join(&app).join("cgroup.procs"), "10\n10\n").unwrap();
        fs::write(root.join(&host).join("cgroup.procs"), "20\n").unwrap();
        fs::write(root.join(&jobs).join("cgroup.procs"), "30\n").unwrap();
        assert_eq!(candidates(&root).unwrap(), [10, 20]);
        let read = || {
            sessions(&root, &proc, &run)
                .iter()
                .map(|s| s.pid)
                .collect::<Vec<_>>()
        };
        assert_eq!(read(), [10, 20]);
        process(&proc, 10, "pi", &jobs);
        assert_eq!(read(), [20], "a process moved out after the listing");
        fs::remove_file(root.join(&host).join("cgroup.procs")).unwrap();
        assert_eq!(candidates(&root), None, "missing members need a proc scan");
        assert_eq!(read(), [20], "a failed listing falls back to proc");
    }

    #[test]
    fn a_pi_whose_turn_nobody_typed_is_bulk_and_one_a_person_typed_is_not() {
        let apps = format!("{ACCOUNT}/app.slice");
        let root = tree(&[
            &format!("{apps}/kitty-1-1.scope"),
            &format!("{apps}/kitty-2-2.scope"),
            &format!("{apps}/kitty-3-3.scope"),
            &format!("{apps}/kitty-4-4.scope"),
        ]);
        let proc = root.join("proc");
        let run = root.join("run");
        process(&proc, 10, "pi", &format!("{apps}/kitty-1-1.scope"));
        process(&proc, 11, "kitty", &format!("{apps}/kitty-1-1.scope"));
        process(&proc, 20, "pi", &format!("{apps}/kitty-2-2.scope"));
        // Two in one window: one typed keeps the window best effort.
        process(&proc, 30, "pi", &format!("{apps}/kitty-3-3.scope"));
        process(&proc, 31, "pi", &format!("{apps}/kitty-3-3.scope"));
        // A pi that's gone since it was found names no cgroup.
        process(&proc, 40, "pi", &format!("{apps}/kitty-9-9.scope"));
        // Outside the apps, where its slice already sorts it.
        process(
            &proc,
            50,
            "pi",
            &format!("{ACCOUNT}/jobs.slice/jobs.service"),
        );
        fs::create_dir_all(run.join("1000/pi/typed")).unwrap();
        fs::write(run.join("1000/pi/typed/20"), "").unwrap();
        fs::write(run.join("1000/pi/typed/31"), "").unwrap();
        let found = sessions(&root, &proc, &run);
        assert_eq!(found.len(), 5, "{found:?}");
        assert_eq!(untyped(&root, &found), [format!("{apps}/kitty-1-1.scope")]);
        // The turn ends and its file goes: it's bulk at once.
        fs::remove_file(run.join("1000/pi/typed/20")).unwrap();
        assert_eq!(untyped(&root, &found).len(), 2);
    }

    /// Agents' windows run in agents.slice, beside the apps rather than in
    /// them: on 9 November about 60 sessions there sent their requests as
    /// Joel's own.
    #[test]
    fn a_pi_in_the_agents_slice_is_sorted_as_one_in_the_apps() {
        let agents = format!("{ACCOUNT}/agents.slice");
        let root = tree(&[
            &format!("{agents}/kitty-1-1.scope"),
            &format!("{agents}/kitty-2-2.scope"),
        ]);
        let proc = root.join("proc");
        let run = root.join("run");
        process(&proc, 10, "pi", &format!("{agents}/kitty-1-1.scope"));
        process(&proc, 20, "pi", &format!("{agents}/kitty-2-2.scope"));
        fs::create_dir_all(run.join("1000/pi/typed")).unwrap();
        fs::write(run.join("1000/pi/typed/20"), "").unwrap();
        let found = sessions(&root, &proc, &run);
        assert_eq!(
            untyped(&root, &found),
            [format!("{agents}/kitty-1-1.scope")],
            "only the agent's window nobody typed in should be bulk: {found:?}"
        );
    }

    /// A pi host is node holding many conversations, typed while a turn a
    /// person typed holds any of them, so it's sorted as a pi's window is.
    #[test]
    fn a_pi_host_is_sorted_as_a_pi_is() {
        let agents = format!("{ACCOUNT}/agents.slice");
        let background = format!("{agents}/pi-host-home-background.service");
        let attended = format!("{agents}/pi-host-home-attended.service");
        let editor = format!("{agents}/kitty-3-3.scope");
        let root = tree(&[&background, &attended, &editor]);
        let proc = root.join("proc");
        let run = root.join("run");
        process(&proc, 10, "node", &background);
        process(&proc, 20, "node", &attended);
        // A language server is node too, and sends no session's requests.
        process(&proc, 30, "node", &editor);
        fs::create_dir_all(run.join("1000/pi/typed")).unwrap();
        fs::write(run.join("1000/pi/typed/20"), "").unwrap();
        let found = sessions(&root, &proc, &run);
        assert_eq!(found.len(), 2, "only the hosts are sessions: {found:?}");
        assert_eq!(
            untyped(&root, &found),
            std::slice::from_ref(&background),
            "the host nobody typed in is bulk, the one typed in isn't: {found:?}"
        );
        fs::remove_file(run.join("1000/pi/typed/20")).unwrap();
        assert_eq!(
            untyped(&root, &found),
            [attended, background],
            "once its typed turn ends, the attended host is bulk too"
        );
    }

    /// pi keeps its connections to the model's server open from turn to
    /// turn, and a connection keeps the class it was given. On 14 November
    /// every request to the proxy went as bulk, so a turn Joel typed into a
    /// host or window that had just run one nobody typed went as bulk too,
    /// on the connection that turn opened. A unit with a typed turn is
    /// named, so its every packet is taken back out of bulk.
    #[test]
    fn a_unit_with_a_typed_turn_is_named_so_its_open_connections_leave_bulk() {
        let agents = format!("{ACCOUNT}/agents.slice");
        let background = format!("{agents}/pi-host-home-background.service");
        let attended = format!("{agents}/pi-host-home-attended.service");
        let window = format!("{agents}/kitty-3-3.scope");
        let root = tree(&[&background, &attended, &window]);
        let proc = root.join("proc");
        let run = root.join("run");
        process(&proc, 10, "node", &background);
        process(&proc, 20, "node", &attended);
        process(&proc, 30, "pi", &window);
        process(&proc, 31, "pi", &window);
        fs::create_dir_all(run.join("1000/pi/typed")).unwrap();
        fs::write(run.join("1000/pi/typed/20"), "").unwrap();
        fs::write(run.join("1000/pi/typed/31"), "").unwrap();
        let found = sessions(&root, &proc, &run);
        assert_eq!(
            typed(&root, &found),
            [window, attended.clone()],
            "the host and the window with a typed turn are named: {found:?}"
        );
        fs::remove_file(run.join("1000/pi/typed/31")).unwrap();
        assert_eq!(
            typed(&root, &found),
            [attended],
            "the window whose typed turn ended is named no more"
        );
    }

    #[test]
    fn a_cgroup_that_isnt_there_is_left_out() {
        let root = tree(&["system.slice"]);
        assert_eq!(read(&root), Sets::default());
    }

    #[test]
    fn a_recreated_unit_changes_the_identity_of_the_same_set() {
        let root = tree(&["app", "first"]);
        let mut sets = Sets {
            app4: vec!["app".into()],
            ..Default::default()
        };
        sets.first[0].push("first".into());
        let ids = sets.ids(&root).expect("both groups");
        assert_eq!(ids.len(), 2);
        fs::rename(root.join("first"), root.join("old")).unwrap();
        assert_eq!(sets.ids(&root), None, "a unit has disappeared");
        fs::create_dir(root.join("first")).unwrap();
        assert_ne!(sets.ids(&root).unwrap(), ids, "new group at the old path");
    }

    #[test]
    fn the_transaction_empties_every_set_and_fills_what_has_members() {
        let sets = Sets {
            bulk1: vec!["build.slice".into()],
            ..Sets::default()
        };
        let local = Local {
            links: vec!["enp1".into(), "wg0".into()],
            vpn_links: vec!["wg0".into()],
            v4: vec!["192.168.4.0/22".into()],
            v6: vec![],
            marks: vec!["0xca6c".into(), "0x80000".into()],
        };
        assert_eq!(
            transaction("shaper", &sets, &local),
            "flush set inet shaper bulk1\n\
             add element inet shaper bulk1 { \"build.slice\" }\n\
             flush set inet shaper bulk2\n\
             flush set inet shaper bulk4\n\
             flush set inet shaper voice2\n\
             flush set inet shaper app4\n\
             flush set inet shaper node5\n\
             flush set inet shaper agents4\n\
             flush set inet shaper video5\n\
             flush set inet shaper first5\n\
             flush set inet shaper first6\n\
             flush set inet shaper first7\n\
             flush set inet shaper first8\n\
             flush set inet shaper awaited5\n\
             flush set inet shaper models5\n\
             flush set inet shaper bulk5\n\
             flush set inet shaper typed5\n\
             flush set inet shaper typed_video5\n\
             flush set inet shaper calling\n\
             flush set inet shaper vpns\n\
             add element inet shaper vpns { 0xca6c, 0x80000 }\n\
             flush set inet shaper vpnlinks\n\
             add element inet shaper vpnlinks { \"wg0\" }\n\
             flush set inet shaper local4\n\
             add element inet shaper local4 { 192.168.4.0/22 }\n\
             flush set inet shaper local6\n\
             flush set inet shaper uplinks\n\
             add element inet shaper uplinks { \"enp1\", \"wg0\" }\n",
            "the transaction left a set unflushed, filled an empty one, or named a member wrong"
        );
    }

    #[test]
    fn names_systemd_makes_are_sayable() {
        for name in [
            "user.slice/user-1000.slice/user@1000.service/jobs.slice/jobs-work.slice",
            "jobs-work-delta-qest202611162lnvls.slice/work-1-2.scope",
            "app.slice/app-kitty\\x2dquick-1234.scope",
            "run-u12.service",
            "dbus-:1.2-org.a11y.atspi.Registry@0.service",
        ] {
            assert!(sayable(name), "{name} was left out of the sets");
        }
    }

    #[test]
    fn a_name_nft_could_misread_is_left_out() {
        let mut sets = Sets::default();
        let sly = "user.slice/a/b/jobs.slice/x\" }\nflush ruleset\n\
                   add element inet shaper bulk4 { \"y";
        sets.bulk4 = vec![sly.into(), "user.slice/a/b/jobs.slice".into()];
        sets.first[0] = vec![sly.into()];
        let text = transaction("shaper", &sets, &Local::default());
        assert!(
            !text.contains("flush ruleset"),
            "a cgroup's name reached root's nft script as commands: {text}"
        );
        assert!(
            text.contains("bulk4 { \"user.slice/a/b/jobs.slice\" }"),
            "the plain name beside it was lost: {text}"
        );
    }

    #[test]
    fn work_put_first_fills_a_set_for_its_depth() {
        let mut sets = Sets::default();
        sets.first[2] = vec!["user.slice/a/b/jobs.slice/c/d/e.slice".into()];
        let text = transaction("shaper", &sets, &Local::default());
        assert!(
            text.contains(
                "flush set inet shaper first6\nflush set inet shaper first7\n\
                 add element inet shaper first7 { \"user.slice/a/b/jobs.slice/c/d/e.slice\" }\n\
                 flush set inet shaper first8\n"
            ),
            "each depth's set is emptied and filled: {text}"
        );
    }

    #[test]
    fn a_call_puts_udp_in_its_set_unquoted() {
        let sets = Sets {
            calling: calling(true),
            ..Sets::default()
        };
        let text = transaction("shaper", &sets, &Local::default());
        assert!(
            text.contains(
                "flush set inet shaper calling\nadd element inet shaper calling { udp }\n"
            ),
            "a call fills the set with the protocol nft names: {text}"
        );
        assert_eq!(
            calling(false),
            Vec::<String>::new(),
            "no call leaves it empty"
        );
    }
}
