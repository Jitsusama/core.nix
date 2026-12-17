# shellcheck shell=bash # writeShellApplication gives it bash.
# The ways the room's node holds (`--ways`, node-starts.sh), read into
# what lets a sibling room in and what dials it, so rooms made while home
# is out of reach still link (KP0L6A 0af2c604, PUR3W9 0678c4f6). Root
# runs it (nixos.nix's mycelium-ways-read) whenever the ways, the room
# bar's files or the let-in keys change. Each way the node wrote is a
# line saying whom it was heard from and when, then NAME ADDRESS KIND KEY
# KIND KEY. For each but the room's own it writes:
# - `mycelium@ADDRESS` in ${out}/ssh-file, for the node to dial, and,
#   only where the way was heard from the room's maker, beneath it
#   `# mycelium@ADDRESS is named NAME`, which a node from 20JEF4's head
#   (i) on reads as the name that address answers by, and an older one
#   passes over, as it does every `#` line (20JEF4 b4df5fe0). A way a
#   sibling passed on is dialled with no name, so no far end is held to
#   a name on a sibling's word alone (20JEF4 cd378c61);
# - `ADDRESS ssh-ed25519 KEY` in ${out}/known_hosts, the host's key,
#   which the bar joins to its own (PUR3W9 9c710e5c);
# - a line letting the way's link key in as mycelium's link from NAME,
#   ending ` ways-peer`, in the let-in keys, as node-keys writes one,
#   its command setting MYCELIUM_FROM_A_WAY to the name the way was
#   heard from, so the end it starts holds the name as a way's own
#   word, not a hand's, and knows whose (EBA482F1 eb8180bd, 20JEF4
#   c1bf6ff5); an end reads the word as set, whatever it says, and an
#   end from before that word ignores it and reads it as today.
# Both names are names as mycelium takes one, so each is a plain name,
# a letter first, then letters, digits and dashes.
# Home's word wins: a way whose name the let-in keys already let in, or
# whose address the bar dials or home's hosts name (never the bar's
# joined hosts, which hold this reader's own), is passed over, and so
# is one bearing the maker's name the machine was told; where that name
# can't be read, no way is taken and every one let in is taken out.
# Only an inner
# address, 10. and three more numbers, and a host key of ed25519 are
# taken, as the bar takes them. The let-in keys are rewritten under the
# lock the bar takes, only the ` ways-peer` lines changed, and renamed
# in with its owner and mode, so sshd never reads half of one. Each file
# is staged in root's own folder (${state}, 0700), never beside it, since
# mycelium owns the ways' folder and could swap a staged name for a link
# before root writes or sets its mode. What it
# reads there, it reads within 10 s, so a regular file swapped for a
# pipe once looked at ends the run, and the bar's lock with it, rather
# than holding both; a pipe already there reads as no ways (1OGSE7
# e9f5e09d, d60d7a42). A way gone from the node's file is taken out of
# all three, the let-in keys first, and said, so a write that fails in
# the ways' folder never leaves a gone way let in or unsaid. Each let-in
# and take-out is said with whom its way was heard from.
set -euo pipefail
# Asked what it does, it says so and does nothing.
case ${1-} in
-h | --help)
  cat <<'EOF'
mycelium-ways-read  lets in the ways a node holds

USAGE
  mycelium-ways-read

  Run by root when the node's ways, the room bar's files
  or the let-in keys change. It reads each way the node
  holds into the links the node dials, the hosts it knows
  and the keys the machine lets in.

EXIT
  1 no name is kept yet, or a file could not be written
EOF
  exit 0
  ;;
