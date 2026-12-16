# shellcheck shell=bash
# The writers' gate's held count, first. The gate reads it from
# origin's main, as the gate itself is read, once it holds the head,
# its log, the folder that lies in, `held_red`, which ends the run on
# a count that is over, and `held_judged`, which the last line here
# tells the head: so what turns a head away ahead of a build is
# main's and never the head's own copy.

: "${H:?writers-gate.sh reads this once it holds a head}" "${L:?}" "${out:?}"
# The gate's own setting, said to a reader of this file alone.
set -uo pipefail
# A head whose counts are over the figures tests/rules/held-counts.nix
# holds them at is turned away by a check at the end of step two,
# minutes in. Here two trees are counted ahead of any build, each
# from git's own archive, so tracked files alone are read and nothing
# is checked out: the head alone, and the head merged with origin's
# main, each held to the figures its own copy of that file names.
# The merged tree over ends the run: the head folds lines, or names
# them in that file with why. Only the head alone over ends it as
# well: the head takes main in. Whatever keeps this from counting is
# said in one line that opens `held: not` and the run goes on, the
# check judging as it did: the head moves the count's own code, the
# two don't merge clean, a read failed, or no program stands.
#
# The program is code-health as main's check builds it, kept as a
# link whose name bears the ids of main's modules/code-health and
# flake.lock, so one built of another main is never asked. Nothing
# here builds or evaluates it: the line that says none stands names
# the one command that makes it.
held_figures='h: builtins.concatStringsSep " " (builtins.attrValues'
held_figures+=' (builtins.mapAttrs (n: v: n + "=" + toString v) h))'
# `held_count TREE INTO PROGRAM`: the tree unpacked into the folder,
# whole from the repository's top wherever the run stands, and
# counted there, each measure against the figure the tree's own
# file names. It ends as the program does, 0 under and 77 over, and
# 3 where the tree couldn't be unpacked or names no figure.
held_count() {
  local said figures top
  top=$(git rev-parse --show-toplevel) || return 3
  mkdir "$2" || return 3
  git -C "${top}" archive "$1" | tar -x -C "$2" || return 3
  said=$(nix eval --raw --file "$2/tests/rules/held-counts.nix" held \
    --apply "${held_figures}") || return 3
  read -r -a figures <<< "${said}"
  ((${#figures[@]} > 0)) || return 3
  HOME=${2%/*} "$3" held "$2" "${figures[@]}"
}
held_first() {
  local main code lock kept moved joined work alone both
  local own=(:/modules/code-health :/tests/rules/no-change-raises-a-held-count.nix
    :/tests/rules/no-change-raises-a-held-count.sh)
  main=$(git rev-parse --verify -q refs/remotes/origin/main) || main=
  code=$(git rev-parse --verify -q "${main}:modules/code-health") || code=
  lock=$(git rev-parse --verify -q "${main}:flake.lock") || lock=
  if [[ -z ${code} || -z ${lock} ]]; then
    echo "held: not asked: origin's main holds no modules/code-health or no flake.lock" >> "${L}"
    return 0
  fi
  kept=${XDG_STATE_HOME:-${HOME-}/.local/state}/writers-gate
  kept+=/code-health-${code:0:12}-${lock:0:12}
  if [[ ! -x ${kept}/bin/code-health ]]; then
    echo "held: not asked: no program stands at ${kept}. In a checkout of main ${main:0:12}:" \
      "\`mkdir -p '${kept%/*}' && nix build -o '${kept}' \"\$(nix-store -q --references" \
      "\"\$(nix eval --raw .#checks.x86_64-linux.no-change-raises-a-held-count.drvPath)\" |" \
      "grep -- '-code-health-[0-9.]*\\.drv\$')^out\"\` makes it" >> "${L}"
    return 0
  fi
  moved=$(git diff --name-only "${main}...${H}" -- "${own[@]}" 2>> "${out}/said.git") || moved='?'
  if [[ -n ${moved} ]]; then
    echo "held: not asked: the head moves the count's own code, or git couldn't say" >> "${L}"
    return 0
  fi
  joined=$(git merge-tree --write-tree "${main}" "${H}" 2>> "${out}/said.git") || {
    echo "held: not asked: the head doesn't merge clean with origin's main" >> "${L}"
    return 0
  }
  work=$(mktemp -d "${out}/held.XXXXXX") || {
    echo "held: not asked: no folder to count in could be made under ${out}" >> "${L}"
    return 0
  }
  echo "the head alone, ${H}:" >> "${out}/held.out"
  held_count "${H}" "${work}/alone" "${kept}/bin/code-health" >> "${out}/held.out" 2>&1
  alone=$?
  echo "merged with origin's main ${main}, tree ${joined}:" >> "${out}/held.out"
  held_count "${joined}" "${work}/joined" "${kept}/bin/code-health" >> "${out}/held.out" 2>&1
  both=$?
  rm -rf "${work}"
  echo "held: the head alone ended ${alone}, and merged with origin's main ${main:0:12}, as" \
    "tree ${joined:0:12}, ${both}" >> "${L}"
  if [[ ! ${alone} =~ ^(0|77)$ || ! ${both} =~ ^(0|77)$ ]]; then
    echo "held: not judged: a tree couldn't be counted, as ${out}/held.out says" >> "${L}"
    return 0
  fi
  if ((alone == 0 && both == 0)); then
    return 0
  fi
  grep -v '^$' "${out}/held.out" | cut -c1-300 | sed -n '1,40p' >> "${L}"
  ((both == 0)) ||
    held_red "a count of ${H:0:12} merged with origin's main is above the figure" \
      "tests/rules/held-counts.nix holds it at, as the lines above say, so the check at step" \
      "two's end would turn the head away, and nothing was built. Fold the lines, or name" \
      "them in that file with why, then run this again."
  held_red "a count of ${H:0:12} alone is above the figure tests/rules/held-counts.nix holds" \
    "it at, as the lines above say, though merged with origin's main it is under, so the" \
    "check at step two's end would turn the head away, and nothing was built. Take main in," \
    "then run this again."
}
held_first
# The last line: a copy that ends before it has judged nothing.
held_judged "${H}"
