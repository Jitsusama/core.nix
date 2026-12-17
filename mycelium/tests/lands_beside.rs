//! Two worker machines' nodes, each a `mycelium node` process of its
//! own, linked to each other while the machine that made them both,
//! kestrel, is no process at all: a session on the one asks its own
//! carry to the other, and goes on there.
//!
//! The case holds what crosses that one link with nobody else to ask.
//! The leaving node keeps the carry, tells its session, and once the
//! session has written its handover and ended gives the quest to the
//! other to write and asks the session's start there. The landing
//! node holds nothing of the quest and kestrel never spoke of it, so
//! its end lets the arrival on the leaving machine's own word, marks
//! that it did, and its node starts the arrival as an agent's, told
//! its fence through `/usr/bin/env` as a pi that fences its own
//! commands is: the carry's own script, which asks `pi-carry` for the
//! handover and then runs `pi` on the session with its quest named.
//! The handover the session left is the same bytes
//! there, the leaving node reads the session as running there, and
//! the quest's record follows on that same word.
//!
//! What it doesn't hold, since each machine here is one account. The
//! session asks its node's own socket, as one of the node's own
//! account does, where a session on a made worker machine runs as
//! another account and asks the worker socket
//! (`src/node/worker/carry.rs`): one account can't stand on both
//! sides of that socket, so this is not the socket a made machine's
//! session asks. The leaving node judges the carry there as it does
//! at the worker socket all the same: the quest is shown to be its
//! realm's, so it goes on this machine's own word, and the case
//! holds that it said so. And the arrival runs strictly
//! fenced, which is what a landing machine of one account does with
//! a start relayed to it and not what a carry between two workers
//! does: a node whose sessions run as another account keeps the
//! agent fence the session left in. Nor does it hold kestrel hearing
//! of the carry once it is back.
//!
//! How it stands. A node takes an agent's start, as a carried
//! session's arrival is, only where its machine declares how a
//! fenced command runs, and trusts root alone to declare it, so the
//! case runs again as root of a user namespace of its own, whose root
//! folder and homes are root's there. A node judges who asks it by
//! what the kernel tells of its machine's processes, the control
//! group each runs in and its forebears, and takes no process an
//! agent's unit or a pi above it runs as a link's end. Whatever runs
//! this program, a session's pi among them, is no process of the
//! machines the case stands, so the case runs there in a process
//! namespace and a control-group namespace of its own as well, its
//! `/proc` its own: each node reads there what it would on a machine
//! nothing stands above, and judges every asker as it does anywhere.
//! A node starts what it holds through its account's login shell,
//! whose profile is the machine's to write and may set the path
//! afresh, as one does that no login ran before: each worker's login
//! shell is one of the case's own that reads no profile, so a start
//! finds the programs in its home's `bin` whatever that profile does.
//! And a leaving node files its session's handover under its host's
//! own name, so the leaving worker, skiff in these words, goes by
//! the name of the host the test runs on; the landing one is tern.
//! Linux alone makes such namespaces.
#![cfg(target_os = "linux")]

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use process::{made, mycelium};
use serde_json::{Value, json};

mod process;
mod standing;

/// How long a node has to start, a link to stand and a carry to take
/// its next step.
const PATIENCE: Duration = Duration::from_secs(60);

/// The machine that made both workers, which no process here is.
const MAKER: &str = "kestrel";

/// The worker the session lands on.
const TERN: &str = "tern";

/// The quest the session works in.
const QUEST: &str = "QEST-20261206-SKIFF1";

/// The session carried, and the address it goes by.
const SESSION: &str = "s-tideway";
const ADDRESS: &str = "SKIFF1";

/// Why it asks its carry.
const WHY: &str = "its machine is wanted for other work";

/// The quest's README on skiff, which says it is the realm's, and
/// a file of its record with what the session wrote there.
const README: &str = "---\nrealm: work\n---\n# Carried\n";
const NOTES: &str = "attachments/notes.md";
const FOUND: &str = "What was found.\n";

/// What the session's file holds as it leaves.
const TALK: &str = "{\"type\":\"session\",\"id\":\"s-tideway\"}\n{\"type\":\"message\"}\n";

/// Set where the case runs as root of a user namespace of its own,
/// to the folder its homes stand in there.
const WITHIN: &str = "LANDS_BESIDE_WITHIN";

