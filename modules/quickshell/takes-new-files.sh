# shellcheck shell=bash
# Brings the shell onto the files its unit names now, once the launcher is
# idle. A switch leaves the running shell alone (home.nix's keep-old), since
# a restart inside the switch came wherever the switch's turn fell: at 18:08
# on 13 November one landed 60 s after the launcher closed, as Joel opened
# it. This then hands the shell over once the launcher and Super+S's talk line
# have been shut 30 s, or after an hour of them in use at their next close,
# never shutting one under Joel's hands, so a switch that changes the shell
# is on screen the same night. Its words are the list of the shell's
# files the unit names now and, for its check, how long to wait at most on
# the launcher and then on a handover still going, each in seconds. The
# shell's start links the list it started from in
# $XDG_RUNTIME_DIR/quickshell-files, so one already on its files is left be.
files=$1
waits_at_most=${2:-3600}
# systemd gives the unit's reload 90 s, its default, before it ends it; a
# unit still on its way past that and a half minute more isn't in a
# handover systemd is still running.
handover_waits=${3:-120}

# The unit's reload hands it over to a new shell, the old one answering
# until the new one is ready (shell-hands-over.sh), where a restart left no
# launcher, bar or lock client for about a second. A handover that refuses,
# as when the new shell won't load, leaves the old one, so it restarts.
# An asking that ends badly is no refusal by itself. On 2026-12-12 a second
# switch came 11 s after the first and re-executed the account's systemd
# 3.8 s into the handover: the systemctl waiting here lost its bus
# ("D-Bus connection terminated while waiting for jobs"), the handover was
# still going, and the restart that followed ended it, a cold stop of the
# bar, the notices and the lock. So after a bad end it reads the unit, and
# restarts only once the unit is on its way nowhere and the shell still
# isn't on the files asked for, which the handover's last step links.
# What cut the asking short may be a later switch that names other files:
# its own start of this unit did nothing, this one still running, so where
# the unit names this list no more it starts again, for the list it names.
take() {
  systemctl --user reload quickshell.service && exit 0
  local state="" named="" began=${SECONDS}
  # A unit that can't be read, as while systemd re-executes, may be reloading,
  # and one starting or stopping is on its way to a shell, as where a
  # handover behind the lock restarts it (shell-hands-over.sh).
  while ! state=$(systemctl --user show --property=ActiveState --value quickshell.service) ||
    [[ ${state} =~ ^(reloading|activating|deactivating)$ ]]; do
    if ((SECONDS - began >= handover_waits)); then
      on_its_files && break
      echo "the handover's asking ended badly, and ${handover_waits} s on the shell's unit" \
        "was still ${state:-not to be read}, so the shell is left as it is: nothing restarts" \
        "under a handover, and the next switch asks again"
      exit 1
    fi
    # Polled, as the handover is systemd's job and no child of this script.
    sleep 1
  done
  # Read as naming this list still where it can't be read, so a refusal restarts.
  named=$(systemctl --user show --property=ExecStart --value "${unit}") || named=${files}
  if [[ ${named} != *"${files}"* ]]; then
    echo "the handover's asking ended badly and a later switch names other files, so this" \
      "starts again for those"
    exec systemctl --user restart --no-block "${unit}"
  fi
  if on_its_files; then
    echo "the handover's asking ended badly $((SECONDS - began)) s before it was done, and" \
      "the shell is on its new files, so nothing restarts"
    exit 0
  fi
  echo "the handover refused, so the shell restarts onto its new files"
  exec systemctl --user restart quickshell.service
}
on_its_files() {
  [[ $(readlink "${runtime}/quickshell-files" 2> /dev/null || true) == "${files}" ]]
}
unit=quickshell-takes-new-files.service
runtime=${XDG_RUNTIME_DIR:?}
marks=("${runtime}/quickshell-launcher" "${runtime}/quickshell-talk-line")

linked=$(readlink "${runtime}/quickshell-files" 2>/dev/null || true)
if [[ ${linked} == "${files}" ]]; then
  exit 0
fi
if ! systemctl --user --quiet is-active quickshell.service; then
  echo "the shell isn't running, so it takes its new files as it starts"
  exit 0
fi

# The shell writes "open" or "closed" in each mark only as it changes, so a
# mark's time dates the close, and someone who just pressed Return in it is
# still at it. The talk line's mark is there only once the line writes it.
up() {
  local mark
  for mark in "${marks[@]}"; do
    grep -qx open "${mark}" 2>/dev/null && return 0
  done
  return 1
}
in_use() {
  up && return 0
  local mark written now
  now=$(date +%s)
  for mark in "${marks[@]}"; do
    written=$(stat -c %Y "${mark}" 2>/dev/null) || continue
    ((now - written < 30)) && return 0
  done
  return 1
}

started=$(date +%s)
while in_use; do
  now=$(date +%s)
  if ((now - started >= waits_at_most)); then
    while up; do
      sleep 1
    done
    echo "the launcher stayed in use $((waits_at_most / 60)) min, so the shell takes its new" \
      "files as it shuts"
    take
  fi
  sleep 1
done
now=$(date +%s)
echo "the shell takes its new files, the launcher shut 30 s, $((now - started)) s after the switch"
take
