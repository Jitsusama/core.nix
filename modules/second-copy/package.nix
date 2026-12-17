# second-copy, the script beside this with what it runs on its path: tar,
# zstd, age and ssh for the stream, the plugins that open a copy with a key
# this machine holds, and pv for a stream that is paced.
{
  lib,
  stdenv,
  writeShellApplication,
  age,
  age-plugin-fido2-hmac,
  age-plugin-tpm,
  coreutils,
  findutils,
  gawk,
  gnugrep,
  gnused,
  gnutar,
  jq,
  openssh,
  pv,
  util-linux,
  zstd,
}:
writeShellApplication {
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
    pv
    util-linux
    zstd
  ]
  ++ lib.optional stdenv.hostPlatform.isLinux age-plugin-tpm;
  text = builtins.readFile ./second-copy.sh;
}
