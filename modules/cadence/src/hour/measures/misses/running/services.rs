//! Whether each running service runs the program its unit names. A switch
//! writes a service's new unit, but the service's process keeps the program
//! it started with until it restarts, as a unit marked keep-old does by
//! design, and a runtime drop-in that copies a whole `ExecStart` pins it
//! through every switch after. For most of a day, one machine's mycelium
//! node ran a build no lock named, through three switches, while cadence
//! read each mycelium merge as running. So a change reaching a service runs only once that service
//! runs what its unit, as the switch wrote it, names.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::{command, write_whole};

/// Why a change doesn't run yet while a service it reaches runs a build
/// other than the one its unit names, as `UNRUN` follows a merge with.
pub(super) const STALE: &str = "a service it reaches runs a build other than its unit names";

/// Why a change is held open when systemd couldn't list what runs.
pub(super) const UNLISTED: &str = "cadence can't list the services running";

/// Why a change is held open when a service it reaches runs a build cadence
/// couldn't find in the closure its unit names, since `nix-store` failed.
pub(super) const UNREAD: &str = "cadence can't read the build a service it reaches runs";

/// Why a change doesn't run yet while a service it reaches runs the build
/// its node took in place of its unit's: the take may not hold the change.
/// A restart wouldn't mend it, since the node runs the take on purpose, so
/// the miss stays open and counted, as the change isn't live, until the
/// take ends. A node whose unit gives it no key takes none, and starts
/// its unit's own build at its next start, so one still running a build
/// its link names is `STALE`.
pub(super) const TAKEN: &str = "a build the node took runs in its place";

/// The file, in cadence's folder, naming each take the journal was told
/// of, a unit and its build a line, so a take is named once, in the first
/// hour that reads what runs after it starts, rather than every hour it
/// stands. What runs is read only in an hour a change reaches a service,
/// so a take that ends and starts again between two such hours is told
/// once.
const TAKES: &str = "takes";

/// The programs that only run another, a unit's or a process's: the
/// program it's for is the first in the store after them.
const STARTERS: &[&str] = &["env", "bash", "sh", "dash", "python", "node", "perl"];

/// The programs that start a build they're given, as its store path rather
/// than a program in it: mycelium's `starts-its-link` is given the unit's
/// own build and starts that one or the one its link names.
const BUILD_STARTERS: &[&str] = &["starts-its-link"];

/// The services whose process runs another program than the one their
/// unit names, by design, each with why, so they aren't read as stale.
const RUN_ANOTHER: &[(&str, &str)] = &[
    (
        "sessions-kitty.service",
        "its unit waits, then starts the kitty the account's profile holds",
    ),
    (
        "merge-net.service",
        "its watch follows the account profile's merge-net and runs that one",
    ),
];

/// What a running service's process runs, against what its unit names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Runs {
    /// The build its unit names, or one in that build's closure.
    Named,
    /// Another build, as a pinned or not yet restarted service does.
    Another,
    /// A build cadence couldn't find in the named build's closure, since
    /// reading the closure failed.
    Unread,
    /// Exactly the build a build starter's link names, or the one its
    /// program leads on to, which its node took in place of the one its
    /// unit names.
    Taken,
}

/// A take a build starter's link names: the build, and the build its
/// program ends in, which the starter runs, the same build where it
/// leads nowhere else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Take {
    pub(super) build: String,
    pub(super) runs: String,
}

/// A running service, by its unit's name, what its process runs, and the
/// build it took where it runs one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Service {
    pub(super) unit: String,
    pub(super) runs: Runs,
    pub(super) taken: Option<String>,
}

