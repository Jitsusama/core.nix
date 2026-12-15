# Says, on a NixOS machine whose configuration imports it, the commit
# of core the machine's system was built from, where a node reads it
# (mycelium/src/facts/built_from.rs): the commit in
# /etc/mycelium/system.json, and in /var/lib/mycelium-system/since the
# second this machine first activated a system of that commit.
#
# It is the system's commit and no more: the node and the tools an
# account runs may be builds of another core, and say so themselves.
# The commit is handed in by the flake (`self.rev`), so a core taken
# by a path, or from a tree with changes, hands none and the machine
# says nothing, as does a word that is no commit whole. The flake
# hands the second the commit was made too (`self.lastModified`), the
# floor no moment is kept below.
#
# No role or example imports it. A machine built in core's own checks
# would otherwise carry the commit under test and differ at every
# commit from the same machine at the commit before, so every check
# that builds one would read as changed by every change.
{
  commit,
  floor ? 0,
}:
{ lib, pkgs, ... }:
let
  # Forty of 0-9 and a-f, as git writes a commit and as the node takes
  # one; a tree with changes names itself otherwise, or not at all.
  whole = builtins.isString commit && builtins.match "[0-9a-f]{40}" commit != null;
  # A floor that is no count of seconds is none.
  made = if builtins.isInt floor && floor > 0 then floor else 0;
  since = import ./since.nix pkgs;
in
{
  config = lib.mkIf whole {
    environment.etc."mycelium/system.json".text = builtins.toJSON { inherit commit; };

    # After /etc, so the moment is written once the commit's file is
    # the new one: between the two a node meets the new commit with the
    # old commit's line, which it reads as no moment said. It runs as a
    # machine starts too, so a system first met by a boot keeps its
    # moment as one met by a switch does; a clock that boot hasn't set
    # yet reads before the floor, and the moment waits for the next
    # activation. A line that can't be kept is said and fails no
    # activation.
    system.activationScripts.mycelium-system-since = {
      deps = [ "etc" ];
      text = ''
        ${lib.getExe since} ${commit} /var/lib/mycelium-system/since ${toString made} ||
          echo "mycelium: when this system first met ${commit} couldn't be kept" >&2
      '';
    };
  };
}
