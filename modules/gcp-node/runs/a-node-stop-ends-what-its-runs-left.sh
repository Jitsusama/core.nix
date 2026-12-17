# shellcheck shell=bash
# The node's sweep at its stop (end-run-scopes.sh, $1), run as it
# ships, over a control-group tree of the test's own: it ends each run
# scope in the node's slice, and no other scope, nor one in another
# slice; a scope it can't end it says to the journal, and carries on to
# the next; a node in no slice of its account's manager looks for none
# and says so; with no scope it says nothing; and it ends 0 each time,
# a refused say included, so a node's stop is never marked failed.
set -euo pipefail
sweep=$1
fail() {
  echo "a node's stop $1" >&2
  exit 1
}
here=$(pwd)
said=${here}/said
# A say of the test's own, as logger is called, which writes each line;
# its first line names this bash, since a build's sandbox has no
# /usr/bin/env.
{
  printf '#!%s\n' "${BASH}"
  cat <<'EOF'
[[ "$1" == -t && "$2" == end-run-scopes && "$3" == -- ]] || { echo "said as $*" >>"${SAID:?}"; exit 1; }
echo "$4" >>"${SAID:?}"
EOF
} >"${here}/say"
chmod +x "${here}/say"
# A say that can't say, so its refusal is shown never to fail the stop.
{
  printf '#!%s\n' "${BASH}"
  cat <<'EOF'
exit 1
EOF
} >"${here}/mute"
chmod +x "${here}/mute"
export SAID=${said}
manager=/user.slice/user-${UID}.slice/user@${UID}.service
# Lays the tree afresh: the node's slice, two run scopes and another
# scope in it, and a run scope in a slice beside it, each kill file 0.
laid() {
  rm -rf "${here}/cg" "${said}"
  : >"${said}"
  local folder
  for folder in app.slice/mycelium-run-aaaa.scope app.slice/mycelium-run-bbbb.scope app.slice/mycelium-pi-cccc.scope other.slice/mycelium-run-dddd.scope; do
    mkdir -p "${here}/cg${manager}/${folder}"
    echo 0 >"${here}/cg${manager}/${folder}/cgroup.kill"
  done
  echo "0::${manager}/app.slice/mycelium-node.service" >"${here}/held"
}
# kill_of SCOPE: leaves in ${kill} what the scope's kill file holds, 1
# once it was ended.
kill_of() {
  kill=$(<"${here}/cg${manager}/$1/cgroup.kill")
}

laid
bash "${sweep}" "${here}/cg" "${here}/say" "${here}/held" || fail "sweep ended other than 0 where every scope could be ended"
kill_of app.slice/mycelium-run-aaaa.scope
[[ ${kill} == 1 ]] || fail "left a run scope of its slice unended"
kill_of app.slice/mycelium-run-bbbb.scope
[[ ${kill} == 1 ]] || fail "left the second run scope of its slice unended"
kill_of app.slice/mycelium-pi-cccc.scope
[[ ${kill} == 0 ]] || fail "ended a session's scope, not a run's"
kill_of other.slice/mycelium-run-dddd.scope
[[ ${kill} == 0 ]] || fail "ended a run scope of another slice"
[[ ! -s "${said}" ]] || fail "said $(<"${said}") where every scope was ended"

# A scope whose kill can't be written is said, and the next is ended.
# Root writes past a file's rights, so this case needs an account.
if ((UID != 0)); then
  laid
  chmod 0444 "${here}/cg${manager}/app.slice/mycelium-run-aaaa.scope/cgroup.kill"
  bash "${sweep}" "${here}/cg" "${here}/say" "${here}/held" || fail "sweep ended other than 0 where a scope couldn't be ended"
  kill_of app.slice/mycelium-run-bbbb.scope
  [[ ${kill} == 1 ]] || fail "left the next scope unended past one it couldn't end"
  [[ "$(<"${said}")" == "could not end ${here}/cg${manager}/app.slice/mycelium-run-aaaa.scope" ]] || fail "said $(<"${said}") of a scope it couldn't end"
  laid
  chmod 0444 "${here}/cg${manager}/app.slice/mycelium-run-aaaa.scope/cgroup.kill"
  bash "${sweep}" "${here}/cg" "${here}/mute" "${here}/held" || fail "sweep ended other than 0 where its say was refused"
fi

# A node in no slice of its account's manager looks for none.
laid
echo "0::/system.slice/mycelium-node.service" >"${here}/held"
bash "${sweep}" "${here}/cg" "${here}/say" "${here}/held" || fail "sweep ended other than 0 outside its manager"
kill_of app.slice/mycelium-run-aaaa.scope
[[ ${kill} == 0 ]] || fail "ended a scope from outside its manager"
[[ "$(<"${said}")" == "/system.slice/mycelium-node.service is in no slice of this account's user manager, so no run scope is looked for" ]] || fail "said $(<"${said}") outside its manager"
laid
echo "0::/x${manager}/app.slice/mycelium-node.service" >"${here}/held"
# A run scope where such a path leads, so taking it as the node's own
# would show.
mkdir -p "${here}/cg/x${manager}/app.slice/mycelium-run-eeee.scope"
echo 0 >"${here}/cg/x${manager}/app.slice/mycelium-run-eeee.scope/cgroup.kill"
bash "${sweep}" "${here}/cg" "${here}/say" "${here}/held" || fail "sweep ended other than 0 under a path only holding its manager's"
killed=$(<"${here}/cg/x${manager}/app.slice/mycelium-run-eeee.scope/cgroup.kill")
[[ "${killed}" == 0 ]] || fail "took a path only holding its manager's as its own"
laid
echo "0::/system.slice/mycelium-node.service" >"${here}/held"
bash "${sweep}" "${here}/cg" "${here}/mute" "${here}/held" || fail "sweep ended other than 0 outside its manager with its say refused"

# With no run scope it says nothing.
laid
rm -rf "${here}/cg${manager}/app.slice/mycelium-run-aaaa.scope" "${here}/cg${manager}/app.slice/mycelium-run-bbbb.scope"
bash "${sweep}" "${here}/cg" "${here}/say" "${here}/held" || fail "sweep ended other than 0 with no run scope"
[[ ! -s "${said}" ]] || fail "said $(<"${said}") with no run scope"
echo "a node's stop ends what its runs left: ${sweep}"
