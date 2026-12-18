# read.sh as a program, run with the tools it calls and nothing a unit's
# own PATH holds. home.nix names it as the reading of the harness's
# guard, and the VM test of the hosts
# (../../../tests/vm/admin/pi-hosts-recover.nix) runs the same program
# against units systemd itself keeps, where alone its count of restarts
# and its states are real.
{ lib, pkgs }:
pkgs.writeShellScript "harness-swap-read" ''
  export PATH=${
    lib.makeBinPath [
      pkgs.coreutils
      pkgs.gawk
      pkgs.gnugrep
      pkgs.gnused
    ]
  }
  exec ${lib.getExe pkgs.bash} ${./read.sh} "$@"
''