/// What makes that namespace's root a folder the test's user owns,
/// every folder of the machine's root standing in it and the homes
/// at `/h`, and runs the words after its own there. The folder that
/// holds the new root stands first, while nothing stands under it.
/// The machine's `/proc` stands nowhere in it: one that tells the
/// namespace's own processes alone is mounted in its place, and the
/// script says so where the kernel refuses that. Where the machine
/// has no `/usr/bin/env`, as a build's sandbox hasn't, the one on
/// the path stands there, since a node starts an arrival through it
/// by that name. The shell stays as the namespace's first process
/// while those words run, and ends as they end: it waits on each
/// process left with no parent, as a machine's first process does,
/// so one that ended is gone from `/proc`.
const ROOTED: &str = r#"mount=$1 chroot=$2 root=$3 homes=$4; shift 4
stands() { mkdir -p "$root$1" && "$mount" --rbind "$1" "$root$1"; }
first=${root#/}; first=/${first%%/*}
stands "$first" || exit 125
for entry in /*; do
    [ "$entry" = "$first" ] && continue
    [ "$entry" = /proc ] && continue
    if [ -L "$entry" ]; then ln -s "$(readlink "$entry")" "$root$entry" || exit 125
    elif [ -d "$entry" ]; then stands "$entry" || exit 125; fi
done
if ! { mkdir -p "$root/proc" && "$mount" -t proc proc "$root/proc"; }; then
    echo "no /proc of the namespace's own processes could be mounted at $root/proc" >&2
    exit 125
fi
mkdir -p "$root/h" && "$mount" --bind "$homes" "$root/h" || exit 125
if [ ! -e /usr/bin/env ]; then
    mkdir -p "$root/usr/bin" && ln -s "$(command -v env)" "$root/usr/bin/env" || exit 125
fi
"$chroot" "$root" "$@"
"#;

/// Where `tool` is on this test's own path.
fn found(tool: &str) -> PathBuf {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .map(|folder| folder.join(tool))
        .find(|program| program.is_file())
        .unwrap_or_else(|| panic!("{tool} is on the path"))
}

/// Runs the test `case` of this program again as root of a user
/// namespace of its own, the homes it lays kept in a folder that
/// goes when it has ended. Its processes and its control groups
/// are a namespace of its own each too, so nothing that runs this
/// program is told there, and every process of the run ends with
/// the run's first. What that run prints is kept from this
/// one's output, where it would read as a second program's result,
/// and what it said of a failure is said here.
fn runs_within(case: &str) {
    let root = tempfile::tempdir().expect("a folder for its root");
    let homes = tempfile::tempdir().expect("a folder for its homes");
    let ran = Command::new(found("unshare"))
        .args(["--user", "--map-root-user", "--mount"])
        .args(["--pid", "--fork", "--kill-child", "--cgroup"])
        .args(["sh", "-c", ROOTED, "sh"])
        .args([found("mount"), found("chroot")])
        .args([root.path(), homes.path()])
        .arg(std::env::current_exe().expect("this program"))
        .args(["--exact", case, "--nocapture"])
        .env(WITHIN, "/h")
        .stdout(Stdio::null())
        .output()
        .expect("the namespace is made");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        ran.status.success(),
        "{case} failed as root of its namespace ({}):\n{said}",
        ran.status
    );
}

/// A process stopped once the test is done with it, however it ends.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill().and_then(|()| self.0.wait());
    }
}

/// What a node says to its log, every line kept as it is said.
#[derive(Clone, Default)]
struct Log(Arc<(Mutex<Vec<String>>, Condvar)>);

impl Log {
    /// Keeps each line of `said` from now on.
    fn keeping(&self, said: impl std::io::Read + Send + 'static) {
        let kept = self.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(said).lines().map_while(Result::ok) {
                let (lines, more) = &*kept.0;
                lines.lock().expect("the lines").push(line);
                more.notify_all();
            }
        });
    }

    /// All it said so far.
    fn all(&self) -> String {
        self.0.0.lock().expect("the lines").join("\n")
    }

    /// Whether it has said `words`, or says them within [`PATIENCE`].
    fn says(&self, words: &str) -> bool {
        self.says_one_of(&[words])
    }

    /// Whether a line of it holds one of `any`, or one does within
    /// [`PATIENCE`].
    fn says_one_of(&self, any: &[&str]) -> bool {
        let (lines, more) = &*self.0;
        let held = |line: &String| any.iter().any(|words| line.contains(*words));
        let unsaid = |lines: &mut Vec<String>| !lines.iter().any(held);
        let waited = more
            .wait_timeout_while(lines.lock().expect("the lines"), PATIENCE, unsaid)
            .expect("the lines");
        !waited.1.timed_out()
    }
}

/// The folders of the account whose home is `home`, as a shell's
/// words setting each.
fn folders(home: &Path) -> String {
    let home = home.display();
    format!(
        "HOME={home} XDG_RUNTIME_DIR={home}/r XDG_CONFIG_HOME={home}/c XDG_STATE_HOME={home}/s \
         XDG_DATA_HOME={home}/d XDG_CACHE_HOME={home}/k"
    )
}

/// Writes the program `script` at `path`.
fn program(path: &Path, script: &str) {
    fs::create_dir_all(path.parent().expect("its folder")).expect("its folder is made");
    fs::write(path, script).expect("the program is written");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("it may run");
}

/// Writes `said` at `path` whole: under another name first, then
/// named in, so whoever watches the folder reads none of it half.
fn laid(path: &Path, said: &str) {
    let folder = path.parent().expect("its folder");
    fs::create_dir_all(folder).expect("its folder is made");
    let laying = folder.join(".laying");
    fs::write(&laying, said).expect("it is written");
    fs::rename(&laying, path).expect("it is named in");
}

/// When process `pid` started, in clock ticks since boot.
fn started(pid: u32) -> u64 {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).expect("its stat");
    let after = stat.rsplit_once(')').expect("its name ends").1;
    let ticks = after.split_whitespace().nth(19);
    ticks
        .and_then(|ticks| ticks.parse().ok())
        .expect("its start")
}

/// A worker machine as the case stands one: its home, its node and
/// what that node says.
struct Worker {
    home: PathBuf,
    log: Log,
    _node: Running,
}

impl Worker {
    /// A worker's node started in `home` under the name `machine`
    /// with `args`, kestrel kept as the machine that made it,
    /// declaring `more` beside what every worker does, the programs
    /// in its home's `bin` found first, by what it starts as well:
    /// its login shell reads no profile.
    fn started(home: &Path, machine: &str, args: &[&str], more: &Value) -> Self {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(home.join("r").join("mycelium"))
            .expect("its runtime folder is made");
        standing::a_worker(home);
        let file = home.join("c").join("mycelium").join("declared.json");
        let declared = fs::read_to_string(&file).expect("what it declares");
        let mut declared: Value = serde_json::from_str(&declared).expect("JSON");
        for (key, value) in more.as_object().into_iter().flatten() {
            declared[key] = value.clone();
        }
        fs::write(&file, declared.to_string()).expect("what it declares is written");
        laid(
            &home.join("s").join("mycelium").join("made-by"),
            &format!("{MAKER}\n"),
        );
        let rest = std::env::var_os("PATH").unwrap_or_default();
        let first = [home.join("bin")]
            .into_iter()
            .chain(std::env::split_paths(&rest));
        let shell = home.join("login-shell");
        program(&shell, "#!/bin/sh\nshift\nexec /bin/sh -c \"$@\"\n");
        let mut node = mycelium(home, &[&["node", "--machine", machine][..], args].concat());
        // Nothing of a session the tests run under: the logs pi keeps
        // are looked for under this home.
        node.env_remove("PI_CODING_AGENT_DIR")
            .env_remove("PI_SESSION_ID")
            .env_remove("PI_SANDBOX")
            .env("PATH", std::env::join_paths(first).expect("a search path"))
            .env("SHELL", shell)
            .current_dir(home)
            .stderr(Stdio::piped());
        let mut node = Running(node.spawn().expect("the node starts"));
        let log = Log::default();
        log.keeping(node.0.stderr.take().expect("its log"));
        made(
            home,
            &home.join("r").join("mycelium").join("work.sock"),
            PATIENCE,
        );
        Self {
            home: home.to_owned(),
            log,
            _node: node,
        }
    }

    /// Its folder of the harness's `kind`, under its home's `folder`.
    fn harness(&self, folder: &str, kind: &str) -> PathBuf {
        let harness = self.home.join(folder).join("pi").join("agentic-harness.pi");
        harness.join(kind)
    }

    /// Where it keeps the handover of [`QUEST`] that `machine` left.
    fn handover(&self, machine: &str) -> PathBuf {
        let scratch = self.harness("k", "quest-workspace").join(QUEST);
        scratch.join("handover").join(machine)
    }

    /// Lays the presence of [`SESSION`] here as its harness does,
    /// owned by process `pid`, which runs in `fence`.
    fn presents(&self, pid: u32, fence: &str) -> PathBuf {
        let presence = self.harness("s", "mesh-workflow").join("presence");
        let presence = presence.join(format!("{SESSION}.json"));
        let said = json!({
            "session": SESSION, "addresses": [ADDRESS], "groups": [format!("#quest/{QUEST}")],
            "quest": QUEST, "state": "listening", "fence": fence, "cwd": self.home,
            "owner": {"pid": pid, "startTicks": started(pid)},
            "at": jiff::Timestamp::now().to_string(),
        });
        laid(&presence, &said.to_string());
        presence
    }
}

/// The two workers linked, and the name the leaving one goes by.
struct Linked {
    skiff: Worker,
    tern: Worker,
    here: String,
}

impl Linked {
    /// Tern's node, then skiff's dialling it, in homes under
    /// `within`, once each has heard what the other declares.
    fn under(within: &Path) -> Self {
        let named = fs::read_to_string("/proc/sys/kernel/hostname").expect("the host's name");
        let here = named
            .trim()
            .split('.')
            .next()
            .unwrap_or_default()
            .to_owned();
        let (skiff, tern) = (within.join("s"), within.join("t"));
        // Tern takes carried sessions, as a node does only where
        // its machine declares how a fenced command runs: through a
        // launcher the Nix store holds, as a node asks of one. No
        // arrival runs through it, a pi fencing its own commands.
        let doors = json!({"builders": [], "forges": [], "secrets": [],
                           "runs": [found("env"), "--"]});
        let declares = json!({
            "fence": {"none": doors, "fence": doors, "strict": doors},
            "takes_carries": true, "arrives_fenced": true, "agents": {"work": "pi"},
        });
        let tern = Worker::started(&tern, TERN, &[], &declares);
        // Skiff's file of links names tern's address and, on a line
        // of its own, the machine that address reaches, as a made
        // machine's reader of ways writes of a way the machine that
        // made it passed on: kestrel's word from before it fell
        // silent. The `ssh` it dials by runs tern's own end of the
        // link as the key pinned there would.
        let binary = Path::new(env!("CARGO_BIN_EXE_mycelium"));
        let dials = format!(
            "#!/bin/sh\nwhile [ \"$1\" != -- ]; do shift; done\nexec env -i PATH=\"$PATH\" {} \
             SSH_ORIGINAL_COMMAND='mycelium link --realm work' {} --realm work ssh --from \
             {here} 2>> {}/link.log\n",
            folders(&tern.home),
            binary.display(),
            tern.home.display()
        );
        program(&skiff.join("bin").join("ssh"), &dials);
        let lines = skiff.join("lines");
        let line = "mycelium@192.0.2.7";
        laid(&lines, &format!("{line}\n# {line} is named {TERN}\n"));
        let lines = lines.display().to_string();
        let agents = json!({"agents": {"work": "pi"}});
        let skiff = Worker::started(&skiff, &here, &["--ssh-file", &lines], &agents);
        let linked = Self { skiff, tern, here };
        let heard = format!("this machine and {TERN} each declare themselves a worker");
        linked.holds(
            linked.skiff.log.says(&heard),
            "skiff hears tern, a worker as it is, over a line its file names",
        );
        linked
    }

    /// What each node and tern's end of the link said, for a
    /// failure's words.
    fn said(&self) -> String {
        let end = fs::read_to_string(self.tern.home.join("link.log")).unwrap_or_default();
        format!(
            "--- skiff's node:\n{}\n--- tern's node:\n{}\n--- tern's end of the link:\n{end}",
            self.skiff.log.all(),
            self.tern.log.all(),
        )
    }

    /// Fails with `what` and what was said unless `held`.
    fn holds(&self, held: bool, what: &str) {
        assert!(held, "{what}\n{}", self.said());
    }

    /// `path` once it is there, read whole.
    fn reads(&self, home: &Path, path: &Path) -> String {
        let waited = std::panic::catch_unwind(|| made(home, path, PATIENCE));
        self.holds(waited.is_ok(), &format!("{} is made", path.display()));
        fs::read_to_string(path).unwrap_or_default()
    }
}

/// The session on skiff: a process named `pi` that holds the log pi
/// keeps of it open, as its node proves a session by, and asks its
/// own carry once told to.
struct Leaving {
    _pi: Running,
    told: ChildStdin,
    presence: PathBuf,
}

impl Leaving {
    /// The session standing on `skiff` in [`QUEST`], whose record
    /// skiff holds.
    fn on(skiff: &Worker) -> Self {
        let quest = skiff
            .harness("d", "quest-workflow")
            .join("quests")
            .join(QUEST);
        laid(&quest.join("README.md"), README);
        laid(&quest.join(NOTES), FOUND);
        let home = skiff.home.display();
        let log = skiff.home.join(".pi").join("agent").join("sessions");
        let log = log
            .join("--work--")
            .join(format!("2026-12-06T12-00-00-000Z_{SESSION}.jsonl"));
        laid(
            &log,
            &format!("{{\"type\":\"session\",\"id\":\"{SESSION}\"}}\n"),
        );
        let pi = skiff.home.join("bin").join("pi");
        let asks = format!(
            "#!/bin/sh\nexec 9>> \"$1\"\nshift\nIFS= read -r _ || exit 1\nenv -i PATH=\"$PATH\" \
             {} PI_SESSION_ID={SESSION} \"$@\" > {home}/carry.said 2>&1\necho \"$?\" > \
             {home}/carry.ending\nmv {home}/carry.ending {home}/carry.ended\nIFS= read -r _\n",
            folders(&skiff.home),
        );
        program(&pi, &asks);
        let mut pi = Command::new(&pi)
            .arg(&log)
            .arg(env!("CARGO_BIN_EXE_mycelium"))
            .args(["--realm", "work", "carry", QUEST, "--to", TERN, "--itself"])
            .args(["--why", WHY])
            .env("PI_SANDBOX", "fence")
            .current_dir(&skiff.home)
            .stdin(Stdio::piped())
            .spawn()
            .map(Running)
            .expect("the session starts");
        let told = pi.0.stdin.take().expect("its standard input");
        let presence = skiff.presents(pi.0.id(), "fence");
        Self {
            _pi: pi,
            told,
            presence,
        }
    }
}

/// The session's arrival on tern: the `pi-carry` and `pi` the
/// carry's own script finds there, which keep what they are asked
/// and started with. Its `pi` stays until this is let go.
struct Arriving {
    home: PathBuf,
}

impl Arriving {
    /// Lays both on `tern`'s path.
    fn on(tern: &Worker) -> Self {
        let home = tern.home.clone();
        let dir = home.display();
        fs::create_dir_all(home.join("arrives-in")).expect("the folder it arrives in");
        let carried = format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> {dir}/pi-carry.asked\ncase $1 in\nwhere) echo \
             {dir}/arrives-in ;;\nfence) echo fence ;;\nesac\n"
        );
        program(&home.join("bin").join("pi-carry"), &carried);
        let runs = format!(
            "#!/bin/sh\n{{ printf '%s\\n' \"$$\" \"$QUEST_WORKFLOW_AUTOLOAD_ID\" \
             \"${{PI_SANDBOX-}}\" \"$PWD\" \"$@\"; }} > {dir}/arriving\nmkfifo {dir}/leave && mv \
             {dir}/arriving {dir}/arrived\nread -r _ < {dir}/leave\nexit 0\n"
        );
        program(&home.join("bin").join("pi"), &runs);
        Self { home }
    }
}

impl Drop for Arriving {
    fn drop(&mut self) {
        // Opened to read as well, which waits on no reader, and kept
        // open until the test's process ends, so a `pi` that is only
        // now about to read it still reads the line.
        let mut leave = fs::OpenOptions::new();
        if let Ok(mut leave) = leave.read(true).write(true).open(self.home.join("leave")) {
            let _ = writeln!(leave);
            std::mem::forget(leave);
        }
    }
}

/// The first line of `lines`, or with `last` the last, as JSON.
fn line(lines: &str, last: bool) -> Value {
    let mut each = lines.lines();
    let one = if last { each.next_back() } else { each.next() };
    serde_json::from_str(one.unwrap_or_default())
        .unwrap_or_else(|error| panic!("no JSON line ({error}): {lines}"))
}

/// The session asks its own carry to tern, and skiff's node keeps
/// the carry as the session's own and tells it to carry itself.
fn asks_its_carry(linked: &Linked, leaving: &mut Leaving) {
    let (skiff, here) = (&linked.skiff, linked.here.as_str());
    writeln!(leaving.told, "ask").expect("it is told to ask");
    let ended = linked.reads(&skiff.home, &skiff.home.join("carry.ended"));
    let answered = fs::read_to_string(skiff.home.join("carry.said")).unwrap_or_default();
    let last = line(&answered, true);
    linked.holds(
        ended.trim() == "0"
            && last["step"] == "handed"
            && last["machine"] == TERN
            && last["handed"] == json!([ADDRESS]),
        &format!("its carry is handed to its node, ending well: {ended} {answered}"),
    );
    // Skiff's node judged it first: the quest is shown to be its
    // realm's, so the carry goes on this machine's own word.
    let judged = format!("what session {SESSION} wrote may leave this machine by a carry");
    linked.holds(skiff.log.says(&judged), "skiff judged its own word");
    let kept = linked.reads(&skiff.home, &skiff.home.join("s/mycelium/carries.jsonl"));
    let kept = line(&kept, false);
    let whose = json!({"from": here, "to": TERN, "quest": QUEST, "itself": true, "by": ADDRESS});
    for (name, value) in whose.as_object().into_iter().flatten() {
        assert_eq!(&kept[name], value, "its carry is kept as its own: {kept}");
    }
    let inbox = skiff.harness("s", "steer").join(ADDRESS);
    let steers: Vec<PathBuf> = (fs::read_dir(&inbox).into_iter().flatten().flatten())
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|json| json == "json"))
        .collect();
    let [steer] = steers.as_slice() else {
        panic!("it is told once: {steers:?}\n{}", linked.said());
    };
    let steer: Value =
        serde_json::from_str(&fs::read_to_string(steer).unwrap_or_default()).expect("a steer");
    let told = json!({"act": "ordered-carry", "to": TERN, "by": ADDRESS, "from": ADDRESS});
    for (name, value) in told.as_object().into_iter().flatten() {
        assert_eq!(&steer[name], value, "told to carry itself to tern: {steer}");
    }
}

/// The session's harness carries it: it writes the session's file
/// and its done file into skiff's own folder of the handover and
/// the session ends. Answers each file's name there with what it
/// holds.
fn leaves(linked: &Linked, mut leaving: Leaving) -> [(String, String); 2] {
    let left = linked.skiff.handover(&linked.here);
    let done = json!({"session": SESSION, "at": jiff::Timestamp::now().to_string()});
    let files = [
        (format!("{SESSION}.jsonl"), TALK.to_owned()),
        (format!("{SESSION}.done.json"), done.to_string()),
    ];
    for (name, holds) in &files {
        laid(&left.join(name), holds);
    }
    fs::remove_file(&leaving.presence).expect("its presence goes");
    writeln!(leaving.told, "leave").expect("it is told to end");
    files
}

/// Skiff gives tern the quest for the carry and asks the start;
/// tern's end lets it on skiff's own word and marks that it did;
/// and tern's node starts the arrival as an agent's: the carry's
/// own script, which asks `pi-carry` and then runs `pi` on the
/// session. Answers that `pi`'s process and the fence it runs in.
fn lands(linked: &Linked) -> (u32, String) {
    let (skiff, tern, here) = (&linked.skiff, &linked.tern, linked.here.as_str());
    let given = format!("{QUEST} given to {TERN}, a worker as this machine is, to write");
    linked.holds(
        skiff.log.says(&given),
        "skiff gives tern the quest to write",
    );
    let on_its_word = tern.home.join("s/mycelium/siblings").join(here).join(QUEST);
    linked.reads(&tern.home, &on_its_word.join("on-its-word"));
    let arrived = linked.reads(&tern.home, &tern.home.join("arrived"));
    let arrived: Vec<&str> = arrived.lines().collect();
    let let_on = fs::read_to_string(tern.home.join("link.log")).unwrap_or_default();
    let words = format!(
        "ask the arrival of {SESSION} in {QUEST}, its session's own, which it says {ADDRESS} \
         ordered, on {here}'s own word, the machine that made this one having said nothing"
    );
    linked.holds(
        let_on.contains(&words),
        "tern's end says on whose word it let it",
    );
    let [pid, quest, fence, folder, flag, session, ends, prompt] = arrived.as_slice() else {
        panic!("pi is run on the session with its first words: {arrived:?}");
    };
    assert_eq!(
        (*quest, *flag, *session, *ends),
        (QUEST, "--session", SESSION, "--"),
        "the session is taken up with its quest named: {arrived:?}"
    );
    assert_eq!(
        Path::new(folder),
        tern.home.join("arrives-in"),
        "in the folder `pi-carry where` said"
    );
    // It ran in the agent fence on skiff, and lands strict: what a
    // landing machine of one account does with a start relayed to
    // it, as only a node whose sessions run as another account
    // keeps such a start's agent fence.
    assert_eq!(
        *fence, "strict",
        "strict on a machine of one account: {arrived:?}"
    );
    // For one of two causes and no other. Where nothing bars tern's
    // node, it took the asker for its link's end, so it weighed the
    // fence the start declared. Where the node itself runs barred
    // from gaining privileges, as a build's sandbox bars all it
    // runs, it can't tell a link's end from a fenced process and
    // says so. Whatever runs this program is the cause of neither.
    let strict = |cause: &str| {
        format!("which isn't kept, as {cause}, so it is taken as a strictly fenced agent's")
    };
    let weighed = strict("this machine's agent fence may open something of the person's");
    let barred = strict(
        "its asker isn't a link's end, since it is barred from gaining privileges, as this node \
         is too",
    );
    linked.holds(
        tern.log.says_one_of(&[weighed.as_str(), barred.as_str()]),
        "tern's node says why the arrival's fence is strict, by a cause of its own machine",
    );
    assert!(
        prompt.starts_with("[Automated message, no human input: pi-carry carried this session")
            && prompt.contains(here),
        "told first to carry on, and where it came from: {prompt}"
    );
    let asked = fs::read_to_string(tern.home.join("pi-carry.asked")).unwrap_or_default();
    let named = format!("{QUEST} --from {here} --session {SESSION}");
    assert_eq!(
        asked.lines().collect::<Vec<_>>(),
        [
            format!("arrive {named} --by={ADDRESS} --why={WHY}"),
            format!("where {named}"),
            format!("fence {named}"),
        ],
        "pi-carry is asked for the handover as the session's own carry, then where and how"
    );
    let book = linked.reads(&tern.home, &tern.home.join("s/mycelium/starts.jsonl"));
    let start = line(&book, false);
    assert_eq!(
        (&start["arrives"], &start["relayed_from"]),
        (&json!(true), &json!(here)),
        "tern books the start as an arrival skiff relayed: {start}"
    );
    (pid.parse().expect("its process"), (*fence).to_owned())
}

#[test]
fn a_session_carries_itself_to_the_worker_beside_and_runs_there_while_no_maker_runs() {
    let Some(within) = std::env::var_os(WITHIN).map(PathBuf::from) else {
        return runs_within(
            "a_session_carries_itself_to_the_worker_beside_and_runs_there_while_no_maker_runs",
        );
    };
    let linked = Linked::under(&within);
    let (skiff, tern, here) = (&linked.skiff, &linked.tern, linked.here.as_str());
    let arriving = Arriving::on(tern);
    let mut leaving = Leaving::on(skiff);
    asks_its_carry(&linked, &mut leaving);
    let left = leaves(&linked, leaving);
    let (pid, fence) = lands(&linked);

    // The handover the session left is tern's, the same bytes.
    let taken = tern.handover(here);
    for (name, holds) in &left {
        let crossed = linked.reads(&tern.home, &taken.join(name));
        assert_eq!(&crossed, holds, "its {name} crossed whole");
    }

    // It runs there: its harness on tern says so, and skiff's node,
    // which waits for that, reads it over the link.
    tern.presents(pid, &fence);
    let runs = format!("1 session running on {TERN}");
    linked.holds(
        skiff.log.says(&runs),
        "skiff reads the session as running on tern",
    );

    // The quest's record crosses on that same word, at a look of
    // the two's link after the arrival was let.
    let record = tern
        .harness("d", "quest-workflow")
        .join("quests")
        .join(QUEST);
    for (name, written) in [("README.md", README), (NOTES, FOUND)] {
        let crossed = linked.reads(&tern.home, &record.join(name));
        assert_eq!(crossed, written, "the quest's {name} crossed whole");
    }
    drop(arriving);
}
