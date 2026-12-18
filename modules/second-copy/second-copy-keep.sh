# shellcheck shell=bash
# second-copy-keep: keeps the sealed copies of another machine of its
# person's, fetched over ssh by a key that machine pins to one command,
# so neither end ever has a shell on the other. second-copy.sh says what
# that machine answers; this says how the keeper goes.
#
#   second-copy-keep run SETTINGS      ask, and fetch a copy where one is
#                                      owed
#   second-copy-keep status SETTINGS   what is kept here
#
# A run says what it holds and asks what is owed. A copy owed is written
# beside the kept ones as NAME.part, never past the bound on the folder,
# its sum read here, and it takes its name only where the other machine's
# signature, checked against the key this machine's settings name, is
# over that name and sum. Only then, and only once the other machine
# answers that it counts the new copy, does an older one go: one this
# run's own list names and the other machine no longer counts. Where the
# other machine waits on a restore, the run brings it each kept copy,
# the newest first, until it says one is read: a restore of everything
# there holds the differential so brought until its full comes after
# it, and reads both in the one run.
#
# It ends 0 when a copy landed or none was owed, 75 when it stood down
# (the other machine silent or resting, another run going), and 1 when
# something is wrong: a copy unsigned or past the bound, or an answer in
# words it doesn't take.

set -euo pipefail
shopt -s inherit_errexit

say() { echo "second-copy-keep: $*" >&2; }
setting() { jq -r "$1" "${settings}"; }

# Its help, in the shape every command of ours takes (docs/commands.md),
# answered before anything is read.
case "${1:-}" in
  -h | --help)
    cat <<'EOF'
second-copy-keep  keep the sealed copies of another
                  machine's own files

  The account's job runs it each hour with its
  settings, which name the machine and the folder.

USAGE
  second-copy-keep run SETTINGS
  second-copy-keep status SETTINGS

COMMANDS
  run     ask the machine, and fetch a copy where one
          is owed
  status  what is kept here

EXIT
  0   a copy landed, or none was owed
  1   a copy came unsigned or past the bound, or the
      machine answered in words it doesn't take
  64  asked with words it doesn't take
  75  stood down: the machine silent or resting, or
      another run going
EOF
    exit 0
    ;;
  *) ;;
esac

verb=${1:-}
settings=${2:-}
if [[ -z ${verb} || ! -r ${settings} ]]; then
  say "asked with no verb or no settings file it can read; ask as: second-copy-keep run|status SETTINGS"
  exit 64
fi

umask 077
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
machine=$(setting .machine)
from=$(setting .from)
folder=$(setting .folder)
key=$(setting .key)
most=$(setting .most)
signer=$(setting .signer)
setting '.ssh[]' >"${work}/ssh"
mapfile -t ssh <"${work}/ssh"
kept=${folder}/kept.jsonl
copy="${machine}-[A-Za-z0-9._-]+\\.tar\\.zst\\.age"
mkdir -p "${folder}"
[[ -e ${kept} ]] || : >"${kept}"

# One ask of the other machine, which runs the one command its sshd pins
# this key to and hands it the words; no agent's key is offered beside it.
ask() {
  "${ssh[@]}" -i "${key}" -o IdentitiesOnly=yes -o IdentityAgent=none "${from}" "$1"
}

# Every line of the list of what is kept is in the shape a run writes,
# before a name of it is asked for or removed.
if jq -e --arg copy "^${copy}\\z" 'select((.name | test($copy) | not)
    or (.sha256 | test("^[0-9a-f]{64}\\z") | not)
    or (.bytes | type != "number") or (.at | type != "number"))' "${kept}" >/dev/null 2>&1 ||
  ! jq -e . "${kept}" >/dev/null 2>&1 && [[ -s ${kept} ]]; then
  say "${kept} holds a line no run of this wrote; nothing is asked of ${machine} until it is put right or removed"
  exit 1
fi

# What is held, a line a copy as the other machine reads it, with the
# room left under the bound: each copy's size as it lies, and its sum as
# it was kept, or read anew where asked to read every byte.
holds() {
  local how=$1 name sha bytes used
  jq -r '[.name, .sha256] | @tsv' "${kept}" >"${work}/held"
  while read -r name sha; do
    [[ -f ${folder}/${name} ]] || continue
    bytes=$(wc -c <"${folder}/${name}" | tr -d ' ')
    [[ ${how} != sums ]] || sha=$(sha256sum <"${folder}/${name}" | cut -d' ' -f1)
    echo "have ${name} ${bytes} ${sha}"
  done <"${work}/held"
  used=$(du -sk "${folder}" | cut -f1)
  room=$((most - used * 1024))
  echo "room $((room > 0 ? room : 0))"
}

