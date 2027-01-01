# shellcheck shell=bash
# Whether a merge gate runs its checks on the machine it stands on.
# gate-here.sh, gate-there.sh and the gates that run a check source it:
# where it judges here a gate runs its checks itself (gate-here.sh), and
# anywhere else it has a cloud room judge the commit (gate-there.sh), so
# they never disagree on which machine judges.
#
# A cloud room judges here. So does a machine that is the only one of
# its realm within reach, as a person's setup of a single machine is:
# with no room and no other machine, a gate asked to send its checks
# elsewhere could never judge anything, and every harness change would
# wait on a machine that doesn't exist (Joel, 1 January 2027: "when we
# have multiple machines available, that makes sense, but on my
# personal setup i will often just have a single one"). A machine with
# another of its realm in reach still sends its checks away.

# How the gcp-provider names each cloud room it seats, as the layout
# the package held before a config could tell one has it
# (lib/internal/room/layout-told-before.ts). The package reads a
# config's opening where one is told; this script still holds its own.
GATE_ROOM_PREFIX=v2s-gcp-provider-

# Whether this machine is a cloud room, by the name it goes by.
gate_on_room() {
  local name
  name=$(hostname 2> /dev/null) || return 1
  [[ $name == "$GATE_ROOM_PREFIX"* ]]
}

# Whether this machine is the only one of its realm the node reaches:
# the node lists it, and says every other machine it knows is out of
# reach. A machine the node can't be asked of, or whose answer can't be
# read, is taken as not alone, so the gate sends its checks away as it
# did before, and says why there.
gate_alone() {
  local name listed
  name=$(hostname 2> /dev/null) || return 1
  name=${name%%.*}
  command -v mycelium > /dev/null || return 1
  command -v jq > /dev/null || return 1
  listed=$(mycelium --realm "${MYCELIUM_REALM:-work}" machines -o json 2> /dev/null) || return 1
  jq -e --arg me "$name" '
    [.Ok.Machines[]?] as $all
    | ($all | any(.name == $me))
      and ($all | all(.name == $me or .state == "unreachable"))
  ' <<< "$listed" > /dev/null 2>&1
}

# Whether a gate on this machine runs its checks here: on a cloud room,
# or on a machine alone in its realm.
gate_judges_here() {
  gate_on_room || gate_alone
}
