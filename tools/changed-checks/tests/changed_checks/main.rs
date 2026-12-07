//! changed-checks run as a person runs it, with stand-ins for git and nix
//! first on its path: git names a repository and a merge base, and nix
//! names each side's checks and their derivations from files the test
//! writes, and records what it's asked to build. The stand-ins and what
//! the tests share are here; the tests are beside this, a file to each of
//! building, evaluating, a base got beside its tree, keeping a base,
//! carrying one past a record, what each check read alone, and the command.

mod alone;
mod beside;
mod building;
mod carrying;
mod command;
mod evaluating;
mod holding;
mod keeping;
mod lending;
mod obtaining;
mod pinning;
mod probing;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Held while a stand-in is written and while a program is started. The
/// tests run on threads of one process, and a program started while another
/// thread's stand-in is open for writing holds it open too until it's under
/// way, so running that stand-in fails as a busy file.
static STARTING: Mutex<()> = Mutex::new(());

/// Hold `STARTING`, even when a test that held it failed.
fn starting() -> MutexGuard<'static, ()> {
    STARTING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// git as changed-checks asks it: where the repository is, the merge base
/// with origin's main, with `older`, a commit origin's main holds, and with
/// `unpushed`, one it doesn't, and no untracked files. Main's quarantine
/// list is `quarantine.json`, once a test writes it, listed as `ls-tree
/// -z` lists it, ended by a NUL. The working
/// tree has a change in it, until a test writes `clean`, and then it's its
/// commit, which is `head`'s once a test writes that; origin has that
/// commit once a test writes `pushed`. A
/// commit's tree is `tree`'s, or `basetree`; asked to verify it, as keeping
/// by tree does, git gives `tree.<commit>`'s, or one of the commit's own;
/// the change from the base
/// is `diff`, and the base holds the paths `based` lists. A commit's
/// `flake.lock` is `lock.<commit>`, once a test writes it. The commit a
/// clean tree is holds what the tree does: the change to it is `diff`
/// too, a folder is in it where the tree has one, and its lock is the
/// tree's. Each change asked for is kept in `diffs`, from and to. Asked
/// with `ls-tree -d` whether a commit holds a folder, it names the
/// folder or says nothing, and once a test writes `probe-fails` it
/// fails to say, in git's words for a tree it can't read: of every
/// commit where the file is empty, else of the commit it names. Asked
/// with `ls-files -z` what the tree tracks under a folder, it names a
/// file where the tree has the folder, and fails once that file names
/// `tree`. A test writes `diff` a change a line, and it is given as
/// git gives it with `-z`.
const GIT: &str = r#"#!/bin/sh
case "$1" in
  rev-parse)
    if [ "$2" != HEAD ]; then echo "$STAND_IN/repo"
    else cat "$STAND_IN/head" 2>/dev/null || echo fedcba9876543210fedc; fi ;;
  status) [ -e "$STAND_IN/clean" ] || echo " M flake.nix" ;;
  branch) if [ -e "$STAND_IN/pushed" ]; then echo "  origin/topic"; fi ;;
  remote) echo https://github.com/someone/thing.git ;;
  -C)
    if [ "$3" = --literal-pathspecs ]; then
      root="$2"; shift 3; set -- -C "$root" "$@"
    fi
    case "$3" in
      merge-base)
        case "$4 $5" in
          "HEAD refs/remotes/origin/main") echo 0123456789abcdef0123 ;;
          "HEAD older") echo 1a96207100000000000a ;;
          "HEAD unpushed") echo abcdef0123456789abcd ;;
          "--is-ancestor 0123456789abcdef0123"|"--is-ancestor 1a96207100000000000a") ;;
          "--is-ancestor 9876543210fedcba9876") ;;
          *) exit 1 ;;
        esac ;;
      ls-files)
        if [ "$4 $5" = "-z --" ]; then
          if grep -qxF tree "$STAND_IN/probe-fails" 2>/dev/null; then
            echo "fatal: index file corrupt" >&2; exit 128
          elif [ -d "$STAND_IN/repo/$6" ]; then printf '%s/file\0' "$6"; fi
        fi ;;
      ls-tree)
        if [ "$4 $5" = "-d --full-tree" ]; then
          if [ -e "$STAND_IN/probe-fails" ]; then
            if [ ! -s "$STAND_IN/probe-fails" ] || grep -qxF "$6" "$STAND_IN/probe-fails"; then
              echo "fatal: not a tree object" >&2; exit 128
            fi
          fi
          held=no
          case "$6" in
            fedcba9876543210fedc) if [ -d "$STAND_IN/repo/$8" ]; then held=yes; fi ;;
            *) if grep -qxF "$8" "$STAND_IN/based" 2>/dev/null; then held=yes; fi ;;
          esac
          if [ "$held" = yes ]; then printf '040000 tree 0000\t%s\n' "$8"; fi
        elif [ -e "$STAND_IN/quarantine.json" ]; then
          printf 'tools/merge-net/quarantine.json\0'
        fi ;;
      rev-parse)
        if [ "$4" = --verify ]; then
          commit="${5%%^*}"
          cat "$STAND_IN/tree.$commit" 2>/dev/null || echo "tree-of-$commit"
        else cat "$STAND_IN/tree" 2>/dev/null || echo basetree; fi ;;
      diff)
        echo "$7 ${8:-the tree}" >> "$STAND_IN/diffs"
        if [ -n "$8" ] && [ "$8" != fedcba9876543210fedc ]; then
          cat "$STAND_IN/diff.between" 2>/dev/null
        else cat "$STAND_IN/diff" 2>/dev/null; fi | tr '\t\n' '\0\0' ;;
      show)
        case "$4" in
          fedcba9876543210fedc:flake.lock)
            cat "$STAND_IN/repo/flake.lock" 2>/dev/null || exit 128 ;;
          *:flake.lock) cat "$STAND_IN/lock.${4%%:*}" 2>/dev/null || exit 128 ;;
          *) cat "$STAND_IN/quarantine.json" 2>/dev/null || exit 128 ;;
        esac ;;
    esac ;;
