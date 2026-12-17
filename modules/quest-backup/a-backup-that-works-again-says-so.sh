# shellcheck shell=bash
# A backup that fails says so in one notice, which a later failure replaces
# rather than piling up beside, and the first run to succeed after it
# replaces with when it backed up again. On 14 November the 11:15 failure's
# notice stayed in front of Joel for six hours of good backups after it.
# A failure says so only once nothing has landed for two hours, since on
# 15 November an hour whose pushes a busy uplink dropped said so each time,
# and no sooner: on 17 November nothing landed for 16 hours.
# A failed run that still landed some bundles counts as landing. After
# every run, systemd says how it ended, and only a run that exited 0 by
# itself counts as a success: it calls one it stopped with SIGTERM a
# success too. A run that exited 77 left a heavy bundle waiting for Joel
# to be away: nothing failed, so a failure's two hours start again and a
# day of waits then one dropped hour says nothing; and nothing landed, so
# when a backup last landed stays as it was, and a run that waits with
# nothing landed for two hours says so, once, at normal urgency, over a
# failure's notice where one is shown and never as working again. A run
# that exited 75 left the hour to another backup still running: it failed
# at nothing either, and says nothing over a failure's notice, but with
# nothing landed for two hours it says so, once, since a backup left at
# a prompt holds every hour's run. Hours of the two kinds turn about say
# both once, in one notice that stands, where each said so over the
# other's every hour. A run that fails after the notice that another
# backup runs says at once that it waited and then failed, which stands
# under hours of either kind after it. And a notice in front never goes
# on saying nothing has backed up since a time before bundles landed,
# whichever run finds they have; a clock started again is no landing.
#
# Usage: a-backup-that-works-again-says-so.sh NOTICE, where NOTICE is
# notice.sh.
set -euo pipefail

notice=$1
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
state=${work}/state
repo=${work}/backup.git
mkdir -p "${state}" "${work}/bin"
export PATH=${work}/bin:${PATH}
git init --quiet --bare "${repo}"
export GIT_AUTHOR_NAME=backup GIT_AUTHOR_EMAIL=backup@example.com
export GIT_COMMITTER_NAME=backup GIT_COMMITTER_EMAIL=backup@example.com

# notify-send as the notices daemon answers it: a new notice's id is the
# next from 101, a replaced one keeps its own, and the id is printed only
# when asked for. Each call is written to ${work}/said, with the id it was
# given. It runs on this shell, since a build sandbox has no /usr/bin/env.
cat > "${work}/bin/notify-send" << EOF
#!${BASH}
next=${work}/next
id=\$(( \$(cat "\${next}" 2>/dev/null || echo 100) + 1 ))
replaced=""
printed=""
for word in "\$@"; do
  case \${word} in
    --replace-id=*) replaced=\${word#--replace-id=} ;;
    --print-id) printed=yes ;;
  esac
done
if [[ -n "\${replaced}" ]]; then id=\${replaced}; else echo "\${id}" > "\${next}"; fi
printf '%s =>%s\n' "\$*" "\${id}" >> "${work}/said"
if [[ -n "\${printed}" ]]; then echo "\${id}"; fi
EOF
chmod +x "${work}/bin/notify-send"
touch "${work}/said"

fail() {
  echo "a-backup-that-works-again-says-so: $1" >&2
  echo "what was said:" >&2
  cat "${work}/said" >&2
  exit 1
}

# Runs notice.sh on how a backup went, then keeps how many notices have
# been said in count and the last in line.
backed_up() {
  bash "${notice}" "$1" "${state}" "${repo}"
  count=$(wc -l < "${work}/said")
  line=$(tail -n 1 "${work}/said")
}

# Runs notice.sh as systemd does once a run stops, with how it ended:
# SERVICE_RESULT, EXIT_CODE and EXIT_STATUS. It keeps whether when a
# backup last landed and what it last pushed stayed as they were, and
# whether the first of them moved.
ended_as() {
  local before landed_before
  before=$(cat "${state}/landed" "${state}/pushed" 2> /dev/null || true)
  landed_before=$(cat "${state}/landed" 2> /dev/null || true)
  SERVICE_RESULT=$1 EXIT_CODE=$2 EXIT_STATUS=$3 bash "${notice}" stopped "${state}" "${repo}"
  count=$(wc -l < "${work}/said")
  line=$(tail -n 1 "${work}/said")
  kept_as_it_was=no
  if [[ $(cat "${state}/landed" "${state}/pushed" 2> /dev/null || true) == "${before}" ]]; then
    kept_as_it_was=yes
  fi
  landed_moved=no
  if [[ $(cat "${state}/landed" 2> /dev/null || true) != "${landed_before}" ]]; then
    landed_moved=yes
  fi
}

# Says that the last backup landed this long ago, in seconds.
landed_ago() {
  local now
  now=$(date +%s)
  echo $((now - $1)) > "${state}/landed"
}

# Says that a run last reached the remote this long ago, in seconds.
reached_ago() {
  local now
  now=$(date +%s)
  echo $((now - $1)) > "${state}/reached"
}

