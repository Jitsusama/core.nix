# shellcheck shell=bash
# How the shell takes a switch's files (modules/quickshell/takes-new-files.sh),
# run with bash and that script as its argument. A stand-in systemctl says
# whether the shell is running and writes down every handover and restart
# it's asked for, refusing a handover when told to, so no real shell is
# handed over or restarted. Asked how the shell's unit stands, or what
# this script's own unit runs, in the script's own words and no others, it
# says what run/state or run/names holds, or fails where told a unit can't
# be read, and writes each such read down; told a handover ends badly but
# done, it links the files asked for as a handover's last step does; the
# launcher's mark is written as the
# shell writes it, its time dating the close, and Super+S's talk line's
# beside it.
set -u
script=$1
here=$PWD
mkdir -p bin run
export XDG_RUNTIME_DIR=$here/run
{
  printf '#!%s\n' "${BASH}"
  cat << 'EOF'
if [[ $* == *is-active* ]]; then exit "${SHELL_STOPPED:-0}"; fi
if [[ $* == *show* ]]; then
  echo "$*" >> "${XDG_RUNTIME_DIR}/read"
  [[ -e ${XDG_RUNTIME_DIR}/unread ]] && exit 1
  case $* in
    "--user show --property=ActiveState --value quickshell.service") kept=state ;;
    "--user show --property=ExecStart --value quickshell-takes-new-files.service") kept=names ;;
    *) exit 1 ;;
  esac
  cat "${XDG_RUNTIME_DIR}/${kept}" 2> /dev/null
  exit 0
fi
echo "$*" >> "${XDG_RUNTIME_DIR}/asked"
if [[ $* == *reload* ]]; then
  [[ -n ${HANDOVER_DONE:-} ]] && ln -sfn "${HANDOVER_DONE}" "${XDG_RUNTIME_DIR}/quickshell-files"
  exit "${HANDOVER_REFUSED:-0}"
fi
EOF
} > bin/systemctl
chmod +x bin/systemctl
export PATH=$here/bin:$PATH
failed=0

# Runs one case from nothing asked, the shell running on files "old" and
# this script's unit naming "new", as systemd shows what a unit runs.
case_of() {
  rm -f run/asked run/quickshell-launcher run/quickshell-talk-line run/said run/state run/unread
  rm -f run/read
  echo "{ path=bash ; argv[]=bash script new ; ignore_errors=no }" > run/names
  ln -sfn old run/quickshell-files
  unset SHELL_STOPPED HANDOVER_REFUSED HANDOVER_DONE
}
# A launcher shut a minute, so the script asks for its handover at once.
idle() {
  echo closed > run/quickshell-launcher
  touch -d '-60 seconds' run/quickshell-launcher
}
# Starts the script behind a handover whose asking ends badly, and comes
# back once it has read the shell's unit, so it's in its wait or past it.
behind() {
  HANDOVER_REFUSED=1 bash "${script}" new 1 > run/said &
  taking=$!
  # Polled, the script no child that says when it has read: the check's own bound ends it.
  until [[ -s run/read ]]; do sleep 0.1; done
}
started_again() {
  grep -qx -- "--user restart --no-block quickshell-takes-new-files.service" run/asked 2> /dev/null
}
# Whether it took the new files, handed over, or restarted once refused.
restarted() { grep -qx -- "--user reload quickshell.service" run/asked 2> /dev/null; }
restarted_after_all() { grep -qx -- "--user restart quickshell.service" run/asked 2> /dev/null; }
wrong() {
  echo "$1"
  failed=1
}

case_of
said=$(bash "${script}" old 1)
! restarted || wrong "a shell already on its files was restarted: ${said}"

case_of
said=$(SHELL_STOPPED=3 bash "${script}" new 1)
! restarted || wrong "a stopped shell was started, which its own start does: ${said}"

case_of
echo closed > run/quickshell-launcher
touch -d '-60 seconds' run/quickshell-launcher
said=$(bash "${script}" new 1)
restarted || wrong "a launcher shut a minute didn't bring the new files: ${said}"
[[ ${said} == *"launcher shut 30 s"* ]] || wrong "the restart didn't say why: ${said}"
! restarted_after_all || wrong "a handover done was followed by a restart: ${said}"

# A handover refused leaves the old shell, so it restarts onto the files.
case_of
echo closed > run/quickshell-launcher
touch -d '-60 seconds' run/quickshell-launcher
said=$(HANDOVER_REFUSED=1 bash "${script}" new 1)
restarted_after_all || wrong "a handover refused left the shell on its old files: ${said}"
[[ ${said} == *"handover refused"* ]] || wrong "the restart after a refusal didn't say why: ${said}"

# An asking that ends badly with the handover done is no refusal: a second
# switch re-executed systemd under the first's handover on 2026-12-12, the
# asking lost its bus, and the restart that followed ended the handover.
case_of
echo closed > run/quickshell-launcher
touch -d '-60 seconds' run/quickshell-launcher
said=$(HANDOVER_REFUSED=1 HANDOVER_DONE=new bash "${script}" new 1) ||
  wrong "a handover done, its asking ended badly, ended as failed: ${said}"