/// Every running service, of the system's and the account's, whose build
/// cadence can read, as `Service`; `None` when systemd can't list them.
/// Each found running another build, or whose closure couldn't be read, is
/// said on stderr, so the hour's journal names it. A service naming no
/// build in the store, as a script run by `bash -c` does, or started by a
/// path outside the store whose executable is only an interpreter, is left
/// to its revision's verdict: either is so every hour, so holding on it
/// would hold every change to its folder for good. A take is said once, as
/// it starts, by `TAKES` in `folder`.
pub(super) fn read(folder: &Path) -> Option<Vec<Service>> {
    let mut services = Vec::new();
    let mut closures = BTreeMap::new();
    for (scope, state) in state_folders(|name| std::env::var(name).ok()) {
        let listed = command(
            "systemctl",
            &[
                scope,
                "list-units",
                "--type=service",
                "--state=running",
                "--no-legend",
                "--plain",
            ],
        )
        .ok()?;
        let units = listed_units(&listed);
        if units.is_empty() {
            continue;
        }
        let mut args = vec![
            scope,
            "show",
            "-p",
            "Id",
            "-p",
            "MainPID",
            "-p",
            "ExecStart",
            "-p",
            "FragmentPath",
        ];
        args.extend(&units);
        let shown = command("systemctl", &args).ok()?;
        let read_closure = |root: &str| {
            closures
                .entry(root.to_owned())
                .or_insert_with(|| closure(root))
                .clone()
        };
        services.extend(judged(
            &shown,
            |path| std::fs::read_to_string(path).ok(),
            running,
            read_closure,
            |folder| take(folder, state.as_deref()),
        ));
    }
    tell_takes(&folder.join(TAKES), &services);
    Some(services)
}

/// The scopes `read` reads, each beside its state folder in `state_folders`.
pub(super) const SCOPES: [&str; 2] = ["--system", "--user"];

/// Each of `SCOPES` with what `%S` stands for in a unit of it, by `var`, the
/// environment: `/var/lib`, and the account's state folder as the user
/// manager reads it, `XDG_STATE_HOME` or else `~/.local/state`. cadence
/// runs under that manager, which gives it its own environment, so it
/// reads the same where nothing sets either for cadence alone.
pub(super) fn state_folders(
    var: impl Fn(&str) -> Option<String>,
) -> [(&'static str, Option<String>); 2] {
    let account =
        var("XDG_STATE_HOME").or_else(|| var("HOME").map(|home| format!("{home}/.local/state")));
    let [system, user] = SCOPES;
    [(system, Some("/var/lib".to_owned())), (user, account)]
}

/// The take a build starter's state folder's link names, as `Take`: the
/// build `taken_link` reads, and where its program ends, since the
/// starter runs the end and a process shows only that.
fn take(folder: &str, state: Option<&str>) -> Option<Take> {
    let build = taken_link(folder, state)?;
    let runs = program_ends(&build).unwrap_or_else(|| build.clone());
    Some(Take { build, runs })
}

/// The build a build's `bin/mycelium` ends in, followed through every
/// link as the starter follows it before it runs it; `None` where it
/// ends nowhere or outside the store, which the starter runs not at all.
fn program_ends(build: &str) -> Option<String> {
    let real = std::fs::canonicalize(Path::new(build).join("bin/mycelium")).ok()?;
    store_root(real.to_str()?)
}

/// The build a build starter's state folder's `links/mycelium` names, as
/// its unit gives the folder, `%S` standing for `state`: a store build's
/// root alone, as a take writes it, or `None`.
fn taken_link(folder: &str, state: Option<&str>) -> Option<String> {
    let folder = match folder.strip_prefix("%S") {
        Some(rest) => format!("{}{rest}", state?),
        None => folder.to_owned(),
    };
    let link = std::fs::read_link(Path::new(&folder).join("links/mycelium")).ok()?;
    let link = link.to_str()?;
    (store_root(link).as_deref() == Some(link)).then(|| link.to_owned())
}

/// Says on stderr, for the hour's journal, each take in `services` that
/// `at` doesn't name, then writes `at` to name those standing now, and
/// answers how many it told, none where `at` can't be read.
fn tell_takes(at: &Path, services: &[Service]) -> usize {
    let was = match std::fs::read_to_string(at) {
        Ok(was) => was,
        // No file yet is no take told yet, as before the first take.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => {
            eprintln!(
                "cadence: can't read the takes told in {}: {error}, so none is told this hour",
                at.display()
            );
            return 0;
        }
    };
    let (told, text) = takes_told(&was, services);
    for line in &told {
        eprintln!("{line}");
    }
    if text != was
        && let Err(error) = write_whole(at, &text)
    {
        eprintln!(
            "cadence: can't keep the takes told in {}: {error}",
            at.display()
        );
    }
    told.len()
}

/// What to tell of the takes in `services`, each one `was`, the takes told
/// before, doesn't name, and the text naming every take standing now.
pub(super) fn takes_told(was: &str, services: &[Service]) -> (Vec<String>, String) {
    let now: Vec<String> = services
        .iter()
        .filter_map(|service| Some(format!("{} {}", service.unit, service.taken.as_ref()?)))
        .collect();
    let told = now
        .iter()
        .filter(|take| !was.lines().any(|line| line == take.as_str()))
        .map(|take| {
            let (unit, build) = take.split_once(' ').unwrap_or((take, ""));
            format!("cadence: {unit}'s node took {build} in place of its unit's build")
        })
        .collect();
    let text = now.iter().fold(String::new(), |mut text, take| {
        text.push_str(take);
        text.push('\n');
        text
    });
    (told, text)
}