# When the last backup landed, as the state keeps it, said as date is
# asked to.
landed_at() {
  local landed
  landed=$(< "${state}/landed")
  date --date="@${landed}" "$1"
}

# Fails with these words unless the last notice says, at normal urgency,
# that a heavy bundle waits, since when a backup last landed and no other
# time, and how to send it.
must_say_it_waits() {
  local since
  since=$(landed_at '+%a %H:%M')
  [[ ${line} == *--urgency=normal*"The quest backup waits for you to be away"* ]] || fail "$1"
  [[ ${line} == *"Nothing has backed up since ${since}: a bundle too heavy for your day waits. quest-backup back-up --now sends it."* ]] \
    || fail "$1"
}

# Fails with these words unless the last notice says, at normal urgency,
# that another backup runs and since when a backup last landed.
must_say_another_runs() {
  local since
  since=$(landed_at '+%a %H:%M')
  [[ ${line} == *--urgency=normal*"The quest backup waits for another backup"* ]] || fail "$1"
  [[ ${line} == *"Nothing has backed up since ${since}: another quest-backup is running, sending by hand or left at a prompt."* ]] \
    || fail "$1"
}

# Fails with these words unless the last notice says, at normal urgency,
# that the backup still waits, for him to be away and at times for
# another backup, since when a backup last landed, and how to send it.
must_say_it_still_waits() {
  local since
  since=$(landed_at '+%a %H:%M')
  [[ ${line} == *--urgency=normal*"The quest backup still waits"* ]] || fail "$1"
  [[ ${line} == *"Nothing has backed up since ${since}: a bundle too heavy for your day waits, and at times another quest-backup has held the hour. quest-backup back-up --now sends it."* ]] \
    || fail "$1"
}

# Fails with the second words unless the last notice says when a backup
# last landed and no other time, and then the first words.
must_say_when_it_last_backed_up() {
  local at
  at=$(landed_at +%H:%M)
  [[ ${line} == *"Last backed up at ${at}; $1"* ]] || fail "$2"
}

# Lands a bundle as a push does, moving what the backup last pushed.
lands() {
  local tree landed
  tree=$(git --git-dir="${repo}" mktree < /dev/null)
  landed=$(git --git-dir="${repo}" commit-tree -m "bundle $1" "${tree}")
  git --git-dir="${repo}" update-ref refs/age/pushed "${landed}"
}

lands 1

backed_up failed
[[ ${count} -eq 0 ]] || fail "a first failure, with no backup known to have landed, said so"
[[ -s ${state}/landed ]] || fail "a first failure didn't start the two hours' clock"

backed_up succeeded
[[ ${count} -eq 0 ]] || fail "a success with no failure before it said something"

backed_up failed
[[ ${count} -eq 0 ]] || fail "a failure an hour after a backup landed said so"

landed_ago $((2 * 60 * 60 - 60))
backed_up failed
[[ ${count} -eq 0 ]] || fail "a failure with a backup landed under two hours ago said so"

landed_ago $((2 * 60 * 60))
lands 2
backed_up failed
[[ ${count} -eq 0 ]] || fail "a failed run that landed some bundles said nothing had landed"

backed_up failed
[[ ${count} -eq 0 ]] || fail "a failure an hour after some bundles landed said so"

# systemd tells the unit a failed run stopped before its failure is said,
# and a word naming no way a run ended is refused. Neither keeps what was
# pushed, so the failure said after them still finds the bundles landed.
landed_ago $((2 * 60 * 60))
lands 12
ended_as exit-code exited 1
[[ ${count} -eq 0 && ${kept_as_it_was} == yes ]] \
  || fail "a failed run's stop kept what it pushed before its failure was said"
refused=0
bash "${notice}" bogus "${state}" "${repo}" 2> /dev/null || refused=$?
[[ ${refused} -eq 64 ]] || fail "a word naming no way a run ended ended ${refused}, not 64"
refused=0
bash "${notice}" failed "${state}" 2> /dev/null || refused=$?
[[ ${refused} -ne 0 ]] || fail "a failure said of no repository was run past"
backed_up failed
[[ ${count} -eq 0 ]] \
  || fail "a failed run that landed bundles, its stop told first, said nothing had landed"

landed_ago $((2 * 60 * 60))
backed_up failed
[[ ${line} == *--urgency=critical*"The quest backup failed"*"2 hours"*" =>101" ]] \
  || fail "a failure with nothing landed for two hours didn't say so"

backed_up failed
[[ ${count} -eq 2 && ${line} == *--replace-id=101*"The quest backup failed"*" =>101" ]] \
  || fail "a second failure didn't replace the first one's notice"

ended_as success signal TERM
[[ ${count} -eq 2 && ${kept_as_it_was} == yes ]] \
  || fail "a run stopped by SIGTERM, which systemd calls a success, counted as one"

ended_as timeout killed TERM
[[ ${count} -eq 2 && ${kept_as_it_was} == yes ]] \
  || fail "a run stopped at its time limit counted as a success"

