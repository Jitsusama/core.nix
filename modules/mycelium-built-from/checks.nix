# The checks of the module that says which commit of core a machine's
# system was built from, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
# The first reads machines' evaluations and runs nothing; the second
# runs the one command the module's step runs. Neither boots a
# machine: that the step runs as a machine starts, after /etc is laid
# and with /var/lib there, is read on the first machine that takes it.
{
  bareNixos,
  holds,
  lib,
  onLinux,
  pkgs,
  self,
  workstation,
  ...
}:
let
  # A commit as git writes one, made up, and a machine handed it as
  # the module is handed core's own.
  one = "0123456789abcdef0123456789abcdef01234567";
  handed = commit: bareNixos [ (import ./nixos.nix { inherit commit; }) ];
  whole = handed one;
  # What the node reads the commit from and what keeps the moment.
  file = "mycelium/system.json";
  says = machine: machine.config.environment.etc ? ${file};
  keeps = machine: machine.config.system.activationScripts ? mycelium-system-since;
  silent = machine: !says machine && !keeps machine;
  step = whole.config.system.activationScripts.mycelium-system-since;
  since = import ./since.nix pkgs;
  # Words as text alone: a search is refused words that name a build.
  plain = builtins.unsafeDiscardStringContext;
in
onLinux {
  # A machine whose configuration imports the module, handed a commit
  # whole, says that commit and no more in the file a node reads it
  # from, and keeps the moment by a step that waits for /etc, is handed
  # the same commit and the file the node reads, and can't fail the
  # activation. Handed none, as a core taken by a path is, or anything
  # that isn't forty of 0-9 and a-f, as a dirty tree's word, it lays
  # neither. No role imports it, so core's own test machines, the
  # workstation among them, say no commit and build alike at every
  # commit. Core gives the module under the name machines import.
  mycelium-a-system-says-the-commit-it-was-built-from =
    holds "mycelium-a-system-says-the-commit-it-was-built-from"
      (
        "A NixOS machine handed a whole commit doesn't say it alone in /etc/mycelium/system.json "
        + "and keep when it first met it by a step after /etc that can't fail; or one handed none, "
        + "a short one, one in capitals or one with more after it lays something; or the "
        + "workstation lays either; or core gives no module named mycelium-built-from."
      )
      (
        says whole
        && keeps whole
        && builtins.fromJSON whole.config.environment.etc.${file}.text == { commit = one; }
        && step.deps == [ "etc" ]
        && lib.hasInfix (plain "${lib.getExe since} ${one} /var/lib/mycelium-system/since ||") (
          plain step.text
        )
        && lib.all (commit: silent (handed commit)) [
          null
          (lib.substring 0 39 one)
          (lib.toUpper one)
          "${one}-dirty"
          "${one}0"
        ]
        && silent workstation
        && self.nixosModules ? mycelium-built-from
      );

  # The command the step runs writes one whole line the first time it
  # meets a commit, leaves that line and its file alone at every later
  # run of the same commit, writes another commit's by a rename that
  # leaves the old line whole for whoever holds it, writes a line that
  # isn't whole again, leaves nothing beside the line, and fails where
  # its folder can't be made.
  mycelium-a-system-keeps-when-it-first-met-its-commit =
    pkgs.runCommandLocal "mycelium-a-system-keeps-when-it-first-met-its-commit" { }
      ''
        bash ${./since-test.sh} ${lib.getExe since}
        touch $out
      '';
}
