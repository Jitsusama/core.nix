# shellcheck shell=bash
# Checks the home's step at a switch, given as a file, $1, with the folder
# of documents it names, $2. Each case runs the step as home-manager runs
# its steps, under `set -eu`, with a step after it, on documents moved into
# a folder of the case's own, where a record can be planted. Over what
# sessions write, here a record that is a folder and so can't be opened,
# the switch goes on, and says in a line of its own how the home stands and
# when it builds again: where a home was built before, that it wasn't built
# and the last one still serves; where none was, that one was built past
# what the builder said. So it does over the sites' folder, here a folder
# standing where a list of the home's goes. On a sound record the switch
# goes on with no such line, the builder's own reaching standard output.
# Over any other failure, here a builder that ends 1 in the real one's
# place, the switch ends at the home's step, and says no such line. The
# builder is the word of the step that ends home.py. Every case runs, so
# one failure names each case that fails.
set -o errexit -o nounset -o pipefail

step=$(< "${1}")
documents=$2
if [[ ${step} != *"${documents}"* ]]; then
  echo "The home's step at a switch doesn't name its documents, ${documents}." >&2
  exit 1
fi
if [[ ! ${step} =~ [^[:space:]\']*home\.py ]]; then
  echo "The home's step at a switch doesn't name its builder, home.py." >&2
  exit 1
fi
builder=${BASH_REMATCH[0]}
again="it builds again when sites.json next changes, and the switch goes on"
failed=0

fail() {
  echo "home-lets-a-switch-go-on: $*" >&2
  failed=1
}

# Runs the step, or the step $2 in its place, in the folder $1 on the
# documents in $1/sites, keeping what it said on standard error in $1/said.
# The step after it writes $1/went-on.
switched() {
  local text=${2:-${step}}
  {
    echo 'set -eu'
    # home-manager's own way of running a step's command, when it isn't a dry run.
    echo 'run() { "$@"; }'
    echo "${text//"${documents}"/"${PWD}/${1}/sites"}"
    echo "echo on > '${PWD}/${1}/went-on'"
  } > "${1}/switch.sh"
  "${BASH}" "${1}/switch.sh" > "${1}/out" 2> "${1}/said" || true
}

# Holds that the switch in $1 went on: the builder said $2, the step said
# "local-sites: $3" and when the home builds again, and the step after ran.
went_on() {
  local said
  said=$(< "${1}/said")
  if [[ ${said} != *"${2}"* ]]; then
    fail "${1}: the builder didn't say \"${2}\"; the step said: ${said}"
  elif ! grep -qxF "local-sites: ${3}; ${again}" "${1}/said"; then
    fail "${1}: the step didn't say \"local-sites: ${3}; ${again}\"; it said: ${said}"
  elif [[ ! -e ${1}/went-on ]]; then
    fail "${1}: the step ended the switch over a record it can't open, after saying: ${said}"
  fi
}

# A home built before stays, and the switch says that it does.
mkdir -p kept/sites/sites.json
echo 'the last home' > kept/sites/index.html
switched kept
went_on kept "can't be opened (Is a directory), so the last build stays" \
  "the home wasn't built, so the last one still serves"
last=$(< kept/sites/index.html)
[[ ${last} == 'the last home' ]] || fail "kept: the last home was written over"

# With no home built yet there is none to keep, so one is built of the rows
# the machine declares, and the switch says that instead.
mkdir -p first/sites/sites.json
switched first
none="and no home is built yet, so this one is built with none of the record's rows"
went_on first "can't be opened (Is a directory), ${none}" \
  "the home was built past what is said above"
[[ -s first/sites/index.html ]] || fail "first: no home was built"

# The sites' folder is the sessions' to write as the record is, so a folder
# standing where a file of the home's own goes is said, the rest is built,
# and the switch goes on.
mkdir -p held/sites/llms.txt
echo '{"sites": []}' > held/sites/sites.json
switched held
went_on held "home: llms.txt in the sites' folder can't be written (Is a directory): passed over" \
  "the home was built past what is said above"
[[ -s held/sites/index.html ]] || fail "held: no home was built"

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

# Any other failure is the machine's own, and a switch is where it is seen.
mkdir -p ends-1/sites
printf 'import sys\n\nsys.exit(1)\n' > ends-1/home.py
switched ends-1 "${step//"${builder}"/"${PWD}/ends-1/home.py"}"
said=$(< ends-1/said)
if [[ -e ends-1/went-on ]]; then
  fail "ends-1: the switch went on past a builder that ended 1, the step saying: ${said}"
elif [[ ${said} == *"the switch goes on"* ]]; then
  fail "ends-1: the step said the switch goes on, and ended it: ${said}"
fi

exit "${failed}"
