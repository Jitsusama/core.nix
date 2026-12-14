# shellcheck shell=bash
# Checks the home's step at a switch, given as a file, $1, with the folder
# of documents it names, $2, and the unit the machine declares to build the
# home, $3. Each case runs the step as home-manager runs its steps, under
# `set -eu`, with a step after it, on documents moved into a folder of the
# case's own, where a record can be planted. Over what sessions write, here
# a record that is a folder and so can't be opened, the switch goes on, and
# says in a line of its own how the home stands and when it builds again:
# where a home was built before, that it wasn't built and the last one
# still serves; where none was, that one was built past what the builder
# said. So it does over the sites' folder, here a folder standing where a
# list of the home's goes, which the builder says stays until what is in
# its way is moved, and a folder the account may not write with no home in
# it, of which the step says that no home is built yet. When it builds
# again is said as the one command that always does, once what the builder
# said is mended: starting the unit the machine declares, by its name. On a
# sound record the switch goes on with no such line, the builder's own
# reaching standard output. Over any other failure the switch ends at the
# home's step, and says no such line: a builder that ends 1 in the real
# one's place, which leaves a mark that it ran, the real builder on rows the
# machine declares wrongly and with no sources to build from, and the real
# builder refused a write by the machine's limits, here a file's greatest
# size, whose own line, naming the file, what the system says and the
# command that builds the home again, by the unit's name as declared, is
# followed by the step's last, that the switch is the one to run again.
# The builder is the word of the step that ends home.py.
# Every case runs, so one failure names each case that fails.
set -o errexit -o nounset -o pipefail

step=$(< "${1}")
documents=$2
unit=$3
if [[ ${step} != *"${documents}"* ]]; then
  echo "The home's step at a switch doesn't name its documents, ${documents}." >&2
  exit 1
