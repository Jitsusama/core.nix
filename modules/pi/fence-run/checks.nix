# The checks of pi-fence, the store's launcher for one command in pi's own
# fence (package.nix). None here lays a fence: a build can't, so the
# furthest these go is the refusal. That the store's pi-fence lays one
# and a run stays in it is vm-a-fenced-run-stays-fenced's to show, in a
# machine (tests/vm/admin/fenced-runs.nix).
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
  # yaml its lock locks, in either layout pnpm writes its hash in and
  # with no package the folder held, and refuses a version the lock
  # holds only for another package or in the document for pnpm itself,
  # and the yaml's own by a hash the lock doesn't give it, laying
  # nothing and saying what the lock holds and where the version is
  # named, so the lock and the yaml laid can't part unseen.
  pi-fence-build-holds-yaml-to-the-lock =
    pkgs.runCommandLocal "pi-fence-build-holds-yaml-to-the-lock" { }
      ''
        ${pkgs.lib.getExe pkgs.bash} ${./holds-yaml-to-the-lock.sh} \
          ${./harness.sh} ${program.yaml} ${program.yamlVersion} ${program.yamlIntegrity}
        touch $out
      '';

  # The copy of the harness the store's programs are laid from holds, at
  # its top, what harness.nix names and nothing else, so a copy widened
  # back to the whole folder is seen. It judges the top alone. The same
  # copy with a folder more at its top is refused, saying the folder and
  # where the copy is named, so the judging is seen to refuse.
  pi-fence-copy-holds-what-loads = pkgs.runCommandLocal "pi-fence-copy-holds-what-loads" { } ''
    judge() {
      ${pkgs.lib.getExe pkgs.bash} ${./copy-holds-what-loads.sh} "$1"
    }
    judge ${program.source}
    cp -r ${program.source} widened
    chmod u+w widened
    mkdir widened/tideline
    status=0
    judge widened 2> said || status=$?
    held="data lib package.json pnpm-lock.yaml scripts tideline"
    if [ "$status" -ne 1 ] ||
      ! grep -qF "the copy holds at its top: $held" said ||
      ! grep -qF "modules/pi/fence-run/harness.nix" said; then
      echo "a copy with a folder more at its top ended $status, saying:" >&2
      cat said >&2
      exit 1
    fi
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