! restarted_after_all || wrong "a handover done, its asking ended badly, was restarted: ${said}"
[[ ${said} == *"nothing restarts"* ]] || wrong "a handover left be didn't say why: ${said}"

# Nor is one still going: the unit reloading, on its way up or down as where
# a handover behind the lock restarts it, or not to be read. It's waited on,
# and nothing restarts under it, the shell on its new files once done.
for going in reloading activating deactivating unread; do
  case_of
  idle
  if [[ ${going} == unread ]]; then touch run/unread; else echo "${going}" > run/state; fi
  behind
  kill -0 "${taking}" 2> /dev/null || wrong "a handover still going (${going}) wasn't waited on"
  ! restarted_after_all || wrong "a handover still going (${going}) was restarted: $(< run/said)"
  ln -sfn new run/quickshell-files
  rm -f run/unread
  echo active > run/state
  wait "${taking}" || wrong "a handover done after a wait (${going}) ended badly: $(< run/said)"
  ! restarted_after_all || wrong "a handover done after a wait (${going}) was restarted"
done

# One waited on that then turns out refused restarts the shell, as one
# refused at once does.
case_of
idle
echo reloading > run/state
behind
echo active > run/state
wait "${taking}"
restarted_after_all || wrong "a handover refused after a wait left the old files: $(< run/said)"
[[ $(< run/said) == *"handover refused"* ]] || wrong "that restart didn't say why: $(< run/said)"

# One still going at its bound is left as it is, said with what the unit
# last said, and ends as failed; on its new files by then, it ends well.
case_of
idle
echo reloading > run/state
said=$(HANDOVER_REFUSED=1 bash "${script}" new 1 1) && wrong "a handover never done ended well"
! restarted_after_all || wrong "a handover still going at its bound was restarted: ${said}"
[[ ${said} == *"1 s on the shell's unit was still reloading"* ]] ||
  wrong "the bound didn't say what it does: ${said}"
case_of
idle
touch run/unread
said=$(HANDOVER_REFUSED=1 bash "${script}" new 1 1) && wrong "a unit never read ended well"
[[ ${said} == *"was still not to be read"* ]] || wrong "a unit never read wasn't said: ${said}"
case_of
idle
touch run/unread
said=$(HANDOVER_REFUSED=1 HANDOVER_DONE=new bash "${script}" new 1 1) ||
  wrong "a shell on its new files at the bound ended as failed: ${said}"
! restarted_after_all || wrong "a shell on its new files at the bound was restarted: ${said}"
! started_again || wrong "a unit not to be read was taken to name other files: ${said}"

# A later switch that names other files cut the asking short: this starts
# again for those, whichever list the handover linked, and restarts no shell.
for linked in new other old; do
  case_of
  idle
  echo "{ path=bash ; argv[]=bash script other ; ignore_errors=no }" > run/names
  said=$(HANDOVER_REFUSED=1 HANDOVER_DONE=${linked} bash "${script}" new 1)
  started_again || wrong "a later switch's files (${linked} linked) weren't started for: ${said}"
  ! restarted_after_all || wrong "a later switch's files (${linked} linked) restarted: ${said}"
  [[ ${said} == *"later switch"* ]] || wrong "starting again didn't say why: ${said}"
done

case_of
echo closed > run/quickshell-launcher
started=$(date +%s)
said=$(bash "${script}" new 1)
restarted || wrong "a launcher shut a moment ago held the shell past its bound: ${said}"
[[ ${said} == *"stayed in use"* ]] ||
  wrong "a launcher shut a moment ago wasn't waited on as in use: ${said}"
ended=$(date +%s)
((ended - started >= 1)) || wrong "it didn't wait for its bound"

# Past its bound it still waits for the launcher to close, so it never
# shuts the launcher under Joel's hands, and restarts the shell as it does.
case_of
echo open > run/quickshell-launcher
bash "${script}" new 1 > run/said &
taking=$!
sleep 2
! restarted || wrong "an open launcher was shut past the bound: $(< run/said)"
echo closed > run/quickshell-launcher
wait "${taking}"
restarted || wrong "the launcher's close past the bound didn't bring the new files"
said=$(< run/said)
[[ ${said} == *"stayed in use"* ]] || wrong "the bound's restart didn't say why: ${said}"

# Super+S's line holds it as the launcher does, open or shut a moment ago.
case_of
echo closed > run/quickshell-launcher
touch -d '-60 seconds' run/quickshell-launcher
echo open > run/quickshell-talk-line
bash "${script}" new 1 > run/said &
taking=$!
sleep 2
! restarted || wrong "an open talk line was shut past the bound: $(< run/said)"
echo closed > run/quickshell-talk-line
wait "${taking}"
restarted || wrong "the talk line's close didn't bring the new files"

case_of
echo closed > run/quickshell-talk-line
said=$(bash "${script}" new 1)
[[ ${said} == *"stayed in use"* ]] ||
  wrong "a talk line shut a moment ago wasn't waited on as in use: ${said}"

case_of
rm run/quickshell-files
said=$(bash "${script}" new 1)
restarted || wrong "a shell that never said its files wasn't brought onto them: ${said}"

exit "${failed}"