esac
"#;

/// nix as changed-checks asks it: a side's checks by name, then their
/// derivations, the base's being any flake at a revision but the commit
/// a clean tree is, which is the working side's; each flake it was
/// asked to evaluate is kept in `evaluated`; and a build,
/// which it records, and which fails when it names a check `failing` lists,
/// saying `failing.said` as its log. It refuses an evaluation through its evaluation
/// cache, which two at once would find busy. Once a test writes `meet`, an
/// evaluation of
/// derivations waits for another to be under way beside it before
/// answering, and fails if none comes within ten seconds. Once a test
/// writes `apart`, an evaluation of derivations dwells a moment and fails
/// if another is under way beside it then; once one writes `counted`, it
/// dwells so and fails none, and either way how many were under way then
/// is kept in `under-way`, a line an evaluation. Once a test writes
/// `base-fails`, the base's names fail to evaluate, leaving `base-failed`,
/// and an evaluation of derivations answers a second after that file is
/// there; once one writes `slow-base`, the base's derivations take a
/// second and a half longer; once one writes `base-names-first`, the
/// tree's names answer only once the base's are asked, which take half a
/// second; once one writes `base-chunk-fails`, the tree's first chunk
/// leaves `tree-began` and waits for the base to fail, the base's first
/// is killed once a second is under way, leaving `base-failed`, and that
/// second goes on a second and a half more. Each chunk begun is kept in
/// `chunks`, a line naming its side. Once a test
/// writes `vm-beside-build`, the working tree's VM tests answer only once a
/// build has begun, failing if none begins within ten seconds. Once a test
/// writes `builds-meet`, a build waits for another under way beside it,
/// leaving `builds-met` once one is, and fails if none comes within ten
/// seconds. Once a test writes `collected`, a build removes each file
/// it lists, as a store that collects beside a build does. Once a test
/// writes `clean-once-built`, a build leaves the tree its commit, and
/// that commit on origin, as a tree committed and pushed under a run. A build
/// handed a derivation by its file obtains none where that is no file,
/// or one `unobtained` lists, as one the store stopped holding: it says
/// what nix 2.35.6 said of each on 6 December and fails, having built
/// the rest. One `unobtained-later` lists is obtained by the first
/// build and by none after it, and one `collected-later` lists is
/// removed once a build has read its words, as a store that goes on
/// collecting between two builds does. A build of a check `throws` lists builds nothing, saying
/// `throws.said`, as a flake that fails as it is evaluated. A build
/// asked for `--json` that ends well says on its standard output what
/// nix 2.35.6 said on 6 December, a list with an entry a word and each
/// entry's `drvPath`, and one that fails says nothing there. A word's
/// derivation is its file, or what the tree's checks have for the check
/// it names, as they write it; once a test
/// writes `moved`, each check that lists comes to another, as a tree
/// that changed since it was evaluated gives. It says `json-said`
/// in the list's place once a test writes that, and the list six
/// hundred times over, more than a pipe holds, once one writes
/// `says-much`. A build that ends well says `passing.said` as its log
/// once a test writes that. Asked how many
/// checks each system has, it answers `systems.json`, or x86_64-linux's
/// alone. Every evaluation and build must be pure and take no flake's
/// config, since a fenced session's flake is evaluated on a lent builder.
/// Each evaluation asked with reads of built paths refused is named in
/// `refusing` by its side. A base's fails unless a test wrote
/// `reads-built`, since a base is asked so only of a read its tree was
/// refused. Once a test writes `reads-built`, a tree's chunk asked so
/// that holds the words the file gives, or any chunk where it gives
/// none, fails in the words Nix 2.35.6 said of such a read on 7
/// December, after a line of its trace where that is asked for; a base's
/// does once a test writes `base-reads-built`. A tree's chunk fails
/// otherwise once a test writes `tree-chunk-fails`.
/// The flake's source is `source`, and evaluated from it as a plain path
/// it gives the base's checks.
const NIX: &str = r#"#!/bin/sh
case " $* " in
  *" --impure "*) echo "evaluated impurely" >&2; exit 1 ;;
