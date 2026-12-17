# The checks of try-lines, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
  holds,
  lib,
  onLinux,
  pkgs,
  self,
  ...
}:
onLinux {
  # try-lines passes lines that press keys the launcher and niri bind, and
  # refuses an arrow, an unbound key, a key standing behind his vi key and
  # an unbound sequence, read from stand-ins written the ways the real files
  # may be and from the launcher's table and niri's binds as they stand
  # here, and judges no line from files it can't read, nor when asked
  # without both (tests/try-lines-press-only-bound-keys.sh). So a table or
  # a list of binds rewritten in a way it can't read fails here, in the
  # change that rewrites it, and not on the machine that next says a line.
  try-lines-press-only-bound-keys = pkgs.runCommandLocal "try-lines-press-only-bound-keys" { } ''
    ${lib.getExe pkgs.bash} ${./tests/try-lines-press-only-bound-keys.sh} \
      ${lib.getExe (pkgs.callPackage ./try-lines.nix { })} \
      ${./tests} \
      ${../quickshell/QueryKeys.js} \
      ${../niri/binds.nix}
    touch $out
  '';

  # An account that imports the module has the command on its path, and
  # one that doesn't has none: no role imports it, so nothing else
  # evaluates the module or would say it stopped installing the command.
  an-account-with-try-lines-has-the-command =
    let
      named = machine: map lib.getName (account machine).home.packages;
      has = machine: lib.elem "try-lines" (named machine);
      module.home-manager.users.someone.imports = [ self.homeModules.try-lines ];
    in
    holds "an-account-with-try-lines-has-the-command"
      "An account importing homeModules.try-lines lacks the command, or one without it has it."
      (has (bareNixos [ module ]) && !has (bareNixos [ ]));
}
