//! Where a node keeps things on its machine, by realm: its socket, its own
//! folder, the harness mesh's folders, the harness's quests and machine
//! queue, and what the machine is called.

use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use crate::share::exchange::Places;

mod records;

pub use records::{
    joined_realm, machine, node_machine, record_machine, recorded_machine, settle_named,
    settle_realm,
};

/// The variable naming the login's runtime folder outright, ahead of
/// `XDG_RUNTIME_DIR`, as a Mac's pi host is started with it.
const AGENTS_RUNTIME: &str = "AGENTS_RUNTIME_DIR";

/// The socket the node for `realm` serves, in the login's runtime folder
/// ([`login_runtime`]), or the temporary folder on a system with none.
pub fn socket(realm: &str) -> PathBuf {
    runtime().join(format!("{realm}.sock"))
}

/// The socket a client finds the node for `realm` at: the one it serves
/// ([`socket`]), or while nothing is there, the one a node started before
/// the runtime folder moved still serves ([`former_runtime`]).
pub fn reach(realm: &str) -> PathBuf {
    let name = format!("{realm}.sock");
    found(&runtime().join(&name), former().map(|dir| dir.join(&name)))
}

/// Where a node of `realm` started before the runtime folder moved served
/// its socket, for a node of now to be found there too, by a client of
/// then; none where the folder didn't move.
pub fn former_socket(realm: &str) -> Option<PathBuf> {
    former().map(|dir| dir.join(format!("{realm}.sock")))
}

/// `now` if it is there, else `before` if that is, else `now`, which is
/// where what isn't anywhere yet will be.
pub fn found(now: &Path, before: Option<PathBuf>) -> PathBuf {
    match before {
        Some(before) if !now.exists() && before.exists() => before,
        _ => now.to_owned(),
    }
}

/// The folder of the sessions held in `realm` on this machine, each a
/// holder's socket and record. It stays where it was before the runtime
/// folder moved, so a node of now still finds the sessions a holder of
/// then holds, and moves with the release that reads both folders.
pub fn held(realm: &str) -> PathBuf {
    former()
        .unwrap_or_else(runtime)
        .join(format!("{realm}.held"))
}

/// The record of the harness's machine queue, which says the room the
/// machine has for more work: in the login's runtime folder, so nowhere
/// on a system with none, as the harness keeps it, or in the one it moved
/// from while a harness of then keeps it there.
pub fn queue() -> Option<PathBuf> {
    let record = |dir: PathBuf| dir.join("jobs").join("queue.json");
    login_runtime().map(|dir| found(&record(dir), former_runtime().map(record)))
}

/// Where a node told of no queue's record looks for one another account
/// keeps, as a room's door does where the room's node and its worker
/// share a data home: `queue.json` in mycelium's folder of its data home
/// ([`data_home_of`]). Nowhere where the account has no data home or
/// it isn't named whole from the root.
pub fn found_queue() -> Option<PathBuf> {
    let data_home = data_home_of(env::var_os("XDG_DATA_HOME").as_ref(), env::home_dir())?;
    found_queue_in(&data_home)
}

/// Where a node told of no queue's record looks for one another account
/// keeps, within the data home `data_home`: nowhere under one not named
/// whole from the root, which would be read from wherever the node was
/// started.
fn found_queue_in(data_home: &Path) -> Option<PathBuf> {
    data_home
        .is_absolute()
        .then(|| data_home.join("mycelium").join("queue.json"))
}

/// The status of the machine's disk guard, which says how full each disk
/// is, where the guard keeps it: in `XDG_RUNTIME_DIR`, or on macOS the
/// account's temporary folder, so nowhere on another system with none.
pub fn disk_guard() -> Option<PathBuf> {
    let kept = runtime_of(
        &Variables {
            agents: None,
            xdg: env::var_os("XDG_RUNTIME_DIR"),
        },
        cfg!(target_os = "macos"),
        darwin_temporary_kept,
    )?;
    Some(kept.join("disk-guard").join("status.json"))
}