esac
case " $* " in
  *" --option pure-eval true --option accept-flake-config false"*) ;;
  *) echo "not kept pure, or a flake's config taken: $*" >&2; exit 1 ;;
esac
case "$1" in
  store) echo "$STAND_IN/copy"; exit 0 ;;
  build)
    shift
    echo "$@" | sed 's/ --option pure-eval true --option accept-flake-config false//' \
      >> "$STAND_IN/built"
    if [ -e "$STAND_IN/collected" ]; then
      while read -r gone; do rm -f "$gone"; done < "$STAND_IN/collected"
    fi
    if [ -e "$STAND_IN/clean-once-built" ]; then
      mv "$STAND_IN/clean-once-built" "$STAND_IN/clean"; : > "$STAND_IN/pushed"
    fi
    if [ -e "$STAND_IN/builds-meet" ]; then
      mkdir "$STAND_IN/building.$$"
      tries=0
      until [ -e "$STAND_IN/builds-met" ]; do
        if [ "$(find "$STAND_IN" -maxdepth 1 -name 'building.*' | wc -l)" -ge 2 ]; then
          touch "$STAND_IN/builds-met"; break
        fi
        tries=$((tries + 1))
        if [ "$tries" -ge 200 ]; then
          rmdir "$STAND_IN/building.$$"; echo "built in turn" >&2; exit 1
        fi
        sleep 0.05
      done
      rmdir "$STAND_IN/building.$$"
    fi
    lost=
    json=
    entry() { json="$json${json:+,}{\"drvPath\":\"$1\",\"outputs\":{\"out\":\"${1%.drv}\"}}"; }
    for word in "$@"; do
      case "$word" in
        *'#checks.'*)
          name=${word##*.}
          if grep -qxF "$name" "$STAND_IN/moved" 2>/dev/null; then
            entry "$STAND_IN/moved-$name.drv"
          else
            drv=$(sed -n "s/.*\"$name\": *\"\([^\"]*\)\".*/\1/p" "$STAND_IN/working.json")
            entry "$drv"
          fi ;;
        *'^*')
          file=${word%??}
          entry "$file"
          if [ ! -f "$file" ] || grep -qxF "$file" "$STAND_IN/unobtained" 2>/dev/null; then
            lost="$lost $file"
          elif [ "$(wc -l < "$STAND_IN/built")" -ge 2 ] &&
            grep -qxF "$file" "$STAND_IN/unobtained-later" 2>/dev/null; then
            lost="$lost $file"
          fi ;;
      esac
    done
    if [ -e "$STAND_IN/collected-later" ]; then
      while read -r gone; do rm -f "$gone"; done < "$STAND_IN/collected-later"
    fi
    summed() { echo "error: build of $(printf "'%s^*', " "$@" | sed 's/, $//') failed"; }
    if [ -n "$lost" ]; then
      echo "don't know how to build these paths:" >&2
      for file in $lost; do echo "  $file" >&2; done
      for file in $lost; do echo "error: failed to obtain derivation of '$file'" >&2; done
    fi
    exec 3>&2
    for word in "$@"; do
      while read -r check; do
        case "$word" in *".$check") cat "$STAND_IN/throws.said" >&3; exit 1 ;; esac
      done < "$STAND_IN/throws"
    done 2>/dev/null
    for word in "$@"; do
      while read -r check; do
        case "$word" in
          *".$check")
            cat "$STAND_IN/failing.said" >&3 2>/dev/null
            echo "error: Cannot build '/nix/store/$check.drv'." >&3
            echo "       Reason: builder failed with exit code 1." >&3
            [ -n "$lost" ] && summed $lost "/nix/store/$check.drv" >&3
            exit 1 ;;
        esac
      done < "$STAND_IN/failing"
    done 2>/dev/null
    case " $* " in *" --json "*) ;; *) json= ;; esac
    set -- $lost
    [ $# -ge 2 ] && summed "$@" >&2
    [ $# -eq 0 ] || exit 1
    [ ! -e "$STAND_IN/passing.said" ] || cat "$STAND_IN/passing.said" >&2
    [ -n "$json" ] || exit 0
    if [ -e "$STAND_IN/json-said" ]; then cat "$STAND_IN/json-said"; exit 0; fi
    times=1
    [ -e "$STAND_IN/says-much" ] && times=600
    printf '['
    while [ "$times" -gt 1 ]; do printf '%s,' "$json"; times=$((times - 1)); done
    printf '%s]\n' "$json"
    exit 0 ;;
esac
if [ "$2" = --raw ]; then echo "$STAND_IN/source"; exit 0; fi
case "$3" in
  *'.checkFiles') [ -e "$STAND_IN/files.json" ] || exit 1; cat "$STAND_IN/files.json"; exit 0 ;;
esac
case "$5" in
  builtins.mapAttrs*)
    cat "$STAND_IN/systems.json" 2>/dev/null || echo '{"x86_64-linux": 4}'
    exit 0 ;;
