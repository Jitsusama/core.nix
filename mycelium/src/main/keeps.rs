//! What a node keeps going for as long as it runs, beside what it
//! serves: its probing of the networks it reaches only at times, the
//! ways it holds, its counting of what it itself takes, and the giving
//! back of the memory it frees.

use std::path::{Path, PathBuf};

use mycelium::daemon::building::Building;
use mycelium::facts::Counted;
use mycelium::link::membership::Realm;
use mycelium::store::folders::Folders;
use mycelium::{itself, link, place};

/// The allocator of the command built for `x86_64` Linux, with glibc or
/// linked whole against musl: jemalloc,
/// whose own thread gives the memory a node frees back to its machine
/// for as long as the node runs. Glibc's keeps what each thread freed
/// for that thread to use again, and a change to a hypha a node shares
/// copies megabytes on whichever of its threads the change lands. The
/// hyphae a node of 35 links shares, changed 2,000 times, leave
/// 1,483 MiB held at rest under glibc's, and 352 MiB with jemalloc
/// loaded before the bench and its thread running, 232 MiB in use
/// under either (`benches/shared`). A node that never rests holds what
/// it freed since that thread last gave it back, in every arena a
/// thread of it freed in, so the command's is built to keep it one
/// second where jemalloc keeps it ten, and in two arenas where
/// jemalloc makes four a processor (`.cargo/config.toml`). While those
/// changes land, on 16 processors and 40 threads, the bench with
/// jemalloc loaded before it holds 732 to 809 MiB as jemalloc comes,
/// 400 to 508 MiB told the second alone, 382 to 409 MiB told the two
/// arenas alone and 328 to 363 MiB told both, 236 to 287 MiB in use
/// under each. By the clock the changes took 60, 59, 67 and 61
/// seconds, and 65 told the second in one arena, on a machine others
/// loaded: a thread's wait for an arena is in those seconds. A node
/// of more threads that allocate at once was not measured. It is
/// every process's of the
/// command, a session's holder and a short verb too, since a program
/// has one allocator.
///
/// The command linked whole against musl for `x86_64` Linux takes it
/// too, thread and words alike, for the lock musl's own allocator
/// has: one, taken by every thread at every ask. A node's one thread
/// serves every link and every session, and waits on that lock while
/// its other threads allocate. Of a node of 72 sessions linked whole,
/// 7,112 samples of that thread in 70 seconds read it inside the
/// allocator in 46.5% and at the lock in 16.2%, and it went to sleep
/// on the lock 149,001 times, 2,100 a second: 19,000 a second in the
/// second and a half round the node's minute, when its other threads
/// took a processor and a half between them, and a line crossing the
/// node then waited 370 to 660 milliseconds where it otherwise waits
/// under 100. jemalloc keeps each thread what it asks for most, so
/// most asks take no lock.
///
/// The command built for a Mac or for aarch64 keeps its system's,
/// which no such measure was taken of; `Cargo.toml` says what else
/// keeps aarch64 from it.
#[cfg(all(
    target_os = "linux",
    target_arch = "x86_64",
    any(target_env = "gnu", target_env = "musl")
))]
#[global_allocator]
static FREES: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

/// The folder of mycelium's own where a node keeps the ways it holds.
pub(super) const WAYS: &str = "ways";

/// Starts what the node of `realm`, whose store is `store` and whose
/// state lies in `state`, keeps for as long as it runs: its probing
/// of what the configuration at `declared` names, the ways it holds
/// where it is told any (`own`, `told`), and its counting of what it
/// itself takes. Each ends with the process, when the node does.
pub(super) fn keeps(
    declared: PathBuf,
    (own, told): (Option<PathBuf>, Option<PathBuf>),
    store: &Folders,
    realm: &Realm,
    state: &Path,
) {
    tokio::spawn(mycelium::reach::keep(declared, place::reached()));
    if let Some(ways) = ways_given(own, told, state, &realm.machine) {
        tokio::spawn(link::ways::keep(ways));
    }
    tokio::spawn(itself::keep(counts_itself(store, realm, state)));
}

/// What the node of `machine` is told of the ways it keeps under
/// `state`, where it is told its own way in `own` or to write those it
/// holds to `told`: told neither, it writes none, and its links still
/// say and keep among those held there, as they are told here.
fn ways_given(
    own: Option<PathBuf>,
    told: Option<PathBuf>,
    state: &Path,
    machine: &str,
) -> Option<link::ways::Given> {
    let folder = state.join(WAYS);
    link::ways::keep_in(folder.clone());
    (own.is_some() || told.is_some()).then(|| link::ways::Given {
        machine: machine.to_owned(),
        own,
        folder,
        told,
    })
}

/// What the node of `realm` counts itself by: the links and presences
/// of `store`, its `state` folder, its kernel's own word and what its
/// process counts of the building of its watches' records, kept beside
/// its socket.
fn counts_itself(store: &Folders, realm: &Realm, state: &Path) -> itself::Given<Folders> {
    itself::Given {
        store: store.clone(),
        machine: realm.machine.clone(),
        record: Counted::beside(&place::reached(), &realm.name),
        state: state.to_owned(),
        procs: "/proc".into(),
        building: Building::of_process(),
        unshared: Building::unshared_of_process(),
    }
}
