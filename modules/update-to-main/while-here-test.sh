#!/usr/bin/env bash
# The test of while-here.sh, whether a switch the follower asked for waits
# for someone at the machine. Nobody at it, the switch goes and nothing is
# read. Someone at it, the switch goes only when what it would stop or
# restart, read once for each pair of systems, names no unit it spares, by
# name or by slice, in the system's half or an account's, and none of its
# own checks waits; a list it can't read whole, or no system named, waits.
# What it read and the rule it went by are said to the journal once.
# switch-to-configuration, sd-switch, runuser, systemctl, systemd-cat and
# id are stand-ins saying what they were asked.
#
#   while-here-test.sh WHILE-HERE
set -euo pipefail

script=$1
work=${PWD}/while-here
mkdir -p "${work}/bin" "${work}/run/1000" "${work}/cache"
asked=${work}/asked
journal=${work}/journal
: > "${asked}"
: > "${journal}"

sed -e "1s|.*|#!${BASH}|" -e "s|@path@|${work}/bin|g" "${script}" > "${work}/while-here"
chmod +x "${work}/while-here"

# sd-switch says what the account's half of the test says, and fails when
# it's told to.
cat > "${work}/bin/sd-switch" << EOF
#!${BASH}
printf 'sd-switch %s\n' "\$*" >> ${asked}
[ ! -e ${work}/sd-switch-fails ] || { echo 'Failed to connect to bus' >&2; exit 1; }
echo 'Performing dry-run'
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
# systemctl says a unit's slice from the test's slices file.
cat > "${work}/bin/systemctl" << EOF
#!${BASH}
unit=\${*: -1}
grep "^\${unit} " ${work}/slices | cut -d' ' -f2 || true
EOF
cat > "${work}/bin/systemd-cat" << EOF
#!${BASH}
shift 2
"\$@" >> ${journal}
EOF
cat > "${work}/bin/id" << EOF
#!${BASH}
[ "\$2" = someone ] && echo 1000 || exit 1
EOF
chmod +x "${work}/bin/"*
: > "${work}/slices"
: > "${work}/user-said"

# A system whose switch says SAID, and whose account runs the home-manager
# generation GENERATION.
system() {
  local name=$1 generation=$2
  mkdir -p "${work}/${name}/bin" "${work}/${name}/etc/systemd/system"
  cat > "${work}/${name}/bin/switch-to-configuration" << EOF
#!${BASH}
printf 'switch-to-configuration %s\n' "\$*" >> ${asked}
[ ! -e ${work}/dry-activate-fails ] || { echo 'it must be run as root' >&2; exit 1; }
cat ${work}/system-said
EOF
  chmod +x "${work}/${name}/bin/switch-to-configuration"
  printf 'ExecStart=/nix/store/x-hm-setup-env /nix/store/%s-home-manager-generation\n' "${generation}" \
    > "${work}/${name}/etc/systemd/system/home-manager-someone.service"
}
system old aaaa
ln -sfn "${work}/old" "${work}/current"
count=0

settings=${work}/settings.json
cat > "${settings}" << EOF
{"spares": ["niri.service", "waybar*"], "sparesSlices": ["app.slice"],
 "waitsWhile": [{"command": ["${BASH}", "-c", "exit \$(cat ${work}/check)"], "why": "apps are pressed"}]}
EOF
echo 1 > "${work}/check"

failures=0
fail() {
  echo "FAIL: $1"
  failures=$((failures + 1))
}

# Runs it for a new system each time, so each case reads its own list;
# sets answer and said.
run() {
  count=$((count + 1))
  system "new-${count}" "bbbb${count}"
  again
}
again() {
  answer=0
  said=$(UPDATE_TO_MAIN_SYSTEM=${work}/new-${count} UPDATE_TO_MAIN_RUNTIME=${work}/run \
    UPDATE_TO_MAIN_CURRENT=${work}/current UPDATE_TO_MAIN_CACHE=${work}/cache \
    "${work}/while-here" "${settings}" 2>&1) || answer=$?
}

# Nobody at the machine: it goes, reading nothing.
printf 'would restart the following units: niri.service\n' > "${work}/system-said"
run
[[ ${answer} == 1 ]] || fail "nobody at the machine, it ended ${answer}, not 1"
if grep -q switch-to-configuration "${asked}"; then
  fail "nobody at the machine, it read the switch anyway"
fi

touch "${work}/run/1000/someone-at-the-machine" "${work}/run/1000/bus"

# Someone here, and the switch restarts only what nobody sees.
printf 'would stop the following units: disk-guard.service\nwould restart the following units: polkit.service, nix-daemon.service\nwould reload the following units: dbus-broker.service\n' \
  > "${work}/system-said"
