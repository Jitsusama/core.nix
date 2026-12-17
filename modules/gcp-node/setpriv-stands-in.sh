# shellcheck shell=bash # writeShellScriptBin gives it bash, as setpriv.
# The drop to worker node-said asks the machine's pi-carry through,
# standing in for setpriv in node-said's tests
# (a-made-machine-keeps-what-its-metadata-says.sh, checks.nix), where no
# builder becomes another account: it runs nothing it is given and
# answers for that pi-carry itself, printing the bytes of
# ${answers}/pi-carry-takes as they are, where the file stands, and
# ending as ${answers}/pi-carry-ends says, else 0. Where
# ${answers}/pi-carry-stays stands it says nothing and stays, as a
# pi-carry that never answers, and where ${answers}/pi-carry-deaf stands
# it stays through a TERM too, it and all it runs, so only a KILL ends
# it; where ${answers}/pi-carry-lingers stands it answers and ends,
# leaving a process that stays with its output open; and where
# ${answers}/pi-carry-meanwhile stands it lays a file, meanwhile, in
# the folder node-said keeps (said) before it answers, as a machine's
# maker changes that folder under no lock of node-said's. It always
# says a word on stderr, which node-said reads none of.
# How it was asked is kept beside ${answers}, a line an ask, each word
# quoted, as the metadata's stand-in keeps its own, and beside that
# what each file it was handed open leads to, a line each, and whether
# node-said's lock (said_lock) was held by another's open of it or
# free, in one word, both as of its last ask.
printf '%q ' "$@" >>"${answers:?}.dropped"
printf '\n' >>"${answers}.dropped"
for open in "/proc/$$/fd"/*; do
  readlink -- "${open}" || true
done >"${answers}.handed"
if flock --nonblock "${said_lock:?}" true; then
  echo free
else
  echo held
fi >"${answers}.lock"
echo 'pi-carry: a word of its own on stderr' >&2
[[ ! -e ${answers}/pi-carry-meanwhile ]] || : >"${said:?}/meanwhile"
if [[ -e ${answers}/pi-carry-deaf ]]; then
  trap '' TERM
  exec sleep infinity
fi
[[ ! -e ${answers}/pi-carry-stays ]] || exec sleep infinity
[[ ! -e ${answers}/pi-carry-lingers ]] || sleep infinity 2>/dev/null &
[[ ! -e ${answers}/pi-carry-takes ]] || cat -- "${answers}/pi-carry-takes"
ended=0
[[ ! -e ${answers}/pi-carry-ends ]] || ended=$(<"${answers}/pi-carry-ends")
exit "${ended}"