*) ;;
esac
# A name as mycelium takes one, and a key as SSH writes one.
named='^[a-z][a-z0-9-]*$'
octet='(25[0-5]|2[0-4][0-9]|1[0-9]{2}|[1-9]?[0-9])'
inner="^10\\.${octet}\\.${octet}\\.${octet}\$"
key='[A-Za-z0-9+/]+=*'
way="^([a-z][a-z0-9-]*) ([0-9.]+) ([a-z0-9@.-]+ ${key}) (ssh-ed25519 ${key})\$"
heardFrom='^# heard from ([a-z][a-z0-9-]*) at [^ ]+$'
# As many as the node holds at most (mycelium's src/link/ways.rs).
mostHeld=256
say() { printf 'mycelium-ways-read: %s\n' "$1" >&2; }
# What put stages, gone if it ends before renaming it in.
staged=
trap 'rm -f -- "${staged}"' EXIT

own=$(<"${said:?}/name")
realm=$(<"${said}/realm")
[[ ${own} =~ ${named} && ${realm} =~ ^[a-z0-9][a-z0-9-]*$ ]] || {
  say "the name or realm kept for this machine is not a room's"
  exit 1
}

# The bar's lock, held for the whole run, so its write and this one
# never cross (PUR3W9 0d831460): taken, as the bar takes it, only once
# node-keys has kept the keys, since node-keys leaves a folder it finds
# as it is, so one made here first would let nobody in. Kept later, the
# keys start this again by the path unit.
locked=
if [[ -f ${keys:?} ]]; then
  exec 9>>"${lock:?}"
  flock 9
  locked=1
fi

# Home's word: each name another line lets in, each address the bar
# dials or home's hosts name.
declare -A homeNames=() homeAddresses=()
fromWord='--from ([^ "]+)"'
if [[ -f ${keys:?} ]]; then
  while IFS= read -r line || [[ -n ${line} ]]; do
    [[ ${line} != *' ways-peer' ]] || continue
    if [[ ${line} =~ ${fromWord} ]]; then
      homeNames[${BASH_REMATCH[1]}]=1
    fi
  done <"${keys}"