printf 'Restarting units: google.service\nKeeping old units: mycelium.service\n' > "${work}/user-said"
: > "${asked}"
run
[[ ${answer} == 1 ]] || fail "a list naming nothing it spares waited: ${said}"
grep -q "switch-to-configuration dry-activate" "${asked}" || fail "it didn't read the system's half by dry-activate"
grep -q -- "--old-units /nix/store/aaaa-home-manager-generation/home-files/.config/systemd/user" "${asked}" \
  && fail "it read an old generation's units that aren't there"
grep -q -- "--new-units /nix/store/bbbb${count}-home-manager-generation/home-files/.config/systemd/user" "${asked}" \
  || fail "it didn't read the account's half between its generations"
grep -q "runuser -u someone --" "${asked}" || fail "it didn't read the account's half as the account"
grep -q "would stop or restart only disk-guard.service,polkit.service,nix-daemon.service,google.service, none it spares" "${journal}" \
  || fail "the journal didn't say the list it read and the rule: $(< "${journal}")"
grep -q "goes with someone at the machine" "${journal}" || fail "the journal didn't say it went"
lines=$(wc -l < "${journal}")
: > "${asked}"
again
[[ ${answer} == 1 ]] || fail "the same list read again waited"
if grep -q switch-to-configuration "${asked}"; then
  fail "it read the same pair of systems again rather than keeping the list"
fi
now=$(wc -l < "${journal}")
[[ ${now} == "${lines}" ]] || fail "it said the same list to the journal twice"

# A unit it spares by name, in the system's half.
printf 'would restart the following units: polkit.service, niri.service\n' > "${work}/system-said"
: > "${work}/user-said"
run
[[ ${answer} == 0 ]] || fail "a switch restarting niri.service went with someone here"
[[ ${said} == *"would stop or restart niri.service"* ]] || fail "its why didn't name niri.service: ${said}"
grep -q "niri.service, which it spares, so it waits for nobody at the machine; the rest it would: polkit.service" "${journal}" \
  || fail "the journal didn't say what it spares: $(< "${journal}")"

# By a glob, in the account's half.
printf 'would restart the following units: polkit.service\n' > "${work}/system-said"
printf 'Stopping units: waybar-top.service\n' > "${work}/user-said"
run
[[ ${answer} == 0 ]] || fail "a switch stopping waybar-top.service went with someone here"

# By its slice.
printf 'Restarting units: chat.service\n' > "${work}/user-said"
echo "chat.service app.slice" > "${work}/slices"
run
[[ ${answer} == 0 ]] || fail "a switch restarting a unit in app.slice went with someone here"
: > "${work}/slices"
: > "${work}/user-said"

# A glob's other characters are themselves.
cat > "${settings}" << EOF
{"spares": ["a.b"], "sparesSlices": [], "waitsWhile": []}
EOF
printf 'would restart the following units: axb\n' > "${work}/system-said"
run
[[ ${answer} == 1 ]] || fail "a dot in a glob matched any character"
cat > "${settings}" << EOF
{"spares": ["niri.service", "waybar*"], "sparesSlices": ["app.slice"],
 "waitsWhile": [{"command": ["${BASH}", "-c", "exit \$(cat ${work}/check)"], "why": "apps are pressed"}]}
EOF

# A list it can't read whole waits, either half.
printf 'would restart the following units: polkit.service\n' > "${work}/system-said"
touch "${work}/dry-activate-fails"
run
[[ ${answer} == 0 ]] || fail "a switch whose dry-activate failed went with someone here"
[[ ${said} == *"couldn't be read whole"* ]] || fail "its why didn't say the list couldn't be read: ${said}"
rm "${work}/dry-activate-fails"
touch "${work}/sd-switch-fails"
run
[[ ${answer} == 0 ]] || fail "a switch whose account's dry run failed went with someone here"
rm "${work}/sd-switch-fails"
again
[[ ${answer} == 1 ]] || fail "a list it couldn't read was kept, so it waited once it could"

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

# Its own checks: 0 waits, 1 goes, anything else waits.
echo 0 > "${work}/check"
run
[[ ${answer} == 0 && ${said} == *"apps are pressed"* ]] || fail "a check saying wait didn't hold it: ${said}"
echo 2 > "${work}/check"
again
[[ ${answer} == 0 && ${said} == *"can't tell whether apps are pressed"* ]] \
  || fail "a check that couldn't tell didn't hold it: ${said}"
echo 1 > "${work}/check"
again
[[ ${answer} == 1 ]] || fail "a check saying go held it"

# No system named waits.
answer=0
said=$(UPDATE_TO_MAIN_RUNTIME=${work}/run UPDATE_TO_MAIN_CURRENT=${work}/current \
  UPDATE_TO_MAIN_CACHE=${work}/cache "${work}/while-here" "${settings}" 2>&1) || answer=$?
[[ ${answer} == 0 ]] || fail "with no system named, it let the switch go"

if ((failures > 0)); then
  echo "${failures} failed"
  exit 1
fi
echo "while-here waits only for what it spares, or what it can't read"
