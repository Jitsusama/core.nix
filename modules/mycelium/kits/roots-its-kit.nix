# What roots, as a node starts, the kit its link leads to
# (roots-its-kit.sh says why), as a program: the script with the tools it
# runs, the store's own command among them. Its path moves with those
# tools and its own text, never with a kit, so a node's service may name
# it where it may not name a kit.
{
  coreutils,
  lib,
  # The package whose nix-store roots: the account's own where its home
  # names one, and a stand-in in the script's test.
  nix,
  writeShellApplication,
}:
writeShellApplication {
  name = "roots-its-kit";
  runtimeInputs = [
    coreutils
    (lib.getBin nix)
  ];
  text = builtins.readFile ./roots-its-kit.sh;
}