/// The services `list-units --plain --no-legend` lists, by their names.
fn listed_units(listed: &str) -> Vec<&str> {
    listed
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .filter(|unit| unit.ends_with(".service"))
        .collect()
}

/// Each service `shown`, the blocks of `systemctl show`, holds, with what
/// it runs: its unit's program read from its unit file, by `fragment`, so
/// a drop-in that copies a whole `ExecStart` can't hide what the switch
/// wrote; what its process runs, by `process`; the closure of its
/// unit's build, by `closure`, where neither matches directly; and, for a
/// build starter, the build its state folder's link names, by `link`.
pub(super) fn judged(
    shown: &str,
    fragment: impl Fn(&str) -> Option<String>,
    process: impl Fn(u32) -> Vec<String>,
    mut closure: impl FnMut(&str) -> Option<BTreeSet<String>>,
    link: impl Fn(&str) -> Option<Take>,
) -> Vec<Service> {
    let mut services = Vec::new();
    for block in shown.split("\n\n") {
        let Some(unit) = field(block, "Id") else {
            continue;
        };
        if RUN_ANOTHER.iter().any(|(another, _)| *another == unit) {
            continue;
        }
        let text = field(block, "FragmentPath").and_then(&fragment);
        let named = text
            .as_deref()
            .and_then(fragment_named)
            .or_else(|| field(block, "ExecStart").and_then(named))
            .and_then(|path| resolved(&path));
        // A unit file that gives its starter no key is read on to what
        // systemd shows, since a drop-in that gives one is what starts.
        let state = text
            .as_deref()
            .and_then(fragment_state)
            .or_else(|| field(block, "ExecStart").and_then(named_state));
        let pid = field(block, "MainPID")
            .and_then(|pid| pid.parse::<u32>().ok())
            .filter(|&pid| pid != 0);
        let (Some(named), Some(programs)) = (named, pid.map(&process)) else {
            continue;
        };
        let Some(mut runs) = runs(&programs, &named, &mut closure) else {
            continue;
        };
        let taken = state
            .filter(|_| runs == Runs::Another)
            .and_then(|state| link(&state))
            .filter(|take| programs.contains(&take.build) || programs.contains(&take.runs))
            .map(|take| take.build);
        if taken.is_some() {
            runs = Runs::Taken;
        }
        match runs {
            Runs::Named | Runs::Taken => {}
            Runs::Another => eprintln!(
                "cadence: {unit} runs {}, not {named}, which its unit names",
                programs.join(" or "),
            ),
            Runs::Unread => eprintln!(
                "cadence: {unit} runs {}, and the closure of {named}, which its unit names, \
                 couldn't be read",
                programs.join(" or "),
            ),
        }
        services.push(Service {
            unit: unit.to_owned(),
            runs,
            taken,
        });
    }
    services
}

/// The value of `name` in a block of `systemctl show`, the first where a
/// unit has several, as `ExecStart` does for each of its commands.
fn field<'a>(block: &'a str, name: &str) -> Option<&'a str> {
    block
        .lines()
        .find_map(|line| line.strip_prefix(name)?.strip_prefix('='))
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

/// The program a unit file's first `ExecStart` names, as `program` reads
/// its words, past the prefixes systemd allows before the path, such as
/// `-` and `@`, and any quotes around each word.
pub(super) fn fragment_named(text: &str) -> Option<String> {
    let words = fragment_words(text)?;
    let (path, rest) = words.split_first()?;
    program(path, rest.iter().copied())
}

/// The words of a unit file's first `ExecStart`, as `fragment_named` reads
/// them.
fn fragment_words(text: &str) -> Option<Vec<&str>> {
    let exec = text
        .lines()
        .find_map(|line| line.trim().strip_prefix("ExecStart="))
        .map(|exec| exec.trim_start_matches(['@', '-', ':', '+', '!']))
        .filter(|exec| !exec.trim().is_empty())?;
    Some(
        exec.split_whitespace()
            .map(|word| word.trim_matches(['"', '\'']))
            .collect(),
    )
}