esac
[ "$5" = builtins.currentSystem ] && { echo "asked Nix for this machine's system" >&2; exit 1; }
[ "$6" = --no-eval-cache ] || { echo "evaluated through the cache" >&2; exit 1; }
echo "$3" >> "$STAND_IN/evaluated"
side=working
case "$3" in
  *'?rev=fedcba9876543210fedc#'*) ;;
  *'?rev='*|path:*) side=base ;;
esac
under_way() { find "$STAND_IN" -maxdepth 1 -name 'evaluating.*' | wc -l; }
awaited() {
  tries=0
  until [ -e "$STAND_IN/$1" ] || [ "$tries" -ge 200 ]; do tries=$((tries + 1)); sleep 0.05; done
}
case "$5" in
  builtins.attrNames)
    if [ -e "$STAND_IN/base-fails" ] && [ "$side" = base ]; then
      echo "the base can't be evaluated" >&2; : > "$STAND_IN/base-failed"; exit 1
    fi
    if [ -e "$STAND_IN/base-names-first" ] && [ "$side" = base ]; then
      : > "$STAND_IN/base-naming"; sleep 0.5
    elif [ -e "$STAND_IN/base-names-first" ]; then
      awaited base-naming
    fi
    cat "$STAND_IN/$side-names.json" ;;
  *)
    echo "$side" >> "$STAND_IN/chunks"
    case " $* " in
      *" --option allow-import-from-derivation false "*)
        if [ "$side" = base ] && [ ! -e "$STAND_IN/reads-built" ]; then
          echo "asked the base with reads of built paths refused" >&2; exit 1
        fi
        echo "$side" >> "$STAND_IN/refusing"
        reads=
        if [ "$side" = base ]; then
          if [ -e "$STAND_IN/base-reads-built" ]; then reads=1; fi
        elif [ -e "$STAND_IN/reads-built" ]; then
          case "$5" in *"$(cat "$STAND_IN/reads-built")"*) reads=1 ;; esac
        fi
        if [ -n "$reads" ]; then
          case " $* " in
            *" --show-trace "*) echo "while calling the 'pathExists' builtin" >&2 ;;
          esac
          echo "error: cannot build '/nix/store/0-built.drv^out' during evaluation" \
            "because the option 'allow-import-from-derivation' is disabled" >&2
          exit 1
        fi ;;
    esac
    if [ -e "$STAND_IN/tree-chunk-fails" ] && [ "$side" = working ]; then
      echo "the tree's chunk was killed" >&2; exit 1
    fi
    if [ -e "$STAND_IN/base-chunk-fails" ] && [ "$side" = working ]; then
      : > "$STAND_IN/tree-began"; awaited base-failed; sleep 0.3
    elif [ -e "$STAND_IN/base-chunk-fails" ] && mkdir "$STAND_IN/base-chunk-began"; then
      awaited base-second-began; sleep 0.2
      echo "the base's chunk was killed" >&2; : > "$STAND_IN/base-failed"; exit 1
    elif [ -e "$STAND_IN/base-chunk-fails" ]; then
      : > "$STAND_IN/base-second-began"; awaited base-failed; sleep 1.5
    fi
    if [ -e "$STAND_IN/base-fails" ]; then
      tries=0
      until [ -e "$STAND_IN/base-failed" ] || [ "$tries" -ge 200 ]; do
        tries=$((tries + 1)); sleep 0.05
      done
      sleep 1
    fi
    if [ -e "$STAND_IN/slow-base" ] && [ "$side" = base ]; then sleep 1.5; fi
    if [ -e "$STAND_IN/meet" ]; then
      mkdir "$STAND_IN/evaluating.$$"
      tries=0
      until [ -e "$STAND_IN/met" ]; do
        if [ "$(under_way)" -ge 2 ]; then touch "$STAND_IN/met"; break; fi
        tries=$((tries + 1))
        if [ "$tries" -ge 200 ]; then echo "evaluated alone" >&2; exit 1; fi
        sleep 0.05
      done
      rmdir "$STAND_IN/evaluating.$$"
    fi
    if [ -e "$STAND_IN/apart" ] || [ -e "$STAND_IN/counted" ]; then
      mkdir "$STAND_IN/evaluating.$$"
      sleep 0.3
      beside=$(under_way)
      echo "$beside" >> "$STAND_IN/under-way"
      rmdir "$STAND_IN/evaluating.$$"
      if [ -e "$STAND_IN/apart" ] && [ "$beside" -ge 2 ]; then
        echo "evaluated beside another" >&2; exit 1
      fi
    fi
    if [ -e "$STAND_IN/vm-beside-build" ] && [ "$side" = working ]; then
      case "$5" in
        *'"vm-'*)
          tries=0
          until [ -e "$STAND_IN/built" ]; do
            tries=$((tries + 1))
            if [ "$tries" -ge 200 ]; then
              echo "evaluated the VM tests before the build began" >&2; exit 1
            fi
            sleep 0.05
          done ;;
      esac
    fi
    cat "$STAND_IN/$side.json" ;;
