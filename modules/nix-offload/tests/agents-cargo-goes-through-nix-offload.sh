#!/usr/bin/env bash
# Proves the dev shell's cargo (cargo.sh): an agent's, from pi in a
# terminal or a session in the shared pi host, goes through
# `nix-offload cargo`, naming cargo itself and keeping each word whole,
# while a person's, one already running on a lent builder, one where
# nix-offload isn't installed and one where it's too old to know `cargo`
# run cargo itself. Each stand-in says the words it was given, one a line.
# Over cargo itself, a subcommand the shell gives answers ahead of one in
# cargo's home, as rustup's clippy is on a Mac.
set -euo pipefail

shim=$1
cargo=$2
real=$3

# A nix-offload that knows cargo runs what it's named when given no words,
# as offload/src/cargo.rs does, and an older one refuses the subcommand.
knowing=$(mktemp -d)
cat >"$knowing/nix-offload" <<EOF
#!$BASH
if [ "\$1" != cargo ] || [ "\$2" != --cargo ] || [ "\$4" != -- ]; then exit 64; fi
if [ "\$#" = 4 ]; then exec "\$3"; fi
printf '%s\n' nix-offload "\$@"
EOF
older=$(mktemp -d)
printf '#!%s\necho "nix-offload: --rate takes a price" >&2\nexit 64\n' "$BASH" \
	>"$older/nix-offload"
chmod +x "$knowing/nix-offload" "$older/nix-offload"

expect() {
	local what=$1 wanted=$2
	shift 2
	local said code=0
	said=$("$@") || code=$?
	if [ "$code" != 0 ]; then
		printf '%s: the shim exited %s, saying:\n%s\n' "$what" "$code" "$said" >&2
		exit 1
	fi
	if [ "$said" != "$wanted" ]; then
		printf '%s, but it said:\n%s\nwhere it should have said:\n%s\n' \
			"$what" "$said" "$wanted" >&2
		exit 1
	fi
}

expect "an agent's cargo didn't go through nix-offload" \
	"$(printf '%s\n' nix-offload cargo --cargo "$cargo" -- test 'a b')" \
	env -i PATH="$knowing" PI_CODING_AGENT=1 "$shim" test 'a b'

expect "a hosted session's cargo didn't go through nix-offload" \
	"$(printf '%s\n' nix-offload cargo --cargo "$cargo" -- test 'a b')" \
	env -i PATH="$knowing" PI_SESSION_ID=x "$shim" test 'a b'

expect "a person's cargo didn't run cargo itself" \
	"$(printf '%s\n' cargo test 'a b')" \
	env -i PATH="$knowing" "$shim" test 'a b'

expect "a cargo with the session's variable set empty didn't run cargo itself" \
	"$(printf '%s\n' cargo test)" \
	env -i PATH="$knowing" PI_SESSION_ID= "$shim" test

expect "a hosted session's cargo on a lent builder didn't run cargo itself" \
	"$(printf '%s\n' cargo test)" \
	env -i PATH="$knowing" PI_SESSION_ID=x WORK_RUNS_ELSEWHERE=1 "$shim" test

expect "an agent's cargo on a lent builder didn't run cargo itself" \
	"$(printf '%s\n' cargo test)" \
	env -i PATH="$knowing" PI_CODING_AGENT=1 WORK_RUNS_ELSEWHERE=1 "$shim" test

expect "an agent's cargo without nix-offload didn't run cargo itself" \
	"$(printf '%s\n' cargo test)" \
	env -i PATH=/var/empty PI_CODING_AGENT=1 "$shim" test

expect "an agent's cargo beside a nix-offload too old for it didn't run cargo itself" \
	"$(printf '%s\n' cargo test)" \
	env -i PATH="$older" PI_CODING_AGENT=1 "$shim" test

# The shell's clippy and rustup's, each saying whose it is.
shell=$(mktemp -d)
person=$(mktemp -d)
mkdir -p "$person/.cargo/bin" "$person/elsewhere/bin"
printf '#!%s\necho "%s"\n' "$BASH" "the shell's clippy" >"$shell/cargo-clippy"
printf '#!%s\necho "%s"\n' "$BASH" "rustup's clippy" >"$person/.cargo/bin/cargo-clippy"
cp "$person/.cargo/bin/cargo-clippy" "$person/elsewhere/bin/cargo-clippy"
# And a subcommand only cargo's home holds, as one cargo installed is.
printf '#!%s\necho "%s"\n' "$BASH" "the home's own" >"$person/.cargo/bin/cargo-mine"
cp "$person/.cargo/bin/cargo-mine" "$person/elsewhere/bin/cargo-mine"
chmod +x "$shell/cargo-clippy" "$person/.cargo/bin/cargo-clippy" \
	"$person/elsewhere/bin/cargo-clippy" "$person/.cargo/bin/cargo-mine" \
	"$person/elsewhere/bin/cargo-mine"

expect "cargo took the clippy in the person's home ahead of the shell's" \
	"the shell's clippy" \
	env -i PATH="$shell" HOME="$person" "$real" clippy

expect "cargo took the clippy in CARGO_HOME ahead of the shell's" \
	"the shell's clippy" \
	env -i PATH="$shell" HOME="$person" CARGO_HOME="$person/elsewhere" "$real" clippy

expect "cargo no longer found a subcommand only the person's home holds" \
	"the home's own" \
	env -i PATH="$shell" HOME="$person" "$real" mine

rm "$person/.cargo/bin/cargo-mine"
expect "cargo no longer found a subcommand only CARGO_HOME holds" \
	"the home's own" \
	env -i PATH="$shell" HOME="$person" CARGO_HOME="$person/elsewhere" "$real" mine
