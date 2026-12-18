# shellcheck shell=bash
# shellcheck disable=SC2310,SC2312 # a command read for what it says gives an empty answer where it fails, which the comparison after it refuses.
# second-copy: gives a sealed copy of the folders an account names to
# another machine of its person's, its keeper, which asks for one over
# ssh, so what lives on this machine alone outlasts its drive. This
# machine dials nothing: sshd lets the keeper's key in pinned to `serve`,
# which answers one ask and never a shell. home.nix says what a machine
# sets and why, second-copy-keep.sh how the keeper goes; this says how an
# ask is answered.
#
#   second-copy serve SETTINGS    answer the keeper's ask, which sshd
#                                 hands on as SSH_ORIGINAL_COMMAND
#   second-copy check SETTINGS    fail where an ask found something
#                                 wrong, or the newest copy is stale
#   second-copy status SETTINGS   what the keeper holds, what the newest
#                                 copy carried and left out, and what a
#                                 restore waits on
#   second-copy restore SETTINGS [PATH] INTO
#                                 ask for all the newest copy holds, or
#                                 for PATH alone out of the newest copy
#                                 holding it, into the new folder INTO
#
# The keeper asks four things, and nothing else is answered:
#
#   owed            its input says what it holds (`have NAME BYTES SHA256`
#                   a line) and the room it has (`room BYTES`). The answer
#                   is a line each: `kept NAME` for every copy this machine
#                   counts there, `owed NAME` where a copy is due, `rest`
#                   where one is due and this is no time for it, `wanted`
#                   where a restore waits. A copy fetched since the last
#                   ask is counted once the keeper says it holds it whole.
#   fetch NAME      the copy `owed` named, as one stream on its output:
#                   tar | zstd | age, so nothing of it, plain or sealed,
#                   is written here.
#   signature NAME  this machine's signature over that copy's name and sum.
#   bring NAME      its input is a kept copy, read for what a restore
#                   here asked for; the answer is `restored`, `next` or
#                   `none`. The copy lies sealed in the state folder
#                   while it is read, and is opened only once its sum is
#                   the one signed here.
#
# A full copy is followed by differentials against it, each holding all
# that moved since that full, so a restore reads the full and the newest
# differential and nothing between. One that names no path reads both
# in one run of the keeper's, which brings the newest first: the
# differential is held sealed in the state folder until its full comes,
# the full is unpacked, and the differential over it, each as tar's
# incremental kind. So a folder renamed since the full is under its new
# name, a file under two names is one file under both, and what was
# removed from a folder since is gone. Two things come back as the full
# held them: a root gone since, which no differential names, and what
# the newest copy left out that its full carried. It costs room for
# both copies, sealed, beside what they unpack to. A restore of one
# path has the keeper bring a whole copy for it, and reads the path out
# of one copy as that copy names it: a file not changed since the full,
# in a folder renamed since, is asked for by the folder's older name,
# and a file under two names by the one tar wrote it under. Either
# reads into a folder of the account's alone. The keeper can't open
# what it holds unless a recipient's key is its own, and can't forge
# one: each copy's name and sum are signed here, and neither the keeper
# nor a restore takes a copy whose signature or sum is wrong. A restore
# of everything whose differential the keeper brought whole and wrong
# reads the full alone and says so, and one whose copy came short, the
# line dropped, waits to be brought it again. What the keeper says it
# holds is set against this machine's own list at every ask, so a copy
# changed or gone there fails `check` here. A machine that lost that
# list, as one installed anew on another drive, counts none of what the
# keeper holds, and those are then the only copies there are: it makes
# none, so the keeper removes none, and `check` fails until the copies
# are restored from or set aside by hand.
#
# A copy is made of roots: what the settings name, and by the plain rule
# what lies at the top of the home. Each is weighed as tar would write
# it, opening no file, and one past a root's bound is not carried whole:
# a file is left out, and a folder is taken apart as far down as the
# settings say, losing only the entries themselves past the bound. A
# copy takes along the list of what it carried and left out, with the
# bytes of each, which `status` says. The keeper is told no name of the
# home: not of those, nor what tar couldn't read, nor a restore's. A
# full is made anew where the roots are chosen otherwise than when the
# last was made (chosen_by).
#
# serve ends 0 when it answered, 1 when something is wrong and 64 when
# asked in words it doesn't take; check ends 1 while something is wrong.
#
# Long because it is one command's script, which its package reads
# whole, and a quarter of its lines say why the lines beside them are so.

shopt -s inherit_errexit

say() { echo "second-copy: $*" >&2; }
setting() { jq -r "$1" "${settings}"; }

# Its help, in the shape every command of ours takes (docs/commands.md),
# answered before anything is read.
case "${1:-}" in
  -h | --help)
    cat <<'EOF'
second-copy  give a sealed copy of this machine's own
             files to the machine that keeps it

  The keeper asks over ssh, and sshd answers with
  `serve`; `systemctl --user cat second-copy` names the
  settings.

USAGE
  second-copy serve SETTINGS
  second-copy check SETTINGS
  second-copy status SETTINGS
  second-copy restore SETTINGS [PATH] INTO

COMMANDS
  serve    answer the keeper's ask, as sshd runs it
  check    fail where an ask found something wrong
  status   what is kept, the roots the newest copy
           carried and left out, and what is waited on
  restore  ask for all the newest copy holds, or for
           PATH alone out of the newest copy holding
           it, into the new folder INTO

EXIT
  0   answered, or nothing is wrong
  1   a kept copy changed, a bound was reached, or the
      newest copy is stale
  64  asked with words it doesn't take
EOF
    exit 0
    ;;
  *) ;;
esac

verb=${1:-}
settings=${2:-}
if [[ -z ${verb} || ! -r ${settings} ]]; then
  say "asked with no verb or no settings file it can read; ask as: second-copy serve|check|status|restore SETTINGS"
  exit 64
fi
shift 2

