# shellcheck shell=bash
# shellcheck disable=SC2310,SC2312 # a command read for what it says gives an empty answer where it fails, which the comparison after it refuses.
# second-copy: keeps a sealed copy of the folders an account names on
# another machine of its person's, reached over ssh, so what lives on this
# machine alone outlasts its drive. home.nix says what a machine sets and
# why; this says how a run goes.
#
#   second-copy run SETTINGS [--full]   send a copy where one is owed
#   second-copy status SETTINGS         what is kept there, and what was left out
#   second-copy restore SETTINGS PATH INTO
#                                       read PATH back out of the newest copy
#                                       holding it, into the new folder INTO
#
# A copy is one stream, tar | zstd | age | ssh, so nothing of it, plain or
# sealed, is written on this machine: only tar's list of what the last full
# copy saw and the list of what is kept there. A full copy is followed by
# differentials against it, each holding all that moved since that full, so
# a restore reads the full and the newest differential and nothing between.
# The far machine can't open what it holds unless a recipient's key is its
# own, and can't forge one either where the settings name a signer: each
# copy's name and sum are signed here, the signature is kept beside it, and
# a restore unpacks nothing whose signature or sum is wrong.
#
# It ends 0 when a copy landed or none was owed, 75 when it stood down (the
# far machine silent, another run going, a call on), and 1 when something is
# wrong: a kept copy changed or gone there, the bound reached, the roots
# too large, or the newest copy stale with the far machine still silent.

shopt -s inherit_errexit

say() { echo "second-copy: $*" >&2; }
setting() { jq -r "$1" "${settings}"; }

# Its help, in the shape every command of ours takes (docs/commands.md),
# answered before anything is read.
case "${1:-}" in
  -h | --help)
    cat <<'EOF'
second-copy  keep a sealed copy of this machine's own files
             on another machine

  The account's unit runs it each hour with its settings;
  `systemctl --user cat second-copy` names them.

USAGE
  second-copy run SETTINGS [--full]
  second-copy status SETTINGS
  second-copy restore SETTINGS PATH INTO

COMMANDS
  run      send a copy where the newest is a day old
  status   what is kept there, and what was left out
  restore  read PATH out of the newest copy holding it,
           into the new folder INTO

EXIT
  0   a copy landed, or none was owed
  1   a kept copy changed, a bound was reached, or the
      newest copy is stale
  64  asked with words it doesn't take
  75  stood down: the other machine silent, a call on,
      or another run going
EOF
    exit 0
    ;;
  *) ;;
esac

verb=${1:-}
settings=${2:-}
if [[ -z ${verb} || ! -r ${settings} ]]; then
  say "asked with no verb or no settings file it can read; ask as: second-copy run|status|restore SETTINGS"
  exit 64
fi
shift 2

home=$(setting .home)
state=$(setting .state)
machine=$(setting .machine)
host=$(setting .to.host)
folder=$(setting .to.folder)
sum=$(setting .to.sum)
mapfile -t ssh < <(setting '.ssh[]')
kept=${state}/kept.jsonl
mkdir -p "${state}"
[[ -e ${kept} ]] || : >"${kept}"
work=$(mktemp -d)
watching=
# The watcher goes with the run however it ends, and so does its folder.
cleaned_up() {
  [[ -z ${watching} ]] || kill "${watching}" 2>/dev/null || true
  rm -rf "${work}"
}
trap cleaned_up EXIT
trap 'exit 1' TERM

# One command on the far machine, in its account's home. The folder is
# held to letters, digits, dots, dashes and slashes by home.nix, and each
# name by the check below, so none needs quoting there.
far() { "${ssh[@]}" "${host}" "$1"; }

# Every line of the list of what is kept is in the shape a run writes,
# before a word of it reaches the far machine's shell: whatever else can
# write the state folder could otherwise have this run say its words there.
if jq -e 'select((.name | test("^[A-Za-z0-9._-]+\\.tar\\.zst\\.age$") | not)
    or (.kind != "full" and .kind != "differential")
    or (.sha256 | test("^[0-9a-f]{64}$") | not)
    or (.bytes | type != "number") or (.at | type != "number"))' "${kept}" >/dev/null 2>&1 ||
  ! jq -e . "${kept}" >/dev/null 2>&1 && [[ -s ${kept} ]]; then
  say "${kept} holds a line no run of this wrote; nothing is asked of ${host} until it is put right or removed"
  exit 1
fi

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

stand_down() {
  local line
  local -a command
  while read -r line; do
    mapfile -t command < <(jq -r '.[]' <<<"${line}")
    if "${command[@]}" >/dev/null 2>&1; then
      say "standing down, since '${command[*]}' says this is no time for a copy"
      exit 75
    fi
  done < <(setting '.standDownWhile[] | @json')
}

