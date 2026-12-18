#!/usr/bin/env bash
# The dev shell's cargo: an agent's goes through `nix-offload cargo`, which
# sends a whole suite of a committed tree to a lent builder and runs the
# rest here in night-shift's turn, one heavy job at a time on the machine
# (offload/src/cargo.rs): a build, check or doc, and a suite of a tree
# with changes or with no builder standing. On a machine that says it
# sends its builds away, nothing that compiles runs here: it goes to a
# lent builder or the machine's program, or is refused aloud
# (offload/src/cargo/handed.rs). A person's, one already
# running elsewhere, and one where the nix-offload installed is too old to
# know `cargo` is cargo itself. It passes cargo's own words and answers
# on, so it has no help of its own.
#
# An agent is a pi session's command: pi sets PI_SESSION_ID in every shell
# it starts (as pineapple reads it), and in a terminal PI_CODING_AGENT too,
# which a session in the shared pi host doesn't, so either counts. pi
# leaves both out of a terminal it opens for the person (the harness's
# SESSION_ONLY_VARIABLES), though a server an agent started, such as
# tmux, hands its own on; such a person's cargo then goes too, saying so,
# and NIX_OFFLOAD_CARGO=here runs it here, saying so.
#
# Where an agent's cargo is cargo itself after all, on a machine that
# says it sends its builds away, the shim says so and why: a mark that
# the run was sent here, which anything can set, and a nix-offload
# missing from the path each compiled there with no word, the one thing
# such a machine rules out. It says so of every subcommand, since only
# nix-offload knows which compile.
set -euo pipefail

# cargo looks for a subcommand, such as clippy, in its home's bin ahead of
# the path, unless that folder is on the path already, where the path's
# order holds. On a Mac with rustup, rustup's older clippy there would
# answer rather than the shell's, which the checks run. Put at the path's
# end, it's looked in only after everything the shell gives.
home=${CARGO_HOME:-${HOME:+$HOME/.cargo}}
if [ -n "$home" ]; then
	export PATH="${PATH:+$PATH:}$home/bin"
fi

# Asked with no words, a nix-offload that knows `cargo` runs what it's
# named, here true; an older one refuses, as it would the real run, so
# a machine not yet switched to it keeps its cargo working.
if [ -n "${PI_CODING_AGENT:-}${PI_SESSION_ID:-}" ]; then
	if [ -n "${WORK_RUNS_ELSEWHERE:-}" ]; then
		why="it is marked as a run sent here"
	elif command -v nix-offload >/dev/null 2>&1 &&
		nix-offload cargo --cargo @true@ -- >/dev/null 2>&1; then
		exec nix-offload cargo --cargo @cargo@ -- "$@"
	else
		why="no nix-offload on the path knows cargo"
	fi
	# The machine's file is found as nix-offload finds it: under XDG's
	# config folder where that is a whole path, else the home's where
	# that is one, else nowhere, and by its name, not what it leads to
	# (offload/src/away.rs). The line doesn't name the mark, which is
	# no way round for a caller to learn here.
	away=
	case ${XDG_CONFIG_HOME:-} in
	/*) away=$XDG_CONFIG_HOME/nix-offload/sends-away ;;
	*)
		case ${HOME:-} in
		/*) away=$HOME/.config/nix-offload/sends-away ;;
		*) ;;
		esac
		;;
	esac
	if [ -n "$away" ] && { [ -e "$away" ] || [ -L "$away" ]; }; then
		# Said where it can be: a caller that closed what it's said to
		# still gets its cargo.
		echo "nix-offload: cargo runs on this machine, which sends its builds away, since $why" \
			>&2 || true
	fi
fi
exec @cargo@ "$@"
