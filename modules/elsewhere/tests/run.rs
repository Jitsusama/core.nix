//! elsewhere run, against a stand-in realm: mycelium's placement is a
//! file, the far machine is a folder with a home of its own, and mycelium's
//! run carries the quest's handover there, runs the command in it and
//! carries the handover back, as a shared quest would cross. A test sees
//! where a job ran, what it said, what came back and how it ended, with no
//! second machine. ssh and rsync are on the path only to say they were
//! called, since a job travels by mycelium alone.
//!
//! Long because every test runs elsewhere over the one stand-in realm
//! these helpers make, and each file under tests/ is a crate of its own,
//! so a second file would carry the realm again, or a shared module
//! warned of in each crate that leaves a part of it unused.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};

/// The quest whose handover carries a job in every test but one.
const QUEST: &str = "QEST-20261115-ABC123";

/// The quests' scratch under a home, where the harness keeps it.
const SCRATCHES: &str = ".cache/pi/agentic-harness.pi/quest-workspace";

/// mycelium: `place` answers `placed.json`; `share` is taken, unless the
/// realm holds `unshared`; `run` on a
/// machine named `gone` never runs, and otherwise the handover crosses to
/// the far home, the command runs there through a login shell that says
/// something of its own first, and the handover crosses back. Each
/// crossing keeps home what a shared quest does: anything hidden and any
/// folder a build fills. The run stands as a strict fence does: it starts
/// in the `--folder` named, at its place under the far home, refuses to
/// start in the home itself, and can write nothing in the far home outside
/// that folder, and ends 99 if it finds it can, as under root, so under a
/// fence that stopped holding no job runs far, and every test that looks
/// for a far run fails. Every ask is kept in
/// `asked`, a line each.
const MYCELIUM: &str = r#"#!/bin/sh
echo "$@" >> "$REALM/asked"
case "$1" in
  place) cat "$REALM/placed.json"; exit 0 ;;
  share) [ ! -e "$REALM/unshared" ]; exit ;;
  run) ;;
  *) exit 64 ;;
esac
case " $* " in *" machine=gone "*) echo "no link reaches gone" >&2; exit 255 ;; esac
folder=
while [ "$1" != -- ]; do
  [ "$1" = --folder ] && folder=$2
  shift
done
shift
case $folder in
  "$HOME"/?*) ;;
  *) echo "pi-fence: won't let commands write the home, so no command runs" >&2; exit 126 ;;
esac
here="$HOME/$SCRATCHES" far="$REALM/far/$SCRATCHES"
cross() {
  carried=$(mktemp -d "$REALM/carried.XXXXXX") || exit 70
  cp -R "$1/." "$carried/"
  find "$carried" -mindepth 1 \( -name '.*' -o -name target -o -name node_modules \) \
    -prune -exec rm -rf {} +
  mkdir -p "$2" && cp -R "$carried/." "$2/" && rm -rf "$carried"
}
cross "$here" "$far"
echo "a login shell's welcome"
start="$REALM/far/${folder#"$HOME"/}"
chmod -R a-w "$REALM/far" && chmod -R u+w "$start"
if touch "$REALM/far/.fenced" 2>/dev/null; then
  chmod -R u+w "$REALM/far"
  echo "the stand-in fence doesn't hold, as under root" >&2; exit 99
fi
(cd "$start" && HOME="$REALM/far" "$@")
code=$?
chmod -R u+w "$REALM/far"
cross "$far" "$here"
exit $code
"#;

/// ssh or rsync: says it was called, which no test wants.
const NEVER: &str = "#!/bin/sh\necho \"$0 $*\" >> \"$REALM/never\"\nexit 1\n";

/// A stand-in realm of the test's own: this machine and a far one, with
/// mycelium placing work on the far one or here.
struct Realm {
    root: PathBuf,
}

