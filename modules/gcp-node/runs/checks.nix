# The checks of what a made machine's node's runs leave, which
# checks.nix gathers with every other folder's; its opening comment
# says what each kind of check proves. That the node's unit runs the
# sweep at its stop is held with the unit (../checks.nix).
{
  onLinux,
  pkgs,
  ...
}:
let
  inherit (pkgs) lib;
in
onLinux {
  # The node's sweep at its stop, run as it ships over a control-group
  # tree of the check's own, ends each run scope in the node's slice and
  # no other, says a scope it can't end and carries on, looks for none
  # outside its account's manager, and ends 0 each time
  # (a-node-stop-ends-what-its-runs-left.sh).
  a-node-stop-ends-what-its-runs-left =
    pkgs.runCommandLocal "a-node-stop-ends-what-its-runs-left" { }
      ''
        ${lib.getExe pkgs.bash} ${./a-node-stop-ends-what-its-runs-left.sh} ${./end-run-scopes.sh}
        touch $out
      '';
}