copy='[A-Za-z0-9._-]+\.tar\.zst\.age'
ask=${SSH_ORIGINAL_COMMAND:-}
if [[ ${verb} == serve ]]; then
  if [[ ! ${ask} =~ ^(owed|(fetch|signature|bring)\ ${copy})$ ]]; then
    say "asked for what it doesn't answer; the keeper asks owed, fetch NAME, signature NAME or bring NAME"
    exit 64
  fi
  # An ask is answered in a unit of its own, under the bounds the settings
  # name, and not in sshd's session, which has none: the person's apps
  # come before a copy.
  mapfile -t bounds < <(setting '.bounds[]')
  if [[ -z ${SECOND_COPY_BOUNDED:-} ]] && ((${#bounds[@]} > 0)); then
    exec systemd-run --user --quiet --collect --pipe --wait --unit="second-copy-serve-$$" \
      --setenv=SECOND_COPY_BOUNDED=1 --setenv=SSH_ORIGINAL_COMMAND="${ask}" \
      "${bounds[@]}" -- "$0" serve "${settings}"
  fi
fi

home=$(setting .home)
state=$(setting .state)
machine=$(setting .machine)
keeper=$(setting .keeper)
kept=${state}/kept.jsonl
pending=${state}/pending
# The differential a restore of everything holds, sealed, for its full.
held=${state}/held.part
mkdir -p "${state}/signatures"
[[ -e ${kept} ]] || : >"${kept}"
work=$(mktemp -d)
watching=
brought=
reading=
# Takes away the folder $1 a restore was reading into, read-only
# folders in it too, which a home can hold and rm can't empty.
cleared() {
  [[ -d $1 ]] || return 0
  find "$1" -type d ! -perm -u+rwx -exec chmod u+rwx {} + 2>/dev/null || true
  rm -rf "$1"
}

# The watcher goes with the run however it ends, and so do its folder,
# the copy a restore had it bring and the folder that restore was
# reading into, which is whole only once it has its name.
cleaned_up() {
  [[ -z ${watching} ]] || kill "${watching}" 2>/dev/null || true
  [[ -z ${brought} ]] || rm -f "${brought}"
  [[ -z ${reading} ]] || cleared "${reading}"
  rm -rf "${work}"
}
trap cleaned_up EXIT
trap 'exit 1' TERM

# Every line of the list of what is kept is in the shape an ask writes,
# before a word of it is answered with or compared: whatever else can
# write the state folder could otherwise have this say its words. jq
# ends 4 only where it read every line and found none out of shape: a
# line it can't read at all, as one whose name is no string, ends it
# otherwise, as a line it names does.
unwritten=0
jq -e --arg copy "^${copy}\\z" 'select((.name | test($copy) | not)
    or (.kind != "full" and .kind != "differential")
    or (.sha256 | test("^[0-9a-f]{64}\\z") | not)
    or (.bytes | type != "number") or (.at | type != "number")
    or ([.rootMost // 0, .rootDepth // 0] | map(type) != ["number", "number"]))' "${kept}" >/dev/null 2>&1 || unwritten=$?
if ((unwritten != 4)); then
  say "${kept} holds a line no ask of this wrote; nothing is answered until it is put right or removed"
  exit 1
fi

# What is wrong, kept where check reads it: `kept` for what the keeper
# holds, cleared by the next ask that finds it right, and `fetch` for a
# copy that couldn't be made, cleared once one is kept. $3 goes to check
# alone: the keeper hears what is said, and a home's paths stay here.
wrong() {
  say "$2"
  echo "$2${3:+ $3}" >"${state}/wrong-$1"
  exit 1
}

# What this run's group has written to the drive, by the kernel's count, or
# nothing where the group keeps none, as in a build's sandbox.
wrote() {
  local group
  group=$(sed -n 's/^0:://p' /proc/self/cgroup 2>/dev/null || true)
  [[ -r /sys/fs/cgroup${group}/io.stat ]] || return 0
  awk '{ for (i = 2; i <= NF; i++) if ($i ~ /^wbytes=/) { sub(/^wbytes=/, "", $i); total += $i } }
    END { print total + 0 }' "/sys/fs/cgroup${group}/io.stat"
}

# Stops the run once it has written past its bound, since a copy is meant
# to write nothing here. It looks each ten seconds, as the kernel's count
# has no way to wake a reader.
watch_writes() {
  local most written
  most=$(setting .writesMost)
  while sleep 10; do
    written=$(wrote)
    if [[ -n ${written} ]] && ((written > most)); then
      say "stopped: this run has written ${written} bytes to the drive, past its bound of ${most}"
      kill -TERM $$
    fi
  done
}

# Says why this is no time for a copy, and ends 1 where it is one: a
# command that says to stand down, one that must hold and doesn't, or
# more copies begun in a day than the settings allow, since each reads
# every root whoever asks.
resting() {
  local line begun
  local -a command
  while read -r line; do
    mapfile -t command < <(jq -r '.[]' <<<"${line}")
    if "${command[@]}" >/dev/null 2>&1; then
      echo "'${command[*]}' says this is no time for a copy"
      return 0
    fi
  done < <(setting '.standDownWhile[] | @json')
  while read -r line; do
    mapfile -t command < <(jq -r '.[]' <<<"${line}")
    if ! "${command[@]}" >/dev/null 2>&1; then
      echo "'${command[*]}' says a copy waits"
      return 0
    fi
  done < <(setting '.startOnlyWhile[] | @json')
  begun=$(awk -v since="$(($(date +%s) - 86400))" '$1 > since' "${state}/begun" 2>/dev/null | wc -l)
  if ((begun >= $(setting .fetchesMost))); then
    echo "${begun} copies were begun in the last day, the most the settings allow"
    return 0
  fi
  return 1
}

# What tar would write for a root, read without opening a file: tar reads
# no contents for an archive that is /dev/null. In blocks of 512 bytes
# and less the two that close every archive, so it is what the root adds
# to a copy, and what the patterns leave out whole measures nothing. The
# name is taken as it is spelled, a backslash in it being no escape.
# Each name of a file linked twice is weighed as a file of its own, the
# most tar writes for it, so the entries of a folder sum to the folder.
# Where tar fails and weighs nothing, as on a folder it can't open or
# one gone since it was listed, this says nothing and ends nothing: the
# root is carried unweighed, and the copy's own tar fails on it. So it
# is where tar's total can't be read, which tar is asked to say in the
# words this reads whatever language the account speaks.
measured() {
  local said ended=0 written
  said=$(LC_MESSAGES=C tar --create --file=/dev/null --totals --blocking-factor=1 --no-unquote --anchored \
    --hard-dereference --exclude-from="${work}/without" --directory="${home}" -- "$1" 2>&1) || ended=$?
  written=$(sed -n 's/^Total bytes written: \([0-9]*\).*/\1/p' <<<"${said}")
  [[ -z ${written} ]] || ((ended > 1 && written <= 1024)) || echo "$((written - 1024))"
}

# One root and its bytes, as the lists of what a copy carried and left
# out keep it, for status and a refusal to say on a terminal: a name
# holding a tab, the end of a line or another mark that is no letter is
# listed with a ? for each, and the copy itself takes the name as it is.
weighed() { printf '%s\t%s\n' "$1" "${2//[[:cntrl:]]/?}"; }

# Such a list as it is said, a root a line, the largest first and the
# first $2 of them where it is given. Each line is this shell's own: a
# child's reaches the journal once the child is gone, which then can't
# name its unit, and the unit's reader sees a heading with nothing under.
named() {
  local bytes root
  while IFS=$'\t' read -r bytes root; do
    echo "  ${root} (${bytes} bytes)"
  done < <(sort -t $'\t' -k 1,1nr "$1" | head -n "${2:--0}")
}

# The bytes of such a list on its input, summed.
summed() { awk -F '\t' '{ total += $1 } END { printf "%d\n", total }'; }

# The list of what a copy carries as it is said: the top of a home can
# hold more than a reader wants a line each of, so the 40 largest roots
# are named and the rest counted and summed.
carried() {
  local roots most=40
  roots=$(wc -l <"$1")
  named "$1" "${most}"
  if ((roots > most)); then
    echo "  and $((roots - most)) smaller, of $(sort -t $'\t' -k 1,1nr "$1" | tail -n "+$((most + 1))" | summed) bytes between them"
  fi
}

# Leaves the path $1 out of the copy, with its bytes $2: listed where
# status reads it, and named, as it is spelled and from the home down,
# where the copy's tar passes it by.
left_out() {
  weighed "$2" "$1" >>"${work}/left-out"
  printf '%s\0' "$1" >>"${work}/past"
}

# Takes the folder $1 apart, which is past a root's bound and whose
# entries are $2 folders below their root: each entry itself past the
# bound is left out, a folder among them taken apart in its turn while
# it is no further down than the settings say, and the bytes left out
# are added to ${left}. A file is weighed by its length first, so that
# only a folder, or a file near the bound, costs a tar of its own.
apart() {
  local folder=$1 down=$2 kind size entry bytes
  while IFS=/ read -r -d '' kind size entry; do
    [[ ${kind} == d ]] || ((size + 65536 > root_most)) || continue
    bytes=$(measured "${folder}/${entry}")
    ((bytes > root_most)) || continue
    if [[ ${kind} == d ]] && ((down < root_depth)); then
      apart "${folder}/${entry}" "$((down + 1))"
    else
      left_out "${folder}/${entry}" "${bytes}"
      left=$((left + bytes))
    fi
  # What find says of an entry gone as it looked names the home, and the
  # keeper reads all that is said here.
  done < <(find "${home}/${folder}" -mindepth 1 -maxdepth 1 -printf '%y/%s/%f\0' 2>/dev/null)
}

# Weighs the root $1, from the home down, and lists it as carried or
# left out. One past a root's bound is left out where it is a file, or
# where the settings take no folder apart; a folder is otherwise taken
# apart, and stays one root less what was left out of it. Tar is never
# handed an entry of it by name: a file so named is in a differential
# only where it changed since the full, and one that came to its place
# unchanged, in a folder moved there, would be in neither copy.
weigh() {
  local root=$1 bytes left=0
  bytes=$(measured "${root}")
  # Nothing of it would be written: the patterns leave it out whole.
  [[ ${bytes} != 0 ]] || return 0
  [[ -n ${bytes} ]] || unweighed=$((unweighed + 1))
  if ((bytes > root_most)); then
    if ((root_depth == 0)) || [[ ! -d ${home}/${root} || -L ${home}/${root} ]]; then
      left_out "${root}" "${bytes}"
      return 0
    fi
    apart "${root}" 1
  fi
  printf '%s\0' "${root}" >>"${work}/roots"
  weighed "$((bytes - left))" "${root}" >>"${work}/carried"
  total=$((total + bytes - left))
}

# The roots a copy holds, NUL-ended in ${work}/roots, what is left out
# from within them, NUL-ended in ${work}/past, and their size in
# ${work}/total. ${work}/carried lists each root with the bytes of it
# that are carried and ${work}/left-out what is left out, which the copy
# takes along once it is made and status reads once it is counted. The
# keeper, which may be unable to read the copy, is told how much was
# left out and no name. A root is named without a slash at its end,
# since what is left out within it is named from the root down as tar
# names it, and a name with two slashes in it leaves nothing out.
gather() {
  local root entry total=0 unweighed=0 root_most root_depth
  local -a candidates
  root_most=$(setting .rootMost)
  root_depth=$(setting .rootDepth)
  setting '.without[]' >"${work}/without"
  mapfile -t candidates < <(setting '.roots[]')
  if [[ $(setting .plain) == true ]]; then
    for entry in "${home}"/*; do
      [[ -e ${entry} && ! -L ${entry} ]] || continue
      jq -e --arg name "${entry##*/}" '.leaveOut | index($name)' "${settings}" >/dev/null && continue
      candidates+=("${entry##*/}")
    done
  fi
  : >"${work}/roots"
  : >"${work}/past"
  : >"${work}/carried"
  : >"${work}/left-out"
  for root in "${candidates[@]}"; do
    root=${root%"${root##*[!/]}"}
    [[ -n ${root} && -e ${home}/${root} ]] || continue
    weigh "${root}"
  done
  if ((unweighed > 0)); then
    say "${unweighed} roots couldn't be weighed, so they are carried with no bound held to them"
  fi
  if [[ -s ${work}/left-out ]]; then
    say "left out $(wc -l <"${work}/left-out") entries past a root's bound of ${root_most}, $(summed <"${work}/left-out") bytes in all, which status on ${machine} names once ${keeper} holds the copy"
  fi
  echo "${total}" >"${work}/total"
}

# The line a signature is made over: the copy's name and its sum.
signed_line() { printf 'second-copy %s %s\n' "$1" "$2"; }

# The agent holding the signing key, a name in the account's runtime
# folder where the settings give no path.
agent() {
  local named
  named=$(setting '.sign.agent // empty')
  [[ -z ${named} || ${named} == /* ]] || named=${XDG_RUNTIME_DIR:-}/${named}
  echo "${named:-${SSH_AUTH_SOCK:-}}"
}

# A word of the copy owed and not yet counted, or nothing where none is.
of_pending() { [[ ! -s ${pending}.json ]] || jq -r "$1 // empty" "${pending}.json"; }
forget_pending() {
  rm -f "${pending}.json" "${pending}.sig" "${pending}.snar" "${pending}.carried" "${pending}.left-out"
}

# The copy fetched since the last ask is counted once the keeper says it
# holds it as it was sent, and only then does anything older stop being
# counted: after a full everything else, after a differential the ones
# before it. One the keeper doesn't hold whole is forgotten, and the
# next is made anew.
count_pending() {
  local name kind old keep='select(.kind == "full")'
  name=$(of_pending .name)
  [[ -n ${name} ]] || return 0
  if [[ -z $(of_pending .sha256) ]] ||
    ! grep -qxF "have ${name} $(of_pending .bytes) $(of_pending .sha256)" "${work}/holds"; then
    forget_pending
    return 0
  fi
  kind=$(of_pending .kind)
  [[ ${kind} != full ]] || keep=empty
  jq -c "${keep}" "${kept}" >"${work}/kept"
  jq -c . "${pending}.json" >>"${work}/kept"
  while read -r old; do
    grep -qF "\"${old}\"" "${work}/kept" || rm -f "${state}/signatures/${old}.sig"
  done < <(jq -r .name "${kept}")
  [[ ! -e ${pending}.sig ]] || mv "${pending}.sig" "${state}/signatures/${name}.sig"
  # What status says of the newest copy is this one's from here on, laid
  # before the copy is listed, so a run stopped between the two lays
  # them again. A copy an older second-copy made took no lists along,
  # and the list that one laid as it gathered stays this copy's.
  [[ ! -e ${pending}.carried ]] || mv "${pending}.carried" "${state}/carried"
  [[ ! -e ${pending}.left-out ]] || mv "${pending}.left-out" "${state}/left-out"
  cp "${work}/kept" "${kept}.new"
  mv "${kept}.new" "${kept}"
  # A full's list is laid once the full is listed, never before: a run
  # stopped between the two lays it at the next ask, and one stopped the
  # other way round, its copy then gone from the keeper, would build
  # differentials on the older full with the newer one's list.
  [[ ${kind} != full || ! -e ${pending}.snar ]] || mv "${pending}.snar" "${state}/full.snar"
  forget_pending
  rm -f "${state}/wrong-fetch"
  say "${keeper} holds ${name}, a ${kind} copy, as it was sent"
}

# Each copy counted is still there as it was sent, by what the keeper
# says of it: its size as it lies each hour, and its sum read anew
# before a copy is fetched.
check_kept() {
  local name bytes sha held
  while read -r name bytes sha; do
    grep -qxF "have ${name} ${bytes} ${sha}" "${work}/holds" && continue
    held=$(grep -F "have ${name} " "${work}/holds" | head -n 1 || true)
    wrong kept "${name} on ${keeper} is no longer as it was sent (${bytes} bytes, sum ${sha}; it says '${held:-nothing of it}'): something there changed or removed it"
  done < <(jq -r '[.name, .bytes, .sha256] | @tsv' "${kept}" | tr '\t' ' ')
  rm -f "${state}/wrong-kept"
}

# Stops where the keeper holds copies and this machine counts none: its
# list was lost, and a copy made now would have the keeper remove the
# only ones that hold what was here before.
check_lost() {
  local held
  held=$(grep -c '^have ' "${work}/holds" || true)
  if [[ ! -s ${kept} ]] && ((held > 0)); then
    wrong lost "${keeper} holds ${held} copies and this machine counts none of them: its list was lost, as on a machine installed anew, and those are the only copies of what was here before. Nothing is made, so nothing there is removed, until they are restored from or set aside there by hand"
  fi
  rm -f "${state}/wrong-lost"
}

# What chooses a copy's roots and what is left out of them, as one sum:
# the settings that say so and the way this program reads them, counted
# up by any change that has the same settings carry other files. A
# differential holds a file only where tar finds it changed since the
# full, or in a folder new since, so a file the settings newly bring
# in, as one a pattern no longer leaves out or the files of a folder
# newly taken apart, would be in neither copy while status said its
# root was carried. A full made under another sum, or before a copy
# kept one, is so replaced by a new full.
chosen_by() {
  jq -cS '{way: 1, roots, plain, leaveOut, without, rootMost, rootDepth}' "${settings}" |
    sha256sum | cut -d' ' -f1
}

owed() {
  local now newest_at full_name full_at kind name why chosen
  # What the keeper says it holds, no more of it than a list is long, and
  # every line in the shape it writes before one is compared.
  head -c 65536 >"${work}/holds"
  if grep -Evq "^(have ${copy} [0-9]+ [0-9a-f]{64}|room [0-9]+)$" "${work}/holds"; then
    say "${keeper} said what it holds in a line that isn't one of its; nothing is answered"
    exit 64
  fi
  count_pending
  check_lost
  check_kept
  now=$(date +%s)
  echo "${now}" >"${state}/asked"
  jq -r '"kept " + .name' "${kept}"
  [[ ! -s ${state}/wanted.json ]] || echo wanted
  newest_at=$(jq -s 'map(.at) | max // 0' "${kept}")
  if ((now - newest_at < $(setting .everyHours) * 3600)); then
    return 0
  fi
  if why=$(resting); then
    say "a copy is owed and waits: ${why}"
    echo rest
    return 0
  fi
  full_name=$(jq -rs 'map(select(.kind == "full")) | last | .name // empty' "${kept}")
  full_at=$(jq -s 'map(select(.kind == "full")) | last | .at // 0' "${kept}")
  chosen=$(chosen_by)
  kind=differential
  if [[ -z ${full_name} || ! -e ${state}/full.snar ]] ||
    ((now - full_at > $(setting .fullEveryDays) * 86400)); then
    kind=full
  elif [[ $(jq -rs 'map(select(.kind == "full")) | last | .chosen // empty' "${kept}") != "${chosen}" ]]; then
    say "the roots are chosen otherwise than when ${full_name} was made, so a full copy is made anew"
    kind=full
  fi
  name=${machine}-$(date -u -d "@${now}" +%Y%m%dT%H%M%SZ)
  if [[ ${kind} == full ]]; then
    name=${name}-full.tar.zst.age
  else
    local full_stamp=${full_name%-full.tar.zst.age}
    name=${name}-on-${full_stamp##*-}.tar.zst.age
  fi
  # With what chose its roots, and the bound and the depth they were
  # weighed by, which status words what it left out with.
  jq -cn --arg name "${name}" --arg kind "${kind}" --argjson at "${now}" --arg chosen "${chosen}" \
    --argjson room "$(sed -n 's/^room //p' "${work}/holds" | head -n 1 | grep . || echo 0)" \
    --argjson most "$(setting .rootMost)" --argjson depth "$(setting .rootDepth)" \
    '{name: $name, kind: $kind, at: $at, room: $room, chosen: $chosen, rootMost: $most, rootDepth: $depth}' \
    >"${pending}.json"
  echo "owed ${name}"
}

# What tar couldn't read, of all it said in $1: the first three lines
# that say so, since a live home has tar warn of files that changed
# under it, and close on a line that names nothing. Its last three
# lines where none says so in words this knows.
unread() {
  local lines
  lines=$(grep -F ': Cannot ' "$1" || true)
  [[ -n ${lines} ]] || lines=$(tail -n 3 "$1")
  head -n 3 <<<"${lines}" | tr '\n' ' '
}

# Writes the copy owed to the output, sealed, and keeps its sum, its size
# and its signature for the asks that follow. The keeper reads the sum
# for itself and takes the copy only where the signature is over it.
fetch() {
  local name=$1 list=${work}/list.snar rate recipient total room sha bytes key written passed said
  local -a seal=(age --encrypt) pace=(cat) past=() ended
  if [[ $(of_pending .name) != "${name}" || -n $(of_pending .sha256) ]]; then
    say "${name} is not the copy owed; ask owed again"
    exit 1
  fi
  # The roots are gathered now by the settings as they are now, and the
  # copy was owed, as a full or on one, by the settings as they were.
  if [[ $(of_pending .chosen) != "$(chosen_by)" ]]; then
    forget_pending
    say "the roots are chosen otherwise than when ${name} was owed; ask owed again"
    exit 1
  fi
  date +%s >>"${state}/begun"
  tail -n 64 "${state}/begun" >"${work}/begun"
  cp "${work}/begun" "${state}/begun"
  # Without the lock's descriptor, or its wait would hold the lock on
  # past the run, and without the output, which is the copy's.
  watch_writes 9>&- >/dev/null &
  watching=$!
  gather
  total=$(<"${work}/total")
  if ((total > $(setting .fullMost))); then
    forget_pending
    wrong fetch "the roots hold ${total} bytes, past a full copy's bound of $(setting .fullMost), so nothing is sent and no copy is made until they fit: raise fullMost, with the keeper's room for it, or say what need not be copied in leaveOut or without. second-copy check on ${machine} names the roots." \
      "The roots, the largest first:$(carried "${work}/carried" | sed 's/^ //' | paste -sd, -)"
  fi
  room=$(of_pending .room)
  if ((total > room)); then
    forget_pending
    wrong fetch "${keeper} has room for ${room} bytes and this copy may take ${total}; nothing sent"
  fi
  # A copy of the full's list, so each differential holds all that moved
  # since the full, and the full's own list stays as the full left it.
  [[ $(of_pending .kind) == full ]] || cp "${state}/full.snar" "${list}"
  while read -r recipient; do
    seal+=(--recipient "${recipient}")
  done < <(setting '.recipients[]')
  rate=$(setting '.rate // empty')
  [[ -z ${rate} ]] || pace=(pv --quiet --rate-limit "${rate}")
  while IFS= read -r -d '' passed; do
    past+=("--exclude=${passed}")
  done <"${work}/past"
  mkfifo "${work}/summed" "${work}/counted"
  sha256sum <"${work}/summed" >"${work}/sum.out" &
  local summing=$!
  wc -c <"${work}/counted" >"${work}/count.out" &
  local counting=$!
  set +e
  # Leaving out is by pattern from a root's own name down, which tar does
  # unasked for what it leaves out; asking for patterns outright would make
  # one of every root's name too, and tar then lists no folder it saw.
  # What is past a root's bound within a root is left out by its name as
  # it is spelled, no mark in it a pattern's, and whatever lies under it:
  # a word each, since tar reads a file of them by the line, which a
  # name can hold the end of.
  tar --create --file=- --listed-incremental="${list}" --anchored \
    --exclude-from="${work}/without" --no-wildcards "${past[@]}" --directory="${home}" \
    --null --files-from="${work}/roots" 2>"${work}/tar.err" |
    zstd -3 -T1 -q |
    "${seal[@]}" |
    "${pace[@]}" |
    tee "${work}/summed" "${work}/counted"
  ended=("${PIPESTATUS[@]}")
  set -e
  wait "${summing}" "${counting}"
  # tar ends 1 where a file changed while it was read, which a live home
  # always has; the copy holds the file as it was read.
  if ((ended[0] > 1)) || [[ ${ended[*]:1} != "0 0 0 0" ]]; then
    forget_pending
    said="the copy's stream failed (tar, zstd, age, pace, tee ended ${ended[*]}), so no copy is made"
    # What tar says names paths of the home, so it is kept for check,
    # where tar failed with the rest of the stream whole, and not said.
    [[ ${ended[*]} != "2 0 0 0 0" ]] ||
      wrong fetch "${said}; second-copy check on ${machine} says what tar couldn't read" \
        "tar said: $(unread "${work}/tar.err")"
    say "${said}"
    exit 1
  fi
  sha=$(cut -d' ' -f1 "${work}/sum.out")
  bytes=$(tr -d ' ' <"${work}/count.out")
  key=$(setting .sign.key)
  if ! signed_line "${name}" "${sha}" |
    SSH_AUTH_SOCK=$(agent) ssh-keygen -q -Y sign -f "${key}" -n second-copy >"${pending}.sig"; then
    forget_pending
    wrong fetch "${name} couldn't be signed with ${key}, so ${keeper} keeps none of it"
  fi
  [[ $(of_pending .kind) != full ]] || cp "${list}" "${pending}.snar"
  cp "${work}/carried" "${pending}.carried"
  cp "${work}/left-out" "${pending}.left-out"
  jq -c --arg sha "${sha}" --argjson bytes "${bytes}" '. + {sha256: $sha, bytes: $bytes} | del(.room)' \
    "${pending}.json" >"${work}/pending"
  cp "${work}/pending" "${pending}.json"
  written=$(wrote)
  say "sent ${name}: a $(of_pending .kind) copy of ${bytes} bytes; this run wrote ${written:-an uncounted number of} bytes to this drive"
}

signature() {
  local name=$1
  if [[ $(of_pending .name) == "${name}" && -s ${pending}.sig ]]; then
    cat "${pending}.sig"
  elif [[ -s ${state}/signatures/${name}.sig ]]; then
    cat "${state}/signatures/${name}.sig"
  else
    say "no signature of ${name} is kept here"
    exit 1
  fi
}

# What a restore came to, where status reads it, and the ask is over:
# nothing waits, and no differential is held for a full. The keeper
# hears $2, which names no path of the home.
restored() {
  jq -cn --arg said "$1" --argjson at "$(date +%s)" '{said: $said, at: $at}' >"${state}/restored.json"
  rm -f "${state}/wanted.json" "${held}"
  say "$2"
}

# Unpacks the sealed copy in the file $1 into the folder $2: the path $3
# alone where one is given, and otherwise all of it, as tar's
# incremental kind, which a full is unpacked as and a differential over
# its full, each thing with the rights it had, whatever this run's mask
# would take from them. Tar is told to unquote nothing before it is
# told the folder, whose name it would otherwise read a backslash in as
# an escape.
unpacked() {
  local identity
  local -a open=(age --decrypt) what=(--preserve-permissions --listed-incremental=/dev/null)
  [[ $# -lt 3 ]] || what=(-- "$3")
  while read -r identity; do
    if [[ -r ${identity} ]]; then
      open+=(--identity "${identity}")
    fi
  done < <(setting '.identities[]')
  : >"${work}/age.err"
  : >"${work}/tar.err"
  "${open[@]}" <"$1" 2>"${work}/age.err" | zstd -dc 2>/dev/null |
    tar --extract --file=- --no-unquote --directory="$2" "${what[@]}" 2>"${work}/tar.err"
}

# Makes anew the folder a restore reads into until it is whole, $1 with
# .part after it, the account's alone: what is read into it lay under a
# home no other account reads, and a restore may be asked into a folder
# every account does.
begun() {
  local above=${1%/*}
  cleared "$1.part"
  mkdir -p "${above:-/}"
  mkdir -m 700 "$1.part"
  reading=$1.part
}

# Counts the copy $1 as tried for the restore that waits, and found
# wanting: not what this machine sent, or not holding what was asked.
tried() {
  jq -c --arg name "$1" '.tried += [$name] | .tried |= unique' "${state}/wanted.json" >"${work}/wanted"
  cp "${work}/wanted" "${state}/wanted.json"
}

# Says why a copy is not read for a restore, and keeps it for the
# restore's own word of how it ended, which status reads. It names no
# path of the home, since the keeper hears it.
refused() {
  say "$1"
  echo "$1" >"${work}/refused"
}

# The sum the kept copy $1 was sent with, answered only where this
# machine counts that copy and its own signature is good over the sum;
# where not, why is said and nothing answered.
signed_sum() {
  local name=$1 sha
  sha=$(jq -rs --arg name "${name}" 'map(select(.name == $name)) | last | .sha256 // empty' "${kept}")
  echo "second-copy $(setting .sign.signer)" >"${work}/signers"
  if [[ -z ${sha} ]]; then
    refused "${name} is no copy this machine counts on ${keeper}; nothing of it is unpacked"
  elif ! signed_line "${name}" "${sha}" | ssh-keygen -q -Y verify -f "${work}/signers" \
    -I second-copy -n second-copy -s "${state}/signatures/${name}.sig" >&2; then
    refused "${name} carries no good signature of ${machine}'s over its sum ${sha}; nothing of it is unpacked"
  else
    echo "${sha}"
  fi
}

# Ends 0 where the file $1 is there and sums to $2.
as_sent() { [[ -s $1 && $(sha256sum <"$1" | cut -d' ' -f1) == "$2" ]]; }

# Lays the kept copy $1, which is on the input, sealed in the file $2, a
# byte past its counted length at most, and ends 0 where what was laid
# sums to $3, the sum signed here. What doesn't is removed unopened,
# and it ends 2 where less came than the copy is long, as where the
# line dropped, which says nothing of the copy the keeper holds, and 1
# where a copy came whole and is another.
laid() {
  local name=$1 file=$2 bytes came
  bytes=$(jq -rs --arg name "${name}" 'map(select(.name == $name)) | last | .bytes // 0' "${kept}")
  rm -f "${file}"
  if head -c "$((bytes + 1))" >"${file}" && as_sent "${file}" "$3"; then
    return 0
  fi
  came=$(wc -c <"${file}")
  rm -f "${file}"
  if ((came < bytes)); then
    refused "${name} came short as ${keeper} brought it, ${came} bytes of ${bytes}; nothing of it is opened"
    return 2
  fi
  refused "${name} as ${keeper} brought it is not as it was sent; nothing of it is opened"
  return 1
}

# Whatever of a copy brought is unread is read off, so the keeper's end
# closes on an answer and not on a broken stream.
read_off() { cat >/dev/null || true; }

# Ends 0 where the differential $1 is held here, for its full, as it
# was sent: its sum is read anew before it is opened, since it has lain
# in the state folder since the ask that brought it.
held_as_sent() {
  local sha
  sha=$(signed_sum "$1")
  [[ -n ${sha} ]] && as_sent "${held}" "${sha}"
}

# Reads all the newest copy holds, for a restore that named no path,
# into the folder $2: out of the full this machine counts, and the
# differential it counts on that full over it. $1 is the kept copy on
# the input, and the keeper brings the newest first, so the
# differential comes before its full: it is held sealed in the state
# folder, and the answer is `next`, as it is to a copy that is neither.
# The full is unpacked when it comes, and the differential held over
# it, each folder the full left read-only made the account's to write
# first, so it takes what moved in it: the differential holds every
# folder and sets each as it was again.
#
# What is wrong with a copy and what only went wrong with the line are
# told apart. A differential the keeper brought whole that is not the
# one sent is counted as tried, and the full is then read alone, which
# the restore says: what the full holds is worth more than nothing. One
# that came short, or changed as it lay, is not opened and not counted:
# the full that follows it is passed by, and the restore waits for both
# to be brought again, as it does where the full came short. A full
# that came whole and isn't the one sent or doesn't open, or a
# differential that is as it was sent and doesn't open over it, ends
# the restore with nothing read, since no other copy holds the rest.
for_everything() {
  local name=$1 into=$2 full stamp over='' sha came=0 alone='' got=''
  full=$(jq -rs 'map(select(.kind == "full")) | last | .name // empty' "${kept}")
  stamp=${full%-full.tar.zst.age}
  [[ -z ${full} ]] ||
    over=$(jq -rs --arg on "-on-${stamp##*-}.tar.zst.age" \
      'map(select(.kind == "differential" and (.name | endswith($on)))) | last | .name // empty' "${kept}")
  if [[ ${name} != "${full}" ]]; then
    if [[ ${name} == "${over}" ]]; then
      sha=$(signed_sum "${name}")
      if [[ -z ${sha} ]]; then
        came=1
      else
        laid "${name}" "${held}" "${sha}" || came=$?
      fi
      ((came != 1)) || tried "${name}"
    fi
    read_off
    echo next
    return 0
  fi
  if [[ -n ${over} ]] && ! held_as_sent "${over}"; then
    rm -f "${held}"
    if [[ $(jq -r --arg over "${over}" '.tried | index($over) != null' "${state}/wanted.json") != true ]]; then
      say "${over}, the differential on ${name}, is not held here as it was sent, so the restore waits for both to be brought again"
      read_off
      echo next
      return 0
    fi
    alone=1
  fi
  begun "${into}"
  sha=$(signed_sum "${name}")
  [[ -z ${sha} ]] || laid "${name}" "${brought}" "${sha}" || came=$?
  if [[ -z ${sha} ]] || ((came != 0)); then
    :
  elif ! unpacked "${brought}" "${into}.part"; then
    refused "${name} doesn't open"
  elif [[ -z ${over} ]]; then
    got="all of ${name} into ${into}"
  elif [[ -n ${alone} ]]; then
    say "${over} was not brought as it was sent, so ${name} is read alone"
    got="all of ${name} into ${into}, and nothing that moved since it was made: ${over}, the differential on it, was not brought as it was sent"
  elif ! find "${into}.part" -type d ! -perm -u+w -exec chmod u+w {} + ||
    ! unpacked "${held}" "${into}.part"; then
    refused "${over} doesn't open over ${name}"
  else
    got="all of ${name}, and ${over} over it, into ${into}"
  fi
  if [[ -n ${got} && -e ${into} ]]; then
    refused "the folder the restore reads into is there now, so nothing is read over it"
    got=''
  fi
  if [[ -n ${got} ]]; then
    mv "${into}.part" "${into}"
    reading=
    rm -f "${brought}"
    restored "read ${got}" "read all the restore asked for out of ${name}"
    echo restored
    return 0
  fi
  read_off
  cleared "${into}.part"
  rm -f "${brought}"
  if ((came == 2)); then
    say "the restore waits for ${name} to be brought again"
    echo next
    return 0
  fi
  # Of what tar said, its first lines, which name what it couldn't do:
  # its last only says that it failed. Status alone reads them.
  restored "nothing was read into ${into}: $(<"${work}/refused"). $({
    tail -n 1 "${work}/age.err"
    head -n 3 "${work}/tar.err"
  } | tr '\n' ' ')" \
    "the restore read nothing out of ${name}"
  echo none
}

# Reads what a restore asked for out of the kept copy on the input, once
# this machine's own signature is good over the sum it sent it with. The
# copy is laid in the state folder first, a byte past its counted length
# at most, and nothing opens or unpacks it until its sum is the signed
# one: tar reads no stream this machine didn't make. It costs room for
# one copy while a restore of a path runs, and for the full and its
# differential while a restore of everything does.
bring() {
  local name=$1 path into sha
  if [[ ! -s ${state}/wanted.json ]]; then
    say "no restore waits here, so ${name} is not read"
    exit 1
  fi
  path=$(jq -r '.path // empty' "${state}/wanted.json")
  into=$(jq -r .into "${state}/wanted.json")
  brought=${state}/brought.part
  rm -f "${brought}"
  : >"${work}/refused"
  : >"${work}/age.err"
  : >"${work}/tar.err"
  if [[ -z ${path} ]]; then
    for_everything "${name}" "${into}"
    return 0
  fi
  begun "${into}"
  sha=$(signed_sum "${name}")
  if [[ -z ${sha} ]] || ! laid "${name}" "${brought}" "${sha}"; then
    :
  elif ! unpacked "${brought}" "${into}.part" "${path}"; then
    say "${name} doesn't both open and hold what the restore asked for"
  elif [[ -e ${into} ]]; then
    say "the folder the restore reads into is there now, so nothing is read over it"
  else
    mv "${into}.part" "${into}"
    reading=
    rm -f "${brought}"
    restored "read ${path} out of ${name} into ${into}" "read what the restore asked for out of ${name}"
    echo restored
    return 0
  fi
  read_off
  cleared "${into}.part"
  rm -f "${brought}"
  tried "${name}"
  if [[ $(jq -rs --slurpfile wanted "${state}/wanted.json" \
    'map(.name) - $wanted[0].tried | length' "${kept}") == 0 ]]; then
    restored "no kept copy both opens and holds ${path}; nothing was read into ${into}. The last one tried said: $(tail -qn 1 "${work}/age.err" "${work}/tar.err" | tr '\n' ' ')" \
      "no kept copy both opens and holds what the restore asked for"
    echo none
  else
    echo next
  fi
}

serve() {
  exec 9>"${state}/lock"
  if ! flock -w 30 9; then
    say "another ask holds ${state}/lock; ask again"
    exit 1
  fi
  case "${ask}" in
    owed) owed ;;
    fetch\ *) fetch "${ask#fetch }" ;;
    signature\ *) signature "${ask#signature }" ;;
    bring\ *) bring "${ask#bring }" ;;
    *) exit 64 ;;
  esac
}

# Fails while something is wrong, so the account's unit says it: what an
# ask found, or a newest copy grown stale with the keeper not asking.
check() {
  local now newest_at found=0 file
  for file in "${state}"/wrong-*; do
    [[ -s ${file} ]] || continue
    say "$(<"${file}")"
    found=1
  done
  now=$(date +%s)
  newest_at=$(jq -s 'map(.at) | max // 0' "${kept}")
  if ((newest_at > 0 && now - newest_at > $(setting .staleDays) * 86400)); then
    say "the newest copy on ${keeper} is $(((now - newest_at) / 86400)) days old, and it has fetched none since"
    found=1
  fi
  ((found == 0)) || exit 1
  status >&2
}

status() {
  local now name kind bytes at most depth
  now=$(date +%s)
  if [[ ! -s ${kept} ]]; then
    echo "${keeper} has fetched no copy yet."
  fi
  while read -r name kind bytes at; do
    echo "${kind} copy ${name} on ${keeper}: ${bytes} bytes, made $(((now - at) / 3600)) hours ago"
  done < <(jq -r '[.name, .kind, .bytes, .at] | @tsv' "${kept}" | tr '\t' ' ')
  if [[ -s ${state}/asked ]]; then
    echo "${keeper} last asked $(((now - $(<"${state}/asked")) / 60)) minutes ago."
  fi
  # Of the newest copy counted, and of what was whole in each root as it
  # was made: a differential's own bytes are what moved since its full.
  # What is left out is past a root's bound each, so few, and all of it
  # is named, by the bound and the depth that copy was weighed by; one
  # made before a copy kept those is worded without them.
  if [[ -s ${state}/carried ]]; then
    echo "The newest copy carried $(wc -l <"${state}/carried") roots of $(summed <"${state}/carried") bytes in all, each as tar writes it less what is left out of it, before it is packed and sealed:"
    carried "${state}/carried"
  fi
  if [[ -s ${state}/left-out ]]; then
    most=$(jq -rs 'last | .rootMost // empty' "${kept}")
    depth=$(jq -rs 'last | .rootDepth // empty' "${kept}")
    echo "Left out of the newest copy, each past a root's bound${most:+ of ${most} bytes}${depth:+; a folder past it is taken apart ${depth} deep and no further}:"
    named "${state}/left-out"
  fi
  if [[ -s ${state}/wanted.json ]]; then
    echo "A restore of $(jq -r '.path // "all the newest copy holds"' "${state}/wanted.json") waits for ${keeper} to bring its copies."
  elif [[ -s ${state}/restored.json ]]; then
    echo "The last restore: $(jq -r .said "${state}/restored.json")."
  fi
}

# This machine can't reach its copies, so a restore is asked for here and
# read when the keeper next asks, which brings each kept copy, the newest
# first: until one both opens and holds the path, or, where no path is
# named, until the full has come after its differential. A path is as a
# copy holds it, from the home down, so one from the root down is a
# folder to read into with nothing after it, and is refused.
restore() {
  local path=${1:-} into=${2:-} everything='' what
  if (($# == 1)); then
    everything=1
    into=${path}
    path=''
  fi
  if (($# > 2)) || [[ -z ${everything}${path} || ${path} == /* || ${into} != /* || -e ${into} ]]; then
    say "restore takes a folder that isn't there yet to read into, from the root down, and before it, to read one path alone, that path as the copy holds it, from the home down"
    exit 64
  fi
  what=${path:-all the newest copy holds}
  if [[ ! -s ${kept} ]]; then
    say "${keeper} has fetched no copy yet, so there is nothing to read ${what} out of"
    exit 1
  fi
  # With no path in it where all is asked for, which is how bring tells
  # the two apart.
  jq -cn --arg path "${path}" --arg into "${into}" --argjson at "$(date +%s)" \
    '{path: $path, into: $into, at: $at, tried: []} | if .path == "" then del(.path) else . end' \
    >"${state}/wanted.json"
  # A differential held for an earlier ask stays: a run of the keeper's
  # under way may be between it and its full, and it is opened only
  # where its sum is still the signed one.
  rm -f "${state}/restored.json"
  echo "Asked: ${keeper} brings its copies when it next asks, within the hour, and ${what} is read into ${into} then. status says once it is."
}

case "${verb}" in
  serve) serve ;;
  check) check ;;
  status) status ;;
  restore) restore "$@" ;;
  *)
    say "'${verb}' is no verb of its; ask as: second-copy serve|check|status|restore SETTINGS"
    exit 64
    ;;
esac
