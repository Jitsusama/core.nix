# shellcheck shell=bash
# Says on the desktop how the quest backup stands, in one notice: that it
# failed, which a later failure replaces rather than piling up beside, and
# then, once a run succeeds, that it backed up again and when. The notice's
# id is kept between runs for that, since each run is a unit of its own.
#
# A failure says so only once nothing has landed for two hours: an hour
# whose tries all meet a busy uplink loses nothing the next hour's run
# doesn't push, and on 15 November a notice for each such hour was noise;
# but on 17 November nothing landed for 16 hours. When a backup last landed
# is kept beside the id; with none kept, the first failure starts the
# clock, so a new machine is told after two hours too. A failed run that
# pushed some bundles before the rest dropped landed them, so a failure
# whose backup has pushed more since the last notice.sh run restarts the
# clock too. A remote sent again what it had lost can leave what was
# pushed where it stood, when a run ends on the bundle it last pushed, and
# such a run restarts no clock.
#
# stopped is for after every run, as systemd says how it ended: it counts
# as succeeded only for a run that exited 0 by itself. systemd calls a run
# it stopped with SIGTERM a success too, and a run cut short like that
# backed nothing up; it leaves every file as it was, for the failure
# handler that follows to read.
#
# A run that exited 77 by itself waited: it reached the remote, nothing
# failed, and a bundle too heavy to go up while Joel is at the machine
# waits for him to be away, with every bundle since behind it. It landed
# nothing, so it leaves when a backup last landed as it was, and keeps
# when the remote was last reached beside it: a failure's two hours count
# from the later of the two, since they are of failing, and with the
# clock left running the first hour a busy uplink dropped after a few
# waits said nothing had backed up for two hours.
#
# A run that exited 75 left the hour to another backup still running
# (src/cli/mod.rs): it failed at nothing, so it starts a failure's two
# hours again as a wait does, and whatever the other backup landed counts
# as landing. A backup left at a prompt holds every hour's run like that,
# so once nothing has landed for two hours it says so, once, at normal
# urgency. The two hours are of nothing landing, as a wait's are, so the
# first such run may say so, of a backup sent by hand as of one left at
# a prompt; never over a failure's, which still stands.
#
# A notice in front is held to what it says. Which it is, and the time
# it says nothing has backed up since, are kept beside its id:
#
# - Hours that wait for him and hours left to another backup may come
#   turn about, and each saying so over the other's notice was a notice
#   an hour. So the first of one kind after the other's notice says
#   both, once, and that stands for either until something lands.
# - A run that fails after the notice that another backup runs would
#   leave it saying so of an hour that failed. Whether the other backup
#   ended isn't known: a run may fail before it asks for the lock, and
#   the next hour may be left to another again. So it says both at
#   once, at normal urgency, though a failure otherwise waits its two
#   hours, and that stands under hours that fail and hours left to
#   another backup until something lands or two hours of failing say so
#   critically. A run that waits for him says what waits over it, as it
#   does over a failure's.
# - Bundles landed since the notice in front said nothing had: the
#   first run to find them says when it last backed up over it,
#   whichever kind of run that is, since another backup's bundles and a
#   failed run's count. A clock started again because none was kept is
#   no landing, and says nothing, in that run or a later one; nor is a
#   repository git can't read what was pushed from.
#
# Waiting is not failing, but it is not backing up either, and home.nix
# holds a lost laptop to an hour's work. So once nothing has landed for
# two hours a run that waits says so, once, at normal urgency, with when
# a backup last landed and how to send it now; before this a stuck sign
# of him held every bundle for a day of runs and the desktop said
# nothing. It replaces a failure's notice too, with the same words, or
# with when the last bundles landed where a failed run has landed some
# since, and never that the backup works again: it has only reached the
# remote, and a bundle that fails each night and waits each day would
# have looked well each morning.
#
# It is run as notice.sh failed|succeeded|waited|left|stopped STATE REPO,
# where STATE is the folder it keeps the notice's id and those times in,
# and REPO the backup's repository. Its help takes the shape every command
# of ours does (docs/commands.md), by hand.
set -euo pipefail

case "${1:-}" in
  -h | --help)
    cat << 'EOF'
quest-backup-notice  say how the quest backup stands

  The backup's units run it after every run, with how
  the run ended, the folder it keeps the notice's id
  and times in, and the backup's repository. It says
  on the desktop, in one notice, that nothing has
  backed up for two hours, and then that it has again.

EXAMPLES
  quest-backup-notice stopped STATE REPOSITORY
  quest-backup-notice failed STATE REPOSITORY

EXIT
  0   said, or nothing to say
  64  the first word names no way a run ended
EOF
    exit 0
    ;;
  *) ;;
esac

# A word that names no way a run ended is refused before anything is
# read or kept: what was pushed is news once, to the run that finds it.
mode=${1:-}
case ${mode} in
  failed | succeeded | waited | left | stopped) ;;
  *)
    echo "notice.sh: say failed, succeeded, waited, left or stopped, not ${mode:-nothing}" >&2
    exit 64
    ;;