/// The state folder a unit file's build starter goes by the link in,
/// its first argument, as `%S/mycelium`; `None` for any other program,
/// and for a starter given no key.
fn fragment_state(text: &str) -> Option<String> {
    let words = fragment_words(text)?;
    starter_state(words.first()?, words.into_iter().skip(1))
}

/// The state folder an `ExecStart` as `systemctl show` gives it hands a
/// build starter, as `fragment_state` reads a unit file's.
fn named_state(exec: &str) -> Option<String> {
    let part = |name: &str| {
        exec.split(" ; ")
            .find_map(|part| part.trim_start_matches(['{', ' ']).strip_prefix(name))
    };
    let path = part("path=")?.trim();
    let args = part("argv[]=").unwrap_or_default();
    starter_state(path, args.split_whitespace().skip(1))
}

/// Where `path` is a build starter given a key, the state folder it's
/// given first, before its unit's own build and its keys. One given no
/// key starts its unit's own build whatever its link names, as
/// mycelium's `starts-its-link.sh` says, so it goes by no link: a node
/// of its that still runs the link's build is one a restart mends, and
/// no take. No key is `''` in a unit file, nothing at all as systemd
/// shows an empty word, so the `--` after it, and no word there. Keys
/// beside no first key aren't read for: the module that lays the unit
/// refuses them.
fn starter_state<'a>(path: &str, mut args: impl Iterator<Item = &'a str>) -> Option<String> {
    if !BUILD_STARTERS.contains(&path.rsplit('/').next().unwrap_or(path)) {
        return None;
    }
    let state = args.next()?;
    let _own = args.next()?;
    let key = args.next()?.trim_matches(['"', '\'']);
    (!matches!(key, "" | "--")).then(|| state.to_owned())
}

/// The program an `ExecStart` as `systemctl show` gives it names, as
/// `program` reads its path and arguments.
pub(super) fn named(exec: &str) -> Option<String> {
    let part = |name: &str| {
        exec.split(" ; ")
            .find_map(|part| part.trim_start_matches(['{', ' ']).strip_prefix(name))
    };
    let path = part("path=")?.trim();
    let args = part("argv[]=").unwrap_or_default();
    program(path, args.split_whitespace().skip(1))
}

/// The program a command of `path` and `args` runs: `path`, or where that
/// only starts another, as `env` does, the first program in a store path's
/// `bin` its arguments name, which a setting such as `FOO=/nix/store/...`
/// isn't; or where it starts a build it's given, that build's store path.
fn program<'a>(path: &str, mut args: impl Iterator<Item = &'a str>) -> Option<String> {
    if BUILD_STARTERS.contains(&path.rsplit('/').next().unwrap_or(path)) {
        return args
            .find(|arg| store_root(arg).as_deref() == Some(*arg))
            .map(str::to_owned);
    }
    if !starts_another(path) {
        return Some(path.to_owned());
    }
    args.find(|arg| arg.starts_with("/nix/store/") && arg.contains("/bin/") && !starts_another(arg))
        .map(str::to_owned)
}

/// Whether `path`'s program only runs another, by its name, as
/// `python3.12` is `python`'s.
fn starts_another(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let name = name.strip_suffix(" (deleted)").unwrap_or(name);
    let bare = name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    STARTERS.contains(&bare)
}

/// A unit's program's store path, through any link to it as the unit is
/// now, as `/run/current-system/sw/bin/x` leads to one; `None` for a
/// program outside the store, whose build cadence can't tell, or a bare
/// name.
fn resolved(path: &str) -> Option<String> {
    store_root(path).or_else(|| {
        if !path.starts_with('/') {
            return None;
        }
        let real = std::fs::canonicalize(path).ok()?;
        store_root(real.to_str()?)
    })
}

/// The store path `path` lies in, as `/nix/store/<hash>-<name>`.
pub(super) fn store_root(path: &str) -> Option<String> {
    let rest = path.strip_prefix("/nix/store/")?;
    let name = rest.split('/').next()?;
    let (hash, _) = name.split_once('-')?;
    (hash.len() == 32).then(|| format!("/nix/store/{name}"))
}

/// The builds process `pid` may run, as `programs` reads them.
fn running(pid: u32) -> Vec<String> {
    let Ok(cmdline) = std::fs::read(format!("/proc/{pid}/cmdline")) else {
        return Vec::new();
    };
    let args: Vec<String> = cmdline
        .split(|&b| b == 0)
        .filter(|arg| !arg.is_empty())
        .map(|arg| String::from_utf8_lossy(arg).into_owned())
        .collect();
    let exe = std::fs::read_link(format!("/proc/{pid}/exe"))
        .ok()
        .and_then(|exe| exe.to_str().map(str::to_owned));
    programs(&args, exe.as_deref())
}

