# The lock-follows command (lock-follows.sh), with lock-follows-lands
# (lands.sh), which it lands its own pull request through: git and jq are
# their own, while nix, the pull request command, merge-net and
# nix-offload come from the PATH it's run with, the account's, so a check
# can give stand-ins for each.
{
  coreutils,
  gawk,
  git,
  gnused,
  jq,
  writeShellApplication,
}:
let
  lands = writeShellApplication {
    name = "lock-follows-lands";
    runtimeInputs = [
      coreutils
      git
      jq
    ];
    text = builtins.readFile ./lands.sh;
  };
in
writeShellApplication {
  name = "lock-follows";
  runtimeInputs = [
    coreutils
    gawk
    git
    gnused
    jq
    lands
  ];
  text = builtins.readFile ./lock-follows.sh;
}
