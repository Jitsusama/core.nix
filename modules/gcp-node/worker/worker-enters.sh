# shellcheck shell=bash
# The start of each level's run as worker (nixos.nix, beside this). A run asked for no
# folder comes in the node's own, which is closed to worker, as are the
# node's others, so worker would start nothing there (ISXEG8 1cd6903d).
# Such a run starts in /tmp instead and says so, much as a session's pi
# starts in its own work folder.
#
# Given by nixos.nix, beside this: pwd, coreutils' own, which asks the kernel where
# the run is rather than trusting $PWD.
here=$("${pwd:?}" -P)
cd -- "${here}" 2>/dev/null || {
  echo "a run as worker can't work in ${here}, so it starts in /tmp" >&2
  cd /tmp || exit
}