# Asks what is owed, saying what is held, and leaves the answer in
# ${work}/answer, every line of it one the other machine is known to say.
asked() {
  local ended words
  holds "$1" >"${work}/holds"
  set +e
  ask owed <"${work}/holds" >"${work}/answer"
  ended=$?
  set -e
  if ((ended == 1)); then
    say "${machine} says what is held here is wrong, as above"
    exit 1
  elif ((ended != 0)); then
    say "${machine} doesn't answer (its ssh ended ${ended}); nothing fetched"
    exit 75
  fi
  if grep -Evq "^(kept ${copy}|owed ${copy}|rest|wanted)$" "${work}/answer"; then
    words=$(head -c 200 "${work}/answer" | tr '\n' ' ')
    say "${machine} answered in words that aren't its: ${words}"
    exit 1
  fi
}

# The note beside the copies that says how to open one by hand, for the
# day the other machine is lost. A run writes it anew before it asks
# anything, wherever a copy is kept and the note is another, so the note
# an older keeper laid is put right by the first run of a newer one, the
# other machine silent or not, and not only once a copy is fetched. It
# is written beside and moved into place, so a folder with no room left
# keeps the note it has, and a note that can't be written is said and
# stops no run.
how_to_open() {
  local note=${folder}/HOW-TO-OPEN.txt
  cat >"${work}/how-to-open" <<EOF
These are sealed copies of folders on ${machine}, kept here in case its
drive is lost. This machine can't open them unless it holds a key they
are sealed to. Each is tar, packed with zstd, sealed with age, and is
opened into a new, empty folder INTO, never one that holds files: tar
removes from a folder it opens a copy into what the copy doesn't hold.

  age --decrypt -i IDENTITY NAME | zstd -d |
    tar --extract --file=- --listed-incremental=/dev/null --directory INTO

A name ending -full holds everything; one ending -on-STAMP holds what
moved since the full of that stamp. So open the full first, and then
the newest -on- of its stamp into the same folder, each by that line:
what was renamed or removed within a folder since the full is then as
the newer copy found it. Between the two, let each folder the full
left read-only take what moved in it, which the second sets back:

  find INTO -type d ! -perm -u+w -exec chmod u+w {} +

The tar is GNU's, which a Mac's own is not, and --file=- has it read
the copy and not a tape drive, whatever TAPE names.
NAME.sig is ${machine}'s signature over the line "second-copy NAME SHA256":
check it with ssh-keygen -Y verify before trusting a copy, against the
key ${machine}'s own configuration names as its signer, and never against
one found in this folder, which whoever writes here could have laid.
EOF
  if [[ -r ${note} && $(<"${note}") == "$(<"${work}/how-to-open")" ]]; then
    return 0
  fi
  if ! { cp "${work}/how-to-open" "${note}.new" && mv "${note}.new" "${note}"; } 2>/dev/null; then
    say "the note that says how to open a copy by hand couldn't be written as ${note}"
  fi
}

