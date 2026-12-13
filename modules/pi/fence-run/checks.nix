# The checks of pi-fence, the store's launcher for one command in pi's own
# fence (package.nix).
{
  onLinux,
  pkgs,
  ...
}:
let
  program = pkgs.callPackage ./harness.nix { };
in
onLinux {
  # The build of the harness's programs refuses a yaml of a version the
  # harness's lock doesn't lock, laying nothing, and says where the
  # version is named, so the lock and the yaml laid can't part unseen.
  pi-fence-build-holds-yaml-to-the-lock =
    pkgs.runCommandLocal "pi-fence-build-holds-yaml-to-the-lock" { }
      ''
        ${pkgs.lib.getExe pkgs.bash} ${./holds-yaml-to-the-lock.sh} \
          ${./harness.sh} ${program.source} ${program.yaml}
        touch $out
      '';

  # pi-fence's census, as core builds pi-fence, loads and judges a
  # machine, counting none of its sessions there.
  pi-fence-census-loads = pkgs.runCommandLocal "pi-fence-census-loads" { } ''
    ${pkgs.lib.getExe pkgs.bash} ${./census-loads.sh} \
      ${pkgs.lib.getExe (pkgs.callPackage ./package.nix { })}
    touch $out
  '';

  # pi-fence reads how it was asked, and where it can't lay the fence, as in
  # a build with neither bubblewrap nor landrun, it refuses and says why
  # rather than running the command unfenced, in either kind.
  pi-fence-never-runs-unfenced = pkgs.runCommandLocal "pi-fence-never-runs-unfenced" { } ''
    ${pkgs.lib.getExe pkgs.bash} ${./never-runs-unfenced.sh} \
      ${pkgs.lib.getExe (pkgs.callPackage ./package.nix { })}
    touch $out
  '';
}
