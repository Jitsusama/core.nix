# The crate's own checks (nix/checks.nix), which the repository's
# checks.nix gathers with every other folder's, and one of what the
# repository's flake makes of the crate. Each of the crate's goes by the
# name it has there where that begins `mycelium`, and by `mycelium-`
# before it otherwise, so none is taken for a check of the whole
# repository (`nix-is-clean` is the crate's nix files alone).
{
  lib,
  pkgs,
  self,
  ...
}:
let
  inherit (pkgs.stdenv.hostPlatform) system;
  inherit (self.lib) mycelium;
  revision = 1800000000;
  commit = "1111111111111111111111111111111111111111";
  # The command of this system's as `named` makes it for a commit.
  namedAt = commit: (mycelium.named commit).packages.${system}.default;
in
lib.mapAttrs' (
  name: lib.nameValuePair (if lib.hasPrefix "mycelium" name then name else "mycelium-${name}")
) mycelium.checks.${system}
// {
  # A build a machine names for its nodes says the commit it is named
  # at, its time and its name, where a take reads them, and its command
  # is byte for byte the one it was copied from, which every check
  # here ran; that one says neither, and a build named with no commit
  # says the time alone (nix/named-test.sh).
  mycelium-named-says-its-commit = pkgs.runCommandLocal "mycelium-named-says-its-commit" { } ''
    bash ${./nix/named-test.sh} ${mycelium.packages.${system}.default} \
      ${namedAt { inherit revision commit; }} ${namedAt { inherit revision; }} \
      ${toString revision} ${commit}
    touch $out
  '';
}