/// The builds a process may run: of its first two arguments, those given
/// as a path in the store, since an interpreter's second names its script,
/// and its executable's, which the kernel resolved as it started and the
/// account can't read of root's. Never an argument's link resolved now,
/// which names today's build, not the one the process started with; never
/// an interpreter's, which a new script's closure holds as well as an old
/// one's; and never a later argument's, which is as often a data file in
/// the store, as a service's `words.json` is.
pub(super) fn programs(args: &[String], exe: Option<&str>) -> Vec<String> {
    let found: BTreeSet<String> = args
        .iter()
        .take(2)
        .map(String::as_str)
        .chain(exe)
        .filter(|path| !starts_another(path))
        .filter_map(store_root)
        .collect();
    found.into_iter().collect()
}

/// What a process running one of `programs`, the builds it may run, runs
/// against `named`, its unit's build: it, or one in its closure, as a
/// wrapper's target is, by `closure`; `None` when its builds can't be
/// read at all, or `named` lies outside the store.
pub(super) fn runs(
    programs: &[String],
    named: &str,
    closure: impl FnOnce(&str) -> Option<BTreeSet<String>>,
) -> Option<Runs> {
    let named = store_root(named)?;
    if programs.is_empty() {
        return None;
    }
    if programs.contains(&named) {
        return Some(Runs::Named);
    }
    Some(match closure(&named) {
        Some(closure) if programs.iter().any(|program| closure.contains(program)) => Runs::Named,
        Some(_) => Runs::Another,
        None => Runs::Unread,
    })
}

/// Every store path `root` refers to, itself among them; `None`, said on
/// stderr, when `nix-store` can't list them.
fn closure(root: &str) -> Option<BTreeSet<String>> {
    if !Path::new(root).exists() {
        eprintln!("cadence: {root}, which a running service's unit names, isn't in the store");
        return None;
    }
    match command("nix-store", &["--query", "--requisites", root]) {
        Ok(listed) => Some(listed.lines().map(str::to_owned).collect()),
        Err(error) => {
            eprintln!("cadence: can't read the closure of {root}: {error}");
            None
        }
    }
}

/// The services a change reaches, as the names their units begin with: a
/// mycelium change, mycelium's; a core change, the folder under
/// `modules/` of each file `files` lists, as `model-relay` holds
/// `model-relay-agents.service`.
pub(super) fn reached(repo: &str, files: Option<&str>) -> BTreeSet<String> {
    match repo {
        "mycelium" => BTreeSet::from(["mycelium".to_owned()]),
        "core" => files
            .unwrap_or_default()
            .lines()
            .filter_map(|file| file.strip_prefix("modules/")?.split_once('/'))
            .map(|(folder, _)| folder.to_owned())
            .collect(),
        _ => BTreeSet::new(),
    }
}

/// Why a change reaching the services named `reached` doesn't run yet, if
/// it doesn't: one of them runs another build than its unit names, one's
/// build couldn't be read, or `services`, `None`, couldn't be listed.
pub(super) fn lack(
    reached: &BTreeSet<String>,
    services: Option<&[Service]>,
) -> Option<&'static str> {
    if reached.is_empty() {
        return None;
    }
    let Some(services) = services else {
        return Some(UNLISTED);
    };
    let reached_runs = |runs: Runs| {
        services.iter().any(|service| {
            service.runs == runs && reached.iter().any(|name| reaches(name, &service.unit))
        })
    };
    if reached_runs(Runs::Another) {
        Some(STALE)
    } else if reached_runs(Runs::Unread) {
        Some(UNREAD)
    } else if reached_runs(Runs::Taken) {
        Some(TAKEN)
    } else {
        None
    }
}

/// Whether the service `unit` is one `name` reaches: its name, without
/// `.service` or an instance, is `name` or begins with `name-`.
fn reaches(name: &str, unit: &str) -> bool {
    let stem = unit.strip_suffix(".service").unwrap_or(unit);
    let stem = stem.split_once('@').map_or(stem, |(stem, _)| stem);
    stem == name
        || stem
            .strip_prefix(name)
            .is_some_and(|rest| rest.starts_with('-'))
}

#[cfg(test)]
mod tests;