esac
"#;

/// nix-offload as changed-checks asks it to build there: it records what
/// it was given, and journals the build as sent from the lent builder, as
/// `nix-offload there` does. Once a test writes `takes-changed`, it says
/// it takes `--changed`, `takes-never-ask` adds `--never-ask`,
/// `takes-first` adds `--first`, and `takes-builds-itself` adds that
/// this machine builds for itself. A run
/// sent so is recorded with the folder it started in, and whether it
/// asked to wait for its turn in `changed-waits`, and exits with
/// `changed-exit`'s number, or 0. Once a test writes `sends-once`, no
/// builder takes a build after the first it was sent. The flake of each
/// build sent is kept in `sent-each`, and once one is sent the tree's
/// commit becomes what `head-once-sent` holds, where a test wrote it,
/// as a checkout that moves under a run does, and the tree has a
/// change in it again where a test wrote `dirty-once-sent`, as one
/// worked in under a run does.
const NIX_OFFLOAD: &str = r#"#!/bin/sh
[ -f "$STAND_IN/refuses" ] && exit 64
[ -f "$STAND_IN/unsent" ] && exit 75
if [ "$2" = --takes ]; then
  [ -f "$STAND_IN/takes-changed" ] && printf 'tree\nchanged\n'
  [ -f "$STAND_IN/takes-never-ask" ] && printf 'never-ask\n'
  [ -f "$STAND_IN/takes-first" ] && printf 'first\n'
  [ -f "$STAND_IN/takes-builds-itself" ] && printf 'builds-itself\n'
  exit 0
fi
if [ "$2" = --changed ] || [ "$3" = --changed ] || [ "$4" = --changed ]; then
  { pwd; printf '%s\n' "$@"; } > "$STAND_IN/changed"
  printf '%s\n' "${NIX_OFFLOAD_WAITS_HERE-}" > "$STAND_IN/changed-waits"
  exit "$(cat "$STAND_IN/changed-exit" 2>/dev/null || echo 0)"
fi
[ -f "$STAND_IN/sends-once" ] && [ -f "$STAND_IN/sent" ] && exit 75
printf '%s\n' "$@" > "$STAND_IN/sent"
printf '%s\n' "$4" >> "$STAND_IN/sent-each"
if [ -f "$STAND_IN/head-once-sent" ]; then
  mv "$STAND_IN/head-once-sent" "$STAND_IN/head"
fi
if [ -f "$STAND_IN/dirty-once-sent" ]; then rm -f "$STAND_IN/clean"; fi
mkdir -p "$XDG_STATE_HOME/nix-offload"
echo "{\"flake\":\"$4\",\"on\":\"lent\",\"sent\":4321}" \
  >> "$XDG_STATE_HOME/nix-offload/there.jsonl"
"#;

/// nix-store as changed-checks asks it what takes the flake's source in:
/// what `referrers` lists, once a test writes it, and else nothing; and,
/// once asked of the copy of the source `nix store add` names, what
/// `copy-referrers` lists too. Asked where a source with a NAR hash sits,
/// it says `fixed.<hash>`, once a test writes it. Asked whether it holds
/// paths as valid, it answers as nix-store 2.35.6 was seen to on 6
/// December, and records what it was asked in `validity-asked`, a line
/// an ask:
/// - its store's folder is the stand-in's own, and a path is in it by
///   the folder its file is in, however that is spelled; a path within
///   a folder there is answered of as that folder; a path elsewhere,
///   or not written from the root, is not in the store, which fails
///   the ask whole;
/// - it holds each path that is a file but those `invalid` lists, once a
///   test writes it; told to `--print-invalid`, it names each it doesn't
///   hold as the store spells it and ends well, and otherwise says of
///   the first what Nix says and fails;
/// - a word beginning `-` before a `--` is an option taken, which it
///   records in `flags-taken`, and one after it is an unknown flag;
/// - once a test writes `store-down`, it can't be asked, and says so;
/// - once a test writes `store-slow`, it dwells a moment before it
///   answers, so asks made beside each other are under way together;
/// - once a test writes `names-also`, it names each path that lists
///   too, as it would a path asked of under another spelling.
const NIX_STORE: &str = r#"#!/bin/sh
if [ "$1" = --print-fixed-path ]; then
  cat "$STAND_IN/fixed.$4" 2>/dev/null || exit 1
  exit 0
