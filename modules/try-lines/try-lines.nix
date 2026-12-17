# try-lines.sh as a command, with what it reads the launcher's table with;
# home.nix puts it on the path and checks.nix tests it.
{
  coreutils,
  gnugrep,
  gnused,
  jq,
  writeShellApplication,
}:
writeShellApplication {
  name = "try-lines";
  runtimeInputs = [
    coreutils
    gnugrep
    gnused
    jq
  ];
  text = builtins.readFile ./try-lines.sh;
}