esac
if [[ ${mode} == stopped ]]; then
  if [[ ${SERVICE_RESULT:-} != success || ${EXIT_CODE:-} != exited ]]; then
    exit 0
  fi
  case ${EXIT_STATUS:-} in
    0) mode=succeeded ;;
    77) mode=waited ;;
    75) mode=left ;;
    *) exit 0 ;;
  esac
fi

kept=$2/failed-notice
says=$2/notice-says
landed=$2/landed
reached=$2/reached
seen=$2/pushed
started=$2/started
waiting=$2/waiting-notice
quiet_for=$((2 * 60 * 60))
# What the backup last pushed, which every bundle that lands moves, or
# nothing before its first push or from a repository git can't read.
repository=${3:?notice.sh: say which repository the backup keeps}
pushed=$(git --git-dir="${repository}" rev-parse --quiet --verify refs/age/pushed) || pushed=""
# Whether this run finds bundles pushed since the last: what was pushed
# is read, and differs from what the last run kept. Nothing read is no
# news of a landing, so what was kept stays for the run that can read.
last_seen=""
found_pushed=no
if [[ -s ${seen} ]]; then
  last_seen=$(< "${seen}")
  if [[ -n ${pushed} && ${pushed} != "${last_seen}" ]]; then
    found_pushed=yes
  fi
fi
if [[ -n ${pushed} || ! -e ${seen} ]]; then
  echo "${pushed}" > "${seen}"
fi
shown=()
# Which notice is in front (failed, waited, left, either for waited and
# left, or mixed for left and failed) and the time it says nothing has
# backed up since; a notice nothing is kept of is a failure's, as every
# one was before this file.
front=""
front_since=""
if [[ -s ${kept} ]]; then
  shown=("--replace-id=$(< "${kept}")")
  if [[ -s ${says} ]]; then
    read -r front front_since < "${says}" || true
  fi
  if [[ ! ${front} =~ ^(waited|left|either|mixed)$ ]]; then
    front=failed
    # Before this file kept what a notice says, a wait's was marked by
    # its id kept twice: read so, it says no time, and the next run that
    # waits says what waits afresh. What it says is kept at once, since
    # the mark goes below and a run that says nothing, as a failure in
    # its two hours, would leave the next to read a failure's notice.
    if [[ ! -s ${says} && -s ${waiting} && $(< "${waiting}") == "$(< "${kept}")" ]]; then
      front=waited
      echo "${front}" > "${says}"
    fi
  fi
fi
# That mark goes, since a version put back would read it as the notice
# there now.
rm -f "${waiting}"

# The time a file keeps, in seconds since 1970, or nothing for no file or
# one that holds anything else: a time goes into arithmetic, which would
# run what a damaged file says, and reads a number that starts with 0 as
# octal. A time yet to come is none either, since counting from it keeps
# every notice quiet until the clock catches up.
kept_time() {
  local time="" now
  now=$(date +%s)
  if [[ -s $1 ]]; then
    time=$(< "$1")
  fi
  if [[ ${time} =~ ^[1-9][0-9]{0,11}$ ]] && ((time <= now)); then
    echo "${time}"
  fi
}

# When a backup last landed, which a run that finds bundles pushed moves
# whatever else became of it, and whether that is known. With none kept,
# a run that failed, waited or left its hour starts the clock, and no
# bundle landed then: that it was started is kept beside it, so a later
# run doesn't read the start as a landing.
landed_last=$(kept_time "${landed}")
landing_known=yes
if [[ -e ${started} ]]; then
  landing_known=no
fi
if [[ ${mode} =~ ^(failed|waited|left)$ ]] && [[ -z ${landed_last} || ${found_pushed} == yes ]]; then
  landed_last=$(date +%s)
  echo "${landed_last}" > "${landed}"
  if [[ ${found_pushed} == yes ]]; then
    rm -f "${started}"
    landing_known=yes
  else
    : > "${started}"
    landing_known=no
  fi
fi

# Says a notice that stays in front, over the one there: $1 is which it
# is, $2 the time it says nothing has backed up since, $3 its urgency,
# $4 and $5 its words. A replaced notice keeps its id, so the id alone
# wouldn't say which is shown.
stays() {
  notify-send --print-id "${shown[@]}" --urgency="$3" --app-name=quest-backup "$4" "$5" \
    > "${kept}.new"
  mv "${kept}.new" "${kept}"
  echo "$1 $2" > "${says}"
}

# Says $1 and $2 over the notice in front and keeps no notice after:
# replaced rather than withdrawn, since the desktop counts a withdrawn
# notice as read, and Joel may not have read that one.
passes() {
  notify-send "${shown[@]}" --urgency=normal --app-name=quest-backup "$1" "$2"
  rm -f "${kept}" "${says}"
}

