# shellcheck shell=bash
# Gathers what a NixOS laptop's hardware and services say about themselves
# into one folder, one file per part, to read beside a machine's checklist.
# It only reads: nothing it runs needs root or changes a setting. A command
# that fails, hangs or isn't there is written down with its exit status, and
# the rest still run, since a missing answer is itself a finding. Its help
# and failures take the shape every command of ours does (docs/commands.md),
# by hand.

case "${1:-}" in
-h | --help)
  cat << 'EOF'
hardware-report  gather what this machine's hardware says

  Writes a file for each part into a folder and prints the
  folder's path: the system, its boot, journal and kernel,
  devices, display, audio, camera, network, power, sensors,
  security, storage and firmware. It only reads: a command
  that fails or isn't there is written down with its exit
  status and the rest still run.

USAGE
  hardware-report [FOLDER]

  FOLDER  where the files go; left out, a folder named
          for now under ~/validation

EXAMPLES
  hardware-report
  hardware-report /tmp/report

EXIT
  0   gathered, whatever each command said
  64  asked wrongly
EOF
  exit 0
  ;;
*) ;;
esac

if [[ $# -gt 1 ]]; then
  printf '%s\n' "hardware-report takes one folder at most" \
    "  try  hardware-report --help" >&2
  exit 64
fi

out="${1:-${HOME}/validation/$(date +%Y-%m-%d-%H%M%S)}"
mkdir -p "${out}"

# Appends one command and what it printed to a part's file. Twenty seconds is
# far longer than any of these takes, and short enough that a device that
# never answers costs little. Nothing is asked on standard input.
record() {
  local part=$1
  shift
  {
    printf '$ %s\n' "$*"
    timeout 20 "$@" </dev/null 2>&1 || printf '(exit %s)\n' "$?"
    printf '\n'
  } >>"${out}/${part}.txt"
}

dmi=/sys/class/dmi/id
record system uname -a
record system cat /etc/os-release /proc/cmdline
record system readlink /run/current-system
record system cat "${dmi}/sys_vendor" "${dmi}/product_name" "${dmi}/product_sku" \
  "${dmi}/bios_version" "${dmi}/bios_date"

record boot bootctl status --no-pager
record boot systemd-analyze
record boot systemctl --failed --no-pager
record boot systemctl --user --failed --no-pager
record boot systemctl --user status quickshell speaker-tuning --no-pager
record journal journalctl --boot --priority warning --no-pager
record kernel journalctl --boot --dmesg --no-pager

record devices lspci -nnk
record devices lsusb
record devices lsusb -t
record devices cat /proc/bus/input/devices

record display niri msg outputs
record display ls -l /dev/dri

record audio wpctl status
record audio aplay -l
record audio arecord -l

record camera v4l2-ctl --list-devices
record camera systemctl status camera --no-pager
record camera journalctl --boot --unit camera --no-pager

record network networkctl list
record network networkctl status --no-pager
record network resolvectl status --no-pager
record network varlinkctl call /run/wifid/io.jitsusama.Wifi io.jitsusama.Wifi.Describe '{}'
record network iw dev
record network rfkill list
record network bluetoothctl list
record network ip -brief address

record power upower --dump
record power powerprofilesctl
record power brightnessctl --list
record power cat /sys/power/mem_sleep

record sensors find -L /sys/bus/iio/devices -maxdepth 2 -name name \
  -exec grep -H . {} +

record security systemd-cryptenroll --tpm2-device=list
record security fido2-token -L
record security systemctl --user status ssh-tpm-agent.socket --no-pager

record storage lsblk -f
record storage findmnt --real
record storage swapon --show
record storage df -h

record firmware fwupdmgr get-devices

echo "${out}"