fi
if [ "$1" = --check-validity ]; then
  shift
  echo "$@" >> "$STAND_IN/validity-asked"
  [ -e "$STAND_IN/store-slow" ] && sleep 0.3
  if [ -e "$STAND_IN/store-down" ]; then
    echo "error: cannot connect to socket at '/nix/var/nix/daemon-socket/socket': \
No such file or directory" >&2
    exit 1
  fi
  listed=
  while [ $# -gt 0 ] && [ "$1" != -- ]; do
    case "$1" in
      --print-invalid) listed=yes ;;
      -*) echo "$1" >> "$STAND_IN/flags-taken" ;;
      *) break ;;
    esac
    shift
  done
  [ "$1" = -- ] && shift
  for path in "$@"; do
    case "$path" in
      -*) echo "error: unknown flag '$path'" >&2; exit 1 ;;
      /*) ;;
      *) echo "error: path \"$path\" is not in the Nix store" >&2; exit 1 ;;
    esac
    in=$(cd "$(dirname "$path")" 2>/dev/null && pwd)
    case "$in" in
      "$STAND_IN") path="$in/$(basename "$path")" ;;
      "$STAND_IN"/*) within=${in#"$STAND_IN"/}; path="$STAND_IN/${within%%/*}" ;;
      *) echo "error: path '$path' is not in the Nix store" >&2; exit 1 ;;
    esac
    if grep -qxF "$path" "$STAND_IN/invalid" 2>/dev/null || [ ! -e "$path" ]; then
      [ -n "$listed" ] || { echo "error: path '$path' is not valid" >&2; exit 1; }
      echo "$path"
    fi
  done
  [ -n "$listed" ] && cat "$STAND_IN/names-also" 2>/dev/null
  exit 0
fi
[ "$1 $2" = "--query --referrers-closure" ] || exit 1
shift 2
cat "$STAND_IN/referrers" 2>/dev/null
for path in "$@"; do
  [ "$path" = "$STAND_IN/copy" ] && cat "$STAND_IN/copy-referrers" 2>/dev/null
done
exit 0
"#;

/// strace as changed-checks asks it: the trace it writes is `trace`, each
/// SOURCE in it the flake's source, and it runs what it traces, leaving
/// `traced` to say it began. A check evaluated alone, NAME, is traced as
/// `trace.NAME` says, once a test writes it, and waits first until a test
/// has opened and closed `holds.NAME`, a pipe, once it makes one. It
/// refuses to trace with `NIX_CACHE_HOME` set, which Nix reads before
/// `XDG_CACHE_HOME`, so a trace would miss the fresh cache it's given.
const STRACE: &str = r#"#!/bin/sh
if [ -n "${NIX_CACHE_HOME+set}" ]; then echo "traced with NIX_CACHE_HOME set" >&2; exit 1; fi
touch "$STAND_IN/traced"
trace="$STAND_IN/trace"
for word in "$@"; do
  case "$word" in
    *'checks: builtins.mapAttrs'*)
      name=$(printf '%s' "$word" | sed -n 's/.*\["\([^" ]*\)"\].*/\1/p')
      [ -n "$name" ] && [ -e "$STAND_IN/trace.$name" ] && trace="$STAND_IN/trace.$name"
      [ -n "$name" ] && [ -p "$STAND_IN/holds.$name" ] && read -r _ < "$STAND_IN/holds.$name" ;;
  esac
done
while [ "$1" != -o ]; do shift; done
sed "s|SOURCE|$STAND_IN/source|g" "$trace" > "$2" 2>/dev/null || : > "$2"
shift 2
exec "$@"
"#;

/// A folder holding the stand-ins and what they read, emptied first and
/// gone once the test ends, even when it fails: the tests' `$TMPDIR` is a
/// quest's scratch, where a folder left behind stays until the quest ends.
/// One made `here` runs changed-checks as asked to run on this machine,
/// since a run nowhere else took is refused otherwise; one made
/// `elsewhere` offers each run to a nix-offload that takes it first, as a
/// person's run does.
struct StandIn {
    folder: PathBuf,
    here: bool,
}

impl Drop for StandIn {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

impl StandIn {
    fn new(test: &str) -> Self {
        Self::made(test, true)
    }

    fn elsewhere(test: &str) -> Self {
        let made = Self::made(test, false);
        fs::write(made.path("takes-changed"), "").expect("written");
        made
    }