fi
if [[ ! ${step} =~ [^[:space:]\']*home\.py ]]; then
  echo "The home's step at a switch doesn't name its builder, home.py." >&2
  exit 1
fi
builder=${BASH_REMATCH[0]}
start="\`systemctl --user start ${unit}\` builds it again"
again="once what the builder said is mended, ${start}, and the switch goes on"
failed=0

fail() {
  echo "home-lets-a-switch-go-on: $*" >&2
  failed=1
}

# Runs the step, or the step $2 in its place, in the folder $1 on the
# documents in $1/sites, keeping what it said on standard error in $1/said.
# The step after it writes $1/went-on. What it says goes by pipes, so a step
# whose files the system bounds can still say its lines.
switched() {
  local text=${2:-${step}}
  {
    echo 'set -eu'
    # home-manager's own way of running a step's command, when it isn't a dry run.
    echo 'run() { "$@"; }'
    echo "${text//"${documents}"/"${PWD}/${1}/sites"}"
    echo "echo on > '${PWD}/${1}/went-on'"
  } > "${1}/switch.sh"
  { "${BASH}" "${1}/switch.sh" | cat > "${1}/out"; } 2>&1 | cat > "${1}/said" || true
}

# Holds that the switch in $1 went on over $4, which the case planted: the
# builder said $2, the step said "local-sites: $3" and when the home builds
# again, and the step after ran.
went_on() {
  local said
  said=$(< "${1}/said")
  if [[ ${said} != *"${2}"* ]]; then
    fail "${1}: the builder didn't say \"${2}\"; the step said: ${said}"
  elif ! grep -qxF "local-sites: ${3}; ${again}" "${1}/said"; then
    fail "${1}: the step didn't say \"local-sites: ${3}; ${again}\"; it said: ${said}"
  elif [[ ! -e ${1}/went-on ]]; then
    fail "${1}: the step ended the switch over ${4}, after saying: ${said}"
  fi
}

# A home built before stays, and the switch says that it does.
mkdir -p kept/sites/sites.json
echo 'the last home' > kept/sites/index.html
switched kept
went_on kept "can't be opened (a folder stands there), so the last build stays" \
  "the home wasn't built, so the last one still serves" "a record that is a folder"
last=$(< kept/sites/index.html)
[[ ${last} == 'the last home' ]] || fail "kept: the last home was written over"

# With no home built yet there is none to keep, so one is built of the rows
# the machine declares, and the switch says that instead.
mkdir -p first/sites/sites.json
switched first
none="and no home is built yet, so this one is built with none of the record's rows"
went_on first "can't be opened (a folder stands there), ${none}" \
  "the home was built past what is said above" "a record that is a folder, with no home yet"
[[ -s first/sites/index.html ]] || fail "first: no home was built"

# The sites' folder is the sessions' to write as the record is, so a folder
# standing where a file of the home's own goes is said, the rest is built,
# and the switch goes on.
mkdir -p held/sites/llms.txt
echo '{"sites": []}' > held/sites/sites.json
switched held
passed="home: llms.txt in the sites' folder can't be written (a folder stands there): passed over"
passed+=$'\n'"home: 1 passed over, and each stays so until what is in its way is moved;"
passed+=" then ${start}."
went_on held "${passed}" "the home was built past what is said above" \
  "a folder where the home's llms.txt goes"
[[ -s held/sites/index.html ]] || fail "held: no home was built"

# A folder the account may not write is the sessions' too. With no home in
# it there is no last one to serve, and the step says so.
mkdir -p unwritable/sites
echo '{"sites": []}' > unwritable/sites/sites.json
chmod a-w unwritable/sites
switched unwritable
chmod u+w unwritable/sites
went_on unwritable "home: the sites' folder isn't this account's to write, so nothing was written" \
  "the home wasn't built, and no home is built yet" "a folder the account may not write"
[[ ! -e unwritable/sites/index.html ]] || fail "unwritable: a home was built"

# A sound record, which is every ordinary switch: the home is built, the
# builder's own line reaches the switch's output, and the step says nothing.
mkdir -p sound/sites
echo '{"sites": []}' > sound/sites/sites.json
switched sound
said=$(< sound/said)
if [[ ! -e sound/went-on ]]; then
  fail "sound: the switch ended at the home's step, which said: ${said}"
elif [[ -n ${said} ]]; then
  fail "sound: the step said on standard error: ${said}"
elif ! grep -q '^home: [0-9]* sites, ' sound/out; then
  fail "sound: the builder's own line didn't reach the switch's output: $(< sound/out)"
fi

# Holds that the switch in $1 ended at the home's step over $2, which is the
# machine's own fault, the step saying $3 and never that the switch goes on.
ended_there() {
  local said
  said=$(< "${1}/said")
  if [[ -e ${1}/went-on ]]; then
    fail "${1}: the switch went on past ${2}, the step saying: ${said}"
  elif [[ ${said} == *"the switch goes on"* ]]; then
    fail "${1}: the step said the switch goes on, and ended it: ${said}"
  elif [[ ${said} != *"${3}"* ]]; then
    fail "${1}: the step didn't say \"${3}\" over ${2}; it said: ${said}"
  fi
}

# Any other failure is the machine's own, and a switch is where it is seen.
# The builder standing in leaves a mark, so one that never ran is no pass.
mkdir -p ends-1/sites
printf 'import sys\nfrom pathlib import Path\n\nPath(__file__).with_name("ran").touch()\n' \
  > ends-1/home.py
echo 'sys.exit(1)' >> ends-1/home.py
switched ends-1 "${step//"${builder}"/"${PWD}/ends-1/home.py"}"
ended_there ends-1 "a builder that ended 1" ""
[[ -e ends-1/ran ]] || fail "ends-1: the builder standing in never ran: $(< ends-1/said)"

# The real builder's own such ends: rows the machine declares that it can't
# list, and no sources to build from.
mkdir -p misdeclared/sites
echo '{"sites": [{"path": "grove/", "name": "The grove", "kind": "tour"}]}' > misdeclared/rows.json
[[ ${step} =~ [^[:space:]\']*local-sites-rows\.json ]] ||
  fail "misdeclared: the step names no rows the machine declares"
switched misdeclared "${step//"${BASH_REMATCH[0]:-none}"/"${PWD}/misdeclared/rows.json"}"
ended_there misdeclared "rows declared wrongly" "the declared rows can't be listed"
mkdir -p sourceless/sites sourceless/home
switched sourceless "${step//" ${builder%/home.py} "/" ${PWD}/sourceless/home "}"
ended_there sourceless "a builder with no sources" "sourceless/home/"

# A fault of the machine's own, met by the real builder: with a file's
# greatest size bounded to nothing, the system refuses the write of the
# home's first file, which is no fault of anything in the folder. The
# builder says so in a line of its own, the last the step says. The bound
# is the step's alone, so the step after it could still leave its mark.
mkdir -p limited/sites
echo '{"sites": []}' > limited/sites/sites.json
switched limited "(ulimit -f 0"$'\n'"${step})"
mends="the machine's to mend (its disk or its limits), not one of the faults the home knows"
mends+=" as the sessions'; once it is mended, ${start}."
refused="home: \"home.css\" in the sites' folder: File too large; ${mends}"
ended_there limited "a write the machine's limits refuse" "${refused}"
# The command the builder names builds the home and no more, so the step
# says after it, last, that the switch itself is to be run again.
half="local-sites: this switch ended at the home's step, half applied; once that is mended,"
half+=" switch again, since the command above only builds the home."
said=$(tail -n 2 limited/said)
[[ ${said} == "${refused}"$'\n'"${half}" ]] ||
  fail "limited: the step's last two lines were: ${said}"

exit "${failed}"
