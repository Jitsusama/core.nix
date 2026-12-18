# shellcheck shell=bash
# Runs root's bringing door as its socket unit runs it, with the machine's
# own Nix, between two stores of its own in the build's folder: a
# builder's, holding paths nothing signed, and this machine's. A stand-in
# for ssh serves the builder's store as its daemon would and keeps what it
# was started with, so no network and no key is needed.
#
# A copy of such a path that checks signatures must fail, or the rest
# shows nothing. Asked through the door, the path must come, over the
# settings' own URI for the lender, with the settings' key and held to the
# host key root's lent file vouches for. Asked with a port, a second path
# must come with ssh sent to that port and still held to that key. And an
# asking naming a host key root doesn't vouch for must be refused before
# ssh is started at all.
#
# Arguments: systemd-socket-activate, socat, jq, the machine's lines.json,
# and the door's command, word by word, whose settings are swapped for a
# copy with the build's own folders in it.
set -euo pipefail

activate=$1
socat=$2
jq=$3
settings=$4
shift 4

here=$(pwd -P)
socket=${here}/bring.sock
builder=${here}/builder
mine=${here}/mine
host_key='ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHost'
built=/nix/store/0123456789abcdfghijklmnpqrsvwxyz-built
by_way=/nix/store/zyxwvsrqpnmlkjihgfdcba9876543210-built-through-a-way

# Ends the run saying why, with what the door said, what ssh was started
# with and the known hosts it was given.
fail() {
  printf 'root-brings-back-what-a-builder-built: %s\n' "$1" >&2
  cat -- "${here}/door.log" "${here}/ssh-given" "${here}/ssh-known" >&2 || true
  exit 1
}

[[ ${2-} == bring && ${3-} == --config && $# == 4 ]] || fail "the door isn't nix-offload's: $*"
offload=$1

export HOME=${here} NIX_CONF_DIR=${here}
: >"${here}/door.log"
: >"${here}/ssh-given"
: >"${here}/ssh-known"
: >"${here}/key"

# The builder's store, with two paths valid in it that nothing signed and
# no content names, as a build's outputs are.
mkdir -p "${builder}/nix/store" "${here}/lines" "${here}/bin"
for path in "${built}" "${by_way}"; do
  printf 'built\n' >"${builder}${path}"
  printf '%s\n\n0\n' "${path}" |
    NIX_REMOTE="local?root=${builder}" nix-store --register-validity
done

# ssh's stand-in: no master to share, and otherwise the command after
# `--`, run over the builder's store, after the line Nix waits for.
shell=$(command -v bash)
cat >"${here}/bin/ssh" <<EOF
#!${shell}
printf '%s\n' "\$*" >>"${here}/ssh-given"
[[ \$1 != -O ]] || exit 1
for word in "\$@"; do
  [[ \${word} != -oUserKnownHostsFile=* ]] || cat -- "\${word#*=}" >>"${here}/ssh-known"
done
while [[ \$# -gt 0 && \$1 != -- ]]; do shift; done
shift
echo started
NIX_REMOTE="local?root=${builder}" exec "\$@"
EOF
chmod +x "${here}/bin/ssh"
export PATH=${here}/bin:${PATH}

# The machine's own settings, with the copier's folder and root's key in
# the build's folder, and root's lent file vouching for one builder.
copied_into="${here}/lines" roots_key="${here}/key" \
  "${jq}" '.into = env.copied_into | .key = env.roots_key' "${settings}" >"${here}/lines.json"
uri=$("${jq}" -r '.lent[0].uri' "${here}/lines.json")
lender=${uri#*@}
lender=${lender%%\?*}
printf '%s a-builder-1 %s\n' "${lender}" "${host_key}" >"${here}/lines/lent"

# Whether this machine's store holds a path: `yes` or `no`.
holds() {
  if NIX_REMOTE="local?root=${mine}" nix --extra-experimental-features nix-command \
    path-info "$1" >/dev/null 2>&1; then
    printf yes
  else
    printf no
  fi
}

# What a copy that checks says of a path nothing signed.
pinned=$(printf '%s' "${host_key}" | base64 -w0)
checked=$(NIX_REMOTE="local?root=${mine}" nix --extra-experimental-features nix-command copy \
  --from "${uri}&ssh-key=${here}/key&base64-ssh-public-host-key=${pinned}" "${built}" 2>&1) &&
  fail "a checked copy took a path nothing signed, so this shows nothing: ${checked}"
grep -q 'lacks a signature by a trusted key' <<<"${checked}" ||
  fail "a checked copy failed for another reason than the signature: ${checked}"
here_now=$(holds "${built}")
[[ ${here_now} == no ]] || fail "a checked copy left the unsigned path in this store"

# The door gets only the names its unit gives it, its ssh's options among
# them, and keeps this machine's store in the build's folder.
NIX_REMOTE="local?root=${mine}" NIX_SSHOPTS='-o ConnectTimeout=30' \
  "${activate}" --accept --inetd -l "${socket}" \
  -E HOME -E NIX_REMOTE -E NIX_CONF_DIR -E PATH -E NIX_SSHOPTS \
  "${offload}" bring --config "${here}/lines.json" 2>"${here}/door.log" &
door=$!
trap 'kill "${door}" 2>/dev/null || true' EXIT

for _ in $(seq 50); do
  [[ -S ${socket} ]] && break
  sleep 0.1
done

# The door's last line for an asking of one path: its answer.
asked() {
  asked_of="${lender}" pinned="$1" wanted="$2" through="$3" "${jq}" -cn \
    '{lender: env.asked_of, hostKey: env.pinned, paths: [env.wanted],
      port: (env.through | fromjson)}' |
    "${socat}" -t120 - "UNIX-CONNECT:${socket}" | tail -n 1
}

: >"${here}/ssh-given"
: >"${here}/ssh-known"
answer=$(asked "${host_key}" "${built}" null)
[[ ${answer} == ok ]] || fail "root's door answered '${answer}' for a builder it vouches for"
here_now=$(holds "${built}")
[[ ${here_now} == yes ]] || fail "root's door said ok and the path isn't in this store"
grep -q "^hook@${lender} .* -i ${here}/key " "${here}/ssh-given" ||
  fail "root's ssh wasn't the settings' own link with root's key:"
grep -qx "${lender} ${host_key}" "${here}/ssh-known" ||
  fail "root's ssh wasn't held to the vouched host key:"
grep -q "^nix-offload: brought 1 path from ${lender}'s builder\$" "${here}/door.log" ||
  fail "the door didn't say what it brought:"

: >"${here}/ssh-given"
: >"${here}/ssh-known"
answer=$(asked "${host_key}" "${by_way}" 4242)
[[ ${answer} == ok ]] || fail "root's door answered '${answer}' through a builder's way"
here_now=$(holds "${by_way}")
[[ ${here_now} == yes ]] ||
  fail "root's door said ok through a way and the path isn't in this store"
grep -q -- "-o ConnectTimeout=30 -o Port=4242 -o HostKeyAlias=${lender} " "${here}/ssh-given" ||
  fail "root's ssh didn't go by the port asked:"
grep -qx "${lender} ${host_key}" "${here}/ssh-known" ||
  fail "through a way, root's ssh wasn't held to the vouched host key"

: >"${here}/ssh-given"
answer=$(asked 'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOther' "${built}" null)
[[ ${answer} == "refused: root doesn't vouch for a builder of ${lender}'s with that host key" ]] ||
  fail "root's door answered '${answer}' for a host key root doesn't vouch for"
[[ ! -s ${here}/ssh-given ]] ||
  fail "root's ssh was started for a builder root doesn't vouch for"