    fn made(test: &str, here: bool) -> Self {
        let folder =
            std::env::temp_dir().join(format!("changed-checks-{}-{test}", std::process::id()));
        // A derivation's file here is taken for one only where its path
        // is written as a store's is, in a store path's letters with
        // each part named and none `.` or `..`, so a temporary folder
        // named otherwise fails cases for a reason they don't say.
        let written = folder.to_string_lossy().into_owned();
        assert!(
            written
                .bytes()
                .all(|letter| letter.is_ascii_alphanumeric() || b"+-._?=/".contains(&letter))
                && written
                    .split('/')
                    .skip(1)
                    .all(|part| !["", ".", ".."].contains(&part)),
            "the temporary folder {written} isn't written as a store's path is, which the \
             stand-in's derivations must be: name TMPDIR otherwise"
        );
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join("bin")).expect("a folder for the stand-ins");
        let _starting = starting();
        let stand_ins = [
            ("git", GIT),
            ("nix", NIX),
            ("nix-offload", NIX_OFFLOAD),
            ("nix-store", NIX_STORE),
            ("strace", STRACE),
        ];
        for (name, script) in stand_ins {
            let path = folder.join("bin").join(name);
            fs::write(&path, script).expect("a stand-in");
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("it runs");
        }
        Self { folder, here }
    }

    /// Have nix give these derivations for one side, "base" or "working".
    fn checks(&self, side: &str, derivations: &str) {
        let parsed: serde_json::Map<String, serde_json::Value> =
            serde_json::from_str(derivations).expect("derivations as JSON");
        let names: Vec<&String> = parsed.keys().collect();
        fs::write(self.path(&format!("{side}.json")), derivations).expect("written");
        fs::write(
            self.path(&format!("{side}-names.json")),
            serde_json::to_string(&names).expect("names"),
        )
        .expect("written");
    }

    fn path(&self, name: &str) -> PathBuf {
        self.folder.join(name)
    }

    fn run(&self, arguments: &[&str]) -> Output {
        self.run_told(arguments, &[])
    }

    /// Run it with these variables set besides.
    fn run_told(&self, arguments: &[&str], told: &[(&str, &str)]) -> Output {
        self.started(arguments, told)
            .wait_with_output()
            .expect("changed-checks runs")
    }

    /// Run it from `folder`, as a gate runs it from the tree it reads.
    fn run_from(&self, folder: &Path, arguments: &[&str]) -> Output {
        self.started_from(Some(folder), arguments, &[])
            .wait_with_output()
            .expect("changed-checks runs")
    }

    /// Start it with these variables set besides, its output piped.
    fn started(&self, arguments: &[&str], told: &[(&str, &str)]) -> std::process::Child {
        self.started_from(None, arguments, told)
    }

    /// [`Self::started`], from `folder` where one is given.
    fn started_from(
        &self,
        folder: Option<&Path>,
        arguments: &[&str],
        told: &[(&str, &str)],
    ) -> std::process::Child {
        let path = format!(
            "{}:{}",
            self.folder.join("bin").display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let asked_here = self.here && !arguments.contains(&"--here");
        let _starting = starting();
        let mut command = Command::new(env!("CARGO_BIN_EXE_changed-checks"));
        if let Some(folder) = folder {
            command.current_dir(folder);
        }
        command
            .args(arguments)
            .args(asked_here.then_some("--here"))
            .env("PATH", path)
            .env("STAND_IN", &self.folder)
            .env("XDG_CACHE_HOME", self.folder.join("cache"))
            // Set, as on a machine that names it, so a trace must drop it.
            .env("NIX_CACHE_HOME", self.folder.join("nix-cache"))
            .env("XDG_STATE_HOME", self.folder.join("state"))
            .env("NIX_OFFLOAD_DIR", self.folder.join("offload"))
            .env(
                "NIX_OFFLOAD_STANDING_DOOR",
                self.folder.join("standing.sock"),
            )
            // No stall, whatever the machine running the tests holds.
            .env("CHANGED_CHECKS_PRESSURE", self.folder.join("pressure"))
            .env("CHANGED_CHECKS_STRACE", self.folder.join("bin/strace"))
            // The stand-in nix-store's store is its folder, as Nix is
            // told of a store elsewhere than /nix/store.
            .env("NIX_STORE_DIR", &self.folder)
            .envs(told.iter().copied())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("changed-checks starts")
    }

    fn built(&self) -> String {
        fs::read_to_string(self.path("built")).unwrap_or_default()
    }

    /// How many times the store was asked which paths it holds.
    fn asks(&self) -> usize {
        fs::read_to_string(self.path("validity-asked"))
            .unwrap_or_default()
            .lines()
            .count()
    }

    /// The runs logged so far, each as its line of JSON.
    fn runs(&self) -> Vec<serde_json::Value> {
        fs::read_to_string(self.path("state/changed-checks/runs.jsonl"))
            .unwrap_or_default()
            .lines()
            .map(|line| serde_json::from_str(line).expect("a run as JSON"))
            .collect()
    }
}

/// The sides a logged run evaluated, in order.
fn evaluated(run: &serde_json::Value) -> Vec<&str> {
    run["evaluated"]
        .as_array()
        .expect("its evaluations")
        .iter()
        .map(|evaluation| evaluation["of"].as_str().expect("a side"))
        .collect()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).expect("text")
}

const BASE: &str = r#"{"a": "a.drv", "b": "b.drv", "gone": "g.drv", "vm-x": "v.drv"}"#;
const WORKING: &str = r#"{"a": "a2.drv", "b": "b.drv", "new": "n.drv", "vm-x": "v2.drv"}"#;