ended_as exit-code exited 1
[[ ${count} -eq 2 && ${kept_as_it_was} == yes ]] || fail "a run that failed counted as a success"

ended_as success signal 77
[[ ${count} -eq 2 && ${kept_as_it_was} == yes ]] \
  || fail "a run a signal numbered 77 stopped counted as one that waits"

# The unit calls 77 a success: a run that left a heavy bundle waiting for
# Joel to be away. Nothing failed, so the failure's notice goes; nothing
# landed either, so what replaces it says what waits and since when, and
# when a backup last landed stays as it was.
ended_as success exited 77
[[ ${count} -eq 3 && ${line} == *--replace-id=101* ]] \
  || fail "a run whose heavy bundle waits left the failure in front"
must_say_it_waits "a run whose heavy bundle waits didn't say what waits and since when"
[[ ${line} != *"works again"* ]] || fail "a run that landed nothing said the backup works again"
[[ ${kept_as_it_was} == yes ]] || fail "a run that landed nothing moved when a backup last landed"

# A day of waits, then an hour a busy uplink dropped: the two hours are
# of failing, and it has failed for none.
landed_ago $((24 * 60 * 60))
ended_as success exited 77
[[ ${count} -eq 3 ]] || fail "a second run that waits said so again"
backed_up failed
[[ ${count} -eq 3 ]] || fail "the first failure after a day of waits said nothing had backed up"

reached_ago $((2 * 60 * 60 - 60))
backed_up failed
[[ ${count} -eq 3 ]] || fail "under two hours of failing after a wait said so"

reached_ago $((2 * 60 * 60))
backed_up failed
[[ ${count} -eq 4 && ${line} == *--replace-id=101*--urgency=critical*"The quest backup failed"* ]] \
  || fail "two hours of failing after a wait didn't say so over what waited"

# The failure's notice took the waiting one's place and its id, so the
# next run that waits says so again.
ended_as success exited 77
[[ ${count} -eq 5 && ${line} == *--replace-id=101* ]] \
  || fail "a run that waits after a failure left the failure in front"
must_say_it_waits "a run that waits after a failure didn't say what waits"

ended_as success exited 0
[[ ${count} -eq 6 ]] || fail "a run that exited 0 after a failure left the failure in front"
[[ ${line} == *--replace-id=101* ]] || fail "a success said so beside the notice, not over it"
[[ ${line} == *--urgency=normal* ]] || fail "a success kept the failure's urgency"
[[ ${line} =~ "Backed up again at "[0-2][0-9]:[0-5][0-9]"." ]] \
  || fail "a success didn't say when it backed up again"

backed_up succeeded
[[ ${count} -eq 6 ]] || fail "a second success said it again"

backed_up failed
[[ ${count} -eq 6 ]] || fail "a success didn't restart the two hours' clock"

landed_ago $((4 * 60 * 60))
backed_up failed
[[ ${line} == *"The quest backup failed"*" =>102" && ${line} != *--replace-id* ]] \
  || fail "a failure after a success replaced the old notice rather than showing a new one"

# A failed run that pushed some bundles before the rest dropped landed
# them, so nothing has backed up for 2 hours is no longer so: the
# failure's notice goes, to when it last backed up and that the run
# failed, and not to working again. Its two hours start again.
lands 3
backed_up failed
[[ ${count} -eq 8 && ${line} == *--replace-id=102*--urgency=normal* ]] \
  || fail "a failed run that landed some bundles left the failure's notice in front"
[[ ${line} == *"The quest backup landed bundles"* && ${line} != *"works again"* ]] \
  || fail "a failed run that landed some bundles didn't say they landed"
must_say_when_it_last_backed_up "this hour's run failed, and journalctl --user -u quest-backup says why." \
  "a failed run that landed some bundles didn't say when it last backed up, or that it failed"
backed_up failed
[[ ${count} -eq 8 ]] || fail "a failed hour after some bundles landed said so"
ended_as success exited 77
[[ ${count} -eq 8 ]] || fail "a run that waits an hour after bundles landed said so"

# With no failure before it, a heavy bundle that has waited two hours is
# said once, in a notice of its own: until 4 December a sign of him that
# stuck held every bundle for a day of runs and the desktop said nothing.
landed_ago $((2 * 60 * 60 - 60))
ended_as success exited 77
[[ ${count} -eq 8 ]] || fail "a bundle that has waited under two hours said so"
landed_ago $((2 * 60 * 60))
ended_as success exited 77
[[ ${count} -eq 9 && ${line} == *" =>103" && ${line} != *--replace-id* ]] \
  || fail "a bundle that has waited two hours didn't say so in a notice of its own"
must_say_it_waits "a bundle that has waited two hours didn't say what waits"
ended_as success exited 77
[[ ${count} -eq 9 ]] || fail "a bundle that has waited three hours said so again"

# A run that waits may land the light bundles ahead of the heavy one. The
# notice in front would go on saying nothing has backed up since a time
# before them, so it goes, to when it last backed up.
lands 4
ended_as success exited 77
[[ ${count} -eq 10 && ${landed_moved} == yes ]] \
  || fail "a run that waits and landed some bundles didn't move when a backup last landed"
