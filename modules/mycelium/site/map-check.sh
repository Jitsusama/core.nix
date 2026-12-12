# shellcheck shell=bash
# mycelium-map-check: whether the map this machine serves reaches every
# cell of its realm, from the map's own drawing, read in headless Chromium
# (tests/live-reach-test.py). The map is laid out by its cells' talk, and
# the whys below are that layout's, the ones the hour counts.
# As text it says how many cells the map reaches and names each it misses;
# with --json it prints what the map said as one line, {"at","by","cells",
# "count","failures":[{"cell","orchestration","owner","why"}],"talk"},
# each why "unreachable" (a cell with no mark, or no name to be found by),
# "unnamed" (a session named only by where it runs), "apart from its
# maker" (no line to the cell the node says made it) or "alone though it
# talks" (drawn talking with no one though the node ties it to a cell
# drawn), and the owner a mesh address. "by" is the layout that judged it,
# "talk", which the text answer says too: this script takes no other for
# an answer, and neither does the test, so a page served from before the
# map was laid out so is a check that broke, said as one, and is never
# counted or kept. "talk" is how many ties the node had said when the map
# answered. "orchestration" is always null, since the map draws none; it
# stays for the readers that ask for it.
# For a cell with no mark the owner is the cell itself; for a session
# named only by where it runs it is the cell that made it, and is left out
# where none did; and it is left out for a cell with no name and for one
# drawn wrongly, which no cell can mend. It exits 0
# when it misses none, 1 when it
# misses some, 69 when the map never read the node and 70 when the check itself broke.
# The browser's own words go to standard error only when the check broke,
# and a name a peer gave is printed as text with its control characters
# made spaces. Its help and failures take the shape every command of ours
# does (docs/commands.md), by hand, since a script has no kit.
#
# A reading takes ten seconds or more on a loaded machine, so as text it
# first says on standard error what the last one found and when, then
# that it's looking again; every answer is kept for the next run, in the
# state folder's mycelium/map-check.json, replaced whole. As JSON it says
# nothing on the way, for the readers that count with it.
#
# The test runs from a copy alone in a folder of the run's own, since
# pytest roots itself at the folder of the file it's given and lists all
# of it first: in the Nix store, a minute's work under load for a
# ten-second check. pytest is handed an empty configuration, so none left
# in a folder above the run's shapes it.
#
# MAP_CHECK_ROOT, the sites' root, defaults to this machine's.
# Given by Nix: @python@, @test@ and @live_page@.

format=text
while [[ ${#} -gt 0 ]]; do
  case ${1} in
    -h | --help)
      cat << 'EOF'
mycelium-map-check  whether the map reaches every cell

  Opens the mycelium map this machine serves in a headless
  browser and asks its drawing which cells it holds no mark
  for, which sessions it can name only by where they run,
  which it draws with no line to the cell that made them,
  and which it draws talking with no one though they talk.

  Each miss names whom to tell: for a cell with no mark,
  the cell; for a session named by where it runs, the cell
  that made it; and nobody for one drawn wrongly.

  It judges the map as a visit gets it, laid out by its
  cells' talk, and its answer says so: "by" in the JSON is
  "talk".

EXAMPLES
  mycelium-map-check          how many cells it reaches
  mycelium-map-check --json   what it misses, as JSON

OPTIONS
  --format text|json   the answer's form; text by default
  --json               the same as --format json

EXIT
  0   the map reaches every cell
  1   the map misses some
  64  asked wrongly
  69  the map never read the mycelium node
  70  the check itself broke
EOF
      exit 0
      ;;
    --json) format=json ;;
    --format=*) format=${1#--format=} ;;
    --format)
      if [[ ${#} -lt 2 ]]; then
        printf '%s\n' "--format needs a value" "  the formats are text and json" \
          "  try  mycelium-map-check --help" >&2
        exit 64
      fi
      format=${2}
      shift
      ;;
    *)
      printf '%s\n' "no option called ${1}" "  it takes --format and --json" \
        "  try  mycelium-map-check --help" >&2
      exit 64
      ;;
  esac
  shift
done
case ${format} in
  text | json) ;;
  *)
    printf '%s\n' "no format called ${format}" "  the formats are text and json" \
      "  try  mycelium-map-check --help" >&2
    exit 64
    ;;
esac