# Says yes when the notice in front says nothing has backed up since a
# time before the one bundles last landed at, $1, or no time that can be
# read, as kept_time reads one, and no otherwise. Said rather than
# returned, since a function asked in a condition runs with set -e off.
says_an_older_time() {
  local now
  now=$(date +%s)
  if [[ -z ${front} ]]; then
    echo no
  elif [[ ! ${front_since} =~ ^[1-9][0-9]{0,11}$ ]] || ((front_since > now || front_since < $1)); then
    echo yes
  else
    echo no
  fi
}

# Says yes when bundles landed after the notice in front said nothing
# had, $1 being when they last did, and no otherwise: under two hours
# ago, at a time that is known, and later than the notice says.
landed_since_the_notice() {
  local now older
  now=$(date +%s)
  older=$(says_an_older_time "$1")
  if [[ ${landing_known} == yes && ${older} == yes ]] && ((now - $1 < quiet_for)); then
    echo yes
  else
    echo no
  fi
}

case ${mode} in
  failed)
    now=$(date +%s)
    last=${landed_last}
    was_reached=$(kept_time "${reached}")
    if [[ -n ${was_reached} ]] && ((was_reached > last)); then
      last=${was_reached}
    fi
    if ((now - last < quiet_for)); then
      landed_since=$(landed_since_the_notice "${landed_last}")
      if [[ ${landed_since} == yes ]]; then
        at=$(date --date="@${landed_last}" +%H:%M)
        passes "The quest backup landed bundles" \
          "Last backed up at ${at}; this hour's run failed, and journalctl --user -u quest-backup says why."
      elif [[ ${front} == left ]]; then
        since=$(date --date="@${landed_last}" '+%a %H:%M')
        stays mixed "${landed_last}" normal \
          "The quest backup waited, then failed" \
          "Nothing has backed up since ${since}: another quest-backup held the hour at times, and a run since failed; journalctl --user -u quest-backup says why."
      fi
      exit 0
    fi
    stays failed "${landed_last}" critical \
      "The quest backup failed" \
      "Nothing has backed up for 2 hours; journalctl --user -u quest-backup says why."
    ;;
  waited)
    now=$(date +%s)
    last=${landed_last}
    echo "${now}" > "${reached}"
    if ((now - last < quiet_for)); then
      # A failed run pushed some bundles before the rest dropped, or
      # this one landed the light bundles ahead of the heavy one.
      landed_since=$(landed_since_the_notice "${last}")
      if [[ ${landed_since} == yes ]]; then
        at=$(date --date="@${last}" +%H:%M)
        title="The quest backup landed bundles"
        if [[ ${front} == failed ]]; then
          title="The quest backup reaches its remote again"
        fi
        passes "${title}" \
          "Last backed up at ${at}; a bundle too heavy for your day waits until you are away."
      fi
      exit 0
    fi
    since=$(date --date="@${last}" '+%a %H:%M')
    older=$(says_an_older_time "${last}")
    if [[ ${older} == yes ]]; then
      front=""
    fi
    case ${front} in
      waited | either) ;;
      left)
        stays either "${last}" normal \
          "The quest backup still waits" \
          "Nothing has backed up since ${since}: a bundle too heavy for your day waits, and at times another quest-backup has held the hour. quest-backup back-up --now sends it."
        ;;
      *)
        stays waited "${last}" normal \
          "The quest backup waits for you to be away" \
          "Nothing has backed up since ${since}: a bundle too heavy for your day waits. quest-backup back-up --now sends it."
        ;;
    esac
    ;;
  left)
    now=$(date +%s)
    last=${landed_last}
    echo "${now}" > "${reached}"
    if ((now - last < quiet_for)); then
      landed_since=$(landed_since_the_notice "${last}")
      if [[ ${landed_since} == yes ]]; then
        at=$(date --date="@${last}" +%H:%M)
        passes "The quest backup landed bundles" \
          "Last backed up at ${at}; this hour's run left the hour to another quest-backup."
      fi
      exit 0
    fi
    since=$(date --date="@${last}" '+%a %H:%M')
    older=$(says_an_older_time "${last}")
    if [[ ${front} != failed && ${older} == yes ]]; then
      front=""
    fi
    case ${front} in
      failed | left | either | mixed) ;;
      waited)
        stays either "${last}" normal \
          "The quest backup still waits" \
          "Nothing has backed up since ${since}: a bundle too heavy for your day waits, and at times another quest-backup has held the hour. quest-backup back-up --now sends it."
        ;;
      *)
        stays left "${last}" normal \
          "The quest backup waits for another backup" \
          "Nothing has backed up since ${since}: another quest-backup is running, sending by hand or left at a prompt."
        ;;
    esac
    ;;
  succeeded)
    date +%s > "${landed}"
    rm -f "${reached}" "${started}"
    if [[ -n ${front} ]]; then
      at=$(date +%H:%M)
      passes "The quest backup works again" "Backed up again at ${at}."
    fi
    ;;
  *) ;;
esac