[[ ${line} == *--replace-id=103*"The quest backup landed bundles"* && ${line} != *"works again"* ]] \
  || fail "a run that waits and landed some bundles left the time before them in front"
must_say_when_it_last_backed_up "a bundle too heavy for your day waits until you are away." \
  "a run that waits and landed some bundles didn't say when it last backed up"
ended_as success exited 77
[[ ${count} -eq 10 ]] || fail "a run that waits an hour after its light bundles landed said so"

landed_ago $((2 * 60 * 60))
ended_as success exited 77
[[ ${count} -eq 11 && ${line} == *" =>104" && ${line} != *--replace-id* ]] \
  || fail "a bundle that waits two hours after its light bundles landed didn't say so afresh"
ended_as success exited 0
[[ ${count} -eq 12 && ${line} == *--replace-id=104*"The quest backup works again"* ]] \
  || fail "a success after a wait didn't say so over what waited"
landed_ago $((2 * 60 * 60))
ended_as success exited 77
[[ ${count} -eq 13 && ${line} == *" =>105" ]] \
  || fail "a bundle that waits two hours after a success didn't say so afresh"
must_say_it_waits "a bundle that waits two hours after a success didn't say what waits"

# Times a damaged file holds are no times: read as arithmetic they would
# run what the file says, so each starts its clock again.
echo "ran[\$(: > ${work}/ran)]" > "${state}/landed"
cp "${state}/landed" "${state}/reached"
backed_up failed
[[ ! -e ${work}/ran ]] || fail "a time kept as something else was run"
kept=$(< "${state}/landed")
[[ ${kept} =~ ^[0-9]+$ ]] || fail "a time kept as something else didn't start the clock again"

# Nor is a number that starts with 0, which arithmetic reads as octal:
# 0777 is 511 seconds after 1970, and the failure would say so at once.
echo 0777 > "${state}/landed"
rm "${state}/reached"
backed_up failed
[[ ${count} -eq 13 ]] || fail "a time kept with a 0 before it said a failure at once"
kept=$(< "${state}/landed")
[[ ${kept} =~ ^[1-9][0-9]*$ ]] || fail "a time kept with a 0 before it didn't start the clock again"

# Nor is a time yet to come: counted from, it keeps every notice quiet
# until the clock catches up.
landed_ago $((-24 * 60 * 60))
backed_up failed
now=$(date +%s)
kept=$(< "${state}/landed")
[[ ${count} -eq 13 && ${kept} -le ${now} ]] \
  || fail "a backup kept as landing tomorrow didn't start the clock again"
landed_ago $((2 * 60 * 60))
reached_ago $((-24 * 60 * 60))
backed_up failed
[[ ${count} -eq 14 && ${line} == *--urgency=critical*"The quest backup failed"* ]] \
  || fail "a remote kept as reached tomorrow kept a failure quiet"

# A run that left the hour to another backup still running exits 75. It
# landed nothing, and learned nothing to put over a notice in front.
kept=$(< "${state}/failed-notice")
ended_as success exited 75
[[ ${count} -eq 14 && $(< "${state}/failed-notice") == "${kept}" ]] \
  || fail "a run that left the hour to another backup said so over a failure's notice"
[[ ${kept_as_it_was} == yes ]] \
  || fail "a run that left the hour to another backup moved when a backup last landed"

# It failed at nothing, so a failed hour after it is the first of failing.
backed_up failed
[[ ${count} -eq 14 ]] || fail "the first failure after an hour left to another backup said so"

# With no notice in front, hours left to another backup say so once
# nothing has landed for two: one left at a prompt holds every hour's run,
# and the desktop said nothing.
ended_as success exited 0
[[ ${count} -eq 15 && ${line} == *"The quest backup works again"* ]] \
  || fail "a success after a failure left the failure in front"
landed_ago $((2 * 60 * 60 - 60))
ended_as success exited 75
[[ ${count} -eq 15 ]] || fail "an hour left to another backup, with one landed under two hours ago, said so"
landed_ago $((2 * 60 * 60))
ended_as success exited 75
[[ ${count} -eq 16 && ${line} == *" =>106" && ${line} != *--replace-id* ]] \
  || fail "two hours left to another backup didn't say so in a notice of their own"
must_say_another_runs "two hours left to another backup didn't say what the backup waits for and since when"
ended_as success exited 75
[[ ${count} -eq 16 ]] || fail "a third hour left to another backup said so again"

# The other backup ended and a heavy bundle waits: the notice in front
# would say another backup still runs, so the run that waits says both
# over it, once. That stands for hours of either kind after it: each
# saying so over the other's notice was a notice an hour.
ended_as success exited 77
[[ ${count} -eq 17 && ${line} == *--replace-id=106* ]] \
  || fail "a run that waits after hours left to another backup left their notice in front"
