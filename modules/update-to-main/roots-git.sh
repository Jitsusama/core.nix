#!/usr/bin/env bash
# Root's git for update-to-main on NixOS (roots-git.nix): git in a transient
# scope of its own, its memory capped with the page cache it reads counted,
# so its reads of a big repository are taken back in its own group rather
# than by the whole machine. On 4 December at 06:22, during an ask, root's
# git held 3 GB of a repository's packs when the kernel ran out of memory
# machine-wide and killed a session's git. The follower runs this as its
# person, who can't make a system scope, and so runs git as it is. It
# passes git's own words and answers on, so it has no help of its own.
set -euo pipefail

if [[ ${EUID} -eq 0 ]]; then
  exec @systemdRun@ --scope --quiet --collect \
    -p MemoryHigh=4G -p MemoryMax=8G -p MemorySwapMax=1G -- @git@ "$@"
fi
exec @git@ "$@"