# Each kept copy is still there, whole and as it was sent: its sum where
# asked to read every byte, its size otherwise.
check_kept() {
  local how=$1 name bytes sha got
  while read -r name bytes sha; do
    if [[ ${how} == sums ]]; then
      got=$(far "${sum} < ${folder}/${name}" </dev/null | cut -d' ' -f1) || got=
      [[ ${got} == "${sha}" ]] && continue
      say "${name} on ${host} no longer reads as it was sent (sum '${got}', sent as ${sha}): something there changed or removed it"
    else
      got=$(far "wc -c < ${folder}/${name}" </dev/null | tr -d ' ') || got=
      [[ ${got} == "${bytes}" ]] && continue
      say "${name} on ${host} is ${got:-gone}, sent as ${bytes} bytes: something there changed or removed it"
    fi
    exit 1
  done < <(jq -r '[.name, .bytes, .sha256] | @tsv' "${kept}" | tr '\t' ' ')
}

# What tar would write for a root, read without opening a file: tar reads
# no contents for an archive that is /dev/null.
measured() {
  tar --create --file=/dev/null --totals --anchored \
    --exclude-from="${work}/without" --directory="${home}" -- "$1" 2>&1 |
    sed -n 's/^Total bytes written: \([0-9]*\).*/\1/p'
}

# The roots this run copies, NUL-ended in ${work}/roots, and their size in
# ${work}/total. A root past its own bound is left out and said, in the
# state folder too, where status reads it.
gather() {
  local root entry bytes total=0 root_most
  local -a candidates
  root_most=$(setting .rootMost)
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
  : >"${work}/left-out"
  for root in "${candidates[@]}"; do
    [[ -e ${home}/${root} ]] || continue
    bytes=$(measured "${root}")
    bytes=${bytes:-0}
    if ((bytes > root_most)); then
      say "left out ${root}: ${bytes} bytes, past a root's bound of ${root_most}"
      printf '%s\t%s\n' "${bytes}" "${root}" >>"${work}/left-out"
      continue
    fi
    printf '%s\0' "${root}" >>"${work}/roots"
    total=$((total + bytes))
  done
  cp "${work}/left-out" "${state}/left-out"
  echo "${total}" >"${work}/total"
}

# Sends one copy named $1, with tar's list $2, as NAME.part there, and
# leaves its sum in ${work}/sum once the far machine's own reading of it
# agrees.
send() {
  local name=$1 list=$2 rate recipient got
  local -a seal=(age --encrypt) pace=(cat) ended
  while read -r recipient; do
    seal+=(--recipient "${recipient}")
  done < <(setting '.recipients[]')
  rate=$(setting '.rate // empty')
  [[ -z ${rate} ]] || pace=(pv --quiet --rate-limit "${rate}")
  mkfifo "${work}/summed"
  sha256sum <"${work}/summed" >"${work}/sum.out" &
  local summing=$!
  set +e
  # Leaving out is by pattern from a root's own name down, which tar does
  # unasked for what it leaves out; asking for patterns outright would make
  # one of every root's name too, and tar then lists no folder it saw.
  tar --create --file=- --listed-incremental="${list}" --anchored \
    --exclude-from="${work}/without" --directory="${home}" \
    --null --files-from="${work}/roots" 2>"${work}/tar.err" |
    zstd -3 -T1 -q |
    "${seal[@]}" |
    "${pace[@]}" |
    tee "${work}/summed" |
    far "umask 077 && mkdir -p ${folder} && cat > ${folder}/${name}.part"
  ended=("${PIPESTATUS[@]}")
  set -e
  wait "${summing}"
  # tar ends 1 where a file changed while it was read, which a live home
  # always has; the copy holds the file as it was read.
  if ((ended[0] > 1)) || [[ ${ended[*]:1} != "0 0 0 0 0" ]]; then
    say "the copy's stream failed (tar, zstd, age, pace, tee, ssh ended ${ended[*]}): $(tail -n 3 "${work}/tar.err" | tr '\n' ' ')"
    far "rm -f ${folder}/${name}.part" </dev/null || true
    exit 1
  fi
  cut -d' ' -f1 "${work}/sum.out" >"${work}/sum"
  got=$(far "${sum} < ${folder}/${name}.part" </dev/null | cut -d' ' -f1)
  if [[ ${got} != "$(<"${work}/sum")" ]]; then
    say "${host} reads ${name} back as ${got}, sent as $(<"${work}/sum"); it is removed there and nothing older is"
    far "rm -f ${folder}/${name}.part" </dev/null || true
    exit 1
  fi
}

# The line a signature is made over: the copy's name and its sum.
signed_line() { printf 'second-copy %s %s\n' "$1" "$2"; }

