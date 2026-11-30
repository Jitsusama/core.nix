# shellcheck shell=bash
# shellcheck disable=SC2310 # run is a step, read in a condition to say which start failed.
# Runs a Mac's pi host start (modules/pi/darwin.nix) on Linux, under each
# POSIX shell given, with the Mac's own programs stood in for: getconf, id,
# stat's owner and sleep by stand-ins the test steers or that say they ran,
# the rest by Linux's, and the host's node by one that writes down its pid,
# its words and its environment. The start has to pass shellcheck as sh,
# move only a log past 10 MB aside, wait before a fourth start in ten
# minutes, say why and fail when the harness is missing or the temporary or
# cache folder isn't the account's alone, naming that folder, and otherwise
# become the node in its own place, giving it the harness's .mjs, or its .ts
# where the harness is from before the .mjs, the words it was given and every
# value of the realm's environment whole, whatever the shell would read in
# it, and none of the variables that would run code as node starts.
# usage: the-mac-pi-host-starts-as-its-account.sh <start> <entry> <former entry> <shell>...
set -euo pipefail

start=$1
entry=$2
former_entry=$3
shift 3

fail() {
  echo "the Mac's pi host start $*" >&2
  exit 1
}

# Every lint but the note on a dollar in single quotes, since quoting a
# value that holds one is the point.
shellcheck --shell=sh --exclude=SC2016 "${start}" || fail "doesn't pass shellcheck as sh"

work=$(mktemp -d)
stand=${work}/stand-ins
mkdir -p "${stand}"
env_program=$(command -v env)
stat_program=$(command -v stat)
id_program=$(command -v id)
mv_program=$(command -v mv)
mkdir_program=$(command -v mkdir)
rm_program=$(command -v rm)
date_program=$(command -v date)
sed_program=$(command -v sed)
tail_program=$(command -v tail)
realpath_program=$(command -v realpath)

# Prints the temporary or cache folder the test gives it, as getconf prints
# the account's own, or fails as getconf does when it has none. The cache
# folder is the test's own unless GIVEN_CACHE is set, empty for none.
cat >"${stand}/getconf" <<EOF
#!${BASH}
case "\$1" in
DARWIN_USER_TEMP_DIR) folder=\${GIVEN_TEMPORARY:-} ;;
DARWIN_USER_CACHE_DIR) folder=\${GIVEN_CACHE-${work}/cache/} ;;
*) exit 2 ;;
esac
[ -n "\${folder}" ] || exit 1
printf '%s\n' "\${folder}"
EOF

# The account's uid, or the one the test gives it.
cat >"${stand}/id" <<EOF
#!${BASH}
[ "\$1" = -u ] || exit 2
printf '%s\n' "\${GIVEN_UID:-\$(${id_program} -u)}"
EOF

# A folder's owner and mode, as the Mac's stat prints them, but another
# account's uid for the folder GIVEN_FOREIGN names, however the start
# spells it.
cat >"${stand}/owner" <<EOF
#!${BASH}
read -r uid mode < <(${stat_program} -c '%u %a' "\$1")
if [ -n "\${GIVEN_FOREIGN:-}" ] &&
  [ "\$(${realpath_program} -m "\$1")" = "\$(${realpath_program} -m "\${GIVEN_FOREIGN}")" ]; then
  uid=99999
fi
printf '%s %s\n' "\${uid}" "\${mode}"
EOF

# Says it slept rather than sleeping, and removes the file RELEASE names,
# as the person would while the start waits.
cat >"${stand}/sleep" <<EOF
#!${BASH}
printf '%s\n' "\$*" >>"${work}/slept"
if [ -n "\${RELEASE:-}" ]; then ${rm_program} -f "\${RELEASE}"; fi
EOF

