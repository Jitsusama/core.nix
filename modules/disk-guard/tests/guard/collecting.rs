//! The system daemon collecting Nix's garbage, against a fake store and a
//! fake nix that does to it what Nix would.

use crate::daemon::CALM;
use disk_guard::band::Band;
use disk_guard::clock::Tick;
use disk_guard::config::Config;
use disk_guard::daemon::{Guard, Hearing, Places, Senses};
use disk_guard::garbage::BATCH_BYTES;
use disk_guard::moments::Pressure;
use disk_guard::socket::Responder;
use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// How long a wait on the stand-ins may run on an idle host before it
/// fails, which test-pace stretches with the host's load. Every wait passes
/// in under a second on an idle host, but the guard starts every command at
/// idle priority, and a test asserts it, so beside builds at normal priority
/// each stand-in gets a sliver of a core: on 31 October, on a builder at
/// load 97 to 135 on 32 cores, waits of 10 and 30 seconds ran out, and the
/// five minutes waited since have held there. An idle-priority task slows
/// by whether normal work fills the cores, not by load per processor, so
/// pace can't say how far it falls behind: that builder's waits ran over
/// 30 times their idle time, where pace stretches four at most, and a
/// desktop filled by its own work at a load of one would pace them not at
/// all. So the bound stays the five minutes that held. The waits end as
/// soon as what they wait on is seen, so this costs only a test that
/// really hangs.
const AT_IDLE: Duration = Duration::from_secs(300);

fn now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs_f64()
}

std::thread_local! {
    /// When this thread's case first asked for a moment, from which its
    /// later moments are told.
    static BEGUN: std::cell::Cell<Option<f64>> = const { std::cell::Cell::new(None) };
}

/// The moment `seconds` after the case first asked for one, once its
/// store was laid out. Told from the present instead, a moment floated
/// with whatever the builder spent before it was asked for, and a failed
/// listing rests nine times its length: a listing heard 7 s late on a
/// loaded builder, at a moment 7 s later, rested 63 s longer, past the 60 s
/// a case looked beyond its rest. Told from before the store was laid out,
/// a listing at the first moment came before its paths were written, and
/// the guard keeps a path written since its listing.
fn later(seconds: f64) -> f64 {
    BEGUN.with(|begun| {
        begun.get().unwrap_or_else(|| {
            let now = now();
            begun.set(Some(now));
            now
        })
    }) + seconds
}

fn tick() -> Tick {
    Tick {
        wall: now(),
        monotonic: 3600.0,
        suspended: 0.0,
        boot: "test".into(),
    }
}

pub(crate) struct Store {
    _dir: tempfile::TempDir,
    pub(crate) root: PathBuf,
}

impl Store {
    /// A store, and a nix and nix-store over it that log what they're asked
    /// to `log`, each with the scheduling policy it ran under. A path with
    /// `held` beside its `meta` is listed as dead every time and refused by
    /// every delete, as what a build roots again after a listing; one with
    /// `refused` can't be deleted, as a Mac's protected app, and stops a
    /// delete there, the paths before it gone; one with `lingers` Nix says
    /// it deleted and leaves, as what an evaluation registers again; while
    /// `listing-slow` is there, every listing after the first waits on it,
    /// and while `slow` is there a linking ends only when it is stopped: a
    /// linking that ended by itself after a time ended as done on a loaded
    /// builder, before the case that stops it had seen what it waits for.
    /// It ends with the process that ran it too, so a run of the cases
    /// killed part way leaves no linking waiting on a folder nothing removes.
    /// While `hold-begins` is there, each delete and each expiry leaves the
    /// writers' mark `velocity-hold/disk-writers`, as a build begun beside
    /// a pass does.
    pub(crate) fn new() -> Store {
        Store::within(tempfile::tempdir().unwrap())
    }

    /// As `new`, on a tmpfs, for a case that moves its free space by
    /// writing (`steps::on_shm`).
    pub(crate) fn on_shm() -> Store {
        Store::within(tempfile::tempdir_in("/dev/shm").unwrap())
    }

    fn within(dir: tempfile::TempDir) -> Store {
        BEGUN.with(|begun| begun.set(None));
        let root = fs::canonicalize(dir.path()).unwrap();
        for sub in [
            "store",
            "bin",
            "state",
            "proc",
            "boot/EFI/Linux",
            "profiles",
            "temproots",
        ] {
            fs::create_dir_all(root.join(sub)).unwrap();
        }
        let log = root.join("log");
        // The scheduling policy a script runs under, field 41 of its stat,
        // read by builtins alone, as is the pause while a listing waits: a
        // `cut` and a `sleep` forked at idle priority beside a loaded
        // builder's builds slowed the listings until a wait gave up. A
        // script's name holds no space, so the fields split as `cut` split
        // them.
        let read_policy = "field_41() { shift 40; policy=$1; }\n\
                           read -r stat < /proc/$$/stat; field_41 $stat\n";
        let policy = "$policy";
        // What a listing reads to pause, and never hears from. Only bash's
        // `read` times out in a fraction of a second, so bash runs them.
        let never = root.join("never");
        silent_pipe(&never);
        let bash = crate::garbage::bash();
        let script = |name: &str, body: String| {
            crate::garbage::script_in(&root.join("bin").join(name), &bash, &body);
        };
        // Linking logs apart, so the garbage's log reads as it did.
        let linked = root.join("linked");
        script(
            "systemd-run",
            "[ \"$1\" = --scope ] || exit 9\n\
             while [ \"$1\" != -- ]; do shift; done; shift\n\
             exec \"$@\"\n"
                .to_owned(),
        );
        script(
            "nix-store",
            format!(
                "{read_policy}\
                 if [ \"$*\" = --optimise ]; then\n\
                   echo \"optimise {policy}\" >> {linked}\n\
                   [ -e {slow}-broken ] && {{ echo 'error: database is locked' >&2; exit 1; }}\n\
                   if [ -e {slow} ]; then\n\
                     trap 'echo stopped >> {linked}; exit 1' TERM\n\
                     while [ -e {slow} ] && kill -0 $PPID 2>/dev/null; do\n\
                       read -r -t 0.05 nothing <> {never}\n\
                     done\n\
                   fi\n\
                   echo '1.0 GiB freed by hard-linking 3 files' >&2; exit 0\n\
                 fi\n\
                 [ \"$*\" = '{listing}' ] || exit 9\n\
                 echo \"list {policy}\" >> {log}\n\
                 if [ -e {listed} ]; then while [ -e {slow_list} ]; do\n\
                   read -r -t 0.05 nothing <> {never}\n\
                 done; fi\n\
                 : > {listed}\n\
                 [ -e {broken} ] && {{ echo 'error: a temporary file went' >&2; exit 1; }}\n\
                 for p in {store}/*; do [ -e \"$p/meta\" ] || [ -e \"$p/disk.img\" ] || continue\n\
                   [ -e \"$p/alive\" ] && [ ! -e {stale} ] || echo \"$p\"\n\
                 done\n\
                 rm -f {stale}; exit 0\n",
                listing = crate::garbage::LISTING,
                log = log.display(),
                store = root.join("store").display(),
                linked = linked.display(),
                slow = root.join("slow").display(),
                broken = root.join("listing-broken").display(),
                listed = root.join("listed").display(),
                slow_list = root.join("listing-slow").display(),
                never = never.display(),
                stale = root.join("listing-stale").display(),
            ),
        );
        script(
            "nix",
            format!(
                "{read_policy}\
                 [ \"$1 $2\" = '--extra-experimental-features nix-command' ] || exit 9\nshift 2\n\
                 case \"$1 $2\" in\n\
                 'path-info --json') [ \"$3\" = --offline ] || exit 9; shift 3\n\
                   printf '{{'; sep=''\n\
                   for p in \"$@\"; do\n\
                     [ -e \"$p/meta\" ] || {{ printf '%s\"%s\":null' \"$sep\" \"$p\"; sep=,; continue; }}\n\
                     read t s < \"$p/meta\"\n\
                     printf '%s\"%s\":{{\"narSize\":%s,\"registrationTime\":%s,\"references\":[%s]}}' \
                       \"$sep\" \"$p\" \"$s\" \"$t\" \"$(cat \"$p/refers\" 2>/dev/null)\"; sep=,\n\
                   done; printf '}}' ;;\n\
                 'store delete') shift 2\n\
                   given=''; for a in \"$@\"; do\n\
                     if [ \"$a\" = --stdin ]; then given=\"$given $(cat)\"; else given=\"$given $a\"; fi\n\
                   done; set -- $given\n\
                   [ -e {slow_delete} ] && sleep 2\n\
                   if [ \"$1\" = --offline ]; then shift; else\n\
                     for p in \"$@\"; do [ -e \"$p/meta\" ] && continue\n\
                       echo \"refused $*\" >> {log}\n\
                       echo \"error: unable to download 'https://cache.nixos.org/${{p##*/}}.narinfo': \
                         Could not resolve hostname\" >&2; exit 1\n\
                     done\n\
                   fi\n\
                   echo \"delete $*\" >> {log}\n\
                   [ -e {begins} ] && : > {mark}\n\
                   for p in \"$@\"; do\n\
                     [ -e \"$p/alive\" ] || [ -e \"$p.alive\" ] || [ -e \"$p/held\" ] || continue\n\
                     echo \"error: Cannot delete path '$p' since it is still alive.\" >&2; exit 1\n\
                   done\n\
                   for p in \"$@\"; do\n\
                     [ -e \"$p/refused\" ] && {{ echo \"error: fchmodat \\\"$p/Applications/X.app\\\": \
                       Operation not permitted\" >&2; exit 1; }}\n\
                     [ -e \"$p/lingers\" ] || rm -r \"$p\"\n\
                   done ;;\n\
                 'store gc') shift 2; echo \"gc $* {policy}\" >> {log} ;;\n\
                 'config show') [ \"$3\" = min-free ] || exit 9\n\
                   echo asked >> {min_free}-asked; cat {min_free} ;;\n\
                 *) exit 9 ;;\n\
                 esac\n",
                log = log.display(),
                min_free = root.join("min-free").display(),
                slow_delete = root.join("delete-slow").display(),
                begins = root.join("hold-begins").display(),
                mark = root.join("velocity-hold/disk-writers").display(),
            ),
        );
        script(
            "nix-env",
            format!(
                "{read_policy}\
                 [ \"$1 $3\" = '-p --delete-generations' ] || exit 9\n\
                 echo \"expire $* {policy}\" >> {log}\n\
                 [ -e {begins} ] && : > {mark}\n\
                 profile=$2; shift 3\n\
                 for n in \"$@\"; do rm \"$profile-$n-link\"; done\n",
                log = log.display(),
                begins = root.join("hold-begins").display(),
                mark = root.join("velocity-hold/disk-writers").display(),
            ),
        );
        Store { _dir: dir, root }
    }

    /// The profile `name`, under `profiles/` or deeper, with a generation
    /// for each `(number, days ago)`, `current` being the one in use.
    fn profile(&self, name: &str, generations: &[(u32, f64)], current: u32) -> PathBuf {
        let path = self.root.join("profiles").join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let file = path.file_name().unwrap().to_str().unwrap();
        crate::generations::profile_at(path.parent().unwrap(), file, generations, current, now())
    }

    /// A boot entry for the system's generation `number`, as lanzaboote
    /// names it.
    fn entry(&self, number: u32) {
        let name = format!("nixos-generation-{number}-abcdefgh.efi");
        fs::write(self.root.join("boot/EFI/Linux").join(name), "").unwrap();
    }

    /// The `expire` lines logged, each with its policy.
    pub(crate) fn expired(&self) -> Vec<String> {
        self.log()
            .into_iter()
            .filter(|line| line.starts_with("expire"))
            .collect()
    }

    /// A dead store path registered `ago` seconds since, of `size` bytes.
    fn dead(&self, name: &str, ago: f64, size: u64) -> PathBuf {
        let path = self.root.join("store").join(name);
        fs::create_dir_all(&path).unwrap();
        fs::write(
            path.join("meta"),
            format!("{} {size}\n", disk_guard::units::whole(now() - ago)),
        )
        .unwrap();
        path
    }

    /// A config keeping young garbage as a rebuild cache, as the guard did
    /// by default, so the policy's order can be shown.
    pub(crate) fn config(&self, filling: &str, nearly_full: &str) -> Config {
        self.config_keeping(
            filling,
            nearly_full,
            r#""garbage": { "keep": "3d", "budget": "10%" },"#,
        )
    }

    /// A config with the guard's own garbage policy, as a machine has.
    fn config_as_given(&self, filling: &str, nearly_full: &str) -> Config {
        self.config_keeping(filling, nearly_full, "")
    }

    fn config_keeping(&self, filling: &str, nearly_full: &str, garbage: &str) -> Config {
        self.config_linking(filling, nearly_full, garbage, "null")
    }

