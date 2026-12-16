//! `nix-offload there` run as a caller runs it, with stand-ins for ssh and
//! nix on its PATH that record what they were given. `there` is run from
//! Linux, the lenders' and builders' side, where a Mac only asks a gate of
//! it, and its stand-ins read /proc and lean on Linux's tools, so these run
//! there alone.
#![cfg(target_os = "linux")]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How `there` asks Nix for a build, wherever it runs: with the hour of
/// silence after which Nix fails it (`there::SILENT_LONGEST`).
const BUILD: &str = "nix build --no-link --max-silent-time 3600";

/// Where a run says it wants `dir`'s lender to lend, as `there::wants_of`
/// says: beside the folder, by its name.
fn wants_of(dir: &Path) -> PathBuf {
    dir.with_file_name("offload-wants")
        .join(dir.file_name().expect("a lender's folder has a name"))
}

/// ssh as the builder answers: it writes its verbose log where `-E` says,
/// records every word it was given and its last two (the host and the
/// command) apart, each command after the last in `ssh-commands` and each
/// host after the last in `ssh-hosts`, and both on one line in `ssh-sent`,
/// written at once, for a run whose parts go at once, prints
/// what the `says` file beside it holds and, on stderr, what the
/// `complains` file holds, and exits as the `status` file beside it says.
/// Once a test writes `refuses-name-only`, a command asking `--name-only`
/// is refused with 64, as a changed-checks from before it was refuses it,
/// and once it writes `evaluates-for`, such a command takes that many
/// seconds, adding how many evaluate on its host at once to
/// `evaluating-at-once-<host>` as it starts.
/// A host an `unreached-<host>` file names is never reached, exiting 255,
/// and one a `busy-<host>` file names says it's busy, 76, to a run marked
/// to move on rather than wait.
/// A read of the builder's CPU pressure prints the `pressure-<host>` file
/// beside it, when there is one, and nothing else, and a dry run of a
/// build prints the `plans` file, when there is one, and nothing else.
/// What it's asked to fetch goes in the `fetched` file, and it says it
/// fetched each but those the `refuses-fetch` file names, a line each.
/// Asked for a base's kept checks, it prints the `kept-checks-<host>` file,
/// and for what its VM tests read, `kept-reads-<host>`, or ends 1 without
/// one, and given either to keep, it adds it to `took-kept-<host>`; none
/// of these counts as a run. Asked to list what it keeps, it prints the
/// `kept-listing-<host>` file, or ends 1 without one, counting no run.
const SSH: &str = r#"#!/bin/sh
here=$(dirname "$0")
# Asked whether ssh reaches a machine nearby whose address doesn't
# answer: only when the test says ssh's own entry does, and whom it was
# asked of is kept.
eval "last=\${$#}"
if [ "$last" = true ]; then
  eval "host=\${$(($# - 1))}"
  echo "$host" >> "$here/reach-was-asked"
  [ -e "$here/ssh-reaches" ]
  exit
fi
echo "$@" > "$here/ssh-options"
while [ "$#" -gt 2 ]; do
  if [ "$1" = -E ]; then log=$2; fi
  shift
done
# What changed-checks keeps of its runs there, the far-runs file: its
# length, then what follows a length, unless far-runs-unreadable says
# it can't be read. Asked around a run, so it's kept apart from it.
case "$2" in
  *changed-checks/runs.jsonl*)
    [ -f "$here/unreached-$1" ] && exit 255
    [ -f "$here/far-runs-unreadable" ] && exit 1
    case "$2" in
      *"wc -c"*) wc -c 2>/dev/null < "$here/far-runs" || echo 0 ;;
      *) [ -e "$here/far-runs" ] || exit 0
        from=${2##*tail -c +}; tail -c "+${from%% *}" "$here/far-runs" ;;
    esac
    exit 0 ;;
  # A base's kept checks, read from the builder a run went to and given
  # to the other. Asked after a run, so it's kept apart from it.
  *changed-checks/*.copying*)
    [ -f "$here/unreached-$1" ] && exit 255
    cat >> "$here/took-kept-$1"
    exit 0 ;;
  *"cat \""*/changed-checks/*.alone.reads.json\"*)
    [ -f "$here/unreached-$1" ] && exit 255
    [ -f "$here/kept-alone-$1" ] || exit 1
    cat "$here/kept-alone-$1"
    exit 0 ;;
  *"cat \""*/changed-checks/*.reads.json\"*)
    [ -f "$here/unreached-$1" ] && exit 255
    [ -f "$here/kept-reads-$1" ] || exit 1
    cat "$here/kept-reads-$1"
    exit 0 ;;
  *"cat \""*/changed-checks/*.json\"*)
    [ -f "$here/unreached-$1" ] && exit 255
    [ -f "$here/kept-checks-$1" ] || exit 1
    cat "$here/kept-checks-$1"
    exit 0 ;;
  # What changed-checks keeps there, listed before a run whose base
  # might not be, so it's kept apart from it.
  *"ls \""*/changed-checks\"*)
    [ -f "$here/unreached-$1" ] && exit 255
    [ -f "$here/kept-listing-$1" ] || exit 1
    cat "$here/kept-listing-$1"
    exit 0 ;;
  # Whether changed-checks keeps a base evaluated there: the base
  # kept-<host> names. Asked before a run, so it's kept apart from it.
  # How busy a Mac is, as load-<host> says, asked before its comparison.
  *"sysctl -n vm.loadavg hw.ncpu"*)
    [ -f "$here/unreached-$1" ] && exit 255
    cat "$here/load-$1" 2>/dev/null
    exit 0 ;;
  # How many builds a builder runs beside its max-jobs, as slots-<host>
  # says, asked before a whole run is sent there, and whom it was asked
  # of is kept. Every run's own command reads max-jobs too, to say when
  # it waits for room, so only the read's own echo is matched.
  *'echo "$running $(nix config show max-jobs'*)
    [ -f "$here/unreached-$1" ] && exit 255
    printf '%s\n' "$1" >> "$here/slots-asked"
    cat "$here/slots-$1" 2>/dev/null
    exit 0 ;;
  *"test -e \""*/changed-checks/*)
    [ -f "$here/unreached-$1" ] && exit 255
    printf '%s\n' "$1" >> "$here/asked-kept"
    [ -f "$here/kept-$1" ] || exit 1
    case "$2" in *"/$(cat "$here/kept-$1")-"*) exit 0 ;; esac
    exit 1 ;;
esac
printf '%s\n%s\n' "$1" "$2" > "$here/ssh-was-given"
# Each line is written whole, then appended in one write, since a
# run's parts call this at once and a line printed straight on took
# more than one, so two calls' commands landed on one line and a
# host's went missing.
whole() {
  printf '%s\n' "$2" > "$here/ssh-line-$$"
  cat "$here/ssh-line-$$" >> "$here/$1"
}
whole ssh-commands "$2"
whole ssh-hosts "$1"
whole ssh-sent "$1 $2"
rm -f "$here/ssh-line-$$"
[ -f "$here/unreached-$1" ] && exit 255
if [ -f "$here/busy-$1" ]; then
  case "$2" in *": NIX_OFFLOAD_MOVES=1; "*) exit 76 ;; esac
fi
case "$2" in
  *--name-only*) [ -f "$here/refuses-name-only" ] && exit 64
    [ -f "$here/evaluates-forever" ] && exec sleep 120
    if [ -f "$here/evaluates-for" ]; then
      mkdir -p "$here/evaluating-$1"
      : > "$here/evaluating-$1/$$"
      ls "$here/evaluating-$1" | wc -l >> "$here/evaluating-at-once-$1"
      sleep "$(cat "$here/evaluates-for")"
      rm -f "$here/evaluating-$1/$$"
    fi ;;
  */proc/pressure/cpu*) cat "$here/pressure-$1" 2>/dev/null; exit 0 ;;
  *--dry-run*) cat "$here/plans" 2>/dev/null; exit 0 ;;
  *"&& echo"*) cat > "$here/fetched"
    grep -vxF -f "$here/refuses-fetch" "$here/fetched" 2>/dev/null \
      || { [ -f "$here/refuses-fetch" ] || cat "$here/fetched"; }
    exit 0 ;;
esac
echo "${WORK_RUNS_ELSEWHERE:-}" > "$here/ssh-marked"
echo "Transferred: sent 3812, received 9 bytes, in 1.0 seconds" > "$log"
[ -f "$here/says" ] && cat "$here/says"
[ -f "$here/complains" ] && cat "$here/complains" >&2
case "$2" in
  *"nix build"*)
    if [ -f "$here/holds-$1" ]; then
      mkdir -p "$here/building-$1"
      : > "$here/building-$1/$$"
      ls "$here/building-$1" | wc -l >> "$here/at-once-$1"
      # Held while gated, so a build can't end before the runs after
      # it have come, however slowly a loaded machine starts them.
      while [ -f "$here/gated-$1" ]; do sleep 0.05; done
      sleep "$(cat "$here/holds-$1")"
      rm -f "$here/building-$1/$$"
    fi ;;
esac
# A run of changed-checks keeps a line of its own, while far-runs-grow says.
case "$2" in
  *changed-checks*) [ -f "$here/far-runs-grow" ] \
    && printf '{"at":%s}\n' "$$" >> "$here/far-runs" ;;
esac
# A host whose builds fail, as a Mac failing one of its checks does.
case "$2" in *"nix build"*) [ -f "$here/fails-on-$1" ] && exit 1 ;; esac
# A run that fails once, then ends as the status file says.
if [ -f "$here/fails-once" ]; then
  rm -f "$here/fails-once"
  exit 1
fi
exit "$(cat "$here/status")"
"#;

/// Write a script to run through `cp`, so no thread of this process ever
/// holds it open for writing: a test forking meanwhile would keep that
/// handle until its child execs, and a script run then is refused as busy
/// (ETXTBSY), which failed a run on 31 October.
fn executable(path: &Path, script: &str) {
    let draft = path.with_extension("draft");
    fs::write(&draft, script).unwrap();
    let copied = Command::new("cp").arg(&draft).arg(path).status().unwrap();
    assert!(copied.success(), "copying {}", path.display());
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

/// nix as it builds here: it records its arguments, each call's after the
/// last in `nix-calls`, and exits 0, or as the `nix-status` file beside it
/// says. While the `nix-fails` file counts above 0, a call fails with 1
/// and counts it down. `derivation show` prints the `derivations` file,
/// `path-info --json` the `held` file and `path-info --recursive` the
/// `closure` file, when there is one. Sending held outputs up takes as
/// many seconds as the `copy-takes` file says, when there is one, and a
/// send of the path the `slow-to-send` file names takes 30; a copy of the
/// derivations a builder lacks takes what `drv-copy-takes` says. A copy up
/// adds what `NIX_SSHOPTS` said to `nix-sshopts`, and while the
/// `loses-copy` file is there, the first loses its builder, saying what
/// the file holds or, where it's empty, what ssh says as its keepalives
/// give up, and takes the file away. Every copy, up or back, adds the
/// `SSH_ASKPASS` it was given in brackets (`unset` for none) and its
/// `SSH_ASKPASS_REQUIRE` to `nix-askpass`, which an ssh with no tty asks
/// through, and a copy back adds its `NIX_SSHOPTS` to `nix-back-sshopts`.
const NIX: &str = r#"#!/bin/sh
here=$(dirname "$0")
echo "$@" > "$here/nix-was-given"
echo "$@" >> "$here/nix-calls"
echo "${WORK_RUNS_ELSEWHERE:-}" > "$here/nix-marked"
case "$*" in
  "copy "*) echo "${SSH_ASKPASS+[}${SSH_ASKPASS-unset}${SSH_ASKPASS+]} ${SSH_ASKPASS_REQUIRE-}" \
    >> "$here/nix-askpass" ;;
esac
case "$*" in
  "copy "*"--from "*) echo "${NIX_SSHOPTS:-}" >> "$here/nix-back-sshopts" ;;
esac
case "$*" in
  "copy "*"--to "*)
    echo "${NIX_SSHOPTS:-}" >> "$here/nix-sshopts"
    if [ -f "$here/loses-copy" ]; then
      said=$(cat "$here/loses-copy")
      rm -f "$here/loses-copy"
      if [ -n "$said" ]; then
        echo "$said" >&2
      else
        echo "Timeout, server localhost not responding." >&2
        echo "error: Nix daemon disconnected unexpectedly (maybe it crashed?)" >&2
      fi
      exit 1
    fi ;;
esac
case "$*" in
  "copy --to "*--substitute-on-destination*)
    [ -e "$here/copy-takes" ] && exec sleep "$(cat "$here/copy-takes")"
    slow=$(cat "$here/slow-to-send" 2>/dev/null)
    case "$*" in *" $slow"*) [ -n "$slow" ] && exec sleep 30 ;; esac ;;
  "copy --no-recursive "*|"copy --derivation "*)
    [ -e "$here/drv-copy-takes" ] && exec sleep "$(cat "$here/drv-copy-takes")" ;;
esac
case "$*" in
  "build --no-link"*)
    busy=$(cat "$here/grows-busy" 2>/dev/null)
    if [ -n "$busy" ]; then
      echo 'some avg10=61.00 avg60=9.00 avg300=30.00 total=1' > "$busy"
      exec sleep 30
    fi ;;
esac
case "$1 $2" in
  "derivation show") cat "$here/derivations" 2>/dev/null ;;
  "path-info --json") cat "$here/held" 2>/dev/null ;;
  "path-info --recursive")
    [ -e "$here/no-closure" ] && exit 1
    cat "$here/closure" 2>/dev/null ;;
esac
fails=$(cat "$here/nix-fails" 2>/dev/null || echo 0)
if [ "$fails" -gt 0 ]; then
  echo $((fails - 1)) > "$here/nix-fails"
  exit 1
fi
exit "$(cat "$here/nix-status" 2>/dev/null || echo 0)"
"#;

/// A second lender's folder that holds nothing, so a run never finds a
/// second builder unless a test lends it one: the default,
/// /run/nix-offload-more, is this machine's own.
const NO_SECOND: &str = "/nonexistent/nix-offload-more";

/// And a second VM lender's, as /run/nix-offload-vm-more is this
/// machine's own.
const NO_SECOND_VM: &str = "/nonexistent/nix-offload-vm-more";

/// And the VM lenders' past the second, as /run/nix-offload-vm-3 to -30
/// are this machine's own: left to them, a run here split its VM tests
/// between the real ones from 6 November.
const NO_MORE_VMS: &str = "/nonexistent/nix-offload-vm-3";

/// And a keeper's unit, as this machine's own may run one.
const NO_KEEPER: &str = "/nonexistent/nix-offload-keep.socket";

const STORE: &str = "ssh-ng://nix-offload?ssh-key=/key&\
                     base64-ssh-public-host-key=c3NoLWVkMjU1MTkgQUFBQQ==\n";

fn stand_ins(folder: &Path, status: u8) {
    for (name, script) in [("ssh", SSH), ("nix", NIX)] {
        let path = folder.join(name);
        executable(&path, script);
    }
    fs::write(folder.join("status"), status.to_string()).unwrap();
}

/// `nix-offload there` among its stand-ins: the programs in `bin` first
/// on its path, `offload` as its lender's folder, `state` as its runtime,
/// state and config folders, and no second lender or VM lender, whatever
/// this machine's own hold, since a run no lent builder takes goes to one
/// that does. Nor does it keep its passes with this machine's keeper,
/// whose record gates read. A test adds its arguments, and whatever it
/// sets besides goes over what this sets.
fn there_command(bin: &Path, offload: &Path, state: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_nix-offload"));
    command
        .arg("there")
        .env(
            "PATH",
            format!("{}:{}", bin.display(), std::env::var("PATH").unwrap()),
        )
        .env("NIX_OFFLOAD_DIR", offload)
        .env("NIX_OFFLOAD_MORE_DIR", NO_SECOND)
        .env("NIX_OFFLOAD_KEEP_UNIT", NO_KEEPER)
        // No file of root's, so every builder is vouched for, as on a
        // machine without nix-offload-lines, wherever the tests run.
        .env("NIX_OFFLOAD_VOUCHED", state.join("no-lent"))
        // A Mac's room is read twice without the minute between.
        .env("NIX_OFFLOAD_MAC_SETTLE", "0")
        .envs(no_vm_builders(state))
        .env("XDG_RUNTIME_DIR", state)
        .env("XDG_STATE_HOME", state)
        .env("XDG_CONFIG_HOME", state)
        // Round -000016's B: a grant's key from the shell running the
        // tests never reaches one; a test that wants one gives its own.
        .env_remove("NIX_OFFLOAD_MAC_GRANT")
        // Nor does the folder a run on a machine that builds for itself
        // was handed, where every test's run would keep its files.
        .env_remove("NIX_OFFLOAD_CHECKOUTS")
        // Nor whether the run of the tests was itself told to wait its
        // turn, as one inside a gate is: a test that waits says so.
        .env_remove("NIX_OFFLOAD_WAITS_HERE");
    command
}

fn there(folder: &Path, offload: &Path) -> Output {
    there_with(folder, offload, &[])
}

/// `there` given `extra` arguments besides.
fn there_with(folder: &Path, offload: &Path, extra: &[&str]) -> Output {
    there_command(folder, offload, folder)
        .args(["-L", "github:o/r/abc", "checks.x.a", "--keep-going"])
        .args(extra)
        .output()
        .unwrap()
}

/// `there` given these arguments alone.
fn there_asked(folder: &Path, offload: &Path, arguments: &[&str]) -> Output {
    there_command(folder, offload, folder)
        .args(arguments)
        .output()
        .unwrap()
}

/// What ssh was told, `host\ncommand\n`, with the command as it was
/// before what makes it end with its caller, which every one is given.
fn given_to(folder: &Path) -> String {
    let given = fs::read_to_string(folder.join("ssh-was-given")).unwrap();
    let (host, command) = given.trim_end().split_once('\n').unwrap();
    format!("{host}\n{}\n", within_far(command))
}

/// A command sent far, without what makes it end with its caller, or
/// what a build or a run says of the machine it runs on.
fn within_far(command: &str) -> &str {
    command
        .split_once("trap 'exit 143' HUP TERM; ")
        .map_or_else(
            || panic!("it doesn't end with its caller: {command}"),
            |(_, rest)| {
                rest.strip_prefix("(echo \"nix-offload: running on $(uname -n)\" >&2); ")
                    .unwrap_or(rest)
            },
        )
}

fn journalled(folder: &Path) -> serde_json::Value {
    let journal = fs::read_to_string(folder.join("nix-offload/there.jsonl")).unwrap();
    serde_json::from_str(journal.lines().last().unwrap()).unwrap()
}

#[test]
fn a_check_passed_at_a_commit_isnt_built_again_wherever_it_would_go() {
    // Each builder lent starts with an empty store and passes nothing
    // back, so a check passed on one was built again on the next: 716 s,
    // then 790 s, for one at one commit on 3 November.
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    stand_ins(folder.path(), 0);
    let commit = "0123456789abcdef0123456789abcdef01234567";
    let flake = format!("github:o/r/{commit}");
    let sent = || {
        let given = folder.path().join("ssh-was-given");
        let sent = fs::read_to_string(&given)
            .ok()
            .map(|_| given_to(folder.path()));
        let _ = fs::remove_file(given);
        sent
    };

    let ran = there_asked(
        folder.path(),
        &offload,
        &[&flake, "checks.x.a", "checks.x.b"],
    );
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(sent().is_some(), "the first is built");

    let ran = there_asked(
        folder.path(),
        &offload,
        &[&flake, "checks.x.a", "checks.x.b"],
    );
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(sent(), None, "nothing is sent again");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("checks.x.a passed at 0123456789ab already, so it isn't built again"),
        "{said}"
    );
    let line = journalled(folder.path());
    assert_eq!(line["already"], true, "{line}");
    assert_eq!(line["on"], serde_json::Value::Null, "{line}");

    // Only what hasn't passed goes, and what fails is built again.
    fs::write(folder.path().join("status"), "1").unwrap();
    let ran = there_asked(
        folder.path(),
        &offload,
        &[&flake, "checks.x.a", "checks.x.c"],
    );
    assert_eq!(ran.status.code(), Some(1), "{ran:?}");
    assert_eq!(
        sent().as_deref(),
        Some(format!("nix-offload\n{BUILD} '{flake}#checks.x.c'\n").as_str())
    );
    let ran = there_asked(folder.path(), &offload, &[&flake, "checks.x.c"]);
    assert_eq!(ran.status.code(), Some(1), "{ran:?}");
    assert!(sent().is_some(), "a failure is built again");

    // Another commit, or what's built for its output rather than its
    // passing, is built whatever passed.
    fs::write(folder.path().join("status"), "0").unwrap();
    let other = format!("github:o/r/{}", "f".repeat(40));
    for asked in [
        vec![other.as_str(), "checks.x.a"],
        vec!["--print-out-paths", &flake, "checks.x.a"],
        vec!["--apply", "check: check", &flake, "checks.x.a"],
        vec![&flake, "packages.x.a"],
        vec![&flake, "packages.x.a"],
    ] {
        let ran = there_asked(folder.path(), &offload, &asked);
        assert_eq!(ran.status.code(), Some(0), "{asked:?}: {ran:?}");
        assert!(sent().is_some(), "{asked:?} is built");
    }
}

#[test]
fn a_lent_builder_is_sent_the_build_and_its_status_comes_back() {
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    stand_ins(folder.path(), 100);
    let ran = there(folder.path(), &offload);
    assert_eq!(ran.status.code(), Some(100), "{ran:?}");
    // nix said why it failed, so the kit adds no line of its own, which a
    // unit's journal would mark an error.
    assert!(
        !String::from_utf8_lossy(&ran.stderr).contains('\u{2715}'),
        "a failed build gained a line of the kit's: {ran:?}"
    );
    assert_eq!(
        given_to(folder.path()),
        format!("nix-offload\n{BUILD} -L --keep-going 'github:o/r/abc#checks.x.a'\n")
    );
    assert!(!folder.path().join("nix-was-given").exists());
    let line = journalled(folder.path());
    assert_eq!(line["on"], "nix-offload");
    assert_eq!(line["sent"], 3812);
    assert_eq!(line["status"], 100);
}

#[test]
fn a_build_asked_to_outlive_its_caller_is_sent_to_go_on_alone() {
    // A prebuild whose caller hit its own time limit at 05:14 on 3
    // November lost the kernel it was compiling five minutes later.
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    stand_ins(folder.path(), 0);
    let outliving = |extra: &[&str]| {
        let ran = there_with(folder.path(), &offload, extra);
        assert_eq!(ran.status.code(), Some(0), "{ran:?}");
        let given = fs::read_to_string(folder.path().join("ssh-was-given")).unwrap();
        assert_eq!(
            given_to(folder.path()),
            format!("nix-offload\n{BUILD} -L --keep-going 'github:o/r/abc#checks.x.a'\n")
        );
        given.contains("NIX_OFFLOAD_OUTLIVE") && given.contains("nix-offload-outliving-$$")
    };
    assert!(
        outliving(&["--outlive"]),
        "it wasn't sent to outlive its caller"
    );
    assert!(
        !outliving(&[]),
        "one not asked to was sent to outlive its caller"
    );
}

// On 9 November a switch's build was stopped for printing nothing for 12
// minutes, so how far a remote build has got is asked of its builder.
#[test]
fn a_lent_builders_progress_is_its_processor_time_and_bytes_written() {
    let folder = tempfile::tempdir().unwrap();
    let more = lending(folder.path(), "offload-more", "nix-offload-more");
    stand_ins(folder.path(), 0);
    fs::write(folder.path().join("says"), "17\n4\n").unwrap();
    let progress = |host: &str| {
        Command::new(env!("CARGO_BIN_EXE_nix-offload"))
            .args(["progress", host])
            .env(
                "PATH",
                format!(
                    "{}:{}",
                    folder.path().display(),
                    std::env::var("PATH").unwrap()
                ),
            )
            .env("NIX_OFFLOAD_DIR", folder.path().join("none"))
            .env("NIX_OFFLOAD_MORE_DIR", &more)
            // No file of root's, as `there_command` gives, so the
            // machine's own list never decides this.
            .env("NIX_OFFLOAD_VOUCHED", folder.path().join("no-lent"))
            .envs(no_vm_builders(folder.path()))
            .env("XDG_RUNTIME_DIR", folder.path())
            .output()
            .unwrap()
    };
    let ran = progress("nix-offload-more");
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let said: serde_json::Value = serde_json::from_slice(&ran.stdout).unwrap();
    assert_eq!(
        (said["cpuUsec"].as_u64(), said["writtenBytes"].as_u64()),
        (Some(17), Some(2048))
    );
    assert_eq!(said["host"], "nix-offload-more");
    let sent = fs::read_to_string(folder.path().join("ssh-was-given")).unwrap();
    assert!(sent.contains("nix-daemon.service/cpu.stat"), "{sent}");

    assert_eq!(progress("nowhere").status.code(), Some(75));
    fs::write(folder.path().join("unreached-nix-offload-more"), "").unwrap();
    // A builder ssh can't reach is unavailable, the table's 69, rather
    // than ssh's own 255.
    assert_eq!(progress("nix-offload-more").status.code(), Some(69));
}

// A run isn't held on the first lent builder waiting for root to vouch
// for it while a second stands that root already does.
#[test]
fn a_run_goes_to_the_second_builder_while_root_vouches_only_for_it() {
    let folder = tempfile::tempdir().unwrap();
    let offload = lending(folder.path(), "offload", "nix-offload");
    let more = lending(folder.path(), "offload-more", "nix-offload-more");
    stand_ins(folder.path(), 0);
    let lent = folder.path().join("lent");
    fs::write(&lent, "nix-offload-more lend-2 ssh-ed25519 AAAA\n").unwrap();
    let ran = there_command(folder.path(), &offload, folder.path())
        .args(["-L", "github:o/r/abc", "checks.x.a"])
        .env("NIX_OFFLOAD_MORE_DIR", &more)
        .env("NIX_OFFLOAD_VOUCHED", &lent)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(
        said.contains("root doesn't vouch for the lent builder yet"),
        "{said}"
    );
    assert!(
        given_to(folder.path()).starts_with("nix-offload-more\n"),
        "{}",
        given_to(folder.path())
    );
}

/// `there` given a derivation the builder lacks, run with `before` while
/// the test holds every turn at sending up for `held_for`, with how long
/// it took.
fn sent_up_while_the_uplink_is_taken(before: &[&str], held_for: Duration) -> (Output, Duration) {
    sent_up_while_turns_are_taken(before, &[1, 2, 3], 0, &[], held_for)
}

/// `there` given a derivation of `bytes` the builder lacks, none when
/// its size can't be read, run with `before` and `envs` while the test
/// holds the turns at sending up numbered `turns` for `held_for`, with
/// how long it took.
fn sent_up_while_turns_are_taken(
    before: &[&str],
    turns: &[u32],
    bytes: u64,
    envs: &[(&str, &str)],
    held_for: Duration,
) -> (Output, Duration) {
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    stand_ins(folder.path(), 0);
    fs::write(folder.path().join("says"), "/nix/store/aaaa-x.drv\n").unwrap();
    if bytes > 0 {
        fs::write(folder.path().join("closure"), "/nix/store/aaaa-x.drv\n").unwrap();
        let held =
            format!(r#"{{"/nix/store/aaaa-x.drv": {{"narSize": {bytes}, "signatures": []}}}}"#);
        fs::write(folder.path().join("held"), held).unwrap();
    }
    let folder_of_turns = folder.path().join("nix-offload-there");
    fs::create_dir_all(&folder_of_turns).unwrap();
    let held: Vec<fs::File> = turns
        .iter()
        .map(|turn| {
            let file = fs::File::create(folder_of_turns.join(format!("uplink-{turn}"))).unwrap();
            file.lock().unwrap();
            file
        })
        .collect();
    let letting_go = std::thread::spawn(move || {
        // Long enough for the run to reach its copy and find every turn
        // taken, which takes it well under a second.
        std::thread::sleep(held_for);
        drop(held);
    });
    let began = std::time::Instant::now();
    let ran = there_command(folder.path(), &offload, folder.path())
        .args(before)
        .args(["-L", "/nix/store/aaaa-x.drv"])
        // Whatever marks the run testing them, no copy here is urgent
        // but by what the test sets.
        .env_remove("NIX_OFFLOAD_URGENT")
        .env_remove("NIX_OFFLOAD_CELL")
        .env_remove("NIX_OFFLOAD_CLASSES")
        .envs(envs.iter().copied())
        .output()
        .unwrap();
    let took = began.elapsed();
    letting_go.join().unwrap();
    (ran, took)
}

#[test]
fn a_copy_up_waits_its_turn_while_three_go_up() {
    // On 10 November 30 runs at once shared an 11 Mbit/s uplink, and one
    // run's inputs took 77 minutes to go up.
    let (ran, took) = sent_up_while_the_uplink_is_taken(&[], Duration::from_secs(3));
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(
        said.matches("so this waits its turn to send").count(),
        1,
        "waiting for a turn wasn't said once: {said}"
    );
    assert!(
        took >= Duration::from_secs(3),
        "sent before a turn was free: {took:?}"
    );
}

// A copy up whose closure can't be read sends the derivations with all
// they're built from, its closure walked once and its size never asked,
// and its turn leased as any other's.
#[test]
fn a_copy_up_of_a_closure_unread_walks_it_once_and_asks_no_size() {
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    stand_ins(folder.path(), 0);
    fs::write(folder.path().join("says"), "/nix/store/aaaa-x.drv\n").unwrap();
    fs::write(folder.path().join("no-closure"), "").unwrap();
    fs::write(folder.path().join("drv-copy-takes"), "3").unwrap();
    let ran = there_command(folder.path(), &offload, folder.path())
        .args(["-L", "/nix/store/aaaa-x.drv"])
        .env("NIX_OFFLOAD_TURN_WITHIN", "1")
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains(
            "the copy up to nix-offload, of a size unknown here, has held its turn for 1 \
             second, as long as NIX_OFFLOAD_TURN_WITHIN gives one, so it goes on without it"
        ),
        "a copy of a size unknown didn't give its turn back as leased: {said}"
    );
    let calls = fs::read_to_string(folder.path().join("nix-calls")).unwrap();
    assert_eq!(
        calls
            .lines()
            .filter(|call| call.starts_with("path-info --recursive"))
            .count(),
        1,
        "its closure wasn't walked once: {calls}"
    );
    assert!(
        !calls
            .lines()
            .any(|call| call.starts_with("path-info --json")),
        "the size of a closure it couldn't read was asked: {calls}"
    );
    let copy = format!(
        "copy --derivation --substitute-on-destination --to {} /nix/store/aaaa-x.drv",
        STORE.trim()
    );
    assert!(
        calls.lines().any(|call| call == copy),
        "it didn't send the derivations with all they're built from: {calls}"
    );
}

// A copy up slower than its lease gives its turn back, saying so with its
// size, and the derivations it sends are those the builder lacks of their
// own closure, each once, asked their size by name.
#[test]
fn a_slow_copy_up_gives_its_turn_back_and_sends_only_its_closure() {
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    stand_ins(folder.path(), 0);
    // The builder names a path outside the closure, and one twice.
    fs::write(
        folder.path().join("says"),
        "/nix/store/aaaa-x.drv\n/nix/store/zzzz-outside\n/nix/store/aaaa-x.drv\n",
    )
    .unwrap();
    fs::write(folder.path().join("closure"), "/nix/store/aaaa-x.drv\n").unwrap();
    fs::write(
        folder.path().join("held"),
        r#"{"/nix/store/aaaa-x.drv": {"narSize": 4200000, "signatures": []}}"#,
    )
    .unwrap();
    fs::write(folder.path().join("drv-copy-takes"), "3").unwrap();
    let began = std::time::Instant::now();
    let ran = there_command(folder.path(), &offload, folder.path())
        .args(["-L", "/nix/store/aaaa-x.drv"])
        .env("NIX_OFFLOAD_TURN_WITHIN", "1")
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(
        began.elapsed() >= Duration::from_secs(3),
        "the copy didn't go on past its turn to its end"
    );
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains(
            "the copy up of 4.2 MB to nix-offload has held its turn for 1 second, as long as \
             NIX_OFFLOAD_TURN_WITHIN gives one, so it goes on without it"
        ),
        "{said}"
    );
    assert!(
        said.contains(
            "the lent builder nix-offload named 1 path it lacks that isn't among what was \
             asked, which doesn't go"
        ),
        "a builder naming paths outside the closure went unsaid: {said}"
    );
    let calls = fs::read_to_string(folder.path().join("nix-calls")).unwrap();
    assert!(
        calls
            .lines()
            .any(|call| call == "path-info --json /nix/store/aaaa-x.drv"),
        "its size wasn't asked of what it sends alone: {calls}"
    );
    let copy = format!(
        "copy --no-recursive --substitute-on-destination --to {} /nix/store/aaaa-x.drv",
        STORE.trim()
    );
    assert!(
        calls.lines().any(|call| call == copy),
        "it sent other than its closure's lacking, once each: {calls}"
    );
}

// On 27 November a copy of a few megabytes waited 25 minutes behind a
// copy of 589.6 MB, so the last turn is kept for small copies.
#[test]
fn a_small_copy_takes_the_kept_turn_while_two_large_go_up() {
    let (ran, took) =
        sent_up_while_turns_are_taken(&[], &[1, 2], 4_200_000, &[], Duration::from_secs(20));
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !said.contains("waits its turn to send"),
        "a small copy waited with the kept turn free: {said}"
    );
    assert!(
        took < Duration::from_secs(20),
        "a small copy waited for a large one's turn: {took:?}"
    );
}

#[test]
fn a_large_copy_waits_while_only_the_kept_turn_is_free() {
    let (ran, took) =
        sent_up_while_turns_are_taken(&[], &[1, 2], 589_600_000, &[], Duration::from_secs(3));
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(
        said.matches(
            "so this waits its turn to send, the last kept for copies under 100 MB or marked \
             urgent"
        )
        .count(),
        1,
        "a large copy's wait for the turns open to it wasn't said once: {said}"
    );
    assert!(
        took >= Duration::from_secs(3),
        "a large copy took the kept turn: {took:?}"
    );
}

#[test]
fn an_urgent_copy_takes_the_kept_turn_whatever_its_size() {
    let (ran, took) = sent_up_while_turns_are_taken(
        &[],
        &[1, 2],
        589_600_000,
        &[("NIX_OFFLOAD_URGENT", "yes")],
        Duration::from_secs(20),
    );
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !said.contains("waits its turn to send"),
        "an urgent copy waited with the kept turn free: {said}"
    );
    assert!(
        took < Duration::from_secs(20),
        "an urgent copy waited for a large one's turn: {took:?}"
    );
}

// A small copy may take every turn, the kept one too, so with all three
// held it waits as any copy does, its line keeping nothing back.
#[test]
fn a_small_copy_up_waits_its_turn_while_three_go_up() {
    let (ran, took) =
        sent_up_while_turns_are_taken(&[], &[1, 2, 3], 4_200_000, &[], Duration::from_secs(3));
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(
        said.matches("3 copies already go up").count(),
        1,
        "a small copy's wait on every turn wasn't said once: {said}"
    );
    assert!(
        !said.contains("the last kept for"),
        "a small copy was told a turn is kept from it: {said}"
    );
    assert!(
        took >= Duration::from_secs(3),
        "a small copy sent before a turn was free: {took:?}"
    );
}

// A cell the classes give class 0, its name read with spaces around it
// aside, sends a large copy as urgent, so it takes the kept turn.
#[test]
fn a_copy_from_a_cell_of_class_0_takes_the_kept_turn() {
    let classes = tempfile::tempdir().unwrap();
    let at = classes.path().join("classes");
    fs::write(&at, "# made-up cells\ncell-a 0\ncell-b 1\n").unwrap();
    let at = at.to_str().unwrap();
    let envs = [
        ("NIX_OFFLOAD_CELL", " cell-a\n"),
        ("NIX_OFFLOAD_CLASSES", at),
    ];
    let (ran, took) =
        sent_up_while_turns_are_taken(&[], &[1, 2], 589_600_000, &envs, Duration::from_secs(20));
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !said.contains("waits its turn to send"),
        "a class 0 cell's copy waited with the kept turn free: {said}"
    );
    assert!(
        took < Duration::from_secs(20),
        "a class 0 cell's copy waited for a large one's turn: {took:?}"
    );
}

// Classes named but unreadable are said once, rather than leaving a
// person to wonder why no copy went as urgent.
#[test]
fn classes_that_dont_read_are_said_and_the_copy_isnt_urgent() {
    let missing = tempfile::tempdir().unwrap();
    let at = missing.path().join("classes");
    let at = at.to_str().unwrap();
    let envs = [("NIX_OFFLOAD_CELL", "cell-a"), ("NIX_OFFLOAD_CLASSES", at)];
    let (ran, took) =
        sent_up_while_turns_are_taken(&[], &[1, 2], 589_600_000, &envs, Duration::from_secs(3));
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(
        said.matches(&format!(
            "nix-offload: NIX_OFFLOAD_CLASSES at {at} doesn't read: "
        ))
        .count(),
        1,
        "classes that don't read weren't said once: {said}"
    );
    assert!(
        said.contains(", so this run's copies aren't urgent"),
        "what follows from classes that don't read wasn't said: {said}"
    );
    assert!(
        took >= Duration::from_secs(3),
        "a copy whose classes don't read took the kept turn: {took:?}"
    );
}

#[test]
fn a_copy_up_sent_first_waits_its_turn_too() {
    // A run sent first once took no turn, and on 27 November the watch's
    // dozen at once kept the uplink's relay resetting, so the net's
    // copies wait for a shared turn like any other.
    let (ran, took) = sent_up_while_the_uplink_is_taken(&["--first"], Duration::from_secs(3));
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(
        said.matches("so this waits its turn to send").count(),
        1,
        "a copy sent first didn't say once that it waits its turn: {said}"
    );
    assert!(
        took >= Duration::from_secs(3),
        "a copy sent first went up before a turn was free: {took:?}"
    );
}

#[test]
fn derivations_go_up_to_the_lent_builder_alone_and_build_there() {
    // A build tool's targets come as derivations evaluated here, with no
    // flake a builder could fetch, so they're copied up and built there.
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    stand_ins(folder.path(), 0);
    // The builder is asked once which it lacks, and says this one.
    fs::write(folder.path().join("says"), "/nix/store/aaaa-x.drv\n").unwrap();
    // A machine nearby that takes anything at all is never given them:
    // they may hold what only the builder is let build.
    let listening = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    fs::create_dir_all(folder.path().join("nix-offload")).unwrap();
    fs::write(
        folder.path().join("nix-offload/nearby"),
        format!("{} near x86_64-linux *\n", listening.local_addr().unwrap()),
    )
    .unwrap();
    let ran = there_command(folder.path(), &offload, folder.path())
        .args(["-L", "/nix/store/aaaa-x.drv"])
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(
        fs::read_to_string(folder.path().join("nix-was-given")).unwrap(),
        format!(
            "copy --no-recursive --substitute-on-destination --to {} /nix/store/aaaa-x.drv\n",
            STORE.trim()
        )
    );
    let commands = fs::read_to_string(folder.path().join("ssh-commands")).unwrap();
    assert_eq!(
        commands.lines().next(),
        Some("xargs -r nix-store --check-validity --print-invalid")
    );
    assert_eq!(
        given_to(folder.path()),
        format!("nix-offload\n{BUILD} -L '/nix/store/aaaa-x.drv^*'\n")
    );
    // Each step before the build says what it does, since a fresh
    // builder given 104 derivations on 8 November took 15 minutes over
    // them while the run said nothing at all.
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("copying 1 derivation up to the lent builder nix-offload, which lacks it"),
        "{said}"
    );
    assert!(
        said.contains("asking the lent builder nix-offload what it would build of it"),
        "{said}"
    );

    // One that can't be copied up isn't built anywhere unasked.
    fs::write(folder.path().join("nix-status"), "1").unwrap();
    fs::remove_file(folder.path().join("ssh-was-given")).unwrap();
    let ran = there_command(folder.path(), &offload, folder.path())
        .args(["/nix/store/aaaa-x.drv"])
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    assert!(
        !folder.path().join("ssh-was-given").exists(),
        "not built there"
    );
    // With no closure to ask about, it tried copying them whole.
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains(
            "copying the derivations up to the lent builder nix-offload with all they're \
             built from, since what it lacks is unknown"
        ),
        "{said}"
    );
    assert_eq!(
        fs::read_to_string(folder.path().join("nix-was-given")).unwrap(),
        format!(
            "copy --derivation --substitute-on-destination --to {} /nix/store/aaaa-x.drv\n",
            STORE.trim()
        )
    );
}

/// `there` given exactly `arguments`, with the stand-ins in `folder`.
fn there_given(folder: &Path, offload: &Path, arguments: &[&str]) -> Output {
    there_beside(
        folder,
        offload,
        Path::new("/nonexistent/nix-offload-vm"),
        arguments,
    )
}

/// `there` given `arguments`, with `vm` as the VM builder's lender folder.
fn there_beside(folder: &Path, offload: &Path, vm: &Path, arguments: &[&str]) -> Output {
    there_command(folder, offload, folder)
        .env("NIX_OFFLOAD_VM_DIR", vm)
        .args(arguments)
        .output()
        .unwrap()
}

#[test]
fn a_send_that_falls_behind_stops_and_the_builder_builds_the_rest() {
    // On 9 November a send of 1.4 GB through an uplink four other tunnels
    // shared fell to 25 KB/s, and would have run past its run's two hours.
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    stand_ins(folder.path(), 0);
    fs::write(
        folder.path().join("plans"),
        "these 2 derivations will be built:\n\
         \x20 /nix/store/aaaa-system.drv\n\
         \x20 /nix/store/bbbb-kernel.drv\n",
    )
    .unwrap();
    fs::write(
        folder.path().join("derivations"),
        r#"{"version": 4, "derivations": {
            "aaaa-system.drv": {
                "outputs": {"out": {"path": "aaaa-system"}},
                "inputs": {"drvs": {"bbbb-kernel.drv": {"outputs": ["out"]}}}},
            "bbbb-kernel.drv": {
                "outputs": {"out": {"path": "bbbb-kernel"}},
                "inputs": {"drvs": {}}}}}"#,
    )
    .unwrap();
    fs::write(
        folder.path().join("held"),
        r#"{"/nix/store/aaaa-system": null,
            "/nix/store/bbbb-kernel": {"narSize": 24000000, "signatures": ["here-1:A"]}}"#,
    )
    .unwrap();
    fs::write(folder.path().join("copy-takes"), "30").unwrap();
    // Held short of the copy's thirty seconds, so a send run to its end
    // fails however busy the machine.
    let began = test_pace::Timed::start().short_of(std::time::Duration::from_secs(30));
    let ran = there_command(folder.path(), &offload, folder.path())
        .arg("/nix/store/aaaa-system.drv")
        .env("NIX_OFFLOAD_SEND_WITHIN", "1")
        .env("NIX_OFFLOAD_VM_DIR", "/nonexistent/nix-offload-vm")
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(
        began.within(std::time::Duration::from_secs(20)),
        "the send ran to its end: it {}",
        began.said(std::time::Duration::from_secs(20))
    );
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains(
            "the send took longer than 1 second, slower than this machine's uplink, \
             so it stops and the builder builds what didn't go up"
        ) && !said.contains("couldn't be sent"),
        "{said}"
    );
    // The build is still asked for, there.
    assert_eq!(
        given_to(folder.path()),
        format!("nix-offload\n{BUILD} '/nix/store/aaaa-system.drv^*'\n")
    );
}

#[test]
fn what_the_builder_would_build_and_this_machine_holds_goes_up_instead() {
    // A fresh builder compiled the running system's own kernel for over an
    // hour on 3 November, though this machine held it, since no cache did.
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    stand_ins(folder.path(), 0);
    // It would build the system, the kernel and a tool, and fetch the rest.
    fs::write(
        folder.path().join("plans"),
        "these 3 derivations will be built:\n\
         \x20 /nix/store/aaaa-system.drv\n\
         \x20 /nix/store/bbbb-kernel.drv\n\
         \x20 /nix/store/cccc-tool.drv\n\
         this path will be fetched (1.0 MiB download, 2.0 MiB unpacked):\n\
         \x20 /nix/store/dddd-libc\n",
    )
    .unwrap();
    // The system takes the kernel's own output, not its headers.
    fs::write(
        folder.path().join("derivations"),
        r#"{"version": 4, "derivations": {
            "aaaa-system.drv": {
                "outputs": {"out": {"path": "aaaa-system"}},
                "inputs": {"drvs": {
                    "bbbb-kernel.drv": {"outputs": ["out"]},
                    "cccc-tool.drv": {"outputs": ["out"]},
                    "dddd-libc.drv": {"outputs": ["out"]}}}},
            "bbbb-kernel.drv": {
                "outputs": {"out": {"path": "bbbb-kernel"}, "dev": {"path": "bbbb-kernel-dev"}},
                "inputs": {"drvs": {}}},
            "cccc-tool.drv": {
                "outputs": {"out": {"path": "cccc-tool"}},
                "inputs": {"drvs": {}}}}}"#,
    )
    .unwrap();
    // This machine holds the kernel, though not its headers, and the
    // tool, built before this machine signed what it built, which the
    // builder's Nix, trusting no account, would refuse.
    fs::write(
        folder.path().join("held"),
        r#"{"/nix/store/aaaa-system": null,
            "/nix/store/bbbb-kernel": {"narSize": 24000000, "signatures": ["here-1:A"]},
            "/nix/store/bbbb-kernel-dev": null,
            "/nix/store/cccc-tool": {"narSize": 1000, "signatures": []}}"#,
    )
    .unwrap();
    let ran = there_given(folder.path(), &offload, &["/nix/store/aaaa-system.drv"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let calls = fs::read_to_string(folder.path().join("nix-calls")).unwrap();
    let sent: Vec<&str> = calls
        .lines()
        .filter(|call| call.starts_with("copy ") && !call.contains(".drv"))
        .collect();
    assert_eq!(
        sent,
        [format!(
            "copy --to {} --substitute-on-destination /nix/store/bbbb-kernel",
            STORE.trim()
        )],
        "{calls}"
    );
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("sending 1 output of 24.0 MB this machine holds rather than building it"),
        "{said}"
    );
    // Asked once, after the derivations went up and before the build.
    let commands = fs::read_to_string(folder.path().join("ssh-commands")).unwrap();
    let commands: Vec<&str> = commands.lines().collect();
    assert_eq!(
        commands[..2],
        [
            "xargs -r nix-store --check-validity --print-invalid",
            "xargs -r nix-store --realise --dry-run 2>&1",
        ]
    );
    assert_eq!(commands.len(), 3, "{commands:?}");
    assert_eq!(
        given_to(folder.path()),
        format!("nix-offload\n{BUILD} '/nix/store/aaaa-system.drv^*'\n")
    );

    // A builder that can't say what it would build is sent nothing more.
    fs::remove_file(folder.path().join("plans")).unwrap();
    fs::remove_file(folder.path().join("nix-calls")).unwrap();
    let ran = there_given(folder.path(), &offload, &["/nix/store/aaaa-system.drv"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let calls = fs::read_to_string(folder.path().join("nix-calls")).unwrap();
    assert!(
        calls.lines().all(|call| !call.starts_with("copy --to")),
        "{calls}"
    );
}

#[test]
fn a_download_what_goes_up_references_is_fetched_by_the_builder_itself() {
    // A VM test's system referenced a model's 14 GB of downloads, which
    // no cache holds, and sending it went on for a day on 4 November.
    // This store recorded them as fetched by another derivation than the
    // one the builder plans, as it did once curl moved on 5 November,
    // and the same bytes are fetched there all the same.
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    stand_ins(folder.path(), 0);
    fs::write(
        folder.path().join("plans"),
        "these 3 derivations will be built:\n\
         \x20 /nix/store/aaaa-system.drv\n\
         \x20 /nix/store/bbbb-model.drv\n\
         \x20 /nix/store/cccc-weights.drv\n",
    )
    .unwrap();
    // The weights are fixed, so they show no path among their outputs,
    // only in what their builder is told.
    fs::write(
        folder.path().join("derivations"),
        r#"{"version": 4, "derivations": {
            "aaaa-system.drv": {
                "outputs": {"out": {"path": "aaaa-system"}},
                "inputs": {"drvs": {"bbbb-model.drv": {"outputs": ["out"]}}}},
            "bbbb-model.drv": {
                "outputs": {"out": {"path": "bbbb-model"}},
                "inputs": {"drvs": {"cccc-weights.drv": {"outputs": ["out"]}}}},
            "cccc-weights.drv": {
                "outputs": {"out": {"hash": "sha256-AAAA", "method": "flat"}},
                "env": {"out": "/nix/store/dddd-weights"},
                "inputs": {"drvs": {}}}}}"#,
    )
    .unwrap();
    fs::write(
        folder.path().join("held"),
        r#"{"/nix/store/aaaa-system": {"narSize": 1000000, "signatures": ["here-1:A"]}}"#,
    )
    .unwrap();
    fs::write(
        folder.path().join("closure"),
        r#"{"/nix/store/aaaa-system": {"narSize": 1000000, "ca": null,
                                    "deriver": "/nix/store/aaaa-system.drv"},
            "/nix/store/bbbb-model": {"narSize": 5000, "ca": null,
                                   "deriver": "/nix/store/bbbb-model.drv"},
            "/nix/store/dddd-weights": {"narSize": 14000000000, "ca": "fixed:sha256:00",
                                     "deriver": "/nix/store/ffff-weights.drv"}}"#,
    )
    .unwrap();
    let ran = there_given(folder.path(), &offload, &["/nix/store/aaaa-system.drv"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains(
            "the builder fetches 1 download of 14.0 GB from their source itself, rather than \
             have this machine send them"
        ),
        "{said}"
    );
    assert_eq!(
        fs::read_to_string(folder.path().join("fetched")).unwrap(),
        "/nix/store/cccc-weights.drv\n"
    );
    // The model goes up with the system: the builder can't fetch it.
    assert!(
        said.contains("sending 1 output of 1.0 MB this machine holds rather than building it"),
        "{said}"
    );
    let commands = fs::read_to_string(folder.path().join("ssh-commands")).unwrap();
    let fetch = commands
        .lines()
        .position(|command| command.contains("&& echo"));
    assert_eq!(
        fetch,
        Some(2),
        "fetched after the plan, before the build: {commands}"
    );

    // A builder that can't fetch them is sent them, and says how much.
    fs::write(
        folder.path().join("refuses-fetch"),
        "/nix/store/cccc-weights.drv\n",
    )
    .unwrap();
    let ran = there_given(folder.path(), &offload, &["/nix/store/aaaa-system.drv"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("the builder fetched 0 of 1, so what it lacks goes up from here")
            && said.contains("sending 1 output of 14.0 GB"),
        "{said}"
    );
}

/// A Go zone's test as the builder plans it in `folder`: the test takes
/// the zone's modules, which take two downloads, and this machine holds
/// the downloads, of 12 MB, and the modules when `modules` holds their
/// size.
fn a_go_zone(folder: &Path, modules: Option<u64>) {
    fs::write(
        folder.join("plans"),
        "these 4 derivations will be built:\n\
         \x20 /nix/store/aaaa-test.drv\n\
         \x20 /nix/store/bbbb-modules.drv\n\
         \x20 /nix/store/cccc-grpc.tgz.drv\n\
         \x20 /nix/store/dddd-uuid.tgz.drv\n",
    )
    .unwrap();
    fs::write(
        folder.join("derivations"),
        r#"{"version": 4, "derivations": {
            "aaaa-test.drv": {
                "outputs": {"out": {"path": "aaaa-test"}},
                "inputs": {"drvs": {"bbbb-modules.drv": {"outputs": ["out"]}}}},
            "bbbb-modules.drv": {
                "outputs": {"out": {"path": "bbbb-modules"}},
                "inputs": {"drvs": {"cccc-grpc.tgz.drv": {"outputs": ["out"]},
                                     "dddd-uuid.tgz.drv": {"outputs": ["out"]}}}},
            "cccc-grpc.tgz.drv": {
                "outputs": {"out": {"hash": "sha256-CCCC", "method": "flat"}},
                "env": {"out": "/nix/store/cccc-grpc.tgz"}, "inputs": {"drvs": {}}},
            "dddd-uuid.tgz.drv": {
                "outputs": {"out": {"hash": "sha256-DDDD", "method": "flat"}},
                "env": {"out": "/nix/store/dddd-uuid.tgz"}, "inputs": {"drvs": {}}}}}"#,
    )
    .unwrap();
    let modules = modules.map_or("null".to_owned(), |size| {
        format!(r#"{{"narSize": {size}, "signatures": ["here-1:A"]}}"#)
    });
    fs::write(
        folder.join("held"),
        format!(
            r#"{{"/nix/store/aaaa-test": null, "/nix/store/bbbb-modules": {modules},
                "/nix/store/cccc-grpc.tgz": {{"narSize": 9000000, "ca": "fixed:sha256:00"}},
                "/nix/store/dddd-uuid.tgz": {{"narSize": 3000000, "ca": "fixed:sha256:00"}}}}"#
        ),
    )
    .unwrap();
    fs::write(
        folder.join("closure"),
        r#"{"/nix/store/cccc-grpc.tgz": {"narSize": 9000000, "ca": "fixed:sha256:00",
                                       "deriver": "/nix/store/cccc-grpc.tgz.drv"},
            "/nix/store/dddd-uuid.tgz": {"narSize": 3000000, "ca": "fixed:sha256:00",
                                       "deriver": "/nix/store/dddd-uuid.tgz.drv"}}"#,
    )
    .unwrap();
}

#[test]
fn a_download_this_machine_holds_that_the_builder_cant_fetch_goes_up() {
    // On 9 November a lent builder got 403 for a Go zone's 25 modules
    // from the proxy this machine fetched them through, and built none of
    // the zone, though this machine held them all. They're what the
    // zone's modules are built from, not what they reference.
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    stand_ins(folder.path(), 0);
    a_go_zone(folder.path(), None);
    let sends = |folder: &Path| -> Vec<String> {
        fs::read_to_string(folder.join("nix-calls"))
            .unwrap()
            .lines()
            .filter(|call| call.starts_with("copy --to "))
            .map(str::to_owned)
            .collect()
    };
    let send = |paths: &str| {
        format!(
            "copy --to {} --substitute-on-destination {paths}",
            STORE.trim()
        )
    };

    // The builder is asked to fetch them first, and is refused both.
    fs::write(
        folder.path().join("refuses-fetch"),
        "/nix/store/cccc-grpc.tgz.drv\n/nix/store/dddd-uuid.tgz.drv\n",
    )
    .unwrap();
    let ran = there_given(folder.path(), &offload, &["/nix/store/aaaa-test.drv"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("the builder fetches 2 downloads of 12.0 MB from their source itself")
            && said.contains("the builder fetched 0 of 2, so what it lacks goes up from here")
            && said.contains("sending 2 outputs of 12.0 MB this machine holds"),
        "{said}"
    );
    assert_eq!(
        sends(folder.path()),
        [send("/nix/store/cccc-grpc.tgz /nix/store/dddd-uuid.tgz")]
    );
    assert_eq!(
        given_to(folder.path()),
        format!("nix-offload\n{BUILD} '/nix/store/aaaa-test.drv^*'\n")
    );

    // Refused one, only it goes up.
    fs::write(
        folder.path().join("refuses-fetch"),
        "/nix/store/dddd-uuid.tgz.drv\n",
    )
    .unwrap();
    fs::remove_file(folder.path().join("nix-calls")).unwrap();
    let ran = there_given(folder.path(), &offload, &["/nix/store/aaaa-test.drv"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("sending 1 output of 3.0 MB this machine holds"),
        "{said}"
    );
    assert_eq!(sends(folder.path()), [send("/nix/store/dddd-uuid.tgz")]);

    // Fetched both, nothing goes up: a download the builder can fetch
    // never goes through the tunnel.
    fs::remove_file(folder.path().join("refuses-fetch")).unwrap();
    fs::remove_file(folder.path().join("nix-calls")).unwrap();
    let ran = there_given(folder.path(), &offload, &["/nix/store/aaaa-test.drv"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(!said.contains("this machine holds rather than"), "{said}");
    assert_eq!(sends(folder.path()), [] as [String; 0]);
    assert_eq!(
        fs::read_to_string(folder.path().join("fetched")).unwrap(),
        "/nix/store/cccc-grpc.tgz.drv\n/nix/store/dddd-uuid.tgz.drv\n"
    );
}

#[test]
fn what_a_stopped_send_leaves_the_builder_to_build_goes_up_from_what_its_built_from() {
    // On 10 November a Go zone's 106 MB of modules hadn't gone up in 15
    // minutes, and the builder, left to build them, was refused the
    // downloads they're built from, which this machine held, of 18 MB.
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    stand_ins(folder.path(), 0);
    a_go_zone(folder.path(), Some(106_000_000));
    fs::write(
        folder.path().join("slow-to-send"),
        "/nix/store/bbbb-modules",
    )
    .unwrap();
    fs::write(
        folder.path().join("refuses-fetch"),
        "/nix/store/cccc-grpc.tgz.drv\n/nix/store/dddd-uuid.tgz.drv\n",
    )
    .unwrap();
    // Asked after, the builder says it lacks the modules still.
    fs::write(folder.path().join("says"), "/nix/store/bbbb-modules\n").unwrap();
    let ran = there_command(folder.path(), &offload, folder.path())
        .args(["/nix/store/aaaa-test.drv"])
        .env("NIX_OFFLOAD_SEND_WITHIN", "1")
        .env("NIX_OFFLOAD_VM_DIR", "/nonexistent/nix-offload-vm")
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("sending 1 output of 106.0 MB this machine holds")
            && said.contains("so it stops and the builder builds what didn't go up")
            && said.contains(
                "the builder lacks 1 output that didn't go up and builds it itself, so the \
                 downloads this machine holds for it go up where it can't fetch them"
            )
            && said.contains("sending 2 outputs of 12.0 MB this machine holds"),
        "{said}"
    );
    let sends: Vec<String> = fs::read_to_string(folder.path().join("nix-calls"))
        .unwrap()
        .lines()
        .filter(|call| call.starts_with("copy --to "))
        .map(str::to_owned)
        .collect();
    let send = |paths: &str| {
        format!(
            "copy --to {} --substitute-on-destination {paths}",
            STORE.trim()
        )
    };
    assert_eq!(
        sends,
        [
            send("/nix/store/bbbb-modules"),
            send("/nix/store/cccc-grpc.tgz /nix/store/dddd-uuid.tgz")
        ]
    );
    assert_eq!(
        given_to(folder.path()),
        format!("nix-offload\n{BUILD} '/nix/store/aaaa-test.drv^*'\n")
    );
}

#[test]
fn printing_out_paths_brings_them_here_from_the_builder_and_prints_them() {
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    stand_ins(folder.path(), 0);
    fs::write(folder.path().join("says"), "/nix/store/aaaa-a\n").unwrap();
    let ran = there_with(folder.path(), &offload, &["--print-out-paths"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "/nix/store/aaaa-a\n");
    assert_eq!(
        given_to(folder.path()),
        format!(
            "nix-offload\n{BUILD} --print-out-paths -L --keep-going \
             'github:o/r/abc#checks.x.a'\n"
        )
    );
    assert_eq!(
        fs::read_to_string(folder.path().join("nix-was-given")).unwrap(),
        format!(
            "copy --no-check-sigs --from {} /nix/store/aaaa-a\n",
            STORE.trim()
        )
    );
}

// Where the machine names the keys its lent builders sign with, what one
// built comes back only signed, so an account Nix here no longer trusts
// can still bring it, and one that does takes nothing unchecked.
#[test]
fn a_signed_builders_paths_come_back_checked() {
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    fs::write(offload.join("builder-keys"), "builders-1:AAAA\n").unwrap();
    stand_ins(folder.path(), 0);
    fs::write(folder.path().join("says"), "/nix/store/aaaa-a\n").unwrap();
    let ran = there_with(folder.path(), &offload, &["--print-out-paths"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "/nix/store/aaaa-a\n");
    assert_eq!(
        fs::read_to_string(folder.path().join("nix-was-given")).unwrap(),
        format!("copy --from {} /nix/store/aaaa-a\n", STORE.trim())
    );
}

// A path the builder got from here goes back signed only once its push
// signs it, on a timer, so a checked copy that fails waits for that.
#[test]
fn a_checked_copy_back_that_fails_waits_for_the_builder_to_sign() {
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    fs::write(offload.join("builder-keys"), "builders-1:AAAA\n").unwrap();
    stand_ins(folder.path(), 0);
    fs::write(folder.path().join("says"), "/nix/store/aaaa-a\n").unwrap();
    fs::write(folder.path().join("nix-fails"), "1").unwrap();
    let ran = there_command(folder.path(), &offload, folder.path())
        .args(["-L", "github:o/r/abc", "checks.x.a", "--print-out-paths"])
        .env("NIX_OFFLOAD_SIGNED_WITHIN", "1")
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "/nix/store/aaaa-a\n");
    let copy = format!("copy --from {} /nix/store/aaaa-a\n", STORE.trim());
    assert_eq!(
        fs::read_to_string(folder.path().join("nix-calls")).unwrap(),
        copy.repeat(2)
    );
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains(
            "nix-offload: what came back may hold a path the builder signs only as it \
             pushes, so this waits 1 s for it first"
        ),
        "{ran:?}"
    );
}

// The builder's log and errors go on to the caller as they come, so a
// build that fails says why rather than only that it did.
#[test]
fn printing_out_paths_passes_on_why_a_build_failed() {
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    stand_ins(folder.path(), 1);
    fs::write(
        folder.path().join("complains"),
        "error: builder for a failed\n",
    )
    .unwrap();
    let ran = there_with(folder.path(), &offload, &["--print-out-paths"]);
    assert_eq!(ran.status.code(), Some(1), "{ran:?}");
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains("error: builder for a failed"),
        "{ran:?}"
    );
}

#[test]
fn a_built_path_that_cant_be_brought_here_fails_and_prints_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    stand_ins(folder.path(), 0);
    fs::write(folder.path().join("says"), "/nix/store/aaaa-a\n").unwrap();
    fs::write(folder.path().join("nix-status"), "1").unwrap();
    let ran = there_with(folder.path(), &offload, &["--print-out-paths"]);
    assert_eq!(ran.status.code(), Some(1), "{ran:?}");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "");
}

// A tunnel's connection can stop part way through bringing a big output
// back, and ssh gives up on it: twice running on 3 November, on a 9.5 GB
// path. Trying again keeps the paths that came whole.
#[test]
fn a_copy_back_that_breaks_off_is_tried_again_and_says_what_it_keeps() {
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    stand_ins(folder.path(), 0);
    fs::write(folder.path().join("says"), "/nix/store/aaaa-a\n").unwrap();
    fs::write(folder.path().join("nix-fails"), "1").unwrap();
    let ran = there_with(folder.path(), &offload, &["--print-out-paths"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "/nix/store/aaaa-a\n");
    let copy = format!(
        "copy --no-check-sigs --from {} /nix/store/aaaa-a\n",
        STORE.trim()
    );
    assert_eq!(
        fs::read_to_string(folder.path().join("nix-calls")).unwrap(),
        copy.repeat(2)
    );
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains(
            "nix-offload: bringing back what was built broke off, so it's tried again \
             (2 of 3): the paths that came whole stay, and one cut off part way comes \
             again from its start"
        ),
        "{ran:?}"
    );
}

// A builder handing over to its successor leaves the shared port to the
// successor's relay, whose host key the store doesn't pin: on 30 November
// three gates' copies back were refused so while their own builder stood
// on, finishing, behind its own way.
#[test]
fn a_copy_back_the_shared_port_refuses_comes_through_the_builders_own_way() {
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("lenders").join("nix-offload");
    fs::create_dir_all(offload.join("ways.d")).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    // Held locked for the test's life, as a relay that runs holds its way.
    let way = offload
        .join("ways.d")
        .join(format!("lend-0.{}", std::process::id()));
    fs::write(&way, "127.0.0.1:4242\n").unwrap();
    let held = fs::File::open(&way).unwrap();
    held.lock().unwrap();
    stand_ins(folder.path(), 0);
    fs::write(folder.path().join("says"), "/nix/store/aaaa-a\n").unwrap();
    fs::write(folder.path().join("nix-fails"), "1").unwrap();
    let ran = there_with(folder.path(), &offload, &["--print-out-paths"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "/nix/store/aaaa-a\n");
    let back = fs::read_to_string(folder.path().join("nix-back-sshopts")).unwrap();
    let tries: Vec<&str> = back.lines().collect();
    assert_eq!(tries.len(), 2, "the shared port, then the way: {back}");
    assert!(!tries[0].contains("Port="), "{back}");
    assert!(
        tries[1].ends_with(" -o Port=4242 -o HostKeyAlias=nix-offload"),
        "{back}"
    );
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("so it's tried through the builder's own way, on port 4242"),
        "{ran:?}"
    );
    assert!(!said.contains("tried again"), "{ran:?}");
}

#[test]
fn a_copy_back_that_breaks_off_three_times_running_fails_and_says_so() {
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    stand_ins(folder.path(), 0);
    fs::write(folder.path().join("says"), "/nix/store/aaaa-a\n").unwrap();
    fs::write(folder.path().join("nix-fails"), "3").unwrap();
    let ran = there_with(folder.path(), &offload, &["--print-out-paths"]);
    assert_eq!(ran.status.code(), Some(1), "{ran:?}");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "");
    let calls = fs::read_to_string(folder.path().join("nix-calls")).unwrap();
    assert_eq!(calls.lines().count(), 3, "{calls}");
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains(&format!(
            "nix-offload: couldn't bring what was built from {} into this store, \
             in 3 tries",
            STORE.trim()
        )),
        "{ran:?}"
    );
}

#[test]
fn a_folder_no_commit_names_goes_as_a_tarball_and_builds_there() {
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    for (name, script) in [("ssh", NEARBY_SSH), ("nix", NEARBY_NIX)] {
        let path = bin.join(name);
        executable(&path, script);
    }
    fs::write(bin.join("status"), "0").unwrap();
    // A throwaway copy, as one cut from an archive is: git, but no
    // commit of origin's.
    let copy = folder.path().join("copy");
    fs::create_dir_all(copy.join(".git")).unwrap();
    fs::write(copy.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
    fs::write(copy.join("flake.nix"), "{ }").unwrap();
    std::os::unix::fs::symlink("/nix/store/x", copy.join("result")).unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    let ran = there_command(&bin, &offload, folder.path())
        .args(["-L", &format!("path:{}", copy.display()), "checks.x.a"])
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(!bin.join("nix-was-given").exists(), "not built here");
    let given = fs::read_to_string(bin.join("ssh-was-given")).unwrap();
    let command = given.lines().nth(1).unwrap();
    assert!(
        command.contains("tar -xzf - -C /tmp/nix-offload-there-"),
        "{command}"
    );
    assert!(
        command.contains(&format!("{BUILD} -L 'path:/tmp/nix-offload-there-")),
        "{command}"
    );
    let listed = Command::new("tar")
        .arg("-tzf")
        .arg(bin.join("received"))
        .output()
        .unwrap();
    let listed = String::from_utf8_lossy(&listed.stdout);
    assert!(listed.contains("./flake.nix"), "{listed}");
    assert!(
        !listed.contains(".git") && !listed.contains("result"),
        "{listed}"
    );
}

#[test]
fn a_builder_that_stops_answering_is_given_up_on_within_a_minute() {
    // On 30 October a tunnel's connection died under a build, and ssh
    // waited on it for 30 minutes, saying nothing.
    let folder = tempfile::tempdir().unwrap();
    stand_ins(folder.path(), 0);
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    let ran = there(folder.path(), &offload);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let options = fs::read_to_string(folder.path().join("ssh-options")).unwrap();
    assert!(
        options.contains("ServerAliveInterval=15") && options.contains("ServerAliveCountMax=4"),
        "{options}"
    );
}

#[test]
fn a_folders_ignored_files_stay_here_and_its_size_is_said() {
    // A Rust tree's target folder held 793 MB that no build reads.
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    for (name, script) in [("ssh", NEARBY_SSH), ("nix", NEARBY_NIX)] {
        let path = bin.join(name);
        executable(&path, script);
    }
    fs::write(bin.join("status"), "0").unwrap();
    let config = folder.path().join("gitconfig");
    fs::write(&config, "[user]\n  name = t\n  email = t@t\n").unwrap();
    let tree = folder.path().join("tree");
    fs::create_dir_all(tree.join("target/debug")).unwrap();
    git(&tree, &config, &["init", "-q"]);
    fs::write(tree.join(".gitignore"), "/target\n").unwrap();
    fs::write(tree.join("flake.nix"), "{ }").unwrap();
    git(&tree, &config, &["add", "."]);
    git(&tree, &config, &["commit", "-qm", "one"]);
    fs::write(tree.join("new.nix"), "{ }").unwrap();
    fs::write(tree.join("target/debug/big"), "built").unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    let ran = there_command(&bin, &offload, folder.path())
        .args([&format!("path:{}", tree.display()), "checks.x.a"])
        .env("GIT_CONFIG_GLOBAL", &config)
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(said.contains("as a tarball of "), "{said}");
    let listed = Command::new("tar")
        .arg("-tzf")
        .arg(bin.join("received"))
        .output()
        .unwrap();
    let listed = String::from_utf8_lossy(&listed.stdout);
    for kept in ["flake.nix", "new.nix", ".gitignore"] {
        assert!(listed.contains(kept), "{listed}");
    }
    assert!(!listed.contains("target"), "{listed}");
}

// On 4 December two runs of one `path:.` check sent 20 MB each up the home
// line. A folder packing past 10 MB stays here unless the run asks to send
// it whole, and each run's line names the folder it read.
#[test]
fn a_big_folder_stays_here_unless_asked_for() {
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    for (name, script) in [("ssh", NEARBY_SSH), ("nix", NEARBY_NIX)] {
        executable(&bin.join(name), script);
    }
    fs::write(bin.join("status"), "0").unwrap();
    let config = folder.path().join("gitconfig");
    fs::write(&config, "[user]\n  name = t\n  email = t@t\n").unwrap();
    let tree = folder.path().join("tree");
    fs::create_dir(&tree).unwrap();
    git(&tree, &config, &["init", "-q"]);
    fs::write(tree.join("flake.nix"), "{ }").unwrap();
    git(&tree, &config, &["add", "."]);
    git(&tree, &config, &["commit", "-qm", "one"]);
    // Bytes gzip can't shrink, untracked as the 4 December folder's were.
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let noise: Vec<u8> = (0..11_000_000)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state.to_le_bytes()[0]
        })
        .collect();
    fs::write(tree.join("noise"), noise).unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    let flake = format!("path:{}", tree.display());
    let ran = there_command(&bin, &offload, folder.path())
        .args([&flake, "checks.x.a"])
        .env("GIT_CONFIG_GLOBAL", &config)
        .env_remove("NIX_OFFLOAD_BIG_FOLDER")
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(ran.status.code(), Some(64), "{said}");
    assert!(
        said.contains("over the 10.0 MB a folder may send up from here"),
        "{said}"
    );
    assert!(!bin.join("received").exists(), "the folder was sent");
    let ran = there_command(&bin, &offload, folder.path())
        .args([&flake, "checks.x.a"])
        .env("GIT_CONFIG_GLOBAL", &config)
        .env("NIX_OFFLOAD_BIG_FOLDER", "1")
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(
        bin.join("received").exists(),
        "the folder asked for wasn't sent"
    );
    let journal = fs::read_to_string(folder.path().join("nix-offload/there.jsonl")).unwrap();
    let line: serde_json::Value = serde_json::from_str(journal.lines().last().unwrap()).unwrap();
    assert_eq!(
        line["folder"],
        fs::canonicalize(&tree).unwrap().display().to_string(),
        "the folder it sent isn't journalled"
    );
}

#[test]
fn a_folder_with_inputs_only_here_builds_here_and_shows_its_log() {
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    let built = folder.path().join("built");
    fs::create_dir(&built).unwrap();
    fs::write(built.join("guide"), "a guide").unwrap();
    // nix as it builds here: a log line on its error, its output's path
    // on its standard output.
    let nix = format!(
        "#!/bin/sh\necho \"$@\" > \"$(dirname \"$0\")/nix-was-given\"\n\
         echo 'the build said this' >&2\necho {}\n",
        built.display()
    );
    for (name, script) in [("ssh", NEARBY_SSH), ("nix", nix.as_str())] {
        let path = bin.join(name);
        executable(&path, script);
    }
    // The builder's evaluation read an input this machine alone holds.
    fs::write(bin.join("status"), "65").unwrap();
    let copy = folder.path().join("copy");
    fs::create_dir(&copy).unwrap();
    fs::write(copy.join("flake.nix"), "{ }").unwrap();
    fs::write(
        copy.join("flake.lock"),
        r#"{"nodes": {"root": {"inputs": {"mint": "mint"}},
            "mint": {"locked": {"type": "path", "path": "/nix/store/x-mint"}},
            "secrets": {"locked": {"type": "git", "url": "file:///home/s"}},
            "nixpkgs": {"locked": {"type": "github", "owner": "o"}}}}"#,
    )
    .unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    let out = folder.path().join("out");
    let flake = format!("path:{}", copy.display());
    // Its inputs can't go anywhere, so it builds here once the builder
    // reads one, only when asked to.
    let ran = there_command(&bin, &offload, folder.path())
        .args(["-L", "--here", "--out"])
        .arg(&out)
        .args([flake.as_str(), "packages.x.guide"])
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let given = fs::read_to_string(bin.join("ssh-was-given")).unwrap();
    assert!(given.contains("-e '/home/s'"), "{given}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("read mint, secrets, which this machine alone holds"),
        "{said}"
    );
    assert!(said.contains("the build said this"), "{said}");
    assert_eq!(fs::read_to_string(out.join("guide")).unwrap(), "a guide");

    // With nothing kept, a 65 is the build's own, and nothing is made here.
    fs::remove_file(copy.join("flake.lock")).unwrap();
    fs::remove_file(bin.join("nix-was-given")).unwrap();
    let ran = there_command(&bin, &offload, folder.path())
        .args(["-L", "--here", flake.as_str(), "packages.x.guide"])
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(65), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(!said.contains("alone holds"), "{said}");
    assert!(
        !fs::read_to_string(bin.join("nix-was-given"))
            .unwrap_or_default()
            .contains("build"),
        "it was built here"
    );
}

/// No builder standing changes what a flake takes from this machine, so
/// its refusal mustn't send a caller back to wait for one, as 75 does: it
/// sent a run of 93 checks round three times on 3 November.
#[test]
fn a_folder_whose_evaluation_reads_inputs_only_here_says_how_to_send_it_and_not_to_wait() {
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    for (name, script) in [("ssh", NEARBY_SSH), ("nix", "#!/bin/sh\nexit 1\n")] {
        executable(&bin.join(name), script);
    }
    let copy = folder.path().join("copy");
    fs::create_dir(&copy).unwrap();
    fs::write(copy.join("flake.nix"), "{ }").unwrap();
    fs::write(
        copy.join("flake.lock"),
        r#"{"nodes": {"mint": {"locked": {"type": "path", "path": "/nix/store/x-mint"}}}}"#,
    )
    .unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    fs::write(bin.join("status"), "65").unwrap();
    let flake = format!("path:{}", copy.display());
    let ran = there_command(&bin, &offload, folder.path())
        .args(["-L", flake.as_str(), "packages.x.guide"])
        .env("NIX_OFFLOAD_MORE_DIR", folder.path().join("no-second"))
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(ran.status.code(), Some(64), "{said}");
    assert!(bin.join("ssh-was-given").exists(), "sent first");
    assert!(
        said.contains("read mint, which this machine alone holds"),
        "{said}"
    );
    assert!(!said.contains("once a builder stands"), "{said}");
    assert!(
        said.contains("evaluate it here and give its derivations, or give --here"),
        "{said}"
    );
}

/// The home zone's lock names mint as a store path and the machine's
/// secrets as a repository here, and its machine reads only mint: on 10
/// November each change paid 25 minutes evaluating it here.
#[test]
fn a_folder_taking_a_store_path_sends_it_first_and_never_its_secrets() {
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    for (name, script) in [("ssh", NEARBY_SSH), ("nix", NEARBY_NIX)] {
        executable(&bin.join(name), script);
    }
    fs::write(bin.join("status"), "0").unwrap();
    let copy = folder.path().join("copy");
    fs::create_dir(&copy).unwrap();
    fs::write(copy.join("flake.nix"), "{ }").unwrap();
    fs::write(
        copy.join("flake.lock"),
        r#"{"nodes": {
            "mint": {"locked": {"type": "path", "path": "/nix/store/x-mint"},
                     "original": {"type": "path", "path": "/nix/store/x-mint"}},
            "secrets": {"locked": {"type": "git", "url": "file:///home/me/.secrets"},
                        "original": {"type": "git", "url": "file:///home/me/.secrets"}},
            "copied": {"locked": {"type": "path", "path": "/nix/store/y-secrets"},
                       "original": {"type": "git", "url": "file:///home/me/.secrets"}}}}"#,
    )
    .unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    let flake = format!("path:{}", copy.display());
    let ran = there_command(&bin, &offload, folder.path())
        .args(["-L", flake.as_str(), "packages.x.guide"])
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(ran.status.code(), Some(0), "{said}");
    let copied = fs::read_to_string(bin.join("nix-was-given")).unwrap();
    assert!(
        copied.contains("copy --to ssh-ng://nix-offload"),
        "{copied}"
    );
    assert!(copied.contains("/nix/store/x-mint"), "{copied}");
    assert!(
        !copied.contains("y-secrets"),
        "secrets' store copy went: {copied}"
    );
    assert!(!copied.contains(".secrets"), "the secrets went: {copied}");
    let given = fs::read_to_string(bin.join("ssh-was-given")).unwrap();
    assert!(given.contains("nix-offload-kept"), "{given}");
}

/// This machine's `nix-store`, holding the copy of what it's asked whose
/// hash names `framework`, and nothing else.
const HOLDING_FRAMEWORK: &str = r#"#!/bin/sh
echo "$@" >> "$(dirname "$0")/nix-store-was-given"
case "$1" in
--print-fixed-path) echo "/nix/store/$4-source" ;;
--check-validity) case "$2" in *framework*) exit 0 ;; *) exit 1 ;; esac ;;
esac
"#;

/// A lock may take a private repository with git, which the lent
/// builder can't fetch: on 15 November a flake's checks failed so there,
/// though this machine held the copy.
#[test]
fn a_private_repository_this_machine_holds_goes_ahead_as_its_copy() {
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    for (name, script) in [
        ("ssh", NEARBY_SSH),
        ("nix", NEARBY_NIX),
        ("nix-store", HOLDING_FRAMEWORK),
    ] {
        executable(&bin.join(name), script);
    }
    fs::write(bin.join("status"), "0").unwrap();
    let copy = folder.path().join("copy");
    fs::create_dir(&copy).unwrap();
    fs::write(copy.join("flake.nix"), "{ }").unwrap();
    fs::write(
        copy.join("flake.lock"),
        r#"{"nodes": {
            "framework": {"locked": {"type": "git", "narHash": "sha256-framework=",
                                      "url": "https://example.com/framework"},
                          "original": {"type": "git", "url": "https://example.com/framework"}},
            "unheld": {"locked": {"type": "git", "narHash": "sha256-unheld=",
                                   "url": "https://example.com/unheld"},
                       "original": {"type": "git", "url": "https://example.com/unheld"}}}}"#,
    )
    .unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    let flake = format!("path:{}", copy.display());
    let ran = there_command(&bin, &offload, folder.path())
        .args(["-L", flake.as_str(), "packages.x.guide"])
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(ran.status.code(), Some(0), "{said}");
    assert!(
        said.contains("sending /nix/store/sha256-framework=-source the flake takes"),
        "the held copy wasn't said to go: {said}"
    );
    let copied = fs::read_to_string(bin.join("nix-was-given")).unwrap();
    assert!(
        copied.contains("copy --to ssh-ng://nix-offload")
            && copied.contains("/nix/store/sha256-framework=-source"),
        "the held copy wasn't sent: {copied}"
    );
    assert!(
        !copied.contains("unheld"),
        "a copy this machine doesn't hold went: {copied}"
    );
}

#[test]
fn a_build_whose_builder_was_lost_is_sent_again_once_one_stands() {
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    // A lender runs, as this test does.
    fs::write(offload.join("lender"), format!("{}\n", std::process::id())).unwrap();
    stand_ins(folder.path(), 255);
    // Lost the first time, as a takeback's restart loses its tunnel.
    let ssh = folder.path().join("ssh");
    executable(
        &ssh,
        &SSH.replace(
            "exit \"$(cat \"$here/status\")\"",
            "echo x >> \"$here/tries\"; status=$(cat \"$here/status\"); \
             echo 0 > \"$here/status\"; exit \"$status\"",
        ),
    );
    let ran = there(folder.path(), &offload);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let tries = fs::read_to_string(folder.path().join("tries")).unwrap();
    assert_eq!(tries.lines().count(), 2, "sent again");
    assert!(
        !folder.path().join("nix-was-given").exists(),
        "never built here"
    );
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("waits for a builder to stand again"),
        "{said}"
    );
    // A builder that stayed up may finish what it was building, and the
    // build sent again then only waits on it, showing none of its log.
    assert!(said.contains("nix log"), "{said}");
}

#[test]
fn a_copy_up_that_loses_its_builder_is_cut_soon_and_sent_again_once_one_stands() {
    // On 13 November copies up to both lent builders stalled behind a full
    // uplink, each waited out the 60 s of keepalives the builder's ssh entry
    // gives before Nix said its daemon had gone, and the run ended there:
    // five lanes lost about 30 minutes each.
    let (ran, sshopts) = copied_after_a_loss("");
    // Nothing back from the builder for 15 s cuts the first copy, not 60.
    // An uplink that's lossy and full can stall a copy past 15 s and then
    // move it again, so the one sent again after a cut has a minute.
    assert_eq!(sshopts.len(), 2, "copied again: {sshopts:?}");
    assert!(
        sshopts[0].ends_with("-o ServerAliveInterval=5 -o ServerAliveCountMax=3")
            && sshopts[1].ends_with("-o ServerAliveInterval=5 -o ServerAliveCountMax=12"),
        "the copy sent again wasn't given a minute after the one cut: {sshopts:?}"
    );
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(said.contains("Nix daemon disconnected"), "{said}");
    assert!(
        said.contains("waits for a builder to stand again"),
        "{said}"
    );
    assert!(
        said.contains(
            "keepalive went unanswered, so a copy sent again in this run waits up to 60 s"
        ),
        "the run didn't say the copy sent again waits longer: {said}"
    );
    // Nothing was building there, so nothing goes on there.
    assert!(!said.contains("nix log"), "{said}");
}

#[test]
fn a_copy_up_whose_connection_was_reset_is_sent_again_no_more_patiently() {
    // A reset isn't a stall a longer keepalive outlasts.
    let (ran, sshopts) = copied_after_a_loss(
        "error: cannot open connection to remote store 'ssh-ng://x': Connection reset by peer",
    );
    assert_eq!(sshopts.len(), 2, "copied again: {sshopts:?}");
    assert!(
        sshopts
            .iter()
            .all(|given| given.ends_with("-o ServerAliveInterval=5 -o ServerAliveCountMax=3")),
        "a reset copy gave the next one longer: {sshopts:?}"
    );
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !said.contains("keepalive went unanswered"),
        "a reset was said to be an unanswered keepalive: {said}"
    );
}

#[test]
fn a_copy_up_refused_the_key_its_line_pins_is_sent_again() {
    // At 09:12 on 21 November a copy reached the builder vm-3's lender
    // had handed its name to at 09:08:59, and ssh refused its key. Nix
    // says nothing then that reads as a lost builder, so the run ended
    // with nothing built. The line here still pins the key refused, as it
    // does for a moment while the old builder still answers: it goes
    // again all the same, since each try pins only the line's key.
    let (ran, sshopts) = copied_after_a_loss(
        "Host key verification failed.\n\
         error: failed to start SSH master connection to 'nix-offload'",
    );
    assert_eq!(sshopts.len(), 2, "copied again: {sshopts:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("ssh couldn't verify the host key nix-offload showed"),
        "the run didn't say the key was refused: {said}"
    );
    assert!(
        !said.contains("ssh lost nix-offload"),
        "a refusal was said to be a lost builder: {said}"
    );
}

/// A run whose first copy up loses its builder, saying `said` as it does
/// (ssh's keepalive giving up where it's empty), once it has ended well
/// and been asked to build only what it was named, with what each copy
/// up's `NIX_SSHOPTS` said.
fn copied_after_a_loss(said: &str) -> (std::process::Output, Vec<String>) {
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    fs::write(offload.join("lender"), format!("{}\n", std::process::id())).unwrap();
    stand_ins(folder.path(), 0);
    fs::write(folder.path().join("says"), "/nix/store/aaaa-x.drv\n").unwrap();
    fs::write(folder.path().join("loses-copy"), said).unwrap();
    let ran = there_given(folder.path(), &offload, &["-L", "/nix/store/aaaa-x.drv"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(
        given_to(folder.path()),
        format!("nix-offload\n{BUILD} -L '/nix/store/aaaa-x.drv^*'\n"),
        "the run wasn't asked to build what it was named"
    );
    let sshopts = fs::read_to_string(folder.path().join("nix-sshopts")).unwrap();
    assert!(
        sshopts
            .lines()
            .all(|line| line.starts_with("-o BatchMode=yes -o StrictHostKeyChecking=yes ")),
        "a copy sent again may ask: {sshopts}"
    );
    (ran, sshopts.lines().map(str::to_owned).collect())
}

#[test]
fn a_run_that_gives_its_copy_longer_is_heard_ahead_of_the_cut() {
    // On 16 November a 267 MB copy up behind a full uplink was cut four
    // times at 15 s, the run's own ServerAliveCountMax read after the
    // copy's, where ssh keeps the first value it reads.
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    stand_ins(folder.path(), 0);
    fs::write(folder.path().join("says"), "/nix/store/aaaa-x.drv\n").unwrap();
    let ran = there_command(folder.path(), &offload, folder.path())
        .env("NIX_OFFLOAD_VM_DIR", "/nonexistent/nix-offload-vm")
        .env("NIX_SSHOPTS", "-o ServerAliveCountMax=40")
        .args(["-L", "/nix/store/aaaa-x.drv"])
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let sshopts = fs::read_to_string(folder.path().join("nix-sshopts")).unwrap();
    assert_eq!(
        sshopts.trim_end(),
        "-o BatchMode=yes -o StrictHostKeyChecking=yes -o ServerAliveCountMax=40 \
         -o ServerAliveInterval=5 -o ServerAliveCountMax=3",
        "never asking, then the run's own options, didn't come ahead of the copy's keepalive"
    );
}

#[test]
fn a_copys_ssh_is_told_never_to_ask_and_given_no_askpass() {
    // At 22:37 on 21 November something emptied /tmp under the copies
    // up, taking the host-key file each one's Nix had written there, and
    // each copy's ssh, with no tty, asked Joel through his askpass
    // whether to trust the builder: about 22 dialogs in six minutes.
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    stand_ins(folder.path(), 0);
    fs::write(folder.path().join("says"), "/nix/store/aaaa-x.drv\n").unwrap();
    let ran = there_command(folder.path(), &offload, folder.path())
        .env("NIX_OFFLOAD_VM_DIR", "/nonexistent/nix-offload-vm")
        .env("SSH_ASKPASS", folder.path().join("askpass"))
        .env("SSH_ASKPASS_REQUIRE", "force")
        .env("DISPLAY", ":0")
        .env_remove("NIX_SSHOPTS")
        .args(["-L", "/nix/store/aaaa-x.drv"])
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    // Each guard is checked on its own: BatchMode for the ssh Nix
    // starts, and an empty askpass for any ssh that never reads
    // NIX_SSHOPTS: SSH_ASKPASS_REQUIRE says never for its questions, and
    // an empty SSH_ASKPASS keeps its notices off the built-in askpass.
    let askpass = fs::read_to_string(folder.path().join("nix-askpass")).unwrap();
    assert!(
        !askpass.is_empty() && askpass.lines().all(|line| line == "[] never"),
        "a copy's ssh could ask Joel through an askpass: {askpass}"
    );
    let sshopts = fs::read_to_string(folder.path().join("nix-sshopts")).unwrap();
    assert!(
        sshopts
            .lines()
            .all(|line| line.starts_with("-o BatchMode=yes -o StrictHostKeyChecking=yes ")),
        "a copy up's ssh may ask, or trust a key it wasn't given: {sshopts}"
    );
}

/// ssh as a nearby machine answers: it adds its last two words to a
/// record, keeps whatever it was sent, and exits as `status` says.
const NEARBY_SSH: &str = r#"#!/bin/sh
here=$(dirname "$0")
while [ "$#" -gt 2 ]; do
  if [ "$1" = -E ]; then log=$2; fi
  shift
done
# A Mac's load, asked before it's sent anything: `load` when the test
# writes one, else a quiet one. Whom it was asked of is kept apart, so
# what tests count of the rest holds.
case "$2" in
  # Asked whether ssh reaches it, where its address doesn't answer:
  # only when the test says ssh's own entry does.
  true)
    echo "$1" >> "$here/reach-was-asked"
    [ -e "$here/ssh-reaches" ]
    exit ;;
  *"sysctl -n vm.loadavg hw.ncpu"*)
    echo "$1" >> "$here/load-was-asked"
    # A hold written while the Mac's room is read, when the test says one.
    if [ -e "$here/held-as-asked" ]; then
      mkdir -p "$here/../nix-offload"
      cp "$here/held-as-asked" "$here/../nix-offload/nearby-held"
    fi
    cat "$here/load" 2>/dev/null || printf '{ 1.00 1.00 1.00 }\n12\n0\n80 0 60\n'
    exit 0 ;;
esac
printf '%s\n%s\n' "$1" "$2" >> "$here/ssh-was-given"
cat >> "$here/received"
echo "Transferred: sent 3812, received 9 bytes, in 1.0 seconds" > "$log"
case "$2" in
  *"nix build"*)
    cat "$here/prints" 2>/dev/null
    if [ -e "$here/says" ]; then cat "$here/says" >&2; fi
    # A build failing ends 3, or as `build-fails` says: a status, or
    # killed by a signal.
    if [ -e "$here/build-fails" ]; then
      case "$(cat "$here/build-fails")" in
        '') exit 3 ;;
        killed) kill -KILL $$ ;;
        *) exit "$(cat "$here/build-fails")" ;;
      esac
    fi ;;
esac
exit "$(cat "$here/status")"
"#;

/// nix as it runs here: it adds its arguments to a record, and a build
/// ends as `here-ends` says when the test writes one.
const NEARBY_NIX: &str = r#"#!/bin/sh
echo "$@" >> "$(dirname "$0")/nix-was-given"
case " $* " in
  *" build "*)
    if [ -e "$(dirname "$0")/here-ends" ]; then exit "$(cat "$(dirname "$0")/here-ends")"; fi ;;
esac
"#;

#[test]
fn a_nearby_machine_is_sent_a_folder_flake_and_builds_its_systems() {
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    for (name, script) in [("ssh", NEARBY_SSH), ("nix", NEARBY_NIX)] {
        let path = bin.join(name);
        executable(&path, script);
    }
    fs::write(bin.join("status"), "0").unwrap();
    let zone = folder.path().join("zone");
    fs::create_dir(&zone).unwrap();
    fs::write(zone.join("flake.nix"), "{ }").unwrap();
    fs::write(
        zone.join("flake.lock"),
        r#"{"nodes": {"mint": {"locked": {"type": "path", "path": "/nix/store/abc-mint"}}}}"#,
    )
    .unwrap();
    std::os::unix::fs::symlink("/nix/store/built", zone.join("result")).unwrap();
    // Something that answers, as the nearby machine's ssh would.
    let listening = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let config = folder.path().join("config/nix-offload");
    fs::create_dir_all(&config).unwrap();
    fs::write(
        config.join("nearby"),
        format!("{} mac aarch64-darwin\n", listening.local_addr().unwrap()),
    )
    .unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    let flake = format!("path:{}", zone.display());
    let ran = there_command(&bin, &offload, folder.path())
        .args([
            "-L",
            "--here",
            &flake,
            "checks.aarch64-darwin.a",
            "checks.x86_64-linux.b",
        ])
        .env("XDG_CONFIG_HOME", folder.path().join("config"))
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains(
            "mac has room, at 80% free and 0 swap-outs over 60 s and load 1.0 over a minute \
             and 1.0 over five on 12 processors"
        ),
        "a Mac sent its part didn't say the load it went at: {said}"
    );

    let given = fs::read_to_string(bin.join("ssh-was-given")).unwrap();
    let given: Vec<&str> = given.lines().collect();
    assert_eq!(
        given.len(),
        4,
        "one ssh to send it, one to build: {given:?}"
    );
    assert_eq!((given[0], given[2]), ("mac", "mac"));
    assert!(
        given[1].contains("tar -xzf - -C .cache/nix-offload/there/"),
        "{given:?}"
    );
    // Held to velocity's terms of 1 December for the Mac: 4 cores in all,
    // as 2 jobs of 2, no builder of its own, and its Nix client reniced.
    let far = within_far(given[3]);
    let bounded =
        format!("{BUILD} -L --cores 2 --max-jobs 2 --builders '' 'path:.#checks.aarch64-darwin.a'");
    assert!(
        far.contains("renice -n 19 -p $$ >/dev/null 2>&1; cd .cache/nix-offload/there/")
            && far.contains(&format!("{bounded}; ended=$?")),
        "the Mac's build ran unbounded or its client wasn't reniced: {given:?}"
    );
    let sent = Command::new("tar")
        .arg("-tzf")
        .arg(bin.join("received"))
        .output()
        .unwrap();
    let sent = String::from_utf8_lossy(&sent.stdout);
    assert!(sent.lines().any(|name| name == "./flake.nix"), "{sent}");
    assert!(
        !sent.contains("result"),
        "a build's link stays here: {sent}"
    );

    assert_eq!(
        fs::read_to_string(bin.join("nix-was-given")).unwrap(),
        format!(
            "copy --no-check-sigs --to ssh-ng://mac /nix/store/abc-mint\n\
             build --no-link --max-silent-time 3600 -L {flake}#checks.x86_64-linux.b\n"
        ),
        "the pinned input goes to it, and the rest builds here"
    );
    let journal = fs::read_to_string(folder.path().join("nix-offload/there.jsonl")).unwrap();
    let lines: Vec<serde_json::Value> = journal
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(lines[0]["on"], "mac");
    assert_eq!(lines[0]["sent"], 2 * 3812);
    assert_eq!(lines[0]["attributes"][0], "checks.aarch64-darwin.a");
    assert!(lines[1]["on"].is_null());
    assert!(
        !bin.join("reach-was-asked").exists(),
        "ssh was asked whether it reaches a machine whose address answers"
    );
}

/// How a run naming a Mac's check and a Linux one is set up: the machine
/// nearby, as its `nearby` line names it, whose ssh is `NEARBY_SSH`
/// answering `load`; its builds failing when `fails`; built here when
/// `here`, else beside a lent builder; and a caller that asked the Mac's
/// room already when `asked_already`; with its machines nearby held, as
/// `held` says why, when it says one.
struct Asking {
    nearby: &'static str,
    load: &'static str,
    fails: bool,
    here: bool,
    asked_already: bool,
    held: Option<&'static str>,
    /// What the Mac's Nix says as it builds.
    says: Option<&'static str>,
    /// How a build here ends, when it fails.
    here_ends: Option<&'static str>,
    /// The Mac's system its check is named for.
    system: &'static str,
    /// Why its machines nearby are held, written as the Mac's room is read.
    held_as_asked: Option<&'static str>,
    /// How ssh ends a build that fails, as `build-fails` says, when not 3.
    fails_as: Option<&'static str>,
    /// The key the grant beside the hold names, ending ten minutes on, and
    /// the key the run carries, if any.
    grant: Option<(&'static str, Option<&'static str>)>,
}

/// A busy Mac's load, as its `sysctl` says it.
const BUSY: &str = "{ 20.00 60.00 80.00 }\n12\n";

/// A quiet Mac's load, with four fifths of its memory free and nothing
/// swapped.
const QUIET: &str = "{ 1.00 1.00 1.00 }\n12\n0\n80 0 60\n";

impl Default for Asking {
    fn default() -> Self {
        Self {
            nearby: "mac aarch64-darwin",
            load: QUIET,
            fails: false,
            here: false,
            asked_already: false,
            held: None,
            says: None,
            here_ends: None,
            system: "aarch64-darwin",
            held_as_asked: None,
            fails_as: None,
            grant: None,
        }
    }
}

/// What a run set up by [`Asking`] did: how it ended, what it said, what
/// ssh and nix were given, and whom ssh asked a load of.
struct Named {
    ran: std::process::Output,
    said: String,
    given: String,
    built: String,
    asked: String,
}

impl Named {
    /// What ssh took to `host`, each its last word.
    fn to(&self, host: &str) -> Vec<&str> {
        self.given
            .lines()
            .collect::<Vec<_>>()
            .chunks(2)
            .filter(|pair| pair[0] == host)
            .map(|pair| pair[1])
            .collect()
    }
}

fn named_for_a_mac(asking: &Asking) -> Named {
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    for (name, script) in [("ssh", NEARBY_SSH), ("nix", NEARBY_NIX)] {
        executable(&bin.join(name), script);
    }
    fs::write(bin.join("status"), "0").unwrap();
    fs::write(bin.join("load"), asking.load).unwrap();
    if asking.fails {
        fs::write(bin.join("build-fails"), asking.fails_as.unwrap_or_default()).unwrap();
    }
    if let Some(says) = asking.says {
        fs::write(bin.join("says"), says).unwrap();
    }
    if let Some(ends) = asking.here_ends {
        fs::write(bin.join("here-ends"), ends).unwrap();
    }
    if let Some(why) = asking.held_as_asked {
        fs::write(bin.join("held-as-asked"), why).unwrap();
    }
    let zone = folder.path().join("zone");
    fs::create_dir(&zone).unwrap();
    fs::write(zone.join("flake.nix"), "{ }").unwrap();
    let listening = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let config = folder.path().join("config/nix-offload");
    fs::create_dir_all(&config).unwrap();
    // Each machine nearby, one a line, answers at the one address.
    let address = listening.local_addr().unwrap();
    let listed = asking.nearby.replace('\n', &format!("\n{address} "));
    fs::write(config.join("nearby"), format!("{address} {listed}\n")).unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    if !asking.here {
        fs::write(offload.join("store"), STORE).unwrap();
    }
    let flake = format!("path:{}", zone.display());
    let mut command = there_command(&bin, &offload, folder.path());
    if asking.here {
        command.arg("--here");
    }
    if asking.asked_already {
        command.env("NIX_OFFLOAD_MAC_ROOM_ASKED", "1");
    }
    if let Some(why) = asking.held {
        fs::create_dir_all(folder.path().join("nix-offload")).unwrap();
        fs::write(folder.path().join("nix-offload/nearby-held"), why).unwrap();
    }
    // A key from whatever runs the tests never reaches the run.
    command.env_remove("NIX_OFFLOAD_MAC_GRANT");
    if let Some((named, key)) = asking.grant {
        let until = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
            + 600;
        fs::write(
            grant_folder(folder.path()).join("grant"),
            format!("{named} {until}\n"),
        )
        .unwrap();
        if let Some(key) = key {
            command.env("NIX_OFFLOAD_MAC_GRANT", key);
        }
    }
    let mac = format!("checks.{}.a", asking.system);
    let ran = command
        .args([&flake, &mac, "checks.x86_64-linux.b"])
        .env("XDG_CONFIG_HOME", folder.path().join("config"))
        .output()
        .unwrap();
    let read = |name: &str| fs::read_to_string(bin.join(name)).unwrap_or_default();
    Named {
        said: String::from_utf8_lossy(&ran.stderr).into_owned(),
        ran,
        given: read("ssh-was-given"),
        built: read("nix-was-given"),
        asked: read("load-was-asked"),
    }
}

#[test]
fn a_mac_nearby_busy_for_minutes_is_sent_none_of_what_was_named_for_it() {
    // On 17 November checks named for a Mac went to it while it had been
    // past three a processor for minutes, since only a changed run asked
    // its room; its five-minute load was 36 to 64 on 12 processors.
    let named = named_for_a_mac(&Asking {
        load: BUSY,
        ..Asking::default()
    });
    let said = &named.said;
    assert_eq!(
        named.ran.status.code(),
        Some(75),
        "what waits for the busy Mac wasn't said to: {said}"
    );
    assert!(
        said.contains(
            "mac has no room, at load 20.0 over a minute and 60.0 over five on 12 processors"
        ),
        "it didn't say the load the Mac's part waited at: {said}"
    );
    assert_eq!(
        named.asked, "mac\n",
        "the Mac's room wasn't asked once: {said}"
    );
    assert!(
        named.to("mac").is_empty(),
        "the busy Mac was sent something: {:?}",
        named.to("mac")
    );
    assert!(
        named.given.contains("checks.x86_64-linux.b")
            && !named.given.contains("checks.aarch64-darwin.a"),
        "Linux's check didn't go to the lent builder, or the Mac's did: {}",
        named.given
    );
}

// Round -000001 of 1 December: only an aarch64-darwin machine was asked
// its room, though every Mac is held to velocity's terms.
#[test]
fn a_mac_nearby_building_for_intel_alone_is_asked_its_room_too() {
    let named = named_for_a_mac(&Asking {
        nearby: "mac x86_64-darwin",
        system: "x86_64-darwin",
        load: BUSY,
        ..Asking::default()
    });
    let said = &named.said;
    assert_eq!(
        named.asked, "mac\n",
        "an Intel Mac's room wasn't asked once: {said}"
    );
    assert_eq!(
        named.ran.status.code(),
        Some(75),
        "what waits for the busy Intel Mac wasn't said to: {said}"
    );
    assert!(
        named.to("mac").is_empty(),
        "the busy Intel Mac was sent something: {:?}",
        named.to("mac")
    );
}

// Round -000001 of 1 December: the hold was read only before the
// minute's reading of a Mac's room, so one written over it let the run
// build there.
#[test]
fn a_hold_written_as_a_macs_room_is_read_sends_it_nothing() {
    let named = named_for_a_mac(&Asking {
        held_as_asked: Some("velocity holds the Mac's builds\n"),
        ..Asking::default()
    });
    let said = &named.said;
    // A Mac with room is read twice, a minute apart, before the hold is
    // read again.
    assert_eq!(
        named.asked, "mac\nmac\n",
        "the Mac's room wasn't read twice: {said}"
    );
    assert!(
        said.contains("but machines nearby are held now (velocity holds the Mac's builds)"),
        "it didn't say the Mac was held as its part was sent: {said}"
    );
    assert!(
        named.to("mac").is_empty(),
        "a Mac held as its room was read was sent something: {:?}",
        named.to("mac")
    );
    assert_eq!(
        named.ran.status.code(),
        Some(75),
        "what waits for the held Mac wasn't said to: {said}"
    );
}

#[test]
fn a_held_mac_nearby_is_sent_nothing_nor_asked_its_room() {
    // From 21:54 on 30 November, under velocity's hold on a Mac's builds,
    // four changed-checks runs from peers' trees each sent a Mac 29
    // checks, since only the merge net's own runs kept to the hold.
    let named = named_for_a_mac(&Asking {
        held: Some("velocity holds the Mac's builds\n"),
        ..Asking::default()
    });
    let said = &named.said;
    assert_eq!(
        named.ran.status.code(),
        Some(69),
        "a run that left the held Mac's check unbuilt didn't say so: {said}"
    );
    let owed = "which is held, so it's left unbuilt, owed for when it isn't";
    assert!(
        said.lines()
            .any(|line| line.contains("checks.aarch64-darwin.a") && line.contains(owed)),
        "the held Mac's check wasn't said to be owed: {said}"
    );
    assert!(
        named.given.lines().all(|line| line != "mac"),
        "the held Mac was reached: {}",
        named.given
    );
    assert_eq!(named.asked, "", "the held Mac was asked its room: {said}");
    assert!(
        said.contains(
            "machines nearby are held (velocity holds the Mac's builds), so none is sent \
             anything"
        ),
        "it didn't say the machines nearby were held, and why: {said}"
    );
    assert!(
        named.given.contains("checks.x86_64-linux.b")
            && !named.given.contains("checks.aarch64-darwin.a"),
        "Linux's check didn't go to the lent builder, or the Mac's did: {}",
        named.given
    );
}

/// A grant's key, as long as a grant's key must be.
const KEY: &str = "0123456789abcdef0123456789abcdef";

// Velocity's ruling of 1 December: a grant names one run. That morning a
// hold lifted for one run let another session's run past it too, which
// sent a Mac 30 checks no grant covered.
#[test]
fn a_held_mac_nearby_takes_the_run_its_grant_names_alone() {
    let named = named_for_a_mac(&Asking {
        held: Some("velocity holds the Mac's builds\n"),
        grant: Some((KEY, Some(KEY))),
        ..Asking::default()
    });
    let said = &named.said;
    assert!(
        said.contains("but this run's grant lets it past the hold until "),
        "it didn't say the grant let it past the hold: {said}"
    );
    assert_eq!(
        named.asked, "mac\nmac\n",
        "the granted run didn't read the Mac's room as any run does: {said}"
    );
    assert!(
        named
            .to("mac")
            .iter()
            .any(|sent| sent.contains("nix build") && sent.contains("checks.aarch64-darwin.a")),
        "the granted run's Mac part wasn't sent the Mac: {said}"
    );
    assert_eq!(
        named.ran.status.code(),
        Some(0),
        "the granted run failed: {said}"
    );

    let another = named_for_a_mac(&Asking {
        held: Some("velocity holds the Mac's builds\n"),
        grant: Some(("fedcba9876543210fedcba9876543210", Some(KEY))),
        ..Asking::default()
    });
    let said = &another.said;
    assert!(
        another.asked.is_empty() && another.given.lines().all(|line| line != "mac"),
        "a run another's grant names reached the held Mac: {said}"
    );
    assert!(
        said.contains("velocity holds the Mac's builds, and the grant names another run"),
        "it didn't say why its key wasn't let past the hold: {said}"
    );

    // Round -000006's C, the 07:29 case: a run carrying no key, while a
    // grant for another run stands, is held, the Mac neither asked its
    // room nor sent anything.
    let keyless = named_for_a_mac(&Asking {
        held: Some("velocity holds the Mac's builds\n"),
        grant: Some((KEY, None)),
        ..Asking::default()
    });
    let said = &keyless.said;
    assert!(
        keyless.asked.is_empty() && keyless.given.lines().all(|line| line != "mac"),
        "a run carrying no key reached the held Mac beside another's grant: {said}"
    );
    assert!(
        !said.contains("grant lets it past"),
        "a run carrying no key was said to be let past the hold: {said}"
    );

    // Round -000006's A: a grant lets its run past the hold to a Mac
    // alone; any other machine nearby stays held. Round -000011's C: with
    // a Mac beside it, so the grant is shown taken.
    let other = named_for_a_mac(&Asking {
        nearby: "mac aarch64-darwin\nbox x86_64-linux",
        here: true,
        held: Some("velocity holds the Mac's builds\n"),
        grant: Some((KEY, Some(KEY))),
        ..Asking::default()
    });
    assert!(
        other.to("box").is_empty(),
        "a grant let its run past the hold to a machine nearby that isn't a Mac: {}",
        other.said
    );
    assert!(
        other
            .to("mac")
            .iter()
            .any(|sent| sent.contains("nix build") && sent.contains("checks.aarch64-darwin.a")),
        "the granted run's Mac part wasn't sent the Mac beside the box: {}",
        other.said
    );
}

#[test]
fn a_busy_mac_nearby_told_to_build_here_leaves_all_of_it_here() {
    // Asked to build here, what the Mac was to take builds here with the
    // rest, as Nix here may have builders of its own.
    let named = named_for_a_mac(&Asking {
        load: BUSY,
        here: true,
        ..Asking::default()
    });
    assert_eq!(named.ran.status.code(), Some(0), "{}", named.said);
    assert!(
        named.to("mac").is_empty(),
        "the busy Mac was sent something: {:?}",
        named.to("mac")
    );
    assert!(
        named.built.contains("checks.aarch64-darwin.a")
            && named.built.contains("checks.x86_64-linux.b"),
        "what was asked wasn't all built here: {}",
        named.built
    );
}

#[test]
fn a_mac_nearby_asked_before_its_gate_evaluated_is_asked_again_as_its_part_is_sent() {
    // A gate's own comparison asked the Mac before it began, minutes
    // before its part is sent, and the Mac has grown busy since.
    let named = named_for_a_mac(&Asking {
        load: BUSY,
        here: true,
        asked_already: true,
        ..Asking::default()
    });
    assert_eq!(
        named.asked, "mac\n",
        "the Mac wasn't asked its room once as its part was sent: {}",
        named.said
    );
    assert!(
        named
            .said
            .contains("so it's sent none of what it was to take"),
        "the Mac wasn't held as its part was sent: {}",
        named.said
    );
    assert!(
        !named
            .to("mac")
            .iter()
            .any(|said| said.contains("nix build")),
        "a Mac busy as its part was sent was sent it: {}",
        named.said
    );
    // With a lent builder, which can't build a Mac's, it waits for the Mac
    // unbuilt rather than failed, so a gate doesn't count it as the change
    // breaking the Mac.
    let lent = named_for_a_mac(&Asking {
        load: BUSY,
        asked_already: true,
        ..Asking::default()
    });
    assert_eq!(
        lent.ran.status.code(),
        Some(75),
        "a Mac busy as its part was sent failed the run: {}",
        lent.said
    );
}

#[test]
fn a_linux_part_a_mac_has_no_builder_for_is_left_unbuilt_rather_than_failed() {
    // Velocity's terms of 1 December give the Mac no Linux builder, so a
    // Mac check whose Linux part no cache holds fails there in Nix's words.
    let named = named_for_a_mac(&Asking {
        fails: true,
        here: true,
        says: Some(
            "error: Cannot build '/nix/store/abc-part.drv'.\n       Reason: required system \
             or feature not available\n       Required system: 'aarch64-linux' with \
             features {}\n",
        ),
        ..Asking::default()
    });
    let said = &named.said;
    assert_eq!(named.ran.status.code(), Some(75), "{said}");
    assert!(
        said.contains("Required system: 'aarch64-linux'")
            && said.contains(
                "mac builds none of a Mac's Linux part by velocity's terms, and no cache holds \
                 the one checks.aarch64-darwin.a needs, so it's left unbuilt rather than failed"
            ),
        "Nix's words weren't passed on, or the part wasn't said to be left unbuilt: {said}"
    );

    // Any other failure is the build's own.
    let named = named_for_a_mac(&Asking {
        fails: true,
        here: true,
        says: Some("error: builder for '/nix/store/abc-part.drv' failed with exit code 1\n"),
        ..Asking::default()
    });
    assert_eq!(named.ran.status.code(), Some(3), "{}", named.said);

    // What's built here failing is the run's failure, the Mac's part left
    // unbuilt or not.
    let named = named_for_a_mac(&Asking {
        fails: true,
        here: true,
        says: Some("       Required system: 'aarch64-linux' with features {}\n"),
        here_ends: Some("4"),
        ..Asking::default()
    });
    assert_eq!(
        named.ran.status.code(),
        Some(4),
        "a part built here that failed was hidden by the Mac's left unbuilt: {}",
        named.said
    );
}

// Round -000001's F28, pinned by -000018's A: ssh's own 255, or an ssh
// killed by a signal, is a Mac gone, however much of a Linux part its Nix
// said before it went, so it's never read as that part left unbuilt.
#[test]
fn a_mac_gone_after_saying_a_linux_part_is_unreached_not_left_unbuilt() {
    for ends in ["255", "killed"] {
        let named = named_for_a_mac(&Asking {
            fails: true,
            fails_as: Some(ends),
            says: Some("       Required system: 'aarch64-linux' with features {}\n"),
            ..Asking::default()
        });
        let said = &named.said;
        assert!(
            said.contains("ssh couldn't reach mac, so what it takes goes the other way"),
            "a Mac whose ssh ended {ends} wasn't read as unreached: {said}"
        );
        assert!(
            !said.contains("left unbuilt rather than failed"),
            "a Mac whose ssh ended {ends} was read as its Linux part left unbuilt: {said}"
        );
    }
}

#[test]
fn a_machine_nearby_that_builds_for_no_mac_isnt_asked_its_room() {
    let named = named_for_a_mac(&Asking {
        nearby: "box x86_64-linux",
        load: BUSY,
        here: true,
        ..Asking::default()
    });
    assert_eq!(
        named.asked, "",
        "a machine that builds no Mac's was asked its room: {}",
        named.said
    );
    assert!(
        named
            .to("box")
            .iter()
            .any(|said| said.contains("nix build")),
        "the machine nearby wasn't sent its part: {}",
        named.said
    );
    // Velocity's terms are the Mac's, so a Linux machine nearby isn't held
    // to them, and its failing isn't read as a Mac's Linux part.
    assert!(
        !named
            .to("box")
            .iter()
            .any(|said| said.contains("--builders ''") || said.contains("--cores 2")),
        "a Linux machine nearby was held to the Mac's terms: {}",
        named.said
    );
    let named = named_for_a_mac(&Asking {
        nearby: "box x86_64-linux",
        fails: true,
        here: true,
        says: Some("       Required system: 'aarch64-linux' with features {}\n"),
        ..Asking::default()
    });
    assert_eq!(
        named.ran.status.code(),
        Some(3),
        "a Linux machine nearby failing was left unbuilt as a Mac's Linux part: {}",
        named.said
    );
}

#[test]
fn a_part_a_mac_nearby_fails_says_whose_it_was_and_what_it_held() {
    // A Mac's checks once failed a run with nothing said of which or why.
    let named = named_for_a_mac(&Asking {
        fails: true,
        here: true,
        ..Asking::default()
    });
    let said = &named.said;
    assert_eq!(named.ran.status.code(), Some(3), "{said}");
    assert!(
        said.contains("mac's part, checks.aarch64-darwin.a, ended 3"),
        "the failed part wasn't named: {said}"
    );
}

/// ssh to a Mac nearby that refuses this machine's key, before any
/// command runs.
const REFUSED_SSH: &str = r#"#!/bin/sh
here=$(dirname "$0")
while [ "$#" -gt 2 ]; do shift; done
printf '%s\n%s\n' "$1" "$2" >> "$here/ssh-was-given"
echo "joel@mac: Permission denied (publickey)." >&2
exit 255
"#;

#[test]
fn a_mac_nearby_that_refuses_ssh_is_said_to_be_out_of_reach_not_quiet() {
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    for (name, script) in [("ssh", REFUSED_SSH), ("nix", NEARBY_NIX)] {
        executable(&bin.join(name), script);
    }
    let zone = folder.path().join("zone");
    fs::create_dir(&zone).unwrap();
    fs::write(zone.join("flake.nix"), "{ }").unwrap();
    let listening = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let config = folder.path().join("config/nix-offload");
    fs::create_dir_all(&config).unwrap();
    fs::write(
        config.join("nearby"),
        format!("{} mac aarch64-darwin\n", listening.local_addr().unwrap()),
    )
    .unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    let ran = there_command(&bin, &offload, folder.path())
        .args([
            "--here",
            &format!("path:{}", zone.display()),
            "checks.aarch64-darwin.a",
        ])
        .env("XDG_CONFIG_HOME", folder.path().join("config"))
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("ssh couldn't reach mac to ask its load, so it's sent none"),
        "a refused ssh read as a quiet Mac: {said}"
    );
    let given = fs::read_to_string(bin.join("ssh-was-given")).unwrap_or_default();
    assert!(
        !given.contains("tar -xzf") && !given.contains("nix build"),
        "the Mac that refused ssh was sent its part: {given}"
    );
}

/// ssh as a nearby machine that can't resolve names answers: it adds
/// what it was asked to a record and fails any fetch, as one whose
/// resolver is down does. It says a quiet load, kept apart, as a Mac
/// with no resolver still can.
const BLIND_SSH: &str = r#"#!/bin/sh
here=$(dirname "$0")
while [ "$#" -gt 2 ]; do shift; done
case "$2" in
  true) exit 255 ;;
  *"sysctl -n vm.loadavg hw.ncpu"*)
    echo "$1" >> "$here/load-was-asked"
    printf '{ 1.00 1.00 1.00 }\n12\n0\n80 0 60\n'
    exit 0 ;;
esac
printf '%s\n%s\n' "$1" "$2" >> "$here/ssh-was-given"
case "$2" in
  *"flake metadata"*)
    echo "error: Could not resolve host: github.com" >&2
    exit 1 ;;
esac
exit 0
"#;

#[test]
fn a_nearby_machine_that_cant_fetch_the_flake_builds_none_of_it() {
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    for (name, script) in [("ssh", BLIND_SSH), ("nix", NEARBY_NIX)] {
        executable(&bin.join(name), script);
    }
    let listening = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let config = folder.path().join("config/nix-offload");
    fs::create_dir_all(&config).unwrap();
    fs::write(
        config.join("nearby"),
        format!("{} mac aarch64-darwin\n", listening.local_addr().unwrap()),
    )
    .unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    let ran = there_command(&bin, &offload, folder.path())
        .args([
            "--here",
            "github:owner/repo/abc",
            "checks.aarch64-darwin.a",
            "checks.x86_64-linux.b",
        ])
        .env("XDG_CONFIG_HOME", folder.path().join("config"))
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let given = fs::read_to_string(bin.join("ssh-was-given")).unwrap();
    assert_eq!(
        given.lines().count(),
        2,
        "asked to fetch, never to build: {given}"
    );
    assert!(
        !given.contains("nix build"),
        "nothing built where the flake can't be fetched: {given}"
    );
    assert_eq!(
        fs::read_to_string(bin.join("nix-was-given")).unwrap(),
        "build --no-link --max-silent-time 3600 github:owner/repo/abc#checks.x86_64-linux.b \
         github:owner/repo/abc#checks.aarch64-darwin.a\n",
        "what it took goes the other way, with the rest"
    );
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("couldn't fetch github:owner/repo/abc"),
        "{said}"
    );
}

/// What only the Mac builds waits for it rather than failing elsewhere:
/// on 15 November a gate's checks for a Mac went to the lent builder when
/// the Mac couldn't be sent them, and 22 failed there for want of one.
#[test]
fn what_only_a_nearby_machine_builds_waits_for_it_rather_than_go_to_the_lent_builder() {
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    for (name, script) in [("ssh", BLIND_SSH), ("nix", NEARBY_NIX)] {
        executable(&bin.join(name), script);
    }
    let listening = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let config = folder.path().join("config/nix-offload");
    fs::create_dir_all(&config).unwrap();
    fs::write(
        config.join("nearby"),
        format!("{} mac aarch64-darwin\n", listening.local_addr().unwrap()),
    )
    .unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    let ran = there_command(&bin, &offload, folder.path())
        .args([
            "github:owner/repo/abc",
            "checks.aarch64-darwin.a",
            "checks.x86_64-linux.b",
        ])
        .env("XDG_CONFIG_HOME", folder.path().join("config"))
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(
        ran.status.code(),
        Some(75),
        "what waits for the Mac wasn't said to: {said}"
    );
    assert!(
        said.contains("no lent builder builds 1 of what mac nearby was to take, so it waits"),
        "it didn't say what waits: {said}"
    );
    let given = fs::read_to_string(bin.join("ssh-was-given")).unwrap();
    assert!(
        given.contains("checks.x86_64-linux.b") && !given.contains("checks.aarch64-darwin.a"),
        "the Mac's check went to the lent builder, or Linux's didn't: {given}"
    );
}

/// ssh to a machine nearby that refuses this machine's key: it answers
/// what it's asked, but a folder sent it is refused unread, as ssh is
/// refused before any command runs.
const REFUSING_SSH: &str = r#"#!/bin/sh
while [ "$#" -gt 2 ]; do shift; done
case "$2" in
  *"sysctl -n vm.loadavg hw.ncpu"*)
    printf '{ 1.00 1.00 1.00 }\n12\n0\n80 0 60\n' ;;
  *"tar -xzf"*)
    echo "joel@mac: Permission denied (publickey)." >&2
    exit 255 ;;
esac
exit 0
"#;

#[test]
fn a_folder_ssh_is_refused_names_ssh_rather_than_tar() {
    // On 15 November a Mac refused a gate's key, and what was said was
    // that tar couldn't pack the tree, since its pipe had closed. The
    // Mac says it has room, so the send is the first ssh refused.
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    for (name, script) in [("ssh", REFUSING_SSH), ("nix", NEARBY_NIX)] {
        executable(&bin.join(name), script);
    }
    let zone = folder.path().join("zone");
    fs::create_dir(&zone).unwrap();
    fs::write(zone.join("flake.nix"), "{ }").unwrap();
    fs::write(zone.join("flake.lock"), r#"{"nodes": {}}"#).unwrap();
    // Past what a pipe holds, even packed, so tar is left writing to
    // nobody once ssh is refused.
    let mut noise = Vec::with_capacity(1 << 20);
    let mut seed: u32 = 1;
    for _ in 0..(1 << 20) {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        noise.push(seed.to_be_bytes()[0]);
    }
    fs::write(zone.join("noise"), noise).unwrap();
    let listening = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let config = folder.path().join("config/nix-offload");
    fs::create_dir_all(&config).unwrap();
    fs::write(
        config.join("nearby"),
        format!("{} mac aarch64-darwin\n", listening.local_addr().unwrap()),
    )
    .unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    let ran = there_command(&bin, &offload, folder.path())
        .args([
            &format!("path:{}", zone.display()),
            "checks.aarch64-darwin.a",
        ])
        .env("XDG_CONFIG_HOME", folder.path().join("config"))
        .env("NIX_OFFLOAD_MAC_ROOM_ASKED", "1")
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("ssh couldn't reach mac to send it"),
        "ssh's refusal wasn't named: {said}"
    );
    assert!(
        !said.contains("couldn't pack"),
        "tar was blamed for ssh's refusal: {said}"
    );
}

/// nix as it runs here beside a nearby machine that signs: it adds its
/// arguments to a record, says the paths there are as `info` holds, and
/// trusts the key named `mac-1`.
const SIGNING_NIX: &str = r#"#!/bin/sh
here=$(dirname "$0")
echo "$@" >> "$here/nix-was-given"
case "$1" in
  path-info) cat "$here/info" ;;
  config) echo "cache.nixos.org-1:AAAA= mac-1:BBBB=" ;;
esac
"#;

/// Builds `checks.aarch64-darwin.a` on a nearby machine, printing its
/// output paths, where that path there carries `signatures`, and gives
/// what it said and what this machine's nix was given.
fn printed_from_nearby(signatures: &str) -> (std::process::Output, String) {
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    for (name, script) in [("ssh", NEARBY_SSH), ("nix", SIGNING_NIX)] {
        executable(&bin.join(name), script);
    }
    fs::write(bin.join("status"), "0").unwrap();
    fs::write(bin.join("prints"), "/nix/store/aaaa-a\n").unwrap();
    fs::write(
        bin.join("info"),
        format!(r#"{{"/nix/store/aaaa-a": {{"narSize": 1, "signatures": {signatures}}}}}"#),
    )
    .unwrap();
    let listening = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let config = folder.path().join("config/nix-offload");
    fs::create_dir_all(&config).unwrap();
    fs::write(
        config.join("nearby"),
        format!("{} mac aarch64-darwin\n", listening.local_addr().unwrap()),
    )
    .unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    let ran = there_command(&bin, &offload, folder.path())
        .args([
            "--print-out-paths",
            "--here",
            "github:owner/repo/abc",
            "checks.aarch64-darwin.a",
        ])
        .env("XDG_CONFIG_HOME", folder.path().join("config"))
        .output()
        .unwrap();
    let given = fs::read_to_string(bin.join("nix-was-given")).unwrap_or_default();
    (ran, given)
}

// Once Nix here trusts no account (ISXEG8's N5), nothing comes into this
// store unchecked: what a nearby machine built comes back only signed by a
// key Nix here trusts.
#[test]
fn what_a_nearby_machine_signed_with_a_trusted_key_comes_back_checked() {
    let (ran, given) = printed_from_nearby(r#"["mac-1:c2ln"]"#);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "/nix/store/aaaa-a\n");
    assert!(
        given
            .lines()
            .any(|call| call == "copy --from ssh-ng://mac /nix/store/aaaa-a"),
        "what the nearby machine signed didn't come back checked: {given}"
    );
    assert!(
        !given.contains("--no-check-sigs --from"),
        "something came back unchecked: {given}"
    );
}

#[test]
fn what_a_nearby_machine_signed_with_no_trusted_key_goes_the_other_way() {
    let (ran, given) = printed_from_nearby(r#"["mac-2:c2ln"]"#);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(
        !given.contains("--from ssh-ng://mac"),
        "what no trusted key signed came back all the same: {given}"
    );
    assert!(
        given
            .lines()
            .any(|call| call.starts_with("build ") && call.contains("#checks.aarch64-darwin.a")),
        "what it took wasn't built the other way: {given}"
    );
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains(
            "mac signed what it built with no key Nix here trusts, so it isn't taken \
             unchecked, so what it takes goes the other way"
        ),
        "it didn't say why it built it again: {said}"
    );
}

// On 8 November a run's part for a nearby machine whose ssh then failed
// was built here, compiling biome beside Joel's work, unasked.
#[test]
fn a_part_for_a_nearby_machine_ssh_cant_reach_goes_with_the_rest() {
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    for (name, script) in [("ssh", NEARBY_SSH), ("nix", NEARBY_NIX)] {
        executable(&bin.join(name), script);
    }
    fs::write(bin.join("status"), "255").unwrap();
    let zone = folder.path().join("zone");
    fs::create_dir(&zone).unwrap();
    fs::write(zone.join("flake.nix"), "{ }").unwrap();
    fs::write(zone.join("flake.lock"), r#"{"nodes": {}}"#).unwrap();
    let listening = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let config = folder.path().join("config/nix-offload");
    fs::create_dir_all(&config).unwrap();
    fs::write(
        config.join("nearby"),
        format!("{} mac aarch64-darwin\n", listening.local_addr().unwrap()),
    )
    .unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    let flake = format!("path:{}", zone.display());
    let asked = |extra: &[&str]| {
        there_command(&bin, &offload, folder.path())
            .args(["-L"])
            .args(extra)
            .args([&flake, "checks.aarch64-darwin.a", "checks.x86_64-linux.b"])
            .env("XDG_CONFIG_HOME", folder.path().join("config"))
            .output()
            .unwrap()
    };
    let given = bin.join("nix-was-given");

    let ran = asked(&[]);
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(said.contains("ssh couldn't reach mac"), "{said}");
    assert!(
        said.contains("no builder is lent, so nothing was built"),
        "{said}"
    );
    assert!(!given.exists(), "nothing was built here");

    let ran = asked(&["--here"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(
        fs::read_to_string(&given).unwrap(),
        format!(
            "build --no-link --max-silent-time 3600 -L {flake}#checks.x86_64-linux.b \
             {flake}#checks.aarch64-darwin.a\n"
        ),
        "asked to, both are built here as one"
    );
}

#[test]
fn a_nearby_machine_that_doesnt_answer_is_named_as_its_part_goes_the_other_way() {
    // On 15 November a Mac nearby stopped answering, and the build listed
    // for it went to the lent builder without a word, so nobody could tell
    // the Mac had built nothing since.
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    for (name, script) in [("ssh", NEARBY_SSH), ("nix", NEARBY_NIX)] {
        executable(&bin.join(name), script);
    }
    let zone = folder.path().join("zone");
    fs::create_dir(&zone).unwrap();
    fs::write(zone.join("flake.nix"), "{ }").unwrap();
    fs::write(zone.join("flake.lock"), r#"{"nodes": {}}"#).unwrap();
    // A port that was listening and no longer is answers nothing.
    let away = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    let config = folder.path().join("config/nix-offload");
    fs::create_dir_all(&config).unwrap();
    fs::write(
        config.join("nearby"),
        format!("{away} mac aarch64-darwin\n"),
    )
    .unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();

    let ran = there_command(&bin, &offload, folder.path())
        .args([
            &format!("path:{}", zone.display()),
            "checks.aarch64-darwin.a",
        ])
        .env("XDG_CONFIG_HOME", folder.path().join("config"))
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("mac nearby doesn't answer, so what it takes goes the other way"),
        "{said}"
    );
    assert!(
        !bin.join("ssh-was-given").exists(),
        "an away machine isn't sent anything"
    );
    assert_eq!(
        fs::read_to_string(bin.join("reach-was-asked")).unwrap(),
        "mac\n",
        "ssh was asked whether it reaches it, once"
    );

    // A run within the minute reads what ssh said, saying again why the
    // Mac is taken as away, rather than asking it again.
    let again = there_command(&bin, &offload, folder.path())
        .args([
            &format!("path:{}", zone.display()),
            "checks.aarch64-darwin.a",
        ])
        .env("XDG_CONFIG_HOME", folder.path().join("config"))
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&again.stderr);
    assert!(
        said.contains("mac nearby doesn't answer, so what it takes goes the other way")
            && said.contains("ssh doesn't reach mac either")
            && said.contains("as ssh said"),
        "the second run didn't say why the Mac is away: {said}"
    );
    assert_eq!(
        fs::read_to_string(bin.join("reach-was-asked")).unwrap(),
        "mac\n",
        "a second run within the minute asked ssh again"
    );
}

#[test]
fn a_nearby_machine_ssh_reaches_takes_its_part_though_its_address_doesnt_answer() {
    // From 07:01 on 22 November a Mac's `.local` name went unanswered for
    // hours while ssh reached it through the last address it answered at,
    // and every build for it failed as away.
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    for (name, script) in [("ssh", NEARBY_SSH), ("nix", NEARBY_NIX)] {
        executable(&bin.join(name), script);
    }
    fs::write(bin.join("ssh-reaches"), "").unwrap();
    fs::write(bin.join("status"), "0").unwrap();
    let zone = folder.path().join("zone");
    fs::create_dir(&zone).unwrap();
    fs::write(zone.join("flake.nix"), "{ }").unwrap();
    fs::write(zone.join("flake.lock"), r#"{"nodes": {}}"#).unwrap();
    let away = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    let config = folder.path().join("config/nix-offload");
    fs::create_dir_all(&config).unwrap();
    fs::write(
        config.join("nearby"),
        format!("{away} mac aarch64-darwin\n"),
    )
    .unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();

    let ran = there_command(&bin, &offload, folder.path())
        .args([
            &format!("path:{}", zone.display()),
            "checks.aarch64-darwin.a",
        ])
        .env("XDG_CONFIG_HOME", folder.path().join("config"))
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(!said.contains("doesn't answer"), "{said}");
    assert_eq!(
        fs::read_to_string(bin.join("reach-was-asked")).unwrap_or_default(),
        "mac\n",
        "ssh was asked whether it reaches it, once: {said}"
    );
    let given = fs::read_to_string(bin.join("ssh-was-given")).unwrap_or_default();
    assert!(
        given.starts_with("mac\n") && given.contains("nix build"),
        "the Mac builds its part: {given} {said}"
    );
}

#[test]
fn a_nearby_machine_ssh_fails_to_reach_as_it_builds_is_asked_again_by_the_next_run() {
    // ssh said a moment ago that it reaches the Mac, then fails as the
    // Mac's part is sent, as it did when the Mac slept on 22 November.
    // What ssh said is forgotten, so the next run asks afresh rather than
    // sending the Mac its part again for the rest of the minute.
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    for (name, script) in [("ssh", NEARBY_SSH), ("nix", NEARBY_NIX)] {
        executable(&bin.join(name), script);
    }
    fs::write(bin.join("ssh-reaches"), "").unwrap();
    fs::write(bin.join("status"), "255").unwrap();
    let zone = folder.path().join("zone");
    fs::create_dir(&zone).unwrap();
    fs::write(zone.join("flake.nix"), "{ }").unwrap();
    fs::write(zone.join("flake.lock"), r#"{"nodes": {}}"#).unwrap();
    let away = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    let config = folder.path().join("config/nix-offload");
    fs::create_dir_all(&config).unwrap();
    fs::write(
        config.join("nearby"),
        format!("{away} mac aarch64-darwin\n"),
    )
    .unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    let asked = || {
        there_command(&bin, &offload, folder.path())
            .args([
                &format!("path:{}", zone.display()),
                "checks.aarch64-darwin.a",
            ])
            .env("XDG_CONFIG_HOME", folder.path().join("config"))
            .output()
            .unwrap()
    };

    let first = asked();
    let given = fs::read_to_string(bin.join("ssh-was-given")).unwrap_or_default();
    assert!(
        given.starts_with("mac\n"),
        "the Mac ssh reaches wasn't sent its part: {given} {first:?}"
    );
    assert!(
        !folder.path().join("nix-offload-reached/mac").exists(),
        "what ssh said was kept past its failing there: {first:?}"
    );
    let second = asked();
    assert_eq!(
        fs::read_to_string(bin.join("reach-was-asked")).unwrap_or_default(),
        "mac\nmac\n",
        "the run after ssh failed there didn't ask afresh: {first:?} {second:?}"
    );
}

#[test]
fn a_folder_sent_to_a_nearby_machine_leaves_what_its_git_ignores_here() {
    // A working tree's zone held 509 MB, almost all one ignored target.
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    for (name, script) in [("ssh", NEARBY_SSH), ("nix", NEARBY_NIX)] {
        let path = bin.join(name);
        executable(&path, script);
    }
    fs::write(bin.join("status"), "0").unwrap();
    let config = folder.path().join("gitconfig");
    fs::write(&config, "[user]\n  name = t\n  email = t@t\n").unwrap();
    let tree = folder.path().join("tree");
    fs::create_dir_all(tree.join("target/debug")).unwrap();
    git(&tree, &config, &["init", "-q"]);
    fs::write(tree.join(".gitignore"), "/target\n").unwrap();
    fs::write(tree.join("flake.nix"), "{ }").unwrap();
    git(&tree, &config, &["add", "."]);
    git(&tree, &config, &["commit", "-qm", "one"]);
    fs::write(tree.join("new.nix"), "{ }").unwrap();
    fs::write(tree.join("target/debug/big"), "built").unwrap();
    let listening = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let nearby = folder.path().join("config/nix-offload");
    fs::create_dir_all(&nearby).unwrap();
    fs::write(
        nearby.join("nearby"),
        format!("{} mac aarch64-darwin\n", listening.local_addr().unwrap()),
    )
    .unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    let ran = there_command(&bin, &offload, folder.path())
        .args([
            &format!("path:{}", tree.display()),
            "checks.aarch64-darwin.a",
        ])
        .env("XDG_CONFIG_HOME", folder.path().join("config"))
        .env("GIT_CONFIG_GLOBAL", &config)
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let listed = Command::new("tar")
        .arg("-tzf")
        .arg(bin.join("received"))
        .output()
        .unwrap();
    let listed = String::from_utf8_lossy(&listed.stdout);
    for kept in ["flake.nix", "new.nix", ".gitignore"] {
        assert!(listed.contains(kept), "{listed}");
    }
    assert!(!listed.contains("target"), "{listed}");
    assert!(!listed.contains(".git/"), "{listed}");
}

// Nearby machines are sent a tree's files as they stand, one after
// another, so one sent after the tree moved would build files no commit
// it was asked at holds.
#[test]
fn a_nearby_machine_builds_nothing_of_a_tree_that_moved_since_the_run_began() {
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    // The first machine's build edits the tree, once.
    let moving = NEARBY_SSH.replace(
        "cat >> \"$here/received\"",
        "case \"$2\" in *'nix build'*) [ -f \"$here/move\" ] && rm \"$here/move\" && \
         echo '# moved' >> \"$MOVES\" ;; esac\ncat >> \"$here/received\"",
    );
    for (name, script) in [("ssh", moving.as_str()), ("nix", NEARBY_NIX)] {
        executable(&bin.join(name), script);
    }
    fs::write(bin.join("status"), "0").unwrap();
    fs::write(bin.join("move"), "").unwrap();
    let config = folder.path().join("gitconfig");
    fs::write(&config, "[user]\n  name = t\n  email = t@t\n").unwrap();
    let tree = folder.path().join("tree");
    fs::create_dir(&tree).unwrap();
    git(&tree, &config, &["init", "-q"]);
    fs::write(tree.join("flake.nix"), "{ }").unwrap();
    git(&tree, &config, &["add", "."]);
    git(&tree, &config, &["commit", "-qm", "one"]);
    let listening = [(); 2].map(|()| std::net::TcpListener::bind("127.0.0.1:0").unwrap());
    let nearby = folder.path().join("config/nix-offload");
    fs::create_dir_all(&nearby).unwrap();
    fs::write(
        nearby.join("nearby"),
        format!(
            "{} mac aarch64-darwin\n{} intel x86_64-darwin\n",
            listening[0].local_addr().unwrap(),
            listening[1].local_addr().unwrap()
        ),
    )
    .unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    let ran = there_command(&bin, &offload, folder.path())
        .arg(&tree)
        .args(["checks.aarch64-darwin.a", "checks.x86_64-darwin.a"])
        .env("MOVES", tree.join("flake.nix"))
        .env("XDG_CONFIG_HOME", folder.path().join("config"))
        .env("GIT_CONFIG_GLOBAL", &config)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !bin.join("move").exists(),
        "the first machine built: {said}"
    );
    assert_ne!(ran.status.code(), Some(0), "{said}");
    assert!(
        said.contains("moved on from the commit this run began at"),
        "{said}"
    );
    let given = fs::read_to_string(bin.join("ssh-was-given")).unwrap();
    assert_eq!(
        given.matches("nix build").count(),
        1,
        "only the first built: {given}"
    );
}

/// git in `tree`, with a config of the test's own, giving its answer.
fn git(tree: &Path, config: &Path, arguments: &[&str]) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(tree)
        .args(arguments)
        .env("GIT_CONFIG_GLOBAL", config)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(output.status.success(), "git {arguments:?}: {output:?}");
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

/// A tree with one commit GitHub has and one on top of it it lacks, its
/// flake edited since, with a builder lent.
struct Unpushed {
    folder: tempfile::TempDir,
    bin: PathBuf,
    config: PathBuf,
    tree: PathBuf,
    offload: PathBuf,
    pushed: String,
    head: String,
}

impl Unpushed {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let bin = folder.path().join("bin");
        fs::create_dir(&bin).unwrap();
        for (name, script) in [("ssh", NEARBY_SSH), ("nix", NEARBY_NIX)] {
            let path = bin.join(name);
            executable(&path, script);
        }
        fs::write(bin.join("status"), "0").unwrap();
        let config = folder.path().join("gitconfig");
        fs::write(
            &config,
            "[user]\nname = Tester\nemail = tester@example.com\n",
        )
        .unwrap();
        let tree = folder.path().join("tree");
        fs::create_dir(&tree).unwrap();
        let offload = folder.path().join("offload");
        fs::create_dir(&offload).unwrap();
        fs::write(offload.join("store"), STORE).unwrap();
        let mut made = Self {
            folder,
            bin,
            config,
            tree,
            offload,
            pushed: String::new(),
            head: String::new(),
        };
        made.git(&["init", "-q", "-b", "main"]);
        made.git(&["remote", "add", "origin", "https://github.com/o/r.git"]);
        fs::write(made.tree.join("flake.nix"), "{ }").unwrap();
        made.git(&["add", "flake.nix"]);
        made.git(&["commit", "-q", "-m", "pushed"]);
        made.pushed = made.git(&["rev-parse", "HEAD"]);
        made.git(&["update-ref", "refs/remotes/origin/main", &made.pushed]);
        fs::write(made.tree.join("flake.nix"), "{ outputs = _: { }; }").unwrap();
        made.git(&["commit", "-q", "-am", "not pushed"]);
        made.head = made.git(&["rev-parse", "HEAD"]);
        fs::write(made.tree.join("flake.nix"), "{ outputs = _: { x = 1; }; }").unwrap();
        made
    }

    fn git(&self, arguments: &[&str]) -> String {
        git(&self.tree, &self.config, arguments)
    }

    /// Runs `there` on the tree, and answers with what ssh was told to run.
    fn there(&self) -> String {
        let _ = fs::remove_file(self.bin.join("ssh-was-given"));
        let ran = there_command(&self.bin, &self.offload, self.folder.path())
            .args(["-L", &self.tree.to_string_lossy(), "checks.x.a"])
            .env("GIT_CONFIG_GLOBAL", &self.config)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap();
        assert_eq!(ran.status.code(), Some(0), "{ran:?}");
        let given = fs::read_to_string(self.bin.join("ssh-was-given")).unwrap();
        given.lines().nth(1).unwrap().to_owned()
    }
}

/// The commit a command sent to the builder builds.
fn rev_in(command: &str) -> String {
    command
        .split("?rev=")
        .nth(1)
        .and_then(|rest| rest.get(..40))
        .unwrap()
        .to_owned()
}

#[test]
fn a_tree_github_lacks_goes_as_a_bundle_over_the_newest_commit_it_has() {
    let unpushed = Unpushed::new();
    let Unpushed {
        bin, pushed, head, ..
    } = &unpushed;
    let git = |arguments: &[&str]| unpushed.git(arguments);
    let command = unpushed.there();
    assert!(
        command.contains(&format!("git fetch -q https://github.com/o/r {pushed}")),
        "the builder fetches the newest commit GitHub has: {command}"
    );
    let rev = rev_in(&command);
    let rev = rev.as_str();
    assert_ne!(rev, head, "the uncommitted change is built too");
    assert!(
        git(&["cat-file", "-p", rev]).contains(&format!("parent {head}")),
        "on top of HEAD"
    );
    let heads = Command::new("git")
        .args(["bundle", "list-heads"])
        .arg(bin.join("received"))
        .current_dir(&unpushed.tree)
        .output()
        .unwrap();
    assert!(
        String::from_utf8_lossy(&heads.stdout).contains(rev),
        "the bundle carries it: {heads:?}"
    );
    assert_eq!(&git(&["rev-parse", "HEAD"]), head, "the branch stays");
    assert_eq!(
        git(&["status", "--porcelain"]),
        "M flake.nix",
        "and the change"
    );
    assert_eq!(
        git(&["for-each-ref", "refs/nix-offload"]),
        "",
        "no ref is left"
    );

    git(&["checkout", "-q", "--", "flake.nix"]);
    git(&["update-ref", "refs/remotes/origin/main", head]);
    assert_eq!(
        within_far(&unpushed.there()),
        format!("{BUILD} -L 'github:o/r/{head}#checks.x.a'"),
        "a clean tree GitHub has goes by its commit"
    );
}

// Worktrees share their repository's refs, and on 5 November a builder
// fetched a bundle another worktree's run had pointed the one bundle ref at,
// so the commit it was asked to build wasn't there.
#[test]
fn a_run_bundles_under_a_ref_of_its_own_and_leaves_anothers_alone() {
    let unpushed = Unpushed::new();
    let Unpushed {
        bin, pushed, head, ..
    } = &unpushed;
    let git = |arguments: &[&str]| unpushed.git(arguments);
    // Another run's ref, pointed at its own commit while it bundles.
    git(&["update-ref", "refs/nix-offload/there", pushed]);
    let command = unpushed.there();
    assert_eq!(
        git(&["rev-parse", "refs/nix-offload/there"]),
        *pushed,
        "the other run's ref is where it put it"
    );
    let tip = command
        .split("git fetch -q there.bundle ")
        .nth(1)
        .and_then(|rest| rest.split(':').next())
        .unwrap();
    assert_ne!(tip, "refs/nix-offload/there", "{command}");
    let heads = Command::new("git")
        .args(["bundle", "list-heads"])
        .arg(bin.join("received"))
        .current_dir(&unpushed.tree)
        .output()
        .unwrap();
    let rev = rev_in(&command);
    assert_ne!(&rev, head);
    assert_eq!(
        String::from_utf8_lossy(&heads.stdout).trim(),
        format!("{rev} {tip}"),
        "the bundle carries its commit under the ref the builder fetches"
    );
    assert_eq!(
        git(&["for-each-ref", "--format=%(refname)", "refs/nix-offload"]),
        "refs/nix-offload/there",
        "its own ref is gone"
    );
}

// A run-subtests waited 50 minutes for a builder on 5 November while its
// branch moved on, built the new commit, and was kept as passed at the
// one it began at, which a later run there then took as done.
#[test]
fn a_tree_is_built_at_the_commit_it_was_at_when_asked_however_long_it_waits() {
    let unpushed = Unpushed::new();
    let Unpushed {
        folder,
        bin,
        config,
        tree,
        offload,
        head,
        ..
    } = &unpushed;
    let git = |arguments: &[&str]| unpushed.git(arguments);
    git(&["checkout", "-q", "--", "flake.nix"]);
    git(&["update-ref", "refs/remotes/origin/main", head]);
    // A lender runs and is lending, but no builder stands yet.
    fs::remove_file(offload.join("store")).unwrap();
    fs::write(offload.join("lender"), std::process::id().to_string()).unwrap();
    fs::write(offload.join("lending"), "").unwrap();
    let said = folder.path().join("said");
    let mut run = there_command(bin, offload, folder.path())
        .args(["-L", &tree.to_string_lossy(), "checks.x.a"])
        .env("GIT_CONFIG_GLOBAL", config)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .stderr(fs::File::create(&said).unwrap())
        .spawn()
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    let asking = || fs::read_dir(wants_of(offload)).is_ok_and(|mut wanted| wanted.next().is_some());
    while !asking() {
        assert!(
            std::time::Instant::now() < deadline,
            "it never asked for a builder"
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    // The branch moves on while it waits; then a builder stands.
    fs::write(tree.join("flake.nix"), "{ outputs = _: { y = 2; }; }").unwrap();
    git(&["commit", "-q", "-am", "later"]);
    let later = git(&["rev-parse", "HEAD"]);
    fs::write(offload.join("store"), STORE).unwrap();
    let ran = loop {
        if let Some(ran) = run.try_wait().unwrap() {
            break ran;
        }
        assert!(std::time::Instant::now() < deadline, "it never finished");
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    let said = fs::read_to_string(&said).unwrap();
    assert!(ran.success(), "{said}");
    let given = fs::read_to_string(bin.join("ssh-was-given")).unwrap();
    let command = given.lines().nth(1).unwrap();
    assert!(
        !command.contains(&later),
        "it built the later commit: {command}"
    );
    assert_eq!(
        within_far(command),
        format!("{BUILD} -L 'github:o/r/{head}#checks.x.a'"),
        "{said}"
    );
}

#[test]
fn a_tree_goes_as_its_index_holds_it_new_files_included_and_untracked_ones_left() {
    // Nix builds a tree as its index has it: a file added, or only meant
    // to be with -N, is in the build, and one git doesn't track isn't.
    let unpushed = Unpushed::new();
    let git = |arguments: &[&str]| unpushed.git(arguments);
    let tree = &unpushed.tree;
    fs::write(tree.join("added.nix"), "1").unwrap();
    git(&["add", "added.nix"]);
    fs::write(tree.join("added.nix"), "2").unwrap();
    fs::write(tree.join("meant.nix"), "3").unwrap();
    git(&["add", "-N", "meant.nix"]);
    fs::write(tree.join("loose.nix"), "4").unwrap();
    let status = git(&["status", "--porcelain"]);

    let rev = rev_in(&unpushed.there());
    for (file, holds) in [("added.nix", "2"), ("meant.nix", "3")] {
        assert_eq!(
            git(&["show", &format!("{rev}:{file}")]),
            holds,
            "{file} goes as it stands"
        );
    }
    assert!(
        !git(&["ls-tree", "-r", "--name-only", &rev]).contains("loose.nix"),
        "an untracked file stays here"
    );
    assert_eq!(
        git(&["status", "--porcelain"]),
        status,
        "the index is left as it was"
    );
}

#[test]
fn it_says_what_it_takes_a_word_a_line() {
    // The machine's own folder is one of the test's, since the machine
    // running the tests may build for itself, as a gate room does.
    let config = tempfile::tempdir().unwrap();
    let takes = || {
        let said = Command::new(env!("CARGO_BIN_EXE_nix-offload"))
            .args(["there", "--takes"])
            .env("XDG_CONFIG_HOME", config.path())
            .output()
            .unwrap();
        assert_eq!(said.status.code(), Some(0), "{said:?}");
        String::from_utf8_lossy(&said.stdout).into_owned()
    };
    let every = concat!(
        "tree\napply\nout\nwants\nfolder\nchanged\nhere\n",
        "here-when-idle\nprint\nderivation\noutlive\nbulk\nnever-ask\nfirst\nrun\n",
        "lent-only\nwaits-behind\n"
    );
    assert_eq!(takes(), every);
    // #8091's second round, F42 and F63: changed-checks told a run this
    // machine turned away that `--here` runs it, having no way to know
    // the machine builds for itself. It's said here, last.
    fs::create_dir_all(config.path().join("nix-offload")).unwrap();
    fs::write(config.path().join("nix-offload/builds-itself"), "").unwrap();
    assert_eq!(
        takes(),
        format!("{every}builds-itself\n"),
        "a machine that builds for itself didn't say so"
    );
}

/// The variables that name VM builders' folders, so none stands: the
/// first's in `folder`, where a test may make one, and no others.
fn no_vm_builders(folder: &Path) -> [(&'static str, PathBuf); 3] {
    [
        ("NIX_OFFLOAD_VM_DIR", folder.join("offload-vm")),
        ("NIX_OFFLOAD_VM_MORE_DIR", PathBuf::from(NO_SECOND_VM)),
        ("NIX_OFFLOAD_VM_EXTRA_DIRS", PathBuf::from(NO_MORE_VMS)),
    ]
}

#[test]
fn changed_checks_run_on_the_lent_builder_else_an_evaluator_else_nowhere() {
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    stand_ins(&bin, 0);
    let config = folder.path().join("gitconfig");
    fs::write(
        &config,
        "[user]\nname = Tester\nemail = tester@example.com\n",
    )
    .unwrap();
    let tree = folder.path().join("tree");
    fs::create_dir(&tree).unwrap();
    let git = |arguments: &[&str]| git(&tree, &config, arguments);
    git(&["init", "-q", "-b", "main"]);
    git(&["remote", "add", "origin", "https://github.com/o/r.git"]);
    fs::write(tree.join("flake.nix"), "{ }").unwrap();
    git(&["add", "flake.nix"]);
    git(&["commit", "-q", "-m", "pushed"]);
    let head = git(&["rev-parse", "HEAD"]);
    git(&["update-ref", "refs/remotes/origin/main", &head]);
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    let run_as = |grant: &[(&str, &str)]| {
        there_command(&bin, &offload, folder.path())
            .args(["--changed", "--build", "--no-vm"])
            .args(["--system", "x86_64-linux"])
            .current_dir(&tree)
            .env("GIT_CONFIG_GLOBAL", &config)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .envs(grant.iter().copied())
            .output()
            .unwrap()
    };
    let run = || run_as(&[]);
    let given = || fs::read_to_string(bin.join("ssh-was-given")).unwrap();

    // The lent builder evaluates and builds, in one place.
    fs::write(offload.join("store"), STORE).unwrap();
    let ran = run();
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let sent = given();
    assert_eq!(sent.lines().next(), Some("nix-offload"), "{sent}");
    within_far(sent.lines().nth(1).unwrap());
    for part in [
        format!("checkout -q -B nix-offload-changed {head}"),
        "nix run .#changed-checks -- --build --no-vm --system x86_64-linux".to_owned(),
    ] {
        assert!(sent.contains(&part), "{part} in {sent}");
    }
    // That run passed, and is kept, so the same run is asked anew only
    // once it's forgotten.
    fs::remove_dir_all(folder.path().join("nix-offload/passed")).unwrap();

    // With none lent, an evaluator that answers only evaluates, and what it
    // names is built as any `there` build is: nowhere, with no builder, and
    // never handed back to run here whole.
    fs::remove_file(offload.join("store")).unwrap();
    let answering = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = answering.local_addr().unwrap();
    fs::create_dir_all(folder.path().join("nix-offload")).unwrap();
    let evaluators = folder.path().join("nix-offload/evaluators");
    fs::write(bin.join("says"), "changed  a\nadded    vm-b\nremoved  c\n").unwrap();
    // One that takes other owners' repositories alone is never sent this.
    fs::write(&evaluators, format!("{address} far others\n")).unwrap();
    assert_eq!(run().status.code(), Some(75), "it isn't sent there");
    fs::write(&evaluators, format!("{address} far others,o\n")).unwrap();
    held_evaluator_is_asked_nothing(&run_as, &bin, folder.path(), &answering);
    let ran = run();
    assert_eq!(ran.status.code(), Some(69), "{ran:?}");
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains("no builder took their build"),
        "{ran:?}"
    );
    let sent = given();
    assert_eq!(sent.lines().next(), Some("far"), "{sent}");
    within_far(sent.lines().nth(1).unwrap());
    assert!(
        sent.contains("nix run .#changed-checks -- --no-vm --system x86_64-linux --name-only"),
        "it evaluates and doesn't build: {sent}"
    );
    assert!(
        String::from_utf8_lossy(&ran.stdout).contains("changed  a"),
        "what it named comes here: {ran:?}"
    );
    assert!(
        !bin.join("nix-was-given").exists(),
        "nothing was built here"
    );

    // A commit's changed-checks from before --name-only refuses it, and
    // without --build it only names anyway, so it's asked once without.
    fs::write(bin.join("refuses-name-only"), "").unwrap();
    let ran = run();
    assert_eq!(ran.status.code(), Some(69), "{ran:?}");
    let sent = given();
    assert!(
        sent.contains("nix run .#changed-checks -- --no-vm --system x86_64-linux")
            && !sent.contains("--name-only"),
        "asked again without it: {sent}"
    );
    assert!(String::from_utf8_lossy(&ran.stdout).contains("changed  a"));
    fs::remove_file(bin.join("refuses-name-only")).unwrap();

    // Nowhere answers, so changed-checks is told to run here, on a line
    // of its own and no kit failure line.
    drop(answering);
    let ran = run();
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(said.contains("so changed-checks runs here"), "{said}");
    assert!(
        !said.contains('\u{2715}'),
        "a run sent nowhere was said as a failure: {said}"
    );
}

/// A tree of one commit GitHub has, with a builder lent, for
/// `there --changed`, its stand-ins in `bin`.
struct Changed {
    folder: tempfile::TempDir,
    bin: PathBuf,
    config: PathBuf,
    tree: PathBuf,
    offload: PathBuf,
    head: String,
}

impl Changed {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let bin = folder.path().join("bin");
        fs::create_dir(&bin).unwrap();
        stand_ins(&bin, 0);
        let config = folder.path().join("gitconfig");
        fs::write(
            &config,
            "[user]\nname = Tester\nemail = tester@example.com\n",
        )
        .unwrap();
        let tree = folder.path().join("tree");
        fs::create_dir(&tree).unwrap();
        let git = |arguments: &[&str]| git(&tree, &config, arguments);
        git(&["init", "-q", "-b", "main"]);
        git(&["remote", "add", "origin", "https://github.com/o/r.git"]);
        fs::write(tree.join("flake.nix"), "{ }").unwrap();
        git(&["add", "flake.nix"]);
        git(&["commit", "-q", "-m", "pushed"]);
        let head = git(&["rev-parse", "HEAD"]);
        git(&["update-ref", "refs/remotes/origin/main", &head]);
        let offload = folder.path().join("offload");
        fs::create_dir(&offload).unwrap();
        fs::write(offload.join("store"), STORE).unwrap();
        Self {
            folder,
            bin,
            config,
            tree,
            offload,
            head,
        }
    }

    /// `there --changed` with these arguments, and what ssh was told to
    /// run, if anything.
    fn run(&self, arguments: &[&str]) -> (Output, Option<String>) {
        self.run_with(&[], arguments, Path::new(NO_SECOND))
    }

    /// `run`, with a Mac's comparison bounded to `seconds`.
    fn run_bounded(&self, seconds: u64, arguments: &[&str]) -> (Output, Option<String>) {
        self.ran(
            &[],
            arguments,
            Path::new(NO_SECOND),
            &[("NIX_OFFLOAD_MAC_LONGEST", &seconds.to_string())],
        )
    }

    /// `run`, with `before` given ahead of `--changed`.
    fn run_after(&self, before: &[&str], arguments: &[&str]) -> (Output, Option<String>) {
        self.run_with(before, arguments, Path::new(NO_SECOND))
    }

    /// A second lender beside the first, standing, with a builder of its
    /// own, `nix-offload-more`.
    fn second(&self) -> PathBuf {
        let more = self.folder.path().join("offload-more");
        fs::create_dir_all(&more).unwrap();
        fs::write(more.join("lender"), std::process::id().to_string()).unwrap();
        fs::write(
            more.join("store"),
            STORE.replace("nix-offload", "nix-offload-more"),
        )
        .unwrap();
        more
    }

    /// `run`, with the second lender `more`'s folder names.
    fn run_beside(&self, arguments: &[&str], more: &Path) -> (Output, Option<String>) {
        self.run_with(&[], arguments, more)
    }

    /// `there`, given `before`, then `--changed` and `arguments`, with the
    /// second lender `more`'s folder names.
    fn run_with(
        &self,
        before: &[&str],
        arguments: &[&str],
        more: &Path,
    ) -> (Output, Option<String>) {
        self.ran(before, arguments, more, &[])
    }

    /// `run_with`, with `settings` in its environment besides.
    fn ran(
        &self,
        before: &[&str],
        arguments: &[&str],
        more: &Path,
        settings: &[(&str, &str)],
    ) -> (Output, Option<String>) {
        let given = self.bin.join("ssh-was-given");
        let _ = fs::remove_file(&given);
        let ran = self
            .to_run(before, arguments, more, settings)
            .output()
            .unwrap();
        let sent = fs::read_to_string(&given)
            .ok()
            .map(|given| given.lines().nth(1).unwrap().to_owned());
        (ran, sent)
    }

    /// The run `ran` starts, yet to start.
    fn to_run(
        &self,
        before: &[&str],
        arguments: &[&str],
        more: &Path,
        settings: &[(&str, &str)],
    ) -> Command {
        let mut run = there_command(&self.bin, &self.offload, self.folder.path());
        run.args(before)
            .arg("--changed")
            .args(arguments)
            .env("NIX_OFFLOAD_EVALUATING_LONGEST", "5")
            .current_dir(&self.tree)
            .env("NIX_OFFLOAD_MORE_DIR", more)
            .env("GIT_CONFIG_GLOBAL", &self.config)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .envs(settings.iter().copied());
        run
    }

    /// Commits `path` past main, as a change touching it, and says the
    /// commit.
    fn touching(&self, path: &str) -> String {
        let file = self.tree.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, "{ }\n").unwrap();
        git(&self.tree, &self.config, &["add", path]);
        git(&self.tree, &self.config, &["commit", "-q", "-m", "touched"]);
        git(&self.tree, &self.config, &["rev-parse", "HEAD"])
    }

    /// A Mac nearby at `address`, building for its own system, and quiet
    /// until a test says otherwise, since a Mac that doesn't say its load
    /// has no room.
    fn mac_at(&self, address: std::net::SocketAddr) {
        fs::create_dir_all(self.folder.path().join("nix-offload")).unwrap();
        fs::write(
            self.folder.path().join("nix-offload/nearby"),
            format!("{address} mac aarch64-darwin\n"),
        )
        .unwrap();
        let load = self.bin.join("load-mac");
        if !load.exists() {
            fs::write(load, "{ 1.00 1.00 1.00 }\n12\n0\n80 0 60\n").unwrap();
        }
    }

    /// The lines ssh was sent for `host`.
    fn sent_to(&self, host: &str) -> Vec<String> {
        fs::read_to_string(self.bin.join("ssh-sent"))
            .unwrap_or_default()
            .lines()
            .filter(|line| line.split_once(' ').is_some_and(|(on, _)| on == host))
            .map(str::to_owned)
            .collect()
    }

    /// What was kept as passed at `commit`, a line each.
    fn kept_at(&self, commit: &str) -> Vec<serde_json::Value> {
        fs::read_to_string(self.folder.path().join("nix-offload/passed").join(commit))
            .unwrap_or_default()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    /// Each host ssh was given, with whether its command was marked to
    /// move on rather than wait, in the order they were asked.
    fn asked(&self) -> Vec<(String, bool)> {
        fs::read_to_string(self.bin.join("ssh-sent"))
            .unwrap()
            .lines()
            .map(|line| {
                let (host, command) = line.split_once(' ').unwrap();
                (host.to_owned(), command.contains(": NIX_OFFLOAD_MOVES=1; "))
            })
            .collect()
    }
}

/// sh as a machine that builds for itself runs what a builder's shell
/// would have been sent: it keeps the command in `here-was-given` and what
/// came on its standard input in `here-was-fed`, what it was started with
/// in `here-had` and the folder its checkout goes under in `here-under`,
/// adds what the `keeps` file beside it holds to the runs changed-checks
/// keeps, prints what the `says` file beside it holds, and exits as the
/// `status` file beside it says, or is ended by a signal when that says
/// `killed`.
const SH: &str = r#"#!/bin/sh
here=$(dirname "$0")
[ "$1" = -c ] || exit 64
printf '%s\n' "$2" > "$here/here-was-given"
env > "$here/here-had"
ls -ld "$NIX_OFFLOAD_CHECKOUTS" > "$here/here-under" 2>/dev/null
cat > "$here/here-was-fed"
if [ -f "$here/keeps" ]; then
  mkdir -p "$XDG_STATE_HOME/changed-checks"
  cat "$here/keeps" >> "$XDG_STATE_HOME/changed-checks/runs.jsonl"
fi
cat "$here/says" 2>/dev/null
[ "$(cat "$here/status")" != killed ] || kill -KILL $$
exit "$(cat "$here/status")"
"#;

/// A folder holding git alone, for a `PATH` with no shell on it.
fn git_alone(folder: &Path) -> PathBuf {
    let alone = folder.join("git-alone");
    fs::create_dir(&alone).unwrap();
    let git = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|dir| dir.join("git"))
        .find(|git| git.exists())
        .expect("git on PATH");
    std::os::unix::fs::symlink(fs::canonicalize(git).unwrap(), alone.join("git")).unwrap();
    alone
}

#[test]
fn a_changed_run_here_that_cant_start_ends_as_one_nothing_took() {
    // Round -000002 of 4 December, F5: the shell not starting ended a
    // gate 1, the code of checks that failed, where `--run` ended 75.
    let changed = Changed::new();
    fs::remove_file(changed.offload.join("store")).unwrap();
    let config = changed.folder.path().join("nix-offload");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("builds-itself"), "").unwrap();
    let path = format!(
        "{}:{}",
        changed.bin.display(),
        git_alone(changed.folder.path()).display()
    );
    let (ran, _) = changed.ran(&[], &GATE_KEPT, Path::new(NO_SECOND), &[("PATH", &path)]);
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    assert!(
        String::from_utf8_lossy(&ran.stderr)
            .contains("changed-checks couldn't be run here: its shell, sh: "),
        "{ran:?}"
    );
    assert!(
        changed.kept_at(&changed.head).is_empty(),
        "a run that never started was kept"
    );

    // #8071's review, F1, F12 and F27: asked as merge-net's gate asks,
    // kept to the lent builders, it ended 69 saying no builder answered,
    // on a machine where none was asked.
    assert!(
        option_env!("NIX_OFFLOAD_CHANGED_CHECKS").is_some(),
        "built without a changed-checks of its own, which package.nix gives it"
    );
    for before in [&[][..], &["--lent-only"][..]] {
        let (ran, _) = changed.ran(before, &GATE_KEPT, Path::new(NO_SECOND), &[("PATH", &path)]);
        assert_eq!(ran.status.code(), Some(75), "{before:?}: {ran:?}");
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(
            said.contains("this machine builds for itself and didn't run it"),
            "{before:?}: {said}"
        );
        assert!(
            !said.contains("no builder or evaluator answered"),
            "{before:?} blamed builders nobody asked: {said}"
        );
    }
}

#[test]
fn a_changed_run_here_names_the_step_it_stopped_at_and_shuns_a_relative_folder() {
    // #8071's review, F30: each way a run here can't start printed one
    // bare OS error, with no path and no word of which step, and each
    // reads as a run nothing took, asked again for good.
    let changed = Changed::new();
    fs::remove_file(changed.offload.join("store")).unwrap();
    executable(&changed.bin.join("sh"), SH);
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    let config = changed.folder.path().join("nix-offload");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("builds-itself"), "").unwrap();
    let gone = changed.folder.path().join("gone");
    let settings = [("TMPDIR", gone.to_str().unwrap())];
    let (ran, _) = changed.ran(&[], &GATE_KEPT, Path::new(NO_SECOND), &settings);
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains(&format!(
            "changed-checks couldn't be run here: the folder for its checkout, \
             {}/nix-offload-here-",
            gone.display()
        )),
        "the folder that couldn't be made wasn't named: {said}"
    );

    // F33: a temporary folder that isn't absolute put the checkout in
    // the caller's working folder, where the shell's own tidying, run
    // from inside the checkout, finds nothing. It falls to /tmp, as the
    // shell's does.
    let settings = [("TMPDIR", "not-absolute")];
    let (ran, _) = changed.ran(&[], &GATE_KEPT, Path::new(NO_SECOND), &settings);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let under = fs::read_to_string(changed.bin.join("here-under")).unwrap();
    assert!(
        under.contains(" /tmp/nix-offload-here-"),
        "the checkout went under a folder that isn't absolute: {under}"
    );
    assert!(
        !changed.tree.join("not-absolute").exists(),
        "a folder was made in the caller's working folder"
    );
}

#[test]
fn a_gate_kept_to_the_lent_builders_runs_here_on_a_machine_that_builds_for_itself() {
    // #8071's review, F11: merge-net's gate asks `--lent-only --changed`,
    // and no test ran that on a machine that builds for itself, the call
    // that ended 69 there on 4 December.
    let Some(own) = option_env!("NIX_OFFLOAD_CHANGED_CHECKS") else {
        panic!("built without a changed-checks of its own, which package.nix gives it");
    };
    let changed = Changed::new();
    fs::remove_file(changed.offload.join("store")).unwrap();
    executable(&changed.bin.join("sh"), SH);
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    let config = changed.folder.path().join("nix-offload");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("builds-itself"), "").unwrap();
    let (ran, sent) = changed.run_after(&["--lent-only"], &GATE_KEPT);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(sent, None, "it was sent to a builder");
    let ran_here = fs::read_to_string(changed.bin.join("here-was-given")).unwrap();
    assert!(
        ran_here.contains(&format!("{own} --build --no-vm --system x86_64-linux")),
        "this machine's own changed-checks runs, by its store path: {ran_here}"
    );
    assert!(
        !ran_here.contains("nix run"),
        "nothing the commit names runs: {ran_here}"
    );
    assert!(
        !changed.kept_at(&changed.head).is_empty(),
        "its pass wasn't kept: {ran:?}"
    );
}

#[test]
fn a_changed_run_here_passes_on_what_isnt_text_and_waits_for_its_shell() {
    // F9, F26 and F32: read as text, one byte that isn't UTF-8 ended the
    // reading with the shell still going, and the gate as one that
    // couldn't start.
    let changed = Changed::new();
    fs::remove_file(changed.offload.join("store")).unwrap();
    executable(&changed.bin.join("sh"), SH);
    fs::write(changed.bin.join("says"), b"changed  a\n# caf\xe9\n").unwrap();
    let config = changed.folder.path().join("nix-offload");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("builds-itself"), "").unwrap();
    let (ran, _) = changed.run(&GATE_KEPT);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(
        ran.stdout.ends_with(b"changed  a\n# caf\xe9\n"),
        "its bytes are passed on as they came: {ran:?}"
    );
    let kept = changed.kept_at(&changed.head);
    assert!(
        kept.iter()
            .any(|line| line["printed"] == "changed  a\n# caf\u{fffd}\n"),
        "the pass is kept with what it named: {kept:?}"
    );

    // A shell a signal ended vouches for nothing, so nothing's kept, and
    // it ends as a run nothing took: 1 is what checks that failed end
    // with, which the merge train reads as a gate that ran whole and
    // drops its riders for.
    let head = changed.touching("modules/a/home.nix");
    fs::write(changed.bin.join("status"), "killed").unwrap();
    let (ran, _) = changed.run(&GATE_KEPT);
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains(
            "changed-checks couldn't be run here: its shell was ended by signal 9, so nothing \
             it ran is vouched for\n"
        ),
        "what ended the shell wasn't said: {ran:?}"
    );
    assert!(
        changed.kept_at(&head).is_empty(),
        "a run a signal ended was kept as passed"
    );

    // #8071's review, F19: a last line with no newline is passed on and
    // kept whole, with the newline its reader waits for.
    fs::write(changed.bin.join("status"), "0").unwrap();
    fs::write(changed.bin.join("says"), "changed  a\n# the end").unwrap();
    let (ran, _) = changed.run(&GATE_KEPT);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(
        ran.stdout.ends_with(b"changed  a\n# the end\n"),
        "a last line with no newline wasn't passed on whole: {ran:?}"
    );
    let kept = changed.kept_at(&head);
    assert!(
        kept.iter()
            .any(|line| line["printed"] == "changed  a\n# the end\n"),
        "the pass is kept with its last line: {kept:?}"
    );
}

#[test]
fn a_machine_that_builds_for_itself_runs_its_changed_checks_here_and_keeps_the_pass() {
    // On 4 December a cloud machine's gate went nowhere: no builder was
    // lent it, so the run ended 75, and changed-checks --here kept no
    // pass for merge-net ready to read.
    let changed = Changed::new();
    fs::remove_file(changed.offload.join("store")).unwrap();
    executable(&changed.bin.join("sh"), SH);
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    let given = changed.bin.join("here-was-given");

    // A machine that doesn't say so runs nothing here, as before.
    let (ran, _) = changed.run(&GATE_KEPT);
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    assert!(!given.exists(), "it ran here unasked");

    // One that does runs what a builder's shell would have been sent.
    let config = changed.folder.path().join("nix-offload");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("builds-itself"), "").unwrap();
    let (ran, sent) = changed.run(&GATE_KEPT);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(sent, None, "it was sent to a builder");
    let ran_here = fs::read_to_string(&given).unwrap();
    for part in [
        format!("checkout -q -B nix-offload-changed {}", changed.head),
        "CHANGED_CHECKS_HERE=1".to_owned(),
        "nix run .#changed-checks -- --build --no-vm --system x86_64-linux".to_owned(),
    ] {
        assert!(ran_here.contains(&part), "{part} in {ran_here}");
    }
    assert!(
        String::from_utf8_lossy(&ran.stdout).contains("changed  a"),
        "what it named is passed on: {ran:?}"
    );
    let kept = changed.kept_at(&changed.head);
    assert!(
        kept.iter().any(|line| {
            line["run"] == serde_json::json!(GATE_KEPT) && line["printed"] == "changed  a\n"
        }),
        "the pass is kept with what it named: {kept:?}"
    );

    // The same run again is answered from what was kept.
    fs::remove_file(&given).unwrap();
    let (ran, _) = changed.run(&GATE_KEPT);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(!given.exists(), "a run that passed ran again");

    // A commit GitHub lacks goes to the shell as a bundle, and a run that
    // fails there fails here, keeping nothing.
    let head = changed.touching("modules/a/home.nix");
    fs::write(changed.bin.join("status"), "1").unwrap();
    let (ran, _) = changed.run(&GATE_KEPT);
    assert_eq!(ran.status.code(), Some(1), "{ran:?}");
    let fed = fs::read(changed.bin.join("here-was-fed")).unwrap();
    assert!(fed.starts_with(b"# v"), "no bundle came on its input");
    assert!(
        changed.kept_at(&head).is_empty(),
        "a failed run was kept as passed"
    );
}

#[test]
fn what_changed_checks_keeps_of_a_run_here_joins_the_runs_brought_home() {
    // #8062's review, F3 and F19: the daily read of where a gate's time
    // went looks at the runs brought home from builders, so it saw none
    // of a machine's that builds for itself.
    let changed = Changed::new();
    fs::remove_file(changed.offload.join("store")).unwrap();
    executable(&changed.bin.join("sh"), SH);
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    let config = changed.folder.path().join("nix-offload");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("builds-itself"), "").unwrap();
    let near = changed.folder.path().join("changed-checks/runs.jsonl");
    fs::create_dir_all(near.parent().unwrap()).unwrap();
    fs::write(&near, "{\"at\":1}\n").unwrap();
    let home = changed.folder.path().join("nix-offload/changed-runs.jsonl");

    fs::write(changed.bin.join("keeps"), "{\"at\":2}\n").unwrap();
    let (ran, _) = changed.run(&GATE_KEPT);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(
        fs::read_to_string(&home).unwrap_or_default(),
        "{\"at\":2}\n",
        "only the run's own line joins them, never one from before it"
    );

    // A run that fails keeps its line too, and one beside it that wrote
    // the same line meanwhile isn't kept twice.
    changed.touching("modules/a/home.nix");
    fs::write(changed.bin.join("keeps"), "{\"at\":2}\n{\"at\":3}\n").unwrap();
    fs::write(changed.bin.join("status"), "1").unwrap();
    let (ran, _) = changed.run(&GATE_KEPT);
    assert_eq!(ran.status.code(), Some(1), "{ran:?}");
    assert_eq!(
        fs::read_to_string(&home).unwrap(),
        "{\"at\":2}\n{\"at\":3}\n",
        "each line joins them once"
    );

    // Keeping them is never the run's to fail on.
    fs::remove_file(&home).unwrap();
    fs::create_dir(&home).unwrap();
    fs::write(changed.bin.join("status"), "0").unwrap();
    let head = changed.touching("modules/b/home.nix");
    let (ran, _) = changed.run(&GATE_KEPT);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(
        String::from_utf8_lossy(&ran.stderr)
            .contains("couldn't keep changed-checks' runs here with the rest"),
        "lines that couldn't be kept weren't said: {ran:?}"
    );
    assert!(!changed.kept_at(&head).is_empty(), "its pass wasn't kept");
}

#[test]
fn a_changed_run_here_past_four_of_this_machines_own_is_sent_elsewhere_at_once() {
    // #8062's review, F3 and F30: a run here took no turn, so as many
    // evaluated at once as were asked, where a lent builder took four of
    // one machine's. A gate that took nine minutes alone took 14 to 33
    // beside three more. A fifth doesn't wait either: a gate queued is
    // the queue the load was to be spread to end.
    let changed = Changed::new();
    let (held, config) = four_held_here(&changed);
    let given = changed.bin.join("here-was-given");
    // One kept to the lent builders is a session's too, as a fenced
    // session's and the home gate's are: until 5 December it waited, so
    // those queued unheard where they were to be told where to go.
    for before in [&[][..], &["--lent-only"]] {
        let began = test_pace::Timed::start();
        let (ran, _) = changed.run_after(before, &GATE_KEPT);
        assert!(
            began.within(Duration::from_secs(5)),
            "a fifth run here, after {before:?}, waited, and {}: {ran:?}",
            began.said(Duration::from_secs(5))
        );
        assert_eq!(ran.status.code(), Some(75), "after {before:?}: {ran:?}");
        assert!(!given.exists(), "a fifth run here began beside the four");
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(
            said.contains(
                "4 turns for changed-checks runs of its own are all taken, so this one isn't \
                 run here and doesn't wait: take it to another machine that builds for itself\n"
            ),
            "where it goes wasn't said after {before:?}: {ran:?}"
        );
        assert!(
            !said.contains("so changed-checks runs here"),
            "a run turned away said that it runs here: {ran:?}"
        );
        assert!(
            !said.contains("no builder or evaluator answered"),
            "a run turned away blamed builders nobody asked: {ran:?}"
        );
    }
    assert!(
        changed.kept_at(&changed.head).is_empty(),
        "a run turned away was kept as passed"
    );

    // The machine's own file names where, in its first line.
    fs::write(
        config.join("builds-itself"),
        "the second gate seat\nand nothing of this line\n",
    )
    .unwrap();
    let (ran, _) = changed.run(&GATE_KEPT);
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    assert!(
        String::from_utf8_lossy(&ran.stderr)
            .contains("doesn't wait: take it to the second gate seat\n"),
        "the machine's own word of where wasn't said: {ran:?}"
    );

    // With the four gone it runs.
    drop(held);
    let (ran, _) = changed.run(&GATE_KEPT);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(
        String::from_utf8_lossy(&ran.stdout).contains("changed  a"),
        "it didn't run once a turn was free: {ran:?}"
    );
}

/// Makes `changed`'s machine one that builds for itself with its four
/// turns here held, each naming this test's process as the run holding
/// it, as a run here writes it: the turns, and the folder its marks are
/// in.
fn four_held_here(changed: &Changed) -> (Vec<fs::File>, PathBuf) {
    use std::io::Write;
    fs::remove_file(changed.offload.join("store")).unwrap();
    executable(&changed.bin.join("sh"), SH);
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    let config = changed.folder.path().join("nix-offload");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("builds-itself"), "").unwrap();
    // A runtime folder is used only when it's this account's alone, and
    // a temp folder under one with a default ACL is made open to a group.
    let alone = std::os::unix::fs::PermissionsExt::from_mode(0o700);
    fs::set_permissions(changed.folder.path(), alone).unwrap();
    let turns = changed.folder.path().join("nix-offload-there");
    fs::create_dir_all(&turns).unwrap();
    let held = (1..=4)
        .map(|turn| {
            let mut file = fs::File::create(turns.join(format!("changed_here-{turn}"))).unwrap();
            file.lock().unwrap();
            let pid = std::process::id();
            writeln!(file, "pid {pid}, a changed-checks run here from 1000").unwrap();
            file
        })
        .collect();
    (held, config)
}

/// What has a changed-checks run wait for its turn here, as merge-net's
/// gates and main's keeper set it.
const WAITS_HERE: (&str, &str) = ("NIX_OFFLOAD_WAITS_HERE", "1");

#[test]
fn a_changed_run_that_asks_to_wait_here_has_the_turn_one_of_the_four_lets_go() {
    // The merge train's run and its run again have no session to take
    // them elsewhere: turned away, a candidate fell after half an hour
    // and a run again was written down as a gate that failed. Such a
    // run asks to wait, says who holds the turns (#8091's second round,
    // F38 and F57: a wait behind four runs that hang named none of
    // them), and runs on the turn one of the four lets go.
    let changed = Changed::new();
    let (mut held, _) = four_held_here(&changed);
    let given = changed.bin.join("here-was-given");
    std::thread::scope(|scope| {
        let kept =
            scope.spawn(|| changed.ran(&[], &GATE_KEPT, Path::new(NO_SECOND), &[WAITS_HERE]));
        // Three seconds in which the run, turned away, would have ended:
        // no event says a run still waits, only that none came.
        std::thread::sleep(Duration::from_secs(3));
        assert!(
            !kept.is_finished() && !given.exists(),
            "a run that asked to wait didn't wait for a turn here"
        );
        held.pop();
        let (ran, _) = kept.join().unwrap();
        assert_eq!(ran.status.code(), Some(0), "{ran:?}");
        let said = String::from_utf8_lossy(&ran.stderr);
        let waits = "this machine's 4 turns for changed-checks runs of its own are all taken, \
                     and this one is kept to it, so this waits its turn\n";
        let holders = format!("the turns are held by pid {} for ", std::process::id());
        let runs = "this machine builds for itself, so changed-checks runs here\n";
        assert!(
            said.contains(waits),
            "a run that waited didn't say so: {ran:?}"
        );
        assert!(
            said.contains(&holders),
            "a run that waited didn't name the runs holding the turns: {ran:?}"
        );
        assert!(
            said.find(waits) < said.find(runs),
            "it said that it runs here before it had its turn: {ran:?}"
        );
        assert!(given.exists(), "a run that waited its turn never ran");
    });
}

#[test]
fn a_changed_run_that_waited_its_longest_here_is_sent_elsewhere_naming_who_held_the_turns() {
    // #8091's second round, F58 and F65: a run that waits had no end to
    // its wait, so four runs that hang stalled the train with nothing
    // said past the first line.
    let changed = Changed::new();
    let (held, config) = four_held_here(&changed);
    fs::write(config.join("builds-itself"), "the second gate seat\n").unwrap();
    let began = test_pace::Timed::start();
    let settings = [WAITS_HERE, ("NIX_OFFLOAD_WAITS_HERE_LONGEST", "1")];
    let (ran, _) = changed.ran(&[], &GATE_KEPT, Path::new(NO_SECOND), &settings);
    assert!(
        began.within(Duration::from_secs(10)),
        "a run that may wait a second waited on, and {}: {ran:?}",
        began.said(Duration::from_secs(10))
    );
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    let held_by = format!("(held by pid {} for ", std::process::id());
    assert!(
        said.contains("this run waited 1 s for a changed-checks turn here and none was let go")
            && said.contains(&held_by)
            && said.contains("so it isn't run here: take it to the second gate seat\n"),
        "a run past its longest wait didn't say who held the turns and where it goes: {ran:?}"
    );
    assert!(
        !changed.bin.join("here-was-given").exists(),
        "a run that gave up waiting ran all the same"
    );
    drop(held);
}

/// What has a gate that builds wait its turn here behind the runs kept
/// to this machine, as changed-checks sets it.
const WAITS_BEHIND: (&str, &str) = ("NIX_OFFLOAD_WAITS_HERE", "after");

/// The first mark of a run waiting behind on `changed`'s machine.
fn mark_behind(changed: &Changed) -> PathBuf {
    changed
        .folder
        .path()
        .join("nix-offload-there/changed_here-waits-behind-1")
}

/// Whether a run waits behind on `changed`'s machine: its mark says
/// when it began to.
fn waits_behind(changed: &Changed) -> bool {
    fs::read_to_string(mark_behind(changed)).is_ok_and(|began| !began.trim().is_empty())
}

/// sh as the program that asks for a run and ends before it: it starts
/// the command it is given, its words kept in `$SAID`, and ends once
/// `$MARK` says the run waits, or ten seconds on.
const ASKS_AND_ENDS: &str = r#""$@" 2> "$SAID" &
looks=0
while [ ! -s "$MARK" ] && [ "$looks" -lt 100 ]; do
  sleep 0.1
  looks=$((looks + 1))
done
"#;

#[test]
fn a_gate_waiting_behind_gives_up_once_the_program_that_started_it_has_ended() {
    // Council 000046, F4 and F10: the case in `changed/turns` hands the
    // wait a closure that says its asker ended; nothing started a run
    // from a program that then ends. This does, as a deadline that ends
    // changed-checks leaves its nix-offload: the run stops waiting,
    // rather than take a turn an hour on for nobody.
    let changed = Changed::new();
    let (held, _) = four_held_here(&changed);
    let said = changed.folder.path().join("orphan-said");
    let settings = [WAITS_BEHIND, ("NIX_OFFLOAD_WAITS_HERE_LONGEST", "60")];
    let run = changed.to_run(&[], &GATE_KEPT, Path::new(NO_SECOND), &settings);
    let mut shell = Command::new("/bin/sh");
    shell
        .args(["-c", ASKS_AND_ENDS, "sh"])
        .arg(run.get_program())
        .args(run.get_args())
        .current_dir(run.get_current_dir().unwrap())
        .env("SAID", &said)
        .env("MARK", mark_behind(&changed));
    for (name, value) in run.get_envs() {
        match value {
            Some(value) => shell.env(name, value),
            None => shell.env_remove(name),
        };
    }
    let finished = shell.status().unwrap();
    assert!(
        finished.success(),
        "the program that asks didn't run: {finished:?}"
    );
    let ended = "the program that asked for this run ended while it waited its turn here";
    let gave_up = || fs::read_to_string(&said).is_ok_and(|said| said.contains(ended));
    assert!(
        within(30, gave_up),
        "a gate whose asker ended waited on: {:?}",
        fs::read_to_string(&said)
    );
    assert!(
        !changed.bin.join("here-was-given").exists(),
        "a gate whose asker ended ran all the same"
    );
    drop(held);
}

#[test]
fn a_gate_that_waits_behind_the_kept_takes_the_turn_let_go_and_says_where_else_it_could_go() {
    // 8 December: a gate that met four held turns ended 75, and the
    // script that asked for it read no words, so each was asked again by
    // hand. Told to wait behind the kept, it says where else it could
    // go and how to decline, and runs on the turn one of the four lets
    // go.
    let changed = Changed::new();
    let (mut held, config) = four_held_here(&changed);
    fs::write(config.join("builds-itself"), "the second gate seat\n").unwrap();
    let given = changed.bin.join("here-was-given");
    std::thread::scope(|scope| {
        let gate =
            scope.spawn(|| changed.ran(&[], &GATE_KEPT, Path::new(NO_SECOND), &[WAITS_BEHIND]));
        // Its mark says it waits, with when it began: under load three
        // seconds could pass before the run had looked at all.
        assert!(
            within(30, || waits_behind(&changed)),
            "a gate told to wait behind the kept made no mark that says when it came"
        );
        assert!(
            !gate.is_finished() && !given.exists(),
            "a gate told to wait behind the kept didn't wait for a turn here"
        );
        held.pop();
        let (ran, _) = gate.join().unwrap();
        assert_eq!(ran.status.code(), Some(0), "{ran:?}");
        let said = String::from_utf8_lossy(&ran.stderr);
        let waits = "so this waits its turn behind any kept to it; the second gate seat could \
                     take it instead, and with NIX_OFFLOAD_WAITS_HERE=0 set it is turned away \
                     at once rather than waiting\n";
        assert!(
            said.contains(waits),
            "a gate that waited didn't say where else it could go, or how to decline: {ran:?}"
        );
        assert!(given.exists(), "a gate that waited its turn never ran");
    });
}

#[test]
fn a_gate_that_waited_its_longest_behind_the_kept_is_sent_elsewhere() {
    // A wait behind four runs that hang has an end too, and a gate past
    // it is told where to go, as a kept run is.
    let changed = Changed::new();
    let (held, config) = four_held_here(&changed);
    fs::write(config.join("builds-itself"), "the second gate seat\n").unwrap();
    let began = test_pace::Timed::start();
    let settings = [WAITS_BEHIND, ("NIX_OFFLOAD_WAITS_HERE_LONGEST", "1")];
    let (ran, _) = changed.ran(&[], &GATE_KEPT, Path::new(NO_SECOND), &settings);
    assert!(
        began.within(Duration::from_secs(10)),
        "a gate that may wait a second waited on, and {}: {ran:?}",
        began.said(Duration::from_secs(10))
    );
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("for a changed-checks turn here and none came to it (held by pid ")
            && said.contains("so it isn't run here: take it to the second gate seat\n"),
        "a gate past its longest wait didn't say so, or where it goes: {ran:?}"
    );
    assert!(
        !changed.bin.join("here-was-given").exists(),
        "a gate that gave up waiting ran all the same"
    );
    drop(held);
}

#[test]
fn a_gate_told_not_to_wait_is_turned_away_at_once_as_before() {
    // Any value but the two that wait, `0` among them, declines the
    // wait: the run ends 75 at once, as every run did before.
    let changed = Changed::new();
    let (held, _) = four_held_here(&changed);
    let began = test_pace::Timed::start();
    // A longest wait of a second, so one that waited all the same ends
    // here, saying so, rather than an hour on.
    let settings = [
        ("NIX_OFFLOAD_WAITS_HERE", "0"),
        ("NIX_OFFLOAD_WAITS_HERE_LONGEST", "1"),
    ];
    let (ran, _) = changed.ran(&[], &GATE_KEPT, Path::new(NO_SECOND), &settings);
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    assert!(
        began.within(Duration::from_secs(10)),
        "a run told not to wait waited, and {}: {ran:?}",
        began.said(Duration::from_secs(10))
    );
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !said.contains("waits its turn") && !said.contains("this run waited"),
        "a run told not to wait said it waits, or waited: {ran:?}"
    );
    drop(held);
}

#[test]
fn a_gate_told_not_to_wait_takes_no_turn_a_gate_waits_behind_for() {
    // Council 000050, F44: with a turn free and a gate waiting behind,
    // which is so between a turn let go and that gate's next look, a
    // run that declined the wait took the turn, so declining was a way
    // past the line. It is turned away, and one that set nothing, as
    // `merge-net needs` asks, still takes the turn.
    use std::io::Write;
    let changed = Changed::new();
    let (held, _) = four_held_here(&changed);
    drop(held);
    let mut mark = fs::File::create(mark_behind(&changed)).unwrap();
    mark.lock().unwrap();
    writeln!(mark, "1 {}", std::process::id()).unwrap();
    let given = changed.bin.join("here-was-given");
    let declines = [("NIX_OFFLOAD_WAITS_HERE", "0")];
    let (ran, _) = changed.ran(&[], &GATE_KEPT, Path::new(NO_SECOND), &declines);
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("a run waits behind for the next changed-checks turn here"),
        "a run told not to wait didn't say a gate waits behind: {ran:?}"
    );
    assert!(
        !given.exists(),
        "a run told not to wait ran on the turn a gate waited behind for"
    );
    let (ran, _) = changed.ran(&[], &GATE_KEPT, Path::new(NO_SECOND), &[]);
    assert_eq!(
        ran.status.code(),
        Some(0),
        "a run that set nothing was kept from a free turn: {ran:?}"
    );
    assert!(given.exists(), "a run that set nothing never ran");
    drop(mark);
}

/// sh as a machine that builds for itself runs it, with work under way:
/// it makes a checkout under the folder it was given, which it names in
/// `here-under-path`, starts a sleep whose number it keeps in
/// `here-started`, and waits on it.
const SH_AT_WORK: &str = r#"#!/bin/sh
here=$(dirname "$0")
mkdir "$NIX_OFFLOAD_CHECKOUTS/tree"
printf '%s\n' "$NIX_OFFLOAD_CHECKOUTS" > "$here/here-under-path"
sleep 300 &
echo $! > "$here/here-started.new"
mv "$here/here-started.new" "$here/here-started"
wait
"#;

/// Whether a process numbered `pid` is still there.
fn alive(pid: i32) -> bool {
    // SAFETY: signal 0 only asks whether the process can be signalled.
    unsafe { libc::kill(pid, 0) == 0 }
}

/// Waits, up to `seconds`, for `done` to say so, and says whether it did.
fn within(seconds: u64, done: impl Fn() -> bool) -> bool {
    let until = std::time::Instant::now() + Duration::from_secs(seconds);
    while std::time::Instant::now() < until {
        if done() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    done()
}

#[test]
fn a_changed_run_here_thats_killed_ends_what_it_started_and_leaves_no_folder() {
    // Round -000002 of 4 December, F4, F16 and F29, and the round on
    // its fix, F2, F14, F24 and F29: only the shell was told when the
    // run ended, so its evaluation and builds ran on, and the folder of
    // its checkout stayed for good, since nothing sweeps a name that
    // never recurs. A kill is the ordinary end of a gate cut short: a
    // harness's deadline, a session closing.
    let changed = Changed::new();
    fs::remove_file(changed.offload.join("store")).unwrap();
    executable(&changed.bin.join("sh"), SH_AT_WORK);
    let config = changed.folder.path().join("nix-offload");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("builds-itself"), "").unwrap();
    let mut running = there_command(&changed.bin, &changed.offload, changed.folder.path())
        .arg("--changed")
        .args(GATE_KEPT)
        .current_dir(&changed.tree)
        .env("GIT_CONFIG_GLOBAL", &changed.config)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("TMPDIR", changed.folder.path())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let started = changed.bin.join("here-started");
    assert!(within(30, || started.exists()), "the shell never started");
    let work: i32 = fs::read_to_string(&started)
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    let under = fs::read_to_string(changed.bin.join("here-under-path")).unwrap();
    let under = Path::new(under.trim());
    assert!(under.join("tree").exists(), "no checkout was made");

    // KILL, which nix-offload can't hear, so nothing it does on its way
    // out is what ends the work.
    // SAFETY: the process is this test's own child.
    unsafe { libc::kill(running.id().cast_signed(), libc::SIGKILL) };
    running.wait().unwrap();
    let ended = within(20, || !alive(work));
    if !ended {
        // SAFETY: the sleep this test's stand-in started.
        unsafe { libc::kill(work, libc::SIGKILL) };
    }
    assert!(ended, "what the run started outlived it");
    assert!(
        within(20, || !under.exists()),
        "the killed run's folder, checkout and all, was left behind"
    );
}

#[test]
fn a_changed_run_a_busy_lent_builder_turns_away_goes_to_the_other() {
    // On 8 November runs queued at one lent builder for an hour while the
    // other stood idle, since each run takes the one its turn names.
    let changed = Changed::new();
    let more = changed.second();
    fs::write(changed.bin.join("busy-nix-offload"), "").unwrap();
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    let (ran, _) = changed.run_beside(&["--name-only", "--system", "x86_64-linux"], &more);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let asked = changed.asked();
    assert_eq!(
        asked.last(),
        Some(&("nix-offload-more".to_owned(), true)),
        "{asked:?}"
    );
    assert!(asked.iter().all(|(_, marked)| *marked), "{asked:?}");
    assert!(String::from_utf8_lossy(&ran.stdout).contains("changed  a"));
}

#[test]
fn a_changed_run_both_lent_builders_turn_away_waits_at_the_first_it_asked() {
    let changed = Changed::new();
    let more = changed.second();
    fs::write(changed.bin.join("busy-nix-offload"), "").unwrap();
    fs::write(changed.bin.join("busy-nix-offload-more"), "").unwrap();
    let (ran, _) = changed.run_beside(&["--name-only", "--system", "x86_64-linux"], &more);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let asked = changed.asked();
    assert_eq!(asked.len(), 3, "{asked:?}");
    assert_ne!(asked[0].0, asked[1].0, "{asked:?}");
    assert_eq!(
        asked[2],
        (asked[0].0.clone(), false),
        "waits at the first, unmarked: {asked:?}"
    );
    assert!(asked[0].1 && asked[1].1, "{asked:?}");
}

#[test]
fn a_changed_run_passes_over_a_lent_builder_whose_slots_are_full() {
    // On 29 November a lent builder running as many builds as it runs at
    // once took a gate whose 27 checks took 1671 s to build there, while
    // an idle VM builder built 27 in 202 s.
    let changed = Changed::new();
    let more = changed.second();
    fs::write(changed.bin.join("slots-nix-offload"), "32 32\n").unwrap();
    fs::write(changed.bin.join("slots-nix-offload-more"), "3 32\n").unwrap();
    let (ran, _) = changed.run_beside(&["--name-only", "--system", "x86_64-linux"], &more);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let asked = changed.asked();
    assert_eq!(
        asked,
        [("nix-offload-more".to_owned(), true)],
        "only the one with room is sent the run"
    );
    // Each run takes the two in turn by its process, so the full one is
    // read, and passed over, only on the turns that ask it first.
    let read = fs::read_to_string(changed.bin.join("slots-asked")).unwrap();
    let full_first = read.lines().next() == Some("nix-offload");
    assert_eq!(
        String::from_utf8_lossy(&ran.stderr).contains(
            "nix-offload runs as many builds as it runs at once, so this run asks the next"
        ),
        full_first,
        "passed over exactly when read first, slots read of {read:?}: {ran:?}"
    );
    assert_eq!(
        read.lines().count(),
        if full_first { 2 } else { 1 },
        "each builder is read only as it comes: {read:?}"
    );
}

#[test]
fn a_changed_run_with_both_lent_builders_full_waits_at_the_first_passed_over() {
    let changed = Changed::new();
    let more = changed.second();
    fs::write(changed.bin.join("slots-nix-offload"), "32 32\n").unwrap();
    fs::write(changed.bin.join("slots-nix-offload-more"), "33 32\n").unwrap();
    let (ran, _) = changed.run_beside(&["--name-only", "--system", "x86_64-linux"], &more);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let asked = changed.asked();
    // Each run takes the two in turn by its process, so either is first.
    assert_eq!(asked.len(), 1, "one run, sent once: {asked:?}");
    assert!(!asked[0].1, "it waits there, unmarked: {asked:?}");
    let stderr = String::from_utf8_lossy(&ran.stderr);
    let passed: Vec<_> = stderr
        .lines()
        .filter(|line| line.contains(" runs as many builds as it runs at once, so this run"))
        .collect();
    assert_eq!(passed.len(), 2, "both are passed over: {stderr}");
    assert!(
        passed[0].starts_with(&format!("nix-offload: {} runs", asked[0].0)),
        "the first passed over is where it waits: {stderr}"
    );
}

#[test]
fn a_changed_run_asks_first_the_lent_builder_keeping_its_base_evaluated() {
    // keep-main keeps each head of main on one lent builder, and on 12
    // November 23 of 54 runs evaluated their base again on the other.
    let changed = Changed::new();
    let more = changed.second();
    for host in ["nix-offload", "nix-offload-more"] {
        fs::write(changed.bin.join(format!("kept-{host}")), &changed.head).unwrap();
        // Each run takes the two in turn by its process, so runs go on
        // until one whose turn named the other was sent here instead. A
        // run that passed at the commit is only said again, so each
        // forgets it.
        let mut runs = 0;
        let mut moved = false;
        while runs < 24 && !moved {
            let _ = fs::remove_file(changed.bin.join("ssh-sent"));
            let _ = fs::remove_dir_all(changed.folder.path().join("nix-offload/passed"));
            let (ran, _) = changed.run_beside(&["--name-only", "--system", "x86_64-linux"], &more);
            assert_eq!(ran.status.code(), Some(0), "{ran:?}");
            let asked = changed.asked();
            assert_eq!(asked.len(), 1, "went beyond the first: {asked:?}");
            assert_eq!(
                asked[0].0, host,
                "didn't go where its base is kept: {asked:?}"
            );
            runs += 1;
            moved = String::from_utf8_lossy(&ran.stderr).contains("so this run asks it first");
        }
        assert!(moved, "no run's turn named the other in {runs} runs");
        fs::remove_file(changed.bin.join(format!("kept-{host}"))).unwrap();
        let kept_asked = fs::read_to_string(changed.bin.join("asked-kept")).unwrap_or_default();
        assert_eq!(
            kept_asked.lines().count(),
            2 * runs,
            "each run asks both: {kept_asked}"
        );
        fs::remove_file(changed.bin.join("asked-kept")).unwrap();
    }
}

#[test]
fn a_changed_run_whose_keeping_builder_is_busy_goes_to_the_other() {
    let changed = Changed::new();
    let more = changed.second();
    fs::write(changed.bin.join("kept-nix-offload-more"), &changed.head).unwrap();
    fs::write(changed.bin.join("busy-nix-offload-more"), "").unwrap();
    let (ran, _) = changed.run_beside(&["--name-only", "--system", "x86_64-linux"], &more);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let asked = changed.asked();
    assert_eq!(
        asked,
        [
            ("nix-offload-more".to_owned(), true),
            ("nix-offload".to_owned(), true)
        ],
        "didn't ask the keeper first and then the other: {asked:?}"
    );
}

#[test]
fn a_changed_run_gives_the_other_lent_builder_the_checks_its_base_kept() {
    // From 11:00 to 15:00 on 12 November 78 runs evaluated a base, of only
    // 46 bases: 32 were the other builder evaluating one again.
    let changed = Changed::new();
    let more = changed.second();
    fs::write(changed.bin.join("kept-nix-offload-more"), &changed.head).unwrap();
    fs::write(
        changed.bin.join("kept-checks-nix-offload-more"),
        "{\"a\":\"x\"}",
    )
    .unwrap();
    fs::write(
        changed.bin.join("kept-reads-nix-offload-more"),
        "{\"read\":[]}",
    )
    .unwrap();
    let (ran, _) = changed.run_beside(&["--name-only", "--system", "x86_64-linux"], &more);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(
        fs::read_to_string(changed.bin.join("took-kept-nix-offload"))
            .ok()
            .as_deref(),
        Some("{\"a\":\"x\"}{\"read\":[]}"),
        "the other builder wasn't given what the keeper kept, checks first"
    );
    assert!(
        !changed.bin.join("took-kept-nix-offload-more").exists(),
        "the keeper was given its own checks back"
    );
    let asked = changed.asked();
    assert_eq!(asked.len(), 1, "the copy was sent as a run: {asked:?}");
}

#[test]
fn what_each_check_read_alone_is_given_where_no_vm_tests_reads_are_kept() {
    // Keeps trace each VM test alone and keep no joint trace of them, and
    // on 14 November neither builder held the other's alone records, so 15
    // of 38 keeps carried from an older record than the newest.
    let changed = Changed::new();
    let more = changed.second();
    fs::write(changed.bin.join("kept-nix-offload-more"), &changed.head).unwrap();
    fs::write(
        changed.bin.join("kept-checks-nix-offload-more"),
        "{\"a\":\"x\"}",
    )
    .unwrap();
    fs::write(
        changed.bin.join("kept-alone-nix-offload-more"),
        "{\"checks\":{}}",
    )
    .unwrap();
    let (ran, _) = changed.run_beside(&["--name-only", "--system", "x86_64-linux"], &more);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(
        fs::read_to_string(changed.bin.join("took-kept-nix-offload"))
            .ok()
            .as_deref(),
        Some("{\"a\":\"x\"}{\"checks\":{}}"),
        "the other builder wasn't given what each check read alone, after the checks"
    );
}

#[test]
fn a_keep_whose_base_kept_no_reads_is_kept_once_its_checks_are_copied() {
    // A base whose tracing failed keeps its checks and no reads, and a
    // keep that counted a missing record as a failed copy ended as one
    // nothing took, to be sent again without end.
    let changed = Changed::new();
    let more = changed.second();
    for host in ["nix-offload", "nix-offload-more"] {
        fs::write(
            changed.bin.join(format!("kept-checks-{host}")),
            "{\"a\":\"x\"}",
        )
        .unwrap();
    }
    let (ran, _) = changed.run_beside(
        &["--name-only", "--keep-base", "--system", "x86_64-linux"],
        &more,
    );
    assert_eq!(
        ran.status.code(),
        Some(0),
        "a keep with no reads to copy ended as one a builder lacks: {ran:?}"
    );
    let took: Vec<String> = ["nix-offload", "nix-offload-more"]
        .iter()
        .filter_map(|host| fs::read_to_string(changed.bin.join(format!("took-kept-{host}"))).ok())
        .collect();
    assert_eq!(
        took,
        ["{\"a\":\"x\"}"],
        "the other builder wasn't given the keep's checks alone"
    );
}

/// `changed`'s main moved on from its kept head in a folder of its own,
/// with a change on it in another, and a lent builder listing the kept
/// head's checks.
fn changed_past_a_kept_main(changed: &Changed) {
    let git = |arguments: &[&str]| git(&changed.tree, &changed.config, arguments);
    fs::create_dir_all(changed.tree.join("modules/two")).unwrap();
    fs::write(changed.tree.join("modules/two/b"), "two\n").unwrap();
    git(&["add", "modules/two/b"]);
    git(&["commit", "-q", "-m", "main moves"]);
    let main = git(&["rev-parse", "HEAD"]);
    git(&["update-ref", "refs/remotes/origin/main", &main]);
    fs::create_dir_all(changed.tree.join("modules/one")).unwrap();
    fs::write(changed.tree.join("modules/one/a"), "one\n").unwrap();
    git(&["add", "modules/one/a"]);
    git(&["commit", "-q", "-m", "the change"]);
    fs::write(
        changed.bin.join("kept-listing-nix-offload"),
        format!("{}-x86_64-linux.json\nrest\n", changed.head),
    )
    .unwrap();
}

#[test]
fn a_change_whose_base_isnt_kept_is_checked_on_the_main_that_is() {
    // From 13:40 to 17:40 on 12 November 100 of 211 runs evaluated their
    // base, and 81 of those bases had merged under 6 minutes before.
    let changed = Changed::new();
    changed_past_a_kept_main(&changed);
    let (ran, _) = changed.run(&["--name-only", "--system", "x86_64-linux"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    let short = &changed.head[..12];
    assert!(
        said.contains("'s change replayed as ") && said.contains(&format!(" onto {short}")),
        "it didn't say it checked the change on the kept main: {said}"
    );
    assert!(
        said.contains("what passed is "),
        "it didn't say what passed was the replay: {said}"
    );
    assert_eq!(changed.asked().len(), 1, "the listing was sent as a run");
}

#[test]
fn a_replayed_change_that_fails_runs_again_on_its_own_base() {
    let changed = Changed::new();
    changed_past_a_kept_main(&changed);
    fs::write(changed.bin.join("fails-once"), "").unwrap();
    let (ran, _) = changed.run(&["--name-only", "--system", "x86_64-linux"]);
    assert_eq!(
        ran.status.code(),
        Some(0),
        "a replay failed a run that passes on its own base: {ran:?}"
    );
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("failed, so the change runs again on its own base"),
        "it didn't say why it ran again: {said}"
    );
    assert_eq!(changed.asked().len(), 2, "it didn't run again, once");
}

#[test]
fn a_changed_run_with_one_lent_builder_asks_nothing_of_kept_bases() {
    let changed = Changed::new();
    fs::write(changed.bin.join("kept-nix-offload"), &changed.head).unwrap();
    let (ran, _) = changed.run(&["--name-only", "--system", "x86_64-linux"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(
        !changed.bin.join("asked-kept").exists(),
        "asked with nowhere else to go"
    );
}

/// A warm VM builder standing in `changed`'s folder, as its lender names it.
fn warm_vm(changed: &Changed) {
    let vm = changed.folder.path().join("offload-vm");
    fs::create_dir_all(&vm).unwrap();
    fs::write(vm.join("lender"), std::process::id().to_string()).unwrap();
    fs::write(
        vm.join("store"),
        STORE.replace("nix-offload", "nix-offload-vm"),
    )
    .unwrap();
}

#[test]
fn a_changed_run_both_lent_builders_turn_away_goes_to_a_warm_vm_builder() {
    // On 10 November evaluations took 4.7 minutes with three or fewer on
    // a lent builder and 7.5 with seven or more, while warm VM builders
    // stood idle beside them.
    let changed = Changed::new();
    let more = changed.second();
    warm_vm(&changed);
    fs::write(changed.bin.join("busy-nix-offload"), "").unwrap();
    fs::write(changed.bin.join("busy-nix-offload-more"), "").unwrap();
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    let (ran, _) = changed.run_beside(&["--name-only", "--system", "x86_64-linux"], &more);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let asked = changed.asked();
    assert_eq!(
        asked.last(),
        Some(&("nix-offload-vm".to_owned(), true)),
        "{asked:?}"
    );
    assert_eq!(asked.len(), 3, "{asked:?}");
    let said = String::from_utf8_lossy(&ran.stdout);
    assert!(said.contains("changed  a"), "what it said: {said}");
}

#[test]
fn a_changed_run_every_builder_turns_away_waits_at_the_first_lent_one() {
    let changed = Changed::new();
    let more = changed.second();
    warm_vm(&changed);
    for host in ["nix-offload", "nix-offload-more", "nix-offload-vm"] {
        fs::write(changed.bin.join(format!("busy-{host}")), "").unwrap();
    }
    let (ran, _) = changed.run_beside(&["--name-only", "--system", "x86_64-linux"], &more);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let asked = changed.asked();
    assert_eq!(asked.len(), 4, "{asked:?}");
    assert_eq!(asked[2], ("nix-offload-vm".to_owned(), true), "{asked:?}");
    assert_eq!(
        asked[3],
        (asked[0].0.clone(), false),
        "waits at the first lent builder, unmarked: {asked:?}"
    );
    assert_ne!(asked[0].0, "nix-offload-vm", "{asked:?}");
}

#[test]
fn a_changed_run_with_one_lent_builder_waits_there_unmarked() {
    // With nowhere else to go, a run turned away would only come back and
    // send its tree again.
    let changed = Changed::new();
    fs::write(changed.bin.join("busy-nix-offload"), "").unwrap();
    let (ran, sent) = changed.run(&["--name-only", "--system", "x86_64-linux"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(changed.asked(), [("nix-offload".to_owned(), false)]);
    assert!(!sent.unwrap().contains("NIX_OFFLOAD_MOVES"));
}

#[test]
fn a_changed_run_sent_first_tells_the_builders_gate_so() {
    // As the net's runs are, so the gate lets it past the sessions' runs
    // waiting for a turn; a run not sent first isn't marked.
    let changed = Changed::new();
    let (ran, sent) = changed.run_after(&["--first"], &["--no-vm", "--system", "x86_64-linux"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let sent = sent.unwrap();
    assert!(
        sent.contains("NIX_OFFLOAD_FIRST=1 env -u NIX_OFFLOAD_CHECKOUTS nix run .#changed-checks"),
        "{sent}"
    );
    let _ = fs::remove_dir_all(changed.folder.path().join("nix-offload/passed"));
    let (ran, sent) = changed.run(&["--no-vm", "--system", "x86_64-linux"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(!sent.unwrap().contains("NIX_OFFLOAD_FIRST"));
}

#[test]
fn a_changed_run_kept_to_the_lent_builders_runs_this_machines_changed_checks() {
    // A fenced session writes its commits, so the changed-checks a commit
    // names would run what the session put there, on the builder and as
    // the person, and say what passed (12 November).
    let Some(own) = option_env!("NIX_OFFLOAD_CHANGED_CHECKS") else {
        panic!("built without a changed-checks of its own, which package.nix gives it");
    };
    let package = own
        .strip_suffix("/bin/changed-checks")
        .expect("a program in a package's bin");
    let changed = Changed::new();
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    let arguments = ["--build", "--no-vm", "--system", "x86_64-linux"];
    let (ran, sent) = changed.run_after(&["--lent-only"], &arguments);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let sent = sent.expect("it's sent");
    assert!(
        sent.contains(&format!("{own} --build --no-vm --system x86_64-linux")),
        "run by its store path: {sent}"
    );
    assert!(
        !sent.contains("nix run"),
        "nothing the commit names runs: {sent}"
    );
    let calls = fs::read_to_string(changed.bin.join("nix-calls")).unwrap();
    assert!(
        calls.lines().any(|call| {
            call.starts_with("copy --to ssh-ng://nix-offload?")
                && call.ends_with(&format!(" {package}"))
        }),
        "its package goes up to the builder: {calls}"
    );
    // What's kept as passed names the commit it was sent and the run as
    // it was asked, and the far side only what it named.
    let kept = fs::read_to_string(
        changed
            .folder
            .path()
            .join("nix-offload/passed")
            .join(&changed.head),
    )
    .unwrap();
    let run: serde_json::Value = kept
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .find(|line| line.get("run").is_some())
        .unwrap_or_else(|| panic!("no run kept: {kept}"));
    assert_eq!(run["run"], serde_json::json!(arguments), "{kept}");
    assert_eq!(run["printed"], "changed  a\n", "{kept}");
}

#[test]
fn changed_checks_go_to_a_vm_builder_that_stands_while_no_lent_builder_answers() {
    // From 01:00 to 08:05 on 8 November the lent builders' disks stalled
    // them, and every `there --changed` waited on them and ended 69,
    // while the VM builders took every VM test sent them by name.
    let changed = Changed::new();
    fs::write(
        changed.offload.join("lender"),
        std::process::id().to_string(),
    )
    .unwrap();
    fs::write(changed.bin.join("unreached-nix-offload"), "").unwrap();
    let vm = changed.folder.path().join("offload-vm");
    fs::create_dir(&vm).unwrap();
    fs::write(vm.join("lender"), std::process::id().to_string()).unwrap();
    fs::write(
        vm.join("store"),
        STORE.replace("nix-offload", "nix-offload-vm"),
    )
    .unwrap();
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    let began = test_pace::Timed::start();
    let (ran, sent) = changed.run(&["--name-only", "--system", "x86_64-linux"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(
        began.within(std::time::Duration::from_secs(60)),
        "sent on at once, not after waiting for a lent builder: it {}",
        began.said(std::time::Duration::from_secs(60))
    );
    let hosts = fs::read_to_string(changed.bin.join("ssh-hosts")).unwrap();
    assert_eq!(hosts.lines().last(), Some("nix-offload-vm"), "{hosts}");
    let sent = sent.unwrap();
    assert!(sent.contains("changed-checks -- --name-only"), "{sent}");
    assert!(String::from_utf8_lossy(&ran.stdout).contains("changed  a"));
}

#[test]
fn a_changed_run_for_a_system_only_a_machine_nearby_builds_is_named_then_built_there() {
    // The lent builders build for Intel Linux alone, so a changed run for
    // a Mac's system sent whole to one could only fail there, while a Mac
    // nearby, which builds for it, stood idle.
    let changed = Changed::new();
    let answering = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    fs::create_dir_all(changed.folder.path().join("nix-offload")).unwrap();
    fs::write(
        changed.folder.path().join("nix-offload/nearby"),
        format!("{} mac aarch64-darwin\n", answering.local_addr().unwrap()),
    )
    .unwrap();
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    fs::write(changed.bin.join("load-mac"), QUIET).unwrap();
    let (ran, _) = changed.run(&["--build", "--system", "aarch64-darwin"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let sent = fs::read_to_string(changed.bin.join("ssh-sent")).unwrap();
    let to = |host: &str| -> Vec<String> {
        sent.lines()
            .filter(|line| line.split_once(' ').is_some_and(|(on, _)| on == host))
            .map(str::to_owned)
            .collect()
    };
    let lent = to("nix-offload");
    assert!(
        lent.iter()
            .any(|line| line.contains("changed-checks -- --system aarch64-darwin --name-only")),
        "the lent builder only names what changed: {sent}"
    );
    assert!(
        !lent.iter().any(|line| line.contains("--build")),
        "and builds none of it: {sent}"
    );
    assert!(
        to("mac")
            .iter()
            .any(|line| line.contains("nix build") && line.contains("checks.aarch64-darwin.a")),
        "what it named builds on the machine nearby: {sent}"
    );
    assert!(
        String::from_utf8_lossy(&ran.stdout).contains("changed  a"),
        "what it named comes here: {ran:?}"
    );
}

/// What a Linux gate run asks, as a session's gate does, naming no system.
const GATE: [&str; 2] = ["--build", "--no-vm"];

/// The gate's run as it's kept, naming the system it ran for.
const GATE_KEPT: [&str; 4] = ["--build", "--no-vm", "--system", "x86_64-linux"];

#[test]
fn a_change_a_macs_checks_read_is_compared_on_the_mac_too() {
    // On 15 November a Mac built its whole set alone for the first time,
    // and 53 of its 256 checks failed or didn't evaluate: no gate had
    // compared them, so nothing ever said so.
    let changed = Changed::new();
    let answering = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    changed.mac_at(answering.local_addr().unwrap());
    let head = changed.touching("modules/zsh/home.nix");
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    // Busy, but within its room.
    fs::write(
        changed.bin.join("load-mac"),
        "{ 11.90 10.00 9.00 }\n12\n0\n80 0 60\n",
    )
    .unwrap();

    let (ran, _) = changed.run(&GATE);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let lent = changed.sent_to("nix-offload");
    assert!(
        lent.iter()
            .any(|line| line.contains("--system aarch64-darwin") && line.contains("--name-only")),
        "the lent builder names what changed for a Mac: {lent:?}"
    );
    let mac = changed.sent_to("mac");
    assert!(
        mac.iter()
            .any(|line| line.contains("nix build") && line.contains("checks.aarch64-darwin.a")),
        "and the Mac builds it: {mac:?}"
    );
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains(
            "modules/zsh/home.nix is read by a Mac's checks, so they're compared there too: mac \
             has room, at 80% free and 0 swap-outs over 60 s and load 11.9 over a minute and \
             10.0 over five on 12 processors"
        ),
        "{ran:?}"
    );
    let kept = changed.kept_at(&head);
    assert!(
        kept.iter()
            .any(|line| line["run"] == serde_json::json!(GATE_KEPT)),
        "the gate's pass is kept once the Mac's passed: {kept:?}"
    );
}

#[test]
fn a_change_a_macs_checks_read_waits_while_the_mac_has_no_room_kept_as_skipped() {
    // On 16 November seven gates sent their comparisons to a Mac at load
    // 110 to 130 on 12 processors, and its person's own build missed twice.
    let changed = Changed::new();
    let answering = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    changed.mac_at(answering.local_addr().unwrap());
    let head = changed.touching("modules/zsh/home.nix");
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    fs::write(changed.bin.join("load-mac"), "{ 120.98 88.31 65.93 }\n12\n").unwrap();

    let (ran, _) = changed.run(&GATE);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let sent = fs::read_to_string(changed.bin.join("ssh-sent")).unwrap();
    assert!(
        !sent.contains("aarch64-darwin"),
        "nothing went for a Mac: {sent}"
    );
    let because =
        "mac has no room, at load 121.0 over a minute and 88.3 over five on 12 processors";
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains(because),
        "it never said why it waited: {ran:?}"
    );
    let kept = changed.kept_at(&head);
    assert!(
        kept.iter().any(|line| line["because"] == because),
        "the comparison wasn't kept as skipped and owed: {kept:?}"
    );
}

#[test]
fn a_gates_mac_comparison_waits_while_the_mac_builds_another_kept_as_skipped() {
    // At 04:50 on 18 November a Mac under its load but building a
    // session's darwin run took a comparison beside it, and reached 60.
    let changed = Changed::new();
    let answering = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    changed.mac_at(answering.local_addr().unwrap());
    let head = changed.touching("modules/zsh/home.nix");
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    fs::write(changed.bin.join("load-mac"), "{ 6.00 8.00 7.00 }\n12\n1\n").unwrap();

    let (ran, _) = changed.run(&GATE);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let sent = fs::read_to_string(changed.bin.join("ssh-sent")).unwrap();
    assert!(
        !sent.contains("aarch64-darwin"),
        "a comparison went beside another's build: {sent}"
    );
    let because = "mac has no room, building 1 run sent to it already, at load 6.0 over a \
                   minute and 8.0 over five on 12 processors";
    let kept = changed.kept_at(&head);
    assert!(
        kept.iter().any(|line| line["because"] == because),
        "the comparison wasn't kept as skipped and owed: {kept:?}"
    );
}

/// What the net asks for, to build a Mac's checks itself.
const FOR_A_MAC: [&str; 4] = ["--build", "--no-vm", "--system", "aarch64-darwin"];

#[test]
fn a_build_for_a_busy_macs_system_waits_as_one_nothing_built() {
    // On 17 November the net's own run for a Mac, which no gate's room
    // held, woke the Mac's Linux VM at a load over 100 on 12 processors.
    let changed = Changed::new();
    let answering = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    changed.mac_at(answering.local_addr().unwrap());
    changed.touching("modules/zsh/home.nix");
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    fs::write(changed.bin.join("load-mac"), "{ 120.98 88.31 65.93 }\n12\n").unwrap();

    let (ran, _) = changed.run(&FOR_A_MAC);
    assert_eq!(ran.status.code(), Some(69), "{ran:?}");
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains(
            "mac has no room, at load 121.0 over a minute and 88.3 over five on 12 processors, so \
             a run for its system waits"
        ),
        "it never said why it waited: {ran:?}"
    );
    // A back-off says its own line once and no kit failure line, which a
    // unit's journal would mark an error.
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(
        said.matches("waits, ended as one nothing built").count(),
        1,
        "the hold wasn't said once: {said}"
    );
    assert!(
        !said.contains('\u{2715}'),
        "a busy Mac's hold was said as a failure: {said}"
    );
    let sent = fs::read_to_string(changed.bin.join("ssh-sent")).unwrap_or_default();
    assert!(
        !sent.contains("aarch64-darwin"),
        "something went for a busy Mac: {sent}"
    );
}

/// That while machines nearby are held, an evaluator, which is one, is
/// neither asked whether it answers at `answering` nor sent anything by
/// `run`, given its settings, with its stand-ins in `bin` and its state in
/// `state`, and the run says why it evaluated nowhere. Round -000011's A:
/// a grant lets its run past the hold to a Mac alone, so that holds for
/// the run a grant names too.
fn held_evaluator_is_asked_nothing(
    run: &RunGiven<'_>,
    bin: &Path,
    state: &Path,
    answering: &std::net::TcpListener,
) {
    held_evaluator_is_asked_nothing_by(&|| run(&[]), bin, state, answering);
    granted(state, KEY);
    let keyed = || run(&[("NIX_OFFLOAD_MAC_GRANT", KEY)]);
    held_evaluator_is_asked_nothing_by(&keyed, bin, state, answering);
    fs::remove_file(state.join("nix-offload/granted/grant")).unwrap();
}

/// A run, given settings for its environment.
type RunGiven<'a> = dyn Fn(&[(&str, &str)]) -> std::process::Output + 'a;

/// [`held_evaluator_is_asked_nothing`], for one `run`.
fn held_evaluator_is_asked_nothing_by(
    run: &dyn Fn() -> std::process::Output,
    bin: &Path,
    state: &Path,
    answering: &std::net::TcpListener,
) {
    let hold = state.join("nix-offload/nearby-held");
    fs::write(&hold, "velocity holds the Mac's builds\n").unwrap();
    let _ = fs::remove_file(bin.join("ssh-was-given"));
    let ran = run();
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains(
            "machines nearby are held (velocity holds the Mac's builds), so no evaluator \
             evaluates this"
        ),
        "it didn't say the hold kept it from the evaluator: {ran:?}"
    );
    assert!(
        !bin.join("ssh-was-given").exists(),
        "the held evaluator was sent something"
    );
    assert!(
        !knocked(answering),
        "the held evaluator was asked whether it answers"
    );
    fs::remove_file(&hold).unwrap();
}

/// Grants the run carrying `key` past the hold of the machines nearby in
/// `state`, for the next ten minutes.
fn granted(state: &Path, key: &str) {
    let until = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
        + 600;
    fs::write(
        grant_folder(state).join("grant"),
        format!("{key} {until}\n"),
    )
    .unwrap();
}

/// The grant's folder in `state`, made as activation makes it, real and
/// at 0700, where it isn't already.
fn grant_folder(state: &Path) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let folder = state.join("nix-offload/granted");
    fs::create_dir_all(&folder).unwrap();
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).unwrap();
    folder
}

/// Whether anything connected to `mac` since it began listening, as
/// asking whether a Mac answers does, though nothing it sent came: the
/// kernel takes a connection into its queue unasked.
fn knocked(mac: &std::net::TcpListener) -> bool {
    mac.set_nonblocking(true).unwrap();
    mac.accept().is_ok()
}

/// Holds the machines nearby of `changed`, saying `why`.
fn held(changed: &Changed, why: &str) {
    fs::write(changed.folder.path().join("nix-offload/nearby-held"), why).unwrap();
}

#[test]
fn a_build_for_a_held_macs_system_waits_and_asks_the_mac_nothing() {
    // From 21:54 on 30 November, under velocity's hold on a Mac's builds,
    // runs from peers' trees went to it. A held Mac is asked nothing, not
    // even whether it answers, so one asleep holds the run just the same.
    let changed = Changed::new();
    let mac = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    changed.mac_at(mac.local_addr().unwrap());
    held(&changed, "velocity holds the Mac's builds\n");
    changed.touching("modules/zsh/home.nix");
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();

    let (ran, _) = changed.run(&FOR_A_MAC);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(ran.status.code(), Some(69), "{ran:?}");
    assert_eq!(
        said.matches(
            "machines nearby are held (velocity holds the Mac's builds), so a run for a Mac's \
             system waits, ended as one nothing built"
        )
        .count(),
        1,
        "the hold wasn't said once: {said}"
    );
    assert!(
        changed.sent_to("mac").is_empty(),
        "the held Mac was asked something: {:?}",
        changed.sent_to("mac")
    );
    assert!(!knocked(&mac), "the held Mac was asked whether it answers");
}

#[test]
fn a_gates_mac_comparison_under_a_hold_is_kept_as_skipped_and_asks_the_mac_nothing() {
    let changed = Changed::new();
    let answering = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    changed.mac_at(answering.local_addr().unwrap());
    held(&changed, "velocity holds the Mac's builds\n");
    let head = changed.touching("modules/zsh/home.nix");
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();

    let (ran, _) = changed.run(&GATE);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(
        changed.sent_to("mac").is_empty(),
        "the held Mac was asked something: {:?}",
        changed.sent_to("mac")
    );
    assert!(
        !knocked(&answering),
        "the held Mac was asked whether it answers"
    );
    let because = "machines nearby are held (velocity holds the Mac's builds)";
    let kept = changed.kept_at(&head);
    assert!(
        kept.iter().any(|line| line["because"] == because),
        "the comparison wasn't kept as skipped and owed: {kept:?}"
    );
}

// Round -000011's A: the grant exists for a run for a Mac's system and a
// gate's Mac comparison, so each goes past the hold with the key its grant
// names, and is held still without it.
#[test]
fn a_granted_run_for_a_mac_and_its_comparison_go_past_the_hold_with_its_key_alone() {
    let changed = Changed::new();
    let mac = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    changed.mac_at(mac.local_addr().unwrap());
    held(&changed, "velocity holds the Mac's builds\n");
    granted(changed.folder.path(), KEY);
    let head = changed.touching("modules/zsh/home.nix");
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    fs::write(
        changed.bin.join("load-mac"),
        "{ 8.00 11.00 4.00 }\n12\n0\n80 0 60\n",
    )
    .unwrap();
    let keyed = [("NIX_OFFLOAD_MAC_GRANT", KEY)];
    let nowhere = Path::new(NO_SECOND);

    let (ran, _) = changed.run(&FOR_A_MAC);
    assert_eq!(
        ran.status.code(),
        Some(69),
        "a run with no key went: {ran:?}"
    );
    assert!(!knocked(&mac), "a run with no key asked the held Mac");
    let (ran, _) = changed.ran(&[], &FOR_A_MAC, nowhere, &keyed);
    assert_eq!(
        ran.status.code(),
        Some(0),
        "the granted run was held: {ran:?}"
    );
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains("mac has room"),
        "the granted run didn't read the Mac's room: {ran:?}"
    );

    let (ran, _) = changed.run(&GATE);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let because = "machines nearby are held (velocity holds the Mac's builds)";
    assert!(
        changed
            .kept_at(&head)
            .iter()
            .any(|line| line["because"] == because),
        "a comparison with no key wasn't kept as skipped: {ran:?}"
    );
    // That run passed, and is kept, so it's forgotten to be asked anew.
    // Round -000004's A: the granted run above sent the Mac the same
    // build, so what was sent is forgotten too.
    fs::remove_dir_all(changed.folder.path().join("nix-offload/passed")).unwrap();
    fs::remove_file(changed.bin.join("ssh-sent")).unwrap();
    let (ran, _) = changed.ran(&[], &GATE, nowhere, &keyed);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains("so they're compared there too"),
        "the granted comparison wasn't sent the Mac: {ran:?}"
    );
    // Round -000016's A: that line comes before the comparison's own run,
    // which reads the hold and the grant again, so the Mac's build and
    // what's kept show the comparison itself went past the hold.
    let mac = changed.sent_to("mac");
    assert!(
        mac.iter()
            .any(|line| line.contains("nix build") && line.contains("checks.aarch64-darwin.a")),
        "the granted comparison's own run didn't build on the Mac: {mac:?}"
    );
    // Round -000004's B: a comparison held for any reason is kept as
    // skipped, so none may be.
    let kept = changed.kept_at(&head);
    assert!(
        !kept.is_empty() && kept.iter().all(|line| line.get("skipped").is_none()),
        "the granted comparison was kept as skipped: {kept:?}"
    );
}

#[test]
fn a_build_for_a_mac_busy_for_five_minutes_waits_though_its_last_minute_was_quiet() {
    // At 08:58 on 17 November two runs for a Mac went at a five-minute
    // load of 60 to 80 on 12 processors: a gate that reads the last
    // minute alone lets a run through each lull.
    let changed = Changed::new();
    let answering = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    changed.mac_at(answering.local_addr().unwrap());
    changed.touching("modules/zsh/home.nix");
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    fs::write(changed.bin.join("load-mac"), "{ 20.00 60.00 80.00 }\n12\n").unwrap();

    let (ran, _) = changed.run(&FOR_A_MAC);
    assert_eq!(ran.status.code(), Some(69), "{ran:?}");
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains(
            "mac has no room, at load 20.0 over a minute and 60.0 over five on 12 processors"
        ),
        "it never said the five-minute load it waited on: {ran:?}"
    );
}

#[test]
fn a_build_for_a_mac_already_building_another_waits_though_its_load_has_room() {
    // At 04:50 on 18 November the net's run for a Mac went at a five-minute
    // load of 35 on 12 processors, under its room, beside a session's
    // darwin build, and the two took the Mac to 60.
    let changed = Changed::new();
    let answering = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    changed.mac_at(answering.local_addr().unwrap());
    changed.touching("modules/zsh/home.nix");
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    fs::write(changed.bin.join("load-mac"), "{ 6.00 8.00 7.00 }\n12\n1\n").unwrap();

    let (ran, _) = changed.run(&FOR_A_MAC);
    assert_eq!(ran.status.code(), Some(69), "{ran:?}");
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains(
            "mac has no room, building 1 run sent to it already, at load 6.0 over a minute \
             and 8.0 over five on 12 processors, so a run for its system waits"
        ),
        "it never said the build it waited on: {ran:?}"
    );
    let sent = fs::read_to_string(changed.bin.join("ssh-sent")).unwrap_or_default();
    assert!(
        !sent.contains("aarch64-darwin"),
        "a run for a Mac went beside another's build: {sent}"
    );
}

#[test]
fn a_build_for_a_mac_with_room_says_the_load_it_went_at() {
    // A gate that let a run through said nothing of the load it read, so
    // on 17 November why two runs went to a busy Mac could only be guessed.
    let changed = Changed::new();
    let answering = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    changed.mac_at(answering.local_addr().unwrap());
    changed.touching("modules/zsh/home.nix");
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    fs::write(
        changed.bin.join("load-mac"),
        "{ 8.00 11.00 4.00 }\n12\n0\n80 0 60\n",
    )
    .unwrap();

    let (ran, _) = changed.run(&FOR_A_MAC);
    assert_eq!(
        ran.status.code(),
        Some(0),
        "a Mac with room wasn't built on: {ran:?}"
    );
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains(
            "mac has room, at 80% free and 0 swap-outs over 60 s and load 8.0 over a minute \
             and 11.0 over five on 12 processors, held over 0 seconds, so a run for its \
             system goes"
        ),
        "it never said the load it went at: {ran:?}"
    );
}

#[test]
fn a_gates_mac_comparison_waits_on_a_mac_that_says_no_load_kept_as_skipped() {
    // A Mac whose answer holds no load has no more room for a gate's
    // comparison than for the net's own run, which waits on it.
    let changed = Changed::new();
    let answering = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    changed.mac_at(answering.local_addr().unwrap());
    let head = changed.touching("modules/zsh/home.nix");
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    fs::write(changed.bin.join("load-mac"), "{ 20.00 }\n12\n").unwrap();

    let (ran, _) = changed.run(&GATE);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let skipped = skipped_at(&changed, &head);
    assert_eq!(
        skipped["because"], "mac didn't say its load",
        "a comparison went to a Mac that said no load: {skipped}"
    );
    assert!(
        !changed
            .sent_to("mac")
            .iter()
            .any(|line| line.contains("nix build")),
        "a build was sent to a Mac that said no load"
    );
}

#[test]
fn a_gates_own_mac_comparison_goes_to_nix_offload_to_be_held_as_it_is_sent() {
    // Its gate asked the Mac's room before it began, so the comparison
    // evaluates without asking again, and goes to nix-offload, which asks
    // the Mac as its part is sent: that hold is pinned where nix-offload
    // runs, in a_mac_nearby_asked_before_its_gate_evaluated_is_asked_again_
    // as_its_part_is_sent.
    let changed = Changed::new();
    let answering = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    changed.mac_at(answering.local_addr().unwrap());
    changed.touching("modules/zsh/home.nix");
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    fs::write(changed.bin.join("load-mac"), "{ 120.98 88.31 65.93 }\n12\n").unwrap();

    let (ran, _) = changed.ran(
        &[],
        &FOR_A_MAC,
        Path::new(NO_SECOND),
        &[("NIX_OFFLOAD_MAC_ROOM_ASKED", "1")],
    );
    let lent = changed.sent_to("nix-offload");
    assert!(
        lent.iter()
            .any(|line| line.contains("--system aarch64-darwin")),
        "a comparison whose gate asked for room was held before evaluating: {lent:?}"
    );
    assert!(
        !changed
            .sent_to("mac")
            .iter()
            .any(|line| line.contains("nix build")),
        "changed-checks sent the Mac a build itself, rather than through nix-offload: {ran:?}"
    );
}

#[test]
fn a_run_naming_its_system_is_compared_for_that_system_alone() {
    // On 16 November a run asked with `--system x86_64-linux` still built
    // 21 derivations on a Mac that was asked to take none.
    let changed = Changed::new();
    let answering = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    changed.mac_at(answering.local_addr().unwrap());
    let head = changed.touching("modules/zsh/home.nix");
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    fs::write(changed.bin.join("load-mac"), QUIET).unwrap();

    let (ran, _) = changed.run(&GATE_KEPT);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let lent = changed.sent_to("nix-offload");
    assert!(
        !lent.iter().any(|line| line.contains("aarch64-darwin")),
        "the lent builder was asked for a Mac's checks: {lent:?}"
    );
    let mac = changed.sent_to("mac");
    assert!(
        !mac.iter().any(|line| line.contains("nix build")),
        "the Mac was asked to build: {mac:?}"
    );
    let kept = changed.kept_at(&head);
    assert!(
        kept.iter().all(|line| line["skipped"].is_null()),
        "a Mac's comparison was kept as owed, though none was asked: {kept:?}"
    );
    assert!(
        kept.iter()
            .any(|line| line["run"] == serde_json::json!(GATE_KEPT)),
        "its own pass wasn't kept: {kept:?}"
    );
}

#[test]
fn a_change_no_macs_check_reads_is_never_sent_to_the_mac() {
    // A Mac's comparison costs an evaluation of its checks on the lent
    // builder, a few minutes each gate, which a change to prose or a
    // Linux module would pay for nothing.
    let changed = Changed::new();
    let answering = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    changed.mac_at(answering.local_addr().unwrap());
    changed.touching("modules/zsh/nixos.nix");
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();

    let (ran, _) = changed.run(&GATE);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let sent = fs::read_to_string(changed.bin.join("ssh-sent")).unwrap();
    assert!(
        !sent.contains("aarch64-darwin"),
        "nothing went for a Mac: {sent}"
    );
}

#[test]
fn a_change_a_macs_checks_read_passes_while_the_mac_is_away_kept_as_skipped() {
    // The Mac goes to sleep and leaves the network, on 15 November for
    // 45 minutes at a time, and a gate held for it would hold every merge.
    let changed = Changed::new();
    // A port that was listening and no longer is answers nothing.
    let away = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    changed.mac_at(away);
    let head = changed.touching("flake.lock");
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();

    let (ran, _) = changed.run(&GATE);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let sent = fs::read_to_string(changed.bin.join("ssh-sent")).unwrap();
    assert!(
        !sent.contains("aarch64-darwin"),
        "nothing went for a Mac: {sent}"
    );
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains(
            "flake.lock is read by a Mac's checks, and mac nearby doesn't answer, so their \
             comparison is kept as skipped"
        ),
        "{ran:?}"
    );
    let kept = changed.kept_at(&head);
    let skipped: Vec<_> = kept
        .iter()
        .filter(|line| line["skipped"].is_array())
        .collect();
    assert_eq!(skipped.len(), 1, "the skip is kept once: {kept:?}");
    assert_eq!(
        skipped[0]["skipped"],
        serde_json::json!(["--build", "--no-vm", "--system", "aarch64-darwin"]),
        "as the run the Mac would have had: {kept:?}"
    );
    assert_eq!(
        skipped[0]["because"], "mac nearby doesn't answer",
        "{kept:?}"
    );
    assert!(
        kept.iter()
            .any(|line| line["run"] == serde_json::json!(GATE_KEPT)),
        "and the gate's pass beside it: {kept:?}"
    );
}

#[test]
fn a_macs_checks_failing_fail_the_run_and_keep_no_pass() {
    // A gate's pass kept before the Mac's comparison ended would let the
    // net merge what the Mac then failed.
    let changed = Changed::new();
    let answering = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    changed.mac_at(answering.local_addr().unwrap());
    let head = changed.touching("modules/zsh/darwin.nix");
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    fs::write(changed.bin.join("fails-on-mac"), "").unwrap();

    let (ran, _) = changed.run(&GATE);
    assert_ne!(ran.status.code(), Some(0), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("a Mac's checks didn't pass, so this run's pass isn't kept")
            && !said.contains('\u{2715}'),
        "the Mac's failure is said once, in its own words: {said}"
    );
    let kept = changed.kept_at(&head);
    assert!(
        !kept.iter().any(|line| line["run"].is_array()),
        "no run's pass is kept: {kept:?}"
    );
}

/// The one line kept as skipped at `commit`, which the test expects.
fn skipped_at(changed: &Changed, commit: &str) -> serde_json::Value {
    let kept = changed.kept_at(commit);
    let skipped: Vec<_> = kept
        .iter()
        .filter(|line| line["skipped"].is_array())
        .cloned()
        .collect();
    assert_eq!(skipped.len(), 1, "one skip wasn't kept: {kept:?}");
    assert!(
        kept.iter()
            .any(|line| line["run"] == serde_json::json!(GATE_KEPT)),
        "the gate's pass wasn't kept beside it: {kept:?}"
    );
    skipped[0].clone()
}

/// Whether `changed`'s Mac was asked to build, as its stand-in ssh writes
/// down, before `running` ended or the minute an idle host takes, stretched
/// by how busy this one is, passed. On 30 November a gate that never asked
/// left a test looking for the build for 8.5 hours, and the lent builder it
/// ran on held for all of them.
fn the_mac_builds<T>(changed: &Changed, running: &std::thread::ScopedJoinHandle<'_, T>) -> bool {
    let asking = test_pace::Timed::start();
    loop {
        let asked = changed.sent_to("mac");
        if asked.iter().any(|line| line.contains("nix build")) {
            return true;
        }
        if running.is_finished() || !asking.within(Duration::from_mins(1)) {
            return false;
        }
        // Looked for often, since the build is held only 3 s.
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_mac_that_stalls_is_ended_and_kept_as_skipped() {
    // A Mac's comparison comes after the gate's own, so one that stalls
    // would hold the gate, and every merge behind it, for as long.
    let changed = Changed::new();
    let answering = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    changed.mac_at(answering.local_addr().unwrap());
    let head = changed.touching("modules/zsh/home.nix");
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    fs::write(changed.bin.join("holds-mac"), "60").unwrap();

    // Held short of the Mac's sixty seconds, so a gate held that long
    // fails however busy the machine.
    let asked = test_pace::Timed::start().short_of(std::time::Duration::from_secs(60));
    let (ran, _) = changed.run_bounded(3, &GATE);
    assert!(
        asked.within(std::time::Duration::from_secs(45)),
        "the stalled Mac held the gate: it {}",
        asked.said(std::time::Duration::from_secs(45))
    );
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let skipped = skipped_at(&changed, &head);
    assert_eq!(
        skipped["because"], "mac's comparison ran past 3 seconds",
        "{skipped}"
    );
}

#[test]
fn a_mac_ssh_alone_reaches_is_asked_again_after_its_comparison_runs_past_its_time() {
    // A comparison that runs past its time may be the Mac going, which
    // what ssh said of it a moment ago can't know, so what it said is
    // forgotten, and the next run asks afresh rather than believing it
    // for the rest of the minute.
    let changed = Changed::new();
    let away = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    changed.mac_at(away);
    fs::write(changed.bin.join("ssh-reaches"), "").unwrap();
    changed.touching("modules/zsh/home.nix");
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    fs::write(changed.bin.join("holds-mac"), "60").unwrap();

    let (first, _) = changed.run_bounded(3, &GATE);
    assert_eq!(first.status.code(), Some(0), "{first:?}");
    let asked = fs::read_to_string(changed.bin.join("reach-was-asked")).unwrap_or_default();
    assert_eq!(
        asked, "mac\n",
        "ssh wasn't asked once, before the comparison: {first:?}"
    );
    let kept = changed.folder.path().join("nix-offload-reached/mac");
    assert!(
        !kept.exists(),
        "what ssh said was kept past a comparison that ran past its time: {first:?}"
    );
}

#[test]
fn a_mac_that_stops_answering_as_it_compares_is_kept_as_skipped() {
    // A Mac that sleeps mid-comparison leaves its build to the lent
    // builder, which can't build for it, so its failure says nothing of
    // the change.
    let changed = Changed::new();
    let answering = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    changed.mac_at(answering.local_addr().unwrap());
    let head = changed.touching("modules/zsh/home.nix");
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    fs::write(changed.bin.join("holds-mac"), "3").unwrap();
    fs::write(changed.bin.join("fails-on-mac"), "").unwrap();

    let (built, ran) = std::thread::scope(|scope| {
        let running = scope.spawn(|| changed.run_bounded(60, &GATE).0);
        // The Mac goes once its build has started there.
        let built = the_mac_builds(&changed, &running);
        drop(answering);
        (built, running.join().unwrap())
    });
    assert!(built, "the gate never asked the Mac to build: {ran:?}");
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let skipped = skipped_at(&changed, &head);
    assert_eq!(
        skipped["because"], "mac stopped answering as it compared",
        "{skipped}"
    );
}

#[test]
fn a_mac_ssh_alone_reaches_is_asked_again_once_it_stops_answering_as_it_compares() {
    // From 07:01 on 22 November a Mac was reached only through ssh's own
    // entry. One going mid-comparison is asked about afresh, rather than
    // believed for the minute what ssh said is kept, so its failure is
    // kept as skipped rather than said of the change.
    let changed = Changed::new();
    let away = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    changed.mac_at(away);
    fs::write(changed.bin.join("ssh-reaches"), "").unwrap();
    let head = changed.touching("modules/zsh/home.nix");
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    fs::write(changed.bin.join("holds-mac"), "3").unwrap();
    fs::write(changed.bin.join("fails-on-mac"), "").unwrap();

    let (built, ran) = std::thread::scope(|scope| {
        let running = scope.spawn(|| changed.run_bounded(60, &GATE).0);
        let built = the_mac_builds(&changed, &running);
        fs::remove_file(changed.bin.join("ssh-reaches")).unwrap();
        (built, running.join().unwrap())
    });
    assert!(built, "the gate never asked the Mac to build: {ran:?}");
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let skipped = skipped_at(&changed, &head);
    assert_eq!(
        skipped["because"], "mac stopped answering as it compared",
        "{skipped}"
    );
    assert_eq!(
        fs::read_to_string(changed.bin.join("reach-was-asked")).unwrap_or_default(),
        "mac\nmac\n",
        "ssh wasn't asked once before the comparison and once after it: {ran:?}"
    );
}

#[test]
fn a_gate_kept_to_the_lent_builders_keeps_a_macs_comparison_as_skipped() {
    // A fenced session writes its commits, and a Mac nearby builds as the
    // person, so its gate never sends one there; the net compares it once
    // a gate that may has run.
    assert!(
        option_env!("NIX_OFFLOAD_CHANGED_CHECKS").is_some(),
        "built without a changed-checks of its own, which package.nix gives it"
    );
    let changed = Changed::new();
    let answering = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    changed.mac_at(answering.local_addr().unwrap());
    let head = changed.touching("modules/zsh/home.nix");
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();

    let (ran, _) = changed.run_after(&["--lent-only"], &GATE);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(
        changed.sent_to("mac").is_empty(),
        "nothing went to the Mac: {ran:?}"
    );
    let skipped = skipped_at(&changed, &head);
    assert_eq!(
        skipped["because"], "--lent-only keeps the change off a Mac nearby",
        "{skipped}"
    );
}

#[test]
fn an_evaluator_that_names_nothing_is_left_on_its_clock() {
    // On 8 November six runs sat on one evaluator for up to three hours,
    // having printed nothing. With no other, it's as though none answered.
    let changed = Changed::new();
    fs::remove_file(changed.offload.join("store")).unwrap();
    let answering = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = answering.local_addr().unwrap();
    fs::create_dir_all(changed.folder.path().join("nix-offload")).unwrap();
    fs::write(
        changed.folder.path().join("nix-offload/evaluators"),
        format!("{address} far o\n"),
    )
    .unwrap();
    fs::write(changed.bin.join("evaluates-forever"), "").unwrap();
    // Held short of the stand-in evaluator's 120 s sleep, so a run that
    // waits it out fails however busy the machine.
    let asked = test_pace::Timed::start().short_of(std::time::Duration::from_secs(120));
    let (ran, sent) = changed.run(&["--no-vm"]);
    assert!(
        asked.within(std::time::Duration::from_secs(60)),
        "it waited out the evaluator: it {}",
        asked.said(std::time::Duration::from_secs(60))
    );
    assert!(
        sent.is_some_and(|sent| sent.contains("--name-only")),
        "{ran:?}"
    );
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains("far named nothing within 5 seconds"),
        "{ran:?}"
    );
}

#[test]
fn an_evaluator_evaluates_one_run_at_a_time() {
    // On 8 November six runs sat on one evaluator at once for up to three
    // hours, its Nix saying its database was busy.
    let changed = Changed::new();
    fs::remove_file(changed.offload.join("store")).unwrap();
    let answering = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = answering.local_addr().unwrap();
    fs::create_dir_all(changed.folder.path().join("nix-offload")).unwrap();
    fs::write(
        changed.folder.path().join("nix-offload/evaluators"),
        format!("{address} far o\n"),
    )
    .unwrap();
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    fs::write(changed.bin.join("evaluates-for"), "2").unwrap();
    // Asked differently, so neither is the other's twin (`running.rs`).
    let changed = &changed;
    let ran: Vec<Output> = std::thread::scope(|scope| {
        let runs: Vec<_> = [&["--name-only"][..], &["--name-only", "--no-vm"]]
            .into_iter()
            .map(|asked| scope.spawn(move || changed.run(asked).0))
            .collect();
        runs.into_iter().map(|run| run.join().unwrap()).collect()
    });
    for run in &ran {
        assert_eq!(run.status.code(), Some(0), "{run:?}");
        assert!(
            String::from_utf8_lossy(&run.stdout).contains("changed  a"),
            "each is evaluated: {run:?}"
        );
    }
    let at_once = fs::read_to_string(changed.bin.join("evaluating-at-once-far")).unwrap();
    assert_eq!(at_once, "1\n1\n", "the second waited for the first");
    assert!(
        ran.iter()
            .any(|run| String::from_utf8_lossy(&run.stderr).contains("waits its turn")),
        "the one waiting says so: {ran:?}"
    );
}

#[test]
fn the_same_run_twice_in_one_tree_is_evaluated_once() {
    // On 15 November merge-net's ready began starting a change's run
    // again in its author's tree, beside the author's own loop.
    let changed = Changed::new();
    fs::remove_file(changed.offload.join("store")).unwrap();
    let answering = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = answering.local_addr().unwrap();
    fs::create_dir_all(changed.folder.path().join("nix-offload")).unwrap();
    fs::write(
        changed.folder.path().join("nix-offload/evaluators"),
        format!("{address} far o\n"),
    )
    .unwrap();
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    fs::write(changed.bin.join("evaluates-for"), "2").unwrap();
    let ran: Vec<Output> = std::thread::scope(|scope| {
        let runs: Vec<_> = (0..2)
            .map(|_| scope.spawn(|| changed.run(&["--name-only"]).0))
            .collect();
        runs.into_iter().map(|run| run.join().unwrap()).collect()
    });
    for run in &ran {
        assert_eq!(run.status.code(), Some(0), "{run:?}");
        assert!(
            String::from_utf8_lossy(&run.stdout).contains("changed  a"),
            "each says what changed: {run:?}"
        );
    }
    let at_once = fs::read_to_string(changed.bin.join("evaluating-at-once-far")).unwrap();
    assert_eq!(at_once, "1\n", "the same run was evaluated twice");
    assert!(
        ran.iter().any(|run| String::from_utf8_lossy(&run.stderr)
            .contains("already runs these changed-checks in this tree")),
        "the one waiting says so: {ran:?}"
    );
}

#[test]
fn a_run_that_never_asks_leaves_its_twin_be_and_ends_as_not_taken() {
    // changed-checks' keep of main's head sends --never-ask for an answer
    // at once, and backs off from 75 until it looks again.
    let changed = Changed::new();
    fs::remove_file(changed.offload.join("store")).unwrap();
    let answering = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = answering.local_addr().unwrap();
    fs::create_dir_all(changed.folder.path().join("nix-offload")).unwrap();
    fs::write(
        changed.folder.path().join("nix-offload/evaluators"),
        format!("{address} far o\n"),
    )
    .unwrap();
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    fs::write(changed.bin.join("evaluates-for"), "3").unwrap();
    let (first, second) = std::thread::scope(|scope| {
        let first = scope.spawn(|| changed.run(&["--name-only"]).0);
        // The first holds the tree once the evaluator hears from it.
        let begun = changed.bin.join("evaluating-at-once-far");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while !begun.exists() {
            assert!(
                std::time::Instant::now() < deadline,
                "the first run never began evaluating"
            );
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let second = changed.run_after(&["--never-ask"], &["--name-only"]).0;
        (first.join().unwrap(), second)
    });
    assert_eq!(first.status.code(), Some(0), "{first:?}");
    assert_eq!(
        second.status.code(),
        Some(75),
        "a run told to wait for nothing didn't end as not taken: {second:?}"
    );
    let said = String::from_utf8_lossy(&second.stderr);
    assert!(
        said.contains("stop that one to go on"),
        "a run leaving its twin be didn't say how to go on: {second:?}"
    );
    // A back-off its caller reads by number, so the kit adds no error line.
    assert!(
        !said.contains('\u{2715}'),
        "a run leaving its twin be said so twice: {said}"
    );
}

#[test]
fn what_changed_checks_keeps_of_a_run_there_comes_home_once_and_never_fails_it() {
    // A builder goes when its lend ends, taking changed-checks' own record
    // of where each run's time went, which on 12 November could be read
    // only by hand from one still lent.
    let changed = Changed::new();
    let far = changed.bin.join("far-runs");
    fs::write(&far, "{\"at\":1}\n").unwrap();
    fs::write(changed.bin.join("far-runs-grow"), "").unwrap();
    let home = changed.folder.path().join("nix-offload/changed-runs.jsonl");
    let far_lines = || -> Vec<String> {
        fs::read_to_string(&far)
            .unwrap()
            .lines()
            .map(|line| format!("{line}\n"))
            .collect()
    };

    let (ran, _) = changed.run(&["--build", "--no-vm", "--system", "x86_64-linux"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let lines = far_lines();
    assert_eq!(lines.len(), 2, "the run kept a line there: {lines:?}");
    assert_eq!(
        fs::read_to_string(&home).unwrap_or_default(),
        lines[1],
        "only the run's own line comes home, never one from before it"
    );

    // The builder kept for the next run sends only that run's line.
    let (ran, _) = changed.run(&["--build", "--system", "x86_64-linux"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let lines = far_lines();
    assert_eq!(
        fs::read_to_string(&home).unwrap_or_default(),
        lines[1..].concat(),
        "each run's line is home once"
    );

    // A copy that fails is said, and the run passes as it would have.
    fs::write(changed.bin.join("far-runs-unreadable"), "").unwrap();
    let (ran, _) = changed.run(&["--system", "x86_64-linux"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("couldn't bring changed-checks' runs home from nix-offload"),
        "{said}"
    );
    assert_eq!(
        fs::read_to_string(&home).unwrap_or_default(),
        lines[1..].concat(),
        "nothing more came home"
    );
}

#[test]
fn a_changed_checks_run_that_passed_at_a_commit_isnt_run_again() {
    // A second run on a commit whose run passed, sent to a builder lent
    // since, evaluated both sides again, 400 to 900 s, to build nothing new.
    let changed = Changed::new();
    let head = &changed.head;
    let short = &head[..12];
    fs::write(
        changed.bin.join("says"),
        "changed  a\nadded    vm-b\nremoved  c\n",
    )
    .unwrap();
    let arguments = ["--build", "--no-vm", "--system", "x86_64-linux"];

    let (ran, sent) = changed.run(&arguments);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let sent = sent.expect("the first is sent");
    assert!(
        !sent.contains("CHANGED_CHECKS_PASSED"),
        "nothing passed yet: {sent}"
    );
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "changed  a\nadded    vm-b\nremoved  c\n",
        "what it names comes here as it's said"
    );

    let (ran, sent) = changed.run(&arguments);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(sent, None, "nothing is sent again");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "changed  a\nadded    vm-b\nremoved  c\n",
        "what it named is said again"
    );
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains(&format!(
            "passed at {short} already, so nothing is evaluated or built"
        )),
        "{said}"
    );

    // A run asking for more is sent, told what passed, so it builds only
    // what hasn't; and one that fails is never kept.
    fs::write(changed.bin.join("status"), "1").unwrap();
    for _ in 0..2 {
        let (ran, sent) = changed.run(&["--build", "--system", "x86_64-linux"]);
        assert_eq!(ran.status.code(), Some(1), "{ran:?}");
        let sent = sent.expect("it's sent");
        assert!(
            sent.contains(&format!("CHANGED_CHECKS_PASSED='{head} a' ")),
            "{sent}"
        );
    }
}

#[test]
fn subtests_that_passed_at_a_commit_arent_run_again_and_their_pictures_come_from_the_last() {
    // run-subtests sent 260 runs in three days, 139 of them passing, at a
    // median of 477 s, and the same words at the same commit ran again.
    let changed = Changed::new();
    let short = &changed.head[..12];
    let built = changed.folder.path().join("built");
    fs::create_dir(&built).unwrap();
    fs::write(built.join("shot.png"), "a picture").unwrap();
    // nix as it builds here: each call noted, its output's path printed.
    let nix = format!(
        "#!/bin/sh\necho \"$@\" >> \"$(dirname \"$0\")/nix-calls\"\necho {}\n",
        built.display()
    );
    executable(&changed.bin.join("nix"), &nix);
    // No builder lent, so it builds here, as asked.
    let nowhere = changed.folder.path().join("nowhere");
    fs::create_dir(&nowhere).unwrap();
    let subtests = |words: &str, out: &str| {
        there_command(&changed.bin, &nowhere, changed.folder.path())
            .args(["--here", "--out"])
            .arg(changed.folder.path().join(out))
            .args([
                "--apply",
                &format!("subtests: subtests {{ words = [ {words} ]; }}"),
            ])
            .arg(&changed.tree)
            .arg("legacyPackages.x.subtests")
            .output()
            .unwrap()
    };
    let builds = || {
        fs::read_to_string(changed.bin.join("nix-calls"))
            .unwrap_or_default()
            .lines()
            .filter(|call| call.starts_with("build "))
            .count()
    };
    let picture = |out: &str| fs::read_to_string(changed.folder.path().join(out).join("shot.png"));

    let ran = subtests("\"a\"", "first");
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(builds(), 1);
    assert_eq!(picture("first").unwrap(), "a picture");

    let ran = subtests("\"a\"", "second");
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(builds(), 1, "the same subtests aren't run again");
    assert_eq!(
        picture("second").unwrap(),
        "a picture",
        "their pictures come"
    );
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains(&format!("passed at {short} already")),
        "{said}"
    );
    assert!(
        said.contains("first"),
        "it says where they came from: {said}"
    );
    assert_eq!(journalled(changed.folder.path())["already"], true);

    let ran = subtests("\"b\"", "third");
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(builds(), 2, "other words are run");

    // With the pictures gone, nothing shows what they were, so they're
    // run again; and so is a tree with a change no commit names.
    fs::remove_dir_all(changed.folder.path().join("first")).unwrap();
    let ran = subtests("\"a\"", "fourth");
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(builds(), 3, "run again once their pictures are gone");
    fs::write(changed.tree.join("flake.nix"), "{ outputs = _: { }; }").unwrap();
    let ran = subtests("\"a\"", "fifth");
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(builds(), 4, "a change is run");
}

#[test]
fn subtests_built_here_read_the_tree_as_git_tracks_it_and_a_query_keeps_no_pass() {
    // #8162's review, F9 and F11. On 5 December a room's checkout held a
    // file monitor's socket in `.git`, and getFlake's copy of the bare
    // folder refused it. A folder asked for with a query of its own may
    // name another commit, so nothing it builds is kept at the tree's.
    let changed = Changed::new();
    let built = changed.folder.path().join("built");
    fs::create_dir(&built).unwrap();
    let nix = format!(
        "#!/bin/sh\necho \"$@\" >> \"$(dirname \"$0\")/nix-calls\"\necho {}\n",
        built.display()
    );
    executable(&changed.bin.join("nix"), &nix);
    let nowhere = changed.folder.path().join("nowhere");
    fs::create_dir(&nowhere).unwrap();
    let subtests = |flake: &str, out: &str| {
        there_command(&changed.bin, &nowhere, changed.folder.path())
            .args(["--here", "--out"])
            .arg(changed.folder.path().join(out))
            .args(["--apply", "subtests: subtests { words = [ \"a\" ]; }"])
            .args([flake, "legacyPackages.x.subtests"])
            .output()
            .unwrap()
    };
    let builds = || build_calls(&changed.bin);
    let tree = changed.tree.display().to_string();

    let ran = subtests(&tree, "first");
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let calls = builds();
    assert!(
        calls.len() == 1 && calls[0].contains("(builtins.getFlake \"git+file://"),
        "the tree wasn't named to getFlake as git tracks it: {calls:?}"
    );
    let kept = changed.kept_at(&changed.head).len();
    assert_eq!(
        kept, 1,
        "the subtests' pass wasn't kept at the tree's commit"
    );
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !said.contains("pass isn't kept"),
        "a run whose pass was kept said it wasn't: {said}"
    );

    let asked = format!("{tree}?rev={}", changed.head);
    for out in ["second", "third"] {
        let ran = subtests(&asked, out);
        assert_eq!(ran.status.code(), Some(0), "{ran:?}");
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(
            !said.contains("already"),
            "a folder asked for with a query took the tree's pass: {ran:?}"
        );
        // #8168's review, F20: each such run is built again, so it says why.
        assert!(
            said.contains("with a query of its own")
                && said.contains("so its pass isn't kept")
                && said.contains("ask for the folder alone to keep one"),
            "a query's run that kept no pass didn't say why: {said}"
        );
    }
    let calls = builds();
    assert_eq!(
        calls.len(),
        3,
        "a query's run wasn't built each time: {calls:?}"
    );
    assert!(
        calls[2].contains(&format!("(builtins.getFlake \"{asked}\")")),
        "a folder asked for with a query wasn't named as it was written: {calls:?}"
    );
    assert_eq!(
        changed.kept_at(&changed.head).len(),
        kept,
        "what a query built was kept as passed at the tree's commit"
    );

    // The folder as a `path:` flake keeps none either, and says its own why.
    let ran = subtests(&format!("path:{tree}"), "fourth");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(ran.status.code(), Some(0), "{said}");
    assert!(
        said.contains("as a `path:` flake") && said.contains("so its pass isn't kept"),
        "a `path:` run that kept no pass didn't say why: {said}"
    );
    assert_eq!(
        changed.kept_at(&changed.head).len(),
        kept,
        "what a `path:` flake built was kept as passed at the tree's commit"
    );
}

/// The `nix build` calls the stand-in in `bin` wrote down, a line each.
fn build_calls(bin: &Path) -> Vec<String> {
    fs::read_to_string(bin.join("nix-calls"))
        .unwrap_or_default()
        .lines()
        .filter(|call| call.starts_with("build "))
        .map(str::to_owned)
        .collect()
}

/// A build here reads the tree's files as they stand when Nix starts,
/// while its pass is kept at the commit the run was pinned at before
/// anything waited. So a tree that moved meanwhile had its pass kept
/// where it wasn't built (#8162's review, F2, F12 and F18; #8168's, F13).
#[test]
fn a_build_here_of_a_tree_that_moved_meanwhile_keeps_no_pass() {
    let changed = Changed::new();
    // The stand-in's first build edits a tracked file, as a hand in the
    // tree would while Nix builds.
    let nix = "#!/bin/sh\nhere=$(dirname \"$0\")\necho \"$@\" >> \"$here/nix-calls\"\n\
               case \"$1\" in build) [ -f \"$here/move\" ] && rm \"$here/move\" && \
               echo '# moved' >> \"$MOVES\" ;; esac\nexit 0\n";
    executable(&changed.bin.join("nix"), nix);
    fs::write(changed.bin.join("move"), "").unwrap();
    let nowhere = changed.folder.path().join("nowhere");
    fs::create_dir(&nowhere).unwrap();
    let check = || {
        there_command(&changed.bin, &nowhere, changed.folder.path())
            .arg("--here")
            .arg(&changed.tree)
            .arg("checks.x.a")
            .env("MOVES", changed.tree.join("flake.nix"))
            .env("GIT_CONFIG_GLOBAL", &changed.config)
            .output()
            .unwrap()
    };

    let ran = check();
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(ran.status.code(), Some(0), "{said}");
    assert!(
        !changed.bin.join("move").exists(),
        "the build never moved the tree: {said}"
    );
    assert_eq!(
        changed.kept_at(&changed.head),
        [] as [serde_json::Value; 0],
        "a pass was kept at the commit for files that had moved from it: {said}"
    );
    assert!(
        said.contains("moved on from the commit this run began at")
            && said.contains("so its pass isn't kept"),
        "a run whose pass wasn't kept didn't say why: {said}"
    );
    // #8177's review, F9 and F19: run again as it stands, an edited tree
    // keeps nothing, so the line says what does keep a pass.
    assert!(
        said.contains("commit what changed or put it back, then run it again"),
        "a run whose pass wasn't kept didn't say what keeps one: {said}"
    );

    // Back at its commit and left alone, the tree's build is kept.
    git(&changed.tree, &changed.config, &["checkout", "-q", "."]);
    let ran = check();
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(ran.status.code(), Some(0), "{said}");
    assert_eq!(
        build_calls(&changed.bin).len(),
        2,
        "the tree back at its commit wasn't built: {said}"
    );
    assert_eq!(
        changed.kept_at(&changed.head).len(),
        1,
        "an unmoved tree's pass wasn't kept at its commit: {said}"
    );
    assert!(
        !said.contains("moved on"),
        "an unmoved tree was said to have moved: {said}"
    );
}

/// An output unpacked with the store's modes leaves the folder writable, so
/// the next run can unpack into it: on 6 November a run that took no
/// pictures left its folder read-only, and the next into it passed its
/// subtests and failed to unpack, its pictures lost.
#[test]
fn a_folder_an_output_was_unpacked_into_takes_the_next() {
    let changed = Changed::new();
    let built = changed.folder.path().join("built");
    let shots = built.join("shots");
    fs::create_dir_all(&shots).unwrap();
    fs::write(shots.join("shot.png"), "a picture").unwrap();
    let mode = |path: &Path, mode| fs::set_permissions(path, fs::Permissions::from_mode(mode));
    // As the store keeps it, nothing in it writable, and as the lent
    // builder sends it back: a tarball on the build's output.
    mode(&shots.join("shot.png"), 0o444).unwrap();
    mode(&shots, 0o555).unwrap();
    mode(&built, 0o555).unwrap();
    let packed = Command::new("tar")
        .arg("-czf")
        .arg(changed.bin.join("says"))
        .arg("-C")
        .arg(&built)
        .arg(".")
        .status()
        .unwrap();
    assert!(packed.success());
    for path in [&built, &shots] {
        mode(path, 0o755).unwrap();
    }
    let out = changed.folder.path().join("out");
    let subtests = |words: &str| {
        there_command(&changed.bin, &changed.offload, changed.folder.path())
            .args(["--out"])
            .arg(&out)
            .args([
                "--apply",
                &format!("subtests: subtests {{ words = [ {words} ]; }}"),
            ])
            .arg(&changed.tree)
            .arg("legacyPackages.x.subtests")
            .output()
            .unwrap()
    };

    let ran = subtests("\"a\"");
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let ran = subtests("\"b\"");
    let unpacked = fs::read_to_string(out.join("shots").join("shot.png"));
    let unwritable: Vec<PathBuf> = [out.clone(), out.join("shots"), out.join("shots/shot.png")]
        .into_iter()
        .filter(|path| fs::metadata(path).is_ok_and(|held| held.permissions().mode() & 0o200 == 0))
        .collect();
    // Writable again whatever happened, so the temporary folder can go.
    let _ = Command::new("chmod")
        .arg("-R")
        .arg("u+w")
        .arg(&out)
        .status();
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(unpacked.unwrap(), "a picture");
    assert!(unwritable.is_empty(), "left unwritable: {unwritable:?}");
}

/// A run whose output can't be unpacked here has failed, whatever its
/// build said, and isn't kept as passed: on 4 November a gallery's run
/// exited 0 with its pictures unpacked nowhere, and the next at that
/// commit ran nothing and copied the last folder's stale pictures.
#[test]
fn a_run_whose_output_cant_be_unpacked_fails_and_isnt_kept_as_passed() {
    // The lent builder's build passes, and sends back no tarball.
    let changed = Changed::new();
    let subtests = |out: &str| {
        there_command(&changed.bin, &changed.offload, changed.folder.path())
            .args(["--out"])
            .arg(changed.folder.path().join(out))
            .args(["--apply", "subtests: subtests { words = [ \"a\" ]; }"])
            .arg(&changed.tree)
            .arg("legacyPackages.x.subtests")
            .output()
            .unwrap()
    };
    let sent = || {
        fs::read_to_string(changed.bin.join("ssh-commands"))
            .unwrap_or_default()
            .lines()
            .filter(|command| command.contains("tar -czf"))
            .count()
    };

    let ran = subtests("first");
    assert_eq!(ran.status.code(), Some(1), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(said.contains("couldn't unpack the output into"), "{said}");
    assert_eq!(sent(), 1);

    let ran = subtests("second");
    assert_eq!(ran.status.code(), Some(1), "{ran:?}");
    assert_eq!(sent(), 2, "nothing was kept as passed, so it's sent again");
}

#[test]
fn changed_checks_on_the_lent_builder_send_their_vm_tests_to_a_builder_of_their_own() {
    // On 2 November nine VM tests of runs sent whole to the lent builder
    // shared it with big builds, at a load of 100 on its 32 cores, while a
    // builder for VM tests stood apart.
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    stand_ins(&bin, 0);
    let config = folder.path().join("gitconfig");
    fs::write(
        &config,
        "[user]\nname = Tester\nemail = tester@example.com\n",
    )
    .unwrap();
    let tree = folder.path().join("tree");
    fs::create_dir(&tree).unwrap();
    let git = |arguments: &[&str]| git(&tree, &config, arguments);
    git(&["init", "-q", "-b", "main"]);
    git(&["remote", "add", "origin", "https://github.com/o/r.git"]);
    fs::write(tree.join("flake.nix"), "{ }").unwrap();
    git(&["add", "flake.nix"]);
    git(&["commit", "-q", "-m", "pushed"]);
    let head = git(&["rev-parse", "HEAD"]);
    git(&["update-ref", "refs/remotes/origin/main", &head]);
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    // A lender for VM tests runs, as this test does, with its builder lent.
    let vm = folder.path().join("offload-vm");
    fs::create_dir(&vm).unwrap();
    fs::write(vm.join("lender"), std::process::id().to_string()).unwrap();
    fs::write(
        vm.join("store"),
        STORE.replace("nix-offload", "nix-offload-vm"),
    )
    .unwrap();
    fs::create_dir_all(folder.path().join("nix-offload")).unwrap();
    fs::write(
        folder.path().join("nix-offload/vm-tests"),
        "checks.*.vm-*\n",
    )
    .unwrap();
    fs::write(bin.join("says"), "changed  a\nadded    vm-b\nremoved  c\n").unwrap();

    let ran = there_command(&bin, &offload, folder.path())
        .args(["--changed", "--build", "--system", "x86_64-linux"])
        .current_dir(&tree)
        .env("NIX_OFFLOAD_VM_DIR", &vm)
        .env("GIT_CONFIG_GLOBAL", &config)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let sent = sent_whole(&bin);
    let asked = |host: &str, part: &str| {
        sent.iter()
            .any(|(to, command)| to == host && command.contains(part))
    };
    assert!(
        asked(
            "nix-offload",
            "changed-checks -- --system x86_64-linux --name-only"
        ),
        "the lent builder names what changed first: {sent:?}"
    );
    assert!(
        asked(
            "nix-offload",
            "changed-checks -- --build --system x86_64-linux --no-vm"
        ),
        "and builds all but the VM tests: {sent:?}"
    );
    assert!(
        asked("nix-offload-vm", "vm-b"),
        "the VM test goes to its own builder: {sent:?}"
    );
    assert!(
        !sent.iter().any(
            |(to, command)| to == "nix-offload-vm" && command.contains("checks.x86_64-linux.a")
        ),
        "and nothing else does: {sent:?}"
    );
}

/// A VM lender's folder in `folder` whose lender last ran as a pid that's
/// gone, as while a switch restarts it, with VM tests named by the
/// patterns file, and a lent builder beside it.
fn vm_lender_restarting(folder: &Path) -> (PathBuf, PathBuf) {
    let offload = folder.join("offload");
    fs::create_dir_all(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    let vm = folder.join("offload-vm");
    fs::create_dir_all(&vm).unwrap();
    fs::write(vm.join("lender"), gone_pid().to_string()).unwrap();
    fs::create_dir_all(folder.join("nix-offload")).unwrap();
    fs::write(
        folder.join("nix-offload/vm-tests"),
        "checks.*.vm-*\nlegacyPackages.*.subtests\n",
    )
    .unwrap();
    (offload, vm)
}

/// A pid no process has: a child's, once it's been waited for.
fn gone_pid() -> u32 {
    let mut child = Command::new("true").spawn().unwrap();
    let pid = child.id();
    child.wait().unwrap();
    pid
}

/// The VM lender standing again in `vm` a moment from now, its builder
/// lent, as the lender a switch restarted does.
fn vm_lender_back(vm: &Path) -> std::thread::JoinHandle<()> {
    let vm = vm.to_owned();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(1));
        fs::write(
            vm.join("store"),
            STORE.replace("nix-offload", "nix-offload-vm"),
        )
        .unwrap();
        fs::write(vm.join("lender"), std::process::id().to_string()).unwrap();
    })
}

/// Each host ssh was sent to and the command it was sent, in the order
/// they were written, as `ssh-sent` in `bin` keeps them: both on one
/// line written at once. A run's parts call ssh at once, so a host and
/// its command read from `ssh-hosts` and `ssh-commands` by their place
/// could be another call's, and a long command's line could hold part
/// of the next. A line with no host before its command isn't one the
/// stand-in wrote whole, the rest of a command holding a newline
/// among them, so it fails the test rather than being passed over.
fn sent_whole(bin: &Path) -> Vec<(String, String)> {
    fs::read_to_string(bin.join("ssh-sent"))
        .unwrap_or_default()
        .lines()
        .map(|line| {
            line.split_once(' ').unwrap_or_else(|| {
                panic!("a line of ssh-sent isn't a host and its command: {line:?}")
            })
        })
        .map(|(host, command)| (host.to_owned(), command.to_owned()))
        .collect()
}

/// Where each `nix build` sent by ssh went, `host: command` a line.
fn builds_sent(bin: &Path) -> Vec<String> {
    sent_whole(bin)
        .iter()
        .filter(|(_, command)| command.contains("nix build") || command.contains("changed-checks"))
        .map(|(host, command)| format!("{host}: {command}"))
        .collect()
}

#[test]
fn a_vm_test_waits_for_its_own_builder_and_never_goes_the_lent_way() {
    // While a switch restarted the VM lender, its VM tests went to the lent
    // builder beside kernel builds, where good ones timed out.
    let folder = tempfile::tempdir().unwrap();
    stand_ins(folder.path(), 0);
    let (offload, vm) = vm_lender_restarting(folder.path());
    let back = vm_lender_back(&vm);
    let ran = there_command(folder.path(), &offload, folder.path())
        .args(["-L", "github:o/r/abc"])
        .args(["checks.x.vm-a", "checks.x.a"])
        .env("NIX_OFFLOAD_VM_DIR", &vm)
        .output()
        .unwrap();
    back.join().unwrap();
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let sent = builds_sent(folder.path());
    assert!(
        sent.iter()
            .any(|build| build.starts_with("nix-offload-vm: ") && build.contains("#checks.x.vm-a")),
        "the VM test went to its own builder once it stood: {sent:?}"
    );
    assert!(
        !sent
            .iter()
            .any(|build| build.starts_with("nix-offload: ") && build.contains("vm-a")),
        "and never to the lent one: {sent:?}"
    );
    assert!(
        sent.iter()
            .any(|build| build.starts_with("nix-offload: ") && build.contains("#checks.x.a'")),
        "the rest went the lent way: {sent:?}"
    );
}

#[test]
fn a_vm_test_given_as_its_derivation_goes_to_its_own_builder() {
    let folder = tempfile::tempdir().unwrap();
    stand_ins(folder.path(), 0);
    let (offload, vm) = vm_lender_restarting(folder.path());
    fs::write(
        vm.join("store"),
        STORE.replace("nix-offload", "nix-offload-vm"),
    )
    .unwrap();
    fs::write(vm.join("lender"), std::process::id().to_string()).unwrap();
    fs::write(
        folder.path().join("derivations"),
        r#"{"version": 4, "derivations": {
            "aaaa-vm-test-run-x.drv": {"env": {"requiredSystemFeatures": "kvm nixos-test"}},
            "bbbb-kernel.drv": {"env": {"requiredSystemFeatures": "big-parallel"}}}}"#,
    )
    .unwrap();
    let ran = there_beside(
        folder.path(),
        &offload,
        &vm,
        &[
            "-L",
            "/nix/store/aaaa-vm-test-run-x.drv",
            "/nix/store/bbbb-kernel.drv",
        ],
    );
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let sent = builds_sent(folder.path());
    let built_on = |host: &str| -> Vec<&str> {
        sent.iter()
            .filter_map(|build| build.strip_prefix(&format!("{host}: ")))
            .filter_map(|command| command.split("nix build").nth(1))
            .collect()
    };
    let vm_built = built_on("nix-offload-vm");
    let lent_built = built_on("nix-offload");
    assert!(
        vm_built.len() == 1 && vm_built[0].contains("aaaa-vm-test-run-x.drv^*"),
        "the VM test went to its own builder alone: {sent:?}"
    );
    assert!(
        lent_built.len() == 1
            && lent_built[0].contains("bbbb-kernel.drv^*")
            && !lent_built[0].contains("aaaa"),
        "and the rest the lent way: {sent:?}"
    );
}

#[test]
fn changed_checks_send_their_vm_tests_apart_while_the_vm_lender_restarts() {
    // Decided only while the VM lender ran, a run sent as a switch
    // restarted it ran whole on the lent builder, VM tests and all.
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    stand_ins(&bin, 0);
    let config = folder.path().join("gitconfig");
    fs::write(
        &config,
        "[user]\nname = Tester\nemail = tester@example.com\n",
    )
    .unwrap();
    let tree = folder.path().join("tree");
    fs::create_dir(&tree).unwrap();
    let git = |arguments: &[&str]| git(&tree, &config, arguments);
    git(&["init", "-q", "-b", "main"]);
    git(&["remote", "add", "origin", "https://github.com/o/r.git"]);
    fs::write(tree.join("flake.nix"), "{ }").unwrap();
    git(&["add", "flake.nix"]);
    git(&["commit", "-q", "-m", "pushed"]);
    let head = git(&["rev-parse", "HEAD"]);
    git(&["update-ref", "refs/remotes/origin/main", &head]);
    let (offload, vm) = vm_lender_restarting(folder.path());
    fs::write(bin.join("says"), "changed  a\nadded    vm-b\n").unwrap();
    let run = |arguments: &[&str]| {
        let _ = fs::remove_file(bin.join("ssh-sent"));
        there_command(&bin, &offload, folder.path())
            .args(["--changed", "--build"])
            .args(arguments)
            .current_dir(&tree)
            .env("NIX_OFFLOAD_VM_DIR", &vm)
            .env("GIT_CONFIG_GLOBAL", &config)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap()
    };

    // Given no system, it's this machine's.
    let back = vm_lender_back(&vm);
    let ran = run(&[]);
    back.join().unwrap();
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let sent = builds_sent(&bin);
    let system = format!("{}-linux", std::env::consts::ARCH);
    assert!(
        sent.iter().any(|build| build.starts_with("nix-offload: ")
            && build.contains(&format!(
                "changed-checks -- --build --system {system} --no-vm"
            ))),
        "the lent builder builds all but the VM tests: {sent:?}"
    );
    assert!(
        sent.iter()
            .any(|build| build.starts_with("nix-offload-vm: ")
                && build.contains(&format!("checks.{system}.vm-b"))),
        "the VM test waits for its own builder: {sent:?}"
    );

    // A commit's changed-checks from before --name-only builds all but its
    // VM tests there, and says they weren't built. The run above passed at
    // this commit, so what passed is forgotten for it to run again.
    fs::remove_dir_all(folder.path().join("nix-offload/passed")).unwrap();
    fs::write(bin.join("refuses-name-only"), "").unwrap();
    let ran = run(&["--system", "x86_64-linux"]);
    assert_eq!(ran.status.code(), Some(69), "{ran:?}");
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains("VM tests weren't built"),
        "{ran:?}"
    );
    let sent = builds_sent(&bin);
    assert!(
        sent.iter()
            .filter(|build| build.contains("changed-checks -- --build"))
            .all(|build| build.contains("--no-vm")),
        "never with its VM tests: {sent:?}"
    );
}

/// CPU pressure as a builder's /proc/pressure/cpu says it, `some` waiting
/// `avg60` percent of the last minute.
fn pressure(avg60: &str) -> String {
    format!(
        "some avg10={avg60} avg60={avg60} avg300={avg60} total=1\n\
         full avg10=0.00 avg60=0.00 avg300=0.00 total=0\n"
    )
}

/// Stand-ins in `folder` with a first lender's folder and a running
/// second's, each holding its store, for a run to choose between them.
fn two_lenders(folder: &Path) -> (PathBuf, PathBuf) {
    stand_ins(folder, 0);
    let offload = folder.join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    let more = folder.join("offload-more");
    fs::create_dir(&more).unwrap();
    fs::write(more.join("lender"), std::process::id().to_string()).unwrap();
    fs::write(
        more.join("store"),
        STORE.replace("nix-offload", "nix-offload-more"),
    )
    .unwrap();
    (offload, more)
}

/// Where one run between `two_lenders` built, as the hosts it ran
/// `nix build` on, and the pressures its journal line says it chose by.
fn built_between(folder: &Path, offload: &Path, more: &Path) -> (String, serde_json::Value) {
    let _ = fs::remove_file(folder.join("ssh-sent"));
    let ran = there_command(folder, offload, folder)
        .args(["-L", "github:o/r/abc", "checks.x.a"])
        .env("NIX_OFFLOAD_MORE_DIR", more)
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let sent = sent_whole(folder);
    let built: Vec<&str> = sent
        .iter()
        .filter(|(_, command)| command.contains("nix build"))
        .map(|(host, _)| host.as_str())
        .collect();
    let journal = fs::read_to_string(folder.join("nix-offload/there.jsonl")).unwrap();
    let last: serde_json::Value = serde_json::from_str(journal.lines().last().unwrap()).unwrap();
    (built.join(" "), last["pressures"].clone())
}

// A builder whose CPUs are all taken slows every build sent it: at 00:33
// on 3 November the lent one ran at load 50 to 63 on its 32. So while a
// second lender runs, a build goes to its builder once the first is full,
// and stays on the first while that has room.
#[test]
fn a_build_goes_to_a_second_builder_while_the_first_is_full() {
    let folder = tempfile::tempdir().unwrap();
    let (offload, more) = two_lenders(folder.path());
    fs::write(
        folder.path().join("pressure-nix-offload-more"),
        pressure("5.00"),
    )
    .unwrap();
    let built_on = |first: &str| {
        fs::write(folder.path().join("pressure-nix-offload"), pressure(first)).unwrap();
        built_between(folder.path(), &offload, &more)
    };
    // Each run journals what it read as it chose, so where runs went can
    // be held against what they saw: the second's only once it was read.
    let (built, read) = built_on("55.00");
    assert_eq!(built, "nix-offload-more", "the first is full");
    assert_eq!(
        read,
        serde_json::json!({ "first": 55.0, "second": 5.0 }),
        "the full first's pressure and the second's are journalled"
    );
    let (built, read) = built_on("10.00");
    assert_eq!(built, "nix-offload", "the first has room");
    assert_eq!(
        read,
        serde_json::json!({ "first": 10.0, "second": null }),
        "a first with room is journalled with no second read"
    );
    // A full first beside a busier second keeps the build, the case the
    // journal tells apart from a first that was never full.
    fs::write(
        folder.path().join("pressure-nix-offload-more"),
        pressure("60.00"),
    )
    .unwrap();
    let (built, read) = built_on("55.00");
    assert_eq!(built, "nix-offload", "the second is busier");
    assert_eq!(
        read,
        serde_json::json!({ "first": 55.0, "second": 60.0 }),
        "both pressures it stayed by are journalled"
    );
}

// On 3 December 20 to 25 runs shared a first that builds 16 at once, its
// tasks waiting for a CPU 4% of the time, while the second stood idle. A
// first with CPUs to spare but every slot taken sends the build to a
// second with a slot free, and keeps it beside a second whose slots are
// taken too, journalling that it went by slots.
#[test]
fn a_build_goes_to_a_second_builder_while_the_firsts_slots_are_full() {
    let folder = tempfile::tempdir().unwrap();
    let (offload, more) = two_lenders(folder.path());
    fs::write(
        folder.path().join("pressure-nix-offload"),
        pressure("10.00"),
    )
    .unwrap();
    fs::write(
        folder.path().join("pressure-nix-offload-more"),
        pressure("5.00"),
    )
    .unwrap();
    fs::write(folder.path().join("slots-nix-offload"), "16 16\n").unwrap();
    let built_on = |second_slots: &str| {
        fs::write(folder.path().join("slots-nix-offload-more"), second_slots).unwrap();
        built_between(folder.path(), &offload, &more)
    };
    // A second whose slots can't be read shows no free one, so the build
    // stays on the first rather than go where it may wait as long, and is
    // journalled apart from a full one, so an outage shows as one.
    for (printed, on, slots) in [
        ("3 16\n", "nix-offload-more", "free"),
        ("16 16\n", "nix-offload", "full"),
        ("", "nix-offload", "unread"),
    ] {
        let (built, read) = built_on(printed);
        assert_eq!(built, on, "the second's slots read {slots}");
        assert_eq!(
            read,
            serde_json::json!({
                "first": 10.0,
                "second": 5.0,
                "first_slots_full": true,
                "second_slots": slots,
            }),
            "what the second's slots read isn't journalled"
        );
    }
}

// A run's VM tests go where the VM builders have room, whatever the lent
// builders' pressures said, so only what it left for a lent builder is
// journalled with the pressures it chose that builder by.
#[test]
fn only_what_a_run_left_journals_the_pressures_it_chose_by() {
    let rig = TwoVm::new();
    let general = rig.folder.path().join("offload-more");
    fs::create_dir(&general).unwrap();
    fs::write(general.join("lender"), std::process::id().to_string()).unwrap();
    fs::write(
        general.join("store"),
        STORE.replace("nix-offload", "nix-offload-more"),
    )
    .unwrap();
    fs::write(rig.bin.join("pressure-nix-offload"), pressure("55.00")).unwrap();
    fs::write(rig.bin.join("pressure-nix-offload-more"), pressure("5.00")).unwrap();
    let running = rig.start_with(2, &[("NIX_OFFLOAD_MORE_DIR", &general)]);
    let (built, said) = rig.finish(running);
    assert!(
        built.iter().any(|(to, _)| to == "nix-offload-more"),
        "what's left goes to the second: {built:?} {said}"
    );
    let journal = fs::read_to_string(rig.folder.path().join("nix-offload/there.jsonl")).unwrap();
    let lines: Vec<serde_json::Value> = journal
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let (left, vm): (Vec<_>, Vec<_>) = lines
        .iter()
        .partition(|line| line["attributes"][0] == "checks.x.a");
    assert_eq!(left.len(), 1, "{journal}");
    assert_eq!(
        left[0]["pressures"],
        serde_json::json!({ "first": 55.0, "second": 5.0 }),
        "what was left carries what placed it: {journal}"
    );
    assert!(!vm.is_empty(), "{journal}");
    assert!(
        vm.iter().all(|line| line.get("pressures").is_none()),
        "a VM test carries no pressure that didn't place it: {journal}"
    );
}

#[test]
fn what_it_starts_is_marked_as_waiting_on_work_elsewhere() {
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    stand_ins(folder.path(), 255);
    fs::write(offload.join("store"), STORE).unwrap();
    let ran = there_with(folder.path(), &offload, &["--here"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    for marked in ["ssh-marked", "nix-marked"] {
        assert_eq!(
            fs::read_to_string(folder.path().join(marked)).unwrap(),
            "1\n",
            "{marked}"
        );
    }
}

#[test]
fn a_machine_that_builds_for_itself_builds_what_no_builder_took_here() {
    // The net asks each of its builds of `there` with no `--here`, and on
    // a machine with no builder lent it every one ended 75, built nowhere.
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    stand_ins(folder.path(), 255);
    let given = folder.path().join("nix-was-given");

    let ran = there(folder.path(), &offload);
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    assert!(!given.exists(), "it built here unasked");

    let config = folder.path().join("nix-offload");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("builds-itself"), "").unwrap();
    let ran = there(folder.path(), &offload);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains("no builder is lent, so this builds here"),
        "{ran:?}"
    );
    assert_eq!(
        fs::read_to_string(&given).unwrap(),
        "build --no-link --max-silent-time 3600 -L --keep-going github:o/r/abc#checks.x.a\n"
    );
}

#[test]
fn with_no_builder_or_none_reached_it_builds_nothing_unless_asked_to_build_here() {
    // With no builder lent after midnight on 30 October, `there` built
    // here, beside every other build, at a load of 145.
    let folder = tempfile::tempdir().unwrap();
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    stand_ins(folder.path(), 255);
    let given = folder.path().join("nix-was-given");
    let here = "build --no-link --max-silent-time 3600 -L --keep-going github:o/r/abc#checks.x.a\n";

    let ran = there(folder.path(), &offload);
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("no builder is lent, so nothing was built"),
        "{said}"
    );
    assert!(said.contains("--here"), "{said}");
    assert!(!given.exists(), "nothing was built here");

    let ran = there_with(folder.path(), &offload, &["--here"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains("no builder is lent, so this builds here")
    );
    assert_eq!(fs::read_to_string(&given).unwrap(), here);
    assert!(journalled(folder.path())["on"].is_null());

    fs::remove_file(&given).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    let ran = there(folder.path(), &offload);
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    assert!(String::from_utf8_lossy(&ran.stderr).contains("couldn't reach nix-offload"));
    assert!(!given.exists(), "nothing was built here");

    let ran = there_with(folder.path(), &offload, &["--here"]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(fs::read_to_string(&given).unwrap(), here);
}

// From 14:00 to 20:15 on 5 November, 189 checks built here while being
// changed took 34,033 s at a CPU pressure of 46% beside them, the load
// the person felt: asked to, `there` builds here only while this machine
// is idle, and never a VM test.
#[test]
fn asked_to_build_here_when_idle_it_builds_here_only_while_this_machine_is_idle() {
    let folder = tempfile::tempdir().unwrap();
    stand_ins(folder.path(), 0);
    let offload = lending(folder.path(), "offload", "nix-offload");
    fs::create_dir_all(folder.path().join("nix-offload")).unwrap();
    fs::write(
        folder.path().join("nix-offload/vm-tests"),
        "checks.*.vm-*\n",
    )
    .unwrap();
    let pressure = folder.path().join("cpu-pressure");
    let given = folder.path().join("nix-was-given");
    let commands = folder.path().join("ssh-commands");
    let run = |attribute: &str, some: (&str, &str)| {
        fs::write(
            &pressure,
            format!(
                "some avg10={} avg60={} avg300=30.00 total=1\n\
                 full avg10=0.00 avg60=0.00 avg300=0.00 total=0\n",
                some.0, some.1
            ),
        )
        .unwrap();
        let _ = fs::remove_file(&given);
        let _ = fs::remove_file(&commands);
        let ran = there_command(folder.path(), &offload, folder.path())
            .args(["--here-when-idle", "-L", "github:o/r/abc", attribute])
            .env("NIX_OFFLOAD_CPU_PRESSURE", &pressure)
            // No VM lender has run, so a VM test goes the lent way.
            .env("NIX_OFFLOAD_VM_DIR", folder.path().join("no-vm"))
            .output()
            .unwrap();
        assert_eq!(ran.status.code(), Some(0), "{ran:?}");
        let sent = fs::read_to_string(&commands)
            .unwrap_or_default()
            .contains("nix build");
        let built_here = fs::read_to_string(&given)
            .unwrap_or_default()
            .starts_with("build ");
        (
            built_here,
            sent,
            String::from_utf8_lossy(&ran.stderr).into_owned(),
        )
    };

    let (built_here, sent, said) = run("checks.x.a", ("2.00", "4.50"));
    assert!(built_here && !sent, "idle, it builds here: {said}");
    assert!(
        said.contains("this machine is idle, so this builds here"),
        "{said}"
    );

    let (built_here, sent, said) = run("checks.x.a", ("2.00", "55.27"));
    assert!(
        sent && !built_here,
        "busy this last minute, it's sent: {said}"
    );

    let (built_here, sent, said) = run("checks.x.a", ("43.38", "4.50"));
    assert!(sent && !built_here, "busy now, it's sent: {said}");

    let (built_here, _, said) = run("checks.x.vm-a", ("2.00", "4.50"));
    assert!(!built_here, "a VM test is never built here: {said}");

    // At 01:20 on 14 November one begun idle built here for 24 minutes as
    // a switch beside it took the load to 96.
    fs::write(
        folder.path().join("grows-busy"),
        pressure.display().to_string(),
    )
    .unwrap();
    // Held short of the stand-in build's 30 s, so a build that never gives
    // way fails however busy the machine.
    let began = test_pace::Timed::start().short_of(std::time::Duration::from_secs(30));
    let (_, sent, said) = run("checks.x.a", ("2.00", "4.50"));
    assert!(sent, "begun idle, it kept building here once busy: {said}");
    assert!(
        said.contains("this machine grew busy, so what's left of this goes to the builders"),
        "{said}"
    );
    assert!(
        began.within(std::time::Duration::from_secs(20)),
        "it waited to give way: it {}",
        began.said(std::time::Duration::from_secs(20))
    );
}

/// A lender's folder in `folder`, named `name`, its lender this test and
/// its builder `host`.
fn lending(folder: &Path, name: &str, host: &str) -> PathBuf {
    let dir = folder.join(name);
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("lender"), std::process::id().to_string()).unwrap();
    fs::write(dir.join("store"), STORE.replace("nix-offload", host)).unwrap();
    dir
}

// A VM test goes to a builder of its own beside the rest of its build, and
// passes no more cheaply there: its pass is kept with the rest's.
#[test]
fn a_vm_test_sent_apart_that_passed_at_a_commit_isnt_built_again() {
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    stand_ins(&bin, 0);
    let offload = lending(folder.path(), "offload", "nix-offload");
    let vm = lending(folder.path(), "offload-vm", "nix-offload-vm");
    fs::create_dir_all(folder.path().join("nix-offload")).unwrap();
    fs::write(
        folder.path().join("nix-offload/vm-tests"),
        "checks.*.vm-*\n",
    )
    .unwrap();
    let flake = format!("github:o/r/{}", "a".repeat(40));
    let sent = || {
        let ran = there_command(&bin, &offload, folder.path())
            .args(["-L", &flake, "checks.x.a", "checks.x.vm-a"])
            .env("NIX_OFFLOAD_VM_DIR", &vm)
            .env("NIX_OFFLOAD_VM_MORE_DIR", NO_SECOND)
            .output()
            .unwrap();
        assert_eq!(ran.status.code(), Some(0), "{ran:?}");
        let sent = fs::read_to_string(bin.join("ssh-sent")).unwrap_or_default();
        let _ = fs::remove_file(bin.join("ssh-sent"));
        let mut hosts: Vec<String> = sent
            .lines()
            .filter(|line| line.contains("nix build"))
            .filter_map(|line| Some(line.split_once(' ')?.0.to_owned()))
            .collect();
        hosts.sort();
        (hosts, String::from_utf8_lossy(&ran.stderr).into_owned())
    };

    let (hosts, _) = sent();
    assert_eq!(hosts, ["nix-offload", "nix-offload-vm"], "split");

    let (hosts, said) = sent();
    assert!(hosts.is_empty(), "nothing is sent again: {hosts:?}");
    assert!(
        said.contains("checks.x.vm-a passed at aaaaaaaaaaaa already"),
        "{said}"
    );
}

// Nix's max-jobs bounds each client's build, not the builder: on 4
// November the VM builder, told 4 at once, ran 15 VM tests, each `there`
// run 4 of its own, and timing-sensitive ones failed. So a run waits for
// room those still going leave, as many as the machine says, else 4.
#[test]
fn two_runs_send_a_vm_builder_no_more_vm_tests_at_once_than_its_room() {
    let four: Vec<String> = ["-L", "github:o/r/abc"]
        .into_iter()
        .map(str::to_owned)
        .chain((0..4).map(|test| format!("checks.x.vm-{test}")))
        .collect();
    let (at_once, said) = side_by_side([&four, &four]);
    assert_eq!(at_once, ["1", "1"], "one run's 4 at a time, at a room of 4");
    assert_eq!(
        said.matches("so this waits for room").count(),
        1,
        "the second says so once: {said}"
    );
}

// run-subtests --there builds a VM test's subtests through `there`, so
// they wait for room beside other runs' VM tests the same way.
#[test]
fn run_subtests_there_waits_for_the_vm_builders_room_too() {
    let four: Vec<String> = ["-L", "github:o/r/abc"]
        .into_iter()
        .map(str::to_owned)
        .chain((0..4).map(|test| format!("checks.x.vm-{test}")))
        .collect();
    let subtests: Vec<String> = [
        "-L",
        "--apply",
        "subtests: subtests { check = \"vm-x\"; words = [ ]; }",
        "github:o/r/abc",
        "legacyPackages.x.subtests",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    let (at_once, said) = side_by_side([&four, &subtests]);
    assert_eq!(at_once, ["1", "1"], "the subtests wait for the 4");
    assert_eq!(
        said.matches("so this waits for room").count(),
        1,
        "the second says so once: {said}"
    );
}

// A run of 4 goes only once nothing else is sent, so while it waited,
// runs of 1 that fit beside the rest kept going ahead of it: once it has
// waited long enough, nothing passes it.
#[test]
fn a_run_waiting_for_room_long_enough_isnt_passed_by_one_that_came_after_it() {
    let tests = |name: &str, count: usize| -> Vec<String> {
        ["-L", "github:o/r/abc"]
            .into_iter()
            .map(str::to_owned)
            .chain((0..count).map(|test| format!("checks.x.vm-{name}{test}")))
            .collect()
    };
    let (first, waits, later) = (tests("a", 3), tests("b", 4), tests("c", 1));
    let (_, sent, said) = one_after_another_with(
        &[&first, &waits, &later],
        &[("NIX_OFFLOAD_PASSING_FOR", "0")],
    );
    let order: Vec<&str> = sent
        .iter()
        .map(|build| {
            ["vm-a0", "vm-b0", "vm-c0"]
                .into_iter()
                .find(|test| build.contains(*test))
                .unwrap_or(build)
        })
        .collect();
    assert_eq!(order, ["vm-a0", "vm-b0", "vm-c0"], "{said}");
    assert_eq!(said.matches("so this waits for room").count(), 2, "{said}");
}

// On 8 November three places sat idle on two VM builders while nine parts
// waited, some for 70 minutes, behind parts that could go only once their
// builder was empty, so one that fits passes one that doesn't yet.
#[test]
fn a_run_that_fits_passes_one_waiting_that_doesnt_yet() {
    let tests = |name: &str, count: usize| -> Vec<String> {
        ["-L", "github:o/r/abc"]
            .into_iter()
            .map(str::to_owned)
            .chain((0..count).map(|test| format!("checks.x.vm-{name}{test}")))
            .collect()
    };
    let (first, waits, later) = (tests("a", 3), tests("b", 4), tests("c", 1));
    let (_, sent, said) = one_after_another(&[&first, &waits, &later]);
    let order: Vec<&str> = sent
        .iter()
        .map(|build| {
            ["vm-a0", "vm-b0", "vm-c0"]
                .into_iter()
                .find(|test| build.contains(*test))
                .unwrap_or(build)
        })
        .collect();
    assert_eq!(order, ["vm-a0", "vm-c0", "vm-b0"], "{said}");
    assert_eq!(said.matches("so this waits for room").count(), 1, "{said}");
}

// The after-merge net sends dozens of VM tests a round, so on 5 November a
// session's few, sent while one waited, waited behind the whole round: a
// bulk run lets any run that isn't, waiting or coming, go before it.
#[test]
fn a_bulk_run_waiting_for_room_lets_one_that_isnt_go_first() {
    let tests = |name: &str, count: usize, flags: &[&str]| -> Vec<String> {
        flags
            .iter()
            .copied()
            .chain(["-L", "github:o/r/abc"])
            .map(str::to_owned)
            .chain((0..count).map(|test| format!("checks.x.vm-{name}{test}")))
            .collect()
    };
    let (first, bulk, later) = (
        tests("a", 3, &[]),
        tests("b", 4, &["--bulk"]),
        tests("c", 2, &[]),
    );
    let (_, sent, said) = one_after_another(&[&first, &bulk, &later]);
    let order: Vec<&str> = sent
        .iter()
        .map(|build| {
            ["vm-a0", "vm-b0", "vm-c0"]
                .into_iter()
                .find(|test| build.contains(*test))
                .unwrap_or(build)
        })
        .collect();
    assert_eq!(order, ["vm-a0", "vm-c0", "vm-b0"], "{said}");
    assert!(
        said.contains("this run is bulk, so runs that aren't go first"),
        "{said}"
    );
}

#[test]
fn a_run_sent_first_goes_ahead_of_every_run_waiting_for_room() {
    // On 8 November the net tested nothing for an hour while sessions'
    // runs held the builders, so the net's are sent first, and go ahead
    // of runs that came before them and aren't.
    let tests = |name: &str, count: usize, flags: &[&str]| -> Vec<String> {
        flags
            .iter()
            .copied()
            .chain(["-L", "github:o/r/abc"])
            .map(str::to_owned)
            .chain((0..count).map(|test| format!("checks.x.vm-{name}{test}")))
            .collect()
    };
    let (building, waiting, first) = (
        tests("a", 3, &[]),
        tests("b", 2, &[]),
        tests("c", 2, &["--bulk", "--first"]),
    );
    let (_, sent, said) = one_after_another(&[&building, &waiting, &first]);
    let order: Vec<&str> = sent
        .iter()
        .map(|build| {
            ["vm-a0", "vm-b0", "vm-c0"]
                .into_iter()
                .find(|test| build.contains(*test))
                .unwrap_or(build)
        })
        .collect();
    assert_eq!(order, ["vm-a0", "vm-c0", "vm-b0"], "{said}");
}

/// Two `there` runs with `runs`' arguments, the second started while the
/// first builds: how many the VM builder built at once as each began, and
/// what both said.
fn side_by_side(runs: [&[String]; 2]) -> (Vec<String>, String) {
    let (at_once, _, said) = one_after_another(&runs);
    (at_once, said)
}

/// `there` runs with `runs`' arguments, each started once the one before
/// it builds on the VM builder or waits for room there, beside a VM
/// builder at a room of 4, each build there held until every run has
/// come, then lasting 2 seconds: how many
/// it built at once as each began, the VM builds it was sent in the order
/// they were, and what every run said.
fn one_after_another(runs: &[&[String]]) -> (Vec<String>, Vec<String>, String) {
    one_after_another_with(runs, &[])
}

/// `one_after_another`, each run told these variables besides.
fn one_after_another_with(
    runs: &[&[String]],
    told: &[(&str, &str)],
) -> (Vec<String>, Vec<String>, String) {
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    stand_ins(&bin, 0);
    let offload = lending(folder.path(), "offload", "nix-offload");
    let vm = lending(folder.path(), "offload-vm", "nix-offload-vm");
    fs::create_dir_all(folder.path().join("nix-offload")).unwrap();
    fs::write(
        folder.path().join("nix-offload/vm-tests"),
        "checks.*.vm-*\nlegacyPackages.*.subtests\n",
    )
    .unwrap();
    fs::write(bin.join("holds-nix-offload-vm"), "2").unwrap();
    // Every VM build is held until the last run has built or waited, so
    // the order they're sent in never hangs on how fast each starts: on
    // a loaded builder a run behind took longer to come than one ahead
    // took to build, and room freed before it waited.
    let gate = bin.join("gated-nix-offload-vm");
    fs::write(&gate, "").unwrap();
    let run = |args: &[String], said: &Path| {
        there_command(&bin, &offload, folder.path())
            .args(args)
            .env("NIX_OFFLOAD_VM_DIR", &vm)
            .envs(told.iter().copied())
            .stdout(std::process::Stdio::null())
            .stderr(fs::File::create(said).unwrap())
            .spawn()
            .unwrap()
    };
    let vm_builds = || -> Vec<String> {
        fs::read_to_string(bin.join("ssh-sent"))
            .unwrap_or_default()
            .lines()
            .filter(|line| line.starts_with("nix-offload-vm ") && line.contains("nix build"))
            .map(str::to_owned)
            .collect()
    };
    let mut started = Vec::new();
    for (index, args) in runs.iter().enumerate() {
        // Its standard error goes to a file of its own, so its wait can be
        // seen while it waits.
        let said = folder.path().join(format!("said-{index}"));
        let before = vm_builds().len();
        let mut child = run(args, &said);
        let began = test_pace::Timed::start();
        while vm_builds().len() == before
            && !fs::read_to_string(&said)
                .unwrap_or_default()
                .contains("so this waits for room")
        {
            assert!(
                began.within(std::time::Duration::from_secs(30)),
                "run {index} neither built nor waited"
            );
            if let Some(status) = child.try_wait().unwrap() {
                panic!("run {index} ended first: {status}");
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        started.push(child);
    }
    fs::remove_file(&gate).unwrap();
    let mut said = String::new();
    for (index, mut child) in started.into_iter().enumerate() {
        let status = child.wait().unwrap();
        let told = fs::read_to_string(folder.path().join(format!("said-{index}"))).unwrap();
        assert_eq!(status.code(), Some(0), "run {index}: {told}");
        said.push_str(&told);
    }
    let at_once = fs::read_to_string(bin.join("at-once-nix-offload-vm")).unwrap();
    (
        at_once.lines().map(str::to_owned).collect(),
        vm_builds(),
        said,
    )
}

/// A machine with a VM lender, and a second one once `lend_second` is
/// called, its first VM builder running six at once, and what `there`
/// sends them.
struct TwoVm {
    folder: tempfile::TempDir,
    bin: PathBuf,
    offload: PathBuf,
    vm: PathBuf,
    more: PathBuf,
    /// A third VM lender's folder, lending once `lend_third` is called.
    third: PathBuf,
}

impl TwoVm {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let bin = folder.path().join("bin");
        fs::create_dir(&bin).unwrap();
        stand_ins(&bin, 0);
        let offload = lending(folder.path(), "offload", "nix-offload");
        let vm = lending(folder.path(), "offload-vm", "nix-offload-vm");
        let more = folder.path().join("offload-vm-more");
        let third = folder.path().join("offload-vm-3");
        fs::create_dir_all(folder.path().join("nix-offload")).unwrap();
        fs::write(
            folder.path().join("nix-offload/vm-tests"),
            "checks.*.vm-*\n",
        )
        .unwrap();
        fs::write(folder.path().join("nix-offload/vm-builds"), "6\n").unwrap();
        Self {
            folder,
            bin,
            offload,
            vm,
            more,
            third,
        }
    }

    fn lend_third(&self) {
        fs::create_dir(&self.third).unwrap();
        fs::write(self.third.join("lender"), std::process::id().to_string()).unwrap();
        fs::write(
            self.third.join("store"),
            STORE.replace("nix-offload", "nix-offload-vm-3"),
        )
        .unwrap();
    }

    fn lend_second(&self) {
        fs::create_dir(&self.more).unwrap();
        fs::write(self.more.join("lender"), std::process::id().to_string()).unwrap();
        fs::write(
            self.more.join("store"),
            STORE.replace("nix-offload", "nix-offload-vm-more"),
        )
        .unwrap();
    }

    /// A run of one check and `tests` VM tests: how many VM tests each
    /// host was sent, by host, and what it said.
    fn sent(&self, tests: usize) -> (Vec<(String, usize)>, String) {
        let running = self.start(tests);
        self.finish(running)
    }

    /// That run, started, its standard error going to the `said` file.
    fn start(&self, tests: usize) -> std::process::Child {
        self.start_with(tests, &[])
    }

    /// That run, with `envs` set besides.
    fn start_with(&self, tests: usize, envs: &[(&str, &Path)]) -> std::process::Child {
        let _ = fs::remove_file(self.bin.join("ssh-sent"));
        let said = self.folder.path().join("said");
        there_command(&self.bin, &self.offload, self.folder.path())
            .envs(envs.iter().copied())
            .args(["-L", "github:o/r/abc", "checks.x.a"])
            .args((0..tests).map(|test| format!("checks.x.vm-{test}")))
            .env("NIX_OFFLOAD_VM_DIR", &self.vm)
            .env("NIX_OFFLOAD_VM_MORE_DIR", &self.more)
            .env("NIX_OFFLOAD_VM_EXTRA_DIRS", &self.third)
            .stdout(std::process::Stdio::null())
            .stderr(fs::File::create(&said).unwrap())
            .spawn()
            .unwrap()
    }

    /// What it said so far.
    fn said(&self) -> String {
        fs::read_to_string(self.folder.path().join("said")).unwrap_or_default()
    }

    /// The run started, once it ends: what each host was sent and what it
    /// said. One still waiting after 30 s fails, as one sent behind a queue
    /// that never moves would.
    fn finish(&self, mut running: std::process::Child) -> (Vec<(String, usize)>, String) {
        let said = self.folder.path().join("said");
        let began = test_pace::Timed::start();
        let status = loop {
            if let Some(status) = running.try_wait().unwrap() {
                break status;
            }
            if !began.within(std::time::Duration::from_secs(30)) {
                let _ = running.kill();
                let _ = running.wait();
                panic!(
                    "it waited rather than going: {}",
                    fs::read_to_string(&said).unwrap_or_default()
                );
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        };
        let said = fs::read_to_string(&said).unwrap();
        assert_eq!(status.code(), Some(0), "{said}");
        let sent = fs::read_to_string(self.bin.join("ssh-sent")).unwrap();
        let mut built: Vec<(String, usize)> = sent
            .lines()
            .filter_map(|line| line.split_once(' '))
            .filter(|(_, command)| command.contains("nix build"))
            .map(|(host, command)| (host.to_owned(), command.matches("#checks.x.vm-").count()))
            .collect();
        built.sort();
        (built, said)
    }
}

/// How many VM tests `host` was sent, of what `TwoVm::sent` says.
fn tests_on(built: &[(String, usize)], host: &str) -> usize {
    built
        .iter()
        .filter(|(to, _)| to == host)
        .map(|(_, tests)| tests)
        .sum()
}

// The VM builder runs six VM tests at once, and the rest wait their turn
// there: on 3 November 49 of 189 runs failed, 37% of VM tests failing
// with 7 to 12 runs overlapping. So while a second VM lender runs, the VM
// tests past the first's room go to its builder, at once beside the
// first's, counting those other runs already sent.
#[test]
fn vm_tests_past_the_vm_builders_room_go_to_a_second_at_once() {
    let rig = TwoVm::new();
    let (built, _) = rig.sent(8);
    assert_eq!(
        tests_on(&built, "nix-offload-vm"),
        8,
        "no second lender runs: {built:?}"
    );

    rig.lend_second();
    let (built, said) = rig.sent(8);
    assert_eq!(
        tests_on(&built, "nix-offload-vm"),
        6,
        "the first's room: {built:?}"
    );
    assert_eq!(
        tests_on(&built, "nix-offload-vm-more"),
        2,
        "the rest: {built:?}"
    );
    assert!(
        built.iter().any(|(to, _)| to == "nix-offload"),
        "the rest: {built:?}"
    );
    assert!(said.contains("so 2 go to a second VM builder"), "{said}");

    let (built, _) = rig.sent(3);
    assert_eq!(
        tests_on(&built, "nix-offload-vm-more"),
        0,
        "room on the first: {built:?}"
    );

    // Another run's five are there already, so one of these fits.
    fs::create_dir_all(rig.vm.join("sending")).unwrap();
    fs::write(
        rig.vm.join(format!("sending/{}.0", std::process::id())),
        "5\n",
    )
    .unwrap();
    // And a run since gone counts for nothing.
    fs::write(rig.vm.join("sending/999999999.0"), "6\n").unwrap();
    let (built, _) = rig.sent(3);
    assert_eq!(tests_on(&built, "nix-offload-vm"), 1, "{built:?}");
    assert_eq!(tests_on(&built, "nix-offload-vm-more"), 2, "{built:?}");
    assert!(
        !rig.vm.join("sending/999999999.0").exists(),
        "the gone run's is taken away"
    );
    let claims = fs::read_dir(rig.vm.join("sending")).unwrap().count();
    assert_eq!(claims, 1, "each run takes its own away as it ends");
}

// On 5 November 168 VM runs in four hours waited a median of 23 to 27
// minutes on two VM builders, mostly for room, so a third and more take
// what's past the first two's room, at once, and each run says how long
// it waited for its builder.
#[test]
fn vm_tests_past_two_vm_builders_room_go_to_a_third_at_once() {
    let rig = TwoVm::new();
    rig.lend_second();
    rig.lend_third();
    for dir in [&rig.vm, &rig.more] {
        fs::create_dir_all(dir.join("sending")).unwrap();
        fs::write(dir.join(format!("sending/{}.0", std::process::id())), "6\n").unwrap();
    }
    let (built, said) = rig.sent(3);
    assert_eq!(tests_on(&built, "nix-offload-vm-3"), 3, "{built:?} {said}");
    assert_eq!(tests_on(&built, "nix-offload-vm"), 0, "{built:?}");
    assert_eq!(tests_on(&built, "nix-offload-vm-more"), 0, "{built:?}");
    let journal = fs::read_to_string(rig.folder.path().join("nix-offload/there.jsonl")).unwrap();
    let lines: Vec<serde_json::Value> = journal
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert!(
        lines
            .iter()
            .all(|line| line["waited"].as_u64().is_some_and(|waited| waited < 30)),
        "each part says how long it waited for its builder: {journal}"
    );
}

// A lane kept for the runs that name it, as a bare metal one costing about
// 21 times another lane for the same builds is, takes none of what other
// runs spill past the first's room, and takes it again once its
// `named-only` file goes.
#[test]
fn a_lane_kept_for_runs_naming_it_takes_none_of_the_spill() {
    let rig = TwoVm::new();
    rig.lend_third();
    fs::write(rig.third.join("named-only"), "").unwrap();
    let (built, said) = rig.sent(8);
    assert_eq!(tests_on(&built, "nix-offload-vm-3"), 0, "{built:?} {said}");
    assert_eq!(tests_on(&built, "nix-offload-vm"), 8, "{built:?} {said}");

    fs::remove_file(rig.third.join("named-only")).unwrap();
    let (built, said) = rig.sent(8);
    assert_eq!(
        tests_on(&built, "nix-offload-vm-3"),
        2,
        "an ordinary lane takes the spill: {built:?} {said}"
    );
}

// On 6 November each fresh VM builder's first tests took 65 to 80 minutes
// building the desktop for themselves, against 2 to 12 once warm, so while
// a warm VM builder stands, none goes to one that's cold: one warming, or
// one not yet asked, which is asked for once the warm ones' room runs
// out, and so that a whole builder's room stands free ahead of the next
// run, since on 1 December VM runs waited a median of 106 to 168 s a lane
// for one to be made.
#[test]
fn vm_tests_go_to_a_warm_vm_builder_while_one_stands() {
    let rig = TwoVm::new();
    rig.lend_second();
    let warming = rig.more.join("warming");
    fs::write(&warming, format!("{} vm-more-1\n", std::process::id())).unwrap();
    // A third whose lender runs with no builder yet.
    fs::create_dir(&rig.third).unwrap();
    fs::write(rig.third.join("lender"), std::process::id().to_string()).unwrap();

    let (built, said) = rig.sent(8);
    assert_eq!(tests_on(&built, "nix-offload-vm"), 8, "{built:?} {said}");
    assert_eq!(tests_on(&built, "nix-offload-vm-more"), 0, "{built:?}");
    assert!(said.contains("so VM tests go to the warm one"), "{said}");
    assert_eq!(
        fs::read_dir(wants_of(&rig.third)).unwrap().count(),
        1,
        "the warming one takes the two past, so the third stands ahead: {said}"
    );
    fs::remove_dir_all(wants_of(&rig.third)).unwrap();

    let (built, said) = rig.sent(14);
    assert_eq!(tests_on(&built, "nix-offload-vm"), 14, "{built:?} {said}");
    assert!(said.contains("and 1 more is asked for"), "{said}");
    assert_eq!(
        fs::read_dir(wants_of(&rig.third)).unwrap().count(),
        1,
        "the third is asked for while the run waits: {said}"
    );

    fs::remove_file(&warming).unwrap();
    fs::remove_dir_all(wants_of(&rig.third)).unwrap();
    let (built, said) = rig.sent(8);
    assert_eq!(tests_on(&built, "nix-offload-vm"), 6, "{built:?} {said}");
    assert_eq!(
        tests_on(&built, "nix-offload-vm-more"),
        2,
        "warm now: {built:?}"
    );
    assert!(
        said.contains("and 1 more is asked for"),
        "with less than a builder's room left, the third stands ahead: {said}"
    );
    fs::remove_dir_all(wants_of(&rig.third)).unwrap();

    let (built, said) = rig.sent(2);
    assert_eq!(tests_on(&built, "nix-offload-vm"), 2, "{built:?} {said}");
    assert!(
        !said.contains("warm one"),
        "with a builder's room free, nothing more is asked or said: {said}"
    );
    assert!(!wants_of(&rig.third).exists(), "{said}");
}

// A run sent where others wait for room goes only after them, so those
// waiting count as the builder's too: on 4 November ten runs waited 51
// minutes on the first VM builder, with 2 of its 4 claimed, while the
// second sat idle and was given back.
#[test]
fn vm_tests_go_to_a_second_builder_rather_than_wait_behind_runs_on_the_first() {
    let rig = TwoVm::new();
    rig.lend_second();
    fs::create_dir_all(rig.vm.join("sending")).unwrap();
    fs::write(
        rig.vm.join(format!("sending/{}.0", std::process::id())),
        "2\n",
    )
    .unwrap();
    fs::create_dir_all(rig.vm.join("waiting")).unwrap();
    let place = |pid: u32| rig.vm.join(format!("waiting/{:020}.{pid}.0", 1));
    fs::write(place(std::process::id()), "6\n").unwrap();
    // A place whose run is gone counts for nothing.
    fs::write(place(999_999_999), "6\n").unwrap();
    let (built, said) = rig.sent(3);
    assert_eq!(tests_on(&built, "nix-offload-vm"), 0, "{built:?}");
    assert_eq!(tests_on(&built, "nix-offload-vm-more"), 3, "{built:?}");
    assert!(said.contains("8 VM tests sent or waiting"), "{said}");
}

// A run's split is decided as it starts, so one waiting on the first VM
// builder goes to the second once that one has room and nothing waits
// there, rather than waiting out the first.
#[test]
fn a_vm_run_waiting_on_the_first_builder_goes_to_the_second_once_it_has_room() {
    let rig = TwoVm::new();
    rig.lend_second();
    let full = |dir: &Path| {
        fs::create_dir_all(dir.join("sending")).unwrap();
        let claim = dir.join(format!("sending/{}.0", std::process::id()));
        fs::write(&claim, "6\n").unwrap();
        claim
    };
    full(&rig.vm);
    let second = full(&rig.more);
    let running = rig.start(3);
    let began = test_pace::Timed::start();
    while !rig.said().contains("so this waits for room") {
        assert!(
            began.within(std::time::Duration::from_secs(30)),
            "it never waited: {}",
            rig.said()
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    fs::remove_file(second).unwrap();
    let (built, said) = rig.finish(running);
    assert_eq!(tests_on(&built, "nix-offload-vm"), 0, "{built:?}");
    assert_eq!(tests_on(&built, "nix-offload-vm-more"), 3, "{built:?}");
    assert!(said.contains("another VM builder has room now"), "{said}");
}

// On 22 November a run sent to one VM lender spilled to another whose
// builder root no longer vouched for, since room was all the spill
// asked about, and outputs built on builders root didn't name came
// back trusted. A builder root doesn't vouch for is never sent to.
#[test]
fn a_vm_run_never_goes_to_a_builder_root_doesnt_vouch_for() {
    let rig = TwoVm::new();
    rig.lend_second();
    let lent = rig.folder.path().join("lent");
    fs::write(
        &lent,
        "nix-offload lend-1 ssh-ed25519 AAAA\nnix-offload-vm vm-1 ssh-ed25519 AAAA\n",
    )
    .unwrap();
    fs::create_dir_all(rig.vm.join("sending")).unwrap();
    let first = rig.vm.join(format!("sending/{}.0", std::process::id()));
    fs::write(&first, "6\n").unwrap();
    // The first still warming, so a spill doesn't ask the other to be
    // warm, and only root's vouching keeps the run off it.
    fs::write(
        rig.vm.join("warming"),
        format!("{} vm-1\n", std::process::id()),
    )
    .unwrap();
    let running = rig.start_with(3, &[("NIX_OFFLOAD_VOUCHED", lent.as_path())]);
    let began = test_pace::Timed::start();
    while !rig.said().contains("so this waits for room") {
        assert!(
            began.within(std::time::Duration::from_secs(30)),
            "it never waited: {}",
            rig.said()
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    // Long enough for a spill, which looks every half second.
    std::thread::sleep(std::time::Duration::from_secs(2));
    fs::remove_file(first).unwrap();
    let (built, said) = rig.finish(running);
    assert_eq!(
        tests_on(&built, "nix-offload-vm-more"),
        0,
        "{built:?} {said}"
    );
    assert_eq!(tests_on(&built, "nix-offload-vm"), 3, "{built:?}");
    assert!(
        said.contains("root doesn't vouch for the builder in"),
        "{said}"
    );
}

#[test]
fn a_vm_run_leaves_a_builder_root_doesnt_vouch_for_for_one_it_does() {
    let rig = TwoVm::new();
    rig.lend_second();
    let lent = rig.folder.path().join("lent");
    fs::write(
        &lent,
        "nix-offload lend-1 ssh-ed25519 AAAA\nnix-offload-vm-more vm-2 ssh-ed25519 AAAA\n",
    )
    .unwrap();
    // The second warming too, so the run's split leaves every test on
    // the first and only the move away from it reaches the second.
    fs::write(
        rig.more.join("warming"),
        format!("{} vm-2\n", std::process::id()),
    )
    .unwrap();
    let running = rig.start_with(3, &[("NIX_OFFLOAD_VOUCHED", lent.as_path())]);
    let (built, said) = rig.finish(running);
    assert_eq!(tests_on(&built, "nix-offload-vm"), 0, "{built:?} {said}");
    assert_eq!(
        tests_on(&built, "nix-offload-vm-more"),
        3,
        "{built:?} {said}"
    );
    assert!(
        said.contains("root doesn't vouch for this VM builder yet, so this waits on"),
        "{said}"
    );
}

// A run held off a builder root doesn't vouch for waits for whichever
// comes first, root's word or another's room, rather than claiming room
// there and giving up unsent after four minutes.
#[test]
fn a_vm_run_waits_for_a_vouched_builders_room_rather_than_an_unvouched_ones() {
    let rig = TwoVm::new();
    rig.lend_second();
    let lent = rig.folder.path().join("lent");
    fs::write(
        &lent,
        "nix-offload lend-1 ssh-ed25519 AAAA\nnix-offload-vm-more vm-2 ssh-ed25519 AAAA\n",
    )
    .unwrap();
    fs::write(
        rig.more.join("warming"),
        format!("{} vm-2\n", std::process::id()),
    )
    .unwrap();
    fs::create_dir_all(rig.more.join("sending")).unwrap();
    let full = rig.more.join(format!("sending/{}.0", std::process::id()));
    fs::write(&full, "6\n").unwrap();
    let running = rig.start_with(3, &[("NIX_OFFLOAD_VOUCHED", lent.as_path())]);
    wait_for_room(&rig);
    fs::remove_file(full).unwrap();
    let (built, said) = rig.finish(running);
    assert_eq!(tests_on(&built, "nix-offload-vm"), 0, "{built:?} {said}");
    assert_eq!(
        tests_on(&built, "nix-offload-vm-more"),
        3,
        "{built:?} {said}"
    );
}

// The other way the wait ends: root names the builder the run was held
// off, while the one it waits on stays full, so it goes back there.
#[test]
fn a_vm_run_held_off_a_builder_goes_back_once_root_vouches_for_it() {
    let rig = TwoVm::new();
    rig.lend_second();
    let lent = rig.folder.path().join("lent");
    fs::write(
        &lent,
        "nix-offload lend-1 ssh-ed25519 AAAA\nnix-offload-vm-more vm-2 ssh-ed25519 AAAA\n",
    )
    .unwrap();
    fs::write(
        rig.more.join("warming"),
        format!("{} vm-2\n", std::process::id()),
    )
    .unwrap();
    fs::create_dir_all(rig.more.join("sending")).unwrap();
    let full = rig.more.join(format!("sending/{}.0", std::process::id()));
    fs::write(&full, "6\n").unwrap();
    let running = rig.start_with(3, &[("NIX_OFFLOAD_VOUCHED", lent.as_path())]);
    wait_for_room(&rig);
    fs::write(
        &lent,
        "nix-offload lend-1 ssh-ed25519 AAAA\nnix-offload-vm-more vm-2 ssh-ed25519 AAAA\n\
         nix-offload-vm vm-1 ssh-ed25519 AAAA\n",
    )
    .unwrap();
    let (built, said) = rig.finish(running);
    fs::remove_file(full).unwrap();
    assert_eq!(tests_on(&built, "nix-offload-vm"), 3, "{built:?} {said}");
    assert_eq!(
        tests_on(&built, "nix-offload-vm-more"),
        0,
        "{built:?} {said}"
    );
}

// The 22 November hand-over itself: no VM builder vouched yet, so the run
// holds for root rather than claiming room on one it can't be sent to, and
// goes there once root names it.
#[test]
fn a_vm_run_holds_for_root_while_none_is_vouched_then_goes() {
    let rig = TwoVm::new();
    let lent = rig.folder.path().join("lent");
    fs::write(&lent, "nix-offload lend-1 ssh-ed25519 AAAA\n").unwrap();
    let running = rig.start_with(3, &[("NIX_OFFLOAD_VOUCHED", lent.as_path())]);
    let began = test_pace::Timed::start();
    while !rig
        .said()
        .contains("root vouches for none of the VM builders yet")
    {
        assert!(
            began.within(std::time::Duration::from_secs(30)),
            "it never held for root: {}",
            rig.said()
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let sent = fs::read_to_string(rig.bin.join("ssh-sent")).unwrap_or_default();
    assert!(
        !sent.contains("#checks.x.vm-"),
        "a VM test went out before root vouched: {sent}"
    );
    fs::write(
        &lent,
        "nix-offload lend-1 ssh-ed25519 AAAA\nnix-offload-vm vm-1 ssh-ed25519 AAAA\n",
    )
    .unwrap();
    let (built, said) = rig.finish(running);
    assert_eq!(tests_on(&built, "nix-offload-vm"), 3, "{built:?} {said}");
}

// A run that never asks waits for nothing, so with no VM builder vouched
// it isn't held for root, as the gate's runs would be for four minutes
// after each hand-over, and nothing goes to the unvouched builder.
#[test]
fn a_vm_run_that_never_asks_is_not_held_for_root() {
    let rig = TwoVm::new();
    let lent = rig.folder.path().join("lent");
    fs::write(&lent, "nix-offload lend-1 ssh-ed25519 AAAA\n").unwrap();
    let _ = fs::remove_file(rig.bin.join("ssh-sent"));
    let said = rig.folder.path().join("said");
    let mut running = there_command(&rig.bin, &rig.offload, rig.folder.path())
        .env("NIX_OFFLOAD_VOUCHED", &lent)
        .args(["--never-ask", "-L", "github:o/r/abc", "checks.x.vm-0"])
        .env("NIX_OFFLOAD_VM_DIR", &rig.vm)
        .env("NIX_OFFLOAD_VM_MORE_DIR", &rig.more)
        .env("NIX_OFFLOAD_VM_EXTRA_DIRS", &rig.third)
        .stdout(std::process::Stdio::null())
        .stderr(fs::File::create(&said).unwrap())
        .spawn()
        .unwrap();
    let began = test_pace::Timed::start();
    while running.try_wait().unwrap().is_none() {
        if !began.within(std::time::Duration::from_secs(30)) {
            let _ = running.kill();
            let _ = running.wait();
            panic!("it was held: {}", rig.said());
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let said = rig.said();
    assert!(
        !said.contains("root vouches for none of the VM builders yet"),
        "{said}"
    );
    assert!(
        said.contains("isn't one root vouches for, and --never-ask waits for nothing"),
        "it ended for another reason: {said}"
    );
    let sent = fs::read_to_string(rig.bin.join("ssh-sent")).unwrap_or_default();
    assert!(
        !sent.lines().any(|line| line.contains("#checks.x.vm-0")),
        "a VM test went to a builder root doesn't vouch for: {sent}"
    );
}

/// Waits until a run held off a builder root doesn't vouch for says it
/// waits on one root does.
fn wait_for_room(rig: &TwoVm) {
    let began = test_pace::Timed::start();
    while !rig
        .said()
        .contains("instead, or for root, whichever comes first")
    {
        assert!(
            began.within(std::time::Duration::from_secs(30)),
            "it never waited: {}",
            rig.said()
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

#[test]
fn a_commands_paths_sent_again_after_their_keepalive_went_unanswered_wait_a_minute() {
    // On 17 November a 24 MB base a run sent first was cut at 15 s on
    // each try, behind an uplink that's lossy and full.
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    stand_ins(&bin, 0);
    let config = folder.path().join("gitconfig");
    fs::write(
        &config,
        "[user]\nname = Tester\nemail = tester@example.com\n",
    )
    .unwrap();
    let tree = folder.path().join("tree");
    fs::create_dir(&tree).unwrap();
    let git = |arguments: &[&str]| git(&tree, &config, arguments);
    git(&["init", "-q", "-b", "main"]);
    git(&["remote", "add", "origin", "https://github.com/o/r.git"]);
    fs::write(tree.join("package.json"), "{ }").unwrap();
    git(&["add", "package.json"]);
    git(&["commit", "-q", "-m", "pushed"]);
    let head = git(&["rev-parse", "HEAD"]);
    git(&["update-ref", "refs/remotes/origin/main", &head]);
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    fs::write(offload.join("store"), STORE).unwrap();
    fs::write(offload.join("lender"), format!("{}\n", std::process::id())).unwrap();
    fs::write(bin.join("loses-copy"), "").unwrap();
    let ran = there_command(&bin, &offload, folder.path())
        .args(["--never-ask", "--run", "--copy", "/nix/store/a-runtime"])
        .args(["--longest", "60", "--", "pnpm", "test"])
        .current_dir(&tree)
        .env("GIT_CONFIG_GLOBAL", &config)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let sshopts = fs::read_to_string(bin.join("nix-sshopts")).unwrap();
    let sshopts: Vec<&str> = sshopts.lines().collect();
    assert!(
        sshopts.len() == 2
            && sshopts[0].ends_with("-o ServerAliveInterval=5 -o ServerAliveCountMax=3")
            && sshopts[1].ends_with("-o ServerAliveInterval=5 -o ServerAliveCountMax=12"),
        "the paths sent again weren't given a minute after the copy cut: {sshopts:?}"
    );
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains(
            "keepalive went unanswered, so a copy sent again in this run waits up to 60 s"
        ),
        "the run didn't say its copy sent again waits longer: {said}"
    );
}

#[test]
fn a_command_runs_on_the_lent_builder_with_its_paths_sent_first_or_nowhere() {
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    stand_ins(&bin, 3);
    let config = folder.path().join("gitconfig");
    fs::write(
        &config,
        "[user]\nname = Tester\nemail = tester@example.com\n",
    )
    .unwrap();
    let tree = folder.path().join("tree");
    fs::create_dir(&tree).unwrap();
    let git = |arguments: &[&str]| git(&tree, &config, arguments);
    git(&["init", "-q", "-b", "main"]);
    git(&["remote", "add", "origin", "https://github.com/o/r.git"]);
    fs::write(tree.join("package.json"), "{ }").unwrap();
    git(&["add", "package.json"]);
    git(&["commit", "-q", "-m", "pushed"]);
    let head = git(&["rev-parse", "HEAD"]);
    git(&["update-ref", "refs/remotes/origin/main", &head]);
    let offload = folder.path().join("offload");
    fs::create_dir(&offload).unwrap();
    let run = || {
        there_command(&bin, &offload, folder.path())
            .args(["--never-ask", "--run", "--copy", "/nix/store/a-runtime"])
            .args(["--longest", "60", "--", "pnpm", "test", "--reporter", "dot"])
            .current_dir(&tree)
            .env("GIT_CONFIG_GLOBAL", &config)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap()
    };

    // Lent, it runs there on the commit, its paths sent first, and its
    // status is the run's. Its ssh names the builder while it runs, which
    // is what the lender counts a builder in use by.
    fs::write(offload.join("store"), STORE).unwrap();
    let ran = run();
    assert_eq!(ran.status.code(), Some(3), "{ran:?}");
    let sent = fs::read_to_string(bin.join("ssh-was-given")).unwrap();
    assert_eq!(sent.lines().next(), Some("nix-offload"), "{sent}");
    let command = within_far(sent.lines().nth(1).unwrap());
    for part in [
        format!("checkout -q -B nix-offload-changed {head}"),
        "sleep 60".to_owned(),
        "WORK_RUNS_ELSEWHERE=1 pnpm test --reporter dot;".to_owned(),
    ] {
        assert!(command.contains(&part), "{part} in {command}");
    }
    let calls = fs::read_to_string(bin.join("nix-calls")).unwrap();
    assert!(
        calls.contains("copy --to ssh-ng://nix-offload") && calls.contains("/nix/store/a-runtime"),
        "{calls}"
    );

    // Paths that can't go keep it from running anywhere.
    fs::remove_file(bin.join("ssh-was-given")).unwrap();
    fs::write(bin.join("nix-status"), "1").unwrap();
    let ran = run();
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    assert!(
        !bin.join("ssh-was-given").exists(),
        "it ran without its paths"
    );
    fs::remove_file(bin.join("nix-status")).unwrap();

    // With no builder lent, nothing runs, here or anywhere.
    fs::remove_file(offload.join("store")).unwrap();
    let ran = run();
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    assert!(!bin.join("ssh-was-given").exists(), "it ran somewhere");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(said.contains("so nothing ran"), "{ran:?}");
    assert!(
        !said.contains('\u{2715}'),
        "a run with no builder was said as a failure: {said}"
    );
}

/// A tree for `there --run`: one commit origin has and one on top it
/// lacks, so it goes as a bundle, with a builder lent whose stand-in
/// exits 0.
struct RunTree {
    folder: tempfile::TempDir,
    bin: PathBuf,
    config: PathBuf,
    tree: PathBuf,
    offload: PathBuf,
    head: String,
}

impl RunTree {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let bin = folder.path().join("bin");
        fs::create_dir(&bin).unwrap();
        stand_ins(&bin, 0);
        let config = folder.path().join("gitconfig");
        fs::write(
            &config,
            "[user]\nname = Tester\nemail = tester@example.com\n",
        )
        .unwrap();
        let tree = folder.path().join("tree");
        fs::create_dir(&tree).unwrap();
        let offload = folder.path().join("offload");
        fs::create_dir(&offload).unwrap();
        fs::write(offload.join("store"), STORE).unwrap();
        let mut made = Self {
            folder,
            bin,
            config,
            tree,
            offload,
            head: String::new(),
        };
        made.git(&["init", "-q", "-b", "main"]);
        made.git(&["remote", "add", "origin", "https://github.com/o/r.git"]);
        fs::write(made.tree.join("package.json"), "{ }").unwrap();
        made.git(&["add", "package.json"]);
        made.git(&["commit", "-q", "-m", "pushed"]);
        let pushed = made.git(&["rev-parse", "HEAD"]);
        made.git(&["update-ref", "refs/remotes/origin/main", &pushed]);
        fs::write(made.tree.join("package.json"), "{ \"name\": \"r\" }").unwrap();
        made.git(&["commit", "-q", "-am", "not pushed"]);
        made.head = made.git(&["rev-parse", "HEAD"]);
        made
    }

    fn git(&self, arguments: &[&str]) -> String {
        git(&self.tree, &self.config, arguments)
    }

    /// A repository beside the tree with a commit of its own, which the
    /// tree's session isn't meant to send, and that commit.
    fn hidden(&self) -> (PathBuf, String) {
        let hidden = self.folder.path().join("hidden");
        fs::create_dir(&hidden).unwrap();
        git(&hidden, &self.config, &["init", "-q", "-b", "main"]);
        fs::write(hidden.join("secret"), "not for the builder").unwrap();
        git(&hidden, &self.config, &["add", "secret"]);
        git(&hidden, &self.config, &["commit", "-q", "-m", "hidden"]);
        let commit = git(&hidden, &self.config, &["rev-parse", "HEAD"]);
        (hidden, commit)
    }

    /// `there --run -- pnpm test` from the tree, with `vars` set too.
    fn run(&self, vars: &[(&str, &Path)]) -> Output {
        self.there(&["--never-ask", "--run", "--", "pnpm", "test"], vars)
    }

    /// `there` asked `words` from the tree, with `vars` set too.
    fn there(&self, words: &[&str], vars: &[(&str, &Path)]) -> Output {
        let _ = fs::remove_file(self.bin.join("ssh-was-given"));
        there_command(&self.bin, &self.offload, self.folder.path())
            .args(words)
            .current_dir(&self.tree)
            .env("GIT_CONFIG_GLOBAL", &self.config)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .envs(vars.iter().copied())
            .output()
            .unwrap()
    }

    /// The commit a run that went checked out there.
    fn sent(&self) -> Option<String> {
        let given = fs::read_to_string(self.bin.join("ssh-was-given")).ok()?;
        let command = given.lines().nth(1)?.to_owned();
        command
            .split("checkout -q -B nix-offload-changed ")
            .nth(1)
            .and_then(|rest| rest.get(..40))
            .map(str::to_owned)
    }

    /// Asserts `ran` was refused before anything went, saying `why`.
    fn refused(&self, ran: &Output, why: &str) {
        assert_eq!(ran.status.code(), Some(75), "{ran:?}");
        assert!(!self.bin.join("ssh-was-given").exists(), "it went: {ran:?}");
        assert!(
            String::from_utf8_lossy(&ran.stderr).contains(why),
            "{why}: {ran:?}"
        );
    }
}

// A run goes out of the fence a session works in, as the person, and on
// 11 November one was shown to read through a gitlink the session planted
// into a repository the fence hides, and to run filters the tree's
// attributes picked. So it sends HEAD's objects alone.
#[test]
fn a_run_sends_only_whats_committed_and_refuses_a_tree_with_changes() {
    let run = RunTree::new();
    let (hidden, hidden_head) = run.hidden();
    let marker = run.folder.path().join("a-filter-ran");
    fs::write(
        &run.config,
        format!(
            "[user]\nname = Tester\nemail = tester@example.com\n\
             [filter \"planted\"]\nclean = touch {} && cat\n",
            marker.display()
        ),
    )
    .unwrap();
    fs::write(run.tree.join(".gitattributes"), "* filter=planted\n").unwrap();
    run.git(&["add", ".gitattributes"]);
    run.git(&["commit", "-q", "-m", "attributes"]);
    let _ = fs::remove_file(&marker);
    let head = run.git(&["rev-parse", "HEAD"]);
    // A gitlink staged, its folder naming the hidden repository, and a
    // committed file touched, so a diff has to read it again.
    fs::create_dir(run.tree.join("vendored")).unwrap();
    fs::write(
        run.tree.join("vendored/.git"),
        format!("gitdir: {}\n", hidden.join(".git").display()),
    )
    .unwrap();
    run.git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        &format!("160000,{hidden_head},vendored"),
    ]);
    let file = run.tree.join("package.json");
    let text = fs::read_to_string(&file).unwrap();
    fs::write(&file, &text).unwrap();
    let _ = fs::remove_file(&marker);

    let ran = run.run(&[]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(
        run.sent().as_deref(),
        Some(head.as_str()),
        "HEAD went alone"
    );
    assert!(!marker.exists(), "no filter the tree picked ran");

    fs::write(&file, "{ \"name\": \"changed\" }").unwrap();
    run.refused(&run.run(&[]), "commit them first");
    run.git(&["checkout", "-q", "--", "package.json"]);
    fs::write(run.tree.join("new.js"), "").unwrap();
    run.git(&["add", "new.js"]);
    let _ = fs::remove_file(&marker);
    run.refused(&run.run(&[]), "commit them first");
    assert!(!marker.exists(), "no filter the tree picked ran");
}

// A run that went is kept in runs.jsonl, by its program and builder, so
// a day's load can say what the builders took.
#[test]
fn a_run_sent_is_journalled_where_it_ran() {
    let run = RunTree::new();
    let ran = run.run(&[]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let kept = fs::read_to_string(run.folder.path().join("nix-offload/runs.jsonl")).unwrap();
    let line: serde_json::Value = serde_json::from_str(kept.trim()).unwrap();
    assert_eq!(
        (&line["program"], &line["words"], &line["status"]),
        (
            &serde_json::json!("pnpm"),
            &serde_json::json!(2),
            &serde_json::json!(0)
        ),
        "one line for the run: {kept}"
    );
    assert!(line["on"].is_string(), "it names its builder: {kept}");
}

#[test]
fn a_run_refuses_a_tree_that_borrows_objects_and_reads_only_its_own() {
    let run = RunTree::new();
    let (hidden, hidden_head) = run.hidden();
    let objects = hidden.join(".git/objects");
    let alternates = run.tree.join(".git/objects/info/alternates");
    fs::create_dir_all(alternates.parent().unwrap()).unwrap();
    fs::write(&alternates, format!("{}\n", objects.display())).unwrap();
    run.refused(&run.run(&[]), "borrows objects from another repository");
    fs::remove_file(&alternates).unwrap();
    let http = run.tree.join(".git/objects/info/http-alternates");
    fs::write(&http, "https://example.com/objects\n").unwrap();
    run.refused(&run.run(&[]), "borrows objects from another repository");
    fs::remove_file(&http).unwrap();

    // Neither the caller's variables nor a replacement reach past the
    // tree's own repository.
    // A replacement with no parent would share no commit with origin.
    let tree = run.git(&["rev-parse", "HEAD^{tree}"]);
    let orphan = run.git(&["commit-tree", &tree, "-m", "replacement"]);
    run.git(&["replace", &run.head, &orphan]);
    let ran = run.run(&[
        ("GIT_DIR", &hidden.join(".git")),
        ("GIT_ALTERNATE_OBJECT_DIRECTORIES", &objects),
    ]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(
        run.sent().as_deref(),
        Some(run.head.as_str()),
        "its own HEAD"
    );
    run.git(&["replace", "-d", &run.head]);
    // Its branch naming the hidden commit finds no such object, though
    // the caller's alternates hold it.
    fs::write(
        run.tree.join(".git/refs/heads/main"),
        format!("{hidden_head}\n"),
    )
    .unwrap();
    run.refused(
        &run.run(&[("GIT_ALTERNATE_OBJECT_DIRECTORIES", &objects)]),
        "has no commit",
    );
}

// A session can write its repository's config and its `.git` file, and
// each of these would have sent another repository's files as the person:
// `core.worktree` naming another folder, a `.git` file naming another
// repository's git folder or a worktree of it, and a planted worktree
// whose `commondir` names another repository's objects. A worktree git
// made itself still goes.
#[test]
fn a_run_refuses_a_tree_whose_git_folder_is_another_repositorys() {
    let run = RunTree::new();
    let (hidden, _) = run.hidden();
    let elsewhere = run.folder.path().join("elsewhere");
    git(
        &hidden,
        &run.config,
        &["worktree", "add", "-q", &elsewhere.to_string_lossy()],
    );

    run.git(&["config", "core.worktree", &hidden.to_string_lossy()]);
    run.refused(&run.run(&[]), "isn't within the repository git finds");
    // A folder holding the tree makes a top the tree is within.
    run.git(&[
        "config",
        "core.worktree",
        &run.folder.path().to_string_lossy(),
    ]);
    run.refused(&run.run(&[]), "names its files elsewhere");
    run.git(&["config", "--unset", "core.worktree"]);

    let own = run.tree.join(".git");
    let aside = run.folder.path().join("aside");
    fs::rename(&own, &aside).unwrap();
    fs::write(&own, format!("gitdir: {}\n", hidden.join(".git").display())).unwrap();
    run.refused(&run.run(&[]), "objects are another repository's");
    let theirs = hidden.join(".git/worktrees/elsewhere");
    fs::write(&own, format!("gitdir: {}\n", theirs.display())).unwrap();
    run.refused(&run.run(&[]), "objects are another repository's");
    let planted = run.folder.path().join("planted");
    fs::create_dir(&planted).unwrap();
    fs::write(planted.join("HEAD"), "ref: refs/heads/main\n").unwrap();
    fs::write(
        planted.join("commondir"),
        format!("{}\n", hidden.join(".git").display()),
    )
    .unwrap();
    fs::write(planted.join("gitdir"), format!("{}\n", own.display())).unwrap();
    fs::write(&own, format!("gitdir: {}\n", planted.display())).unwrap();
    run.refused(&run.run(&[]), "objects are another repository's");
    fs::remove_file(&own).unwrap();
    fs::rename(&aside, &own).unwrap();

    let linked = run.folder.path().join("linked");
    run.git(&[
        "worktree",
        "add",
        "-q",
        "-b",
        "linked",
        &linked.to_string_lossy(),
    ]);
    let ran = there_command(&run.bin, &run.offload, run.folder.path())
        .args(["--never-ask", "--run", "--", "pnpm", "test"])
        .current_dir(&linked)
        .env("GIT_CONFIG_GLOBAL", &run.config)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(0), "a worktree of its own: {ran:?}");
    assert_eq!(
        run.sent().as_deref(),
        Some(run.head.as_str()),
        "its HEAD went"
    );
}

#[test]
fn a_machine_that_builds_for_itself_runs_a_command_here_and_keeps_that_it_ran() {
    // The net asks each evaluation of `there --run`, and on a machine
    // with no builder lent it every one ended 75, having run nothing.
    let run = RunTree::new();
    fs::remove_file(run.offload.join("store")).unwrap();
    executable(&run.bin.join("sh"), SH);
    let given = run.bin.join("here-was-given");
    let kept = || {
        fs::read_to_string(run.folder.path().join("nix-offload/passed").join(&run.head))
            .unwrap_or_default()
    };

    // A machine that doesn't say so runs nothing here, as before.
    let ran = run.there(&["--run", "--", "pnpm", "test"], &[]);
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    assert!(!given.exists(), "it ran here unasked");

    // One that does runs what a builder's shell would have been sent, in
    // a checkout of the commit, which GitHub lacks, from its bundle.
    let config = run.folder.path().join("nix-offload");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("builds-itself"), "").unwrap();
    let ran = run.there(&["--run", "--", "pnpm", "test"], &[]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(!run.bin.join("ssh-was-given").exists(), "it was sent");
    let ran_here = fs::read_to_string(&given).unwrap();
    for part in [
        format!("checkout -q -B nix-offload-changed {}", run.head),
        "pnpm test".to_owned(),
    ] {
        assert!(ran_here.contains(&part), "{part} in {ran_here}");
    }
    let fed = fs::read(run.bin.join("here-was-fed")).unwrap();
    assert!(fed.starts_with(b"# v"), "no bundle came on its input");
    assert!(
        kept().contains(r#""ran":["pnpm","test"]"#),
        "that it ran is kept: {}",
        kept()
    );

    // A command that fails here fails, and nothing more is kept.
    let before = kept();
    fs::write(run.bin.join("status"), "3").unwrap();
    let ran = run.there(&["--run", "--", "pnpm", "lint"], &[]);
    assert_eq!(ran.status.code(), Some(3), "{ran:?}");
    assert_eq!(kept(), before, "a failed run was kept");

    // Nor is one a signal ended kept, and it ends as a run nothing took,
    // never as a command that failed.
    fs::write(run.bin.join("status"), "killed").unwrap();
    let ran = run.there(&["--run", "--", "pnpm", "audit"], &[]);
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    assert_eq!(kept(), before, "a run a signal ended was kept");
}

/// sh as a machine that builds for itself runs a command with: it makes
/// a checkout holding a file, starts in a session of its own what takes
/// that checkout away once `here-let-go` is beside it, as a command's
/// watch does once nothing follows it, and follows on, the number of
/// what it started for that in `here-started`.
const SH_FOLLOWS: &str = r#"#!/bin/sh
here=$(dirname "$0")
mkdir "$NIX_OFFLOAD_CHECKOUTS/tree"
: > "$NIX_OFFLOAD_CHECKOUTS/tree/file"
printf '%s\n' "$NIX_OFFLOAD_CHECKOUTS" > "$here/here-under-path"
setsid /bin/sh -c 'until [ -e "$1/here-let-go" ] || [ ! -d "$1" ]; do sleep 0.1; done
rm -rf "$2"' run "$here" "$NIX_OFFLOAD_CHECKOUTS/tree" </dev/null >/dev/null 2>&1 &
sleep 300 &
echo $! > "$here/here-started.new"
mv "$here/here-started.new" "$here/here-started"
wait
"#;

#[test]
fn a_run_here_thats_killed_keeps_its_checkout_until_its_command_lets_it_go() {
    // The round on the fix of 4 December, F2, F14 and F24: a command
    // runs in a session of its own, in a checkout under the run's
    // folder, and outlives what follows it until its watch ends it. The
    // folder went with the run that made it, from under the command, or
    // stayed for good where the run was killed.
    let run = RunTree::new();
    fs::remove_file(run.offload.join("store")).unwrap();
    executable(&run.bin.join("sh"), SH_FOLLOWS);
    let config = run.folder.path().join("nix-offload");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("builds-itself"), "").unwrap();
    let mut running = there_command(&run.bin, &run.offload, run.folder.path())
        .args(["--run", "--", "pnpm", "test"])
        .current_dir(&run.tree)
        .env("GIT_CONFIG_GLOBAL", &run.config)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("TMPDIR", run.folder.path())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let started = run.bin.join("here-started");
    assert!(within(30, || started.exists()), "the shell never started");
    let follows: i32 = fs::read_to_string(&started)
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    let under = fs::read_to_string(run.bin.join("here-under-path")).unwrap();
    let under = Path::new(under.trim());

    // SAFETY: the process is this test's own child.
    unsafe { libc::kill(running.id().cast_signed(), libc::SIGKILL) };
    running.wait().unwrap();
    let ended = within(20, || !alive(follows));
    if !ended {
        // SAFETY: the sleep this test's stand-in started.
        unsafe { libc::kill(follows, libc::SIGKILL) };
    }
    assert!(ended, "what followed the command outlived the run");
    // The command runs on, so its checkout stays under it.
    std::thread::sleep(Duration::from_secs(2));
    assert!(
        under.join("tree/file").exists(),
        "the checkout was taken from under a command still running"
    );
    // Its watch ends it and takes the checkout away; the folder follows.
    fs::write(run.bin.join("here-let-go"), "").unwrap();
    assert!(
        within(20, || !under.exists()),
        "the killed run's folder was left behind once it held nothing"
    );
}

#[test]
fn a_run_here_gets_a_builders_shell_rather_than_its_callers() {
    // Round -000002 of 4 December. F28: a caller git ran, a hook, carries
    // GIT_DIR, and the checkout's git would have read and written the
    // caller's repository. F24: the checkout's folder was named for the
    // shell's number in /tmp, which the sessions of one machine share
    // while each counts its processes from 1.
    let run = RunTree::new();
    executable(&run.bin.join("sh"), SH);
    let config = run.folder.path().join("nix-offload");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("builds-itself"), "").unwrap();
    let (git_dir, index) = (run.tree.join(".git"), run.tree.join(".git/index"));
    let callers: [(&str, &Path); 3] = [
        ("GIT_DIR", &git_dir),
        ("GIT_WORK_TREE", &run.tree),
        ("GIT_INDEX_FILE", &index),
    ];
    // A builder stands, and the machine's own word still wins (F8, F14).
    let ran = run.there(&["--run", "--", "pnpm", "test"], &callers);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(!run.bin.join("ssh-was-given").exists(), "it was sent");
    let had = fs::read_to_string(run.bin.join("here-had")).unwrap();
    for (name, _) in callers {
        assert!(
            !had.lines()
                .any(|line| line.starts_with(&format!("{name}="))),
            "{name} reached the shell: {had}"
        );
    }
    assert!(
        had.lines()
            .any(|line| line.starts_with("GIT_CONFIG_GLOBAL=")),
        "the account's git settings stay: {had}"
    );
    let under = had
        .lines()
        .find_map(|line| line.strip_prefix("NIX_OFFLOAD_CHECKOUTS="))
        .unwrap_or_else(|| panic!("no folder of its own for the checkout: {had}"));
    let made = fs::read_to_string(run.bin.join("here-under")).unwrap();
    // Its mode's bits past the account's own, where a folder it's made
    // in may add a set-group bit: no other may read, write or enter it.
    assert!(
        made.starts_with("drwx") && !made[4..10].contains(['r', 'w', 'x']),
        "its own alone: {made}"
    );
    assert!(!Path::new(under).exists(), "{under} outlived the run");
    let given = fs::read_to_string(run.bin.join("here-was-given")).unwrap();
    assert!(
        given.contains("\"${NIX_OFFLOAD_CHECKOUTS:-/tmp}\"/nix-offload-changed-$$/tree"),
        "the checkout goes under it: {given}"
    );
}

#[test]
fn a_tree_cant_say_the_machine_builds_for_itself() {
    // F10: with a config folder that isn't absolute, the file was looked
    // for under the tree the run stood in, which a commit can put there.
    let run = RunTree::new();
    fs::remove_file(run.offload.join("store")).unwrap();
    executable(&run.bin.join("sh"), SH);
    fs::create_dir_all(run.tree.join("conf/nix-offload")).unwrap();
    fs::write(run.tree.join("conf/nix-offload/builds-itself"), "").unwrap();
    run.git(&["add", "conf"]);
    run.git(&["commit", "-q", "-m", "says so"]);
    // A folder that isn't absolute falls to the home's, as XDG says, and
    // this home holds no such file.
    let ran = run.there(
        &["--run", "--", "pnpm", "test"],
        &[
            ("XDG_CONFIG_HOME", Path::new("conf")),
            ("HOME", run.folder.path()),
        ],
    );
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    assert!(
        !run.bin.join("here-was-given").exists(),
        "a file in the tree had it run here"
    );
}

#[test]
fn a_tree_cant_name_the_machines_other_files_or_hold_what_a_run_keeps() {
    // The round on the fix above (its F23 and F28): the guard sat on the
    // one file, so with no home a tree still named the machine's
    // evaluators, whose answer is believed, and held the run's state.
    let changed = Changed::new();
    fs::remove_file(changed.offload.join("store")).unwrap();
    let answering = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = answering.local_addr().unwrap();
    fs::create_dir_all(changed.tree.join("conf/nix-offload")).unwrap();
    fs::write(
        changed.tree.join("conf/nix-offload/evaluators"),
        format!("{address} far o\n"),
    )
    .unwrap();
    git(&changed.tree, &changed.config, &["add", "conf"]);
    git(
        &changed.tree,
        &changed.config,
        &["commit", "-q", "-m", "names one"],
    );
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    // Its state folder stands, so no hold on machines nearby keeps the
    // evaluator unasked: only the config folder decides.
    let unnamed = [("XDG_CONFIG_HOME", "conf"), ("HOME", "")];
    let (ran, sent) = changed.ran(&[], &["--name-only"], Path::new(NO_SECOND), &unnamed);
    assert!(sent.is_none(), "the tree's evaluator was asked: {ran:?}");
    assert!(
        !String::from_utf8_lossy(&ran.stderr).contains("machines nearby are held"),
        "a hold kept it unasked, not the folder: {ran:?}"
    );

    let homeless = [
        ("XDG_CONFIG_HOME", "conf"),
        ("XDG_STATE_HOME", "kept"),
        ("HOME", ""),
    ];
    let (ran, _) = changed.ran(&[], &["--name-only"], Path::new(NO_SECOND), &homeless);
    for held in ["kept", ".local", ".config"] {
        assert!(
            !changed.tree.join(held).exists(),
            "the tree holds the run's {held}: {ran:?}"
        );
    }
    assert!(
        String::from_utf8_lossy(&ran.stderr)
            .contains("so this run reads and keeps nothing of its own"),
        "{ran:?}"
    );
    drop(answering);
}

// `--lent-only` keeps a commit off a machine that holds a person's things
// (`there::LENT_ONLY`). A machine that builds for itself is the builder,
// so its file outranks it at each of the three places it's read (F1, F17,
// F20 and F25); merge-net's gate asks `--lent-only --changed` and has
// nowhere else to run on such a machine.
#[test]
fn a_machine_that_builds_for_itself_takes_what_is_kept_to_the_lent_builders() {
    let run = RunTree::new();
    fs::remove_file(run.offload.join("store")).unwrap();
    executable(&run.bin.join("sh"), SH);
    let config = run.folder.path().join("nix-offload");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("builds-itself"), "").unwrap();

    let ran = run.there(&["--lent-only", "--run", "--", "pnpm", "test"], &[]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(run.bin.join("here-was-given").exists(), "it ran nowhere");

    let built = run.there(&["--lent-only", "github:o/r/abc", "checks.x.a"], &[]);
    assert_eq!(built.status.code(), Some(0), "{built:?}");
    assert!(
        String::from_utf8_lossy(&built.stderr).contains("so this builds here"),
        "{built:?}"
    );

    // Asked `--here` as well, it's still refused: the words contradict
    // each other whatever the machine says.
    let here = run.there(&["--lent-only", "--here", ".", "checks.x.a"], &[]);
    assert_eq!(here.status.code(), Some(64), "{here:?}");
}

// A gitlink a session commits names another repository's commit, and the
// run carries that name alone: the hidden commit and what it holds stay
// behind, since the builder never fetches a submodule.
#[test]
fn a_run_carries_a_committed_gitlink_as_its_hash_alone() {
    let run = RunTree::new();
    let (hidden, hidden_head) = run.hidden();
    // The builder's ssh keeps what it's sent, which is the bundle.
    fs::rename(run.bin.join("ssh"), run.bin.join("ssh-builder")).unwrap();
    executable(
        &run.bin.join("ssh"),
        "#!/bin/sh\nhere=$(dirname \"$0\")\n\
         tee -a \"$here/received\" | \"$here/ssh-builder\" \"$@\"\n",
    );
    fs::create_dir(run.tree.join("vendored")).unwrap();
    fs::write(
        run.tree.join("vendored/.git"),
        format!("gitdir: {}\n", hidden.join(".git").display()),
    )
    .unwrap();
    run.git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        &format!("160000,{hidden_head},vendored"),
    ]);
    run.git(&["commit", "-q", "-m", "vendored"]);
    let head = run.git(&["rev-parse", "HEAD"]);

    let ran = run.run(&[]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(run.sent().as_deref(), Some(head.as_str()), "HEAD went");
    let unpacked = run.folder.path().join("unpacked");
    fs::create_dir(&unpacked).unwrap();
    git(&unpacked, &run.config, &["init", "-q"]);
    // What GitHub holds, which the bundle builds on, as the builder has.
    git(
        &unpacked,
        &run.config,
        &[
            "fetch",
            "-q",
            &run.tree.to_string_lossy(),
            "refs/remotes/origin/main:refs/heads/pushed",
        ],
    );
    git(
        &unpacked,
        &run.config,
        &[
            "bundle",
            "unbundle",
            &run.bin.join("received").to_string_lossy(),
        ],
    );
    let has = |object: &str| {
        Command::new("git")
            .args(["cat-file", "-e", object])
            .current_dir(&unpacked)
            .status()
            .unwrap()
            .success()
    };
    assert!(has(&head), "the bundle carries HEAD");
    assert!(
        !has(&hidden_head),
        "the hidden commit stays behind, only named"
    );
}

impl RunTree {
    /// The tree's origin moved off GitHub, with HEAD holding `files`, each
    /// a path and its text, and the builder's ssh keeping what it's sent.
    fn off_github(&mut self, files: &[(&str, &str)]) {
        self.git(&[
            "remote",
            "set-url",
            "origin",
            "https://git.example.org/team/mono.git",
        ]);
        for (path, text) in files {
            let path = self.tree.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        self.git(&["add", "."]);
        self.git(&["commit", "-q", "-m", "off GitHub"]);
        self.head = self.git(&["rev-parse", "HEAD"]);
        fs::rename(self.bin.join("ssh"), self.bin.join("ssh-builder")).unwrap();
        executable(
            &self.bin.join("ssh"),
            "#!/bin/sh\nhere=$(dirname \"$0\")\n\
             cat > \"$here/sending\"; [ -s \"$here/sending\" ] && \
             mv \"$here/sending\" \"$here/received\"; \
             \"$here/ssh-builder\" \"$@\" </dev/null\n",
        );
    }

    /// The files the tarball a run sent holds, each by its path.
    fn unpacked(&self) -> Vec<String> {
        let into = self.folder.path().join("unpacked");
        let _ = fs::remove_dir_all(&into);
        fs::create_dir(&into).unwrap();
        let unpacked = Command::new("tar")
            .arg("-xzf")
            .arg(self.bin.join("received"))
            .arg("-C")
            .arg(&into)
            .status()
            .unwrap();
        assert!(unpacked.success(), "what went is a tarball");
        let listed = Command::new("find")
            .args([".", "-type", "f"])
            .current_dir(&into)
            .output()
            .unwrap();
        let mut files: Vec<String> = String::from_utf8_lossy(&listed.stdout)
            .lines()
            .map(|line| line.trim_start_matches("./").to_owned())
            .collect();
        files.sort();
        files
    }

    /// The command ssh was given for the run.
    fn given(&self) -> String {
        fs::read_to_string(self.bin.join("ssh-was-given")).unwrap()
    }
}

// A tree whose origin isn't on GitHub can't be fetched there by its
// commit, and a lent builder holds no credential to fetch it from
// anywhere else, so a run sends HEAD's files: within its sparse cone, as
// its checkout holds them, so a large repository's tree costs its own
// part alone.
#[test]
fn a_run_from_a_tree_off_github_sends_heads_files_within_its_cone() {
    let mut run = RunTree::new();
    run.off_github(&[
        ("zone/tool/src/main.rs", "fn main() {}"),
        ("zone/tool/Cargo.toml", "[package]"),
        ("zone/beside", "a file of the cone's parent"),
        ("zone/other/secret", "another zone's"),
        ("elsewhere/far", "out of the cone"),
    ]);
    run.git(&["sparse-checkout", "set", "--cone", "zone/tool"]);
    let inside = run.tree.join("zone/tool");

    let ran = there_command(&run.bin, &run.offload, run.folder.path())
        .args(["--never-ask", "--run", "--", "cargo", "test"])
        .current_dir(&inside)
        .env("GIT_CONFIG_GLOBAL", &run.config)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(
        run.unpacked(),
        [
            "package.json",
            "zone/beside",
            "zone/tool/Cargo.toml",
            "zone/tool/src/main.rs",
        ],
        "HEAD's files within the cone went, and no others"
    );
    let given = run.given();
    assert!(
        given.contains("tar -xmzf -"),
        "it's unpacked there, its files given the time they're unpacked: {given}"
    );
    assert!(
        given.contains("/tree/zone/tool;"),
        "it runs in its folder: {given}"
    );
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains("as a tarball of"),
        "its size is said: {ran:?}"
    );
    let left: Vec<_> = fs::read_dir(run.folder.path().join("nix-offload-there"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert!(left.is_empty(), "nothing it packed is left: {left:?}");
    // Files cut to a cone aren't the commit, so a gate mustn't read the
    // run as passed at it.
    let kept =
        fs::read_dir(run.folder.path().join("nix-offload/passed")).map_or(0, Iterator::count);
    assert_eq!(kept, 0, "a run of packed files kept a pass");

    // Still HEAD alone: a change not committed stops it, as from GitHub.
    fs::write(inside.join("Cargo.toml"), "[workspace]").unwrap();
    run.refused(&run.run(&[]), "commit them first");
}

#[test]
fn a_run_from_a_tree_off_github_sends_all_of_head_when_it_isnt_sparse() {
    let mut run = RunTree::new();
    run.off_github(&[("zone/tool/Cargo.toml", "[package]")]);
    let ran = run.run(&[]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(run.unpacked(), ["package.json", "zone/tool/Cargo.toml"]);
}

// Patterns other than cone mode's say nothing a tree of HEAD's can be cut
// to, and sending all of a large repository would cost far more than its
// part. git reads a tree sparse with no word of cones as patterns too.
#[test]
fn a_run_from_a_tree_off_github_sparse_without_cones_is_refused() {
    let mut run = RunTree::new();
    run.off_github(&[("zone/tool/Cargo.toml", "[package]")]);
    run.git(&["sparse-checkout", "set", "--no-cone", "/package.json"]);
    run.refused(&run.run(&[]), "sparse without cone mode");

    run.git(&["sparse-checkout", "set", "--cone", "zone/tool"]);
    run.git(&["config", "--worktree", "--unset", "core.sparseCheckoutCone"]);
    run.refused(&run.run(&[]), "sparse without cone mode");
}

// Packing gzips a whole cone here, which is thrown away when no builder
// is lent to take it, so with none nothing is packed.
#[test]
fn a_run_from_a_tree_off_github_with_no_builder_lent_packs_nothing() {
    let mut run = RunTree::new();
    run.off_github(&[("zone/tool/Cargo.toml", "[package]")]);
    fs::remove_file(run.offload.join("store")).unwrap();

    run.refused(&run.run(&[]), "no builder is lent");
    let scratch = run.folder.path().join("nix-offload-there");
    let left = fs::read_dir(scratch).map_or(0, Iterator::count);
    assert_eq!(left, 0, "something was packed");
}

// A diff in the tree's own repository read a changed file through the
// clean filter its config and info/attributes named, as the person,
// outside the fence of the session that could write them.
#[test]
fn a_run_reads_the_trees_changes_running_nothing_its_repository_says() {
    let run = RunTree::new();
    let ran_filter = run.folder.path().join("filtered");
    let git_dir = run.tree.join(".git");
    fs::create_dir_all(git_dir.join("info")).unwrap();
    fs::write(git_dir.join("info/attributes"), "* filter=planted\n").unwrap();
    let planted = format!("touch {}; cat", ran_filter.display());
    run.git(&["config", "filter.planted.clean", &planted]);
    run.git(&["config", "filter.planted.required", "true"]);
    fs::write(run.tree.join("package.json"), "{ \"name\": \"changed\" }").unwrap();

    run.refused(&run.run(&[]), "commit them first");
    assert!(!ran_filter.exists(), "the repository's filter ran");
}

// A fenced session's changed-checks goes out as the person, and an
// evaluator, a machine nearby or this one would evaluate as them, so with
// `--lent-only` it goes to a lent builder, from HEAD alone, or nowhere.
#[test]
fn changed_checks_kept_to_the_lent_builders_goes_nowhere_else() {
    let run = RunTree::new();
    let changed = [
        "--lent-only",
        "--changed",
        "--build",
        "--no-vm",
        "--system",
        "x86_64-linux",
    ];
    fs::write(run.tree.join("package.json"), "{ \"name\": \"changed\" }").unwrap();
    let ran = run.there(&changed, &[]);
    assert_eq!(ran.status.code(), Some(69), "never run here: {ran:?}");
    assert!(!run.bin.join("ssh-was-given").exists(), "it went: {ran:?}");
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains("commit them first"),
        "{ran:?}"
    );
    run.git(&["checkout", "-q", "--", "package.json"]);

    let ran = run.there(&changed, &[]);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(run.sent().as_deref(), Some(run.head.as_str()), "from HEAD");
    fs::remove_dir_all(run.folder.path().join("nix-offload/passed")).unwrap();

    // With none lent, an evaluator that answers is never asked.
    fs::remove_file(run.offload.join("store")).unwrap();
    let answering = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = answering.local_addr().unwrap();
    fs::write(
        run.folder.path().join("nix-offload/evaluators"),
        format!("{address} far o\n"),
    )
    .unwrap();
    let ran = run.there(&changed, &[]);
    assert_eq!(ran.status.code(), Some(69), "never run here: {ran:?}");
    assert!(!run.bin.join("ssh-was-given").exists(), "it went: {ran:?}");
    drop(answering);

    // Nor is it built here, or sent as a folder's files.
    fs::write(run.offload.join("store"), STORE).unwrap();
    let here = run.there(&["--lent-only", "--here", ".", "checks.x.a"], &[]);
    assert_eq!(here.status.code(), Some(64), "{here:?}");
    let folder = format!("path:{}", run.tree.display());
    let files = run.there(&["--lent-only", &folder, "checks.x.a"], &[]);
    assert_ne!(files.status.code(), Some(0), "{files:?}");
    assert!(
        !run.bin.join("ssh-was-given").exists(),
        "it went: {files:?}"
    );
    assert!(
        String::from_utf8_lossy(&files.stderr).contains("never a folder's files"),
        "{files:?}"
    );
}
