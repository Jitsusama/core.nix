#!/usr/bin/env bash
# The test of while-here.sh, whether a switch the follower asked for waits
# for someone at the machine. Nobody at it, the switch goes and nothing is
# read. Someone at it, the switch goes only when what it would stop or
# restart, read for each pair of systems and kept a minute, names no unit
# it spares, by name or by slice, in the system's half or an account's,
# and none of its own checks waits. Everything it can't read whole waits:
# a tool that fails or runs out of time, words it doesn't know, a dry run
# missing its own line, an account it can't find, a slice it can't read,
# settings missing a key, a cache it can't write. What it read, and why it
# couldn't, are said to the journal once. switch-to-configuration,
# sd-switch, runuser, systemctl, systemd-cat and id are stand-ins saying
# what they were asked, and refusing what a real one would do harm with.
# Someone is at it while swayidle's mark is up, or the shell's lock says
# anything but locked (someone-is-here.sh, the script it's given). A unit
# the dry run keeps that hands itself over counts as one restarted. With
# away set, one naming what it spares goes once each unlocked session's
# account has a mark saying away for its seconds and no swayidle mark,
# and any other mark waits. Nobody there, it goes and says so, even with
# nowhere to keep that it said it.
#
#   while-here-test.sh WHILE-HERE SOMEONE-IS-HERE
set -euo pipefail

script=$1
here=$2
work=${PWD}/while-here
mkdir -p "${work}/bin" "${work}/run/1000" "${work}/run/1001" "${work}/cache"
asked=${work}/asked
journal=${work}/journal
: > "${asked}"
: > "${journal}"

sed -e "1s|.*|#!${BASH}|" -e "s|@path@|${work}/bin|g" -e "s|@here@|${BASH} ${here}|g" \
  "${script}" > "${work}/while-here"
chmod +x "${work}/while-here"

# sd-switch says what the account's half of the test says, fails when it's
# told to, and refuses to switch anything for real.
cat > "${work}/bin/sd-switch" << EOF
#!${BASH}
printf 'sd-switch %s\n' "\$*" >> ${asked}
case " \$* " in *" --user "*) ;; *) echo "sd-switch: asked \$*" >&2; exit 3 ;; esac
case " \$* " in *" --dry-run "*) ;; *) echo "sd-switch: asked \$*" >&2; exit 3 ;; esac
[ ! -e ${work}/sd-switch-fails ] || { echo 'Failed to connect to bus' >&2; exit 1; }
[ -e ${work}/sd-switch-unsure ] || echo 'Performing dry-run'
cat ${work}/user-said
EOF
# runuser runs what follows --, as the account would.
cat > "${work}/bin/runuser" << EOF
#!${BASH}
printf 'runuser %s\n' "\$*" >> ${asked}
while [ "\$1" != -- ]; do shift; done
shift
exec "\$@"
EOF
# systemctl says a unit's slice, by its manager, from the test's slices
# file, and whether a system unit is active, by the test's active file,
# and is asked nothing else.
cat > "${work}/bin/systemctl" << EOF
#!${BASH}
manager=system
if [ "\$1" = --user ]; then manager=user; shift; fi
if [ "\$manager \$1 \$2 \$3" = "system is-active --quiet --" ]; then
  grep -qx "\$4" ${work}/active
  exit
fi
[ "\$1 \$2 \$3 \$4 \$5" = "show -p Slice --value --" ] || { echo "systemctl: asked \$*" >&2; exit 3; }
[ ! -e ${work}/systemctl-fails ] || exit 1
grep "^\${manager} \$6 " ${work}/slices | cut -d' ' -f3 || true
EOF
cat > "${work}/bin/systemd-cat" << EOF
#!${BASH}
shift 2
"\$@" >> ${journal}
EOF
# id says each account's id, and its own as the test's me file says, root
# unless it's there.
cat > "${work}/bin/id" << EOF
#!${BASH}
case "\$2" in
  someone) echo 1000 ;;
  some-one) echo 1001 ;;
  '') cat ${work}/me 2> /dev/null || echo 0 ;;
  *) exit 1 ;;
esac
EOF
: > "${work}/active"
# loginctl lists the test's sessions file, a line a session as "ID CLASS
# TYPE REMOTE LOCKED [STATE [ACTIVE [UID]]]", its account 1000 unless
# it says, and the ids in listed-only, and
# says each one's properties as logind does, leaving out one written as
# -, taking a session with no state as active and one with no word of
# its seat as the active one, and failing for an id the sessions file
# doesn't hold, as for one gone between the list and its read, or when
# it's told to.
cat > "${work}/bin/loginctl" << EOF
#!${BASH}
[ ! -e ${work}/loginctl-fails ] || { echo 'Failed to connect to bus' >&2; exit 1; }
case "\$1" in
  list-sessions) awk '{ print \$1, (\$8 == "" ? 1000 : \$8), "someone", "seat0", 1, \$2, "tty1", "no", "-" }' \
    ${work}/sessions ${work}/listed-only ;;
  show-session) awk -v id="\$2" -f ${work}/show-session.awk ${work}/sessions ;;
  *) echo "loginctl: asked \$*" >&2; exit 3 ;;
