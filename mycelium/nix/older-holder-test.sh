#!/usr/bin/env bash
# The cases of an older holder under this tree's node, run as root on a
# machine of two accounts (the repository's
# `vm-an-older-holder-runs-under-this-node` boots one): the node's own,
# mycelium, whose node is this tree's, and worker, which its sessions
# run as through a launcher. A node names a hold's next start only
# where its sessions run as another account than its own, so no build
# of one account runs either case whole. The crate's own cases hold a
# node's judgement of a holder's words over words written for them;
# these give this tree's node the words a holder of the older build
# runs with, read from the kernel, and that holder what the node then
# writes.
#
#   older-holder-test.sh CASE OLDER REV FENCE KIT
#
# OLDER is the build a holder is begun by (older.nix) and REV the
# commit it was built from, FENCE the launcher that runs its words as
# worker, and KIT the folder whose bin holds what a session finds on
# its path: this tree's mycelium, and what stands in for pi
# (older-holder-pi.sh), which asks its node to name its hold's next
# start once the case says a harness was laid. CASE is one of:
#
#   node-begun  a hold begun by the words a node gives its holder,
#               within the launcher and a login shell, is named its
#               next start by this tree's node and comes back on it,
#               within that launcher still
#   hand-begun  a hold a hand began with the launcher among its
#               program's own words, so that its holder starts within
#               none, is named no start though its fence is said: its
#               holder would start the bare words as the node's own
#               account, outside any fence
#
# The check runs hand-begun first. A node names a start at once for
# one hold begun within a launcher on a lay, and refuses the next
# until a session is back in that one, which the stand-in never is:
# node-begun takes that place for the boot. Run after it, a hand-begun
# hold a node wrongly took for one begun within a launcher would be
# refused for the lay and never named, and with that fault node-begun
# is refused after hand-begun. A case added here whose naming a node
# refuses runs before node-begun, and one that is named a start takes
# a boot of its own, since node-begun's place is the boot's one.
#
# A case that fails says what it read, raw, then which holder it ran
# and what to do, and ends 1.
set -euo pipefail

case=${1:?a case} older=${2:?the older build} rev=${3:?its commit}
fence=${4:?a launcher} kit=${5:?a kit}
runtime=/run/mycelium-node
held=${runtime}/mycelium/work.held
bash=/run/current-system/sw/bin/bash
# How long a case waits for what it needs to come, in fifths of a second.
patience=600

# The words that run what follows them as the node's account, in the
# environment a node's unit gives it and nothing of root's. They are a
# list and no function, so that a command run by them and read in a
# condition ends as itself.
as_node=(setpriv --reuid mycelium --regid mycelium --init-groups
  /run/current-system/sw/bin/env -i HOME=/home/mycelium "XDG_RUNTIME_DIR=${runtime}"
  "SHELL=${bash}" PATH=/run/wrappers/bin:/run/current-system/sw/bin)

# What is known of the hold ID, for a case that failed. A program begun
# outside the launcher keeps no starts to read, since no `pi` is on the
# node's own path: its hold parks, which the hold's record says. A
# holder takes its files away as it goes, so one gone between the look
# and the read is passed over.
known() {
  local id=$1 file
  for file in "/home/worker/held/${id}/starts" "/home/worker/held/${id}/named" \
    "${held}/${id}.json" "${held}/${id}.again" "/run/older-holder/${id}.holder"; do
    if [[ -e "${file}" ]]; then
      echo "--- ${file}"
      cat "${file}" || :
      echo
    fi
  done
  echo "--- what stands of it in ${held}"
  ls -ln "${held}/${id}".* || :
  echo "--- the node's last lines"
  journalctl --no-pager -n 30 -u mycelium-node.service || :
}