must_say_it_still_waits "a run that waits after hours left to another backup didn't say what waits"
ended_as success exited 77
[[ ${count} -eq 17 ]] || fail "a second run that waits after hours left to another backup said so again"
ended_as success exited 75
[[ ${count} -eq 17 ]] || fail "an hour left to another backup, after the notice of both, said so again"
ended_as success exited 77
[[ ${count} -eq 17 ]] || fail "a run that waits, after the notice of both, said so again"

# What the other backup lands counts as landing, and the notice in front
# would go on saying nothing has backed up since a time before it.
lands 5
ended_as success exited 75
[[ ${count} -eq 18 && ${landed_moved} == yes ]] \
  || fail "bundles another backup landed didn't move when a backup last landed"
[[ ${line} == *--replace-id=106*--urgency=normal*"The quest backup landed bundles"* ]] \
  || fail "bundles another backup landed left the time before them in front"
must_say_when_it_last_backed_up "this hour's run left the hour to another quest-backup." \
  "bundles another backup landed didn't say when it last backed up"
ended_as success exited 75
[[ ${count} -eq 18 ]] || fail "an hour left to another backup, an hour after its bundles landed, said so"
ended_as success exited 0
[[ ${count} -eq 18 ]] || fail "a success with no notice in front said something"

# So too over a failure's: nothing has backed up for 2 hours is no longer
# so, and it stayed in front until the next run to succeed.
landed_ago $((2 * 60 * 60))
backed_up failed
[[ ${count} -eq 19 && ${line} == *--urgency=critical*" =>107" ]] \
  || fail "a failure with nothing landed for two hours didn't say so"
lands 6
ended_as success exited 75
[[ ${count} -eq 20 && ${line} == *--replace-id=107*--urgency=normal*"The quest backup landed bundles"* ]] \
  || fail "bundles another backup landed left a failure's notice in front"
[[ ! -e ${state}/failed-notice ]] || fail "a notice that passes was kept as one in front"

# A wait's notice first, then an hour left to another backup: both, once.
landed_ago $((2 * 60 * 60))
ended_as success exited 77
[[ ${count} -eq 21 && ${line} == *" =>108" ]] || fail "a bundle that has waited two hours didn't say so"
ended_as success exited 75
[[ ${count} -eq 22 && ${line} == *--replace-id=108* ]] \
  || fail "an hour left to another backup left the notice that a bundle waits in front"
must_say_it_still_waits "an hour left to another backup after a wait didn't say what the backup waits for"
ended_as success exited 75
[[ ${count} -eq 22 ]] || fail "a second hour left to another backup after a wait said so again"
ended_as success exited 77
[[ ${count} -eq 22 ]] || fail "a run that waits, after the notice of both, said so again"

# A run that fails after the notice that another backup runs would leave
# it saying so of an hour that failed: it says both at once, at normal
# urgency, and since when. Whether the other backup ended isn't known,
# so that stands under hours of either kind after it, and the failure's
# own still waits its two hours.
ended_as success exited 0
[[ ${count} -eq 23 && ${line} == *--replace-id=108*"The quest backup works again"* ]] \
  || fail "a success after the notice of both didn't say so over it"
landed_ago $((2 * 60 * 60))
ended_as success exited 75
[[ ${count} -eq 24 && ${line} == *" =>109" ]] \
  || fail "two hours left to another backup after a success didn't say so"
backed_up failed
[[ ${count} -eq 25 && ${line} == *--replace-id=109*--urgency=normal* ]] \
  || fail "a failure after hours left to another backup left their notice in front"
[[ ${line} == *"The quest backup waited, then failed"* ]] \
  || fail "a failure after hours left to another backup didn't say it waited and then failed"
since=$(landed_at '+%a %H:%M')
[[ ${line} == *"Nothing has backed up since ${since}: another quest-backup held the hour at times, and a run since failed; journalctl --user -u quest-backup says why."* ]] \
  || fail "a failure after hours left to another backup didn't say since when, or what failed"
backed_up failed
[[ ${count} -eq 25 ]] || fail "a second failed hour after hours left to another backup said so again"
ended_as success exited 75
[[ ${count} -eq 25 ]] || fail "an hour left to another backup, after the notice of waiting and failing, said so again"
backed_up failed
[[ ${count} -eq 25 ]] || fail "a failed hour, after the notice of waiting and failing, said so again"
ended_as success exited 75
[[ ${count} -eq 25 ]] || fail "a second hour left to another backup, after the notice of waiting and failing, said so again"
reached_ago $((2 * 60 * 60))
backed_up failed
[[ ${count} -eq 26 && ${line} == *--replace-id=109*--urgency=critical*"The quest backup failed"* ]] \
  || fail "two hours of failing after hours left to another backup didn't say so"

# A success takes the notice away and what was kept of it, so the next to
# say something says which it is afresh.
ended_as success exited 0
[[ ${count} -eq 27 ]] || fail "a success after a failure didn't say so over it"
[[ ! -e ${state}/failed-notice && ! -e ${state}/notice-says ]] \
  || fail "a success left something kept of the notice it took away"