# The host's node: writes down its pid, its words and its environment, and
# prints a line, which has to reach the log.
cat >"${stand}/node" <<EOF
#!${BASH}
printf '%s\n' "\$\$" >"${work}/pid"
printf '%s\n' "\$@" >"${work}/words"
${env_program} -0 >"${work}/environment"
echo "node ran"
EOF
chmod +x "${stand}"/*

logs=${work}/Logs
log=${logs}/host.log
present=${work}/entry
touch "${present}"
# A harness from before the .mjs has only the .ts, which isn't there until
# the test puts it there.
former=${work}/former-entry

# The start as the Mac reads it, with each of its Mac paths led elsewhere.
sed \
  -e "s|/usr/bin/getconf|${stand}/getconf|g" \
  -e "s|/usr/bin/stat -f %z|${stat_program} -c %s|g" \
  -e "s|/usr/bin/stat -f '%u %Lp'|${stand}/owner|g" \
  -e "s|/usr/bin/id|${stand}/id|g" \
  -e "s|/bin/sleep|${stand}/sleep|g" \
  -e "s|/bin/mv|${mv_program}|g" \
  -e "s|/bin/mkdir|${mkdir_program}|g" \
  -e "s|/bin/date|${date_program}|g" \
  -e "s|/usr/bin/sed|${sed_program}|g" \
  -e "s|/usr/bin/tail|${tail_program}|g" \
  -e "s|/usr/bin/env|${env_program}|g" \
  -e "s|/Users/someone/Library/Logs/pi-host-one-attended.log|${log}|g" \
  -e "s|${entry}|${present}|g" \
  -e "s|${former_entry}|${former}|g" \
  -e "s|/nix/store/[a-z0-9]*-pi-host/bin/pi-host|${stand}/node|g" \
  "${start}" >"${work}/start"

grep -q "${stand}/node" "${work}/start" || fail "doesn't become the realm's node named pi-host"
grep -qF "${former}" "${work}/start" || fail "doesn't name the harness's former entry"

# The words the host's node has to be given, running the harness's entry
# given.
words_for() {
  printf '%s\n' \
    --disable-sigusr1 \
    --disable-warning=MODULE_TYPELESS_PACKAGE_JSON \
    --max-old-space-size=8192 \
    "$1" \
    attended
}
expected_words=$(words_for "${present}")

# Fails unless the environment the node was given holds the name with the
# value, saying what it held instead.
expect() {
  local value
  value=$(tr '\0' '\n' <"${work}/environment" | sed -n "s|^$1=||p")
  [[ ${value} == "$2" ]] || fail "under ${name} gave $1 '${value}', not '$2'"
}

# Fails unless the environment the node was given holds the name with a
# value matching the pattern.
expect_like() {
  local value
  value=$(tr '\0' '\n' <"${work}/environment" | sed -n "s|^$1=||p")
  [[ ${value} =~ $2 ]] || fail "under ${name} gave $1 '${value}'"
}

# How long the start slept, or nothing when it didn't.
# The seconds the start slept in all, or nothing when it never slept.
slept() {
  local total=0 seconds
  if [[ -e "${work}/slept" ]]; then
    while read -r seconds; do
      total=$((total + seconds))
    done <"${work}/slept"
    printf '%s\n' "${total}"
  fi
}

# Clears the log, the old one and the record of starts, and the logs'
# folder itself, which the start makes.
fresh() {
  rm -rf "${logs}"
}

# Runs the start under the shell with the variables given and no others, as
# launchd gives a daemon next to none, so nothing the test runs under can
# pass for what the start gives, after clearing what node and sleep wrote
# last time.
run() {
  rm -f "${work}/pid" "${work}/words" "${work}/environment" "${work}/slept"
  "${env_program}" -i "$@" "${shell}" "${work}/start"
}

# Fails unless the start, given a temporary or cache folder, refuses it,
# says so in a log of its own, naming the folder it refused as shown, and
# never runs node.
refused() {
  local what=$1 shown=$2
  shift 2
  fresh
  if run "$@"; then
    fail "under ${name} started in ${what}"
  fi
  grep -qF "temporary or cache folder wasn't found, or isn't its alone: '${shown}'" "${log}" ||
    fail "under ${name} didn't say why it refused ${what}, naming '${shown}'"
  [[ ! -e "${work}/words" ]] || fail "under ${name} ran node in ${what}"
}

for shell in "$@"; do
  name=$(basename "${shell}")
  temporary=${work}/temporary
  mkdir -p "${temporary}"
  chmod 700 "${temporary}"
  mkdir -p "${work}/cache"
  chmod 700 "${work}/cache"
  # A Mac's getconf ends the folder with a slash.
  given=${temporary}/

  # No harness yet: it says so, sleeps ten minutes and fails, so launchd
  # looks again.
  fresh
  mv "${present}" "${present}.away"
  if run GIVEN_TEMPORARY="${given}"; then
    fail "under ${name} started with no harness"
  fi
  mv "${present}.away" "${present}"
  grep -q "the harness has no host here yet" "${log}" ||
    fail "under ${name} didn't say the harness is missing"
  slept=$(slept)
  [[ ${slept} == 600 ]] || fail "under ${name} slept '${slept}', not ten minutes, for the harness"
  [[ ! -e "${work}/words" ]] || fail "under ${name} ran node with no harness"

  # A harness from before the .mjs: node is given its .ts, so a harness
  # rolled back past the .mjs still starts.
  fresh
  mv "${present}" "${present}.away"
  touch "${former}"
  run GIVEN_TEMPORARY="${given}" || fail "under ${name} failed with only the former entry"
  rm "${former}"
  mv "${present}.away" "${present}"
  words=$(<"${work}/words")
  former_words=$(words_for "${former}")
  [[ ${words} == "${former_words}" ]] ||
    fail "under ${name} gave node ${words} with only the former entry"

  # A harness holding both, as every one since the .mjs does: node is given
  # the .mjs, which starts the stripped-source cache before the .ts loads.
  fresh
  touch "${former}"
  run GIVEN_TEMPORARY="${given}" || fail "under ${name} failed with both entries"
  rm "${former}"
  words=$(<"${work}/words")
  [[ ${words} == "${expected_words}" ]] ||
    fail "under ${name} gave node ${words} with both entries"

  # A temporary folder that isn't the account's alone is refused, rather
  # than putting the host's socket where another may reach it.
  refused "no temporary folder" ""
  refused "a temporary folder that isn't there" "${work}/not-there/" \
    GIVEN_TEMPORARY="${work}/not-there/"
  # A file that is the account's with mode 700 passes every other check.
  touch "${work}/plain"
  chmod 700 "${work}/plain"
  refused "a temporary folder that is a file" "${work}/plain" GIVEN_TEMPORARY="${work}/plain"
  ln -sfn "${temporary}" "${work}/link"
  refused "a temporary folder that is a link" "${work}/link/" GIVEN_TEMPORARY="${work}/link/"
  mkdir -p "${work}/open"
  chmod 755 "${work}/open"
  refused "a temporary folder others may read" "${work}/open/" GIVEN_TEMPORARY="${work}/open/"
  refused "another account's temporary folder" "${given}" GIVEN_TEMPORARY="${given}" \
    GIVEN_UID=99999
  # The cache folder, which holds the host's socket, is held to the same.
  refused "no cache folder" "" GIVEN_TEMPORARY="${given}" GIVEN_CACHE=
  refused "a cache folder that isn't there" "${work}/not-there/" GIVEN_TEMPORARY="${given}" \
    GIVEN_CACHE="${work}/not-there/"
  ln -sfn "${work}/cache" "${work}/cache-link"
  refused "a cache folder that is a link" "${work}/cache-link/" GIVEN_TEMPORARY="${given}" \
    GIVEN_CACHE="${work}/cache-link/"
  # Named with two slashes, a link still has one left after the last is cut.
  refused "a cache folder that is a link named with two slashes" "${work}/cache-link//" \
    GIVEN_TEMPORARY="${given}" GIVEN_CACHE="${work}/cache-link//"
  refused "a cache folder others may read" "${work}/open/" GIVEN_TEMPORARY="${given}" \
    GIVEN_CACHE="${work}/open/"
  refused "a cache folder that is a file" "${work}/plain" GIVEN_TEMPORARY="${given}" \
    GIVEN_CACHE="${work}/plain"
  # A link named with a dot after it is still a link, though the last part
  # of its name, the dot, isn't one.
  refused "a cache folder that is a link named with a dot" "${work}/cache-link/." \
    GIVEN_TEMPORARY="${given}" GIVEN_CACHE="${work}/cache-link/."
  refused "a cache folder named through .." "${work}/cache-link/../cache/" \
    GIVEN_TEMPORARY="${given}" GIVEN_CACHE="${work}/cache-link/../cache/"
  # Only the cache folder is another account's, which the uid alone can't
  # tell, since the temporary folder, checked first, would refuse too.
  refused "another account's cache folder" "${work}/cache/" GIVEN_TEMPORARY="${given}" \
    GIVEN_FOREIGN="${work}/cache/"
  # A relative path is read from wherever launchd starts the host, so one
  # is refused even where it names the account's own folder.
  (cd "${work}" && refused "a cache folder named by a relative path" "cache/" \
    GIVEN_TEMPORARY="${given}" GIVEN_CACHE="cache/")

  # Everything in place: the start becomes node in its own place, so the
  # pid launchd signals is node's, and a short log stays where it is.
  fresh
  mkdir -p "${logs}"
  echo "an earlier start" >"${log}"
  rm -f "${work}/pid" "${work}/words" "${work}/environment" "${work}/slept"
  # Each variable that would run code as node starts is given, as
  # launchd's or a machine's own could be, and none may reach node. The
  # loader's are empty, so Linux's loader, which reads them here, loads
  # nothing and says nothing; set, they still have to be cleared. An
  # XDG_RUNTIME_DIR given the same way has to be taken away too.
  "${env_program}" -i NODE_OPTIONS="--require /x.js" NODE_PATH=/x NODE_COMPILE_CACHE=/x \
    LD_PRELOAD= LD_AUDIT= LD_LIBRARY_PATH= OPENSSL_CONF=/x.cnf OPENSSL_MODULES=/x \
    XDG_RUNTIME_DIR=/x GIVEN_TEMPORARY="${given}" "${shell}" "${work}/start" &
  started=$!
  wait "${started}" || fail "under ${name} failed with everything in place"
  pid=$(<"${work}/pid")
  [[ ${pid} == "${started}" ]] || fail "under ${name} ran node as ${pid}, not in its own place, ${started}"
  grep -q "an earlier start" "${log}" || fail "under ${name} moved a short log aside"
  [[ ! -e "${log}.old" ]] || fail "under ${name} kept an old log of a short one"
  [[ ! -e "${work}/slept" ]] || fail "under ${name} waited on a first start"
  words=$(<"${work}/words")
  [[ ${words} == "${expected_words}" ]] || fail "under ${name} gave node ${words}"
  grep -q "node ran" "${log}" || fail "under ${name} didn't send node's output to its log"
  expect TMPDIR "${given}"
  # The socket goes in the cache folder, which macOS doesn't empty of what
  # sits untouched for three days, as it does the temporary folder.
  expect AGENTS_RUNTIME_DIR "${work}/cache/"
  if grep -qz "^XDG_RUNTIME_DIR=" "${work}/environment"; then
    fail "under ${name} passed on XDG_RUNTIME_DIR, which disk-guard reads for a folder of its own"
  fi
  # shellcheck disable=SC2016 # the dollar and backquotes are the value, unexpanded
  expect GREETING 'it'"'"'s $HOME, `here`'
  expect HOME /Users/someone
  expect USER someone
  expect LANG C.UTF-8
  # The account's shell's LC_ALL would outrank the realm's LANG.
  if grep -qz "^LC_ALL=" "${work}/environment"; then
    fail "under ${name} passed on an LC_ALL, which outranks the realm's LANG"
  fi
  expect MYCELIUM_REALM one
  expect PI_HOME_REALM mine
  expect PROXY_ORIGIN https://proxy.example.com/a%40b
  expect PI_HOST_STOP_USEC 150000000
  expect PI_CODEMODE_MAX_WORKERS 16
  expect UV_THREADPOOL_SIZE 16
  expect_like PATH '^/first/bin:.*:/etc/profiles/per-user/someone/bin:.*:/Users/someone/\.local/bin$'
  expect_like PI_PACKAGE_DIR '^/nix/store/'
  expect_like PI_HOST_PROOF '^/nix/store/'
  # The call probe the host's own restart waits out, then the machine's, as
  # the harness reads them: its % single, as only systemd would double it.
  expect_like PI_HOST_RESTART_WAITS_ON '^\[\{"run":\["/etc/profiles/per-user/someone/bin/a-call-is-on"\],"while":"a call is on"\},\{"run":\["/bin/a-meeting-is-near","/Users/someone/100% kept"\],"while":"a meeting is near"\}\]$'
  for loads_code in NODE_OPTIONS NODE_PATH NODE_COMPILE_CACHE LD_PRELOAD LD_AUDIT \
    LD_LIBRARY_PATH OPENSSL_CONF OPENSSL_MODULES; do
    if grep -qz "^${loads_code}=" "${work}/environment"; then
      fail "under ${name} passed on a ${loads_code}"
    fi
  done

  # A log past 10 MB is moved aside whole before the host writes to it.
  fresh
  mkdir -p "${logs}"
  head -c 10485761 /dev/zero >"${log}"
  run GIVEN_TEMPORARY="${given}" || fail "under ${name} failed with a long log"
  old_size=$(stat -c %s "${log}.old")
  [[ ${old_size} == 10485761 ]] || fail "under ${name} didn't move a log past 10 MB aside"
  size=$(stat -c %s "${log}")
  [[ ${size} -lt 10485760 ]] || fail "under ${name} kept writing to a log past 10 MB"

  # Three starts in the last ten minutes: the fourth says so and waits ten
  # minutes first, then starts; starts an hour old don't hold it.
  fresh
  mkdir -p "${logs}"
  now=$(date +%s)
  printf '%s\n' $((now - 300)) $((now - 200)) $((now - 100)) >"${log}.starts"
  run GIVEN_TEMPORARY="${given}" || fail "under ${name} failed after three quick starts"
  slept=$(slept)
  [[ ${slept} == 600 ]] || fail "under ${name} slept '${slept}', not ten minutes, after three quick starts"
  grep -q "started three times in ten minutes" "${log}" ||
    fail "under ${name} didn't say why it waited"
  grep -qF "removing ${log}.starts ends the wait" "${log}" ||
    fail "under ${name} didn't say how to end the wait"
  [[ -e "${work}/words" ]] || fail "under ${name} never started after waiting"
  starts=$(wc -l <"${log}.starts")
  [[ ${starts} == 3 ]] || fail "under ${name} kept ${starts} starts, not 3"
  printf '%s\n' $((now - 3700)) $((now - 3650)) $((now - 3600)) >"${log}.starts"
  run GIVEN_TEMPORARY="${given}" || fail "under ${name} failed after three old starts"
  [[ ! -e "${work}/slept" ]] || fail "under ${name} waited after starts an hour old"
  # Only the oldest of the three counts: one recent start after two old
  # ones isn't three in ten minutes.
  printf '%s\n' $((now - 3600)) $((now - 3500)) $((now - 100)) >"${log}.starts"
  run GIVEN_TEMPORARY="${given}" || fail "under ${name} failed after one recent start"
  [[ ! -e "${work}/slept" ]] || fail "under ${name} waited after one recent start of three"
  # The oldest of the three is the first line, not the middle one.
  printf '%s\n' $((now - 700)) $((now - 100)) $((now - 50)) >"${log}.starts"
  run GIVEN_TEMPORARY="${given}" || fail "under ${name} failed after an old start and two recent"
  [[ ! -e "${work}/slept" ]] || fail "under ${name} counted the middle of three starts as the oldest"
  # Removing the record of starts while the start waits ends its wait.
  printf '%s\n' $((now - 300)) $((now - 200)) $((now - 100)) >"${log}.starts"
  run GIVEN_TEMPORARY="${given}" RELEASE="${log}.starts" ||
    fail "under ${name} failed after its wait was ended"
  slept=$(slept)
  [[ ${slept} == 10 ]] || fail "under ${name} slept '${slept}' after its record of starts was removed"
  [[ -e "${work}/words" ]] || fail "under ${name} never started after its wait was ended"
  # Two quick starts aren't three.
  printf '%s\n' $((now - 200)) $((now - 100)) >"${log}.starts"
  run GIVEN_TEMPORARY="${given}" || fail "under ${name} failed after two quick starts"
  [[ ! -e "${work}/slept" ]] || fail "under ${name} waited after two quick starts"
done
