#!/usr/bin/env bash
# Root's git for update-to-main on NixOS (roots-git.nix): git in a transient
# scope of its own, its memory capped with the page cache it reads counted,
# so its reads of a big repository are taken back in its own group rather
# than by the whole machine. On 4 December at 06:22, during an ask, root's
# git held 3 GB of a repository's packs when the kernel ran out of memory
# machine-wide and killed a session's git. The follower runs this as its
# person, who can't make a system scope, and so runs git as it is. It
# passes git's own words and answers on, so it has no help of its own.
#
# systemd-run answers 1 itself when it can't make the scope, as when its
# manager is slow under the very pressure this is for, and git's callers
# read 1 as git's own answer: a descent check would take it for a rewritten
# main. So the wrapper runs itself in the scope and marks that it got
# there, and a scope that wasn't made runs git uncapped, as before, saying
# so, rather than answering for it.
set -euo pipefail

if [[ ${EUID} != "@root@" ]]; then
  exec @git@ "$@"
fi

if [[ -n ${UPDATE_TO_MAIN_GIT_IN_SCOPE:-} ]]; then
  : > "${UPDATE_TO_MAIN_GIT_IN_SCOPE}"
  unset UPDATE_TO_MAIN_GIT_IN_SCOPE
  exec @git@ "$@"
fi

marks=$(mktemp -d)
# update-to-main ends the process group this leads, git with it, when an
# update is stopped or a read has heard what it needed; the marks folder
# goes either way, rather than staying in /tmp after each.
trap 'rm -rf "${marks}"' EXIT
trap 'exit 143' TERM
answer=0
UPDATE_TO_MAIN_GIT_IN_SCOPE=${marks}/in-scope @systemdRun@ --scope --quiet --collect \
  -p MemoryHigh=4G -p MemoryMax=8G -p MemorySwapMax=1G -- "$0" "$@" || answer=$?
if [[ -e ${marks}/in-scope ]]; then
  rm -rf "${marks}"
  exit "${answer}"
fi
rm -rf "${marks}"
echo "update-to-main: systemd-run made no scope for git (it answered ${answer}), so git runs uncapped" >&2
exec @git@ "$@"