    /// A config whose linking runs in `hours`, a JSON string or null for
    /// any hour, so the other cases here run whatever the hour.
    fn config_linking(
        &self,
        filling: &str,
        nearly_full: &str,
        garbage: &str,
        hours: &str,
    ) -> Config {
        Config::parse(&format!(
            r#"{{ "version": 1, "scope": "system", "status_file": true,
                 "bands": {{ "filling": "{filling}", "nearly_full": "{nearly_full}",
                            "critically_full": "0%", "target": "{filling}" }},
                 "nix": {{ "bin": "{0}/bin/nix", "store": "{0}/store",
                          "temp_roots": "{0}/temproots", "roots": "{0}/gcroots",
                          "profiles": "{0}/profiles", "generations": {{ "keep": 2 }} }},
                 {garbage}
                 "dedupe": {{ "systemd_run": "{0}/bin/systemd-run", "hours": {hours} }},
                 "boot": "{0}/boot",
                 "sources": {{}} }}"#,
            self.root.display()
        ))
        .unwrap()
    }

    pub(crate) fn guard(&self, config: Config) -> Guard {
        Guard::new(
            crate::unpaced(config),
            &Places {
                boot: None,
                state: self.root.join("state"),
                status: Some(self.root.join("status.json")),
                processes: self.root.join("proc"),
                system: None,
                running: vec![self.root.join("running")],
            },
        )
        .unwrap()
    }

    /// Has the running system be what generation `number` links to.
    fn running(&self, number: u32) {
        std::os::unix::fs::symlink(
            format!("/nix/store/{number}-system"),
            self.root.join("running"),
        )
        .unwrap();
    }

    /// Has `guard` hear that a user daemon spoke for the store's filesystem
    /// `ago` since, giving where to ask it to collect. A word spoken no
    /// time ago is spoken again each second while the guard hears, as a
    /// user daemon's heartbeat does: one lasts a minute by the real
    /// clock, which a loaded builder's waits on a listing outrun.
    pub(crate) fn spoken_for(
        &self,
        guard: &mut Guard,
        ago: Duration,
    ) -> mpsc::Sender<(PathBuf, Band, Responder)> {
        let device = disk_guard::pool::pool(&self.root.join("store")).unwrap();
        let at = Instant::now().checked_sub(ago).unwrap();
        let spoken = Arc::new(Mutex::new(HashMap::from([(device, at)])));
        if ago.is_zero() {
            let heard = Arc::downgrade(&spoken);
            std::thread::spawn(move || {
                while let Some(spoken) = heard.upgrade() {
                    spoken.lock().unwrap().insert(device, Instant::now());
                    drop(spoken);
                    std::thread::sleep(Duration::from_secs(1));
                }
            });
        }
        let (asking, collects) = mpsc::channel();
        guard.hear(Hearing { spoken, collects });
        asking
    }

    /// Asks the guard over `asking` to collect this store, as a user
    /// daemon whose disk reads `band` asks, and steps the guard once.
    /// Answers the end of the socket its reply comes to, which a case
    /// keeps to its end so the guard's answer finds a reader.
    pub(crate) fn asked(
        &self,
        guard: &mut Guard,
        asking: &mpsc::Sender<(PathBuf, Band, Responder)>,
        band: Band,
    ) -> UnixStream {
        let (ours, theirs) = UnixStream::pair().unwrap();
        asking
            .send((self.root.join("store"), band, Responder::new(theirs)))
            .unwrap();
        guard.step(&tick(), &CALM).unwrap();
        ours
    }

    /// What linking the store's files logged, each run with its policy.
    fn linked(&self) -> Vec<String> {
        let log = fs::read_to_string(self.root.join("linked")).unwrap_or_default();
        log.lines().map(str::to_owned).collect()
    }

    /// The journal's lines for how linking runs ended, oldest first.
    fn deduped(&self) -> Vec<serde_json::Value> {
        let journal = fs::read_to_string(self.root.join("state/journal.jsonl")).unwrap_or_default();
        journal
            .lines()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
            .filter(|line| line["kind"] == "dedupe" && line["reason"] != disk_guard::pass::LINKING)
            .collect()
    }

    /// The journal's lines for passes, oldest first.
    pub(crate) fn passes(&self) -> Vec<serde_json::Value> {
        let journal = fs::read_to_string(self.root.join("state/journal.jsonl")).unwrap_or_default();
        journal
            .lines()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
            .filter(|line| line["event"] == "pass")
            .collect()
    }

    /// Has the guard remember a linking run that finished `ago` since.
    fn remember_deduped(&self, ago: f64) {
        let memory = disk_guard::state::Memory {
            deduped: Some(disk_guard::dedupe::Deduped {
                at: now() - ago,
                freed: 1 << 40,
            }),
            ..Default::default()
        };
        disk_guard::state::save(&self.root.join("state/memory.json"), &memory).unwrap();
    }

    /// Has the guard's next start upkeep at once, as one on a new binary
    /// does, which each switch that changes the guard brings.
    fn upkeep_due(&self) {
        let path = self.root.join("state/memory.json");
        let mut memory: disk_guard::state::Memory =
            disk_guard::state::load(&path).unwrap().unwrap_or_default();
        memory.upkept = None;
        disk_guard::state::save(&path, &memory).unwrap();
    }

    fn gc_ran(&self) -> bool {
        self.log().iter().any(|line| line.starts_with("gc "))
    }

    pub(crate) fn log(&self) -> Vec<String> {
        let log = fs::read_to_string(self.root.join("log")).unwrap_or_default();
        log.lines().map(str::to_owned).collect()
    }

    /// Steps `guard` until `done` holds, as the listing runs apart: for
    /// as long as a loaded machine takes to run its few shell stand-ins.
    pub(crate) fn step_until(&self, guard: &mut Guard, done: impl Fn(&Store) -> bool) {
        let started = test_pace::Timed::start();
        while !done(self) {
            assert!(
                started.within(AT_IDLE),
                "{}: {:?}",
                started.said(AT_IDLE),
                self.log()
            );
            guard.step(&tick(), &CALM).unwrap();
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

const DAY: f64 = 86400.0;

#[test]
fn routine_upkeep_lists_garbage_at_idle_and_takes_what_is_old() {
    let store = Store::new();
    let old = store.dead("aaa-old", 10.0 * DAY, 4096);
    let young = store.dead("bbb-young", 3600.0, 4096);
    let mut guard = store.guard(store.config("0%", "0%"));
    store.step_until(&mut guard, |_| !old.exists());
    let log = store.log();
    assert_eq!(log[0], "list 5", "listed at idle priority");
    assert_eq!(log[1], format!("delete {}", old.display()));
    assert!(young.exists(), "young garbage within budget stays");
    assert_eq!(log.len(), 2, "{log:?}");
}

// The store's runtime roots were read from /proc alone, which a Mac
// doesn't have, so a guard there saw no running program holding anything:
// on 12 November one deleted store files two running sessions had mapped.
// Where they can't be read, as a config may say, a nearly full store is
// neither listed nor collected, by its own batches or Nix's.
#[test]
fn a_guard_that_cant_read_the_processes_leaves_the_store_alone() {
    let store = Store::new();
    let old = store.dead("aaa-old", 10.0 * DAY, 4096);
    let mut config = store.config("100%", "100%");
    config.nix.runtime_roots = false;
    let mut guard = store.guard(config);
    for _ in 0..20 {
        guard.step(&tick(), &CALM).unwrap();
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(old.exists(), "collected blind: {:?}", store.log());
    assert_eq!(
        store.log(),
        Vec::<String>::new(),
        "the store was listed or collected"
    );
}

#[test]
fn garbage_a_running_build_holds_is_left_for_a_later_pass() {
    // Nix would refuse it, and each refusal costs a delete its whole look
    // for roots; on a busy machine that was most of a core freeing nothing.
    let store = Store::new();
    let held = store.dead("aaa-held.drv", 10.0 * DAY, 4096);
    let free = store.dead("bbb-free", 10.0 * DAY, 4096);
    fs::write(
        store.root.join("temproots/4242"),
        format!("{}\0", held.display()),
    )
    .unwrap();
    let mut guard = store.guard(store.config("0%", "0%"));
    store.step_until(&mut guard, |_| !free.exists());
    let deletes = deletes_asked(&store);
    assert_eq!(deletes, [format!("delete {}", free.display())]);
    assert!(held.exists(), "a temporary root holds it");
}

#[test]
fn garbage_a_running_process_has_open_is_left_for_a_later_pass() {
    // As a test VM's virtiofsd keeps open each store path its machine
    // looked at, which Nix counts as a root.
    let store = Store::new();
    let open = store.dead("aaa-open", 10.0 * DAY, 4096);
    let free = store.dead("bbb-free", 10.0 * DAY, 4096);
    fs::create_dir_all(store.root.join("proc/4242/fd")).unwrap();
    std::os::unix::fs::symlink(open.join("meta"), store.root.join("proc/4242/fd/7")).unwrap();
    let mut guard = store.guard(store.config("0%", "0%"));
    store.step_until(&mut guard, |_| !free.exists());
    let deletes = deletes_asked(&store);
    assert_eq!(deletes, [format!("delete {}", free.display())]);
    assert!(open.exists(), "a process has it open");
}

// A Mac's kernel names a file by whichever of its hard links it last
// looked up, so a program running from a store path Nix has linked can
// name only `.links/<hash>` in the store: on 12 November 29 files ruby,
// git and the terminal had mapped were left only there.
#[test]
fn garbage_a_process_holds_by_a_hard_link_is_left_for_a_later_pass() {
    let store = Store::new();
    let linked = store.dead("aaa-linked", 10.0 * DAY, 4096);
    let free = store.dead("bbb-free", 10.0 * DAY, 4096);
    fs::create_dir_all(linked.join("lib")).unwrap();
    fs::write(linked.join("lib/libruby.dylib"), "ruby").unwrap();
    let links = store.root.join("store/.links");
    fs::create_dir_all(&links).unwrap();
    fs::hard_link(linked.join("lib/libruby.dylib"), links.join("0abc")).unwrap();
    fs::create_dir_all(store.root.join("proc/4242")).unwrap();
    fs::write(
        store.root.join("proc/4242/maps"),
        format!(
            "7f00-7f01 r-xp 00000000 00:1f 42    {}\n",
            links.join("0abc").display()
        ),
    )
    .unwrap();
    let mut guard = store.guard(store.config("0%", "0%"));
    store.step_until(&mut guard, |_| !free.exists());
    let deletes = deletes_asked(&store);
    assert_eq!(
        deletes,
        [format!("delete {}", free.display())],
        "a path a process maps by its hard link went"
    );
    assert!(linked.exists(), "a process has a file of it mapped");
}

// From 04:11 on 12 November a Mac's guard failed 33 passes of 87 on one
// app in its store, which macOS forbade it to change, and freed nothing
// beside it each time.
#[test]
fn garbage_the_system_refuses_to_delete_is_left_and_not_tried_again() {
    let store = Store::new();
    let refused = store.dead("aaa-refused", 12.0 * DAY, 4096);
    fs::write(refused.join("refused"), "").unwrap();
    let free = store.dead("bbb-free", 10.0 * DAY, 4096);
    let mut guard = store.guard(store.config("0%", "0%"));
    store.step_until(&mut guard, |_| !free.exists());
    // The next listing, six hours on, names it dead again.
    let later = store.dead("ccc-later", 10.0 * DAY, 4096);
    step_later_until(&store, &mut guard, 7.0 * 3600.0, &CALM, |_, _| {
        !later.exists()
    });
    assert_eq!(lists(&store), 2, "{:?}", store.log());
    let tried: Vec<String> = store
        .log()
        .into_iter()
        .filter(|line| line.starts_with("delete") && line.contains("aaa-refused"))
        .collect();
    assert_eq!(
        tried.len(),
        1,
        "what the system refused was tried again: {tried:?}"
    );
    assert!(refused.exists(), "the system refuses to let it go");
}

// Nix deletes no path while one outside the delete refers to it, dead
// or not, so what a refused app refers to was refused in its turn at
// every listing, each refusal a whole look for roots.
#[test]
fn what_garbage_the_system_refuses_refers_to_is_left_with_it() {
    let store = Store::new();
    let refused = store.dead("aaa-refused", 12.0 * DAY, 4096);
    fs::write(refused.join("refused"), "").unwrap();
    let needed = store.dead("bbb-needed", 11.0 * DAY, 4096);
    fs::write(refused.join("refers"), format!("\"{}\"", needed.display())).unwrap();
    // Nix refuses it for as long as the app stands.
    fs::write(needed.with_extension("alive"), "").unwrap();
    let free = store.dead("ccc-free", 10.0 * DAY, 4096);
    let mut guard = store.guard(store.config("0%", "0%"));
    store.step_until(&mut guard, |_| !free.exists());
    // The next listing, six hours on, names both dead again.
    let later = store.dead("ddd-later", 10.0 * DAY, 4096);
    let tried = |store: &Store| -> Vec<String> {
        let offered = |line: &String| line.starts_with("delete") && line.contains("bbb-needed");
        store.log().into_iter().filter(offered).collect()
    };
    step_later_until(&store, &mut guard, 7.0 * 3600.0, &CALM, |store, _| {
        !later.exists() || tried(store).len() > 1
    });
    assert_eq!(lists(&store), 2, "{:?}", store.log());
    let tried = tried(&store);
    assert_eq!(
        tried.len(),
        1,
        "what a path the system refused refers to was offered again without it: {tried:?}"
    );
    assert!(needed.exists(), "what the refused app refers to went");
}

#[test]
fn what_nix_never_registered_goes_with_the_dead_in_a_delete_that_asks_no_substituter() {
    // Asked to delete a path it never registered, Nix looks it up in each
    // substituter first; the system unit has no network, so the whole
    // delete failed, and from 14:55 on 11 November a laptop's guard freed
    // nothing from its store for hours.
    let store = Store::new();
    let dead = store.dead("aaa-dead", 10.0 * DAY, 4096);
    let killed = store.root.join("store/bbb-killed-image");
    fs::create_dir_all(&killed).unwrap();
    fs::write(killed.join("disk.img"), vec![1u8; 8192]).unwrap();
    let mut guard = store.guard(store.config_as_given("0%", "0%"));
    let senses = CALM;
    step_later_until(&store, &mut guard, 2.0 * 3600.0, &senses, |store, _| {
        store
            .log()
            .iter()
            .any(|line| line.starts_with("delete") || line.starts_with("refused"))
    });
    let log = store.log();
    assert!(
        !log.iter().any(|line| line.starts_with("refused")),
        "a delete went to the substituters: {log:?}"
    );
    step_later_until(&store, &mut guard, 2.0 * 3600.0, &senses, |_, _| {
        !dead.exists() && !killed.exists()
    });
}

#[test]
fn many_small_paths_go_in_one_delete() {
    // Each delete costs Nix a whole look for roots and a read of every
    // entry in its links folder, five to eight minutes a call on 21
    // November whatever it deleted, so a batch closes only at its size,
    // past the 2,000 paths it once closed at.
    let store = Store::new();
    let dead: Vec<PathBuf> = (0..2001)
        .map(|n| store.dead(&format!("{n:04}-small.drv"), 10.0 * DAY, 4096))
        .collect();
    let mut guard = store.guard(store.config("0%", "0%"));
    store.step_until(&mut guard, |_| dead.iter().all(|path| !path.exists()));
    let deletes = store
        .log()
        .into_iter()
        .filter(|line| line.starts_with("delete"))
        .count();
    assert_eq!(deletes, 1, "2,001 small paths took {deletes} deletes");
}

#[test]
fn a_batch_that_meets_garbage_come_alive_has_the_store_listed_again() {
    // A build that roots a closure the listing called garbage makes Nix
    // refuse its batch a path at a time, each refusal a whole look for
    // roots; a batch made again from the same listing met them again, and
    // the guard spent most of a core for hours freeing nothing.
    let store = Store::new();
    let alive: Vec<PathBuf> = (0..4)
        .map(|n| store.dead(&format!("{n}-revived"), 10.0 * DAY, 4096))
        .collect();
    for path in &alive {
        fs::write(path.join("alive"), "").unwrap();
    }
    let free = store.dead("zzz-free", 10.0 * DAY, 4096);
    fs::write(store.root.join("listing-stale"), "").unwrap();
    let mut guard = store.guard(store.config("0%", "0%"));
    store.step_until(&mut guard, |store| lists(store) == 2);
    // An hour on, past the rest a delete earns, which the batch refused
    // a path at a time earned too, as its looks for roots cost as much.
    step_later_until(&store, &mut guard, 3600.0, &CALM, |_, _| !free.exists());
    assert_eq!(lists(&store), 2, "{:?}", store.log());
    assert!(alive.iter().all(|path| path.exists()), "a root holds them");
}

#[test]
fn a_listing_found_stale_offers_no_more_batches_until_the_next_is_heard() {
    // Builds root again what a listing called dead, hundreds of roots
    // reaching into a batch within minutes, so on 28 October batch after
    // batch from one listing was refused, each a whole look for roots,
    // while the listing that would cure it waited on the lock they took.
    let store = Store::new();
    for n in 0..4 {
        let path = store.dead(&format!("{n}-held"), 10.0 * DAY, 4096);
        fs::write(path.join("held"), "").unwrap();
    }
    let free = store.dead("zzz-free", 10.0 * DAY, 4096);
    fs::write(store.root.join("listing-slow"), "").unwrap();
    let mut guard = store.guard(store.config("0%", "0%"));
    store.step_until(&mut guard, |store| batches_begun(store) > 0);
    // Processes holding paths come and go all the while, each a reason to
    // collect again.
    for pid in 9000..9020 {
        let file = store.root.join("temproots").join(pid.to_string());
        fs::write(&file, "").unwrap();
        guard.step(&tick(), &CALM).unwrap();
        fs::remove_file(&file).unwrap();
        guard.step(&tick(), &CALM).unwrap();
    }
    let begun = batches_begun(&store);
    fs::remove_file(store.root.join("listing-slow")).unwrap();
    assert_eq!(begun, 1, "{:?}", store.log());
    assert!(free.exists(), "refused with the batch");
}

#[test]
fn a_pass_offers_nix_no_batch_after_one_is_found_stale() {
    // Builds root again what a listing called dead, so on 28 October a
    // pass that met it in one batch went on to meet it in every other,
    // 37 deletes a minute each refused whole.
    let store = Store::new();
    // The four largest fill the first batch of 8 GiB. Largest go first with
    // no cache kept, and oldest first with one, so each larger is older by
    // ten seconds: dated alike, a second turning while these were made
    // dated the smallest older, and it went first.
    for n in 0..8u64 {
        let ago = 10.0 * DAY + 10.0 * f64::from(u32::try_from(n).unwrap());
        let path = store.dead(&format!("held-{n}"), ago, (2 << 30) + n);
        fs::write(path.join("held"), "").unwrap();
    }
    fs::write(store.root.join("listing-slow"), "").unwrap();
    let mut guard = store.guard(store.config_as_given("0%", "0%"));
    store.step_until(&mut guard, |store| {
        store.log().iter().any(|line| line.starts_with("delete"))
    });
    for _ in 0..10 {
        guard.step(&tick(), &CALM).unwrap();
    }
    let log = store.log();
    fs::remove_file(store.root.join("listing-slow")).unwrap();
    let later = |line: &&String| (0..4).any(|n| line.contains(&format!("/held-{n}")));
    assert!(
        !log.iter()
            .filter(|line| line.starts_with("delete"))
            .any(|line| later(&line)),
        "{log:?}"
    );
}

#[test]
fn a_path_written_again_since_the_listing_is_left_for_the_next() {
    // On 15 November an evaluation's derivations went within a minute of
    // being written. The guard had deleted them as two hours old, the next
    // evaluation wrote them again, and once its process ended the listing,
    // still naming them dead by their first date, offered them again.
    let store = Store::new();
    let drv = store.dead("aaa-check.drv", 2.0 * 3600.0, 4096);
    let mut guard = store.guard(store.config_as_given("0%", "0%"));
    store.step_until(&mut guard, |_| !drv.exists());
    let drv = store.dead("aaa-check.drv", 0.0, 4096);
    let evaluation = store.root.join("temproots/4242");
    fs::write(&evaluation, format!("{}\0", drv.display())).unwrap();
    guard.step(&tick(), &CALM).unwrap();
    fs::remove_file(&evaluation).unwrap();
    for _ in 0..20 {
        guard.step(&tick(), &CALM).unwrap();
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(
        drv.exists(),
        "written again since the listing, it went by its old date: {:?}",
        store.log()
    );
}

/// The deletes that began a batch, naming all five of its paths: each try
/// after a refusal leaves the refused path out.
fn batches_begun(store: &Store) -> usize {
    store
        .log()
        .iter()
        .filter(|line| line.starts_with("delete") && line.split(' ').count() == 6)
        .count()
}

#[test]
fn a_listing_is_kept_for_the_next_guard() {
    let store = Store::new();
    store.dead("aaa-young", 3600.0, 4096);
    let mut guard = store.guard(store.config("0%", "0%"));
    store.step_until(&mut guard, |store| {
        store.root.join("state/garbage.json").exists()
    });
    drop(guard);
    let mut next = store.guard(store.config("0%", "0%"));
    // Long enough for a listing begun to say so.
    for _ in 0..10 {
        next.step(&tick(), &CALM).unwrap();
        std::thread::sleep(Duration::from_millis(30));
    }
    let lists = store
        .log()
        .iter()
        .filter(|line| line.starts_with("list"))
        .count();
    assert_eq!(lists, 1, "a day old at most, so not listed again");
}

/// How many times the store has been listed.
fn lists(store: &Store) -> usize {
    store
        .log()
        .iter()
        .filter(|line| line.starts_with("list"))
        .count()
}

/// When the listing the guard last kept began, once it has kept one.
fn kept(store: &Store) -> Option<f64> {
    let text = fs::read_to_string(store.root.join("state/garbage.json")).ok()?;
    serde_json::from_str::<serde_json::Value>(&text).ok()?["listed_at"].as_f64()
}

/// Steps `guard` at [`later`]`(seconds)` until `done` holds of the store and
/// that moment, as the listing runs apart. A machine busy with other
/// builds can take a while to start one, so this waits on what it sees.
fn step_later_until(
    store: &Store,
    guard: &mut Guard,
    seconds: f64,
    senses: &Senses,
    done: impl Fn(&Store, f64) -> bool,
) {
    let at = Tick {
        wall: later(seconds),
        ..tick()
    };
    let started = test_pace::Timed::start();
    while !done(store, at.wall) {
        // What the guard kept and said, since this has given up seven
        // times on a loaded builder with no word of why no listing began.
        let read = |path: &str| fs::read_to_string(store.root.join(path)).unwrap_or_default();
        let journal = read("state/journal.jsonl");
        let garbage: Vec<&str> = journal
            .lines()
            .filter(|line| line.contains("garbage"))
            .collect();
        assert!(
            started.within(AT_IDLE),
            "{seconds} s on, {}: {:?}\nkept: {}\nstatus: {}\njournal: {garbage:#?}",
            started.said(AT_IDLE),
            store.log(),
            read("state/garbage.json"),
            read("status.json")
        );
        guard.step(&at, senses).unwrap();
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Steps `guard` at [`later`]`(seconds)` until it keeps a listing begun then.
/// JSON can bring a moment back a hair off, so near enough is the same.
fn listed_later(store: &Store, guard: &mut Guard, seconds: f64, senses: &Senses) {
    step_later_until(store, guard, seconds, senses, |store, at| {
        kept(store).is_some_and(|kept| (kept - at).abs() < 0.001)
    });
}

/// Steps `guard` at [`later`]`(seconds)` long enough for a listing begun to
/// say so. That it said nothing is borne out by the next `listed_later`,
/// which waits for a listing begun at its own moment rather than this one.
fn step_later(guard: &mut Guard, seconds: f64, senses: &Senses) {
    let at = Tick {
        wall: later(seconds),
        ..tick()
    };
    for _ in 0..10 {
        guard.step(&at, senses).unwrap();
        std::thread::sleep(Duration::from_millis(30));
    }
}

/// Steps `guard` at [`later`]`(seconds)` until it hears the listing it has
/// out, which counts as ending then. A listing let go ends once the fake
/// Nix next looks and exits, which a loaded builder can take past the
/// moment [`step_later`] gives it: heard a step later, at a later moment,
/// it seemed to take that much longer, and one let go before it read that
/// it was to fail could even succeed.
fn heard_later(guard: &mut Guard, seconds: f64, senses: &Senses) {
    let at = Tick {
        wall: later(seconds),
        ..tick()
    };
    let started = test_pace::Timed::start();
    loop {
        guard.step(&at, senses).unwrap();
        if !guard.lists_garbage() {
            return;
        }
        assert!(
            started.within(AT_IDLE),
            "the listing let go was still unheard {seconds} s on, {}",
            started.said(AT_IDLE)
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

const BUSY: Senses = Senses {
    pressure: Pressure {
        io: disk_guard::moments::Stall {
            some: 50.0,
            full: 0.0,
            full_minute: 0.0,
        },
        ..CALM.pressure
    },
    ..CALM
};

#[test]
fn a_healthy_store_is_listed_again_six_hours_on_in_a_spare_moment() {
    // Upkeep comes every six hours and takes what the listing holds, so a
    // listing a day old misses a day of builds.
    let store = Store::new();
    store.dead("aaa-young", 3600.0, 4096);
    let mut guard = store.guard(store.config("0%", "0%"));
    listed_later(&store, &mut guard, 0.0, &CALM);
    assert_eq!(lists(&store), 1);
    step_later(&mut guard, 5.0 * 3600.0, &CALM);
    assert_eq!(lists(&store), 1, "five hours on");
    listed_later(&store, &mut guard, 7.0 * 3600.0, &CALM);
    assert_eq!(lists(&store), 2, "seven hours on");
}

#[test]
fn a_listing_is_taken_again_six_hours_on_however_busy_the_machine() {
    // A machine that builds all day is never calm, and its upkeep needs a
    // listing as fresh as a calm one's.
    let store = Store::new();
    store.dead("aaa-young", 3600.0, 4096);
    let mut guard = store.guard(store.config("0%", "0%"));
    listed_later(&store, &mut guard, 0.0, &CALM);
    step_later(&mut guard, 5.0 * 3600.0, &BUSY);
    assert_eq!(lists(&store), 1, "five hours on");
    listed_later(&store, &mut guard, 7.0 * 3600.0, &BUSY);
    assert_eq!(lists(&store), 2, "seven hours on");
    assert_eq!(store.log()[1], "list 5", "at idle priority");
}

/// A machine whose tasks wait on the disk nearly all the time, as on 8
/// November at 01:31, at load 450.
const OVERLOADED: Senses = Senses {
    pressure: Pressure {
        io: disk_guard::moments::Stall {
            some: 98.0,
            full: 2.6,
            full_minute: 2.6,
        },
        ..CALM.pressure
    },
    ..CALM
};

#[test]
fn a_healthy_store_is_listed_again_only_once_the_machine_is_not_overloaded() {
    // A listing reads the whole store's database, and on a healthy disk
    // nothing needs what it finds yet.
    let store = Store::new();
    store.dead("aaa-young", 3600.0, 4096);
    let mut guard = store.guard(store.config("0%", "0%"));
    listed_later(&store, &mut guard, 0.0, &CALM);
    step_later(&mut guard, 7.0 * 3600.0, &OVERLOADED);
    assert_eq!(lists(&store), 1, "held while overloaded");
    listed_later(&store, &mut guard, 7.0 * 3600.0 + 60.0, &BUSY);
    assert_eq!(lists(&store), 2, "taken once only busy");
}

#[test]
fn a_filling_store_is_listed_however_overloaded_the_machine() {
    // Past healthy, what the listing finds is what frees the disk.
    let store = Store::new();
    store.dead("aaa-old", 10.0 * DAY, 4096);
    let mut guard = store.guard(store.config("100%", "0%"));
    step_later_until(&store, &mut guard, 0.0, &OVERLOADED, |store, _| {
        lists(store) == 1
    });
}

#[test]
fn a_filling_store_on_an_overloaded_machine_is_listed_at_idle_priority() {
    // On 8 November the listing took half a processor at load 74, beside
    // work that already stalled most of the time; at idle priority it
    // takes only what the rest leaves.
    let store = Store::new();
    store.dead("aaa-old", 10.0 * DAY, 4096);
    let mut guard = store.guard(store.config("100%", "0%"));
    step_later_until(&store, &mut guard, 0.0, &OVERLOADED, |store, _| {
        lists(store) == 1
    });
    assert_eq!(store.log()[0], "list 5", "at idle priority");
}

#[test]
fn a_nearly_full_store_is_listed_at_full_priority_however_overloaded_the_machine() {
    // Near full, what the listing finds is what keeps the disk from
    // filling, and idle priority on a busy machine may never finish.
    let store = Store::new();
    store.dead("aaa-old", 10.0 * DAY, 4096);
    let mut guard = store.guard(store.config("100%", "100%"));
    step_later_until(&store, &mut guard, 0.0, &OVERLOADED, |store, _| {
        lists(store) == 1
    });
    // While it lists, an urgent store may already be collected by `nix
    // store gc`, which then comes first in the log, so the listing is
    // found by what it says.
    let listed = store
        .log()
        .into_iter()
        .find(|line| line.starts_with("list "));
    assert_eq!(
        listed,
        Some(format!("list {}", own_policy())),
        "at full priority, as the guard's own"
    );
}

/// A machine whose memory stalled every task at once for a tenth of the
/// last minute, as a workstation's did beside long listings on 23 November.
const MEMORY_STRAINED: Senses = Senses {
    pressure: Pressure {
        memory: disk_guard::moments::Stall {
            some: 40.0,
            full: 4.0,
            full_minute: 10.0,
        },
        ..CALM.pressure
    },
    ..CALM
};

/// A machine whose disk stalled every task at once for a fifth of the last
/// minute.
const DISK_STRAINED: Senses = Senses {
    pressure: Pressure {
        io: disk_guard::moments::Stall {
            some: 40.0,
            full: 8.0,
            full_minute: 20.0,
        },
        ..CALM.pressure
    },
    ..CALM
};

#[test]
fn a_filling_store_is_listed_only_once_memory_and_the_disk_have_room() {
    let store = Store::new();
    store.dead("aaa-old", 10.0 * DAY, 4096);
    let mut guard = store.guard(store.config("100%", "0%"));
    step_later(&mut guard, 0.0, &MEMORY_STRAINED);
    assert_eq!(
        lists(&store),
        0,
        "listed while memory stalled: {:?}",
        store.log()
    );
    step_later(&mut guard, 0.0, &DISK_STRAINED);
    assert_eq!(
        lists(&store),
        0,
        "listed while the disk stalled: {:?}",
        store.log()
    );
    step_later_until(&store, &mut guard, 0.0, &CALM, |store, _| lists(store) == 1);
    let listed = store
        .log()
        .into_iter()
        .find(|line| line.starts_with("list "));
    assert_eq!(listed.as_deref(), Some("list 5"), "at idle priority");
}

#[test]
fn a_filling_store_waits_for_room_no_longer_than_six_hours() {
    // A machine whose memory never quiets would otherwise list a filling
    // store only once it's nearly full, and then at full priority.
    let store = Store::new();
    store.dead("aaa-old", 10.0 * DAY, 4096);
    let mut guard = store.guard(store.config("100%", "0%"));
    step_later(&mut guard, 0.0, &MEMORY_STRAINED);
    step_later(&mut guard, 5.0 * 3600.0, &MEMORY_STRAINED);
    assert_eq!(
        lists(&store),
        0,
        "listed while memory stalled, before six hours: {:?}",
        store.log()
    );
    step_later_until(
        &store,
        &mut guard,
        6.0 * 3600.0 + 60.0,
        &MEMORY_STRAINED,
        |store, _| lists(store) == 1,
    );
    let listed = store
        .log()
        .into_iter()
        .find(|line| line.starts_with("list "));
    assert_eq!(listed.as_deref(), Some("list 5"), "at idle priority");
}

#[test]
fn a_nearly_full_store_is_listed_however_memory_stalls() {
    // Near full, what the listing finds is what keeps the disk from
    // filling, so it can't wait for room.
    let store = Store::new();
    store.dead("aaa-old", 10.0 * DAY, 4096);
    let mut guard = store.guard(store.config("100%", "100%"));
    step_later_until(&store, &mut guard, 0.0, &MEMORY_STRAINED, |store, _| {
        lists(store) == 1
    });
}

/// A pipe at `path` that nothing writes, which a script opens to write as
/// well as read, so the open waits for no writer and a read with a timeout
/// on it pauses for just that long: a pause by a builtin, with no fork.
pub(crate) fn silent_pipe(path: &Path) {
    let name = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
    // SAFETY: a plain system call on a name the store owns.
    assert_eq!(
        unsafe { libc::mkfifo(name.as_ptr(), 0o600) },
        0,
        "no pipe made: {}",
        std::io::Error::last_os_error()
    );
}

/// This process's scheduling policy, as /proc gives it, which what the
/// guard runs at full priority inherits: a machine whose Nix daemon runs
/// builds at idle priority runs this suite there too, so a listing at
/// full priority read as idle and the test failed on 9 November.
fn own_policy() -> String {
    let stat = fs::read_to_string("/proc/self/stat").unwrap();
    let (_, fields) = stat.rsplit_once(") ").unwrap();
    // The fields after the name start at the state, field 3, so policy,
    // field 41, is the 39th of them.
    fields.split_whitespace().nth(38).unwrap().to_owned()
}

#[test]
fn routine_upkeep_waits_while_the_machine_is_overloaded() {
    let store = Store::new();
    let old = store.dead("aaa-old", 10.0 * DAY, 4096);
    let mut guard = store.guard(store.config("0%", "0%"));
    step_later(&mut guard, 0.0, &OVERLOADED);
    assert!(store.log().is_empty(), "{:?}", store.log());
    assert!(old.exists());
    store.step_until(&mut guard, |_| !old.exists());
}

#[test]
fn a_listing_kept_by_names_is_listed_again() {
    // As the guard kept them before it held references by place.
    let store = Store::new();
    store.dead("aaa-young", 3600.0, 4096);
    let old = format!(
        r#"{{"listed_at":{},"dead":[{{"path":"/nix/store/x","registered":1.0,"size":1,"references":[]}}]}}"#,
        now()
    );
    fs::write(store.root.join("state/garbage.json"), old).unwrap();
    let mut guard = store.guard(store.config("0%", "0%"));
    store.step_until(&mut guard, |store| {
        store.log().iter().any(|line| line.starts_with("list"))
    });
}

#[test]
fn a_listing_that_failed_on_a_filling_disk_is_tried_again_within_minutes() {
    let store = Store::new();
    store.dead("aaa-old", 10.0 * DAY, 4096);
    fs::write(store.root.join("listing-broken"), "").unwrap();
    let mut guard = store.guard(store.config("100%", "0%"));
    step_later_until(&store, &mut guard, 0.0, &CALM, |store, _| lists(store) == 1);
    // Heard failing at once, so it took a moment and rests no longer. Heard
    // only a step later, at 60 s, it seemed a minute long and rested nine,
    // past the six below: three of four runs on a loaded room on 27 November.
    heard_later(&mut guard, 0.0, &CALM);
    fs::remove_file(store.root.join("listing-broken")).unwrap();
    step_later(&mut guard, 60.0, &CALM);
    assert_eq!(lists(&store), 1, "not at once: a listing costs the disk");
    // Kept, so this one listed, and listed six minutes on, not one.
    listed_later(&store, &mut guard, 6.0 * 60.0, &CALM);
    assert_eq!(lists(&store), 2, "{:?}", store.log());
}

#[test]
fn a_listing_that_failed_slowly_rests_before_it_is_tried_again() {
    // On 9 November a store under pressure was listed six times in two
    // hours, five minutes of a core each, every one failing on a temporary
    // path Nix made and took away again meanwhile.
    let store = Store::new();
    store.dead("aaa-old", 10.0 * DAY, 4096);
    fs::write(store.root.join("listing-broken"), "").unwrap();
    fs::write(store.root.join("listed"), "").unwrap();
    fs::write(store.root.join("listing-slow"), "").unwrap();
    let mut guard = store.guard(store.config("100%", "0%"));
    step_later_until(&store, &mut guard, 0.0, &CALM, |store, _| lists(store) == 1);
    // It fails five minutes after it began.
    fs::remove_file(store.root.join("listing-slow")).unwrap();
    heard_later(&mut guard, 300.0, &CALM);
    fs::remove_file(store.root.join("listing-broken")).unwrap();
    step_later(&mut guard, 300.0 + 6.0 * 60.0, &CALM);
    assert_eq!(
        lists(&store),
        1,
        "tried again before it rested: {:?}",
        store.log()
    );
    // Nine times its length on, it's tried again.
    listed_later(&store, &mut guard, 300.0 + 9.0 * 300.0 + 60.0, &CALM);
    assert_eq!(lists(&store), 2, "{:?}", store.log());
}

#[test]
fn a_listing_that_failed_slowly_rests_however_full_the_store() {
    // On 24 November a nearly full laptop's listing ran past its half hour
    // three times running, from 16:46 to 18:16, each holding Nix's lock for
    // all of it and freeing almost nothing, while every build waited.
    let store = Store::new();
    store.dead("aaa-old", 10.0 * DAY, 4096);
    fs::write(store.root.join("listing-broken"), "").unwrap();
    fs::write(store.root.join("listed"), "").unwrap();
    fs::write(store.root.join("listing-slow"), "").unwrap();
    let mut guard = store.guard(store.config("100%", "100%"));
    step_later_until(&store, &mut guard, 0.0, &CALM, |store, _| lists(store) == 1);
    fs::remove_file(store.root.join("listing-slow")).unwrap();
    heard_later(&mut guard, 300.0, &CALM);
    fs::remove_file(store.root.join("listing-broken")).unwrap();
    step_later(&mut guard, 300.0 + 6.0 * 60.0, &CALM);
    assert_eq!(
        lists(&store),
        1,
        "a nearly full store's failed listing was tried again before it rested: {:?}",
        store.log()
    );
    listed_later(&store, &mut guard, 300.0 + 9.0 * 300.0 + 60.0, &CALM);
    assert_eq!(lists(&store), 2, "{:?}", store.log());
}

#[test]
fn a_failed_listing_heard_after_a_long_pass_rests_no_longer_than_a_listing_runs() {
    // A listing is heard at the step after it ends, so a three-hour pass in
    // between made a quick failure seem three hours long, resting a nearly
    // full store's listing for a day.
    let store = Store::new();
    store.dead("aaa-old", 10.0 * DAY, 4096);
    fs::write(store.root.join("listing-broken"), "").unwrap();
    fs::write(store.root.join("listed"), "").unwrap();
    fs::write(store.root.join("listing-slow"), "").unwrap();
    let mut guard = store.guard(store.config("100%", "100%"));
    step_later_until(&store, &mut guard, 0.0, &CALM, |store, _| lists(store) == 1);
    fs::remove_file(store.root.join("listing-slow")).unwrap();
    heard_later(&mut guard, 3.0 * 3600.0, &CALM);
    fs::remove_file(store.root.join("listing-broken")).unwrap();
    step_later(&mut guard, 3.0 * 3600.0 + 9.0 * 1800.0 - 60.0, &CALM);
    assert_eq!(
        lists(&store),
        1,
        "a failed listing rested less than nine times the longest a listing runs: {:?}",
        store.log()
    );
    listed_later(
        &store,
        &mut guard,
        3.0 * 3600.0 + 9.0 * 1800.0 + 60.0,
        &CALM,
    );
    assert_eq!(
        lists(&store),
        2,
        "a failed listing rested past nine times the longest a listing runs: {:?}",
        store.log()
    );
}

#[test]
fn a_kept_listing_heard_after_a_long_pass_rests_no_longer_than_a_listing_runs() {
    // A kept listing seemed as long as the pass it was heard after, so a
    // filling store's next one waited nine times three hours, a restart
    // keeping the rest, while the store filled on the old one's batches.
    let store = Store::new();
    store.dead("aaa-old", 10.0 * DAY, 4096);
    fs::write(store.root.join("listed"), "").unwrap();
    fs::write(store.root.join("listing-slow"), "").unwrap();
    let mut guard = store.guard(store.config("100%", "0%"));
    step_later_until(&store, &mut guard, 0.0, &CALM, |store, _| lists(store) == 1);
    fs::remove_file(store.root.join("listing-slow")).unwrap();
    heard_later(&mut guard, 3.0 * 3600.0, &CALM);
    listed_later(
        &store,
        &mut guard,
        3.0 * 3600.0 + 9.0 * 1800.0 + 60.0,
        &CALM,
    );
    assert_eq!(
        lists(&store),
        2,
        "a kept listing rested past nine times the longest a listing runs: {:?}",
        store.log()
    );
}

#[test]
fn a_listing_saved_before_its_length_was_capped_rests_no_longer_than_a_listing_runs() {
    // A guard before the cap saved the three hours of a pass it heard a
    // listing after, and the restart that brings the cap would rest the
    // next listing nine times that, a day, on the guard's first read.
    let store = Store::new();
    store.dead("aaa-old", 10.0 * DAY, 4096);
    fs::write(store.root.join("listed"), "").unwrap();
    let saved = format!(r#"{{"listed_at":{},"took":10800.0,"dead":[]}}"#, now());
    fs::write(store.root.join("state/garbage.json"), saved).unwrap();
    let mut guard = store.guard(store.config("100%", "0%"));
    listed_later(
        &store,
        &mut guard,
        3.0 * 3600.0 + 9.0 * 1800.0 + 60.0,
        &CALM,
    );
    assert_eq!(
        lists(&store),
        1,
        "a saved listing rested past nine times the longest a listing runs: {:?}",
        store.log()
    );
}

#[test]
fn a_listing_the_disk_cant_save_is_kept_all_the_same() {
    // Thrown away, it was listed again five minutes on, under Nix's lock
    // where Nix takes one, on the disk too full to save it again.
    let store = Store::new();
    store.dead("aaa-old", 10.0 * DAY, 4096);
    fs::write(store.root.join("listed"), "").unwrap();
    let mut guard = store.guard(store.config("100%", "100%"));
    // A folder holding a file, which no rename can put the listing over.
    fs::create_dir_all(store.root.join("state/garbage.json/held")).unwrap();
    step_later_until(&store, &mut guard, 0.0, &CALM, |store, _| lists(store) == 1);
    step_later(&mut guard, 600.0, &CALM);
    assert_eq!(
        lists(&store),
        1,
        "a listing that couldn't be saved was listed again: {:?}",
        store.log()
    );
}

#[test]
fn a_writers_hold_stops_a_listing_until_the_store_is_nearly_full() {
    // A listing reads the whole store, the writes a cell holds off while
    // Joel's apps need the disk.
    let store = Store::new();
    store.dead("aaa-old", 10.0 * DAY, 4096);
    fs::write(store.root.join("listed"), "").unwrap();
    let mark = store.root.join("velocity-hold/disk-writers");
    fs::create_dir_all(mark.parent().unwrap()).unwrap();
    fs::write(&mark, "").unwrap();
    let holds = writer_holds(&mark);
    let mut guard = store.guard(store.config_keeping("100%", "0%", &holds));
    step_later(&mut guard, 0.0, &CALM);
    step_later(&mut guard, 600.0, &CALM);
    assert_eq!(
        lists(&store),
        0,
        "a filling store was listed under the writers' hold: {:?}",
        store.log()
    );
    fs::remove_file(&mark).unwrap();
    // Begun at its own moment, which a listing begun under the hold isn't.
    listed_later(&store, &mut guard, 660.0, &CALM);

    fs::write(&mark, "").unwrap();
    // Without the listing just kept, so only a listing under the hold can
    // answer the nearly full store.
    fs::remove_file(store.root.join("state/garbage.json")).unwrap();
    let mut nearly_full = store.guard(store.config_keeping("100%", "100%", &holds));
    step_later_until(&store, &mut nearly_full, 0.0, &CALM, |store, _| {
        lists(store) == 2
    });
}

/// The config line naming `mark` as a writers' hold.
fn writer_holds(mark: &Path) -> String {
    format!(r#""writer_holds": ["{}"],"#, mark.display())
}

/// A mark, as a cell leaves one while Joel's apps need the disk.
fn marked(store: &Store) -> PathBuf {
    let mark = store.root.join("velocity-hold/disk-writers");
    fs::create_dir_all(mark.parent().unwrap()).unwrap();
    fs::write(&mark, "").unwrap();
    mark
}

#[test]
fn a_writers_hold_stops_a_kept_listing_s_deletes_until_it_ends() {
    // Nix deletes under its lock, the heaviest writing the guard does, and
    // a listing begun before the mark is heard after it.
    let store = Store::new();
    let old = store.dead("aaa-old", 10.0 * DAY, 4096);
    fs::write(store.root.join("listed"), "").unwrap();
    let mark = store.root.join("velocity-hold/disk-writers");
    let mut guard = store.guard(store.config_keeping("100%", "0%", &writer_holds(&mark)));
    guard.step(&tick(), &CALM).unwrap();
    marked(&store);
    step_later_until(&store, &mut guard, 0.0, &CALM, |store, _| {
        kept(store).is_some()
    });
    step_later(&mut guard, 600.0, &CALM);
    assert_eq!(
        deletes(&store),
        0,
        "a filling store's garbage was deleted under the writers' hold: {:?}",
        store.log()
    );
    fs::remove_file(&mark).unwrap();
    step_later_until(&store, &mut guard, 660.0, &CALM, |_, _| !old.exists());
}

// The garbage's own pass aims as upkeep does whatever its disk reads,
// and a hold keeps no pass off a nearly full disk: one let start under
// a hold that stands must not give way to it as to one begun since.
#[test]
fn a_nearly_full_store_s_garbage_goes_under_a_writers_hold_that_stood_before_its_pass() {
    let store = Store::new();
    let old = store.dead("aaa-old", 10.0 * DAY, 4096);
    fs::write(store.root.join("listed"), "").unwrap();
    let mark = marked(&store);
    let mut guard = store.guard(store.config_keeping("100%", "100%", &writer_holds(&mark)));
    // Until the garbage goes, or its own pass ends stopped: one that
    // gave way takes none, and showed only as this wait running out.
    let cut = |store: &Store| {
        let passes = store.passes();
        (passes.iter()).any(|pass| pass["why"] == "garbage" && pass["end"] == "stopped")
    };
    step_later_until(&store, &mut guard, 0.0, &CALM, |store, _| {
        !old.exists() || cut(store)
    });
    // By the garbage's own pass, run whole: a reach takes garbage too,
    // and heeds no hold there whatever this pass does.
    let row = last_pass(&store, "garbage");
    assert_eq!(
        (row["end"] != "stopped", &row["gave_way"]),
        (true, &serde_json::Value::Null),
        "the garbage's own pass gave way to a hold that stood before it: {row}"
    );
}

/// Has the store's next delete or expiry begin a writers' hold, and
/// gives the mark a guard is to heed for it.
fn hold_begins(store: &Store) -> PathBuf {
    let mark = marked(store);
    fs::remove_file(&mark).unwrap();
    fs::write(store.root.join("hold-begins"), "").unwrap();
    mark
}

/// Ends the hold [`hold_begins`] began, and begins no other.
fn hold_ends(store: &Store, mark: &Path) {
    fs::remove_file(store.root.join("hold-begins")).unwrap();
    fs::remove_file(mark).unwrap();
}

/// The last pass the store's guard journalled for `why`.
fn last_pass(store: &Store, why: &str) -> serde_json::Value {
    let passes = store.passes();
    (passes.iter().rev())
        .find(|pass| pass["why"] == why)
        .cloned()
        .unwrap_or_else(|| panic!("no pass was run for {why}: {passes:?}"))
}

// The garbage's own pass that gives way judged none of what it left, so
// it is due again and rests none: rested as a pass that left its paths,
// with nothing to make it due, its second batch waited on the next
// listing once the hold had ended.
#[test]
fn a_store_s_garbage_that_gave_way_to_a_hold_goes_once_the_hold_ends() {
    let store = Store::new();
    let first = store.dead("aaa-old", 10.0 * DAY, BATCH_BYTES);
    let second = store.dead("bbb-old", 9.0 * DAY, BATCH_BYTES);
    let holding = store.root.join("temproots/4242");
    let both = format!("{}\0{}\0", first.display(), second.display());
    fs::write(&holding, both).unwrap();
    let mark = store.root.join("velocity-hold/disk-writers");
    let mut guard = store.guard(store.config_keeping("0%", "0%", &writer_holds(&mark)));
    // The first start's upkeep is done before a root lets the two go,
    // and a busy machine brings no other: the garbage goes alone.
    listed_later(&store, &mut guard, 0.0, &CALM);
    step_later(&mut guard, 1.0, &CALM);
    hold_begins(&store);
    fs::remove_file(&holding).unwrap();
    step_later_until(&store, &mut guard, 10.0, &BUSY, |_, _| !first.exists());
    let row = last_pass(&store, "garbage");
    let hold = format!("the writers' hold {} keeps", mark.display());
    assert_eq!(
        (
            second.exists(),
            row["end"].as_str(),
            row["gave_way"].as_str()
        ),
        (true, Some("stopped"), Some(hold.as_str())),
        "the garbage's own pass went on under a hold begun beside it: {row}"
    );
    hold_ends(&store, &mark);
    // An hour on, past the rest its one delete earned, which is four
    // times as long as the delete took on the machine's own clock. A
    // busy machine lists a healthy store's garbage no sooner, so only a
    // pass still due takes the second. The pass gave way ten seconds
    // after the case's first moment, so an hour from that moment is
    // also within the hour a gathering begun at that pass would run,
    // which this moment must stay short of to tell one begun.
    step_later(&mut guard, 3600.0, &BUSY);
    assert!(
        !second.exists(),
        "garbage a pass left as it gave way wasn't due again once the hold ended: {:?}",
        store.passes()
    );
}

// Cut before its first batch, a pass left every path it was offered:
// rested as one that judged them, it offered none for two minutes and
// more, though it was due. The hold begins as the status tells of the
// pass, which is after its step's gate and before its first look; no
// delete ran, so none has a rest to wait out.
#[test]
fn a_store_s_garbage_that_gave_way_before_its_first_batch_rests_none() {
    let store = Store::new();
    let old = store.dead("aaa-old", 10.0 * DAY, BATCH_BYTES);
    let holding = store.root.join("temproots/4242");
    fs::write(&holding, format!("{}\0", old.display())).unwrap();
    let mark = store.root.join("velocity-hold/disk-writers");
    let mut guard = store.guard(store.config_keeping("0%", "0%", &writer_holds(&mark)));
    let (status, begins) = (
        store.root.join("status.json"),
        store.root.join("hold-begins"),
    );
    let made = mark.clone();
    guard.measure_with(Arc::new(move |path| {
        let told = fs::read_to_string(&status).unwrap_or_default();
        let told: serde_json::Value = serde_json::from_str(&told).unwrap_or_default();
        if begins.exists() && told["passing"]["why"] == "garbage" {
            fs::write(&made, "")?;
        }
        disk_guard::sys::space(path)
    }));
    listed_later(&store, &mut guard, 0.0, &CALM);
    step_later(&mut guard, 1.0, &CALM);
    hold_begins(&store);
    fs::remove_file(&holding).unwrap();
    step_later_until(&store, &mut guard, 10.0, &BUSY, |store, _| {
        store.passes().iter().any(|pass| pass["why"] == "garbage")
    });
    let row = last_pass(&store, "garbage");
    assert_eq!(
        (old.exists(), deletes(&store), row["end"].as_str()),
        (true, 0, Some("stopped")),
        "the garbage's own pass didn't give way before its first batch: {row}"
    );
    hold_ends(&store, &mark);
    step_later(&mut guard, 11.0, &BUSY);
    assert!(
        !old.exists(),
        "garbage a pass left before any batch rested as if the pass had judged it: {:?}",
        store.passes()
    );
}

// A step that can't measure the store's disk runs no pass there, and
// forgot that the garbage was owed one: heard at such a step, a
// listing's garbage waited for the next, as late as six hours on. The
// disk stops answering once the listing is out and answers again
// once the listing is kept: a listing is heard only inside a later
// step, so none lies between its beginning and the disk's silence.
// A listing heard at a step that can't measure the disk names no
// batch, so it makes no upkeep due, and what goes is taken by the
// garbage's own pass; a busy machine keeps the store's linking off.
#[test]
fn garbage_listed_at_a_step_that_couldnt_measure_its_disk_goes_once_a_step_can() {
    let store = Store::new();
    let old = store.dead("aaa-old", 10.0 * DAY, 4096);
    let mut guard = store.guard(store.config("0%", "0%"));
    let unread = Arc::new(AtomicBool::new(false));
    let fails = Arc::clone(&unread);
    guard.measure_with(Arc::new(move |path| {
        if fails.load(Ordering::Relaxed) {
            return Err(std::io::Error::other("unread"));
        }
        disk_guard::sys::space(path)
    }));
    let first = Tick {
        wall: later(0.0),
        ..tick()
    };
    guard.step(&first, &BUSY).unwrap();
    let listing = guard.lists_garbage();
    let before = store.passes().len();
    unread.store(true, Ordering::Relaxed);
    listed_later(&store, &mut guard, 0.0, &BUSY);
    step_later(&mut guard, 1.0, &BUSY);
    let unmeasured = fs::read_to_string(store.root.join("status.json")).unwrap_or_default();
    let kept = (listing, old.exists(), store.passes().len() - before);
    unread.store(false, Ordering::Relaxed);
    step_later(&mut guard, 2.0, &BUSY);
    let passes = store.passes().split_off(before);
    let whys: Vec<_> = passes.iter().map(|pass| pass["why"].as_str()).collect();
    assert_eq!(
        (
            kept,
            unmeasured.contains("\"unmeasured\""),
            old.exists(),
            whys.first(),
        ),
        ((true, true, 0), true, false, Some(&Some("garbage"))),
        "the first step began no listing, or a pass ran on a disk its step couldn't \
         measure, or the disk wasn't said unmeasured as its listing was heard; or \
         garbage listed then wasn't taken by the garbage's own pass, the first once \
         a step measured the disk: {passes:?}"
    );
}

// An account reads any answer but waiting as its garbage taken. A
// collect that gives way before its first batch took none, and what it
// gave way to ends: answered stopped, its asker journalled the store's
// garbage as reclaimed and went on to its own dearer files.
#[test]
fn a_collect_that_gave_way_before_its_first_batch_is_answered_as_waiting() {
    let (reply, _) = answer_to_a_collect_that_gave_way("0%");
    assert!(
        reply.contains(disk_guard::pass::WAITING),
        "a collect that gave way and took no garbage was answered as having taken it: {reply}"
    );
}

// The answer turns on the band the collect was asked in, as the hold
// that would have kept it off does: asked while filling of a store
// that measures nearly full, it gives way and waits all the same.
// Judged by the band measured it was answered stopped, and its asker
// journalled the garbage as taken.
#[test]
fn a_collect_that_gave_way_is_answered_by_the_band_it_was_asked_in() {
    let (reply, measured) = answer_to_a_collect_that_gave_way("100%");
    assert_eq!(
        measured, "nearly-full",
        "the store never measured past the band the collect was asked in, so the case is \
         the one before it"
    );
    assert!(
        reply.contains(disk_guard::pass::WAITING),
        "a collect asked while filling was answered by the band its store measures: {reply}"
    );
}

/// What a collect asked while filling is answered where a writers'
/// hold begins between its expiry and its first batch, on a store
/// nearly full from `nearly_full` free, and the band its pass's row
/// says its own measures found the store in: it gave way, having
/// taken none.
fn answer_to_a_collect_that_gave_way(nearly_full: &str) -> (String, String) {
    let store = Store::new();
    store.profile("system", &[(1, 40.0), (2, 30.0), (3, 20.0)], 3);
    let old = store.dead("aaa-old", 10.0 * DAY, 4096);
    let mark = store.root.join("velocity-hold/disk-writers");
    let holds = writer_holds(&mark);
    let mut guard = store.guard(store.config_keeping("100%", nearly_full, &holds));
    let asking = store.spoken_for(&mut guard, Duration::ZERO);
    step_later_until(&store, &mut guard, 0.0, &CALM, |store, _| {
        kept(store).is_some()
    });
    hold_begins(&store);
    let mut ours = store.asked(&mut guard, &asking, Band::Filling);
    let mut reply = String::new();
    ours.read_to_string(&mut reply).unwrap();
    let row = last_pass(&store, "collect");
    assert_eq!(
        (store.expired().len(), old.exists(), row["end"].as_str()),
        (1, true, Some("stopped")),
        "the collect didn't give way between its expiry and its first batch: {row}"
    );
    let measured = row["measured"].as_str().unwrap_or_default();
    (reply, measured.to_owned())
}

#[test]
fn a_collect_asked_under_a_writers_hold_waits_rather_than_failing() {
    // A refusal reads as a failed pass to the user daemon, which then says
    // the guard is failing and takes dearer files.
    let store = Store::new();
    let old = store.dead("aaa-old", 10.0 * DAY, 4096);
    let mark = marked(&store);
    let mut guard = store.guard(store.config_keeping("100%", "0%", &writer_holds(&mark)));
    let asking = store.spoken_for(&mut guard, Duration::ZERO);
    let mut ours = store.asked(&mut guard, &asking, Band::Filling);
    let mut reply = String::new();
    ours.read_to_string(&mut reply).unwrap();
    assert!(
        reply.contains(disk_guard::pass::WAITING) && !reply.contains("Error"),
        "a collect under the writers' hold wasn't answered as waiting: {reply}"
    );
    assert!(
        old.exists(),
        "garbage was collected under the writers' hold"
    );
}

#[test]
fn a_nearly_full_store_s_listing_that_was_kept_is_not_rested() {
    // Only one that failed rests there: a kept half-hour listing would
    // otherwise hold the next back four and a half hours, as the store fills.
    let store = Store::new();
    store.dead("aaa-old", 10.0 * DAY, 4096);
    fs::write(store.root.join("listed"), "").unwrap();
    fs::write(store.root.join("listing-slow"), "").unwrap();
    let mut guard = store.guard(store.config("100%", "100%"));
    step_later_until(&store, &mut guard, 0.0, &CALM, |store, _| lists(store) == 1);
    fs::remove_file(store.root.join("listing-slow")).unwrap();
    heard_later(&mut guard, 1800.0, &CALM);
    listed_later(&store, &mut guard, 3600.0 + 60.0, &CALM);
    assert_eq!(
        lists(&store),
        2,
        "a nearly full store's kept listing was rested: {:?}",
        store.log()
    );
}

#[test]
fn a_filesystem_a_user_daemon_speaks_for_is_collected_when_it_asks() {
    let store = Store::new();
    let old = store.dead("aaa-old", 10.0 * DAY, 4096);
    let mut guard = store.guard(store.config("100%", "100%"));
    let asking = store.spoken_for(&mut guard, Duration::ZERO);
    store.step_until(&mut guard, |store| {
        store.root.join("state/garbage.json").exists()
    });
    assert!(
        old.exists(),
        "the user daemon drives the order: {:?}",
        store.log()
    );
    assert!(!store.gc_ran());
    let mut ours = store.asked(&mut guard, &asking, Band::NearlyFull);
    assert!(!old.exists(), "{:?}", store.log());
    let mut reply = String::new();
    ours.read_to_string(&mut reply).unwrap();
    assert!(reply.contains("collected"), "{reply}");
    // Journaled as the ask it answered, with no survey, since a collect
    // walks no source.
    let passes = store.passes();
    let collect = passes.last().unwrap();
    assert_eq!(collect["why"], "collect", "{passes:?}");
    assert!(collect["surveyed"].is_null(), "{passes:?}");
}

#[test]
fn a_user_daemon_quiet_for_a_minute_leaves_the_system_to_pass_alone() {
    let store = Store::new();
    let mut guard = store.guard(store.config("100%", "100%"));
    let _asking = store.spoken_for(&mut guard, Duration::from_secs(61));
    guard.step(&tick(), &CALM).unwrap();
    assert!(store.gc_ran(), "{:?}", store.log());
}

/// Seven system generations: 7 is current, 2 is running, 3 has a boot
/// entry, 6 and 7 are the newest two, 4 and 5 are under a week old and 1
/// is old. 4 and 5 were made in one second, so in one day whenever a
/// case runs, and 5 is that day's last.
pub(crate) fn generations(store: &Store) -> PathBuf {
    let ages = [
        (1, 30.0),
        (2, 29.0),
        (3, 20.0),
        (4, 3.0),
        (5, 3.0),
        (6, 2.0),
        (7, 1.0),
    ];
    let system = store.profile("system", &ages, 7);
    store.running(2);
    store.entry(3);
    system
}

#[test]
fn routine_upkeep_expires_old_generations_and_lists_the_garbage_again() {
    let store = Store::new();
    let system = generations(&store);
    let mut guard = store.guard(store.config("0%", "0%"));
    store.step_until(&mut guard, |store| {
        let log = store.log();
        let expired = log.iter().position(|line| line.starts_with("expire"));
        expired.is_some_and(|at| log[at..].iter().any(|line| line.starts_with("list")))
    });
    let expected = format!("expire -p {} --delete-generations 1 5", system.display());
    assert_eq!(
        store.expired(),
        [expected],
        "old ones only, at idle priority"
    );
}

#[test]
fn generations_expired_while_a_listing_runs_bring_the_next_without_its_rest() {
    // On 7 December a store's listing began in the step whose pass then
    // expired three generations, so it called what they kept alive. The
    // listing that would call it dead rested nine times the first one's
    // length, and meanwhile a pass reached with the first, freed nothing
    // and rested the store six hours.
    let store = Store::new();
    generations(&store);
    fs::write(store.root.join("listed"), "").unwrap();
    fs::write(store.root.join("listing-slow"), "").unwrap();
    let mut guard = store.guard(store.config("100%", "0%"));
    step_later_until(&store, &mut guard, 0.0, &CALM, |store, _| {
        lists(store) == 1 && !store.expired().is_empty()
    });
    // It ends a minute after it began, so it would rest nine. The step
    // that keeps it begins the next, which is heard here too.
    fs::remove_file(store.root.join("listing-slow")).unwrap();
    heard_later(&mut guard, 60.0, &CALM);
    assert_eq!(
        lists(&store),
        2,
        "a listing begun before the generations left rested the next: {:?}",
        store.log()
    );
}

#[test]
fn a_listing_owed_no_rest_waits_for_room_and_begins_once_there_is_some() {
    // On 7 December the machine was loaded. The step that hears the
    // first listing may have no room to begin the next, which then
    // begins unrested at the first step that has.
    let store = Store::new();
    generations(&store);
    fs::write(store.root.join("listed"), "").unwrap();
    fs::write(store.root.join("listing-slow"), "").unwrap();
    let mut guard = store.guard(store.config("100%", "0%"));
    step_later_until(&store, &mut guard, 0.0, &CALM, |store, _| {
        lists(store) == 1 && !store.expired().is_empty()
    });
    fs::remove_file(store.root.join("listing-slow")).unwrap();
    heard_later(&mut guard, 60.0, &DISK_STRAINED);
    let strained = lists(&store);
    // One step with room begins it, which shows before it is kept.
    let roomy = Tick {
        wall: later(61.0),
        ..tick()
    };
    guard.step(&roomy, &CALM).unwrap();
    assert_eq!(
        (strained, guard.lists_garbage()),
        (1, true),
        "a listing began on a machine with no room, or the next still rested once it had \
         some: {:?}",
        store.log()
    );
    listed_later(&store, &mut guard, 61.0, &CALM);
    assert_eq!(lists(&store), 2, "{:?}", store.log());
}

#[test]
fn generations_expired_while_a_second_unrested_listing_runs_wait_out_its_rest() {
    // Any account may ask for a pass that expires, and a profile's
    // owner dates its links, so were each expiry to bring a listing
    // unrested they would follow one another without end, a core held
    // throughout: the second in a row to skip a rest is rested after.
    let store = Store::new();
    generations(&store);
    fs::write(store.root.join("listed"), "").unwrap();
    fs::write(store.root.join("listing-slow"), "").unwrap();
    let mut guard = store.guard(store.config("100%", "0%"));
    step_later_until(&store, &mut guard, 0.0, &CALM, |store, _| {
        lists(store) == 1 && !store.expired().is_empty()
    });
    // Each listing is heard a minute on with no room for the next, so
    // the next can be made slow. Another profile's generations age
    // meanwhile, and a pass asked for while the next runs expires them.
    let asking = store.spoken_for(&mut guard, Duration::ZERO);
    let mut ours = Vec::new();
    for (count, profile, begun) in [(2, "other", 61.0), (3, "third", 122.0)] {
        fs::remove_file(store.root.join("listing-slow")).unwrap();
        heard_later(&mut guard, begun - 1.0, &DISK_STRAINED);
        fs::write(store.root.join("listing-slow"), "").unwrap();
        store.profile(profile, &[(1, 30.0), (2, 29.0), (3, 1.0)], 3);
        let before = store.expired().len();
        step_later_until(&store, &mut guard, begun, &CALM, |store, _| {
            lists(store) == count
        });
        let (mine, theirs) = UnixStream::pair().unwrap();
        ours.push(mine);
        let ask = (
            store.root.join("store"),
            Band::NearlyFull,
            Responder::new(theirs),
        );
        asking.send(ask).unwrap();
        step_later_until(&store, &mut guard, begun, &CALM, |store, _| {
            store.expired().len() > before
        });
    }
    // A minute long and the second to go unrested, the third is kept
    // and the fourth rests nine: it is kept as begun then, and no
    // sooner.
    fs::remove_file(store.root.join("listing-slow")).unwrap();
    heard_later(&mut guard, 182.0, &CALM);
    step_later(&mut guard, 182.0 + 539.0, &CALM);
    assert!(
        lists(&store) == 3 && !guard.lists_garbage(),
        "generations expired while a second unrested listing ran, and the next didn't \
         rest: {:?}",
        store.log()
    );
    listed_later(&store, &mut guard, 182.0 + 541.0, &CALM);
    assert_eq!(lists(&store), 4, "{:?}", store.log());
}

#[test]
fn a_collect_that_runs_out_while_the_store_is_to_be_listed_again_says_so() {
    // On 7 December a user daemon's pass asked for the store's garbage.
    // The collect expired generations its listing still called alive,
    // took nothing and answered that it had run out, as the next did,
    // made before another listing was kept: twice left with nothing,
    // the asker rested its disk six hours with that garbage unlisted.
    let store = Store::new();
    generations(&store);
    let mut guard = store.guard(store.config("100%", "0%"));
    let asking = store.spoken_for(&mut guard, Duration::ZERO);
    store.step_until(&mut guard, |store| kept(store).is_some());
    fs::write(store.root.join("listing-slow"), "").unwrap();
    // Asked on a told clock, the listing's rest long out by the second.
    let asked = |guard: &mut Guard, seconds: f64| {
        let (mut ours, theirs) = UnixStream::pair().unwrap();
        let ask = (
            store.root.join("store"),
            Band::Filling,
            Responder::new(theirs),
        );
        asking.send(ask).unwrap();
        let at = Tick {
            wall: later(seconds),
            ..tick()
        };
        guard.step(&at, &CALM).unwrap();
        let mut reply = String::new();
        ours.read_to_string(&mut reply).unwrap();
        reply.trim().to_owned()
    };
    // The first expires generations with no listing under way, so one
    // is asked for; the second meets that listing begun and not kept,
    // the asker's pass a minute on as it was on 7 December.
    let expiring = asked(&mut guard, 0.0);
    step_later_until(&store, &mut guard, 7200.0, &CALM, |store, _| {
        lists(store) == 2
    });
    let listing = asked(&mut guard, 7200.0);
    // Once that listing is kept nothing is left to expire, and a collect
    // that runs out has left nothing a listing would name.
    fs::remove_file(store.root.join("listing-slow")).unwrap();
    heard_later(&mut guard, 7200.0, &CALM);
    let listed = asked(&mut guard, 7200.0);
    // The words as they cross the socket, which two versions must agree on.
    assert_eq!(
        [expiring.as_str(), listing.as_str(), listed.as_str()],
        [
            r#"{"collected":"relisting"}"#,
            r#"{"collected":"relisting"}"#,
            r#"{"collected":"exhausted"}"#
        ],
        "a collect that ran out with a listing asked for or under way didn't say the \
         store is listed again, or one after that listing still did: {:?}",
        store.log()
    );
    // Its own journal keeps `exhausted` for each: no row ends that word
    // for a collect, and its status would say it until another pass.
    let passes = store.passes();
    let ends: Vec<_> = passes
        .iter()
        .filter(|pass| pass["why"] == "collect")
        .map(|pass| pass["end"].clone())
        .collect();
    assert_eq!(
        ends,
        ["exhausted", "exhausted", "exhausted"],
        "the system daemon journalled a collect as meeting a listing: {passes:?}"
    );
}

#[test]
fn a_store_left_with_nothing_while_it_is_listed_again_is_passed_uncounted_five_times_only() {
    // The system's own reach meets the same: a pass that runs out while
    // the listing that would name its garbage is still under way has
    // not emptied the store's disk, whatever the pass after it finds,
    // until five in a row have gone uncounted: its own listing's ask can
    // stand for hours.
    let store = Store::new();
    generations(&store);
    fs::write(store.root.join("listed"), "").unwrap();
    fs::write(store.root.join("listing-slow"), "").unwrap();
    let mut guard = store.guard(store.config("100%", "0%"));
    let mut seen = Vec::new();
    // Each minutes past the rest before it, of 1, 2, 4, 8 and 15 minutes
    // then 15 again, so a loaded builder's slow step still finds that
    // rest over, and the last well into the six hours.
    for at in [
        3600.0, 4000.0, 4600.0, 5200.0, 6000.0, 7000.0, 8000.0, 9000.0,
    ] {
        guard.step(&crate::daemon::tick_at(at), &CALM).unwrap();
        seen.push(store.passes().len());
    }
    fs::remove_file(store.root.join("listing-slow")).unwrap();
    heard_later(&mut guard, 0.0, &CALM);
    assert_eq!(
        seen,
        [1, 2, 3, 4, 5, 6, 7, 7],
        "a store whose listing was still under way rested as one left with nothing twice, \
         or never rested once five passes had gone uncounted: {:?}",
        store.log()
    );
    // Each of the five says why the store is looked at again.
    let passes = store.passes();
    let ends: Vec<_> = passes.iter().map(|pass| pass["end"].clone()).collect();
    let mut expected = vec!["relisting"; 5];
    expected.extend(["exhausted"; 2]);
    assert_eq!(
        ends, expected,
        "the guard's own reach, spared by its own listing, was journalled as leaving \
         nothing, or a counted one wasn't: {passes:?}"
    );
}

#[test]
fn a_listing_that_failed_while_generations_expired_still_rests() {
    // A failed listing held Nix's lock for nothing, as on 24 November,
    // so it rests whatever asks for the next: generations that expired
    // while it ran too. On a healthy store, where nothing but their ask
    // brings a listing within the hour.
    let store = Store::new();
    generations(&store);
    for mark in ["listed", "listing-slow", "listing-broken"] {
        fs::write(store.root.join(mark), "").unwrap();
    }
    let mut guard = store.guard(store.config("0%", "0%"));
    step_later_until(&store, &mut guard, 0.0, &CALM, |store, _| {
        lists(store) == 1 && !store.expired().is_empty()
    });
    fs::remove_file(store.root.join("listing-slow")).unwrap();
    heard_later(&mut guard, 60.0, &CALM);
    fs::remove_file(store.root.join("listing-broken")).unwrap();
    step_later(&mut guard, 599.0, &CALM);
    assert!(
        lists(&store) == 1 && !guard.lists_garbage(),
        "a listing that failed while generations expired was tried again unrested: {:?}",
        store.log()
    );
    // A minute long, it rests nine, and their ask outlives its failing:
    // the next is kept as begun then.
    listed_later(&store, &mut guard, 601.0, &CALM);
    assert_eq!(lists(&store), 2, "{:?}", store.log());
}

#[test]
fn a_filling_disk_takes_young_generations_too_but_never_one_that_boots_or_runs() {
    let store = Store::new();
    let system = generations(&store);
    let mut guard = store.guard(store.config("100%", "0%"));
    store.step_until(&mut guard, |store| store.expired().len() == 2);
    let mut expired = store.expired();
    expired.sort();
    let expire = |numbers: &str| {
        format!(
            "expire -p {} --delete-generations {numbers} 5",
            system.display()
        )
    };
    assert_eq!(expired, [expire("1"), expire("4")]);
}

#[test]
fn an_unreadable_boot_partition_keeps_every_system_generation() {
    use std::os::unix::fs::PermissionsExt;
    // SAFETY: geteuid only reads the process's own credentials.
    let as_root = unsafe { libc::geteuid() } == 0;
    assert!(
        !as_root,
        "root reads any directory, so this runs only as another account"
    );
    let store = Store::new();
    generations(&store);
    let root = store.profile(
        "per-user/root/profile",
        &[(1, 30.0), (2, 20.0), (3, 1.0)],
        3,
    );
    let boot = store.root.join("boot");
    fs::set_permissions(&boot, fs::Permissions::from_mode(0o000)).unwrap();
    let mut guard = store.guard(store.config("100%", "0%"));
    store.step_until(&mut guard, |store| !store.expired().is_empty());
    for _ in 0..3 {
        guard.step(&tick(), &CALM).unwrap();
    }
    fs::set_permissions(&boot, fs::Permissions::from_mode(0o755)).unwrap();
    let expected = format!("expire -p {} --delete-generations 1 5", root.display());
    assert_eq!(
        store.expired(),
        [expected],
        "a profile nothing boots still expires"
    );
}

#[test]
fn a_collect_asked_expires_young_generations_ahead_of_the_garbage() {
    let store = Store::new();
    let system = generations(&store);
    let old = store.dead("aaa-old", 10.0 * DAY, 4096);
    let mut guard = store.guard(store.config("100%", "0%"));
    let asking = store.spoken_for(&mut guard, Duration::ZERO);
    store.step_until(&mut guard, |store| {
        store.root.join("state/garbage.json").exists()
    });
    assert!(
        store.expired().is_empty(),
        "the user daemon drives the order: {:?}",
        store.log()
    );
    let mut ours = store.asked(&mut guard, &asking, Band::Filling);
    let mut reply = String::new();
    ours.read_to_string(&mut reply).unwrap();
    let mut expired = store.expired();
    expired.sort();
    let expire = |numbers: &str| {
        format!(
            "expire -p {} --delete-generations {numbers} 5",
            system.display()
        )
    };
    assert_eq!(expired, [expire("1"), expire("4")], "{reply}");
    let log = store.log();
    let deleted = log
        .iter()
        .position(|line| line == &format!("delete {}", old.display()));
    let last = log.iter().rposition(|line| line.starts_with("expire"));
    assert!(
        deleted > last,
        "generations make garbage, so go first: {log:?}"
    );
}

/// A user daemon's config watching the store, nearly full under
/// `nearly_full` free.
fn user_config(store: &Store, nearly_full: &str) -> Config {
    Config::parse(&format!(
        r#"{{ "version": 1, "scope": "user",
             "bands": {{ "filling": "{nearly_full}", "nearly_full": "{nearly_full}",
                        "critically_full": "0%", "target": "{nearly_full}" }},
             "nix": {{ "bin": "{0}/bin/nix", "store": "{0}/store",
                      "profiles": "{0}/profiles" }},
             "sources": {{}} }}"#,
        store.root.display()
    ))
    .unwrap()
}

#[test]
fn a_user_daemon_with_no_system_daemon_collects_garbage_itself_once_nearly_full() {
    let store = Store::new();
    store
        .guard(user_config(&store, "0%"))
        .step(&tick(), &CALM)
        .unwrap();
    assert!(!store.gc_ran(), "healthy: {:?}", store.log());
    let mut guard = store.guard(user_config(&store, "100%"));
    guard.step(&tick(), &CALM).unwrap();
    let log = store.log();
    let gc = format!("gc --max 8589934592 {}", crate::commands::guards_policy());
    assert!(log.contains(&gc), "{log:?}");
}

/// A keep on a folder inside the store holds no collection of its
/// garbage: a keep is no root of Nix's, and no survey holds the store
/// by one. Judged by the keeps as its pass reached it, the step of
/// `nix store gc` was held by any keep that resolved into the store, as
/// one made through a build's `result` link does, on the nearly full
/// disk it was wanted on.
#[test]
fn a_keep_inside_the_store_holds_no_collection_of_its_garbage() {
    let store = Store::new();
    let kept = store.root.join("store/kept-inside");
    let state = store.root.join("state");
    for folder in [&kept, &state] {
        fs::create_dir_all(folder).unwrap();
    }
    let kept = fs::canonicalize(kept).unwrap();
    disk_guard::keeps::keep(&state, &kept, "a build's result", now()).unwrap();
    let mut guard = store.guard(user_config(&store, "100%"));
    guard.step(&tick(), &CALM).unwrap();
    assert!(
        store.gc_ran(),
        "the keep on {} held the store's collection: {:?}",
        kept.display(),
        store.log()
    );
}

/// As its `nix store gc`, so a listed delete and a generation's expiry:
/// a keep around the store and its profiles, as one on the disk's own
/// root is, holds neither, at a pass as at a survey.
#[test]
fn a_keep_around_the_store_holds_neither_its_garbage_nor_its_generations() {
    let store = Store::new();
    let old = store.dead("aaa-old", 10.0 * DAY, 4096);
    generations(&store);
    disk_guard::keeps::keep(&store.root.join("state"), &store.root, "all of it", now()).unwrap();
    let mut guard = store.guard(store.config("0%", "0%"));
    store.step_until(&mut guard, |store| {
        !old.exists() && !store.expired().is_empty()
    });
}

#[test]
fn a_user_daemon_collects_itself_while_the_system_daemon_is_down() {
    let store = Store::new();
    let mut guard = Guard::new(
        crate::unpaced(user_config(&store, "100%")),
        &Places {
            boot: None,
            state: store.root.join("state"),
            status: None,
            processes: store.root.join("proc"),
            system: Some(store.root.join("nobody.socket")),
            running: Vec::new(),
        },
    )
    .unwrap();
    guard.step(&tick(), &CALM).unwrap();
    assert!(store.gc_ran(), "{:?}", store.log());
}

#[test]
fn a_user_daemon_leaves_garbage_to_a_system_daemon_that_answers() {
    let store = Store::new();
    let sockets = crate::daemon::socket_dir();
    let socket = sockets.path().join("system.socket");
    let _heard = crate::daemon::fake_system(&socket, false);
    let mut guard = Guard::new(
        crate::unpaced(user_config(&store, "100%")),
        &Places {
            boot: None,
            state: store.root.join("state"),
            status: None,
            processes: store.root.join("proc"),
            system: Some(socket),
            running: Vec::new(),
        },
    )
    .unwrap();
    guard.step(&tick(), &CALM).unwrap();
    assert!(!store.gc_ran(), "{:?}", store.log());
}

#[test]
fn a_user_daemon_expires_its_own_profiles_generations() {
    let store = Store::new();
    let ages = [(1, 30.0), (2, 20.0), (3, 1.0)];
    let home = store.profile("home-manager", &ages, 3);
    let config = Config::parse(&format!(
        r#"{{ "version": 1, "scope": "user",
             "bands": {{ "filling": "0%", "nearly_full": "0%", "critically_full": "0%",
                        "target": "0%" }},
             "nix": {{ "bin": "{0}/bin/nix", "store": "{0}/store",
                      "profiles": "{0}/profiles", "generations": {{ "keep": 2 }} }},
             "sources": {{}} }}"#,
        store.root.display()
    ))
    .unwrap();
    let mut guard = store.guard(config);
    store.step_until(&mut guard, |store| !store.expired().is_empty());
    let expected = format!("expire -p {} --delete-generations 1 5", home.display());
    assert_eq!(store.expired(), [expected]);
}

/// What the moment is like on a desktop set to save power.
const SAVING: Senses = Senses {
    saver: true,
    ..CALM
};

/// Steps `guard` a few times, with time for anything it started apart.
fn steps(guard: &mut Guard, senses: &Senses) {
    for _ in 0..5 {
        guard.step(&tick(), senses).unwrap();
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Steps `guard` and then waits long enough for a run it started apart
/// to have said so even on a busy machine, for checking none did.
fn steps_then_wait(guard: &mut Guard, senses: &Senses) {
    steps(guard, senses);
    std::thread::sleep(Duration::from_millis(500));
}

#[test]
fn a_healthy_store_is_linked_in_a_spare_moment_and_then_left_a_week() {
    let store = Store::new();
    let mut guard = store.guard(store.config("0%", "0%"));
    store.step_until(&mut guard, |store| !store.deduped().is_empty());
    steps_then_wait(&mut guard, &CALM);
    assert_eq!(store.linked(), ["optimise 5"], "once, at idle priority");
    let deduped = store.deduped();
    assert_eq!(deduped.len(), 1);
    assert_eq!(deduped[0]["outcome"], "reclaimed");
    assert_eq!(deduped[0]["size"], 1u64 << 30);
    assert_eq!(
        deduped[0]["path"],
        store.root.join("store").to_str().unwrap()
    );
}

/// A guard of `config` over `store` that measures what holds the disks
/// whatever they hold, a costly walk of `place` kept from an hour
/// before it began.
fn resting(store: &Store, mut config: Config, place: &Path) -> Guard {
    crate::holders_rest::on_a_machine::laid_in(&store.root, place, later(0.0) - 3600.0);
    // Each folder of the store's own root is a place.
    config.holders.roots.push(store.root.clone());
    let mut guard = store.guard(config);
    // Owed a measure by word, since a healthy store's own disk owes
    // none, and one short of room is linked and expired by no upkeep.
    guard.measure_pressed_by(Arc::new(|| true));
    guard
}

/// Each measure of what holds the disks that `store`'s guard journalled.
fn measures(store: &Store) -> Vec<serde_json::Value> {
    let journal = fs::read_to_string(store.root.join("state/journal.jsonl")).unwrap_or_default();
    let lines = journal
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap());
    lines
        .filter(|line| line["event"] == "walk" && line["step"] == "holders")
        .collect()
}

/// How many places each of `guard`'s first two measures rests, the
/// second half a day after the first, when one is due whatever the
/// disks did, the machine as `senses` say then.
fn rested_half_a_day_on(
    store: &Store,
    guard: &mut Guard,
    senses: &Senses,
) -> [serde_json::Value; 2] {
    step_later_until(store, guard, 13.0 * 3600.0, senses, |store, _| {
        measures(store).len() > 1
    });
    let measures = measures(store);
    [measures[0]["rested"].clone(), measures[1]["rested"].clone()]
}

/// How many places each of the first two measures of what holds the
/// disks rests for a guard of `config` over `store`, the second half a
/// day after the first and after `done` came true, a costly walk of
/// `place` kept from an hour before the first.
fn rested_around(
    store: &Store,
    config: Config,
    place: &Path,
    done: &dyn Fn(&Store) -> bool,
) -> [serde_json::Value; 2] {
    let mut guard = resting(store, config, place);
    step_later_until(store, &mut guard, 0.0, &CALM, |store, _| {
        done(store) && !measures(store).is_empty()
    });
    rested_half_a_day_on(store, &mut guard, &CALM)
}

// Linking took from the store's place, as a guard started again read
// of its line, and the guard that ran it noted nothing: the place
// rested on its size from before until a restart.
#[test]
fn a_guard_that_links_the_stores_files_sizes_the_stores_place_again() {
    let store = Store::new();
    let rested = rested_around(
        &store,
        store.config("0%", "0%"),
        &store.root.join("store"),
        &|store| !store.deduped().is_empty(),
    );
    assert_eq!(
        rested,
        [serde_json::json!(1), serde_json::json!(0)],
        "the store's place rested at the measure after its files were linked: {:?}",
        store.log()
    );
}

// A linking that failed part way took from the store's place before
// it did, and one stopped as its moment ended keeps what it linked by
// then: the stopped one was noted by nobody, its line a keep's, so
// the place rested on its size from before, restart or none.
#[test]
fn a_guard_whose_linking_failed_or_stopped_part_way_sizes_the_stores_place_again() {
    let failed = Store::new();
    fs::write(failed.root.join("slow-broken"), "").unwrap();
    let rested = rested_around(
        &failed,
        failed.config("0%", "0%"),
        &failed.root.join("store"),
        &|store| !store.deduped().is_empty(),
    );
    assert_eq!(failed.deduped()[0]["outcome"], "failed");
    assert_eq!(
        rested,
        [serde_json::json!(1), serde_json::json!(0)],
        "the store's place rested at the measure after a linking failed part way: {:?}",
        failed.log()
    );
    let store = Store::new();
    fs::write(store.root.join("slow"), "").unwrap();
    let mut guard = resting(&store, store.config("0%", "0%"), &store.root.join("store"));
    step_later_until(&store, &mut guard, 0.0, &CALM, |store, _| {
        !store.linked().is_empty() && !measures(store).is_empty()
    });
    // The moment ends, and no other comes: a minute on, when no
    // measure is due yet.
    step_later_until(&store, &mut guard, 60.0, &SAVING, |store, _| {
        !store.deduped().is_empty()
    });
    let stopped = store.deduped();
    assert_eq!(
        (&stopped[0]["outcome"], &stopped[0]["reason"]),
        (&"kept".into(), &disk_guard::pass::LINKED_IN_PART.into()),
        "a linking stopped as its moment ended: {stopped:?}"
    );
    assert_eq!(
        rested_half_a_day_on(&store, &mut guard, &SAVING),
        [serde_json::json!(1), serde_json::json!(0)],
        "the store's place rested at the measure after a linking stopped part way: {:?}",
        store.log()
    );
}

// An expire is noted where the profile's own link lay, by the name its
// offer carries, and never where that link leads: followed as a
// command's folder is, it was noted in the store, and the folder of
// profiles it unlinked from rested on.
#[test]
fn a_guard_that_expires_generations_sizes_the_folder_their_profile_lies_in_again() {
    let store = Store::new();
    let profile = store.profile("other", &[(1, 30.0), (2, 29.0), (3, 1.0)], 3);
    // Its current generation leads to a folder that is there, as a
    // store path is, and lies in another place.
    let led = store.root.join("led-to");
    fs::create_dir_all(&led).unwrap();
    let current = store.root.join("profiles/other-3-link");
    fs::remove_file(&current).unwrap();
    std::os::unix::fs::symlink(&led, &current).unwrap();
    let rested = rested_around(
        &store,
        store.config("0%", "0%"),
        &store.root.join("profiles"),
        &|store| !store.expired().is_empty(),
    );
    assert_eq!(
        rested,
        [serde_json::json!(1), serde_json::json!(0)],
        "the folder of profiles rested at the measure after an expire took from it: {:?}",
        store.log()
    );
    // Its line, and so what a guard started again notes, goes by the
    // name its offer carries: the profile's own link, then its mark.
    let journal = fs::read_to_string(store.root.join("state/journal.jsonl")).unwrap();
    let mut lines = journal
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap());
    let expire = lines.find(|line| line["kind"] == "generations");
    let named = expire.map(|line| PathBuf::from(line["path"].as_str().unwrap()));
    let offered = PathBuf::from(format!("{}#generations", profile.display()));
    assert_eq!(
        named.as_ref(),
        Some(&offered),
        "an expire's line: {journal}"
    );
    assert_eq!(
        disk_guard::holders::Taken::of("generations", &offered),
        disk_guard::holders::Taken::Entry(profile),
        "an expire's name read back to another than its profile's link"
    );
}

// A guard that stops while a linking goes never hears how it ended,
// and what was linked by then stays linked. The linking is journalled
// as it begins, so the guard started next reads a clear of the store's
// place: with no line, the place rested on its size from before.
#[test]
fn a_linking_still_going_as_its_guard_ends_reads_as_a_clear_of_the_store_to_the_next() {
    let store = Store::new();
    fs::write(store.root.join("slow"), "").unwrap();
    let mut guard = store.guard(store.config("0%", "0%"));
    store.step_until(&mut guard, |store| !store.linked().is_empty());
    assert!(
        store.deduped().is_empty(),
        "a linking still going has ended: {:?}",
        store.deduped()
    );
    drop(guard);
    let journal = store.root.join("state/journal.jsonl");
    let began = fs::read_to_string(&journal)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .find(|line| line["reason"] == disk_guard::pass::LINKING)
        .and_then(|line| line["at"].as_f64())
        .expect("no line of a linking's beginning");
    // No line ends it, so it is taken as linking the twelve hours a
    // guard lets one: dated at its beginning, the store rested on a
    // walk made while it linked.
    let mut next = disk_guard::journal::Journal::new(&journal, 1 << 20);
    assert_eq!(
        next.took(),
        [(
            disk_guard::holders::Taken::Entry(store.root.join("store")),
            began + 12.0 * 3600.0
        )],
        "a guard started while a linking went read no clear of the store's place, or one \
         dated before the linking may have ended"
    );
}

#[test]
fn linking_is_due_again_a_week_after_the_last_run() {
    let lately = Store::new();
    lately.remember_deduped(DAY);
    let mut guard = lately.guard(lately.config("0%", "0%"));
    lately.step_until(&mut guard, |store| {
        store.root.join("state/garbage.json").exists()
    });
    steps_then_wait(&mut guard, &CALM);
    assert!(lately.linked().is_empty(), "{:?}", lately.linked());

    let long_ago = Store::new();
    long_ago.remember_deduped(8.0 * DAY);
    let mut guard = long_ago.guard(long_ago.config("0%", "0%"));
    long_ago.step_until(&mut guard, |store| !store.deduped().is_empty());
    assert_eq!(long_ago.linked(), ["optimise 5"]);
}

#[test]
fn linking_waits_for_a_spare_moment_and_a_healthy_store() {
    let saving = Store::new();
    let mut guard = saving.guard(saving.config("0%", "0%"));
    steps_then_wait(&mut guard, &SAVING);
    assert!(saving.linked().is_empty(), "{:?}", saving.linked());

    // A battery is the person's, whatever its charge: neither the
    // store's routine listing nor its linking is spent from one.
    let unplugged = Store::new();
    let mut guard = unplugged.guard(unplugged.config("0%", "0%"));
    steps_then_wait(&mut guard, &crate::daemon::on_battery(100));
    assert_eq!(
        (lists(&unplugged), unplugged.linked()),
        (0, Vec::new()),
        "a healthy store was listed or linked off the charger, on a full battery"
    );

    let pressed = Store::new();
    let mut guard = pressed.guard(pressed.config("100%", "0%"));
    pressed.step_until(&mut guard, |store| {
        store.root.join("state/garbage.json").exists()
    });
    steps_then_wait(&mut guard, &CALM);
    assert!(pressed.linked().is_empty(), "{:?}", pressed.linked());
}

#[test]
fn a_run_stops_when_the_moment_ends_and_isnt_counted_done() {
    let store = Store::new();
    fs::write(store.root.join("slow"), "").unwrap();
    let mut guard = store.guard(store.config("0%", "0%"));
    store.step_until(&mut guard, |store| !store.linked().is_empty());
    let started = test_pace::Timed::start();
    while !store.linked().contains(&"stopped".to_owned()) {
        assert!(
            started.within(AT_IDLE),
            "{}: {:?}",
            started.said(AT_IDLE),
            store.linked()
        );
        steps(&mut guard, &SAVING);
    }
    // The run is at idle priority, so on a busy machine it can be a while
    // between saying it stopped and exiting, which is when it's journaled.
    while store.deduped().is_empty() {
        assert!(
            started.within(AT_IDLE),
            "{}: {:?}",
            started.said(AT_IDLE),
            store.linked()
        );
        steps(&mut guard, &SAVING);
    }
    let stopped = store.deduped();
    assert_eq!(stopped.len(), 1, "{stopped:?}");
    assert_eq!(stopped[0]["outcome"], "kept", "{stopped:?}");

    fs::remove_file(store.root.join("slow")).unwrap();
    store.step_until(&mut guard, |store| store.deduped().len() == 2);
    assert_eq!(store.deduped()[1]["outcome"], "reclaimed");
    assert_eq!(store.linked(), ["optimise 5", "stopped", "optimise 5"]);
}

/// The local hours from `from` to `to` minutes past now, as the config
/// writes them.
fn hours_from_now(from: i64, to: i64) -> String {
    let minute = i64::from(disk_guard::clock::minute_of_day(now()).unwrap());
    let at = |offset: i64| {
        let of_day = (minute + offset).rem_euclid(24 * 60);
        format!("{:02}:{:02}", of_day / 60, of_day % 60)
    };
    format!("\"{}-{}\"", at(from), at(to))
}

#[test]
fn linking_waits_for_its_hours() {
    let store = Store::new();
    let later = hours_from_now(60, 120);
    let mut guard = store.guard(store.config_linking("0%", "0%", "", &later));
    store.step_until(&mut guard, |store| {
        store.root.join("state/garbage.json").exists()
    });
    steps_then_wait(&mut guard, &CALM);
    assert!(store.linked().is_empty(), "{:?}", store.linked());
}

#[test]
fn a_run_stops_when_its_hours_end_and_isnt_counted_done() {
    let store = Store::new();
    fs::write(store.root.join("slow"), "").unwrap();
    let now_on = hours_from_now(-1, 60);
    let mut guard = store.guard(store.config_linking("0%", "0%", "", &now_on));
    store.step_until(&mut guard, |store| !store.linked().is_empty());
    let past = Tick {
        wall: now() + 3.0 * 3600.0,
        ..tick()
    };
    let started = test_pace::Timed::start();
    while store.deduped().is_empty() {
        assert!(
            started.within(AT_IDLE),
            "{}: {:?}",
            started.said(AT_IDLE),
            store.linked()
        );
        guard.step(&past, &CALM).unwrap();
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(
        store.linked().contains(&"stopped".to_owned()),
        "{:?}",
        store.linked()
    );
    assert_eq!(store.deduped()[0]["outcome"], "kept");
}

#[test]
fn a_failed_run_is_journaled_and_not_tried_again_at_once() {
    let store = Store::new();
    fs::write(store.root.join("slow-broken"), "").unwrap();
    let mut guard = store.guard(store.config("0%", "0%"));
    store.step_until(&mut guard, |store| !store.deduped().is_empty());
    steps_then_wait(&mut guard, &CALM);
    let failed = store.deduped();
    assert_eq!(failed.len(), 1, "{failed:?}");
    assert_eq!(failed[0]["outcome"], "failed");
    assert!(
        failed[0]["reason"]
            .as_str()
            .unwrap()
            .contains("database is locked"),
        "{failed:?}"
    );
    assert_eq!(store.linked(), ["optimise 5"]);
}

#[test]
fn a_healthy_disk_keeps_only_the_last_hours_garbage() {
    // Kept as a cache, garbage under three days old held 34 GiB of the
    // 43 nothing held on a laptop whose disk its owner expected far
    // emptier. Kept not at all, a payload went ten minutes after it was
    // built, while the program that built it was still writing it.
    let store = Store::new();
    let young = store.dead("aaa-young", 60.0, 4096);
    let old = store.dead("bbb-old", 2.0 * 3600.0, 4096);
    let mut guard = store.guard(store.config_as_given("0%", "0%"));
    store.step_until(&mut guard, |_| !old.exists());
    assert!(young.exists(), "the last hour's garbage stays");
}

#[test]
fn garbage_goes_once_the_process_holding_it_ends() {
    let store = Store::new();
    let built = store.dead("aaa-built", 2.0 * 3600.0, 4096);
    let holding = store.root.join("temproots/4242");
    fs::write(&holding, format!("{}\0", built.display())).unwrap();
    let mut guard = store.guard(store.config_as_given("0%", "0%"));
    listed_later(&store, &mut guard, 0.0, &CALM);
    step_later(&mut guard, 1.0, &CALM);
    assert!(built.exists(), "a running build's path stays");
    fs::remove_file(&holding).unwrap();
    // Long before the next upkeep, six hours on.
    step_later_until(&store, &mut guard, 10.0, &BUSY, |_, _| !built.exists());
}

#[test]
fn garbage_alone_leaves_the_next_upkeep_due_when_it_was() {
    // Garbage alone judges no build, so it isn't upkeep: one counted as
    // upkeep put off a survey's spaced upkeep by six hours more.
    let store = Store::new();
    let built = store.dead("aaa-built", 2.0 * 3600.0, 4096);
    let holding = store.root.join("temproots/4242");
    fs::write(&holding, format!("{}\0", built.display())).unwrap();
    let mut guard = store.guard(store.config_as_given("0%", "0%"));
    listed_later(&store, &mut guard, 0.0, &CALM);
    step_later(&mut guard, 1.0, &CALM);
    let upkept = || {
        let path = store.root.join("state/memory.json");
        let memory: disk_guard::state::Memory = disk_guard::state::load(&path).unwrap().unwrap();
        memory.upkept
    };
    let before = upkept();
    assert!(before.is_some(), "the first start did no upkeep");
    fs::remove_file(&holding).unwrap();
    step_later_until(&store, &mut guard, 10.0, &BUSY, |_, _| !built.exists());
    assert!(
        store.passes().iter().any(|pass| pass["why"] == "garbage"),
        "no pass collected the garbage alone: {:?}",
        store.passes()
    );
    assert_eq!(
        upkept(),
        before,
        "a pass of garbage alone counted as the disk's upkeep"
    );
}

// From 21:59 to 22:07 on 16 November a machine's guard ran 16 passes on a
// filling disk, one each time a process holding the store ended, each
// deleting the same 14,448 bytes and freeing nothing, for 9 to 49 s of
// waiting on the disk's commits apiece.
#[test]
fn a_collect_that_frees_nothing_rests_before_the_next() {
    let store = Store::new();
    let lingering = store.dead("aaa-again.drv", 2.0 * 3600.0, 14448);
    fs::write(lingering.join("lingers"), "").unwrap();
    let mut guard = store.guard(store.config_as_given("100%", "0%"));
    listed_later(&store, &mut guard, 0.0, &CALM);
    // An evaluation begins and ends every half minute for ten minutes.
    for half in 0..20 {
        let process = store.root.join(format!("temproots/{}", 5000 + half));
        fs::write(&process, "").unwrap();
        step_later(&mut guard, f64::from(half) * 30.0 + 1.0, &BUSY);
        fs::remove_file(&process).unwrap();
        step_later(&mut guard, f64::from(half) * 30.0 + 15.0, &BUSY);
    }
    // Resting two minutes, then four: tried at once, at 2 and at 6, so
    // the rest ends rather than collecting stopping for good.
    let deletes = deletes(&store);
    assert!(
        (2..=3).contains(&deletes),
        "{deletes} deletes in ten minutes: {:?}",
        store.log()
    );
}

#[test]
fn garbage_a_root_left_goes_while_a_collect_that_freed_nothing_rests() {
    let store = Store::new();
    let lingering = store.dead("aaa-again.drv", 2.0 * 3600.0, 14448);
    fs::write(lingering.join("lingers"), "").unwrap();
    let kept = rooted(&store);
    let mut guard = store.guard(store.config_as_given("100%", "0%"));
    listed_later(&store, &mut guard, 0.0, &CALM);
    let process = store.root.join("temproots/5000");
    fs::write(&process, "").unwrap();
    step_later(&mut guard, 1.0, &BUSY);
    fs::remove_file(&process).unwrap();
    step_later_until(&store, &mut guard, 15.0, &BUSY, |store, _| {
        deletes(store) >= 1
    });
    unroot(&store, &kept);
    step_later_until(&store, &mut guard, 60.0, &BUSY, |_, _| !kept.exists());
}

#[test]
fn short_of_nearly_full_a_pass_deletes_once_then_rests_four_times_as_long() {
    // On 21 November one pass of 1,532 s ran three deletes back to back,
    // finishing five to eight minutes apart, each walking Nix's links.
    // Healthy and filling alike: a filling store gathers nothing, and a
    // healthy one's pass left a batch, so it begins no hour of gathering
    // and the second goes once the rest is out.
    for filling in ["0%", "100%"] {
        let store = Store::new();
        let older = store.dead("aaa-older", 10.0 * DAY, 8 << 30);
        let newer = store.dead("bbb-newer", 9.0 * DAY, 8 << 30);
        fs::write(store.root.join("delete-slow"), "").unwrap();
        let mut guard = store.guard(store.config(filling, "0%"));
        store.step_until(&mut guard, |_| !older.exists());
        let log = store.log();
        assert!(
            newer.exists(),
            "filling from {filling}, a pass made a second delete: {log:?}"
        );
        assert!(rests(&store) > 0, "the newer wasn't kept for the rest");
        // The delete took at least two seconds, so the next waits eight
        // from its end, and no more than four times the whole pass's
        // length; a second on from that end is within it, however long
        // the builder took to come back to the case.
        step_in_rest(&store, &mut guard);
        let log = store.log();
        assert_eq!(
            deletes(&store),
            1,
            "filling from {filling}, deleted again within its rest: {log:?}"
        );
        let after = 4.0 * longest_pass(&store) + 3.0;
        step_later_until(&store, &mut guard, after, &CALM, |_, _| !newer.exists());
    }
}

/// How long the longest pass the journal holds took, in seconds, which
/// no delete of it outran.
fn longest_pass(store: &Store) -> f64 {
    let seconds = |pass: &serde_json::Value| pass["seconds"].as_f64();
    store
        .passes()
        .iter()
        .filter_map(seconds)
        .fold(0.0, f64::max)
}

/// How many passes the journal holds of the garbage alone.
fn garbage_passes(store: &Store) -> usize {
    let alone = |pass: &&serde_json::Value| pass["why"] == "garbage";
    store.passes().iter().filter(alone).count()
}

/// A moment, as [`later`] counts them, by which the hour is out that a
/// healthy store gathers from a pass just ended, stepped at the moment
/// `stepped`, as `later` counts it too. The guard dates the pass's end
/// as its step's moment and how long that step had run, which is no
/// longer than the case has run since its first moment, so no margin is
/// guessed for a loaded builder.
fn gathered_out(stepped: f64) -> f64 {
    stepped + (now() - later(0.0)) + disk_guard::band::HEALTHY_DELETES_GATHER
}

// On 18 December a laptop's guard, its disk healthy all day, made 33
// passes that ran Nix to delete in 24 hours, five in one hour and four of
// those within six minutes, each reading every entry of the links folder.
#[test]
fn healthy_what_processes_let_go_within_an_hour_of_a_delete_goes_in_one() {
    let store = Store::new();
    let free = store.dead("aaa-free", 2.0 * 3600.0, 4096);
    let held: Vec<PathBuf> = (0..3)
        .map(|n| store.dead(&format!("bbb-held-{n}"), 2.0 * 3600.0, 4096))
        .collect();
    let holder = |n: usize| store.root.join(format!("temproots/{}", 4242 + n));
    for (n, path) in held.iter().enumerate() {
        fs::write(holder(n), format!("{}\0", path.display())).unwrap();
    }
    let mut guard = store.guard(store.config_as_given("0%", "0%"));
    listed_later(&store, &mut guard, 0.0, &CALM);
    step_later_until(&store, &mut guard, 1.0, &CALM, |_, _| !free.exists());
    let (alone, out) = (garbage_passes(&store), gathered_out(1.0));
    // A process ends every ten minutes, each a reason to collect, as on
    // a machine where builds and evaluations come and go all day.
    for (n, minutes) in [10.0, 20.0, 30.0].into_iter().enumerate() {
        fs::remove_file(holder(n)).unwrap();
        step_later(&mut guard, minutes * 60.0, &BUSY);
    }
    let log = store.log();
    assert_eq!(deletes(&store), 1, "deleted within the hour: {log:?}");
    let passes = store.passes();
    assert_eq!(
        garbage_passes(&store),
        alone,
        "a pass came for garbage it could only keep: {passes:?}"
    );
    step_later_until(&store, &mut guard, out, &BUSY, |_, _| {
        held.iter().all(|path| !path.exists())
    });
    let log = store.log();
    assert_eq!(deletes(&store), 2, "not gathered into one: {log:?}");
    assert_eq!(garbage_passes(&store), alone + 1, "{:?}", store.passes());
}

#[test]
fn healthy_upkeep_within_an_hour_of_a_delete_leaves_what_it_is_offered_gathered() {
    // The six-hourly listing brings upkeep at once for what it finds, and
    // every routine pass is gathered, not the garbage's own alone.
    let store = Store::new();
    let built = store.dead("aaa-built", 2.0 * 3600.0, 4096);
    let holding = store.root.join("temproots/4242");
    fs::write(&holding, format!("{}\0", built.display())).unwrap();
    let mut guard = store.guard(store.config_as_given("0%", "0%"));
    listed_later(&store, &mut guard, 0.0, &CALM);
    step_later(&mut guard, 1.0, &CALM);
    // Its process ends ten minutes before the next listing is due.
    fs::remove_file(&holding).unwrap();
    let ended = 6.0 * 3600.0 - 600.0;
    step_later_until(&store, &mut guard, ended, &BUSY, |_, _| !built.exists());
    assert_eq!(deletes(&store), 1, "{:?}", store.log());
    let out = gathered_out(ended);
    let found = store.dead("bbb-found", 2.0 * 3600.0, 4096);
    let listed = 6.0 * 3600.0 + 60.0;
    step_later_until(&store, &mut guard, listed, &CALM, |store, _| {
        rests(store) > 0 || !found.exists()
    });
    assert!(
        found.exists(),
        "upkeep deleted within the hour: {:?}",
        store.log()
    );
    assert_eq!(lists(&store), 2, "{:?}", store.log());
    step_later_until(&store, &mut guard, out, &CALM, |_, _| !found.exists());
    assert_eq!(deletes(&store), 2, "{:?}", store.log());
}

#[test]
fn healthy_a_store_near_nixs_own_min_free_gathers_nothing() {
    // Under min-free every Nix worker that adds a path collects for
    // itself, and every build and add waits behind them, so garbage a
    // store near it is offered goes by the rest alone, healthy or not.
    let store = Store::new();
    fs::write(store.root.join("min-free"), format!("{}\n", 1_u64 << 60)).unwrap();
    let free = store.dead("aaa-free", 2.0 * 3600.0, 4096);
    let held = store.dead("bbb-held", 2.0 * 3600.0, 4096);
    let holding = store.root.join("temproots/4242");
    fs::write(&holding, format!("{}\0", held.display())).unwrap();
    let mut guard = store.guard(store.config_as_given("0%", "0%"));
    listed_later(&store, &mut guard, 0.0, &CALM);
    step_later_until(&store, &mut guard, 1.0, &CALM, |_, _| !free.exists());
    // Its process ends ten minutes on, well within the hour.
    fs::remove_file(&holding).unwrap();
    step_later_until(&store, &mut guard, 600.0, &BUSY, |_, _| !held.exists());
    assert_eq!(deletes(&store), 2, "{:?}", store.log());
}

#[test]
fn healthy_an_accounts_ask_waits_on_the_rest_alone_and_not_the_hour() {
    // An account asks when its own disk is past its line, whatever the
    // system's guard measures of the store's, and its pass deletes while
    // that disk is short of its target: gathered with the routine, it
    // would wait up to an hour for room it wants now.
    let store = Store::new();
    let free = store.dead("aaa-free", 10.0 * DAY, 4096);
    let held = store.dead("bbb-held", 10.0 * DAY, 4096);
    let holding = store.root.join("temproots/4242");
    fs::write(&holding, format!("{}\0", held.display())).unwrap();
    let mut config = store.config("0%", "0%");
    config.bands.target = disk_guard::units::Size::Percent(100.0);
    let mut guard = store.guard(config);
    store.step_until(&mut guard, |_| !free.exists());
    // Half the hour from the delete's end its process ends, a reason
    // for the routine to collect, which leaves it gathered.
    let at = Tick {
        wall: in_rest(&store).wall + disk_guard::band::HEALTHY_DELETES_GATHER / 2.0,
        ..tick()
    };
    fs::remove_file(&holding).unwrap();
    for _ in 0..10 {
        guard.step(&at, &CALM).unwrap();
        std::thread::sleep(Duration::from_millis(30));
    }
    assert!(held.exists(), "the routine deleted: {:?}", store.log());
    let asking = store.spoken_for(&mut guard, Duration::ZERO);
    let (_ours, theirs) = UnixStream::pair().unwrap();
    let ask = (
        store.root.join("store"),
        Band::NearlyFull,
        Responder::new(theirs),
    );
    asking.send(ask).unwrap();
    for _ in 0..100 {
        guard.step(&at, &CALM).unwrap();
        if !held.exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(30));
    }
    assert!(!held.exists(), "an ask was gathered: {:?}", store.log());
}

// On 4 December a laptop's system guard, 95% full, ran 31 passes in two
// hours, each deleting what a process had just let go and reading Nix's
// whole links folder for it, 90 to 500 s apiece: 17 freed nothing and one
// a GiB, as the disk filled about as fast as they freed.
#[test]
fn nearly_full_a_delete_that_takes_too_little_rests_the_next_four_times_as_long() {
    let store = Store::new();
    let held = store.dead("aaa-held.drv", 10.0 * DAY, 4096);
    let free = store.dead("bbb-free", 10.0 * DAY, 4096);
    let root = store.root.join("temproots/4242");
    fs::write(&root, format!("{}\0", held.display())).unwrap();
    fs::write(store.root.join("delete-slow"), "").unwrap();
    let mut guard = store.guard(store.config("100%", "100%"));
    store.step_until(&mut guard, |_| !free.exists());
    assert!(held.exists(), "a temporary root holds it");
    // The process ends, which would bring a delete of what it held at once
    // nearly full; but the delete before took 4 KiB by the listing in its
    // two seconds and more, so the next waits eight from its end, and six
    // on is within that. The listing judges it, not the room measured on
    // the builder's own disk, which other work moves.
    fs::remove_file(&root).unwrap();
    step_later(&mut guard, 6.0, &CALM);
    assert!(
        held.exists(),
        "deleted again within its rest nearly full: {:?}",
        store.log()
    );
    assert_eq!(deletes(&store), 1, "{:?}", store.log());
    let pass = store
        .passes()
        .iter()
        .filter_map(|pass| pass["seconds"].as_f64())
        .fold(0.0, f64::max);
    step_later_until(&store, &mut guard, 4.0 * pass + 3.0, &CALM, |_, _| {
        !held.exists()
    });
}

#[test]
fn nearly_full_an_ask_goes_on_past_garbage_a_rest_for_little_keeps() {
    // Answered waiting, the account's guard took none of its own files for
    // as long as the rest ran, up to half an hour, on the disk that needed
    // them: its garbage frees so little that what else it holds is what
    // the disk needs, as the system guard's own reach goes on to.
    let store = Store::new();
    let held = store.dead("aaa-held.drv", 10.0 * DAY, 4096);
    let free = store.dead("bbb-free", 10.0 * DAY, 4096);
    let root = store.root.join("temproots/4242");
    fs::write(&root, format!("{}\0", held.display())).unwrap();
    fs::write(store.root.join("delete-slow"), "").unwrap();
    let mut guard = store.guard(store.config("100%", "100%"));
    store.step_until(&mut guard, |_| !free.exists());
    fs::remove_file(&root).unwrap();
    let asking = store.spoken_for(&mut guard, Duration::ZERO);
    let (mut ours, theirs) = UnixStream::pair().unwrap();
    asking
        .send((
            store.root.join("store"),
            Band::NearlyFull,
            Responder::new(theirs),
        ))
        .unwrap();
    guard.step(&in_rest(&store), &CALM).unwrap();
    assert!(
        held.exists(),
        "deleted within its rest for an ask: {:?}",
        store.log()
    );
    assert_eq!(deletes(&store), 1, "{:?}", store.log());
    let mut reply = String::new();
    ours.read_to_string(&mut reply).unwrap();
    // Answered as a pass's end, not refused, and an end neither waiting
    // nor failed.
    let ended = reply.contains("\"collected\"") && !reply.contains("failed");
    assert!(ended, "the ask didn't go on: {reply}");
    assert!(
        !reply.contains(disk_guard::pass::WAITING),
        "an ask was held at a rest for little: {reply}"
    );
    let passes = store.passes();
    let ended = passes.last().map(|pass| pass["end"].clone());
    assert_ne!(ended, Some(serde_json::json!("waiting")), "{passes:?}");
}

/// A moment a second after the last pass ended, by the journal, inside
/// the rest of at least eight seconds its two-second delete began, however
/// long the builder took to come back to the case.
fn in_rest(store: &Store) -> Tick {
    let passes = store.passes();
    let last = passes.last().expect("no pass ran");
    let ended = last["at"].as_f64().unwrap() + last["seconds"].as_f64().unwrap();
    Tick {
        wall: ended + 1.0,
        ..tick()
    }
}

/// Steps `guard` at [`in_rest`] long enough for any pass it starts to end.
fn step_in_rest(store: &Store, guard: &mut Guard) {
    let at = in_rest(store);
    for _ in 0..10 {
        guard.step(&at, &CALM).unwrap();
        std::thread::sleep(Duration::from_millis(30));
    }
}

#[test]
fn nearly_full_a_path_come_alive_pays_nothing_beside_small_garbage() {
    // A path of a GiB that came alive since the listing sized its batch
    // past every rest for little, so small garbage went back to back beside
    // it as on 4 December.
    let store = Store::new();
    let alive = store.dead("aaa-alive", 10.0 * DAY, 1 << 30);
    fs::write(alive.join("alive"), "").unwrap();
    fs::write(store.root.join("listing-stale"), "").unwrap();
    let free = store.dead("bbb-free", 10.0 * DAY, 4096);
    let held = store.dead("ccc-held.drv", 10.0 * DAY, 4096);
    let root = store.root.join("temproots/4242");
    fs::write(&root, format!("{}\0", held.display())).unwrap();
    fs::write(store.root.join("delete-slow"), "").unwrap();
    let mut guard = store.guard(store.config("100%", "100%"));
    store.step_until(&mut guard, |_| !free.exists());
    assert!(alive.exists(), "Nix deleted a live path");
    let before = deletes(&store);
    // The delete took 4 KiB by the listing, not the GiB that came alive,
    // so the next rests; and the live path's batch, sized by it, would
    // take the small garbage with it whatever the rest.
    fs::remove_file(&root).unwrap();
    step_in_rest(&store, &mut guard);
    assert!(
        held.exists(),
        "deleted within a rest beside a path come alive: {:?}",
        store.log()
    );
    assert_eq!(deletes(&store), before, "{:?}", store.log());
}

#[test]
fn nearly_full_a_path_come_alive_goes_once_it_dies_with_no_listing_between() {
    // Held out of every batch until a listing, it and all it refers to
    // waited on one an hour off, or failing, on a disk that needed them;
    // offered every pass, each refusal cost Nix its look for roots. It's
    // marked alive beside it, since a store path that dies isn't written.
    let store = Store::new();
    let alive = store.dead("aaa-alive", 10.0 * DAY, 1 << 30);
    let mark = alive.with_extension("alive");
    fs::write(&mark, "").unwrap();
    let free = store.dead("bbb-free", 10.0 * DAY, 4096);
    fs::write(store.root.join("delete-slow"), "").unwrap();
    let mut guard = store.guard(store.config("100%", "100%"));
    store.step_until(&mut guard, |_| !free.exists());
    assert!(alive.exists(), "Nix deleted a live path");
    let refused = deletes(&store);
    fs::remove_file(store.root.join("delete-slow")).unwrap();
    // An account's ask offers the store's garbage at once, as any pass
    // does: past the rest after the last delete, four times its longest,
    // but within the hold, which a loaded builder's slow delete can pass.
    let passes = store.passes();
    let took = passes.last().unwrap()["seconds"].as_f64().unwrap();
    // Past the rest, four times the delete, by the pass's length again,
    // as the step's lead-in before it may push the rest past the journal's.
    let rested = 5.0 * took + 2.0;
    if 1.0 + rested < 900.0 {
        let kept_before = rests(&store);
        let (_ours, theirs) = UnixStream::pair().unwrap();
        ask_after(&store, &mut guard, (theirs, rested), || false);
        assert_eq!(deletes(&store), refused, "offered again: {:?}", store.log());
        let held = rests(&store) == kept_before;
        let kept = kept_for(&store);
        assert!(held, "kept for the rest, not the hold: {kept:?}");
    } else {
        eprintln!("the first pass ran {took} s, past the hold: it went unchecked");
    }
    fs::remove_file(&mark).unwrap();
    let (_ours, theirs) = UnixStream::pair().unwrap();
    let past = disk_guard::band::UNPAID_LONGEST_REST;
    ask_after(&store, &mut guard, (theirs, past), || !alive.exists());
    assert!(
        !alive.exists(),
        "a path come alive and dead again stayed: {:?}",
        store.log()
    );
    assert_eq!(lists(&store), 1, "listed again: {:?}", store.log());
}

/// The deletes the store's log names from its line `from` on.
fn offered(store: &Store, from: usize) -> Vec<String> {
    let log = store.log().into_iter().skip(from);
    log.filter(|line| line.starts_with("delete")).collect()
}

/// What a guard nearly full did once its batch of five live paths, past
/// their first hold, gave up at the fourth Nix named.
struct GaveUpAtTheFourth {
    guard: Guard,
    /// The delete of a path Nix says it took that stays, offered each pass.
    lingers: String,
    /// The fourth path Nix named, and the one it never tried.
    fourth: String,
    untried: PathBuf,
}

/// Back in their own batches, at the head of the order, four of them
/// gave a batch up as stale, and a stale batch withdrew the listing. The
/// delete gives up at the fourth Nix names, so the fifth is never tried.
fn gave_up_at_the_fourth(store: &Store) -> GaveUpAtTheFourth {
    let alive = ["aaa", "bbb", "ccc", "ddd", "fff"].map(|name| {
        let path = store.dead(&format!("{name}-alive"), 10.0 * DAY, 3 << 30);
        fs::write(path.with_extension("alive"), "").unwrap();
        path
    });
    let lingering = store.dead("eee-lingers", 10.0 * DAY, 4096);
    fs::write(lingering.join("lingers"), "").unwrap();
    let mut guard = store.guard(store.config("100%", "100%"));
    let lingers = format!("delete {}", lingering.display());
    // Batches of fewer than four, each meeting fewer than a delete gives
    // up at.
    store.step_until(&mut guard, |store| {
        offered(store, 0).contains(&lingers) && !store.passes().is_empty()
    });
    let lived = alive.iter().all(|path| path.exists());
    assert!(lived, "Nix deleted a live path");
    // Past the first hold, all within the hour a pressed disk lists in.
    let before = store.log().len();
    let five = || offered(store, before).len() >= 5;
    let (_ours, theirs) = UnixStream::pair().unwrap();
    ask_after(store, &mut guard, (theirs, 1000.0), five);
    let after_hold = offered(store, before);
    assert_eq!(after_hold.len(), 5, "not offered past the first hold");
    let first = after_hold.first();
    assert_eq!(first, Some(&lingers), "not offered first: {after_hold:?}");
    // Nix names the first path of each call, so the last call's first is
    // the fourth named and its last the one never tried, in whatever order
    // the batch holds them.
    let gave_up_at = after_hold.last().expect("no delete").split(' ').skip(1);
    let gave_up_at: Vec<&str> = gave_up_at.collect();
    let [fourth, untried] = gave_up_at[..] else {
        panic!("not given up at the fourth: {after_hold:?}");
    };
    GaveUpAtTheFourth {
        guard,
        lingers,
        fourth: fourth.to_owned(),
        untried: PathBuf::from(untried),
    }
}

#[test]
fn nearly_full_paths_still_alive_past_their_hold_go_last_and_leave_the_listing_offered() {
    // The fifth, never tried, isn't held with the four as though Nix had
    // refused it: dead since, it goes a first hold on without them, not
    // twice that, and however long a rest puts the try off, the four stay
    // out by name once their own holds end, rather than rejoining it.
    let store = Store::new();
    let GaveUpAtTheFourth {
        mut guard,
        lingers,
        fourth,
        untried,
    } = gave_up_at_the_fourth(&store);
    fs::remove_file(untried.with_extension("alive")).unwrap();
    let untried_goes = format!("delete {}", untried.display());
    // Within a first hold of the give-up none of them is offered, so the
    // batch costs four looks for roots a hold at most.
    let before = store.log().len();
    let (_ours, theirs) = UnixStream::pair().unwrap();
    ask_after(&store, &mut guard, (theirs, 5.0), || false);
    let within = offered(&store, before);
    let rested = !within.contains(&untried_goes);
    assert!(rested, "offered within: {within:?}");
    // Past their own holds too, twice the first from the give-up, only
    // their names keep the four out, and the fifth, never tried, goes
    // without them; with them, the delete would give up again.
    let before = store.log().len();
    let (_ours, theirs) = UnixStream::pair().unwrap();
    ask_after(&store, &mut guard, (theirs, 1900.0), || !untried.exists());
    let goes = [lingers, untried_goes];
    assert_eq!(offered(&store, before), goes, "{:?}", store.log());
    assert_eq!(lists(&store), 1, "listed again: {:?}", store.log());
    let before = store.log().len();
    let five = || offered(&store, before).len() >= 5;
    let (_ours, theirs) = UnixStream::pair().unwrap();
    ask_after(&store, &mut guard, (theirs, 60.0), five);
    let again = offered(&store, before);
    let all = again.len() == 5;
    assert!(all, "not offered once a try ended: {again:?}");
    // The batch of them met all four again, the last call naming the fourth.
    let last = format!("delete {fourth}");
    assert_eq!(again.last(), Some(&last), "{again:?}");
    assert_eq!(lists(&store), 1, "listed again: {:?}", store.log());
}

#[test]
fn nearly_full_the_four_a_give_up_met_go_by_their_holds_with_nothing_else_to_offer() {
    // A root holds the path the give-up never tried, so the batch has no
    // rest to offer without the four: they go when their own holds end,
    // twice the first, rather than waiting on it, or on a listing.
    let store = Store::new();
    let GaveUpAtTheFourth {
        mut guard,
        lingers,
        fourth,
        untried,
    } = gave_up_at_the_fourth(&store);
    let root = store.root.join("temproots/4243");
    fs::write(&root, format!("{}\0", untried.display())).unwrap();
    let before = store.log().len();
    let five = || offered(&store, before).len() >= 5;
    let (_ours, theirs) = UnixStream::pair().unwrap();
    ask_after(&store, &mut guard, (theirs, 1900.0), five);
    let again = offered(&store, before);
    assert_eq!(again.len(), 5, "the four not offered: {:?}", store.log());
    let first = again.first();
    assert_eq!(first, Some(&lingers), "not offered first: {again:?}");
    let last = format!("delete {fourth}");
    let gave_up = again.last();
    assert_eq!(gave_up, Some(&last), "not given up at four: {again:?}");
    let rooted = untried.display().to_string();
    let held = !again.iter().any(|line| line.contains(&rooted));
    assert!(held, "offered what a root holds: {again:?}");
    assert!(untried.exists(), "a root's path went");
    assert_eq!(lists(&store), 1, "listed again: {:?}", store.log());
}

/// How many times the journal says garbage was kept for the deletes' rest.
fn rests(store: &Store) -> usize {
    let resting = |why: &String| why.starts_with("Nix's deletes rest");
    kept_for(store).iter().filter(|why| resting(why)).count()
}

#[test]
fn nearly_full_a_root_leaving_sets_a_live_paths_hold_back_to_the_first() {
    // A root leaving may be what lets a path Nix called alive die, and
    // while the listing fails nothing else offers it before a hold grown
    // to hours runs out; roots come and go all day, so the first hold
    // stays a floor, and the path stays in the batch that pays nothing.
    let store = Store::new();
    let alive = store.dead("aaa-alive", 10.0 * DAY, 1 << 30);
    let mark = alive.with_extension("alive");
    fs::write(&mark, "").unwrap();
    let free = store.dead("bbb-free", 10.0 * DAY, 4096);
    let result = store.root.join("result");
    fs::write(&result, "").unwrap();
    fs::create_dir_all(store.root.join("gcroots/auto")).unwrap();
    std::os::unix::fs::symlink(&result, store.root.join("gcroots/auto/1")).unwrap();
    let mut guard = store.guard(store.config("100%", "100%"));
    store.step_until(&mut guard, |_| !free.exists());
    let path = alive.to_str().unwrap();
    let refusals = |store: &Store| {
        let named = |line: &&String| line.starts_with("delete") && line.contains(path);
        store.log().iter().filter(named).count()
    };
    assert_eq!(refusals(&store), 1, "not refused: {:?}", store.log());
    let mut ask = |after: f64, done: &dyn Fn() -> bool| {
        let (_ours, theirs) = UnixStream::pair().unwrap();
        ask_after(&store, &mut guard, (theirs, after), done);
    };
    // Refused again past its first hold, it's held twice as long.
    ask(1000.0, &|| refusals(&store) == 2);
    let log = store.log();
    assert_eq!(refusals(&store), 2, "not offered past the hold: {log:?}");
    // The listing a root's leaving brings waits, as a failing one would.
    fs::write(store.root.join("listing-slow"), "").unwrap();
    fs::remove_file(&result).unwrap();
    ask(1000.0, &|| refusals(&store) == 3);
    let log = store.log();
    assert_eq!(refusals(&store), 3, "held past the first hold: {log:?}");
    // Refused again, its hold grows again: it was held, not forgotten.
    fs::remove_file(&mark).unwrap();
    ask(1000.0, &|| false);
    let log = store.log();
    assert!(alive.exists(), "offered within its second hold: {log:?}");
    ask(900.0, &|| !alive.exists());
    let log = store.log();
    fs::remove_file(store.root.join("listing-slow")).unwrap();
    let gone = !alive.exists();
    assert!(gone, "a path come alive and dead again stayed: {log:?}");
}

/// Asks `guard` for the store's garbage nearly full, answering `theirs`,
/// and steps it `after` seconds past the last pass's end until `done`, or
/// for three seconds, long enough for any pass it starts to end.
fn ask_after(
    store: &Store,
    guard: &mut Guard,
    (theirs, after): (UnixStream, f64),
    done: impl Fn() -> bool,
) {
    let asking = store.spoken_for(guard, Duration::ZERO);
    let responder = Responder::new(theirs);
    let ask = (store.root.join("store"), Band::NearlyFull, responder);
    asking.send(ask).unwrap();
    let at = Tick {
        wall: in_rest(store).wall + after,
        ..tick()
    };
    for _ in 0..100 {
        guard.step(&at, &CALM).unwrap();
        if done() {
            return;
        }
        std::thread::sleep(Duration::from_millis(30));
    }
}

#[test]
fn nearly_full_garbage_of_a_gib_starts_the_garbages_own_pass_through_a_rest_for_little() {
    // A switch can let tens of GiB go while a rest after a delete of
    // kilobytes runs, and that isn't the little the rest is for.
    let store = Store::new();
    let free = store.dead("aaa-free", 10.0 * DAY, 4096);
    let large = store.dead("bbb-large", 10.0 * DAY, 1 << 30);
    let root = store.root.join("temproots/4242");
    fs::write(&root, format!("{}\0", large.display())).unwrap();
    fs::write(store.root.join("delete-slow"), "").unwrap();
    let mut guard = store.guard(store.config("100%", "100%"));
    store.step_until(&mut guard, |_| !free.exists());
    assert!(large.exists(), "a temporary root holds it");
    let before = deletes(&store);
    fs::remove_file(&root).unwrap();
    step_in_rest(&store, &mut guard);
    assert!(
        !large.exists(),
        "a GiB waited out a rest for little: {:?}",
        store.log()
    );
    assert_eq!(deletes(&store), before + 1, "{:?}", store.log());
    let passes = store.passes();
    let why = passes.last().map(|pass| pass["why"].clone());
    assert_eq!(why, Some(serde_json::json!("garbage")), "{passes:?}");
}

#[test]
fn nearly_full_a_pass_deletes_back_to_back_while_another_process_writes() {
    // Room comes first: a build waiting a few seconds on the database
    // costs less than the disk filling under it. A user daemon asks for
    // the garbage as its disk reads nearly full, as a guard of its own
    // nearly full runs Nix's collection for want of a listing.
    let store = Store::new();
    let older = store.dead("aaa-older", 10.0 * DAY, BATCH_BYTES);
    let newer = store.dead("bbb-newer", 9.0 * DAY, BATCH_BYTES);
    let shared = written_database(&store);
    let _writing = crate::nix_database::locked(&shared, libc::F_WRLCK, 120, 1);
    let mut guard = store.guard(store.config("100%", "100%"));
    let asking = store.spoken_for(&mut guard, Duration::ZERO);
    store.step_until(&mut guard, |store| {
        store.root.join("state/garbage.json").exists()
    });
    assert!(older.exists() && newer.exists(), "{:?}", store.log());
    let _ours = store.asked(&mut guard, &asking, Band::NearlyFull);
    assert!(
        !older.exists() && !newer.exists(),
        "a pass nearly full rested or waited between its deletes: {:?}",
        store.log()
    );
    assert_eq!(deletes(&store), 2, "{:?}", store.log());
    assert_eq!(kept_for(&store), Vec::<String>::new(), "kept some");
}

#[test]
fn an_ask_naming_a_fuller_band_than_the_disk_reads_still_waits_for_writers() {
    // Any account may ask the system daemon, naming any band, so the disk's
    // own band says whether deletes wait. A pass reaching for room that
    // keeps garbage for a writer ends there rather than taking what costs
    // more to lose.
    let store = Store::new();
    let older = store.dead("aaa-older", 10.0 * DAY, BATCH_BYTES);
    let newer = store.dead("bbb-newer", 9.0 * DAY, BATCH_BYTES);
    let shared = written_database(&store);
    let _writing = crate::nix_database::locked(&shared, libc::F_WRLCK, 120, 1);
    let mut guard = store.guard(store.config("100%", "0%"));
    let asking = store.spoken_for(&mut guard, Duration::ZERO);
    store.step_until(&mut guard, |store| {
        store.root.join("state/garbage.json").exists()
    });
    let _ours = store.asked(&mut guard, &asking, Band::NearlyFull);
    assert!(
        older.exists() && newer.exists(),
        "deleted under a writer for an ask's word: {:?}",
        store.log()
    );
    assert_eq!(deletes(&store), 0, "{:?}", store.log());
    assert!(
        kept_for(&store)
            .iter()
            .any(|why| why == "another process is writing Nix's database"),
        "kept for another reason: {:?}",
        kept_for(&store)
    );
    let passes = store.passes();
    assert_eq!(
        passes.last().map(|pass| pass["end"].clone()),
        Some(serde_json::json!("waiting")),
        "{passes:?}"
    );
}

#[test]
fn a_pass_ending_waiting_teaches_nothing_of_how_long_a_pass_takes() {
    // A pass that ends waiting ends in moments, so learning its length
    // drew the forecast's lead toward its floor, and a fill rate that
    // should have started a pass in time didn't. An ask reaches for room,
    // as a pass of the guard's own nearly full does.
    let store = Store::new();
    store.dead("aaa-older", 10.0 * DAY, BATCH_BYTES);
    store.dead("bbb-newer", 9.0 * DAY, BATCH_BYTES);
    let shared = written_database(&store);
    let _writing = crate::nix_database::locked(&shared, libc::F_WRLCK, 120, 1);
    let mut guard = store.guard(store.config("100%", "0%"));
    let asking = store.spoken_for(&mut guard, Duration::ZERO);
    store.step_until(&mut guard, |store| {
        store.root.join("state/garbage.json").exists()
    });
    let memory = store.root.join("state/memory.json");
    let learned = || {
        disk_guard::state::load::<disk_guard::state::Memory>(&memory)
            .unwrap()
            .unwrap_or_default()
            .pass_seconds
    };
    let before = learned();
    let _ours = store.asked(&mut guard, &asking, Band::NearlyFull);
    let passes = store.passes();
    assert_eq!(
        passes.last().map(|pass| pass["end"].clone()),
        Some(serde_json::json!("waiting")),
        "{passes:?}"
    );
    // An ask's step saves nothing, so a step past the guard's five minutes
    // between saves writes down what the waiting pass taught it.
    let later = Tick {
        wall: now() + 301.0,
        ..tick()
    };
    guard.step(&later, &CALM).unwrap();
    assert_eq!(
        store.passes().len(),
        passes.len(),
        "the saving step passed too"
    );
    assert_eq!(
        learned(),
        before,
        "learned from a pass ending waiting: {passes:?}"
    );
}

/// What the guard has learned a pass takes, as its memory file holds it.
fn learned_pass_seconds(store: &Store) -> Option<f64> {
    disk_guard::state::load::<disk_guard::state::Memory>(&store.root.join("state/memory.json"))
        .unwrap()
        .unwrap_or_default()
        .pass_seconds
}

/// Steps `guard` past its five minutes between saves, so its memory file
/// says what the passes before taught it.
fn saved(guard: &mut Guard) {
    let later = Tick {
        wall: now() + 301.0,
        ..tick()
    };
    guard.step(&later, &CALM).unwrap();
}

#[test]
fn a_pass_with_nothing_to_judge_teaches_nothing_of_how_long_a_pass_takes() {
    // A filling disk with nothing on it to clear ends its pass exhausted
    // in moments, and so does a forecast's on a disk past its target,
    // reached; learned, either drew the forecast's lead to its floor.
    let store = Store::new();
    let mut guard = store.guard(store.config("100%", "0%"));
    guard.step(&tick(), &CALM).unwrap();
    saved(&mut guard);
    let passes = store.passes();
    assert!(
        passes
            .iter()
            .any(|pass| pass["why"] == "reach" && pass["judged"] == 0),
        "a reach with nothing to judge: {passes:?}"
    );
    assert_eq!(
        learned_pass_seconds(&store),
        None,
        "learned from a pass that judged nothing: {passes:?}"
    );
}

#[test]
fn a_pass_that_reclaims_teaches_how_long_a_pass_takes() {
    // Generations past the two kept are judged and taken by the first reach.
    let store = Store::new();
    generations(&store);
    let mut guard = store.guard(store.config("100%", "0%"));
    store.step_until(&mut guard, |store| {
        store
            .passes()
            .iter()
            .any(|pass| pass["why"] == "reach" && pass["judged"] != 0)
    });
    saved(&mut guard);
    assert!(
        learned_pass_seconds(&store).is_some(),
        "learned nothing from a pass that reclaimed: {:?}",
        store.passes()
    );
}

#[test]
fn garbage_waits_while_another_process_writes_nix_s_database() {
    // A delete holds the database's write lock for seconds at a time, and
    // an evaluation waiting on it reads "database is busy"; SQLite's write
    // lock is byte 120 of the shared-memory file beside the database.
    let store = Store::new();
    let dead = store.dead("aaa-dead", 10.0 * DAY, 4096);
    let shared = written_database(&store);
    let writing = crate::nix_database::locked(&shared, libc::F_WRLCK, 120, 1);
    let mut guard = store.guard(store.config("0%", "0%"));
    listed_later(&store, &mut guard, 0.0, &CALM);
    step_later(&mut guard, 1.0, &CALM);
    assert!(dead.exists(), "deleted while Nix's database was written");
    assert_eq!(deletes(&store), 0, "{:?}", store.log());
    assert!(
        kept_for(&store)
            .iter()
            .any(|why| why == "another process is writing Nix's database"),
        "kept for another reason: {:?}",
        kept_for(&store)
    );
    drop(writing);
    // Looked at again by the put-off itself, once the garbage's own first
    // rest of two minutes is over, rather than by a later listing.
    step_later_until(&store, &mut guard, 130.0, &CALM, |_, _| !dead.exists());
}

/// The shared memory of Nix's database, beside its temporary roots.
fn written_database(store: &Store) -> PathBuf {
    let database = store.root.join("db");
    fs::create_dir_all(&database).unwrap();
    let shared = database.join("db.sqlite-shm");
    fs::write(&shared, vec![0; 4096]).unwrap();
    shared
}

/// Why the guard's journal says it kept the garbage it kept.
fn kept_for(store: &Store) -> Vec<String> {
    let journal = fs::read_to_string(store.root.join("state/journal.jsonl")).unwrap_or_default();
    journal
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|line| line["kind"] == "garbage" && line["outcome"] == "kept")
        .filter_map(|line| line["reason"].as_str().map(str::to_owned))
        .collect()
}

/// Each delete Nix was asked for, as the store's log says it.
fn deletes_asked(store: &Store) -> Vec<String> {
    store
        .log()
        .into_iter()
        .filter(|line| line.starts_with("delete"))
        .collect()
}

/// How many deletes Nix was asked for.
fn deletes(store: &Store) -> usize {
    store
        .log()
        .iter()
        .filter(|line| line.starts_with("delete"))
        .count()
}

#[test]
fn on_a_filling_disk_garbage_a_root_left_goes_within_a_minute() {
    let store = Store::new();
    let kept = rooted(&store);
    let mut guard = store.guard(store.config_as_given("100%", "0%"));
    listed_later(&store, &mut guard, 0.0, &CALM);
    step_later(&mut guard, 1.0, &CALM);
    assert!(kept.exists());
    unroot(&store, &kept);
    step_later_until(&store, &mut guard, 45.0, &BUSY, |_, _| !kept.exists());
    assert_eq!(lists(&store), 2, "{:?}", store.log());
    // Taken by garbage's own pass, which needs no survey of the sources.
    let passes = store.passes();
    let garbage: Vec<_> = passes
        .iter()
        .filter(|pass| pass["why"] == "garbage")
        .collect();
    assert!(!garbage.is_empty(), "{passes:?}");
    assert!(
        garbage.iter().all(|pass| pass["surveyed"].is_null()),
        "{passes:?}"
    );
}

#[test]
fn on_a_healthy_disk_garbage_a_root_left_waits_for_the_six_hourly_listing() {
    // Listed again for each root that left, the guard was the machine's
    // largest user of its processor on 7 November: a listing of 101,000
    // paths took 13 minutes of a core and freed 190 MB, with 313 GB free.
    let store = Store::new();
    let kept = rooted(&store);
    let mut guard = store.guard(store.config_as_given("0%", "0%"));
    listed_later(&store, &mut guard, 0.0, &CALM);
    step_later(&mut guard, 1.0, &CALM);
    unroot(&store, &kept);
    step_later(&mut guard, 3600.0, &CALM);
    assert_eq!(lists(&store), 1, "an hour on");
    assert!(kept.exists());
    step_later_until(&store, &mut guard, 7.0 * 3600.0, &CALM, |_, _| {
        !kept.exists()
    });
    assert_eq!(lists(&store), 2, "{:?}", store.log());
}

/// A dead path two hours old that a build's result link roots.
fn rooted(store: &Store) -> PathBuf {
    let kept = store.dead("aaa-kept", 2.0 * 3600.0, 4096);
    fs::write(kept.join("alive"), "").unwrap();
    let result = store.root.join("result");
    fs::write(&result, "").unwrap();
    fs::create_dir_all(store.root.join("gcroots/auto")).unwrap();
    std::os::unix::fs::symlink(&result, store.root.join("gcroots/auto/1")).unwrap();
    kept
}

/// Its owner deletes the build's link, and nothing holds `kept` now.
fn unroot(store: &Store, kept: &Path) {
    fs::remove_file(store.root.join("result")).unwrap();
    fs::remove_file(kept.join("alive")).unwrap();
}

/// Makes the store's next listing call rooted paths dead, as when builds
/// root again what a listing found, so its batch is refused and the guard
/// lists again.
fn listed_stale(store: &Store) {
    for n in 0..4 {
        let revived = store.dead(&format!("{n}-revived"), 10.0 * DAY, 4096);
        fs::write(revived.join("alive"), "").unwrap();
    }
    fs::write(store.root.join("listing-stale"), "").unwrap();
}

/// Steps `guard` until it has kept a listing begun at the case's first
/// moment and heard 100 s on, so one that took 100 s. Gives garbage made
/// since, which goes only with the next listing. Begun at the present
/// instead, the listing took 100 s and however long its first step ran,
/// since the case's moments are told from after it: the rest counts that
/// nine times over, so a first step of 12 s on a loaded builder rests the
/// next listing past 1,100 s, where a case at load 110 on 5 December gave
/// up after 300 s.
fn listed_for_100_s(store: &Store, guard: &mut Guard) -> PathBuf {
    let first = Tick {
        wall: later(0.0),
        ..tick()
    };
    guard.step(&first, &CALM).unwrap();
    step_later_until(store, guard, 100.0, &CALM, |store, _| kept(store).is_some());
    store.dead("zzz-later", 10.0 * DAY, 4096)
}

/// Steps `guard` 200 s on until Nix has been offered a batch, and then long
/// enough for a listing begun to say so.
fn offered_at_200_s(store: &Store, guard: &mut Guard) {
    step_later_until(store, guard, 200.0, &CALM, |store, _| {
        store.log().iter().any(|line| line.starts_with("delete"))
    });
    step_later(guard, 200.0, &CALM);
}

#[test]
fn a_healthy_store_spends_at_most_a_tenth_of_its_time_listing() {
    // Builds root again what a listing called dead, and a listing of a
    // large store takes a core for minutes: listed again as soon as each
    // ended, it was never not listing.
    let store = Store::new();
    listed_stale(&store);
    let mut guard = store.guard(store.config_as_given("0%", "0%"));
    let later = listed_for_100_s(&store, &mut guard);
    offered_at_200_s(&store, &mut guard);
    assert_eq!(
        lists(&store),
        1,
        "found stale 100 s after a listing of 100 s"
    );
    assert!(later.exists());
    // Nine times its length after it ended, at 1,000 s, and a step past:
    // each moment is told from the case's start, so it took 100 s exactly.
    step_later_until(&store, &mut guard, 1100.0, &CALM, |_, _| !later.exists());
    assert_eq!(lists(&store), 2, "{:?}", store.log());
}

#[test]
fn a_filling_store_short_of_nearly_full_rests_between_listings_too() {
    // On 8 November a store at 75% was listed back to back, five to six
    // minutes of a core each while the machine's processors stalled half
    // the time, and each pass found nothing more to clear.
    let store = Store::new();
    listed_stale(&store);
    let mut guard = store.guard(store.config_as_given("100%", "0%"));
    let later = listed_for_100_s(&store, &mut guard);
    offered_at_200_s(&store, &mut guard);
    assert_eq!(
        lists(&store),
        1,
        "found stale 100 s after a listing of 100 s, on a filling disk"
    );
    assert!(later.exists());
    step_later_until(&store, &mut guard, 1100.0, &CALM, |_, _| !later.exists());
    assert_eq!(lists(&store), 2, "{:?}", store.log());
}

#[test]
fn generations_expired_once_a_listing_ended_bring_the_next_after_its_rest() {
    // With no listing under way an expiry waits out the last one's rest
    // as it did, a listing costing a core for minutes.
    let store = Store::new();
    store.dead("aaa-old", 10.0 * DAY, 4096);
    let mut guard = store.guard(store.config("0%", "0%"));
    // The listing begins with no generation to expire. Heard 100 s on,
    // its old garbage makes upkeep due, which expires them in that step.
    let first = Tick {
        wall: later(0.0),
        ..tick()
    };
    guard.step(&first, &CALM).unwrap();
    generations(&store);
    step_later_until(&store, &mut guard, 100.0, &CALM, |store, _| {
        !store.expired().is_empty()
    });
    step_later(&mut guard, 200.0, &CALM);
    assert!(
        lists(&store) == 1 && !guard.lists_garbage(),
        "generations expired as a listing of 100 s was heard, and it didn't rest: {:?}",
        store.log()
    );
    // The next is kept as begun once the rest is out, and no sooner.
    listed_later(&store, &mut guard, 1100.0, &CALM);
    assert_eq!(lists(&store), 2, "{:?}", store.log());
}

#[test]
fn a_listings_rest_holds_for_the_next_guard() {
    // Each switch that changes the guard restarts it, four times on the
    // afternoon of 7 November, and a guard with new rules upkeeps at once,
    // expiring the generation the switch left behind. One that forgot the
    // last listing's length listed again for it at once.
    let store = Store::new();
    let mut guard = store.guard(store.config_as_given("0%", "0%"));
    let later = listed_for_100_s(&store, &mut guard);
    drop(guard);
    generations(&store);
    store.upkeep_due();
    let mut next = store.guard(store.config_as_given("0%", "0%"));
    step_later_until(&store, &mut next, 200.0, &CALM, |store, _| {
        !store.expired().is_empty()
    });
    step_later(&mut next, 200.0, &CALM);
    assert_eq!(
        lists(&store),
        1,
        "generations expired 100 s after a listing of 100 s, by a guard new since"
    );
    step_later_until(&store, &mut next, 1100.0, &CALM, |_, _| !later.exists());
    assert_eq!(lists(&store), 2, "{:?}", store.log());
}

/// Steps `guard` as `step_later` does, `seconds` on by the monotonic clock
/// too, so a pass that fell short has rested for as long.
fn step_awake_later(guard: &mut Guard, seconds: f64) {
    let at = Tick {
        wall: later(seconds),
        monotonic: tick().monotonic + seconds,
        ..tick()
    };
    for _ in 0..10 {
        guard.step(&at, &CALM).unwrap();
        std::thread::sleep(Duration::from_millis(30));
    }
}

/// How many steps of `nix store gc` a store's log shows.
fn gc_steps(store: &Store) -> usize {
    store
        .log()
        .iter()
        .filter(|line| line.starts_with("gc "))
        .count()
}

#[test]
fn a_store_near_nixs_own_min_free_collects_every_few_minutes() {
    // Under min-free, every Nix worker that adds a path starts a
    // collection of its own, each waiting on the last, and every build
    // and add waits behind them, so the guard keeps the store above it.
    let store = Store::new();
    fs::write(store.root.join("min-free"), format!("{}\n", 1_u64 << 60)).unwrap();
    let mut guard = store.guard(user_config(&store, "100%"));
    guard.step(&tick(), &CALM).unwrap();
    step_awake_later(&mut guard, 6.0 * 60.0);
    assert_eq!(
        gc_steps(&store),
        2,
        "a step, and another six minutes on: {:?}",
        store.log()
    );
}

#[test]
fn a_store_nix_never_collects_by_itself_collects_hourly_once_nearly_full() {
    // A min-free of nothing turns Nix's own collections off.
    let store = Store::new();
    fs::write(store.root.join("min-free"), "0\n").unwrap();
    let mut guard = store.guard(user_config(&store, "100%"));
    guard.step(&tick(), &CALM).unwrap();
    step_awake_later(&mut guard, 6.0 * 60.0);
    assert_eq!(
        gc_steps(&store),
        1,
        "one step in six minutes: {:?}",
        store.log()
    );
}

/// The store's filesystem takes the floor Nix says it keeps, from
/// `nix config show min-free`, which its forecast counts to while above
/// it; and a min-free of nothing is no floor.
#[test]
fn the_stores_filesystem_counts_to_the_floor_nix_says_it_keeps() {
    let told = |min_free: &str| {
        let store = Store::new();
        fs::write(store.root.join("min-free"), min_free).unwrap();
        let mut config = user_config(&store, "0%");
        config.status_file = true;
        let mut guard = store.guard(config);
        guard.step(&tick(), &CALM).unwrap();
        let status = fs::read_to_string(store.root.join("status.json")).unwrap();
        let status = serde_json::from_str::<serde_json::Value>(&status).unwrap();
        status["filesystems"].as_array().unwrap().clone()
    };
    let floored = told("1\n");
    assert!(
        floored
            .iter()
            .any(|filesystem| filesystem["nix_floor"] == serde_json::json!(1)),
        "the store's filesystem has no floor: {floored:?}"
    );
    let unfloored = told("0\n");
    assert!(
        unfloored
            .iter()
            .all(|filesystem| filesystem["nix_floor"].is_null()),
        "a min-free of nothing is a floor: {unfloored:?}"
    );
}

/// How many times the stand-in Nix was asked for `min-free`.
fn min_free_asked(store: &Store) -> usize {
    fs::read_to_string(store.root.join("min-free-asked"))
        .unwrap_or_default()
        .lines()
        .count()
}

/// The floor the status file gives the store's filesystem.
fn told_floor(store: &Store) -> Option<u64> {
    let status = fs::read_to_string(store.root.join("status.json")).unwrap();
    let status = serde_json::from_str::<serde_json::Value>(&status).unwrap();
    status["filesystems"]
        .as_array()
        .unwrap()
        .iter()
        .find_map(|filesystem| filesystem["nix_floor"].as_u64())
}

/// Each read of `min-free` can hold a step for its 30 s timeout, so with a
/// floor kept, a Nix that keeps failing to say is asked again in five
/// minutes, then ten and twenty, rather than every five, and the floor it
/// last said is kept meanwhile; one read that answers resets it.
#[test]
fn a_failing_min_free_read_keeps_its_floor_and_is_asked_less_and_less() {
    let store = Store::new();
    let mut config = user_config(&store, "0%");
    config.status_file = true;
    let mut guard = store.guard(config);
    let start = tick();
    let mut step_at = |seconds: f64| {
        let at = Tick {
            wall: start.wall + seconds,
            monotonic: start.monotonic + seconds,
            ..start.clone()
        };
        guard.step(&at, &CALM).unwrap();
    };
    let min_free = store.root.join("min-free");
    fs::write(&min_free, "1\n").unwrap();
    step_at(0.0);
    assert_eq!(min_free_asked(&store), 1, "not read on the first step");
    // From here every read fails, until min-free is written again.
    fs::remove_file(&min_free).unwrap();
    let mut failed = 3601.0;
    step_at(failed);
    assert_eq!(min_free_asked(&store), 2, "not read again after an hour");
    assert_eq!(
        told_floor(&store),
        Some(1),
        "a read that failed dropped the floor read before it"
    );
    for (wait, asked) in [(300.0, 3), (600.0, 4), (1200.0, 5)] {
        step_at(failed + wait - 1.0);
        assert_eq!(
            min_free_asked(&store),
            asked - 1,
            "asked again within {wait} s of a failure"
        );
        step_at(failed + wait + 1.0);
        assert_eq!(
            min_free_asked(&store),
            asked,
            "not asked again {wait} s after a failure"
        );
        failed += wait + 1.0;
    }
    fs::write(&min_free, "1\n").unwrap();
    step_at(failed + 2400.0 + 1.0);
    assert_eq!(
        min_free_asked(&store),
        6,
        "not asked again after forty minutes"
    );
    let answered = failed + 2401.0;
    fs::remove_file(&min_free).unwrap();
    step_at(answered + 3601.0);
    assert_eq!(
        min_free_asked(&store),
        7,
        "a read that answered wasn't asked hourly"
    );
    step_at(answered + 3601.0 + 301.0);
    assert_eq!(
        min_free_asked(&store),
        8,
        "a failure after a read that answered waited past five minutes"
    );
}

/// A guard that has read no floor yet, as after a switch restarts it on a
/// loaded Mac, is told from its bands alone, so it asks every five minutes
/// until Nix answers rather than backing off, and no sooner, since each
/// read can hold a step for its 30 s timeout.
#[test]
fn a_min_free_never_read_is_asked_every_five_minutes() {
    let store = Store::new();
    let mut guard = store.guard(user_config(&store, "0%"));
    let start = tick();
    let mut step_at = |seconds: f64| {
        let at = Tick {
            wall: start.wall + seconds,
            monotonic: start.monotonic + seconds,
            ..start.clone()
        };
        guard.step(&at, &CALM).unwrap();
    };
    for (step, seconds) in [0.0, 301.0, 602.0, 903.0, 1204.0].into_iter().enumerate() {
        step_at(seconds);
        assert_eq!(
            min_free_asked(&store),
            step + 1,
            "a guard with no floor wasn't asked again five minutes on, at {seconds} s"
        );
        step_at(seconds + 150.0);
        assert_eq!(
            min_free_asked(&store),
            step + 1,
            "a guard with no floor was asked again within five minutes, at {} s",
            seconds + 150.0
        );
    }
}

#[test]
fn nearly_full_without_a_listing_collects_by_nix_store_gc_at_once() {
    let store = Store::new();
    let mut guard = store.guard(store.config("100%", "100%"));
    guard.step(&tick(), &CALM).unwrap();
    let log = store.log();
    let gc = format!("gc --max 8589934592 {}", crate::commands::guards_policy());
    assert!(
        log.contains(&gc),
        "a step of 8 GiB, at the guard's priority: {log:?}"
    );
}