esac
EOF
cat > "${work}/show-session.awk" << 'EOF'
$1 == id {
  found = 1
  split("Class Type Remote LockedHint", keys)
  for (k = 1; k <= 4; k++) if ($(k + 1) != "-") print keys[k] "=" $(k + 1)
  if ($6 != "-") print "State=" ($6 == "" ? "active" : $6)
  if ($7 != "-") print "Active=" ($7 == "" ? "yes" : $7)
}
END {
  if (!found) { print "Failed to get session: No session '" id "' known" > "/dev/stderr"; exit 1 }
}
EOF
: > "${work}/sessions"
: > "${work}/listed-only"
chmod +x "${work}/bin/"*
: > "${work}/slices"
: > "${work}/user-said"

# The home-manager generations an account runs: GENERATION's units are a
# folder in the test's store.
store=${work}/store
mkdir -p "${store}/aaaa-home-manager-generation/home-files/.config/systemd/user"

# A system whose switch says the test's system-said, and whose account runs
# the home-manager generation GENERATION.
system() {
  local name=$1 generation=$2
  mkdir -p "${work}/${name}/bin" "${work}/${name}/etc/systemd/system"
  cat > "${work}/${name}/bin/switch-to-configuration" << EOF
#!${BASH}
printf 'switch-to-configuration %s\n' "\$*" >> ${asked}
[ "\$*" = dry-activate ] || { echo "switch-to-configuration: asked \$*" >&2; exit 3; }
[ ! -e ${work}/dry-activate-fails ] || { echo 'it must be run as root' >&2; exit 1; }
# A dry-activate that hangs: it sleeps past the 2 seconds the reader is
# given, so only the reader's own limit ends it.
[ ! -e ${work}/dry-activate-slow ] || exec sleep 60
cat ${work}/system-said
[ -e ${work}/dry-activate-unsure ] || echo 'would activate the configuration...'
EOF
  chmod +x "${work}/${name}/bin/switch-to-configuration"
  printf 'ExecStart=%s/x-hm-setup-env %s/%s-home-manager-generation\n' "${store}" "${store}" "${generation}" \
    > "${work}/${name}/etc/systemd/system/home-manager-someone.service"
}
system old aaaa
ln -sfn "${work}/old" "${work}/current"
count=0

settings=${work}/settings.json
plain() {
  cat > "${settings}" << EOF
{"spares": ["niri.service", "waybar*"], "sparesSlices": ["app.slice"],
 "handsOver": ["waybar*", "chat.service"],
 "waitsWhile": [{"command": ["${BASH}", "-c",
   "true\ncat ${work}/says >&2\n[ ! -e ${work}/leaves ] || { sleep 20 >&2 & }\nexit \$(cat ${work}/check)"],
   "why": "apps are pressed"}]}
EOF
}
plain
echo 1 > "${work}/check"
# What the check says on its error stream: a line before its last, its
# last with a bell in it, and blank lines after.
printf 'looking\nno pressure\a file\n\n  \n' > "${work}/says"

failures=0
fail() {
  echo "FAIL: $1"
  failures=$((failures + 1))
}

# Runs it for a new system each time, so each case reads its own list;
# sets answer and said. keeps is how long a list is kept, and within how
# long it has to read one, as much as a loaded builder needs.
keeps=60
within=25
run() {
  count=$((count + 1))
  system "new-${count}" "bbbb${count}"
  again
}
again() {
  answer=0
  said=$(UPDATE_TO_MAIN_SYSTEM=${work}/new-${count} UPDATE_TO_MAIN_RUNTIME=${work}/run \
    UPDATE_TO_MAIN_CURRENT=${work}/current UPDATE_TO_MAIN_CACHE=${work}/cache \
    UPDATE_TO_MAIN_STORE=${store} UPDATE_TO_MAIN_KEEPS=${keeps} UPDATE_TO_MAIN_WITHIN=${within} \
    "${work}/while-here" "${settings}" 2>&1) || answer=$?
}

# Nobody at the machine: it goes, reading nothing.
printf 'would restart the following units: niri.service\n' > "${work}/system-said"
run
[[ ${answer} == 1 ]] || fail "nobody at the machine, it ended ${answer}, not 1"
if grep -q switch-to-configuration "${asked}"; then
  fail "nobody at the machine, it read the switch anyway"
fi

# No mark, and every graphical session on the screens locked, or none but
# an account's manager, a login over the network and a text console:
# nobody there. A local graphical session not locked, among locked ones
# or not, is someone there, two minutes idle or not, so it reads what the
# switch restarts.
sessions=${work}/sessions
printf '1 manager unspecified no no\n2 user wayland no yes\n3 user wayland yes no\n4 user tty no no\n' > "${sessions}"
run
[[ ${answer} == 1 ]] || fail "the screens locked and no mark, it ended ${answer}, not 1: ${said}"
if grep -q switch-to-configuration "${asked}"; then
  fail "the screens locked and no mark, it read the switch anyway"
fi
printf '2 user wayland no no\n' > "${sessions}"
run
[[ ${answer} == 0 && ${said} == *"niri.service"* ]] \
  || fail "the screens unlocked and no mark, it took nobody there: ${said}"
printf '2 user wayland no yes\n5 user x11 no no\n' > "${sessions}"
run
[[ ${answer} == 0 && ${said} == *"niri.service"* ]] \
  || fail "one session locked and another not, it took nobody there: ${said}"
