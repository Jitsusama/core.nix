# The checks of try-lines, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
  holds,
  onLinux,
  pkgs,
  self,
  ...
}:
let
  inherit (pkgs) lib;
in
onLinux {
  # try-lines passes lines that press keys the launcher and niri bind, and
  # refuses an arrow, an unbound key, a key standing behind his vi key and
  # an unbound sequence, read from stand-ins written the ways the real files
  # may be and from the launcher's table and niri's binds as they stand
  # here, and judges no line from files it can't read, nor when asked
  # without both (tests/what-a-landing-says-to-press-is-bound.sh). So a table or
  # a list of binds rewritten in a way it can't read fails here, in the
  # change that rewrites it, and not on the machine that next says a line.
  what-a-landing-says-to-press-is-bound =
    pkgs.runCommandLocal "what-a-landing-says-to-press-is-bound" { }
      ''
        ${lib.getExe pkgs.bash} ${./tests/what-a-landing-says-to-press-is-bound.sh} \
          ${lib.getExe (pkgs.callPackage ./try-lines.nix { })} \
          ${./tests} \
          ${../quickshell/QueryKeys.js} \
          ${../niri/binds.nix}
        touch $out
      '';

  # An account that imports the module has the command on its path, and
  # one that doesn't has none: no role imports it, so nothing else
  # would say it stopped installing the command. The check is named for
  # what the command does, since the glossary keeps the word in its own
  # name for another thing.
  an-account-checking-what-to-try-has-the-command =
    let
      named = machine: map lib.getName (account machine).home.packages;
      has = machine: lib.elem "try-lines" (named machine);
      module.home-manager.users.someone.imports = [ self.homeModules.try-lines ];
    in
    holds "an-account-checking-what-to-try-has-the-command"
      "An account importing homeModules.try-lines lacks the command, or one without it has it."
      (has (bareNixos [ module ]) && !has (bareNixos [ ]));
}
