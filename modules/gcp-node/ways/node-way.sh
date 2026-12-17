# shellcheck shell=bash # writeShellApplication gives it bash.
# The room's own way, as mycelium's node reads it every 30 seconds
# (`--way`, node-starts.sh; KP0L6A 7a510f3b): one line, NAME ADDRESS KIND
# KEY KIND KEY. They are the VM's name as node-said keeps it, its inner
# address in numbers, where the rooms beside it dial it, the public half
# of the room bar's link key, which its own dials present and so what a
# sibling lets in, and the key its sshd answers with. Root runs it
# (nixos.nix's mycelium-way), since only root reaches the metadata server
# and reads the bar's key. Where the bar has laid no key yet it writes
# nothing, says so and ends well; the watch on that key runs it again
# once it's there. Written whole beside the file and renamed in, root's
# and open to read, since the node refuses a way file another account
# owns or anyone else may write.
set -euo pipefail
# Asked what it does, it says so and does nothing.
case ${1-} in
-h | --help)
  cat <<'EOF'
mycelium-way  says a made machine's own way

USAGE
  mycelium-way

  Run by root at boot and when the room bar's link key
  changes. It writes the one line the node tells the
  machines beside it: the machine's name, where they dial
  it, the bar's link key and the key its sshd answers by.

EXIT
  0 the way is written, or the bar has laid no key yet
  1 the name, the address or a key could not be read
EOF
  exit 0
  ;;
*) ;;
esac
# A key as SSH writes one: its kind and the key, one space between.
keyed='^[a-z0-9@.-]+ [A-Za-z0-9+/]+=*$'
name=$(<"${said:?}/name")
[[ ${name} =~ ^[a-z][a-z0-9-]*$ ]] || {
  printf 'mycelium-way: the name kept for this machine is not a room'\''s\n' >&2
  exit 1
}
if [[ ! -e ${linkKey:?} ]]; then
  printf 'mycelium-way: the room bar has laid no link key yet, so no way is said\n' >&2
  exit 0
fi
link=$(ssh-keygen -y -P '' -f "${linkKey}" </dev/null 2>/dev/null | cut -d' ' -f1-2) || link=
[[ ${link} =~ ${keyed} ]] || {
  printf 'mycelium-way: %s holds no key of its links\n' "${linkKey}" >&2
  exit 1
}
host=$(cut -d' ' -f1-2 -- "${hostKey:?}") || host=
[[ ${host} =~ ${keyed} ]] || {
  printf 'mycelium-way: %s holds no host key\n' "${hostKey}" >&2
  exit 1
}
# Asked as node-said asks (node-said.sh): reading no .curlrc, through no
# proxy, each try ended within 30 s and none started after 120 s.
address=$(curl -q --noproxy '*' -fsS --max-time 30 \
  --retry 20 --retry-max-time 120 --retry-all-errors --retry-delay 3 \
  -H 'Metadata-Flavor: Google' "${metadata:?}/instance/network-interfaces/0/ip") || {
  ended=$?
  printf 'mycelium-way: asking the metadata for the inner address failed, ending %d\n' "${ended}" >&2
  exit 1
}
octet='(25[0-5]|2[0-4][0-9]|1[0-9]{2}|[1-9]?[0-9])'
[[ ${address} =~ ^${octet}\.${octet}\.${octet}\.${octet}$ ]] || {
  printf 'mycelium-way: the metadata gave an inner address not in numbers\n' >&2
  exit 1
}
kept=$(mktemp "${way:?}.XXXXXX")
trap 'rm -f -- "${kept}"' EXIT
printf '%s %s %s %s\n' "${name}" "${address}" "${link}" "${host}" >"${kept}"
chmod 644 -- "${kept}"
mv -f -T -- "${kept}" "${way}"
