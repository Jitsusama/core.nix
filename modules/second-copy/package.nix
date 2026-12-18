# A command of the second copy, each a script beside this with what it
# runs on its path: second-copy, which the machine copied answers its
# keeper with (second-copy.sh), with tar, zstd and age for the stream, the
# plugins that open a copy with a key that machine holds, pv for a stream
# that is paced and, on Linux, systemd-run for the unit an answer is made
# in; or, where program names it, second-copy-keep, which the keeper
# fetches and keeps with (second-copy-keep.sh), with ssh to ask and to
# check a signature and GNU's coreutils, so a Mac sums and counts as Linux
# does. Each is spelled out with its own name and script, so
# commands-agree finds each and holds it to the convention.
{
  lib,
  stdenv,
  writeShellApplication,
  age,
  age-plugin-fido2-hmac,
  age-plugin-tpm,
  coreutils,
  findutils,
  flock,
  gawk,
  gnugrep,
  gnused,
  gnutar,
  jq,
  openssh,
  pv,
  systemd,
  util-linux,
  zstd,
  program ? "second-copy",
}:
let
  # flock, which util-linux gives Linux and a Mac takes on its own.
  lock = if stdenv.hostPlatform.isLinux then util-linux else flock;
  programs = {
    second-copy = writeShellApplication {
      name = "second-copy";
      runtimeInputs = [
        age
        age-plugin-fido2-hmac
        coreutils
        findutils
        gawk
        gnugrep
        gnused
        gnutar
        jq
        openssh
        lock
        pv
        zstd
      ]
      ++ lib.optionals stdenv.hostPlatform.isLinux [
        age-plugin-tpm
        systemd
      ];
      text = builtins.readFile ./second-copy.sh;
    };
    second-copy-keep = writeShellApplication {
      name = "second-copy-keep";
      runtimeInputs = [
        coreutils
        gnugrep
        gnused
        jq
        lock
        openssh
      ];
      text = builtins.readFile ./second-copy-keep.sh;
    };
  };
in
programs.${program}