landed_ago $((2 * 60 * 60))
ended_as success exited 77
[[ ${count} -eq 28 && ${line} == *" =>110" ]] || fail "a bundle that waits two hours after a success didn't say so"
ended_as success exited 0
[[ ${count} -eq 29 ]] || fail "a success after a wait didn't say so over what waited"
landed_ago $((2 * 60 * 60))
ended_as success exited 75
[[ ${count} -eq 30 && ${line} == *" =>111" && ${line} != *--replace-id* ]] \
  || fail "two hours left to another backup after a wait and a success didn't say so afresh"
must_say_another_runs "two hours left to another backup after a wait and a success didn't say what the backup waits for"

# The other backup landed its bundles and ended, and a heavy bundle
# waits: the notice that another backup runs goes, to when it last
# backed up.
lands 7
ended_as success exited 77
[[ ${count} -eq 31 && ${line} == *--replace-id=111*"The quest backup landed bundles"* ]] \
  || fail "a run that waits after another backup landed its bundles left its notice in front"

# What is kept of the notice in front is read as the times are: a time
# that is something else is never run, and counts as one before any.
landed_ago $((2 * 60 * 60))
ended_as success exited 77
[[ ${count} -eq 32 && ${line} == *" =>112" ]] || fail "a bundle that has waited two hours didn't say so"
echo "waited ran[\$(: > ${work}/ran)]" > "${state}/notice-says"
ended_as success exited 77
[[ ! -e ${work}/ran ]] || fail "what was kept of the notice in front was run"
[[ ${count} -eq 33 && ${line} == *--replace-id=112* ]] \
  || fail "a notice kept with no time it says didn't say what waits afresh"
must_say_it_waits "a notice kept with no time it says didn't say what waits"

# A failure's notice still stands under an hour left to another backup,
# whatever time it says: one shown before anything was kept of it says
# none, and is a failure's all the same.
ended_as success exited 0
[[ ${count} -eq 34 ]] || fail "a success after a wait didn't say so over what waited"
landed_ago $((2 * 60 * 60))
backed_up failed
[[ ${count} -eq 35 && ${line} == *" =>113" && ${line} == *--urgency=critical* ]] \
  || fail "two hours of failing after a success didn't say so"
rm "${state}/notice-says"
ended_as success exited 75
[[ ${count} -eq 35 ]] \
  || fail "an hour left to another backup said so over a failure's notice with nothing kept of it"

# A failed run that pushed some bundles before the rest dropped landed
# them, and finds the notice in front saying nothing has backed up since
# a time before: it says when it last backed up, and that it failed.
ended_as success exited 0
[[ ${count} -eq 36 ]] || fail "a success after a failure didn't say so over it"
landed_ago $((2 * 60 * 60))
ended_as success exited 77
[[ ${count} -eq 37 && ${line} == *" =>114" ]] || fail "a bundle that has waited two hours didn't say so"
lands 8
backed_up failed
[[ ${count} -eq 38 && ${line} == *--replace-id=114*--urgency=normal*"The quest backup landed bundles"* ]] \
  || fail "a failed run that landed some bundles left the time before them in front"
must_say_when_it_last_backed_up "this hour's run failed, and journalctl --user -u quest-backup says why." \
  "a failed run that landed some bundles didn't say when it last backed up, or that it failed"
[[ ! -e ${state}/failed-notice ]] || fail "a notice that passes was kept as one in front"
backed_up failed
[[ ${count} -eq 38 ]] || fail "a failed hour after some bundles landed said so"

# The time said is when bundles landed, which may be before the run
# that finds them: half an hour here, so its time is no other's.
landed_ago $((4 * 60 * 60))
ended_as success exited 77
[[ ${count} -eq 39 && ${line} == *" =>115" ]] || fail "a bundle that has waited four hours didn't say so"
landed_ago $((30 * 60))
ended_as success exited 75
[[ ${count} -eq 40 && ${line} == *--replace-id=115*"The quest backup landed bundles"* ]] \
  || fail "an hour left to another backup left a time before bundles landed in front"
must_say_when_it_last_backed_up "this hour's run left the hour to another quest-backup." \
  "an hour left to another backup didn't say when bundles landed"

# Bundles that landed two hours ago leave nothing to say but that the
# backup waits again, afresh: the notice in front spoke of a time before
# them, so it is no notice of this wait to say both over.
landed_ago $((4 * 60 * 60))
ended_as success exited 77
[[ ${count} -eq 41 && ${line} == *" =>116" ]] || fail "a bundle that has waited four hours didn't say so"
landed_ago $((2 * 60 * 60))
ended_as success exited 75
[[ ${count} -eq 42 && ${line} == *--replace-id=116* ]] \
  || fail "two hours left to another backup, after bundles landed, left the time before them in front"
must_say_another_runs "two hours left to another backup, after bundles landed, didn't say so afresh"

# A time yet to come is no time the notice in front says, as it is none
# a backup landed at: the next run says what waits afresh.
now=$(date +%s)
echo "left $((now + 24 * 60 * 60))" > "${state}/notice-says"
ended_as success exited 77
[[ ${count} -eq 43 && ${line} == *--replace-id=116* ]] \
  || fail "a notice kept as saying a time yet to come stayed in front"