# Fetches the copy owed as NAME.part and gives it its name only where it
# is within the bound and signed by the other machine over the sum read
# here.
fetch() {
  local name=$1 part=${folder}/$1.part sha bytes at kind=differential
  local -a ended
  rm -f "${folder}"/*.part
  set +e
  # One byte past the room, so a stream past the bound is told from one
  # that fills it, and no more of it is ever written.
  ask "fetch ${name}" </dev/null | head -c "$((room + 1))" >"${part}"
  ended=("${PIPESTATUS[@]}")
  set -e
  bytes=$(wc -c <"${part}" | tr -d ' ')
  if ((bytes > room)); then
    rm -f "${part}"
    say "${name} is past the ${room} bytes of room under this folder's bound of ${most}; nothing kept"
    exit 1
  fi
  if ((ended[0] != 0)) || ((bytes == 0)); then
    rm -f "${part}"
    say "${machine} sent no whole copy (its ssh ended ${ended[0]}, after ${bytes} bytes); nothing kept, and the next run asks anew"
    if ((ended[0] == 1)); then
      exit 1
    fi
    exit 75
  fi
  sha=$(sha256sum <"${part}" | cut -d' ' -f1)
  # A signature that doesn't come leaves a file the check below refuses.
  set +e
  ask "signature ${name}" </dev/null | head -c 4096 >"${part}.sig"
  set -e
  echo "second-copy ${signer}" >"${work}/signers"
  if ! printf 'second-copy %s %s\n' "${name}" "${sha}" | ssh-keygen -q -Y verify \
    -f "${work}/signers" -I second-copy -n second-copy -s "${part}.sig" >&2; then
    rm -f "${part}" "${part}.sig"
    say "${name} carries no good signature of ${machine}'s over the sum read here, ${sha}; nothing kept"
    exit 1
  fi
  mv "${part}.sig" "${folder}/${name}.sig"
  mv "${part}" "${folder}/${name}"
  [[ ${name} != *-full.tar.zst.age ]] || kind=full
  at=$(date +%s)
  jq -cn --arg name "${name}" --arg kind "${kind}" --arg sha "${sha}" \
    --argjson bytes "${bytes}" --argjson at "${at}" \
    '{name: $name, kind: $kind, bytes: $bytes, sha256: $sha, at: $at}' >>"${kept}"
  how_to_open
  say "kept ${name} from ${machine}: a ${kind} copy of ${bytes} bytes, signed over the sum read here"
}

# Removes each copy this folder's list names that the other machine no
# longer counts, once it counts the one just kept.
retire() {
  local new=$1 old
  if ! grep -qxF "kept ${new}" "${work}/answer"; then
    say "${machine} doesn't count ${new} yet, so nothing older is removed"
    exit 1
  fi
  jq -r .name "${kept}" >"${work}/names"
  while read -r old; do
    grep -qxF "kept ${old}" "${work}/answer" && continue
    rm -f "${folder}/${old}" "${folder}/${old}.sig"
    jq -c --arg old "${old}" 'select(.name != $old)' "${kept}" >"${work}/kept"
    cp "${work}/kept" "${kept}.new"
    mv "${kept}.new" "${kept}"
    say "removed ${old}, which ${new} replaces"
  done <"${work}/names"
}

# Brings the other machine each kept copy, the newest first, until it
# reads what its restore asked for out of one or has tried them all.
# The order is the other machine's to count on: a restore of everything
# holds the differential until its full, the older, comes after it.
bring() {
  local name said ended
  jq -rs 'reverse | .[].name' "${kept}" >"${work}/newest-first"
  while read -r name; do
    # An ask that fails says nothing, which is read below as no copy read.
    set +e
    said=$(ask "bring ${name}" <"${folder}/${name}")
    ended=$?
    set -e
    ((ended == 0)) || said=
    case "${said}" in
      restored)
        say "${machine} read what its restore asked for out of ${name}"
        return 0
        ;;
      next) ;;
      *)
        say "${machine} read what its restore asked for out of no copy kept here (${name}: '${said}')"
        return 0
        ;;
    esac
  done <"${work}/newest-first"
}

run() {
  local name host count
  exec 9>"${folder}/lock"
  if ! flock -n 9; then
    say "another run holds ${folder}/lock; nothing done"
    exit 75
  fi
  if [[ ! -s ${key} ]]; then
    mkdir -p "${key%/*}"
    host=$(uname -n)
    ssh-keygen -q -t ed25519 -N '' -C "${host} fetches ${machine}'s second copy" -f "${key}"
    say "made ${key}, which ${machine} lets in once its configuration names the public half: $(<"${key}.pub")"
  fi
  [[ ! -s ${kept} ]] || how_to_open
  asked sizes
  ! grep -qx wanted "${work}/answer" || bring
  if grep -qx rest "${work}/answer"; then
    say "${machine} owes a copy and says this is no time for one; nothing fetched"
    exit 75
  fi
  name=$(sed -n 's/^owed //p' "${work}/answer" | head -n 1)
  if [[ -z ${name} ]]; then
    count=$(jq -s length "${kept}")
    say "${machine} owes no copy; ${count} kept here as they were sent"
    exit 0
  fi
  # Every kept byte is read before a copy joins them, and the other
  # machine told where one no longer sums as it was kept.
  asked sums
  name=$(sed -n 's/^owed //p' "${work}/answer" | head -n 1)
  [[ -n ${name} ]] || exit 75
  fetch "${name}"
  asked sizes
  retire "${name}"
}

status() {
  local now name kind bytes at
  now=$(date +%s)
  if [[ ! -s ${kept} ]]; then
    echo "No copy of ${machine}'s is kept here yet."
  fi
  jq -r '[.name, .kind, .bytes, .at] | @tsv' "${kept}" >"${work}/list"
  while read -r name kind bytes at; do
    echo "${kind} copy ${name}: ${bytes} bytes, fetched $(((now - at) / 3600)) hours ago"
  done <"${work}/list"
}

case "${verb}" in
  run) run ;;
  status) status ;;
  *)
    say "'${verb}' is no verb of its; ask as: second-copy-keep run|status SETTINGS"
    exit 64
    ;;
esac