/// The socket the machine's updater takes asks on, where the system's
/// configuration puts it ([`crate::update`]).
pub fn updater() -> PathBuf {
    if cfg!(target_os = "macos") {
        PathBuf::from("/var/run/update-to-main.sock")
    } else {
        PathBuf::from("/run/update-to-main/ask.sock")
    }
}

/// Where the machine's updater keeps its last update's ending, beside its
/// socket.
pub fn updated() -> PathBuf {
    if cfg!(target_os = "macos") {
        PathBuf::from("/var/run/update-to-main.last.json")
    } else {
        PathBuf::from("/run/update-to-main/last.json")
    }
}

/// The login's own runtime folder, as the harness finds it: what
/// `AGENTS_RUNTIME_DIR` names, else what `XDG_RUNTIME_DIR` names, or on
/// macOS, which has neither, the account's cache folder as the system
/// names it. Not its temporary folder, where it was before: a fenced
/// command's `TMPDIR` is hidden there, and its sockets with it. None on
/// any other system without one.
pub fn login_runtime() -> Option<PathBuf> {
    runtime_of(&variables(), cfg!(target_os = "macos"), darwin_cache)
}

/// Where a Mac kept the login's runtime folder before it moved to the
/// cache folder: the account's temporary folder, where a node, a holder
/// or a harness started before the move still serves, for one release.
/// None off a Mac, where `XDG_RUNTIME_DIR` names the folder, where
/// `AGENTS_RUNTIME_DIR` names one other than the cache folder, as a
/// sandbox does, which nothing of then served in, or where it is the same
/// folder.
pub fn former_runtime() -> Option<PathBuf> {
    former_of(
        &variables(),
        cfg!(target_os = "macos"),
        darwin_cache,
        darwin_temporary_kept,
    )
}

/// The node's folder within [`former_runtime`].
fn former() -> Option<PathBuf> {
    former_runtime().map(|dir| dir.join("mycelium"))
}

/// What the variables naming a runtime folder say, set or not.
struct Variables {
    /// `AGENTS_RUNTIME_DIR`.
    agents: Option<OsString>,
    /// `XDG_RUNTIME_DIR`.
    xdg: Option<OsString>,
}

/// What this process's variables name.
fn variables() -> Variables {
    Variables {
        agents: env::var_os(AGENTS_RUNTIME),
        xdg: env::var_os("XDG_RUNTIME_DIR"),
    }
}

/// A variable's folder, unless it is unset or empty.
fn set(dir: Option<&OsString>) -> Option<PathBuf> {
    dir.filter(|dir| !dir.is_empty()).map(PathBuf::from)
}

/// The runtime folder `named` names, the agents' ahead of XDG's, else on a
/// Mac (`mac`) the one `darwin` gives.
fn runtime_of(
    named: &Variables,
    mac: bool,
    darwin: impl FnOnce() -> Option<PathBuf>,
) -> Option<PathBuf> {
    match set(named.agents.as_ref()).or_else(|| set(named.xdg.as_ref())) {
        Some(dir) => Some(dir),
        None if mac => darwin(),
        None => None,
    }
}

/// The folder the runtime folder `named` gives moved from on a Mac
/// (`mac`): the temporary folder `temporary` gives, unless XDG names the
/// folder, the agents' variable names one other than the cache folder
/// `cache` gives, or the two are one.
fn former_of(
    named: &Variables,
    mac: bool,
    cache: impl Fn() -> Option<PathBuf>,
    temporary: impl FnOnce() -> Option<PathBuf>,
) -> Option<PathBuf> {
    if !mac || set(named.xdg.as_ref()).is_some() {
        return None;
    }
    let now = match set(named.agents.as_ref()) {
        Some(dir) if !same(Some(&dir), cache().as_ref()) => return None,
        Some(dir) => dir,
        None => cache()?,
    };
    temporary().filter(|before| !same(Some(before), Some(&now)))
}