must_say_it_waits "a notice kept as saying a time yet to come didn't say what waits afresh"

# A clock started again because none was kept is no landing: nothing is
# said of bundles, and the notice stays. The mark an earlier version
# kept goes, so that version put back wouldn't read it.
rm "${state}/landed"
echo 116 > "${state}/waiting-notice"
ended_as success exited 75
[[ ${count} -eq 43 && -s ${state}/landed && -s ${state}/failed-notice ]] \
  || fail "a clock started again under a notice said bundles had landed"
[[ ! -e ${state}/waiting-notice ]] || fail "the mark an earlier version kept was left"
ended_as success exited 75
[[ ${count} -eq 43 ]] || fail "the hour after a clock started again read the start as a landing"
rm "${state}/landed"
ended_as success exited 77
[[ ${count} -eq 43 ]] || fail "a clock started again under a notice said bundles had landed, of a run that waits"
ended_as success exited 77
[[ ${count} -eq 43 ]] || fail "the hour after a clock started again read the start as a landing, of a run that waits"
rm "${state}/landed"
backed_up failed
[[ ${count} -eq 43 ]] || fail "a clock started again under a notice said bundles had landed, of a run that failed"
backed_up failed
[[ ${count} -eq 43 ]] || fail "the hour after a clock started again read the start as a landing, of a run that failed"

# Bundles landed under a failure's notice, found by a run that waits:
# the failure goes, to when it last backed up and not to working again.
# Half an hour before that run, so its time is no other's.
ended_as success exited 0
[[ ${count} -eq 44 ]] || fail "a success after a wait didn't say so over what waited"
landed_ago $((2 * 60 * 60))
backed_up failed
[[ ${count} -eq 45 && ${line} == *--urgency=critical*" =>117" ]] \
  || fail "two hours of failing after a success didn't say so"
landed_ago $((30 * 60))
ended_as success exited 77
[[ ${count} -eq 46 && ${line} == *--replace-id=117*--urgency=normal* ]] \
  || fail "a run that waits after some bundles landed left the failure in front"
[[ ${line} == *"The quest backup reaches its remote again"* && ${line} != *"works again"* ]] \
  || fail "a run that waits after some bundles landed didn't say it reaches its remote again"
must_say_when_it_last_backed_up "a bundle too heavy for your day waits until you are away." \
  "a run that waits after some bundles landed didn't say when it last backed up"

# Bundles this run finds pushed are a landing with no clock kept too:
# the run starts the clock at when it found them, and says so.
landed_ago $((2 * 60 * 60))
ended_as success exited 75
[[ ${count} -eq 47 && ${line} == *" =>118" ]] || fail "two hours left to another backup didn't say so"
rm "${state}/landed"
lands 9
ended_as success exited 75
[[ ${count} -eq 48 && ${line} == *--replace-id=118*"The quest backup landed bundles"* ]] \
  || fail "bundles found pushed, with no clock kept, left a time before them in front"
must_say_when_it_last_backed_up "this hour's run left the hour to another quest-backup." \
  "bundles found pushed, with no clock kept, didn't say when"

# The notice of waiting and failing is read back as itself, not as a
# failure's: bundles a run that waits finds landed under it are said as
# landed, and nothing is said of a remote reached again.
landed_ago $((2 * 60 * 60))
ended_as success exited 75
[[ ${count} -eq 49 && ${line} == *" =>119" ]] || fail "two hours left to another backup didn't say so"
backed_up failed
[[ ${count} -eq 50 && ${line} == *"The quest backup waited, then failed"* ]] \
  || fail "a failure after hours left to another backup didn't say it waited and then failed"
lands 10
ended_as success exited 77
[[ ${count} -eq 51 && ${line} == *--replace-id=119*"The quest backup landed bundles"* ]] \
  || fail "bundles landed under the notice of waiting and failing were said as a failure's remote reached again"

# Bundles that landed over two hours ago are none to say have landed,
# though a run reached the remote since and the notice in front, shown
# before this file kept what one says, says no time.
echo 119 > "${state}/failed-notice"
rm -f "${state}/notice-says"
landed_ago $((3 * 60 * 60))
reached_ago $((60 * 60))
backed_up failed
[[ ${count} -eq 51 && -s ${state}/failed-notice ]] \
  || fail "a failed run said bundles had landed that landed over two hours ago"

# What was pushed can't be read, as from a repository git can't open:
# that is no news of a landing, so nothing is said, the clock isn't
# started again, and what was kept stays for the run that can read it,
# which finds what it kept and no landing.
pushed_was=$(git --git-dir="${repo}" rev-parse refs/age/pushed)
git --git-dir="${repo}" update-ref -d refs/age/pushed
ended_as success exited 75
[[ ${count} -eq 51 && ${kept_as_it_was} == yes ]] \
  || fail "a run that couldn't read what was pushed said bundles had landed, or started the clock again"
