# shellcheck shell=bash
# Proves try-lines passes the lines landings have given Joel, and prose that
# only looks like pressing (type pi, a second press of Return, hold down,
# the UI), and refuses an arrow, as a landing's line at 1022 named, by
# name, chord or word, or drawn anywhere, a key nothing binds, a key that
# stands behind another wherever it's bound and a sequence nothing binds,
# each read after the ways a line names one (press, and hold, a comma list,
# or, then, brackets, backticks and emphasis), with niri's own keys bound,
# and judges no line (exit 70) from a table or chords it can't read, nor
# (exit 64) when asked without both files. Runs
# against the stand-ins beside it, written the ways the real files may be,
# and against core's own as they stand. Takes try-lines, the stand-ins'
# folder, then the core's QueryKeys.js and binds.nix.
set -o errexit -o nounset -o pipefail

try_lines=$1
stand_ins=$2
core_keys=$3
core_binds=$4

fail() {
  printf 'what-a-landing-says-to-press-is-bound: %s\n' "$1" >&2
  exit 1
}

# Each check runs against these; the core's are set for the last few.
query_keys=${stand_ins}/QueryKeys.js
binds=${stand_ins}/binds.nix

passes() {
  "${try_lines}" "${query_keys}" "${binds}" <<<"$1" ||
    fail "refused a line pressing only bound keys: $1"
}

# Refused (exit 1), saying the words given.
refuses() {
  local said rc=0
  said=$("${try_lines}" "${query_keys}" "${binds}" 2>&1 <<<"$1") || rc=$?
  ((rc == 1)) || fail "gave ${rc}, not 1, for a line it should refuse: $1"
  [[ ${said} == *"$2"* ]] ||
    fail "refused '$1' saying '${said}', not '$2'"
}

# Judges nothing (exit 70) from the files given, saying the words given.
cannot_read() {
  local said rc=0
  said=$("${try_lines}" "$1" "$2" 2>&1 <<<"press Return") || rc=$?
  ((rc == 70)) || fail "gave ${rc}, not 70, reading $1 and $2"
  [[ ${said} == *"$3"* ]] || fail "said '${said}' reading $1 and $2, not '$3'"
}

passes "Open Machine › Power and press Return on Reboot, Log Out or Power Off: it now arms in place; a second Return does it."
passes "press Return: it arms in place."
passes "Nothing to try: the camera reuses its loopback rather than adding another."
passes "Press Super+L to lock, then press gg for the first row and press Space w to close it."
passes "press } for the next paragraph of rows; :reboot in normal mode arms it the same way."
passes "press \`Return\` or \"gg\"."
passes "the gate hit its budget at 10 ms, and the shell hit a limit."
passes "press j, gg or Return to move."
passes "press Return, then Disk opens."
passes "press Return and then press Tab for the next row."
passes "press and hold Return."
passes "Open Machine (press Return) to see it."
passes "it was hit by a retry, and the request hit Lighthouse."
passes "the most pressing bug is gone."
passes "press \`Space w\` to close it."
passes "press Space ? for the keys."
passes "press Space ?."
passes "press \`Space ?\`."
passes "press Space, then w to close it."
passes "press Space then w to close it."
passes "Press Space, then press w to close it."
passes "press Space and then press w to close it."
passes "press **Return** to open it."
passes "press Print for a screenshot."
passes "type pi and press Return."
passes "a second press of Return does it."
passes "press a key to go on."
passes "press :reboot in normal mode."
passes "hold down Super+L."
passes "uploads no longer hit up to three retries."
passes "press Return and right away it arms."
passes "press Return, and the UI arms it."

refuses "Open the launcher's Machine and press the right arrow on Disk to see each folder." "an arrow"
refuses "press Down to reach the next row" "an arrow"
refuses "press the Down key to reach the next row" "asks for: Down"
refuses "press j or Down for the next row" "asks for: Down"
refuses "press → on Disk" "asks for: →"
refuses "press Zq to close it" 'binds no "Zq"'
refuses "press Space z to close it" 'binds no "Space z"'
refuses "press Super+Q to quit" "niri binds no Super+Q"
refuses "press Ctrl+n for the next row" '"Ctrl+n" stands behind Tab'
refuses "hit Zq to close it" 'binds no "Zq"'
refuses "press j, gg or Down to move" "asks for: Down"
refuses "press right on Disk" "asks for: right"
refuses "press j or → for the next row" "asks for: →"
refuses "press Return or Zq" 'binds no "Zq"'
refuses "press Return or Escape" 'binds no "Escape"'
refuses "press Return, then press Down" "asks for: Down"
refuses "press and hold Down" "asks for: Down"
refuses "press and hold down Down" "asks for: Down"
refuses "Hold down Down" "asks for: Down"
refuses "Hold down Super+Q" "niri binds no Super+Q"
refuses "hold down Zq" 'binds no "Zq"'
refuses "hold down Ctrl+n" '"Ctrl+n" stands behind Tab'
refuses "press Space, then press z to close it" 'binds no "Space z"'
refuses "Open Machine (press Down) to see it." "asks for: Down"
refuses "press Super+Left to tile it" "asks for: Super+Left"
refuses "pressing Down moves the row" "asks for: Down"
refuses "tap Zq to close it" 'binds no "Zq"'
refuses "select Disk with →" "an arrow"
refuses "press Space, then z to close it" 'binds no "Space z"'
refuses "press **Zq** to close it" 'binds no "Zq"'
refuses "press Alt+Zq to close it" 'binds no "Alt+Zq"'
refuses "press Return, then Zq" 'binds no "Zq"'
refuses "use the arrows to move" "an arrow"
refuses "press F1 for the keys" '"F1" stands behind Space ?'
refuses "press Zw to close it" 'binds no "Zw"'
refuses $'press Return to open it.\npress Zq to close it.' 'binds no "Zq"'

empty=$(mktemp)
printf '{ act: "open", mode: "line", keys: ["Return"] },\n{ act: "next", mode: "line", keys: ["Tab"], also: 1 },\n' >"${empty}.js"
cannot_read /dev/null "${binds}" "read 0 of the 0 rows"
cannot_read "${empty}.js" "${binds}" "read 1 of the 2 rows"
cannot_read "${query_keys}" "${empty}" "read no chord"
printf '{ act: "odd", mode: "line", keys: ["\\q"] },\n' >"${empty}.odd.js"
cannot_read "${empty}.odd.js" "${binds}" "couldn't parse the rows"
cannot_read "${query_keys}" /nonexistent "read no chord"

# Asked with one file, it judges nothing (exit 64), saying what to give.
asked_rc=0
asked=$("${try_lines}" "${query_keys}" 2>&1 <<<"press Return") || asked_rc=$?
((asked_rc == 64)) || fail "gave ${asked_rc}, not 64, asked with one file"
[[ ${asked} == *"give it QueryKeys.js and binds.nix"* ]] ||
  fail "said '${asked}' asked with one file, not what to give"

# Core's own as they stand: its table reads whole, and a line its keys
# bind passes.
query_keys=${core_keys}
binds=${core_binds}
passes "Press Super+L to lock, then press gg for the first row and press Space Tab for the last place."
refuses "press Zq to close it" 'binds no "Zq"'