/// Whether two folders are one, a trailing slash or none, as `getconf`
/// ends its folders with one and a variable may not.
fn same(one: Option<&PathBuf>, other: Option<&PathBuf>) -> bool {
    one.zip(other)
        .is_some_and(|(one, other)| one.components().eq(other.components()))
}

/// The account's cache folder on macOS, once `getconf` has named it.
fn darwin_cache() -> Option<PathBuf> {
    static CACHE: OnceLock<Option<PathBuf>> = OnceLock::new();
    CACHE
        .get_or_init(|| darwin_folder("DARWIN_USER_CACHE_DIR"))
        .clone()
}

/// The account's temporary folder on macOS, once `getconf` has named it.
fn darwin_temporary_kept() -> Option<PathBuf> {
    static TEMPORARY: OnceLock<Option<PathBuf>> = OnceLock::new();
    TEMPORARY.get_or_init(darwin_temporary).clone()
}

/// The account's own temporary folder on macOS, as `getconf` says it, or
/// none if it won't.
fn darwin_temporary() -> Option<PathBuf> {
    darwin_folder("DARWIN_USER_TEMP_DIR")
}

/// The account's folder `getconf` names `name` on macOS, or none if it
/// won't say.
fn darwin_folder(name: &str) -> Option<PathBuf> {
    let said = Command::new("/usr/bin/getconf").arg(name).output().ok()?;
    let dir = String::from_utf8(said.stdout).ok()?;
    let dir = dir.trim();
    (said.status.success() && !dir.is_empty()).then(|| PathBuf::from(dir))
}

/// What this machine's configuration declares of it, where the account's
/// built configuration writes it.
pub fn declared() -> PathBuf {
    xdg("XDG_CONFIG_HOME", &[".config"])
        .join("mycelium")
        .join("declared.json")
}

/// The account's theme, where its built configuration writes it: the
/// marks and colours every surface of the account draws from.
pub fn theme() -> PathBuf {
    xdg("XDG_CONFIG_HOME", &[".config"])
        .join("jitsusama")
        .join("theme.json")
}

/// The node's record of which networks this machine's probes reached,
/// beside its sockets, for every realm's node and link to read.
pub fn reached() -> PathBuf {
    runtime().join("reached.json")
}

/// The folder every realm's node on this machine serves its socket in.
pub fn runtime() -> PathBuf {
    login_runtime()
        .unwrap_or_else(env::temp_dir)
        .join("mycelium")
}

/// Mycelium's own folder on this machine: the realm it belongs to, and the
/// claims of the links that carry other machines' sessions here.
pub fn state() -> PathBuf {
    state_home().join("mycelium")
}

/// The harness mesh's folders on this machine, where the harness keeps
/// them.
pub fn mesh() -> PathBuf {
    state_home()
        .join("pi")
        .join("agentic-harness.pi")
        .join("mesh-workflow")
}

/// The sessions' steer inboxes on this machine, a folder an address, where
/// the harness reads them.
pub fn steer() -> PathBuf {
    state_home()
        .join("pi")
        .join("agentic-harness.pi")
        .join("steer")
}

/// The quests' waiting files on this machine, one a quest, where the
/// launcher keeps what each waits on its person for.
pub fn waiting() -> PathBuf {
    state_home().join("mission").join("waiting")
}

/// Where the harness's work broker on this machine cuts its work trees,
/// a folder a tree, and records the sessions holding each, and where pi
/// records the quest each session works.
pub fn trees() -> crate::node::Trees {
    let harness = state_home().join("pi").join("agentic-harness.pi");
    let work = harness.join("work");
    crate::node::Trees {
        root: work.join("trees"),
        records: work.join("cut"),
        sessions: harness.join("quest-workflow").join("sessions"),
    }
}

/// Where pi's hosts on this machine each keep their record of the
/// sessions they hold, a file named by the host's process and its start.
pub fn hosts() -> PathBuf {
    state_home()
        .join("pi")
        .join("agentic-harness.pi")
        .join("hosts")
}

