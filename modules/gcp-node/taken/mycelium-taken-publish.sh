# shellcheck shell=bash # writeShellApplication gives it bash.
# What root runs (nixos.nix) to publish, for every account on a made
# machine but root and the node's own, the build the node's committed
# take led to, so a seat's mycelium is the build its node runs (KP0L6A
# 1a2c69b4, 7db217c1). It writes ${published} (a file in a folder of
# root's alone, which no other account can rename into), holding the
# take's store path and nothing more, and only where that differs from
# what it holds, so each account's mycelium reads what root alone wrote
# (HBZALA 0cadda98).
#
# Root reads for itself, never on the node's mark, and publishes a
# build only where every reading holds (HBZALA 38f0e344):
#  1. the take has committed, no mycelium.was beside its link, and the
#     link, read twice, agrees, leading to a store path's shape whole
#     with a mycelium that can be run (the checks mycelium-as-taken.sh
#     makes for the node's own account); the node's word reaches root
#     only as that path, never run, sourced or read as a line;
#  2. the path is valid in root's store, and not content-addressed,
#     since nix's verify counts such a path trusted with no signature,
#     and any account may add one (HBZALA e512defb);
#  3. it bears a signature under the take's key as the image laid it,
#     $key, by root's own nix;
#  4. it is the file the node's unit's main process runs now, its exe
#     read by root; and
#  5. that process has run $settle seconds by systemd's own start time.
# So a seat runs only what its node already runs, and every bar on what
# a node takes holds for seats with no list of its own; a seat's mycelium
# lags its node by $settle seconds at each take. Any reading that fails
# takes the file away, so every account runs the image's own, saying in
# one line which reading failed; but for two. The last, the time a
# build has run, where the file holds a build already, a mycelium in
# the store that can be run: that one met every reading when root
# published it, so it stays until the node's has run its time, though
# it is not read again for those ten minutes, and a node that begins
# again inside every ten keeps it for as long. And the fourth, where
# the node's unit runs no process root can read, as between two runs
# of it, and the file holds the very build the first three readings
# just held of the take: without that a look landing between two runs
# left nothing to keep through the ten minutes after. A unit that
# runs another file than the take's still takes the file away. So a
# take that mends a published build that is bad leaves every account
# on the bad one ten minutes more; the hand's file
# (mycelium-as-taken.sh) is the way out of those. A node on core's green
# takes a build each half hour, and a file taken away for ten minutes
# of each set every seat back that long to the image's own, older than
# its node by every build since the machine was made (SKSS47 258d1ef6).
# Each line is said once as it comes, not
# again each minute while it stands: the last one said is kept in
# ${told}, in root's folder. A take on trial is no committed one, so it
# is never published until it commits and has run its time; but the
# build its node committed last, which mycelium.was names and this file
# already holds, stays published through the trial, so a seat is never
# set back past it to the image's own (KP0L6A 9015f4d8). Where the file
# holds any other build, or none, the trial publishes nothing. A
# link that moved between its two reads takes the file away and ends the
# run in error, so its unit runs it again. A staged copy a failed run
# left behind is taken away at its start, in the folder no other account
# writes (1OGSE7 87942442).
#
# It looks a second time $look seconds after the first, since a change
# in the links' folder landing while its unit runs starts no other run
# (1OGSE7 fe91bc62); its timer runs it each minute, so the time a build
# has run is read again until it is published. The node's links are
# $links, the file $published, the pause $look, what says to the journal
# $say, root's nix $nix, systemctl $systemctl, the node's account
# $account, its unit $unit, the processes' folder $proc, the key $key and
# the time a build must have run $settle, each given by
# mycelium-taken-publish.nix.
set -euo pipefail
# Asked what it does, it says so and does nothing.
case ${1-} in
-h | --help)
  cat <<'EOF'
mycelium-taken-publish  publishes the build a node took

USAGE
  mycelium-taken-publish

  Run by root when the node's links change and a minute
  after each run. It publishes the build the node's
  committed take led to for every other account, once it
  reads it signed by the key the machine names.

EXIT
  0 the build is published, or none is and it says why
EOF
  exit 0
  ;;
*) ;;
esac

told=${published:?}.said

# Says $1 to the journal where it isn't the last line said, and keeps it
# as that; a line the journal won't take isn't kept, so the next run
# says it.
tell() {
  local last='' staged
  if [[ -f "${told}" && ! -L "${told}" ]]; then
    read -r last <"${told}" || :
  fi
  [[ "${last}" != "$1" ]] || return 0
  "${say:?}" -t mycelium-taken-publish -- "$1" 2>/dev/null || return 0
  staged=$(mktemp "${published%/*}/staged.XXXXXX")
  printf '%s\n' "$1" >"${staged}"
  mv -f -T -- "${staged}" "${told}"
}