# Says SAID of the hold ID, what is known of it and what to do, and
# ends the case.
fail() {
  local id=$1 said=$2
  known "${id}" >&2
  {
    echo
    echo "${case}: ${said}"
    echo "The holder is the mycelium of core.nix ${rev} (mycelium/nix/older.nix), under" \
      "this tree's node. What the-socket.md says of a node and a holder holds for every" \
      "holder since that commit (mycelium/protocol/the-socket.md), so mend what this" \
      "tree's node does with it; the pin moves only as older.nix says. To see it again:" \
      "run-subtests vm-an-older-holder-runs-under-this-node ${case//-/_}"
  } >&2
  exit 1
}

# Waits until `test "$@"` holds, failing the case of the hold ID with
# WHAT never came.
comes() {
  local id=$1 what=$2 tries=0
  shift 2
  until test "$@"; do
    ((++tries < patience)) || fail "${id}" "${what} never came"
    sleep 0.2
  done
}

# Waits until the file of the hold ID's starts holds COUNT lines, and
# holds its last to the worker's account and the WORDS its program was
# given, each quoted as the stand-in writes one. A holder asks its node
# a turn before a first start that resumes a session, and starts
# unanswered once its own waits run out; a start named at once asks
# none. No case holds the turn to what a node answers it, though a
# node that takes the ask and says nothing may keep a holder past a
# case's patience, and only a first start whose words name a session
# says the turn where it never came.
started() {
  local id=$1 count=$2 said='' turn='' starts tries=0 last=
  shift 2
  if ((count == 1)) && [[ " $* " == *' --session '* ]]; then
    turn=', and whether its holder waits on a turn its node never answered'
  fi
  if (($# > 0)); then
    printf -v said ' %q' "$@"
  fi
  said="1000 pi${said}"
  starts=/home/worker/held/${id}/starts
  until [[ -n "${last}" ]]; do
    ((++tries < patience)) || fail "${id}" "start ${count} of its program never came as \
worker: see the starts above${turn}"
    sleep 0.2
    last=$(sed -n "${count}p" "${starts}" 2>/dev/null) || :
  done
  [[ "${last}" == "${said}" ]] ||
    fail "${id}" "start ${count} of its program was \`${last}\`, not \`${said}\`"
}

# Says to the hold ID's program that a harness was laid, and answers
# what its node said to the naming it then asks: the command's end,
# a space and its words.
named() {
  local id=$1
  : >"/home/worker/held/${id}/laid"
  comes "${id}" "its node's answer to the naming" -e "/home/worker/held/${id}/named"
  cat "/home/worker/held/${id}/named"
}

mkdir -p /run/older-holder
case ${case} in
node-begun)
  # An id of this run's own, so that nothing an earlier run left on a
  # disk that was kept is read as this one's.
  id=$(od -An -N4 -tx1 /dev/urandom | tr -d ' \n')
  # The words that commit's node gives the holder of a session it
  # starts on a worker machine (its src/hold/start.rs), as one such
  # holder ran with them. The script says them, since a node of that
  # build is no part of what a later node is held to.
  "${as_node[@]}" "${older}/bin/mycelium" --realm work holder --id "${id}" --folder /home/worker \
    --login --kit "${kit}" --exactly --within "[\"${fence}\",\"--\"]" \
    -- pi 'what a sprout was told' \
    </dev/null >"/run/older-holder/${id}.holder" 2>&1 &
  begun=$!
  # Its record, or its end where it refused the words it was given.
  comes "${id}" "its holder's word that it holds" -e "${held}/${id}.json" \
    -o ! -d "/proc/${begun}"
  [[ -e "${held}/${id}.json" ]] || fail "${id}" "its holder ended before it held"
  # A node says the fence it started a hold in once its holder holds.
  "${as_node[@]}" "${bash}" -c "umask 077; printf '\"fence\"' >'${held}/${id}.fenced'"
  started "${id}" 1 'what a sprout was told'
  # The asking and its answer's words are this tree's on both sides,
  # so only its end and that a start was named are held here; the
  # start that follows is what shows the older holder took the name.
  said=$(named "${id}")
  [[ "${said}" == "0 "*'"Named"'* ]] ||
    fail "${id}" "the naming was answered \`${said}\`, not an end of 0 and a start Named"
  started "${id}" 2 --session 01a2-made
  ;;
hand-begun)
  # As a hand began one: `holds add`, by the node's account, of a
  # program whose own words open with the launcher and a login shell.
  # The login shell's own words, as a holder says them to one.
  script="export MYCELIUM_REALM=\"\$1\"; PATH=\"\$2/bin:\$PATH\"; export PATH; shift 2"
  script+="; exec \"\$@\""
  ended=0
  id=$(timeout 120 "${as_node[@]}" "${older}/bin/mycelium" --realm work holds add --detached \
    --folder /home/worker \
    -- "${fence}" -- "${bash}" -lic "${script}" mycelium work "${kit}" \
    pi --session 01b3-hand </dev/null 2>/run/older-holder/added) || ended=$?
  if [[ ! "${id}" =~ ^[0-9a-f]{8}$ ]]; then
    added=$(cat /run/older-holder/added) || added=
    how="ended ${ended}"
    if ((ended == 124)); then how='was stopped at its 120 s'; fi
    fail none "the older build's \`holds add\` ${how} and began no hold, saying \
\`${id}\` and \`${added}\`"
  fi
  # And its fence said as root says one.
  printf '"fence"' >"${held}/${id}.fenced"
  started "${id}" 1 --session 01b3-hand
  said=$(named "${id}")
  if [[ "${said}" == "0 "* ]]; then
    # What its holder then did with the name, for the failure to say:
    # it parks the hold once the start fails. Ten seconds are given it.
    tries=0 parked=no
    until ((++tries > 50)); do
      if grep -q '"parked": *true' "${held}/${id}.json"; then
        parked=yes
        break
      fi
      sleep 0.2
    done
    starts=$(wc -l <"/home/worker/held/${id}/starts") || starts=0
    fail "${id}" "its node named it a start, answering \`${said}\`, though its holder was \
told no launcher and so starts the bare words as the node's own account. Read after the \
answer: its program's starts as worker, ${starts}; its hold parked, ${parked}"
  fi
  # The node's own reason, so no other failure of the asking passes.
  [[ "${said}" == *"holder was told no launcher or login shell"* ]] ||
    fail "${id}" "it was named no start, but not for its holder's words: \`${said}\`"
  # A refused hold runs on as it was. It is read for two seconds from
  # the refusal, so that a name or a wake a node wrote a moment after
  # its answer shows too; the stand-in stays up once refused, so its
  # starts and its being up say only that nothing ended it.
  refused="its node refused the naming, \`${said}\`, and"
  for ((tries = 0; tries < 10; tries++)); do
    [[ ! -e "${held}/${id}.again" && ! -e "${held}/${id}.wake" ]] ||
      fail "${id}" "${refused} left a name or a wake standing"
    ! grep -q '"parked": *true' "${held}/${id}.json" ||
      fail "${id}" "${refused} its hold was parked"
    starts=$(wc -l <"/home/worker/held/${id}/starts") || starts=0
    ((starts == 1)) || fail "${id}" "${refused} its program started ${starts} times, not once"
    running=$(sed -n 's/.*"pid": *\([0-9]*\).*/\1/p' "${held}/${id}.json") || :
    [[ -n "${running}" && -d "/proc/${running}" ]] ||
      fail "${id}" "${refused} its program isn't up"
    sleep 0.2
  done
  ;;
*)
  echo "older-holder-test: ${case} is no case: node-begun or hand-begun" >&2
  exit 2
  ;;
esac
# The holder is the older build still, whatever started since.
holder=$(sed -n 's/.*"holder": *\([0-9]*\).*/\1/p' "${held}/${id}.json") || :
runs=$(readlink "/proc/${holder}/exe") || runs=nothing
[[ "${runs}" == "${older}/bin/"* ]] ||
  fail "${id}" "its holder runs ${runs}, not the older build"
echo "${case}: as the-socket.md says, by the holder of ${rev}"