sign() {
  local name=$1 sha=$2 key agent
  key=$(setting '.sign.key // empty')
  [[ -n ${key} ]] || return 0
  agent=$(setting '.sign.agent // empty')
  signed_line "${name}" "${sha}" |
    SSH_AUTH_SOCK=${agent:-${SSH_AUTH_SOCK:-}} ssh-keygen -q -Y sign -f "${key}" -n second-copy |
    far "cat > ${folder}/${name}.sig"
}

how_to_open() {
  far "cat > ${folder}/HOW-TO-OPEN.txt" <<EOF
These are sealed copies of folders on ${machine}, kept here in case its
drive is lost. This machine can't open them unless it holds a key they
are sealed to. Each is tar, packed with zstd, sealed with age:

  age --decrypt -i IDENTITY NAME | zstd -d | tar --extract --directory INTO

A name ending -full holds everything; one ending -on-STAMP holds what
moved since the full of that stamp, so unpack the full first and the
newest -on- of its stamp over it, both with tar's --listed-incremental=/dev/null.
NAME.sig is ${machine}'s signature over the line "second-copy NAME SHA256":
check it with ssh-keygen -Y verify before trusting a copy, against the
key ${machine}'s own configuration names as its signer, and never against
one found in this folder, which whoever writes here could have laid.
EOF
}