/// Where pi keeps each session's log, in a folder of its working folder's:
/// under `PI_CODING_AGENT_DIR` where that is set, as pi reads it, else in
/// the home's `.pi/agent`.
pub fn logs() -> PathBuf {
    env::var_os("PI_CODING_AGENT_DIR")
        .map_or_else(
            || {
                env::home_dir()
                    .unwrap_or_else(env::temp_dir)
                    .join(".pi")
                    .join("agent")
            },
            PathBuf::from,
        )
        .join("sessions")
}

/// Where the harness marks each session it parks on this machine, a file
/// named by the session's id.
pub fn parked() -> PathBuf {
    state_home()
        .join("pi")
        .join("agentic-harness.pi")
        .join("park-workflow")
        .join("parked")
}

/// Where this machine keeps shared quests, as the harness keeps them: the
/// quest store, the quests' scratch folders and the account's home, with
/// mycelium's own folder `state` for its ledgers.
pub fn shares(state: &Path) -> Places {
    Places {
        quests: xdg("XDG_DATA_HOME", &[".local", "share"])
            .join("pi")
            .join("agentic-harness.pi")
            .join("quest-workflow")
            .join("quests"),
        scratch: xdg("XDG_CACHE_HOME", &[".cache"])
            .join("pi")
            .join("agentic-harness.pi")
            .join("quest-workspace"),
        home: env::home_dir().unwrap_or_else(env::temp_dir),
        state: state.to_owned(),
    }
}

pub(crate) fn state_home() -> PathBuf {
    xdg("XDG_STATE_HOME", &[".local", "state"])
}

/// The folder an XDG variable names, or its default under the home folder.
fn xdg(variable: &str, default: &[&str]) -> PathBuf {
    env::var_os(variable)
        .map(PathBuf::from)
        .or_else(|| {
            env::home_dir().map(|home| default.iter().fold(home, |path, name| path.join(name)))
        })
        .unwrap_or_else(env::temp_dir)
}

/// The data home of an account whose `XDG_DATA_HOME` says `named` and
/// whose home folder is `home`: the folder named, else `.local/share`
/// under its home where the variable is unset or says nothing, and
/// none with neither. Never the temporary folder every other folder
/// here falls to, which any account may write.
fn data_home_of(named: Option<&OsString>, home: Option<PathBuf>) -> Option<PathBuf> {
    set(named).or_else(|| home.map(|home| home.join(".local").join("share")))
}

/// Why a node told of no queue's record looks for none in its data
/// home ([`found_queue`]), in words for its log; none where it looks.
#[must_use]
pub fn found_queue_unlooked() -> Option<String> {
    unlooked_in(data_home_of(env::var_os("XDG_DATA_HOME").as_ref(), env::home_dir()).as_deref())
}