git --git-dir="${repo}" update-ref refs/age/pushed "${pushed_was}"
ended_as success exited 75
[[ ${count} -eq 51 && ${kept_as_it_was} == yes ]] \
  || fail "what was pushed, read again as it was kept, was said as a landing"

# A run that waits for him says what waits over the notice of waiting
# and failing, as over a failure's; an hour left to another backup
# after it says both kinds of wait, once; a failure after that says
# nothing until its two hours.
ended_as success exited 0
[[ ${count} -eq 52 ]] || fail "a success didn't say so over the notice in front"
landed_ago $((2 * 60 * 60))
ended_as success exited 75
[[ ${count} -eq 53 && ${line} == *" =>120" ]] || fail "two hours left to another backup didn't say so"
backed_up failed
[[ ${count} -eq 54 && ${line} == *"The quest backup waited, then failed"* ]] \
  || fail "a failure after hours left to another backup didn't say it waited and then failed"
ended_as success exited 77
[[ ${count} -eq 55 && ${line} == *--replace-id=120* ]] \
  || fail "a run that waits, after the notice of waiting and failing, didn't say what waits over it"
must_say_it_waits "a run that waits, after the notice of waiting and failing, didn't say what waits"
ended_as success exited 75
[[ ${count} -eq 56 ]] || fail "an hour left to another backup, after a run that waits, didn't say both"
must_say_it_still_waits "an hour left to another backup, after a run that waits, didn't say both"
backed_up failed
[[ ${count} -eq 56 ]] || fail "a failure after the notice of both kinds of wait said so within its two hours"

# A failure after the notice that another backup runs, whose run landed
# some bundles: it says when it last backed up, not that it waited.
ended_as success exited 0
[[ ${count} -eq 57 ]] || fail "a success didn't say so over the notice in front"
landed_ago $((2 * 60 * 60))
ended_as success exited 75
[[ ${count} -eq 58 && ${line} == *" =>121" ]] || fail "two hours left to another backup didn't say so"
lands 11
backed_up failed
[[ ${count} -eq 59 && ${line} == *--replace-id=121*"The quest backup landed bundles"* ]] \
  || fail "a failed run that landed bundles, after hours left to another backup, didn't say they landed"
must_say_when_it_last_backed_up "this hour's run failed, and journalctl --user -u quest-backup says why." \
  "a failed run that landed bundles, after hours left to another backup, didn't say when"

# And one with no clock kept: it starts the clock, which is no landing,
# and says that it waited and then failed, since then.
landed_ago $((2 * 60 * 60))
ended_as success exited 75
[[ ${count} -eq 60 && ${line} == *" =>122" ]] || fail "two hours left to another backup didn't say so"
rm "${state}/landed"
backed_up failed
[[ ${count} -eq 61 && ${line} == *--replace-id=122*"The quest backup waited, then failed"* ]] \
  || fail "a failure with no clock kept, after hours left to another backup, didn't say it waited and then failed"
since=$(landed_at '+%a %H:%M')
[[ ${line} == *"Nothing has backed up since ${since}: another quest-backup held the hour at times"* ]] \
  || fail "a failure with no clock kept, after hours left to another backup, didn't say since when"

# The version before this file kept what a notice says marked a wait's
# notice by keeping its id twice. Read so, it says no time, so the next
# hour that waits says what waits afresh; a mark that names another
# notice is one a success left behind, and the notice a failure's.
ended_as success exited 0
[[ ${count} -eq 62 ]] || fail "a success didn't say so over the notice in front"
echo 122 > "${state}/failed-notice"
echo 122 > "${state}/waiting-notice"
landed_ago $((2 * 60 * 60))
ended_as success exited 75
[[ ${count} -eq 63 && ${line} == *--replace-id=122* ]] \
  || fail "an hour left to another backup said nothing over a wait's notice an earlier version showed"
must_say_another_runs "an hour left to another backup didn't say so over a wait's notice an earlier version showed"
rm "${state}/notice-says"
echo 7 > "${state}/waiting-notice"
ended_as success exited 75
[[ ${count} -eq 63 && ! -e ${state}/waiting-notice ]] \
  || fail "a mark that names another notice was read as the notice in front being a wait's"

# A wait's notice an earlier version showed, under a run that says
# nothing, a failure within its two hours: what the notice says is kept
# before the mark goes, so the hour after, left to another backup, still
# reads a wait's notice and says so afresh.
echo 122 > "${state}/failed-notice"
echo 122 > "${state}/waiting-notice"
rm -f "${state}/notice-says"
landed_ago $((4 * 60 * 60))
reached_ago $((30 * 60))
backed_up failed
[[ ${count} -eq 63 && ! -e ${state}/waiting-notice ]] \
  || fail "a failure within its two hours, under a wait's notice an earlier version showed, said so or left the mark"
ended_as success exited 75
[[ ${count} -eq 64 && ${line} == *--replace-id=122* ]] \
  || fail "an hour left to another backup, after a quiet failure, read a wait's notice an earlier version showed as a failure's"
must_say_another_runs "an hour left to another backup, after a quiet failure, didn't say so over a wait's notice an earlier version showed"