# Takes the published file away, so every account runs the image's own,
# saying which reading failed ($1).
withdraw() {
  rm -f -- "${published}"
  tell "publishes no build, so every account runs the image's own: $1"
}

publish() {
  local taken again build held back staged shown pid began now exe want info
  # The link is read before the marks and again after them, as
  # mycelium-as-taken.sh reads it, so neither a take nor a point-back
  # landing between the reads is published.
  taken=$(realpath -e -- "${links:?}/mycelium" 2>/dev/null) || taken=
  if [[ -e "${links}/mycelium.was" || -L "${links}/mycelium.was" ]]; then
    # The build the take replaced stays published where this file
    # already holds it, read whole, since it met every reading when
    # it was published and the node committed it.
    held=
    if [[ -f "${published}" && ! -L "${published}" ]]; then
      read -r held <"${published}" || :
    fi
    back=$(realpath -e -- "${links}/mycelium.was" 2>/dev/null) || back=
    if [[ "${back}" =~ ^/nix/store/[^/]+$ && "${held}" == "${back}" ]]; then
      tell "keeps ${held}, the build its node committed last, published while the take is on trial"
      return 0
    fi
    withdraw "the take is on trial"
    return 0
  fi
  again=$(realpath -e -- "${links}/mycelium" 2>/dev/null) || again=
  if [[ "${again}" != "${taken}" ]]; then
    withdraw "the take's link moved while it was read"
    return 1
  fi

  build=
  if [[ "${taken}" =~ ^/nix/store/[^/]+$ && -f "${taken}/bin/mycelium" && -x "${taken}/bin/mycelium" ]]; then
    build=${taken}
  fi
  if [[ -z "${build}" ]]; then
    withdraw "the take's link leads to no mycelium in the store"
    return 0
  fi
  if ! info=$("${nix:?}" --extra-experimental-features nix-command path-info --json -- "${build}" 2>/dev/null); then
    withdraw "${build} isn't valid in root's store"
    return 0
  fi
  # Held as nix writes it, with no space: anything but a ca of null,
  # missing among them, is read as content-addressed.
  if [[ "${info}" != *'"ca":null'* ]]; then
    withdraw "${build} is content-addressed, so no signature vouches for it"
    return 0
  fi
  if ! "${nix}" --extra-experimental-features nix-command store verify --no-contents \
    --sigs-needed 1 --option trusted-public-keys "${key:?}" -- "${build}" >/dev/null 2>&1; then
    withdraw "${build} bears no signature under the take's key"
    return 0
  fi
  held=
  if [[ -f "${published}" && ! -L "${published}" ]]; then
    read -r held <"${published}" || :
  fi
  shown=$("${systemctl:?}" --user --machine="${account:?}@" show --timestamp=unix \
    --property=MainPID,ExecMainStartTimestamp -- "${unit:?}" 2>/dev/null) || shown=
  pid=$(sed -n 's/^MainPID=\([0-9]*\)$/\1/p' <<<"${shown}")
  began=$(sed -n 's/^ExecMainStartTimestamp=@\([0-9]*\)$/\1/p' <<<"${shown}")
  if [[ -z "${pid}" || "${pid}" == 0 || -z "${began}" ]]; then
    if [[ "${held}" == "${build}" ]]; then
      tell "keeps ${held} published while root can't read the process the node's unit runs now"
      return 0
    fi
    withdraw "root can't read the process the node's unit runs now"
    return 0
  fi
  exe=$(readlink -- "${proc:?}/${pid}/exe" 2>/dev/null) || exe=
  want=$(realpath -e -- "${build}/bin/mycelium" 2>/dev/null) || want=
  if [[ -z "${exe}" || "${exe}" != "${want}" ]]; then
    withdraw "the node's unit runs another file than ${build}"
    return 0
  fi
  now=$(date +%s)
  if ((now - began < ${settle:?})); then
    if [[ "${held}" =~ ^/nix/store/[^/]+$ && -f "${held}/bin/mycelium" && -x "${held}/bin/mycelium" ]]; then
      tell "keeps ${held} published while the node's unit has run ${build} under ${settle} s"
      return 0
    fi
    withdraw "the node's unit has run ${build} under ${settle} s"
    return 0
  fi

  if [[ "${held}" != "${build}" ]]; then
    staged=$(mktemp "${published%/*}/staged.XXXXXX")
    printf '%s\n' "${build}" >"${staged}"
    chmod 0644 -- "${staged}"
    mv -f -T -- "${staged}" "${published}"
  fi
  tell "publishes ${build} for every account but root"
}

rm -f -- "${published%/*}"/staged.*
publish
sleep "${look:?}"
publish
