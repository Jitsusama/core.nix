# nixpkgs' own Compute Engine image, as a module: what a machine a cloud
# provider makes is built as, and so what a check gives the machine it
# reads where it holds what is said of such an image, here and in the
# made machine's own module (modules/gcp-node/checks.nix).
{ modulesPath, ... }:
{
  imports = [ "${modulesPath}/virtualisation/google-compute-image.nix" ];
}