# A session signed out, closing and no longer active is nobody there; one
# closing but still active, or a live one listed after a closing one, is
# someone.
printf '2 user wayland no no closing no\n' > "${sessions}"
run
[[ ${answer} == 1 ]] || fail "a closing session and no mark, it ended ${answer}, not 1: ${said}"
printf '2 user wayland no no closing yes\n' > "${sessions}"
run
[[ ${answer} == 0 && ${said} == *"niri.service"* ]] \
  || fail "a closing session still active, it took nobody there: ${said}"
printf '2 user wayland no no closing -\n' > "${sessions}"
run
[[ ${answer} == 0 && ${said} == *"niri.service"* ]] \
  || fail "a closing session logind didn't say the activity of, it took nobody there: ${said}"
printf '2 user wayland no no closing no\n5 user wayland no no\n' > "${sessions}"
run
[[ ${answer} == 0 && ${said} == *"niri.service"* ]] \
  || fail "a live session after a closing one, it took nobody there: ${said}"
# A session logind says without any of its class, type, remote or lock
# can't tell, and waits, its last line naming the session; so does one
# gone between the list and its read.
for short in '2 - wayland no no' '2 user - no no' '2 user wayland - no' '2 user wayland no -'; do
  printf '%s\n' "${short}" > "${sessions}"
  run
  [[ ${answer} == 0 && ${said##*$'\n'} == *"it ended 2, saying logind didn't say session 2's"* ]] \
    || fail "a session said as '${short}' didn't wait saying so: ${said}"
done
: > "${sessions}"
printf '7 user\n' > "${work}/listed-only"
run
[[ ${answer} == 0 && ${said} == *"it ended 2, saying Failed to get session"* ]] \
  || fail "a session gone between the list and its read didn't wait: ${said}"
: > "${work}/listed-only"
# A mark beside a locked session is someone typing at the lock.
printf '2 user wayland no yes\n' > "${sessions}"
touch "${work}/run/1001/someone-at-the-machine"
run
[[ ${answer} == 0 && ${said} == *"niri.service"* ]] \
  || fail "a mark beside a locked session, it took nobody there: ${said}"
rm "${work}/run/1001/someone-at-the-machine"
# logind it can't ask, and a test for someone there that can't tell, wait.
touch "${work}/loginctl-fails"
run
[[ ${answer} == 0 && ${said} == *"couldn't tell whether someone is at the machine: it ended 2"* ]] \
  || fail "with logind it couldn't ask, it didn't wait for can't tell: ${said}"
rm "${work}/loginctl-fails"
sed -e "1s|.*|#!${BASH}|" -e "s|@path@|${work}/bin|g" -e "s|@here@|${BASH} -c 'exit 3'|g" \
  "${script}" > "${work}/while-here-unsure"
answer=0
said=$(UPDATE_TO_MAIN_SYSTEM=${work}/new-${count} UPDATE_TO_MAIN_RUNTIME=${work}/run \
  UPDATE_TO_MAIN_CURRENT=${work}/current UPDATE_TO_MAIN_CACHE=${work}/cache \
  UPDATE_TO_MAIN_STORE=${store} "${BASH}" "${work}/while-here-unsure" "${settings}" 2>&1) || answer=$?
[[ ${answer} == 0 && ${said} == *"couldn't tell whether someone is at the machine: it ended 3"* ]] \
  || fail "a test for someone there that ended 3 didn't wait: ${said}"
: > "${sessions}"
: > "${asked}"

touch "${work}/run/1000/someone-at-the-machine" "${work}/run/1000/bus"

# Someone here, and the switch restarts only what nobody sees, as on
# 5 December.
printf 'would stop the following units: disk-guard.service\nwould restart the following units: polkit.service, nix-daemon.service\nwould reload the following units: dbus-broker.service\nwould restart systemd\n' \
  > "${work}/system-said"
printf 'Restarting units: google.service, slack-unreads.service\nKeeping old units: mycelium.service\n' > "${work}/user-said"
echo "user google.service background.slice" > "${work}/slices"
: > "${asked}"
run
[[ ${answer} == 1 ]] || fail "a list naming nothing it spares waited: ${said}"
grep -q "switch-to-configuration dry-activate" "${asked}" || fail "it didn't read the system's half by dry-activate"
grep -q -- "--old-units ${store}/aaaa-home-manager-generation/home-files/.config/systemd/user" "${asked}" \
  || fail "it didn't read the account's half from the generation it runs"
grep -q -- "--new-units ${store}/bbbb${count}-home-manager-generation/home-files/.config/systemd/user" "${asked}" \
  || fail "it didn't read the account's half to the new generation"
grep -q "runuser -u someone --" "${asked}" || fail "it didn't read the account's half as the account"
grep -q "would stop or restart only disk-guard.service,polkit.service,nix-daemon.service,google.service,slack-unreads.service, none it spares" "${journal}" \
  || fail "the journal didn't say the list it read and the rule: $(< "${journal}")"
grep -q "goes with someone at the machine:" "${journal}" || fail "the journal didn't say it went"
lines=$(wc -l < "${journal}")
: > "${asked}"
again
[[ ${answer} == 1 ]] || fail "the same list read again waited"
if grep -q switch-to-configuration "${asked}"; then
  fail "it read the same pair of systems again within a minute rather than keeping the list"
fi
now=$(wc -l < "${journal}")
[[ ${now} == "${lines}" ]] || fail "it said the same list to the journal twice"

# A list a minute old is read again, since what runs may have changed.
printf 'would restart the following units: niri.service\n' > "${work}/system-said"
again
[[ ${answer} == 1 ]] || fail "a list kept a moment was read again"
keeps=0
again
keeps=60
[[ ${answer} == 0 ]] || fail "a list past its minute was kept, so it went though the switch now restarts niri.service"
: > "${work}/slices"

# A unit it spares by name, in the system's half.
printf 'would restart the following units: polkit.service, niri.service\n' > "${work}/system-said"
: > "${work}/user-said"
run
[[ ${answer} == 0 ]] || fail "a switch restarting niri.service went with someone here"
[[ ${said} == *"would stop or restart niri.service"* ]] || fail "its why didn't name niri.service: ${said}"
grep -q "niri.service, which it spares, so it waits for nobody at the machine; the rest it would: polkit.service" "${journal}" \
  || fail "the journal didn't say what it spares: $(< "${journal}")"

# By a glob, in the account's half, on a line naming two.
printf 'would restart the following units: polkit.service\n' > "${work}/system-said"
printf 'Stopping units: google.service, waybar-top.service\n' > "${work}/user-said"
run
[[ ${answer} == 0 ]] || fail "a switch stopping waybar-top.service went with someone here"

# A kept unit that hands itself over is read as one restarted, so one it
# spares waits, and one it doesn't goes; one kept that doesn't hand
# itself over is no restart, spared or not.
printf 'Keeping old units: mycelium.service, waybar-top.service\n' > "${work}/user-said"
run
[[ ${answer} == 0 && ${said} == *"waybar-top.service"* ]] \
  || fail "a switch keeping waybar-top.service, which hands itself over, went: ${said}"
printf 'Keeping old units: niri.service, chat.service\n' > "${work}/user-said"
run
[[ ${answer} == 1 ]] || fail "a switch keeping niri.service, which doesn't hand itself over, waited: ${said}"
grep -q "would stop or restart only polkit.service,chat.service, none it spares" "${journal}" \
  || fail "the journal didn't count chat.service, which hands itself over, as restarted: $(< "${journal}")"

# By its slice, and by a slice under one it spares, of the account's
# manager and not the system's.
printf 'Restarting units: chat.service\n' > "${work}/user-said"
echo "user chat.service app.slice" > "${work}/slices"
run
[[ ${answer} == 0 ]] || fail "a switch restarting a unit in app.slice went with someone here"
echo "user chat.service app-graphical.slice" > "${work}/slices"
run
[[ ${answer} == 0 ]] || fail "a switch restarting a unit in a slice under app.slice went with someone here"
echo "system chat.service app.slice" > "${work}/slices"
run
[[ ${answer} == 1 ]] || fail "it read an account's unit's slice of the system's manager"
echo "user chat.service apps.slice" > "${work}/slices"
run
[[ ${answer} == 1 ]] || fail "a slice whose name only begins as app's was spared"
# A slice it can't read, while it spares slices, waits.
touch "${work}/systemctl-fails"
run
[[ ${answer} == 0 && ${said} == *"couldn't read the slice of"* ]] \
  || fail "a slice it couldn't read was read as none: ${said}"
rm "${work}/systemctl-fails"
: > "${work}/slices"
: > "${work}/user-said"

# A glob's other characters are themselves.
cat > "${settings}" << EOF
{"spares": ["a.b"], "sparesSlices": [], "handsOver": [], "waitsWhile": []}
EOF
printf 'would restart the following units: axb\n' > "${work}/system-said"
run
[[ ${answer} == 1 ]] || fail "a dot in a glob matched any character"
# Settings missing a key it reads wait, rather than sparing nothing.
echo '{}' > "${settings}"
run
[[ ${answer} == 0 && ${said} == *"its settings don't hold"* ]] || fail "settings with no spares let it go: ${said}"
echo '{"spares": [], "sparesSlices": [], "waitsWhile": []}' > "${settings}"
run
[[ ${answer} == 0 && ${said} == *"its settings don't hold"* ]] || fail "settings with no handsOver let it go: ${said}"
plain

# A list it can't read whole waits, either half, and why is kept a minute
# and said once.
printf 'would restart the following units: polkit.service\n' > "${work}/system-said"
touch "${work}/dry-activate-fails"
: > "${asked}"
run
[[ ${answer} == 0 ]] || fail "a switch whose dry-activate failed went with someone here"
[[ ${said} == *"couldn't be read whole: its dry-activate ended 1: it must be run as root"* ]] \
  || fail "its why didn't say the list couldn't be read: ${said}"
lines=$(wc -l < "${journal}")
rm "${work}/dry-activate-fails"
again
[[ ${answer} == 0 ]] || fail "a list it couldn't read a moment ago went before its minute"
reads=$(grep -c switch-to-configuration "${asked}")
[[ ${reads} == 1 ]] || fail "it read a list it couldn't read again within its minute, ${reads} reads"
keeps=0
again
keeps=60
[[ ${answer} == 1 ]] || fail "a list it couldn't read was kept past its minute, so it waited once it could"
touch "${work}/dry-activate-fails"
run
keeps=0
again
keeps=60
now=$(grep -c "dry-activate ended 1" "${journal}")
[[ ${now} == 2 ]] || fail "the same failure was said to the journal ${now} times for two pairs, not once each"
rm "${work}/dry-activate-fails"
touch "${work}/sd-switch-fails"
printf 'Restarting units: google.service\n' > "${work}/user-said"
run
[[ ${answer} == 0 ]] || fail "a switch whose account's dry run failed went with someone here"
rm "${work}/sd-switch-fails"
: > "${work}/user-said"
# Out of time.
touch "${work}/dry-activate-slow"
began=${SECONDS}
within=2
run
within=25
[[ ${answer} == 0 && ${said} == *"dry-activate ended 124"* ]] || fail "a dry-activate past its time didn't wait: ${said}"
((SECONDS - began < 30)) || fail "a dry-activate past its time held it $((SECONDS - began)) s"
rm "${work}/dry-activate-slow"

# Words it doesn't know wait, as does a dry run missing its own line.
printf 'would frobnicate the following units: polkit.service\n' > "${work}/system-said"
run
[[ ${answer} == 0 && ${said} == *"isn't read here"* ]] || fail "a dry-activate in words it doesn't know went: ${said}"
printf 'would restart the following units: polkit.service\n' > "${work}/system-said"
touch "${work}/dry-activate-unsure"
run
[[ ${answer} == 0 && ${said} == *"never said it would activate"* ]] || fail "a dry-activate missing its own line went: ${said}"
rm "${work}/dry-activate-unsure"
printf 'Frobbing units: niri.service\n' > "${work}/user-said"
run
[[ ${answer} == 0 && ${said} == *"isn't read here"* ]] || fail "an account's dry run in words it doesn't know went: ${said}"
printf 'Restarting units: google.service\n' > "${work}/user-said"
touch "${work}/sd-switch-unsure"
run
[[ ${answer} == 0 && ${said} == *"never said it was one"* ]] || fail "an account's dry run missing its own line went: ${said}"
rm "${work}/sd-switch-unsure"

# Accounts: one systemd escapes is found by its name; one it can't find,
# that the running system has, waits; one the running system doesn't
# have is new, with nobody's work under it; a unit naming no generation
# waits; a generation the account runs that's gone waits.
touch "${work}/run/1001/bus"
count=$((count + 1))
system "new-${count}" "bbbb${count}"
printf 'ExecStart=x %s/cccc-home-manager-generation\n' "${store}" \
  > "${work}/new-${count}/etc/systemd/system/home-manager-some\x2done.service"
: > "${asked}"
again
grep -q "runuser -u some-one --" "${asked}" || fail "it didn't read the half of an account systemd escapes"
count=$((count + 1))
system "new-${count}" "bbbb${count}"
printf 'ExecStart=x %s/dddd-home-manager-generation\n' "${store}" \
  > "${work}/new-${count}/etc/systemd/system/home-manager-ghost.service"
printf 'ExecStart=x %s/eeee-home-manager-generation\n' "${store}" \
  > "${work}/old/etc/systemd/system/home-manager-ghost.service"
again
[[ ${answer} == 0 && ${said} == *"couldn't find the account ghost"* ]] || fail "an account it couldn't find went: ${said}"
rm "${work}/old/etc/systemd/system/home-manager-ghost.service"
again
[[ ${answer} == 0 ]] || fail "a failure was forgotten within its minute"
keeps=0
again
keeps=60
[[ ${answer} == 1 ]] || fail "an account only the new system has held the switch: ${said}"
count=$((count + 1))
system "new-${count}" "bbbb${count}"
echo 'ExecStart=x' > "${work}/new-${count}/etc/systemd/system/home-manager-someone.service"
again
[[ ${answer} == 0 && ${said} == *"names no home-manager generation"* ]] || fail "a unit naming no generation went: ${said}"
count=$((count + 1))
system "new-${count}" "bbbb${count}"
echo 'ExecStart=x' > "${work}/old/etc/systemd/system/home-manager-someone.service"
again
[[ ${answer} == 0 && ${said} == *"running home-manager-someone.service names no"* ]] \
  || fail "a running unit naming no generation went: ${said}"
system old aaaa
system gone ffff
ln -sfn "${work}/gone" "${work}/current"
run
[[ ${answer} == 0 && ${said} == *"is gone"* ]] || fail "a generation the account runs that's gone went: ${said}"
ln -sfn "${work}/old" "${work}/current"
: > "${work}/user-said"

# An account with no manager running is read as restarting nothing.
rm "${work}/run/1000/bus"
: > "${asked}"
printf 'Restarting units: waybar.service\n' > "${work}/user-said"
run
[[ ${answer} == 1 ]] || fail "an account with no manager running held the switch"
if grep -q sd-switch "${asked}"; then
  fail "it read the half of an account with no manager running"
fi
touch "${work}/run/1000/bus"
: > "${work}/user-said"

# Its own checks: 0 waits, 1 goes, anything else waits, saying the check's
# last line on its error stream; a word holding a newline is one word.
echo 0 > "${work}/check"
run
[[ ${answer} == 0 && ${said} == *"apps are pressed"* ]] || fail "a check saying wait didn't hold it: ${said}"
echo 2 > "${work}/check"
again
unsure="can't tell whether apps are pressed: it ended 2, saying no pressure file"
[[ ${answer} == 0 && ${said} == *"${unsure}"* ]] \
  || fail "a check that couldn't tell didn't hold it saying its last line, blanks and bells left out: ${said}"
# A last line with no newline, a carriage return, an escape and a byte
# past 0x7f, which a UTF-8 grep could stop at, is said without them.
printf 'looking\nno pressure\r\033\377 file' > "${work}/says"
again
[[ ${answer} == 0 && ${said} == *"${unsure}"* ]] \
  || fail "a check's last line with no newline and odd bytes wasn't said whole: ${said}"
# How the check ended is its own status, whatever it says.
printf 'ended 1\n' > "${work}/says"
again
[[ ${answer} == 0 && ${said} == *"it ended 2, saying ended 1"* ]] \
  || fail "a check that said 'ended 1' and ended 2 was taken at its word: ${said}"
printf 'looking\nno pressure\a file\n\n  \n' > "${work}/says"
echo 1 > "${work}/check"
again
[[ ${answer} == 1 ]] || fail "a check saying go held it, its word with a newline split: ${said}"
# A check that goes and leaves something holding its error stream holds
# nothing up.
touch "${work}/leaves"
began=${SECONDS}
again
[[ ${answer} == 1 && $((SECONDS - began)) -lt 15 ]] \
  || fail "a check that left a process holding its error stream held it $((SECONDS - began)) s: ${said}"
rm "${work}/leaves"

# With away set, a switch naming what it spares goes once the account of
# each unlocked session on the screens has a mark saying its word, written
# at least its seconds ago, with no swayidle mark beside it, and its
# checks don't wait; an account with a manager and no such session isn't
# asked. A mark too new, saying another word, missing, a link or from the
# clock's future waits, as does a swayidle mark beside an old one, any
# one account's, or no unlocked session to ask. Its journal line opens
# with what let it go.
away_set() {
  cat > "${settings}" << EOF
{"spares": ["niri.service"], "sparesSlices": [], "handsOver": [],
 "waitsWhile": [{"command": ["${BASH}", "-c", "exit \$(cat ${work}/check)"],
   "why": "apps are pressed"}],
 "away": {"mark": "away", "says": "away", "seconds": 600}}
EOF
}
away_set
printf 'would restart the following units: niri.service\n' > "${work}/system-said"
: > "${work}/user-said"
# Someone there by two unlocked sessions of two accounts, and a third
# account with a manager running, a greeter, a text console, a login
# over the network and a session signed out, closing and inactive, none
# of them on the screens, and no mark.
rm "${work}/run/1000/someone-at-the-machine"
going='2 user wayland no no active yes 1000
3 user wayland no no active yes 1001
4 manager unspecified no no active yes 1002
9 greeter wayland no no active yes 1002
5 user tty no no active yes 1002
6 user wayland yes no active yes 1002
7 user x11 no no closing no 1002
'
printf '%b' "${going}" > "${sessions}"
mkdir -p "${work}/run/1002"
touch "${work}/run/1002/bus"
now=$(date +%s)
long=$((now - 700))
away() {
  printf '%s\n' "$2" > "${work}/run/$1/away"
  touch -d "@$3" "${work}/run/$1/away"
}
away 1000 away "${long}"
away 1001 away "${long}"
run
[[ ${answer} == 1 ]] || fail "a switch restarting niri.service waited with both accounts away: ${said}"
grep -q "switch to ${work}/new-${count} goes, as each account at the screens has said it is away for 600 s by its mark, though it would stop or restart niri.service" "${journal}" \
  || fail "the journal didn't say being away let it go: $(< "${journal}")"
echo 0 > "${work}/check"
run
[[ ${answer} == 0 && ${said} == *"apps are pressed"* ]] || fail "being away let it go past a check saying wait: ${said}"
echo 1 > "${work}/check"
touch "${work}/run/1000/someone-at-the-machine"
run
[[ ${answer} == 0 && ${said} == *"account 1000 pressed a key or touched within two minutes"* ]] \
  || fail "an old mark beside swayidle's let it go: ${said}"
rm "${work}/run/1000/someone-at-the-machine"
# Someone typing at one account's lock, beside another account unlocked
# and long away, waits.
printf '2 user wayland no yes active yes 1000\n3 user wayland no no active yes 1001\n' > "${sessions}"
touch "${work}/run/1000/someone-at-the-machine"
run
[[ ${answer} == 0 && ${said} == *"account 1000 pressed a key or touched within two minutes"* ]] \
  || fail "a key at one account's lock let another's away go: ${said}"
rm "${work}/run/1000/someone-at-the-machine"
printf '%b' "${going}" > "${sessions}"
away 1000 zz-not-away-zz "${long}"
run
[[ ${answer} == 0 && ${said} == *"account 1000's away doesn't say away"* ]] \
  || fail "the first account's mark saying another word let it go, the second's away: ${said}"
if [[ ${said} == *zz-not-away-zz* ]] || grep -q zz-not-away-zz "${journal}"; then
  fail "it said back what the mark holds: ${said}"
fi
away 1000 away "${long}"
now=$(date +%s)
away 1001 away $((now - 500))
run
[[ ${answer} == 0 && ${said} == *"which it spares, and account 1001's away has said away for under 600 s"* ]] \
  || fail "a mark written 500 s ago let it go: ${said}"
touch -d '+1 hour' "${work}/run/1001/away"
run
[[ ${answer} == 0 && ${said} == *"has said away for under 600 s"* ]] || fail "a mark from the clock's future let it go: ${said}"
rm "${work}/run/1001/away"
run
[[ ${answer} == 0 && ${said} == *"account 1001 has no away to say it is away"* ]] || fail "an account with no mark let it go: ${said}"
echo away > "${work}/away-elsewhere"
touch -d "@${long}" "${work}/away-elsewhere"
ln -s "${work}/away-elsewhere" "${work}/run/1001/away"
run
[[ ${answer} == 0 && ${said} == *"account 1001 has no away"* ]] || fail "a mark that is a link let it go: ${said}"
rm "${work}/run/1001/away"
away 1001 away "${long}"
# Someone there by a lock logind says neither yes nor no of: no account
# said unlocked to ask, so it waits.
printf '2 user wayland no unsure active yes 1000\n' > "${sessions}"
run
[[ ${answer} == 0 && ${said} == *"no unlocked session on the screens"* ]] \
  || fail "with no unlocked session to ask, it went: ${said}"
# A session gone between the list and its read, or one logind says
# short, after one someone-is-here.sh counts, waits.
printf '%b' "${going}" > "${sessions}"
echo 19 > "${work}/listed-only"
run
[[ ${answer} == 0 && ${said} == *"couldn't ask logind whose sessions are on the screens"* ]] \
  || fail "a session gone before its read was passed over: ${said}"
: > "${work}/listed-only"
printf '%b8 user wayland no - active yes 1003\n' "${going}" > "${sessions}"
run
[[ ${answer} == 0 && ${said} == *"couldn't ask logind whose sessions are on the screens"* ]] \
  || fail "a session said with no lock was passed over: ${said}"
printf '%b' "${going}" > "${sessions}"
# A mark named with a slash, a word it can't read, or seconds that aren't
# a plain whole number, isn't read.
for broken in 's|"mark": "away"|"mark": "../away"|' 's|"says": "away"|"says": "a/way"|' \
  's|"says": "away"|"says": ""|' 's|"seconds": 600|"seconds": 0.5|' \
  's|"seconds": 600|"seconds": 600.0|'; do
  away_set
  sed -i "${broken}" "${settings}"
  run
  [[ ${answer} == 0 && ${said} == *"its settings don't hold"* ]] || fail "settings changed by ${broken} were read: ${said}"
done
away_set
# Nobody at the machine, the journal says that is what let it go; one it
# can't say it to still goes.
: > "${sessions}"
run
[[ ${answer} == 1 ]] || fail "nobody at the machine, with away's settings unread, it ended ${answer}"
grep -q "switch to ${work}/new-${count} goes, as nobody is at the machine" "${journal}" \
  || fail "the journal didn't say nobody there let it go: $(< "${journal}")"
count=$((count + 1))
system "new-${count}" "bbbb${count}"
running=$(readlink -f "${work}/current")
key=$(printf '%s %s\n' "${running}" "${work}/new-${count}" | sha256sum | cut -c1-32)
mkdir "${work}/cache/while-here-${key}.said-went"
again
[[ ${answer} == 1 ]] || fail "nobody at the machine, a journal line it couldn't keep held it: ${said}"
answer=0
said=$(UPDATE_TO_MAIN_SYSTEM=${work}/new-${count} UPDATE_TO_MAIN_RUNTIME=${work}/run \
  UPDATE_TO_MAIN_CURRENT=${work}/current UPDATE_TO_MAIN_CACHE=${work}/missing \
  UPDATE_TO_MAIN_STORE=${store} "${work}/while-here" "${settings}" 2>&1) || answer=$?
[[ ${answer} == 1 ]] || fail "nobody at the machine, a cache it couldn't write held it: ${said}"
rm -f "${work}/run/1000/away" "${work}/run/1001/away" "${work}/run/1002/bus"
touch "${work}/run/1000/someone-at-the-machine"
plain
# A clean list for the next case to date forward.
printf 'would restart the following units: polkit.service\n' > "${work}/system-said"
run
[[ ${answer} == 1 ]] || fail "a list naming nothing it spares waited: ${said}"
kept=("${work}/cache/"while-here-????????????????????????????????)
[[ -e ${kept[0]} ]] || fail "no list was kept to date forward"

# A kept list from the clock's future is read again.
touch -d '+1 hour' "${work}/cache/"while-here-*
printf 'would restart the following units: niri.service\n' > "${work}/system-said"
again
[[ ${answer} == 0 ]] || fail "a list kept from the clock's future let it go: ${said}"
printf 'would restart the following units: polkit.service\n' > "${work}/system-said"

# A cache it can't write waits.
answer=0
said=$(UPDATE_TO_MAIN_SYSTEM=${work}/new-${count} UPDATE_TO_MAIN_RUNTIME=${work}/run \
  UPDATE_TO_MAIN_CURRENT=${work}/current UPDATE_TO_MAIN_CACHE=${work}/missing \
  UPDATE_TO_MAIN_STORE=${store} "${work}/while-here" "${settings}" 2>&1) || answer=$?
[[ ${answer} != 1 ]] || fail "with a cache it couldn't write, it let the switch go: ${said}"

# No system named, or one that isn't there, waits.
answer=0
said=$(UPDATE_TO_MAIN_RUNTIME=${work}/run UPDATE_TO_MAIN_CURRENT=${work}/current \
  UPDATE_TO_MAIN_CACHE=${work}/cache "${work}/while-here" "${settings}" 2>&1) || answer=$?
[[ ${answer} == 0 && ${said} == *"no system was named"* ]] || fail "with no system named, it let the switch go: ${said}"
answer=0
said=$(UPDATE_TO_MAIN_SYSTEM=${work}/nowhere UPDATE_TO_MAIN_RUNTIME=${work}/run \
  UPDATE_TO_MAIN_CURRENT=${work}/current UPDATE_TO_MAIN_CACHE=${work}/cache \
  "${work}/while-here" "${settings}" 2>&1) || answer=$?
[[ ${answer} == 0 && ${said} == *"no system was named"* ]] || fail "with a system that isn't there, it let the switch go: ${said}"

# A system not here yet is read from the units its command brought: a
# changed active system unit restarts unless marked not to, a dropped
# active one stops; the account's half is the dry run to the units
# brought, as the account where it runs as it. Not whole waits, as does
# an account it runs as another of.
old_units=${work}/old/etc/systemd/system
printf '[Service]\nExecStart=/a/polkit\n' > "${old_units}/polkit.service"
printf '[Service]\nExecStart=/a/niri\n' > "${old_units}/niri.service"
printf '[Service]\nExecStart=/a/waybar\n' > "${old_units}/waybar-top.service"
printf 'polkit.service\nniri.service\nwaybar-top.service\n' > "${work}/active"
: > "${work}/user-said"
touch "${work}/run/1000/bus"
# Old's units with polkit changed and the account on a new generation.
brought() {
  count=$((count + 1))
  units=${work}/units-${count}
  mkdir -p "${units}/accounts/someone"
  cp -r "${old_units}" "${units}/system"
  printf '[Service]\nExecStart=/b/polkit\n' > "${units}/system/polkit.service"
  printf 'ExecStart=%s/x-hm-setup-env %s/bbbb%s-home-manager-generation\n' "${store}" "${store}" \
    "${count}" > "${units}/system/home-manager-someone.service"
  touch "${units}/whole"
}
elsewhere() {
  answer=0
  said=$(UPDATE_TO_MAIN_SYSTEM=${work}/elsewhere-${count} UPDATE_TO_MAIN_UNITS=${units} \
    UPDATE_TO_MAIN_RUNTIME=${work}/run UPDATE_TO_MAIN_CURRENT=${work}/current \
    UPDATE_TO_MAIN_CACHE=${work}/cache UPDATE_TO_MAIN_STORE=${store} \
    UPDATE_TO_MAIN_KEEPS=${keeps} UPDATE_TO_MAIN_WITHIN=${within} \
    "${work}/while-here" "${settings}" 2>&1) || answer=$?
}
brought
: > "${asked}"
elsewhere
[[ ${answer} == 1 ]] || fail "units brought restarting only polkit.service waited: ${said}"
! grep -q switch-to-configuration "${asked}" || fail "units brought, it ran switch-to-configuration"
grep -q -- "--new-units ${units}/accounts/someone" "${asked}" \
  || fail "units brought, it didn't read the account's half to them: $(< "${asked}")"
grep -q "would stop or restart only polkit.service, none it spares" "${journal}" \
  || fail "units brought, the journal didn't say polkit.service alone: $(< "${journal}")"
brought
printf '[Service]\nExecStart=/b/niri\n' > "${units}/system/niri.service"
elsewhere
[[ ${answer} == 0 && ${said} == *"niri.service"* ]] \
  || fail "units brought changing niri.service, which is active, went: ${said}"
brought
printf '[Unit]\nX-RestartIfChanged=false\n[Service]\nExecStart=/b/niri\n' \
  > "${units}/system/niri.service"
elsewhere
[[ ${answer} == 1 ]] || fail "units brought changing niri.service, marked not to restart, waited: ${said}"
brought
printf '[Service]\nExecStart=/b/niri\n' > "${units}/system/niri.service"
printf 'polkit.service\n' > "${work}/active"
elsewhere
[[ ${answer} == 1 ]] || fail "units brought changing niri.service, which isn't active, waited: ${said}"
printf 'polkit.service\nniri.service\nwaybar-top.service\n' > "${work}/active"
brought
rm "${units}/system/waybar-top.service"
elsewhere
[[ ${answer} == 0 && ${said} == *"waybar-top.service"* ]] \
  || fail "units brought dropping waybar-top.service, which is active, went: ${said}"
brought
rm "${units}/whole"
elsewhere
[[ ${answer} == 0 && ${said} == *"isn't whole"* ]] || fail "units brought cut short didn't wait: ${said}"
brought
echo 1000 > "${work}/me"
: > "${asked}"
elsewhere
[[ ${answer} == 1 ]] || fail "run as the account, units brought restarting only polkit.service waited: ${said}"
if grep -q runuser "${asked}"; then
  fail "run as the account, it called runuser: $(< "${asked}")"
fi
grep -q "sd-switch --user --dry-run" "${asked}" || fail "run as the account, it didn't read its half"
brought
echo 1001 > "${work}/me"
elsewhere
[[ ${answer} == 0 && ${said} == *"runs as another account than someone"* ]] \
  || fail "run as another account, it didn't wait: ${said}"
rm "${work}/me"

if ((failures > 0)); then
  echo "${failures} failed"
  exit 1
fi
echo "while-here waits only for what it spares, or what it can't read"