fi
if [[ -f ${barSsh:?} ]]; then
  while IFS= read -r line || [[ -n ${line} ]]; do
    address=${line%% *}
    address=${address#*@}
    [[ -z ${address} ]] || homeAddresses[${address}]=1
  done <"${barSsh}"
fi
if [[ -f ${barHosts:?} ]]; then
  while IFS= read -r line || [[ -n ${line} ]]; do
    [[ -n ${line} && ${line} != '#'* ]] || continue
    IFS=, read -r -a hosts <<<"${line%% *}"
    for address in "${hosts[@]}"; do
      [[ -z ${address} ]] || homeAddresses[${address}]=1
    done
  done <"${barHosts}"
fi

# The ways, in the order the node wrote them, the first of a name or an
# address standing.
dials=
knows=
letsIn=
declare -A takenNames=() takenAddresses=() heard=()
from=
# The maker's name is never a way's: its line is a hand's (HBZALA
# fee457a0). It is read from what the room was told, never from the
# keys, and where it can't be read no way is taken at all.
maker=
if [[ -f ${said}/from && ! -L ${said}/from ]]; then
  maker=$(timeout 10 cat -- "${said}/from") || maker=
fi
if [[ ! ${maker} =~ ${named} ]]; then
  say "the room's maker can't be read, so no way is taken"
elif [[ -f ${ways:?} ]]; then
  held=$(timeout 10 cat -- "${ways}")
  while IFS= read -r line || [[ -n ${line} ]]; do
    if [[ ${line} =~ ${heardFrom} ]]; then
      from=${BASH_REMATCH[1]}
      continue
    fi
    if [[ -z ${from} ]]; then
      say "a line not under whom it was heard from is passed over"
      continue
    fi
    by=${from}
    from=
    if [[ ! ${line} =~ ${way} ]]; then
      say "a way heard from ${by} isn't one this room takes, so is passed over"
      continue
    fi
    name=${BASH_REMATCH[1]}
    address=${BASH_REMATCH[2]}
    link=${BASH_REMATCH[3]}
    host=${BASH_REMATCH[4]}
    [[ ${name} != "${own}" ]] || continue
    if [[ ! ${address} =~ ${inner} ]]; then
      say "the way to ${name} heard from ${by} names no inner address, so is passed over"
      continue
    fi
    if [[ ${name} == "${maker}" ]]; then
      say "the way to ${name} heard from ${by} bears the maker's name, so is passed over"
      continue
    fi
    if [[ -n ${homeNames[${name}]-} || -n ${homeAddresses[${address}]-} ]]; then
      say "the way to ${name} heard from ${by} is home's to say, so is passed over"
      continue
    fi
    if [[ -n ${takenNames[${name}]-} || -n ${takenAddresses[${address}]-} ]]; then
      say "a second way to ${name} or ${address} heard from ${by} is passed over"
      continue
    fi
    if ((${#takenNames[@]} >= mostHeld)); then
      say "the way to ${name} heard from ${by} is past the ${mostHeld} taken, so is passed over"
      continue
    fi
    takenNames[${name}]=1
    takenAddresses[${address}]=1
    heard[${name}]=${by}
    dials+="mycelium@${address}"$'\n'
    if [[ ${by} == "${maker}" ]]; then
      dials+="# mycelium@${address} is named ${name}"$'\n'
    fi
    knows+="${address} ${host}"$'\n'
    letsIn+="restrict,pty,command=\"MYCELIUM_FROM_A_WAY=${by} ${mycelium:?} --realm ${realm} ssh --steer /var/lib/mycelium-steer --from ${name}\" ${link} ways-peer"$'\n'
  done < <(printf '%s' "${held}")
fi

# Puts `text` in `file` whole, renamed in from root's own folder, where
# it differs: root's and open to read, or, given `as`, with the owner and
# mode of that file, the let-in keys, which node-keys and the bar set.
# A rename replaces whatever stands at `file`, a link too, never
# following it.
put() {
  local file=$1 text=$2 as=${3-}
  if [[ -f ${file} && ! -L ${file} ]] &&
    timeout 10 cmp -s -- "${file}" <(printf '%s' "${text}"); then
    return 0
  fi
  staged=$(mktemp "${state:?}/staged.XXXXXX")
  printf '%s' "${text}" >"${staged}"
  if [[ -n ${as} ]]; then
    chown --reference="${as}" -- "${staged}"
    chmod --reference="${as}" -- "${staged}"
  else
    chmod 644 -- "${staged}"
  fi
  mv -f -T -- "${staged}" "${file}"
  staged=
}

if [[ -n ${locked} ]]; then
  others=
  while IFS= read -r line || [[ -n ${line} ]]; do
    [[ ${line} == *' ways-peer' ]] || others+="${line}"$'\n'
  done <"${keys}"
  put "${keys}" "${others}${letsIn}" "${keys}"

  # Said once each, right after the keys: who is let in, and who is
  # taken out, by whom each way was heard from, as the last run kept it.
  declare -A was=()
  if [[ -f ${state:?}/let-in ]]; then
    while read -r name by || [[ -n ${name-} ]]; do
      [[ -z ${name} ]] || was[${name}]=${by}
    done <"${state}/let-in"
  fi
  kept=
  names=$(printf '%s\n' "${!heard[@]}" | sort)
  while read -r name; do
    [[ -n ${name} ]] || continue
    kept+="${name} ${heard[${name}]}"$'\n'
    [[ -n ${was[${name}]-} ]] || say "lets ${name} in, its way heard from ${heard[${name}]}"
  done <<<"${names}"
  for name in "${!was[@]}"; do
    [[ -n ${heard[${name}]-} ]] || say "takes ${name} out, its way heard from ${was[${name}]} gone"
  done
  put "${state}/let-in" "${kept}"
fi

put "${out:?}/ssh-file" "${dials}"
put "${out}/known_hosts" "${knows}"

[[ -n ${locked} ]] || say "no let-in keys are kept yet, so no sibling is let in"