/// What the base's VM test read, as strace saw it: its flake, a file it
/// imported and a folder it listed.
const TRACE: &str = r#"openat(AT_FDCWD</tmp>, "SOURCE/flake.nix", O_RDONLY) = 7<SOURCE/flake.nix>
4242 newfstatat(AT_FDCWD</tmp>, "SOURCE/tests", {st_mode=S_IFDIR|0555, ...}, 0) = 0
4242 openat(AT_FDCWD</tmp>, "SOURCE/tests/x.nix", O_RDONLY|O_CLOEXEC) = 7<SOURCE/tests/x.nix>
4243 openat(AT_FDCWD</tmp>, "SOURCE/listed", O_RDONLY|O_DIRECTORY) = 8<SOURCE/listed>
4243 getdents64(8<SOURCE/listed>, 0x5555 /* 3 entries */, 32768) = 80
"#;

/// How a check built here is asked for, before its builders and targets:
/// failed after an hour of silence, as nix-offload's `there` asks too.
const BUILT: &str = "--no-link --max-silent-time 3600 --keep-going -L";

/// How a build here is asked for where it is asked which derivations
/// it built too: one that carries a flake's word no commit pins, and
/// every build once more.
const NAMED: &str = "--no-link --max-silent-time 3600 --keep-going -L --json";

/// Keeping a base, as keep-main asks for it.
const KEEPING: [&str; 4] = ["--system", "x86_64-linux", "--keep-base", "--here"];

/// Where a base's record of what its VM tests read is kept.
const READS: &str = "cache/changed-checks/0123456789abcdef0123-x86_64-linux.reads.json";

/// Where what each of the base's ordinary checks read alone is kept.
const ALONE: &str = "cache/changed-checks/0123456789abcdef0123-x86_64-linux.alone.reads.json";

/// The base's checks as the tree has them, each but the VM test moved.
const MOVED: &str = r#"{"a": "a2.drv", "b": "b2.drv", "gone": "g2.drv", "vm-x": "v.drv"}"#;

/// A stand-in whose base is kept with what each ordinary check read alone,
/// its flake and a file named for it, whose tree's checks are `working`,
/// and whose change is `diff`.
fn kept_alone(test: &str, working: &str, diff: &str) -> StandIn {
    let stand_in = traced_alone(test);
    let ran = stand_in.run(&KEEPING);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    stand_in.checks("working", working);
    fs::write(stand_in.path("diff"), diff).expect("written");
    stand_in
}

/// A stand-in whose base's checks each read their own file alone.
fn traced_alone(test: &str) -> StandIn {
    let stand_in = StandIn::new(test);
    stand_in.checks("base", BASE);
    fs::write(stand_in.path("trace"), TRACE).expect("written");
    for name in ["a", "b", "gone"] {
        let trace = format!(
            "openat(AT_FDCWD</tmp>, \"SOURCE/flake.nix\", O_RDONLY) = 7<SOURCE/flake.nix>\n\
             openat(AT_FDCWD</tmp>, \"SOURCE/{name}.nix\", O_RDONLY) = 8<SOURCE/{name}.nix>\n"
        );
        fs::write(stand_in.path(&format!("trace.{name}")), trace).expect("written");
    }
    stand_in
}

/// The base's record of what each check read, kept alone.
fn alone_record(stand_in: &StandIn, kept: &str) -> serde_json::Value {
    serde_json::from_str(&fs::read_to_string(stand_in.path(kept)).expect("kept")).expect("JSON")
}

/// A gate, as merge-net runs one.
const GATING: [&str; 4] = ["--system", "x86_64-linux", "--build", "--no-vm"];

/// A head of main the base came after, whose checks' reads were recorded.
const RECORDED: &str = "9876543210fedcba9876";

/// Keep the base, then file what was kept as `head`'s, so the base is a
/// head of main past it with nothing kept of its own; `between` is what main
/// changed from `head` to the base, `diff` what changed from `head` to the
/// working tree.
fn kept_behind(test: &str, head: &str, between: &str, diff: &str) -> StandIn {
    let stand_in = kept_alone(test, MOVED, diff);
    filed_as(&stand_in, head);
    fs::write(stand_in.path("diff.between"), between).expect("written");
    stand_in
}

/// File what was kept of the base as `head`'s, and forget the base's tree,
/// so the base keeps nothing by its tree either.
fn filed_as(stand_in: &StandIn, head: &str) {
    fs::remove_dir_all(stand_in.path("cache/changed-checks/trees")).expect("forgotten");
    for kept in ["json", "reads.json", "alone.reads.json"] {
        let at = |commit: &str| {
            stand_in.path(&format!(
                "cache/changed-checks/{commit}-x86_64-linux.{kept}"
            ))
        };
        fs::rename(at("0123456789abcdef0123"), at(head)).expect("filed as the head's");
    }
}
