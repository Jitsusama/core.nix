#!/usr/bin/env bash
# Sees that the words a node is started with for a realm whose links
# are held to their host keys (../links/held.nix) hold SSH itself to them: a
# real ssh dials a real sshd with those very words, the links file and
# the key files as a machine's configuration lays them, and links only
# where the far end answers with the key its own line declares,
# whatever the account's SSH configuration says of that machine.
#
# Usage: tests/holds-a-link-to-its-key.sh LINKS KEYS FOLDER OPTIONS
#
# LINKS is the links file, KEYS a folder of the key files beside it,
# FOLDER the folder the node's words name for them, and OPTIONS the
# node's --ssh-option words in the order it is given them, a line each,
# as SSH reads them. ssh, sshd and ssh-keygen are found on PATH. No
# login has to end well: SSH proves the far end's key before it signs
# in, so a dial that got as far as being refused its own key was let
# past the host's.
set -euo pipefail

links=$1 laid=$2 folder=$3 options=$4
port=${HOLDS_A_LINK_PORT:-22722}
work=$(mktemp -d)
sshd=
trap '[[ -z $sshd ]] || kill "$sshd" 2>/dev/null; rm -rf "$work"' EXIT

fail() {
	echo "holds-a-link-to-its-key: $*" >&2
	[[ ! -e $work/said ]] || sed 's/^/  ssh said: /' "$work/said" >&2
	exit 1
}

# The far machine: one sshd on this machine alone, answering with a key
# made here, which no configuration could have declared. It counts no
# refused login against the next dial, as an sshd otherwise does, since
# every dial here comes from the one address and some end refused.
ssh-keygen -q -t ed25519 -N '' -C '' -f "$work/answers"
ssh-keygen -q -t ed25519 -N '' -C '' -f "$work/signs-in"
cat >"$work/sshd_config" <<EOF
Port $port
ListenAddress 127.0.0.1
HostKey $work/answers
PidFile none
AuthorizedKeysFile $work/signs-in.pub
StrictModes no
UsePAM no
PasswordAuthentication no
KbdInteractiveAuthentication no
PerSourcePenalties no
MaxStartups 100
EOF
"$(command -v sshd)" -D -e -f "$work/sshd_config" 2>"$work/sshd-said" &
sshd=$!
for _ in $(seq 100); do
	(exec 3<>"/dev/tcp/127.0.0.1/$port") 2>/dev/null && break
	kill -0 "$sshd" 2>/dev/null || {
		cat "$work/sshd-said" >&2
		fail "the sshd standing in for the far machine ended as it started"
	}
	sleep 0.1
done
answers=$(cut -d' ' -f1,2 "$work/answers.pub")

# The lines the file dials, and the key files as the configuration laid
# them, in a folder this test may write.
grep -v -e '^#' -e '^$' "$links" >"$work/dials" || fail "the links file names no machine to dial"
mapfile -t dials <"$work/dials"
((${#dials[@]} >= 2)) || fail "the links file names fewer than two machines to dial"
mkdir "$work/keys"
cp "$laid"/* "$work/keys/"
chmod u+w "$work/keys"/*
# Each line's host, past any account, is what its key file is named for.
first=${dials[0]} second=${dials[1]}
first_keys=$work/keys/${first##*@} second_keys=$work/keys/${second##*@}
[[ -e $first_keys && -e $second_keys ]] ||
	fail "a line of the links file has no key file named for its host"
declared=$(cut -d' ' -f2,3 "$first_keys")
[[ $declared != "$answers" ]] || fail "the key declared is the one the sshd answers with"

# The node's words, naming the folder this test laid.
held=()
named=
while IFS= read -r option; do
	[[ $option != *"$folder"* ]] || named=yes
	held+=(-o "${option//"$folder"/"$work/keys"}")
done <"$options"
[[ -n $named ]] || fail "no --ssh-option of the node names the folder of key files, $folder"

# The account's own SSH configuration, which sends each name to the
# sshd at another address and port, as a machine's may, and does all it
# can to take any key: it checks none, and names known hosts of its own
# that hold the sshd's key under every name.
echo "* $answers" >"$work/account-knows"
{
	for dial in "${dials[@]}" unlisted; do
		echo "Host ${dial##*@}"
		echo "  HostName 127.0.0.1"
		echo "  Port $port"
	done
	cat <<EOF
Host *
  StrictHostKeyChecking no
  UserKnownHostsFile $work/account-knows
  GlobalKnownHostsFile $work/account-knows
  IdentityFile $work/signs-in
  IdentitiesOnly yes
  BatchMode yes
EOF
} >"$work/config"

# Dials `$1` with the words after it, keeping what ssh said, and says in
# `fared` how the dial went: `past` the far end's key, where it ended
# well or was refused only its own; `refused` at that key; or `neither`.
fared=
dial() {
	local to=$1
	shift
	fared=neither
	if ssh -F "$work/config" "$@" "$to" true >"$work/said" 2>&1; then
		fared=past
	elif grep -q 'Host key verification failed' "$work/said"; then
		fared=refused
	elif grep -q 'Permission denied (' "$work/said"; then
		fared=past
	fi
}

# Without the node's words the account's configuration takes the sshd's
# key, so each refusal below is the words' own.
dial "$first"
[[ $fared == past ]] || fail "the sshd isn't reached even by a dial that checks no key"

# The key a line declares is not the one the far end answers with: its
# dial is refused, though the account's configuration would take it.
dial "$first" "${held[@]}"
[[ $fared == refused ]] ||
	fail "a far end answering with another key than its line declares was let in"

# The second line's file holds the key the far end answers with, and the
# first's still doesn't: each line is held to its own, so the second
# links and the first is refused still.
echo "* $answers" >"$second_keys"
dial "$second" "${held[@]}"
[[ $fared == past ]] || fail "a far end answering with the key its line declares was refused"
dial "$first" "${held[@]}"
[[ $fared == refused ]] || fail "a line was let in by the key another line declares"

# The first line's own file holding it, it links too.
echo "* $answers" >"$first_keys"
dial "$first" "${held[@]}"
[[ $fared == past ]] || fail "a far end answering with the key its line declares was refused"

# A name with no key file is refused, as a bare name beside these
# would be, and so is a line whose file is gone.
dial unlisted "${held[@]}"
[[ $fared == refused ]] || fail "a name no key was declared for was let in"
rm "$first_keys"
dial "$first" "${held[@]}"
[[ $fared == refused ]] || fail "a line whose key file is gone was let in"
