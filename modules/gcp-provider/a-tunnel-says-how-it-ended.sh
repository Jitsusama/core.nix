# shellcheck shell=bash
# A tunnel's kept file (provider.sh's kept_by and tunnel_keeps, $1)
# opens with a line saying the tunnel's start and ends with one saying
# its exit status and when, between them what gcloud said on its error
# output, and the tunnel's own status is gcloud's. Its input reaches
# gcloud, a hangup, a term or an interrupt to the tunnel's bash ends
# gcloud too (an interrupt as a term, which gcloud started with & would
# otherwise ignore) and is said as its status, and a file that won't
# open keeps nothing and adds no line to the error output. Where the
# file opens, a last word --verbosity=error becomes --verbosity=info,
# so a kept file reads gcloud's info and a window still only its errors
# (PUR3W9 efada31c); no other word changes. No word holds a %, which
# ssh would expand in a ProxyCommand (KP0L6A 853b9745). Run against
# stand-ins for gcloud: a shell saying a line and failing, cat, sleep
# and a shell saying its words.
set -o errexit
set -o nounset
set -o pipefail

provider=$1
# What was wrong, then the file it was read in, where one is named.
fail() {
  echo "a tunnel's kept file $1" >&2
  [[ -z "${2-}" ]] || cat -- "$2" >&2
  exit 1
}

line=$(grep -m 1 "^tunnel_keeps='" "${provider}") || fail "has no tunnel_keeps in provider.sh"
# Its words, as provider.sh writes them between single quotes.
tunnel_keeps=${line#tunnel_keeps=\'}
tunnel_keeps=${tunnel_keeps%\'}
[[ "${tunnel_keeps}" != *\'* ]] || fail "holds a quote, which ends the words kept_by quotes them in"
[[ "${tunnel_keeps}" != *%* ]] || fail "holds a %, which ssh expands in a ProxyCommand"
grep -q "keeping=\"\${BASH} -c '\${tunnel_keeps}' \${file} \"" "${provider}" ||
  fail "isn't what kept_by gives the tunnel"
stamp='[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}\+00:00'

# A tunnel that says a line and fails: its status, then the three lines.
status=0
bash -c "${tunnel_keeps}" said.log sh -c 'echo said >&2; exit 7' </dev/null 2>stray || status=$?
[[ "${status}" = 7 ]] || fail "left a tunnel ending 7 ending ${status}"
[[ ! -s stray ]] || fail "let a line past the file it opened" stray
mapfile -t said <said.log
[[ "${#said[@]}" = 3 ]] || fail "holds other than three lines for a tunnel saying one" said.log
[[ "${said[0]}" =~ ^start\ ${stamp}$ ]] || fail "doesn't open with its start" said.log
[[ "${said[1]}" = said ]] || fail "lost what the tunnel said" said.log
[[ "${said[2]}" =~ ^end\ rc\ 7\ ${stamp}$ ]] || fail "doesn't end with its status and time" said.log

# Its input reaches gcloud, and a tunnel ending well says rc 0.
printf 'packet\n' >packet
bash -c "${tunnel_keeps}" cat.log cat <packet >got 2>/dev/null
cmp -s packet got || fail "kept the tunnel's input from gcloud, which read this" got
mapfile -t said <cat.log
[[ "${said[-1]}" =~ ^end\ rc\ 0\ ${stamp}$ ]] || fail "doesn't say a tunnel ended well" cat.log

# Each way ssh ends its proxy ends gcloud too, and is its status.
for signal in HUP TERM INT; do
  : >"sleep-${signal}.pid"
  # A job started with & ignores an interrupt, which ssh's proxy
  # doesn't, so env gives the tunnel's bash the default back.
  # shellcheck disable=SC2016 # the stand-in's own sh expands $$.
  env --default-signal=INT bash -c "${tunnel_keeps}" "sleep-${signal}.log" \
    sh -c 'echo $$ >"$0"; exec sleep 60' "sleep-${signal}.pid" </dev/null &
  tunnel=$!
  for _ in {1..100}; do
    [[ ! -s "sleep-${signal}.pid" ]] || break
    # The stand-in starts in a tenth of a second; ten seconds is far past it.
    sleep 0.1
  done
  read -r gcloud <"sleep-${signal}.pid" || fail "never started its tunnel"
  kill "-${signal}" "${tunnel}"
  status=0
  wait "${tunnel}" || status=$?
  for _ in {1..50}; do
    kill -0 "${gcloud}" 2>/dev/null || break
    sleep 0.1
  done
  ! kill -0 "${gcloud}" 2>/dev/null || fail "left gcloud running past a ${signal} to its tunnel"
  [[ "${status}" -gt 128 ]] || fail "said a ${signal} as ending ${status}"
  mapfile -t said <"sleep-${signal}.log"
  [[ "${said[-1]}" =~ ^end\ rc\ ${status}\ ${stamp}$ ]] ||
    fail "doesn't say a ${signal} as its status" "sleep-${signal}.log"
done

# A file that won't open: the error output where it was, no line added.
status=0
bash -c "${tunnel_keeps}" no/such/folder.log sh -c 'echo said >&2; exit 3' </dev/null 2>open.err || status=$?
[[ "${status}" = 3 ]] || fail "that won't open left a tunnel ending 3 ending ${status}"
mapfile -t said <open.err
[[ "${#said[@]}" = 1 && "${said[0]}" = said ]] || fail "that won't open changed the error output" open.err
[[ ! -e no ]] || fail "that won't open made a folder"

# A kept tunnel asks gcloud for its info where it was asked for its
# errors last, and changes no word but that one.
# shellcheck disable=SC2016 # the stand-in's own sh expands these.
says='printf "%s\n" "$@"'
bash -c "${tunnel_keeps}" info.log sh -c "${says}" sh compute --zone=z --verbosity=error </dev/null >words 2>/dev/null
mapfile -t said <words
[[ "${said[*]}" = "compute --zone=z --verbosity=info" ]] ||
  fail "didn't ask a kept tunnel's gcloud for its info in place of its errors" words
bash -c "${tunnel_keeps}" else.log sh -c "${says}" sh --verbosity=error compute </dev/null >words 2>/dev/null
mapfile -t said <words
[[ "${said[*]}" = "--verbosity=error compute" ]] ||
  fail "changed a word other than a last --verbosity=error" words
# Where the file won't open, gcloud's error output may reach a window,
# so it is still asked for its errors alone.
bash -c "${tunnel_keeps}" no/such/folder.log sh -c "${says}" sh compute --verbosity=error </dev/null >words 2>/dev/null
mapfile -t said <words
[[ "${said[*]}" = "compute --verbosity=error" ]] ||
  fail "that won't open asked gcloud for more than its errors, which a window would show" words
echo "a tunnel's kept file says how it ended"