/// Why no record is looked for in `data_home`, or with none, by the
/// rule that says where one is ([`found_queue_in`]).
fn unlooked_in(data_home: Option<&Path>) -> Option<String> {
    let mend = "name one whole from the root in XDG_DATA_HOME, or name the record to the node";
    match data_home {
        None => Some(format!("it has no data home; {mend}")),
        Some(folder) if found_queue_in(folder).is_none() => Some(format!(
            "its data home \"{}\" isn't named whole from the root; {mend}",
            folder.display()
        )),
        Some(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io;

    use super::records::named;
    use super::*;

    const CACHE: &str = "/var/folders/xb/C/";
    const TEMPORARY: &str = "/var/folders/xb/T/";

    fn set_to(agents: Option<&str>, xdg: Option<&str>) -> Variables {
        Variables {
            agents: agents.map(OsString::from),
            xdg: xdg.map(OsString::from),
        }
    }

    #[expect(
        clippy::unnecessary_wraps,
        reason = "it stands in for getconf's folder, which may be none"
    )]
    fn cache() -> Option<PathBuf> {
        Some(PathBuf::from(CACHE))
    }

    #[expect(
        clippy::unnecessary_wraps,
        reason = "it stands in for getconf's folder, which may be none"
    )]
    fn temporary() -> Option<PathBuf> {
        Some(PathBuf::from(TEMPORARY))
    }

    #[test]
    fn a_queues_record_is_looked_for_in_mycelium_s_folder_of_the_data_home() {
        assert_eq!(
            found_queue_in(Path::new("/world/node/share")),
            Some(PathBuf::from("/world/node/share/mycelium/queue.json")),
            "a record another account keeps is looked for at one name in the data home"
        );
        assert_eq!(
            found_queue_in(Path::new("share")),
            None,
            "and nowhere under a data home not named whole from the root, which would be \
             read from wherever the node was started"
        );
        assert_eq!(
            found_queue_in(Path::new("")),
            None,
            "as under one named empty"
        );
    }

    // Councils 000050 and 000052: a node that looks for no record said
    // nothing of it, so a door's record left unread showed only as a
    // room that says no runs in hand. The word is asked of the rule
    // that says where one is looked for, so the two can't part.
    #[test]
    fn a_data_home_no_record_is_looked_for_in_is_said_with_why() {
        let said = |data_home: Option<&str>| unlooked_in(data_home.map(Path::new));
        // Quoted, so a name that only starts with a space shows.
        for (data_home, named) in [
            (Some("share"), "its data home \"share\" isn't named"),
            (Some(" /share"), "its data home \" /share\" isn't named"),
            (None, "it has no data home;"),
        ] {
            let why = said(data_home).unwrap_or_default();
            assert!(
                why.starts_with(named) && why.contains("name one whole from the root"),
                "why none is looked for names the folder, or that there is none: {why:?}"
            );
            let found = data_home.and_then(|folder| found_queue_in(Path::new(folder)));
            assert_eq!(found, None, "and none is looked for there");
        }
        assert_eq!(
            said(Some("/world/node/share")),
            None,
            "one looked in has no why"
        );
        let home = data_home_of(None, Some(PathBuf::from("worker")));
        assert!(
            unlooked_in(home.as_deref()).is_some_and(|why| why.contains("worker")),
            "a home not whole from the root gives a data home that isn't either"
        );
    }

    #[test]
    fn a_data_home_is_the_one_named_else_the_home_s_and_never_a_temporary_folder() {
        let home = || Some(PathBuf::from("/home/tern"));
        let named = OsString::from("/world/node/share");
        assert_eq!(
            data_home_of(Some(&named), home()),
            Some(PathBuf::from("/world/node/share")),
            "the folder its variable names"
        );
        assert_eq!(
            data_home_of(None, home()),
            Some(PathBuf::from("/home/tern/.local/share")),
            "else the one under its home folder"
        );
        assert_eq!(
            data_home_of(Some(&OsString::new()), home()),
            Some(PathBuf::from("/home/tern/.local/share")),
            "as where the variable is set to nothing"
        );
        assert_eq!(
            data_home_of(None, None),
            None,
            "and none with neither: a record another account keeps is never looked for in \
             the temporary folder, which any account may write"
        );
    }

    #[test]
    fn a_mac_keeps_its_runtime_folder_where_the_system_says() {
        assert_eq!(
            runtime_of(&set_to(None, None), true, cache),
            cache(),
            "a Mac, with neither variable, has the account's cache folder"
        );
        assert_eq!(
            runtime_of(&set_to(None, Some("/run/user/501")), true, cache),
            Some(PathBuf::from("/run/user/501")),
            "one that names a runtime folder keeps it"
        );
        assert_eq!(
            runtime_of(&set_to(None, None), false, cache),
            None,
            "another system without one has none"
        );
    }

    #[test]
    fn the_agents_folder_comes_before_every_other() {
        assert_eq!(
            runtime_of(
                &set_to(Some("/sandbox"), Some("/run/user/501")),
                true,
                cache
            ),
            Some(PathBuf::from("/sandbox")),
            "AGENTS_RUNTIME_DIR comes ahead of XDG_RUNTIME_DIR"
        );
        assert_eq!(
            runtime_of(&set_to(Some("/sandbox"), None), false, || None),
            Some(PathBuf::from("/sandbox")),
            "off a Mac too"
        );
        assert_eq!(
            runtime_of(&set_to(Some(""), Some("/run/user/501")), true, cache),
            Some(PathBuf::from("/run/user/501")),
            "an empty one names nothing"
        );
    }

    #[test]
    fn a_mac_finds_what_was_started_before_the_move_in_its_temporary_folder() {
        assert_eq!(
            former_of(&set_to(None, None), true, cache, temporary),
            temporary(),
            "with neither variable"
        );
        assert_eq!(
            former_of(
                &set_to(Some("/var/folders/xb/C"), None),
                true,
                cache,
                temporary
            ),
            temporary(),
            "with the agents' variable naming the cache folder, a slash or none"
        );
    }

    #[test]
    fn nothing_moved_where_the_folder_is_named_otherwise() {
        assert_eq!(
            former_of(&set_to(None, None), false, cache, temporary),
            None,
            "off a Mac"
        );
        assert_eq!(
            former_of(&set_to(None, Some("/run/user/501")), true, cache, temporary),
            None,
            "where XDG_RUNTIME_DIR names it"
        );
        assert_eq!(
            former_of(&set_to(Some("/sandbox"), None), true, cache, temporary),
            None,
            "where the agents' variable names a sandbox nothing of then served in"
        );
        assert_eq!(
            former_of(&set_to(None, None), true, cache, cache),
            None,
            "where the temporary folder is the cache folder"
        );
        assert_eq!(
            former_of(&set_to(None, None), true, || None, temporary),
            None,
            "where the system names no cache folder, so there is no runtime folder"
        );
    }

    #[test]
    fn a_client_finds_the_node_where_it_serves_else_where_it_served() {
        let dir = tempfile::tempdir().expect("a folder");
        let now = dir.path().join("now.sock");
        let before = dir.path().join("before.sock");
        assert_eq!(
            found(&now, Some(before.clone())),
            now,
            "with neither there, where it will be"
        );
        fs::write(&before, b"").expect("the former socket");
        assert_eq!(
            found(&now, Some(before.clone())),
            before,
            "with only the former there, that one"
        );
        fs::write(&now, b"").expect("the socket");
        assert_eq!(
            found(&now, Some(before)),
            now,
            "with both there, the one of now"
        );
        assert_eq!(found(&now, None), now, "where nothing moved");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_mac_names_its_own_temporary_and_cache_folders() {
        for dir in [darwin_temporary(), darwin_cache()] {
            let dir = dir.expect("getconf names it");
            assert!(dir.is_dir(), "{} is a folder", dir.display());
        }
    }

    #[test]
    fn a_machine_goes_by_the_name_given_then_its_nodes_then_the_systems() {
        assert_eq!(
            named(Some("kestrel"), Some("skiff"), "harbour.local"),
            Ok("kestrel".to_owned()),
            "the name given is taken over any other"
        );
        assert_eq!(
            named(None, Some("skiff"), "harbour.local"),
            Ok("skiff".to_owned()),
            "with none given, the one its node recorded"
        );
        assert_eq!(
            named(None, None, "skiff.local"),
            Ok("skiff".to_owned()),
            "with nothing naming it, the system's, up to its first dot"
        );
    }

    #[test]
    fn a_system_name_that_is_no_mesh_name_is_refused_saying_to_name_it() {
        let refused = named(None, None, "(none)").expect_err("(none) names no machine");
        assert!(
            refused.contains("\"(none)\"") && refused.contains("--machine"),
            "the refusal says which name and how to give one: {refused}"
        );
        assert_eq!(
            named(Some("kestrel"), None, "(none)"),
            Ok("kestrel".to_owned()),
            "a machine named otherwise needs no system name"
        );
        let refused = named(Some("a/b"), None, "kestrel").expect_err("a/b names no machine");
        assert!(
            refused.contains("--machine") && refused.contains("\"a/b\""),
            "a name given is held to the same: {refused}"
        );
        let refused = named(None, Some("a b"), "kestrel").expect_err("a b names no machine");
        assert!(
            refused.contains("--machine"),
            "and so is one recorded: {refused}"
        );
    }

    #[test]
    fn a_node_records_its_name_for_every_command_on_its_machine() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        assert_eq!(
            recorded_machine(dir.path()).expect("nothing recorded reads"),
            None,
            "before its node starts, nothing is recorded"
        );
        record_machine(dir.path(), "kestrel").expect("its name is recorded");
        let recorded = || recorded_machine(dir.path()).expect("the record reads");
        assert_eq!(
            recorded(),
            Some("kestrel".to_owned()),
            "after, the name its node goes by"
        );
        // A node settling its realm records its name with it, the first
        // time and each time after, and none in a realm it can't join.
        let settled = |realm, name| settle_named(dir.path(), realm, name);
        settled("work", "osprey").expect("the first realm is taken");
        assert_eq!(recorded(), Some("osprey".to_owned()), "its first name");
        settled("work", "tern").expect("and taken again");
        assert_eq!(recorded(), Some("tern".to_owned()), "under a new name");
        let refused = settled("personal", "skiff").expect_err("another realm");
        assert_eq!(refused.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(recorded(), Some("tern".to_owned()), "its name stands");
    }

    #[test]
    fn a_machine_stays_in_the_realm_it_first_joined() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        settle_realm(dir.path(), "work").expect("the first realm is taken");
        settle_realm(dir.path(), "work").expect("and taken again");
        assert!(
            settle_realm(dir.path(), "personal").is_err(),
            "a second realm is refused"
        );
    }

    // Round 000055 (F4, F18): every command settles its realm, a read
    // alone included, so one of a realm settled already writes nothing,
    // as a machine's state a command may only read must allow.
    #[test]
    fn a_realm_settled_already_is_joined_with_nothing_written() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        fs::write(dir.path().join("realm"), "work\n").expect("a realm is settled");
        settle_realm(dir.path(), "work").expect("the settled realm is joined");
        assert!(
            settle_realm(dir.path(), "personal").is_err(),
            "and another refused"
        );
        assert!(
            !dir.path().join(".realm.lock").exists(),
            "with no lock written for either"
        );
    }

    #[test]
    fn a_realm_record_a_cut_write_left_empty_is_settled_afresh() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        fs::write(dir.path().join("realm"), "").expect("a cut write left the record empty");
        settle_realm(dir.path(), "work").expect("an empty record names no realm");
        assert_eq!(
            fs::read_to_string(dir.path().join("realm")).expect("the record is there"),
            "work\n",
            "the realm is written whole"
        );
        assert!(
            !dir.path().join(".realm.staged").exists(),
            "and nothing staged is left beside it"
        );
        assert!(
            settle_realm(dir.path(), "personal").is_err(),
            "once written, a second realm is refused"
        );
    }

    #[test]
    fn a_link_joins_only_the_realm_its_node_settled() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let record = dir.path().join("realm");
        let refused = |realm| {
            let joined = joined_realm(dir.path(), realm);
            joined.err().map(|error| error.kind())
        };
        let unsettled = Some(io::ErrorKind::NotFound);
        assert_eq!(refused("work"), unsettled, "no record settles none");
        fs::write(&record, "").expect("a cut write left the record empty");
        assert_eq!(refused("personal"), unsettled, "nor an empty one");
        assert!(
            fs::read(&record).expect("it reads").is_empty(),
            "which stays empty"
        );
        settle_realm(dir.path(), "work").expect("the node's start settles it");
        assert_eq!(refused("work"), None, "a link of the settled realm joins");
        let another = Some(io::ErrorKind::PermissionDenied);
        assert_eq!(refused("personal"), another, "another's is refused");
    }
}
