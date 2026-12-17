# shellcheck shell=bash # writeShellApplication gives it bash.
# The mycelium a made machine's node links run (nixos.nix): for the
# account owning the node's links alone, the build that account took, at
# the link its take moves, once the take has committed and where that
# leads to a mycelium in the store other than this program; else the
# image's own. So a committed take moves the node and every link dialled
# into it together, home's and each sibling's, and no let-in line names a
# build of its own (KP0L6A bd4eebcd, 626fe12b). A build still on trial,
# mycelium.was beside its link (node-starts.sh), is not followed, so home
# keeps a way in known to work while the node tries it (KP0L6A
# 15278c21). A mycelium.started alone is no trial: a start is counted
# only beside mycelium.was (node-starts.sh; mycelium's take/started.rs).
# Mycelium's commit and point-back (take/pointed.rs) and node-starts.sh's
# point-back each remove mycelium.was first, so one cut off between its
# removes leaves mycelium.started with the link already naming the build
# that stands: the link is followed and the run says the mark is left,
# which the node's next start takes away, as mycelium's next take does
# one that's no folder (take/pointed.rs; KP0L6A 4dca3e10; 1OGSE7
# c46d9ffa, 436ffe75, 404ca6d9, 570708fc). Worker, each seat and any other
# account but root run the build root published as the committed take's
# (mycelium-taken-publish.sh), so a seat's mycelium is never older than
# its node (KP0L6A 1a2c69b4, 7db217c1), but only where that file is a
# regular one, written by root ($publisher) in a folder of root's, and
# names a mycelium in the store that can be run; else the image's own
# (HBZALA 0cadda98). Root ($root) always runs the image's own, never a
# build mycelium's account chose. What it runs
# it marks as followed, so a build that leads back here, by a link to
# this program or one that runs it, runs the image's own rather than
# this one again without end (1OGSE7 d26a3343). Where the hand's file
# stands, a regular file owned by root or by the folder it lies in, which
# the image makes worker's, every account runs the image's own whatever
# take is committed: the way back for a build whose dialled end fails once
# it has committed (KP0L6A 713dc23b; PUR3W9 0d4cf6b3). A run for the
# links' account that runs the image's own as a take is tried, its link
# moved or leading nowhere, the take's beside a mark left alone, or a
# build that led back here, says so to the journal, never the dialled
# stream; its others, asked once a minute by each far end, say nothing
# (VTE40Q 280d817a), save the hand's file, said once as it comes and once
# as it goes: a fenced session may lay it, so it must leave a trace
# (HBZALA 1d6a15de; 1OGSE7 da928d57). The run that lays the mark
# $links/hand-said, made only where none is, says it came, and the one
# that takes the mark away says it went, so two at once say it once; a
# line the journal won't take puts the mark back as it was, so the next
# dial says it. The other
# accounts' runs, mostly a person's commands, say
# nothing, save one line to stderr where the published file stands with
# words but no mycelium to run came of them, as where a fence refuses
# its read. The image's own is $own,
# the links' folder $links, the hand's file $hand, the published file
# $published, the account that writes it $publisher, root's $root and
# what says to the journal $say, each given by mycelium-as-taken.nix.
#
# What it runs finds itself first on its PATH, save as below: a served
# end ends once the first mycelium on its PATH, links resolved, is
# another file than the one it began as (mycelium's install.rs), and
# this program, first on the
# system's PATH, is such a file, so every dialled end ended each minute
# on image 10's rooms (KP0L6A 95e7a873; PUR3W9 1453bda3). A followed
# take's folder is named through its link, so a later take still ends
# the link and its redial runs the new build. While a take is on trial,
# mycelium.was beside its link, or its link moved while read, the link's
# folder comes first, ahead of the image's own: such an end ends within
# a minute and redials, so one dialled during a trial moves onto the take
# once it commits rather than staying on the image's own (1OGSE7
# e9f5e09d). Where no link is kept yet, as before a room's first
# take, the link's folder comes first as well: it names nothing until
# the take lays the link, and then names the take's build, so an end
# dialled before the first take ends and redials onto it rather than
# staying on the image's own for good (KP0L6A 28826a3f, 4db70067).
# Whether a link is kept is decided at its first read, so a first take
# laying it after the second read still comes first (1OGSE7 c46d9ffa). A
# link naming a store path the store lacks, as a boot disk swapped under
# a room's carried state leaves it, comes first too: it names nothing
# until a take brings that build, and then the end ends and redials onto
# it, where with the image's own first home's end stood on it for good
# (KP0L6A c96960c0, 34eed4bc). Any other link that leads nowhere keeps
# the image's own first.
owner=$(stat -c %u -- "${links:?}" 2>/dev/null) || owner=
first=
# A build followed here that runs this again, by a link to this program
# or one that runs it, ends on the image's own below, and says so.
if [[ -n "${MYCELIUM_AS_TAKEN_FOLLOWED-}" && "${owner}" == "${EUID}" ]]; then
  "${say:?}" -t mycelium-as-taken -- "a dialled end runs the image's own: the build it followed runs this again" 2>/dev/null || :
