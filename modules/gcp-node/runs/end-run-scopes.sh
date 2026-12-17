# shellcheck shell=bash
# What the node's runs left in their own scopes
# (../worker/run-as-worker.sh),
# ended once the node's own processes are gone: its unit's
# ExecStopPost=, run as mycelium in the node's control group. A run
# that ends by itself leaves what it began there, its stopper never
# called, and the manager's own stop of the scope signals each process
# as mycelium, which worker's refuse, so the scope would wait out its
# whole stop at each node stop and restart and keep what it held
# (1OGSE7 ccf93b1c). The kernel's cgroup.kill asks nothing of whose
# each process is, and mycelium's manager hands it the scopes' folders.
# Every run scope in the node's slice is the node's, since only its
# launchers make one there, and each is bound to the node's unit, so
# none outlives this stop whatever it held.
#
# The scopes are ordered before the node's unit, so they stop after it:
# this runs before their own stop, which then finds them empty. Each
# scope it can't end it says to the journal, and it ends 0 even so, so
# a refused write never marks the node's stop failed.
#
# Its words: the cgroup root (/sys/fs/cgroup), the program it says with
# (logger), and the file naming its own control group
# (/proc/self/cgroup), which a test names in its place.
cgroups=${1:?}
say=${2:?}
heldIn=$(<"${3:?}")
heldIn=${heldIn#0::}
slice=${heldIn%/*}
if [[ "${slice##*/}" != *.slice || "${slice}" != /user.slice/user-"${UID}".slice/user@"${UID}".service/* ]]; then
  "${say}" -t end-run-scopes -- "${heldIn} is in no slice of this account's user manager, so no run scope is looked for" 2>/dev/null || :
  exit 0
fi
for kill in "${cgroups}${slice}"/mycelium-run-*.scope/cgroup.kill; do
  [[ -e "${kill}" ]] || continue
  if ! { echo 1 >"${kill}"; } 2>/dev/null; then
    "${say}" -t end-run-scopes -- "could not end ${kill%/cgroup.kill}" 2>/dev/null || :
  fi
done
exit 0
