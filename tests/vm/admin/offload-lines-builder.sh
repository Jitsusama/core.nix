#!/usr/bin/env bash
# Stands in for a lent builder's hook account in offload-lines.nix, beside
# this: whatever root's link asks to run, it serves Nix's daemon over a
# store of the account's own, in its home, as a builder forces its hook to
# the daemon alone. That store is apart from the machine's, so what the
# test makes valid there is nothing the machine has until root brings it.
set -euo pipefail

NIX_REMOTE="local?root=${HOME}" exec nix-daemon --stdio