impl Realm {
    fn new(placed_far: bool) -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let root = std::env::temp_dir().join(format!(
            "elsewhere-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&root);
        for folder in ["far", "home/work/spec", "config/elsewhere", "bin"] {
            fs::create_dir_all(root.join(folder)).unwrap();
        }
        let realm = Realm { root };
        realm.program("mycelium", MYCELIUM);
        realm.program("ssh", NEVER);
        realm.program("rsync", NEVER);
        let machine = if placed_far { "far".to_owned() } else { here() };
        fs::write(
            realm.root.join("placed.json"),
            format!(
                r#"{{"Ok":{{"Placement":{{"placed":{{"machine":"{machine}","passed":[]}}}}}}}}"#
            ),
        )
        .unwrap();
        realm.settings("far");
        realm.git(&["init", "--quiet"]);
        realm
    }

    fn program(&self, name: &str, text: &str) {
        let path = self.root.join("bin").join(name);
        fs::write(&path, text).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// Settings sending to `machine`, opting in `sh` as the kind `check`.
    fn settings(&self, machine: &str) {
        self.bringing(machine, &["out"]);
    }

    /// Settings as `settings` writes them, with `check` bringing back
    /// `brings_back`.
    fn bringing(&self, machine: &str, brings_back: &[&str]) {
        let settings = serde_json::json!({
            "machines": [machine],
            "scratch": ".elsewhere-runs",
            "mycelium": self.root.join("bin/mycelium"),
            "ledgers": self.root.join("ledgers"),
            "kinds": {"check": {
                "description": "a stand-in check",
                "programs": ["sh"],
                "setup": "FROM_SETUP=set; export FROM_SETUP",
                "excludes": ["build"],
                "brings_back": brings_back,
                "needs": ["reach=home"],
                "lasts": "5m",
            }},
        });
        fs::write(
            self.root.join("config/elsewhere/settings.json"),
            settings.to_string(),
        )
        .unwrap();
    }

    fn folder(&self) -> PathBuf {
        self.root.join("home/work/spec")
    }

    /// Writes `text` to `path` in the job's folder, and tracks it.
    fn tracked(&self, path: &str, text: &str) {
        self.untracked(path, text);
        self.git(&["add", "--force", path]);
    }

    fn untracked(&self, path: &str, text: &str) {
        let file = self.folder().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    fn git(&self, words: &[&str]) {
        let status = Command::new("git")
            .args(words)
            .current_dir(self.folder())
            .status()
            .unwrap();
        assert!(status.success(), "git {words:?} failed");
    }

    fn run(&self, words: &[&str]) -> Output {
        self.run_in(words, Some(QUEST))
    }

    fn run_in(&self, words: &[&str], quest: Option<&str>) -> Output {
        self.command(words, quest).output().unwrap()
    }

    /// elsewhere asked `words` in the job's folder, under `quest`, for a
    /// test to change what else it's started with.
    fn command(&self, words: &[&str], quest: Option<&str>) -> Command {
        let mut command = self.starting(env!("CARGO_BIN_EXE_elsewhere"), quest);
        command.args(words);
        command
    }

    /// `program` in the job's folder, under `quest`, with what elsewhere
    /// is started with, for a test that reaches elsewhere through it.
    fn starting(&self, program: &str, quest: Option<&str>) -> Command {
        let path = format!(
            "{}:{}",
            self.root.join("bin").display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let mut command = Command::new(program);
        command
            .env("REALM", &self.root)
            .env("SCRATCHES", SCRATCHES)
            .env("HOME", self.root.join("home"))
            .env("XDG_CONFIG_HOME", self.root.join("config"))
            .env_remove("XDG_CACHE_HOME")
            .env_remove("PI_QUEST")
            .env("PATH", path)
            .current_dir(self.folder());
        if let Some(quest) = quest {
            command.env("PI_QUEST", quest);
        }
        command
    }

    /// Runs the shell line `job` as a `check`, with `options`.
    fn check(&self, options: &[&str], job: &str) -> Output {
        let mut words = vec!["run", "check"];
        words.extend_from_slice(options);
        words.extend_from_slice(&["--", "/bin/sh", "-c", job]);
        self.run(&words)
    }

    fn asked(&self) -> String {
        fs::read_to_string(self.root.join("asked")).unwrap_or_default()
    }

    /// What ssh and rsync were called for, which should be nothing.
    fn never(&self) -> String {
        fs::read_to_string(self.root.join("never")).unwrap_or_default()
    }

    /// The quest's handover here, which a job leaves as it found it.
    fn handover(&self) -> PathBuf {
        self.root
            .join("home")
            .join(SCRATCHES)
            .join(QUEST)
            .join("handover/elsewhere")
    }
}

impl Drop for Realm {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// This machine's name as elsewhere reads it.
fn here() -> String {
    let output = Command::new("uname").arg("-n").output().unwrap();
    let name = String::from_utf8_lossy(&output.stdout);
    name.trim().split('.').next().unwrap_or_default().to_owned()
}

fn said(output: &Output) -> (String, String) {
    (
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// Whether `folder` holds nothing, or isn't there.
fn emptied(folder: &Path) -> bool {
    fs::read_dir(folder).map_or(true, |mut entries| entries.next().is_none())
}

#[test]
fn a_job_placed_far_runs_there_by_mycelium_and_brings_back_its_output() {
    let realm = Realm::new(true);
    realm.tracked("Spec.tla", "spec\n");
    let output = realm.check(
        &[],
        "pwd; cat Spec.tla; echo \"$FROM_SETUP\"; mkdir out; echo 7 > out/n",
    );
    let (out, err) = said(&output);
    assert!(output.status.success(), "the far job failed: {err}");
    let far = realm
        .root
        .join("far")
        .join(SCRATCHES)
        .join(QUEST)
        .join(".elsewhere-runs");
    assert!(
        out.lines()
            .next()
            .is_some_and(|ran_in| Path::new(ran_in).starts_with(&far)),
        "the job didn't run in a copy within the quest's far scratch: {out}"
    );
    assert!(
        out.contains("spec\nset\n"),
        "the job didn't see its tree or its setup: {out}"
    );
    assert!(
        !out.contains("welcome") && err.contains("welcome"),
        "what the far shell said of its own wasn't kept off the job's output: {out}"
    );
    assert!(
        err.contains("check runs on far"),
        "it didn't say where the job ran: {err}"
    );
    let asked = realm.asked();
    assert!(
        asked.contains("place --need reach=home --lasts 5m\n"),
        "mycelium wasn't asked to place the kind as it says it needs: {asked}"
    );
    assert!(
        asked.contains(&format!("share {QUEST}"))
            && asked.contains("run --need machine=far --folder ")
            && asked.contains(&format!("/{SCRATCHES}/{QUEST} -- ")),
        "the job didn't go by the quest's handover and mycelium's run: {asked}"
    );
    assert!(
        asked.contains(&format!("share {QUEST} --to far --wait --within 120\n")),
        "the share wasn't waited for at the far machine as long as its files take: {asked}"
    );
    assert_eq!(realm.never(), "", "ssh or rsync was called");
    assert_eq!(
        fs::read_to_string(realm.folder().join("out/n"))
            .ok()
            .as_deref(),
        Some("7\n"),
        "what the kind brings back didn't come back"
    );
    assert!(
        emptied(&far) && emptied(&realm.handover()),
        "the far copy or the handover was left behind"
    );
}

#[test]
fn a_job_s_quest_held_far_already_asks_to_go_there() {
    let realm = Realm::new(true);
    fs::create_dir_all(realm.root.join("ledgers")).unwrap();
    fs::write(
        realm.root.join("ledgers").join(format!("{QUEST}.json")),
        r#"{"files": {"a": {}}, "theirs": {"far": {"a": {}}, "stranger": {"a": {}}}}"#,
    )
    .unwrap();
    let output = realm.run(&["where", "check"]);
    assert!(output.status.success(), "where failed: {:?}", said(&output));
    // Asked with no quest, as by whoever asks for a session's command
    // from outside its shell, where still says where the kind is placed.
    let output = realm.run_in(&["where", "check", "--json"], None);
    let (out, err) = said(&output);
    let place: serde_json::Value = serde_json::from_str(&out).expect(&err);
    assert!(
        place["machine"] == "far" && place["here"] == false && place["because"] == "placed",
        "where, asked with no quest, didn't say where the kind is placed: {out}"
    );
    assert_eq!(
        realm.asked(),
        "place --need reach=home --prefer machine=far --lasts 5m\n\
         place --need reach=home --lasts 5m\n",
        "a quest held far wasn't preferred there alone, or one with no quest was"
    );
}

#[test]
fn the_far_line_is_told_the_bytes_the_job_s_archives_take() {
    let realm = Realm::new(true);
    realm.tracked("Spec.tla", &"s".repeat(300_000));
    let output = realm.check(&[], "true");
    assert!(
        output.status.success(),
        "the far job failed: {:?}",
        said(&output)
    );
    // One ustar archive: its header, the file padded to its blocks, and
    // the two blocks that close it. A far line told any other size, none
    // at all among them, would end a slow crossing at the wrong second.
    let archived = 512 + 300_000_u64.div_ceil(512) * 512 + 1024;
    let asked = realm.asked();
    assert!(
        asked.contains(&format!("\nbytes={archived}\n")),
        "the far line wasn't told the {archived} bytes its archives take: {asked}"
    );
}

#[test]
fn a_job_clears_what_runs_here_left_but_never_a_folder_a_run_holds() {
    let realm = Realm::new(true);
    realm.tracked("Spec.tla", "spec\n");
    let handover = realm.handover();
    let left = handover.join("1-1");
    fs::create_dir_all(left.join("tree")).unwrap();
    fs::write(left.join("tree/Spec.tla"), "spec\n").unwrap();
    fs::write(left.join(".elsewhere-owner"), format!("{}\t1\n", here())).unwrap();
    let running = handover.join("2-2");
    fs::create_dir_all(&running).unwrap();
    let owner = running.join(".elsewhere-owner");
    fs::write(&owner, format!("{}\t2\n", here())).unwrap();
    let held = fs::File::open(&owner).unwrap();
    held.lock().unwrap();
    let output = realm.check(&[], "cat Spec.tla");
    let (out, err) = said(&output);
    assert!(output.status.success(), "the far job failed: {err}");
    assert_eq!(out, "spec\n", "the job didn't see its tree");
    let far_handover = realm
        .root
        .join("far")
        .join(SCRATCHES)
        .join(QUEST)
        .join("handover/elsewhere");
    assert!(
        !far_handover.join("1-1").exists(),
        "the folder a killed run left was carried again"
    );
    assert!(
        !left.exists(),
        "the folder a killed run left wasn't cleared"
    );
    assert!(running.exists(), "a folder a run still holds was cleared");
    assert!(
        owner.exists(),
        "a crossing took away the owner file a run holds"
    );
    assert!(
        err.contains(&format!(
            "cleared 1 spent job folder from {QUEST}'s handover"
        )),
        "it didn't say what it cleared: {err}"
    );
}

#[test]
fn nothing_travels_but_the_job_s_tracked_files() {
    let realm = Realm::new(true);
    realm.tracked("Spec.tla", "spec\n");
    realm.tracked(".env", "TOKEN=1\n");
    realm.tracked("cert.pem", "pem\n");
    realm.tracked("build/big", "built\n");
    realm.untracked("id.key", "key\n");
    realm.untracked("notes.txt", "mine\n");
    let output = realm.check(
        &[],
        "find \"$HOME\" -type f \\( -name .env -o -name cert.pem -o -name big \
         -o -name id.key -o -name notes.txt \\); ls",
    );
    let (out, err) = said(&output);
    assert!(output.status.success(), "the far job failed: {err}");
    assert_eq!(
        out.trim(),
        "Spec.tla",
        "something but the tracked work reached the far machine: {out}"
    );
}

#[test]
fn a_tracked_file_under_a_folder_now_a_link_stays_home() {
    let realm = Realm::new(true);
    realm.tracked("Spec.tla", "spec\n");
    realm.tracked("lib/x.ts", "source\n");
    let outside = realm.root.join("outside");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("x.ts"), "secret\n").unwrap();
    fs::remove_dir_all(realm.folder().join("lib")).unwrap();
    std::os::unix::fs::symlink(&outside, realm.folder().join("lib")).unwrap();
    let output = realm.check(&[], "find . -name x.ts; ls");
    let (out, err) = said(&output);
    assert!(output.status.success(), "the far job failed: {err}");
    assert_eq!(
        out.trim(),
        "Spec.tla",
        "a file was read through a folder now a link: {out}"
    );
}

#[test]
fn tracked_files_in_folders_a_build_would_fill_still_travel() {
    let realm = Realm::new(true);
    realm.tracked("lib/target/x.ts", "source\n");
    realm.tracked("lib/target/y.ts", "more\n");
    realm.tracked("web/node_modules/a.js", "vendored\n");
    realm.tracked("a b/c d.txt", "spaced\n");
    realm.untracked("bin/go", "#!/bin/sh\necho went\n");
    fs::set_permissions(
        realm.folder().join("bin/go"),
        fs::Permissions::from_mode(0o755),
    )
    .unwrap();
    realm.git(&["add", "bin/go"]);
    let output = realm.check(
        &[],
        "cat lib/target/x.ts lib/target/y.ts web/node_modules/a.js 'a b/c d.txt'; bin/go; \
         mkdir -p out/target; echo 9 > out/target/n",
    );
    let (out, err) = said(&output);
    assert!(output.status.success(), "the far job failed: {err}");
    assert!(
        err.contains("check runs on far") && !err.contains("runs here"),
        "the job didn't run far: {err}"
    );
    assert_eq!(
        out, "source\nmore\nvendored\nspaced\nwent\n",
        "tracked files under a build's folder, with spaces or runnable, didn't reach the job whole"
    );
    assert_eq!(
        fs::read_to_string(realm.folder().join("out/target/n"))
            .ok()
            .as_deref(),
        Some("9\n"),
        "what the kind brings back under a build's folder didn't come back"
    );
}

#[test]
fn a_far_job_s_failure_is_its_own_code() {
    let realm = Realm::new(true);
    let output = realm.check(&[], "echo broke >&2; exit 3");
    let (_, err) = said(&output);
    assert_eq!(
        output.status.code(),
        Some(3),
        "the far job's code wasn't passed through: {err}"
    );
    assert!(
        err.contains("broke"),
        "the far job's stderr was lost: {err}"
    );
    let ran_255 = realm.check(&[], "echo ran; exit 255");
    let (out, err) = said(&ran_255);
    assert_eq!(
        (ran_255.status.code(), out.as_str()),
        (Some(255), "ran\n"),
        "a far job ending 255 was taken for one that never ran: {err}"
    );
}

#[test]
fn a_job_placed_here_runs_here() {
    let realm = Realm::new(false);
    let output = realm.check(&[], "pwd");
    let (out, err) = said(&output);
    assert!(output.status.success(), "the job here failed: {err}");
    assert_eq!(
        fs::canonicalize(out.trim()).ok(),
        fs::canonicalize(realm.folder()).ok(),
        "a job placed here was sent away: {err}"
    );
    assert!(
        err.contains("check runs here"),
        "it didn't say the job stayed: {err}"
    );
    assert!(
        !realm.asked().contains("run "),
        "it ran something far it didn't need: {}",
        realm.asked()
    );
    let told = realm.check(&["--there"], "pwd");
    assert!(
        said(&told)
            .0
            .contains(&format!("/far/{SCRATCHES}/{QUEST}/.elsewhere-runs/")),
        "--there didn't send the job away: {:?}",
        said(&told)
    );
}

#[test]
fn a_job_told_there_that_can_t_go_says_why_and_is_never_made_here() {
    let realm = Realm::new(true);
    realm.settings("gone");
    let output = realm.check(&["--there"], "pwd");
    let (out, err) = said(&output);
    assert_eq!(
        output.status.code(),
        Some(69),
        "a job --there couldn't send didn't end 69: {err}"
    );
    assert!(
        out.trim().is_empty() && !err.contains("runs here"),
        "a job --there couldn't send was made here: {out} {err}"
    );
    assert!(
        err.contains("couldn't be sent to gone") && err.contains("--here"),
        "it didn't say why the job couldn't go, or point at --here: {err}"
    );
    assert!(
        emptied(&realm.handover()),
        "the handover kept a job that never left"
    );
    // What another try meets again isn't the far side being away.
    let output = realm.run_in(
        &["run", "check", "--there", "--", "/bin/sh", "-c", "pwd"],
        None,
    );
    assert_eq!(
        output.status.code(),
        Some(78),
        "--there with no quest to carry it didn't end 78: {:?}",
        said(&output)
    );
    realm.settings("far");
    realm.tracked("named\twith a tab", "");
    let output = realm.check(&["--there"], "pwd");
    assert_eq!(
        output.status.code(),
        Some(77),
        "--there with a file it can't carry didn't end 77: {:?}",
        said(&output)
    );
}

#[test]
fn a_job_placed_far_that_never_got_there_says_why_and_is_never_made_here() {
    let realm = Realm::new(true);
    realm.settings("gone");
    fs::write(
        realm.root.join("placed.json"),
        r#"{"Ok":{"Placement":{"placed":{"machine":"gone","passed":[]}}}}"#,
    )
    .unwrap();
    let output = realm.check(&[], "pwd");
    let (out, err) = said(&output);
    assert_eq!(
        output.status.code(),
        Some(69),
        "a job placed far that never got there didn't end 69: {err}"
    );
    assert!(
        out.trim().is_empty() && !err.contains("runs here"),
        "a job placed far that never got there was made here: {out} {err}"
    );
    assert!(
        err.contains("couldn't be sent to gone") && err.contains("wasn't reached"),
        "it didn't say the far side was never reached: {err}"
    );
    assert!(err.contains("--here"), "it didn't point at --here: {err}");
    assert!(
        emptied(&realm.handover()),
        "the handover kept a job that never left"
    );
    // Asked for here, it is made here, whatever placed it.
    let asked_here = realm.check(&["--here"], "pwd");
    let (out, err) = said(&asked_here);
    assert!(
        asked_here.status.success() && out.trim().ends_with("/home/work/spec"),
        "--here didn't make it here in its own folder: {out} {err}"
    );
}

#[test]
fn a_job_placed_far_that_can_t_be_carried_says_why_and_is_never_made_here() {
    let realm = Realm::new(true);
    realm.tracked("named\twith a tab", "");
    let output = realm.check(&[], "pwd");
    let (out, err) = said(&output);
    assert_eq!(
        output.status.code(),
        Some(77),
        "a job placed far with a file it can't carry didn't end 77: {err}"
    );
    assert!(
        out.trim().is_empty() && !err.contains("runs here"),
        "a job placed far that couldn't be carried was made here: {out} {err}"
    );
    assert!(
        err.contains("couldn't be sent to far") && err.contains("--here"),
        "it didn't say the job couldn't go, or point at --here: {err}"
    );
    assert!(
        err.contains("holds a tab or a newline"),
        "it didn't say which file kept it from going: {err}"
    );
    assert!(
        !realm.asked().contains("run "),
        "a job that couldn't be carried ran far: {}",
        realm.asked()
    );
}

#[test]
fn a_job_placed_far_the_far_machine_can_t_take_says_why_and_is_never_made_here() {
    let realm = Realm::new(true);
    realm.tracked("Spec.tla", "spec\n");
    // A file where the far machine keeps its copies, so it can make none,
    // as on a full disk or in a scratch its fence won't let it write: what
    // kept 56 checks from going from 30 November to 2 December.
    let far = realm.root.join("far").join(SCRATCHES).join(QUEST);
    fs::create_dir_all(&far).unwrap();
    fs::write(far.join(".elsewhere-runs"), "").unwrap();
    let output = realm.check(&[], "pwd");
    let (out, err) = said(&output);
    assert_eq!(
        output.status.code(),
        Some(75),
        "a job placed far that it couldn't take didn't end 75: {err}"
    );
    assert!(
        out.trim().is_empty() && !err.contains("runs here"),
        "a job the far machine couldn't take was made here: {out} {err}"
    );
    assert!(
        err.contains("couldn't be sent to far")
            && err.contains("couldn't take its files")
            && err.contains("--here"),
        "it didn't say the far machine couldn't take it, or point at --here: {err}"
    );
    assert!(
        realm.asked().contains("\nrun "),
        "the far machine was never asked to run it: {}",
        realm.asked()
    );
    assert!(
        emptied(&realm.handover()),
        "the handover kept a job the far machine couldn't take"
    );
}

#[test]
fn a_job_placed_far_that_can_t_be_left_for_it_says_why_and_is_never_made_here() {
    let realm = Realm::new(true);
    realm.tracked("Spec.tla", "spec\n");
    // A file where the quest's handover goes, so nothing can be left in
    // it, now or on another try.
    let scratch = realm.root.join("home").join(SCRATCHES).join(QUEST);
    fs::create_dir_all(&scratch).unwrap();
    fs::write(scratch.join("handover"), "").unwrap();
    let output = realm.check(&[], "pwd");
    let (out, err) = said(&output);
    assert_eq!(
        output.status.code(),
        Some(77),
        "a job that couldn't be left in the handover, as it couldn't on another try, didn't \
         end 77: 1 is the job's own failure, and 75 asks for the try: {err}"
    );
    assert!(
        out.trim().is_empty() && !err.contains("runs here"),
        "a job that couldn't be left in the handover was made here: {out} {err}"
    );
    assert!(
        err.contains("couldn't be sent to far")
            && err.contains("couldn't be left in the quest's handover")
            && err.contains("--here"),
        "it didn't say the job couldn't be left for the far machine, or point at --here: {err}"
    );
    assert!(
        !realm.asked().contains("run "),
        "a job that couldn't be left in the handover ran far: {}",
        realm.asked()
    );
}

#[test]
fn a_job_placed_far_from_a_folder_since_removed_is_refused_and_not_as_its_own_failure() {
    let realm = Realm::new(true);
    // Started in a folder removed under it, as a worktree cleaned up
    // while its command waited is.
    let output = realm
        .starting("/bin/sh", Some(QUEST))
        .args([
            "-c",
            "mkdir removed && cd removed && rmdir ../removed && exec \"$0\" \"$@\"",
            env!("CARGO_BIN_EXE_elsewhere"),
            "run",
            "check",
            "--",
            "/bin/sh",
            "-c",
            "echo made",
        ])
        .output()
        .unwrap();
    let (out, err) = said(&output);
    assert_eq!(
        output.status.code(),
        Some(77),
        "a job placed far from a folder that's gone didn't end 77, and 1 is the job's own \
         failure: {err}"
    );
    assert!(
        out.trim().is_empty() && !err.contains("runs here"),
        "a job placed far from a folder that's gone was made here: {out} {err}"
    );
    assert!(
        err.contains("couldn't be sent to far")
            && err.contains("the folder it was started in is gone"),
        "it didn't say plainly that the job's folder is gone: {err}"
    );
    assert!(
        !err.contains("--here"),
        "it pointed at --here, which would start the job in the same missing folder: {err}"
    );
}

#[test]
fn a_job_placed_far_with_no_cache_to_leave_it_in_is_refused_and_never_made_here() {
    let realm = Realm::new(true);
    realm.tracked("Spec.tla", "spec\n");
    let output = realm
        .command(&["run", "check", "--", "/bin/sh", "-c", "pwd"], Some(QUEST))
        .env("HOME", "home")
        .output()
        .unwrap();
    let (out, err) = said(&output);
    assert_eq!(
        output.status.code(),
        Some(78),
        "a job placed far with no cache here didn't end 78: {err}"
    );
    assert!(
        out.trim().is_empty() && !err.contains("runs here"),
        "a job placed far with no cache here was made here: {out} {err}"
    );
    assert!(
        err.contains("couldn't be sent to far")
            && err.contains("neither XDG_CACHE_HOME nor HOME is absolute")
            && err.contains("--here"),
        "it didn't say no cache is here, or point at --here: {err}"
    );
}

#[test]
fn a_job_placed_far_whose_quest_mycelium_won_t_share_says_why_and_is_never_made_here() {
    let realm = Realm::new(true);
    realm.tracked("Spec.tla", "spec\n");
    fs::write(realm.root.join("unshared"), "").unwrap();
    let output = realm.check(&[], "pwd");
    let (out, err) = said(&output);
    assert_eq!(
        output.status.code(),
        Some(69),
        "a job whose quest mycelium wouldn't share didn't end 69: {err}"
    );
    assert!(
        out.trim().is_empty() && !err.contains("runs here"),
        "a job whose quest mycelium wouldn't share was made here: {out} {err}"
    );
    assert!(
        err.contains("couldn't be sent to far")
            && err.contains(&format!("mycelium couldn't share {QUEST}"))
            && err.contains("--here"),
        "it didn't say the quest wasn't shared, or point at --here: {err}"
    );
    assert!(
        !realm.asked().contains("run ") && emptied(&realm.handover()),
        "a job whose quest wasn't shared ran far, or was left in the handover: {}",
        realm.asked()
    );
}

#[test]
fn a_job_mycelium_can_t_place_runs_here_saying_so() {
    // Nothing was chosen for it, so it stays, as one placed here does:
    // what counted it sent on an earlier answer isn't known of here.
    let realm = Realm::new(true);
    fs::write(
        realm.root.join("placed.json"),
        r#"{"Err":"no node answers"}"#,
    )
    .unwrap();
    let output = realm.check(&[], "pwd");
    let (out, err) = said(&output);
    assert!(
        output.status.success() && out.trim().ends_with("/home/work/spec"),
        "a job mycelium couldn't place wasn't made here: {out} {err}"
    );
    assert!(
        err.contains("check runs here: mycelium couldn't say") && err.contains("no node answers"),
        "it didn't say mycelium couldn't place it: {err}"
    );
}

#[test]
fn a_job_placed_on_a_machine_it_may_not_send_to_runs_here_saying_so() {
    let realm = Realm::new(true);
    fs::write(
        realm.root.join("placed.json"),
        r#"{"Ok":{"Placement":{"placed":{"machine":"stranger","passed":[]}}}}"#,
    )
    .unwrap();
    // Where says here for it, so whoever asks first gives it its turn here.
    let (out, err) = said(&realm.run(&["where", "check", "--json"]));
    let place: serde_json::Value = serde_json::from_str(&out).expect(&err);
    assert!(
        place["machine"].is_null() && place["here"] == true && place["because"] == "not-allowed",
        "where didn't say a job placed where it may not go stays: {out}"
    );
    let output = realm.check(&[], "pwd");
    let (out, err) = said(&output);
    assert!(
        output.status.success() && out.trim().ends_with("/home/work/spec"),
        "a job placed where it may not be sent wasn't made here: {out} {err}"
    );
    assert!(
        err.contains("check runs here") && err.contains("stranger, which it may not send to"),
        "it didn't say why the job stayed: {err}"
    );
    assert!(
        !realm.asked().contains("run "),
        "a job was sent to a machine it may not send to: {}",
        realm.asked()
    );
}

#[test]
fn a_job_with_no_quest_to_carry_it_runs_here() {
    let realm = Realm::new(true);
    let output = realm.run_in(&["run", "check", "--", "/bin/sh", "-c", "pwd"], None);
    let (out, err) = said(&output);
    assert!(output.status.success(), "the job didn't run here: {err}");
    assert_eq!(
        fs::canonicalize(out.trim()).ok(),
        fs::canonicalize(realm.folder()).ok(),
        "a job with no quest was sent away: {err}"
    );
    assert!(
        err.contains("check runs here") && err.contains("quest"),
        "it didn't say the job stayed for want of a quest: {err}"
    );
    // A quest named as nothing is none.
    let output = realm.run_in(&["run", "check", "--", "/bin/sh", "-c", "pwd"], Some(""));
    let (out, err) = said(&output);
    assert!(
        output.status.success() && out.trim().ends_with("/home/work/spec"),
        "a job whose quest is named as nothing wasn't made here: {out} {err}"
    );
    // Whoever lets a sent job start out of turn counts none sent with no
    // quest, so no placement is asked for only to be turned down.
    assert_eq!(
        realm.asked(),
        "",
        "a job with no quest to carry it asked mycelium for something"
    );
}

#[test]
fn a_job_whose_quest_is_no_quest_s_id_is_refused_once_placed_far() {
    // Named a quest, a job counts as sent to whoever asked where first,
    // so one whose quest could carry nothing isn't made here instead.
    for quest in ["../QEST-1", "a quest"] {
        // Placed here, it stays, as any job is: nothing sent it away.
        let realm = Realm::new(false);
        let output = realm.run_in(&["run", "check", "--", "/bin/sh", "-c", "pwd"], Some(quest));
        let (out, err) = said(&output);
        assert!(
            output.status.success() && out.trim().ends_with("/home/work/spec"),
            "a job under {quest:?} placed here wasn't made here: {out} {err}"
        );
        let realm = Realm::new(true);
        let output = realm.run_in(&["run", "check", "--", "/bin/sh", "-c", "pwd"], Some(quest));
        let (out, err) = said(&output);
        assert_eq!(
            output.status.code(),
            Some(78),
            "a job under {quest:?} placed far didn't end 78: {err}"
        );
        assert!(
            out.trim().is_empty() && !err.contains("runs here"),
            "a job under {quest:?} placed far was made here: {out} {err}"
        );
        assert!(
            err.contains("couldn't be sent to far")
                && err.contains("PI_QUEST")
                && err.contains("--here"),
            "it didn't say PI_QUEST names no quest, or point at --here: {err}"
        );
        assert!(
            !realm.asked().contains("run ") && !realm.asked().contains("share "),
            "a job under {quest:?} was shared or run far: {}",
            realm.asked()
        );
    }
}

#[test]
fn a_job_its_kind_doesnt_allow_is_refused_before_anything_runs() {
    let realm = Realm::new(true);
    let output = realm.run(&["run", "check", "--", "rm", "-rf", "x"]);
    assert_eq!(
        output.status.code(),
        Some(77),
        "a program not opted in wasn't refused"
    );
    // With no quest named a job is made here unasked, and still only a
    // program its kind may start.
    let output = realm.run_in(&["run", "check", "--", "rm", "-rf", "x"], None);
    assert_eq!(
        output.status.code(),
        Some(77),
        "a program not opted in wasn't refused with no quest named"
    );
    let output = realm.run(&["run", "nope", "--", "sh"]);
    let (_, err) = said(&output);
    assert_eq!(
        output.status.code(),
        Some(66),
        "an unknown kind didn't end 66: {err}"
    );
    assert!(
        err.contains("elsewhere kinds"),
        "it didn't point at the kinds: {err}"
    );
    assert_eq!(
        realm.asked(),
        "",
        "a refused job asked mycelium for something"
    );
}

#[test]
fn a_far_job_whose_output_can_t_land_fails_and_writes_nothing_outside() {
    for (job, ends) in [
        ("mkdir out; echo 7 > out/n", 77),
        ("mkdir out; echo 7 > out/n; exit 3", 3),
    ] {
        // A realm each, since the stand-in share never removes the far
        // copy of a handover the way a real one does.
        let realm = Realm::new(true);
        let outside = realm.root.join("outside");
        fs::create_dir_all(&outside).unwrap();
        std::os::unix::fs::symlink(&outside, realm.folder().join("out")).unwrap();
        let output = realm.check(&[], job);
        let (_, err) = said(&output);
        assert_eq!(
            output.status.code(),
            Some(ends),
            "a job whose output couldn't land didn't end {ends}: {err}"
        );
        assert!(
            err.contains("out/n would land through the link"),
            "it didn't say the output was refused for a link: {err}"
        );
        if ends == 77 {
            assert!(
                err.contains("was refused as it came home") && err.contains("--here"),
                "a passing job refused its output didn't say so, or point at --here: {err}"
            );
        }
        assert!(emptied(&outside), "what came back was written outside");
        assert!(
            emptied(&realm.handover()),
            "what couldn't land was left in the handover"
        );
    }
}

#[test]
fn a_far_job_whose_output_won_t_land_fails_saying_so() {
    let realm = Realm::new(true);
    // A folder where out/n would land, which no file replaces.
    fs::create_dir_all(realm.folder().join("out/n/kept")).unwrap();
    let output = realm.check(&[], "mkdir out; echo 7 > out/n");
    let (_, err) = said(&output);
    assert_eq!(
        output.status.code(),
        Some(77),
        "a job whose output didn't land didn't end 77: {err}"
    );
    for says in ["couldn't land here", "out/n didn't land", "--here"] {
        assert!(err.contains(says), "it didn't say {says}: {err}");
    }
}

#[test]
fn a_kind_bringing_back_what_can_t_come_home_runs_here_and_says_why() {
    let realm = Realm::new(true);
    realm.bringing("far", &["out/.cache"]);
    let here = realm.check(&["--here"], "pwd");
    assert!(
        here.status.success(),
        "a job run here was refused for what it would bring back: {:?}",
        said(&here)
    );
    let far = realm.check(&[], "pwd");
    let (_, err) = said(&far);
    assert!(
        far.status.success(),
        "a job bringing back a hidden path didn't run here: {err}"
    );
    assert!(
        err.contains("runs here") && err.contains("out/.cache"),
        "it didn't say it ran here for the path: {err}"
    );
    let (out, err) = said(&realm.run(&["where", "check", "--json"]));
    let place: serde_json::Value = serde_json::from_str(&out).expect(&err);
    assert!(
        place["machine"].is_null() && place["because"] == "cant-come-home",
        "where didn't say it stays because it can't come home: {out}"
    );
    // Told to send it, it isn't made here instead.
    let sent = realm.check(&["--there"], "pwd");
    let (_, err) = said(&sent);
    assert_eq!(
        sent.status.code(),
        Some(78),
        "--there with what can't come home didn't end 78: {err}"
    );
    assert!(
        err.contains("out/.cache") && err.contains("--here") && !err.contains("runs here"),
        "--there didn't say why it can't send, or ran it here: {err}"
    );
    assert!(
        !realm.asked().contains("run "),
        "a job that can't bring back ran far: {}",
        realm.asked()
    );
}

#[test]
fn a_command_asked_wrongly_says_what_it_takes() {
    let realm = Realm::new(true);
    for (words, says) in [
        (&["where"][..], "where takes one kind"),
        (&["kinds", "extra"][..], "kinds takes no more words"),
        (&["run", "check", "--her", "--", "sh"][..], "--here"),
        (&["run", "check", "--"][..], "no command after --"),
    ] {
        let output = realm.run(words);
        let (_, err) = said(&output);
        assert_eq!(
            output.status.code(),
            Some(64),
            "{words:?} didn't end 64: {err}"
        );
        assert!(err.contains(says), "{words:?} didn't say {says}: {err}");
    }
    let output = realm.run(&["kind", "--json"]);
    assert!(
        output.status.success(),
        "kind wasn't taken for kinds: {:?}",
        said(&output)
    );
}

#[test]
fn where_and_kinds_say_it_as_json() {
    let realm = Realm::new(true);
    let (out, err) = said(&realm.run(&["where", "check", "--json"]));
    let place: serde_json::Value = serde_json::from_str(&out).expect(&err);
    assert_eq!(
        place["machine"], "far",
        "where didn't name the far machine: {out}"
    );
    assert_eq!(place["because"], "placed", "where didn't say why: {out}");
    let (out, err) = said(&realm.run(&["kinds", "--json"]));
    let kinds: serde_json::Value = serde_json::from_str(&out).expect(&err);
    assert_eq!(
        kinds["kinds"][0]["programs"][0], "sh",
        "kinds didn't list the programs: {out}"
    );
}
