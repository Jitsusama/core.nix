# shellcheck shell=bash
# Says, as a warning for the day's health read, while the v4l2loopback
# loaded isn't the build its package, the one argument, holds. A switch
# leaves a module loaded as it was, so a patch to it does nothing until the
# cameras are stopped and it's loaded again, or the machine boots; and
# NixOS's modprobe looks in the booted system first, so a plain reload
# takes the old build again. Nothing loaded says nothing.
set -euo pipefail

loaded=$(cat /sys/module/v4l2loopback/srcversion 2>/dev/null) || exit 0
# The module, compressed or not, and not the signing certificate that may
# sit beside it.
module=$(find "$1"/lib/modules -name 'v4l2loopback.ko*' ! -name '*.cer' -print -quit)
built=$(modinfo -F srcversion "$module")
if [[ "${loaded}" != "${built}" ]]; then
  echo "<4>the loaded v4l2loopback (${loaded}) is not this system's (${built});" \
    "stop the cameras, then rmmod it and modprobe it with" \
    "MODULE_DIR=/run/current-system/kernel-modules/lib/modules, or boot" >&2
fi
