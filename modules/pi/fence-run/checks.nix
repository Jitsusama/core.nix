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
  # The build of the harness's programs lays a made-up harness with the
  # yaml its lock locks, and refuses a version the lock holds only for
  # another package, and the yaml's own by a hash the lock doesn't give
  # it, laying nothing and saying where the version is named, so the
  # lock and the yaml laid can't part unseen.
  pi-fence-build-holds-yaml-to-the-lock =
    pkgs.runCommandLocal "pi-fence-build-holds-yaml-to-the-lock" { }
      ''
        ${pkgs.lib.getExe pkgs.bash} ${./holds-yaml-to-the-lock.sh} \
          ${./harness.sh} ${program.yaml} ${program.yamlVersion} ${program.yamlIntegrity}
        touch $out
      '';

  # The copy of the harness the store's programs are laid from holds what
  # they can load and nothing else at its top, so it moves only with a
  # file they could read.
  pi-fence-copy-holds-what-loads = pkgs.runCommandLocal "pi-fence-copy-holds-what-loads" { } ''
    ${pkgs.lib.getExe pkgs.bash} ${./copy-holds-what-loads.sh} ${program.source}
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