fi
if [[ -z "${MYCELIUM_AS_TAKEN_FOLLOWED-}" && "${owner}" == "${EUID}" ]]; then
  # The link is read before the marks, since a take writes mycelium.was
  # before it moves the link: one landing between the two reads is seen on
  # trial rather than its trial build run (1OGSE7 f0bfdb9e). It is read
  # again after the marks, and followed only where both reads agree, since
  # a point-back moves the link and then removes the marks: one landing
  # between the reads is seen as a moved link rather than the trial run
  # that just failed (1OGSE7 0849ba20).
  taken=$(realpath -e -- "${links}/mycelium" 2>/dev/null) || taken=
  kept=
  if [[ -e "${links}/mycelium" || -L "${links}/mycelium" ]]; then
    kept=1
  fi
  laid=$(stat -c %u -- "${hand:?}" 2>/dev/null) || laid=
  folder=$(stat -c %u -- "${hand%/*}" 2>/dev/null) || folder=
  stands=
  if [[ -f "${hand}" && ! -L "${hand}" ]] && [[ "${laid}" == 0 || "${laid}" == "${folder}" ]]; then
    stands=1
    if (set -o noclobber && : >"${links}/hand-said") 2>/dev/null; then
      "${say:?}" -t mycelium-as-taken -- "a dialled end runs the image's own: the hand's file ${hand} stands, so every one does until it goes" 2>/dev/null ||
        rm -f -- "${links}/hand-said" 2>/dev/null || :
    fi
  elif [[ -e "${links}/hand-said" ]] && rm -- "${links}/hand-said" 2>/dev/null; then
    "${say:?}" -t mycelium-as-taken -- "the hand's file ${hand} is gone, so a dialled end runs the take where one has committed" 2>/dev/null ||
      { : >"${links}/hand-said"; } 2>/dev/null || :
  fi
  if [[ -n "${stands}" ]]; then
    why=
  elif [[ -e "${links}/mycelium.was" || -L "${links}/mycelium.was" ]]; then
    why="the take is on trial"
    first="${links}/mycelium/bin:"
  elif again=$(realpath -e -- "${links}/mycelium" 2>/dev/null) || again=
    [[ "${again}" != "${taken}" ]]; then
    why="the take's link moved while it was read"
    first="${links}/mycelium/bin:"
  elif [[ "${taken}" == /nix/store/?* && -f "${taken}/bin/mycelium" && -x "${taken}/bin/mycelium" ]]; then
    # Said only of a mark left alone: a far end asks this once a minute,
    # so the take's own run says nothing (VTE40Q 280d817a).
    if [[ -e "${links}/mycelium.started" || -L "${links}/mycelium.started" ]]; then
      "${say:?}" -t mycelium-as-taken -- "a dialled end runs the take's ${taken}, a mycelium.started left alone beside it, as a commit or a point-back cut off leaves it" 2>/dev/null || :
    fi
    export MYCELIUM_AS_TAKEN_FOLLOWED=1
    export PATH="${links}/mycelium/bin:${PATH}"
    exec "${taken}/bin/mycelium" "$@"
  elif [[ -n "${kept}" ]] && named=$(readlink -m -- "${links}/mycelium" 2>/dev/null) &&
    [[ "${named}" == /nix/store/?* && ! -e "${named}" ]]; then
    why="the take's link names ${named}, which the store lacks, so it comes first"
    first="${links}/mycelium/bin:"
  elif [[ -n "${kept}" ]]; then
    why="the take's link leads to no mycelium in the store"
  else
    why=
    first="${links}/mycelium/bin:"
  fi
  # The hand's file standing, said above, or no link kept, lasts, so it
  # says nothing here; a trial, a moved link or one leading nowhere says
  # why.
  [[ -z "${why}" ]] || "${say:?}" -t mycelium-as-taken -- "a dialled end runs the image's own: ${why}" 2>/dev/null || :
elif [[ -z "${MYCELIUM_AS_TAKEN_FOLLOWED-}" && "${EUID}" != "${root:?}" ]]; then
  # Another account's: the build root published, its folder first on its
  # PATH, as a followed take's is.
  laid=$(stat -c %u -- "${hand:?}" 2>/dev/null) || laid=
  folder=$(stat -c %u -- "${hand%/*}" 2>/dev/null) || folder=
  wrote=$(stat -c %u -- "${published:?}" 2>/dev/null) || wrote=
  held=$(stat -c %u -- "${published%/*}" 2>/dev/null) || held=
  build=
  stood=
  unread=
  if [[ -f "${hand}" && ! -L "${hand}" ]] && [[ "${laid}" == 0 || "${laid}" == "${folder}" ]]; then
    :
  elif [[ -f "${published}" && ! -L "${published}" && "${wrote}" == "${publisher:?}" && "${held}" == "${publisher}" ]]; then
    stood=1
    # Unread only where it can't be opened: a first line with no line
    # end is read all the same (1OGSE7 da928d57).
    { read -r build || :; } 2>/dev/null <"${published}" || unread=1
  fi
  if [[ "${build}" =~ ^/nix/store/[^/]+$ && -f "${build}/bin/mycelium" && -x "${build}/bin/mycelium" ]]; then
    export MYCELIUM_AS_TAKEN_FOLLOWED=1
    export PATH="${build}/bin:${PATH}"
    exec "${build}/bin/mycelium" "$@"
  fi
  # A published file whose first line has words of which no mycelium
  # came, or that a fence won't let be read, says so, since the image's
  # own it then runs may be older than its node (1OGSE7 1246d28c, HBZALA
  # 77a56e66); a stderr that can't be written to stops nothing, the
  # image's own running all the same (1OGSE7 63e9a8ef).
  [[ -z "${stood}" || ! -s "${published}" ]] || [[ -z "${build}" && -z "${unread}" ]] ||
    echo "mycelium: no mycelium to run came of the node's take in ${published}, so this is the image's own" >&2 || :
fi
own=${own:?}
export PATH="${first}${own%/*}:${PATH}"
exec "${own}" "$@"
