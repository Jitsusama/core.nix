# hardware-report, the script beside this file, with the tools it reads the
# hardware through that a NixOS system doesn't carry by itself. The rest, such
# as niri, wpctl, networkctl and bootctl, come from the system it runs on, so they
# answer for the versions it actually runs. writeShellApplication checks the
# script with shellcheck as it builds.
{
  writeShellApplication,
  coreutils,
  findutils,
  gnugrep,
  util-linux,
  pciutils,
  usbutils,
  v4l-utils,
  alsa-utils,
  iw,
}:
writeShellApplication {
  name = "hardware-report";
  runtimeInputs = [
    coreutils
    findutils
    gnugrep
    util-linux
    pciutils
    usbutils
    v4l-utils
    alsa-utils
    iw
  ];
  text = builtins.readFile ./hardware-report.sh;
}
