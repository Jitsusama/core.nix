# shellcheck shell=bash
# mycelium's client for the hosts' attach cases, as a room has it.
# host-gate.sh sources it for the whole of test:host, and
# related-host.sh for the host tests a merged run found, so both hand
# the cases the same client.

# Sets `attach` to the client the attach cases run and says, in lines
# opening `$1: `, where that isn't the PATH's own. It fails, saying
# nothing, where the PATH holds no mycelium.
#
# A room's own may be a wrapper script that picks the build to run.
# The attach cases read their client's bytes for what it can do, and
# a script holds none of it, so they're handed the build behind it,
# as the wrapper picks: the one the node published, then the image's,
# which the wrapper names in its first row that opens `own=`, as a
# room's image writes it. A build is a file this account can read and
# run that is no script itself; a folder can be "run" too. The file
# that names the published one is trusted no further than the PATH
# is, which names the wrapper and is this account's to set.
host_attach() {
  local who=$1 wrapper published image each opens
  attach=$(command -v mycelium) || return 1
  opens=$(head -c 2 "$attach" 2> /dev/null) || opens=
  [[ $opens == "#!" ]] || return 0
  wrapper=$attach
  published=$(cat "${HOST_GATE_PUBLISHED:-/run/mycelium-taken/build}" 2> /dev/null) || published=
  image=$(sed -n '/^own=/{s///p;q}' "$wrapper" 2> /dev/null) || image=
  for each in "${published:+$published/bin/mycelium}" "$image"; do
    opens=$(head -c 2 "$each" 2> /dev/null) || opens=
    if [[ -f $each && -r $each && -x $each && $opens != "#!" ]]; then
      attach=$each
      break
    fi
  done
  if [[ $attach == "$wrapper" ]]; then
    echo "$who: this room's mycelium, $wrapper, is a wrapper that names no build this account can run, so test:host's attach cases run it as it is, and say what it lacks." >&2
  else
    echo "$who: this room's mycelium, $wrapper, is a wrapper, so test:host's attach cases run the build behind it, $attach"
  fi
}