work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
said=${work}/said.json
root=${MAP_CHECK_ROOT:-http://sites.localhost:8484/}
state=${XDG_STATE_HOME:-${HOME:+${HOME}/.local/state}}
kept=${state:+${state}/mycelium/map-check.json}

# What the last reading found, and when: the day too when it wasn't
# today. A kept file that can't be read, or says what no reading does,
# says nothing.
if [[ ${format} == text ]]; then
  if [[ -n ${kept} ]] && last=$(jq -r -f /dev/stdin "${kept}" 2> /dev/null << 'EOF'
select((.cells | type) == "number" and (.count | type) == "number")
| (.at | sub("\\.[0-9]+Z$"; "Z") | fromdateiso8601 | localtime) as $then
| ($then | strftime("%H:%M")) as $time
| (if ($then | strftime("%F")) == (now | localtime | strftime("%F")) then $time
   else "\($time) on \($then | strftime("%d") | ltrimstr("0")) \($then | strftime("%B"))"
   end) as $at
| if .count == 0 then "At \($at) the map reached all \(.cells) cells."
  else "At \($at) the map missed \(.count) of \(.cells) cells." end
EOF
  ) && [[ -n ${last} ]]; then
    printf '%s\n' "${last}" >&2
  fi
  printf '%s\n' "Opening the map in a headless browser to look again." >&2
fi

# From its own folder, so no Python where it was asked from runs, and on a
# copy of the test alone in a folder of its own, so pytest lists only that.
cd "${work}" || exit 70
if ! { mkdir "${work}/test" && cp @test@ "${work}/test/live-reach-test.py" \
  && printf '[pytest]\n' > "${work}/pytest.ini"; }; then
  printf '%s\n' "the check couldn't set its test out" \
    "  in ${work}, the run's own folder" \
    "  try  mycelium-map-check again, and tell the map's owner if it repeats" >&2
  exit 70
fi
MAP_CHECK_ROOT=${root} MAP_CHECK_SAID=${said} \
  PYTHONPATH=@live_page@ PYTHONDONTWRITEBYTECODE=1 \
  @python@ -m pytest -q -p no:cacheprovider -p live_page --import-mode=importlib \
  -c "${work}/pytest.ini" --rootdir="${work}/test" --confcutdir="${work}/test" \
  --basetemp="${work}/pytest" "${work}/test/live-reach-test.py" \
  > "${work}/pytest.log" 2>&1 || true

if [[ ! -s ${said} ]]; then
  if grep -q "the map never read the node" "${work}/pytest.log"; then
    printf '%s\n' "the map never read the mycelium node" \
      "  the page at ${root} drew no live reading in time" \
      "  try  systemctl --user status local-sites, then mycelium machines" >&2
    exit 69
  fi
  # The browser's words are said only when the check broke, to say where.
  cat "${work}/pytest.log" >&2
  printf '%s\n' "the check broke before the map said its reach" \
    "  the browser's words above say where" \
    "  try  mycelium-map-check again, and tell the map's owner if it repeats" >&2
  exit 70
fi
# The check asks for the layout by talk. A page that answers for another,
# or names none, as one served from before the map was laid out so does,
# has not said what was asked, so its count is refused here, where the exit
# is decided, and not by the test alone.
if ! jq -e '.by == "talk"' "${said}" > /dev/null 2>&1; then
  by=$(jq -r '.by // "none it names" | tostring | gsub("[\u0000-\u001f\u007f-\u009f]"; " ")' \
    "${said}" 2> /dev/null) || by="none it could say"
  printf '%s\n' "the map answered for another layout than the check asked for" \
    "  the page at ${root} said its reach laid out by ${by}, not by talk" \
    "  try  systemctl --user restart local-sites, then mycelium-map-check again" >&2
  exit 70
fi
# Kept for the next run to open with, replaced whole so no run reads half
# of it; a run that can't keep it still answers, and says nothing of it.
if [[ -n ${kept} ]]; then
  { mkdir -p "${kept%/*}" && cp "${said}" "${kept}.${$}" && mv -f "${kept}.${$}" "${kept}"; } \
    2> /dev/null || rm -f "${kept}.${$}" 2> /dev/null || true
fi
if [[ ${format} == json ]]; then
  jq -c . "${said}"
else
  jq -r -f /dev/stdin "${said}" << 'EOF'
def plain: tostring | gsub("[\u0000-\u001f\u007f-\u009f]"; " ");
if .count == 0 then "The map, laid out by talk, reaches all \(.cells) cells."
else "The map, laid out by talk, misses \(.count) of \(.cells) cells.",
  (.failures[] | "  \(.cell | plain)  \(.why)"
    + (if .orchestration then "  in \(.orchestration | plain)" else "" end))
end
EOF
fi
count=$(jq .count "${said}")
[[ ${count} == 0 ]]