run() {
  local force=${1:-} now newest_at full_name full_at kind name list sha bytes used total most
  exec 9>"${state}/lock"
  if ! flock -n 9; then
    say "another run holds ${state}/lock; nothing done"
    exit 75
  fi
  stand_down
  now=$(date +%s)
  newest_at=$(jq -s 'map(.at) | max // 0' "${kept}")
  if ! far true </dev/null 2>/dev/null; then
    if ((newest_at > 0 && now - newest_at > $(setting .staleDays) * 86400)); then
      say "${host} doesn't answer, and the newest copy there is $(((now - newest_at) / 86400)) days old"
      exit 1
    fi
    say "${host} doesn't answer; nothing sent"
    exit 75
  fi
  if [[ ${force} != --full ]] && ((now - newest_at < $(setting .everyHours) * 3600)); then
    check_kept sizes
    say "the newest copy is $(((now - newest_at) / 3600)) hours old; none is owed"
    exit 0
  fi
  check_kept sums
  # Without the lock's descriptor, or its wait would hold the lock on
  # past the run.
  watch_writes 9>&- &
  watching=$!

  full_name=$(jq -rs 'map(select(.kind == "full")) | last | .name // empty' "${kept}")
  full_at=$(jq -s 'map(select(.kind == "full")) | last | .at // 0' "${kept}")
  kind=differential
  if [[ ${force} == --full || -z ${full_name} || ! -e ${state}/full.snar ]] ||
    ((now - full_at > $(setting .fullEveryDays) * 86400)); then
    kind=full
  fi

  gather
  total=$(<"${work}/total")
  if ((total > $(setting .fullMost))); then
    say "the roots hold ${total} bytes, past a full copy's bound of $(setting .fullMost); nothing sent. Each root's bytes: $(tr '\0' ' ' <"${work}/roots")"
    exit 1
  fi
  most=$(setting .most)
  used=$(far "du -sk ${folder} 2>/dev/null | cut -f1" </dev/null)
  used=$((${used:-0} * 1024))
  if ((used + total > most)); then
    say "${host} holds ${used} bytes in ${folder} and this copy may add ${total}, past the bound of ${most}; nothing sent"
    exit 1
  fi

  list=${work}/list.snar
  name=${machine}-$(date -u -d "@${now}" +%Y%m%dT%H%M%SZ)
  if [[ ${kind} == full ]]; then
    name=${name}-full.tar.zst.age
  else
    # A copy of the full's list, so each differential holds all that moved
    # since the full, and the full's own list stays as the full left it.
    cp "${state}/full.snar" "${list}"
    local full_stamp=${full_name%-full.tar.zst.age}
    name=${name}-on-${full_stamp##*-}.tar.zst.age
  fi
  send "${name}" "${list}"
  sha=$(<"${work}/sum")
  # Signed before it takes its name, so no copy is kept there unsigned.
  if ! sign "${name}" "${sha}"; then
    say "${name} couldn't be signed; it is removed on ${host} and nothing older is"
    far "rm -f ${folder}/${name}.part ${folder}/${name}.sig" </dev/null || true
    exit 1
  fi
  far "mv ${folder}/${name}.part ${folder}/${name}" </dev/null
  bytes=$(far "wc -c < ${folder}/${name}" </dev/null | tr -d ' ')
  how_to_open

  # Only now, with the new copy read back equal, does anything older go:
  # after a full everything else, after a differential the ones before it.
  local keep='select(.kind == "full")'
  if [[ ${kind} == full ]]; then
    keep='empty'
    cp "${list}" "${state}/full.snar"
  fi
  jq -c "${keep}" "${kept}" >"${work}/kept"
  jq -cn --arg name "${name}" --arg kind "${kind}" --arg sha "${sha}" \
    --argjson bytes "${bytes}" --argjson at "${now}" \
    '{name: $name, kind: $kind, bytes: $bytes, sha256: $sha, at: $at}' >>"${work}/kept"
  local old
  while read -r old; do
    grep -qF "\"${old}\"" "${work}/kept" && continue
    far "rm -f ${folder}/${old} ${folder}/${old}.sig" </dev/null
    say "removed ${old} on ${host}, which the new copy replaces"
  done < <(jq -r .name "${kept}")
  cp "${work}/kept" "${kept}.new"
  mv "${kept}.new" "${kept}"
  local written
  written=$(wrote)
  say "sent ${name} to ${host}: a ${kind} copy of ${bytes} bytes, read back equal; this run wrote ${written:-an uncounted number of} bytes to this drive"
}

status() {
  local now name kind bytes at
  now=$(date +%s)
  if [[ ! -s ${kept} ]]; then
    echo "No copy has been sent to ${host} yet."
  fi
  while read -r name kind bytes at; do
    echo "${kind} copy ${name} on ${host}: ${bytes} bytes, sent $(((now - at) / 3600)) hours ago"
  done < <(jq -r '[.name, .kind, .bytes, .at] | @tsv' "${kept}" | tr '\t' ' ')
  if [[ -s ${state}/left-out ]]; then
    echo "Left out of the last copy, each past a root's bound of $(setting .rootMost) bytes:"
    sed 's/^\([0-9]*\)\t\(.*\)$/  \2 (\1 bytes)/' "${state}/left-out"
  fi
}

# A kept copy's plain stream on stdout, once its signature is good over the
# sum the far machine's bytes have; it fails where the bytes it then opened
# had another sum, so whoever unpacked them throws that away.
opened() {
  local name=$1 sha signer identity summing
  local -a open=(age --decrypt)
  sha=$(jq -rs --arg name "${name}" 'map(select(.name == $name)) | last | .sha256' "${kept}")
  signer=$(setting '.sign.signer // empty')
  if [[ -n ${signer} ]]; then
    far "cat ${folder}/${name}.sig" </dev/null >"${work}/sig" || return 1
    echo "second-copy ${signer}" >"${work}/signers"
    sha=$(far "cat ${folder}/${name}" </dev/null | sha256sum | cut -d' ' -f1) || return 1
    if ! signed_line "${name}" "${sha}" |
      ssh-keygen -q -Y verify -f "${work}/signers" -I second-copy -n second-copy -s "${work}/sig" >&2; then
      say "${name} on ${host} carries no good signature of ${machine}'s over its sum ${sha}; nothing of it is unpacked"
      return 1
    fi
  fi
  while read -r identity; do
    [[ -r ${identity} ]] && open+=(--identity "${identity}")
  done < <(setting '.identities[]')
  rm -f "${work}/opened"
  mkfifo "${work}/opened"
  sha256sum <"${work}/opened" >"${work}/opened.sum" &
  summing=$!
  far "cat ${folder}/${name}" </dev/null | tee "${work}/opened" | "${open[@]}" | zstd -dc || {
    wait "${summing}" || true
    return 1
  }
  wait "${summing}" || return 1
  if [[ $(cut -d' ' -f1 "${work}/opened.sum") != "${sha}" ]]; then
    say "${name} on ${host} changed between its check and its opening; what was unpacked is thrown away"
    return 1
  fi
}

restore() {
  local path=${1:-} into=${2:-} name
  if [[ -z ${path} || -z ${into} || -e ${into} ]]; then
    say "restore takes a path as the copy holds it, from the home down, and a folder that isn't there yet to read it into"
    exit 64
  fi
  while read -r name; do
    mkdir -p "${into}"
    if opened "${name}" |
      tar --extract --file=- --directory="${into}" -- "${path}" 2>"${work}/tar.err"; then
      say "read ${path} out of ${name} into ${into}"
      return 0
    fi
    rm -rf "${into}"
  done < <(jq -rs 'reverse | .[].name' "${kept}")
  say "no kept copy both opens and holds ${path}: $(tail -n 1 "${work}/tar.err" 2>/dev/null || true)"
  exit 1
}

case "${verb}" in
  run) run "$@" ;;
  status) status ;;
  restore) restore "$@" ;;
  *)
    say "'${verb}' is no verb of its; ask as: second-copy run|status|restore SETTINGS"
    exit 64
    ;;
esac
