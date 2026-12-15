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
# floor no moment is kept below. A floor that is no count of seconds
# above nought says nothing either: a moment with no floor under it
# could be one an unset clock read, kept for as long as the commit runs.
#
# No role or example imports it. A machine built in core's own checks
# would otherwise carry the commit under test and differ at every
# commit from the same machine at the commit before, so every check
# that builds one would read as changed by every change.
{
  commit,
  floor,
}:
{ lib, pkgs, ... }:
let
  # Forty of 0-9 and a-f, as git writes a commit and as the node takes
  # one; a tree with changes names itself otherwise, or not at all.
  whole = builtins.isString commit && builtins.match "[0-9a-f]{40}" commit != null;
  counted = builtins.isInt floor && floor > 0;
  since = import ./since.nix pkgs;
  # The one command the activation and the unit both run.
  keep = "${lib.getExe since} ${commit} /var/lib/mycelium-system/since ${toString floor}";
in
{
  config = lib.mkIf (whole && counted) {
    environment.etc."mycelium/system.json".text = builtins.toJSON { inherit commit; };

    # After /etc, so the moment is written once the commit's file is
    # the new one: between the two a node meets the new commit with the
    # old commit's line, which it reads as no moment said. It runs as a
    # machine starts too, so a system first met by a boot keeps its
    # moment as one met by a switch does; a clock that boot hasn't set
    # yet reads before the floor, and the moment waits for the unit
    # below. A line that can't be kept is said and fails no activation.
    system.activationScripts.mycelium-system-since = {
      deps = [ "etc" ];
      text = ''
        ${keep} ||
          echo "mycelium: when this system first met ${commit} couldn't be kept" >&2
      '';
    };

    # The same command once more in each boot, after the clock is set:
    # a boot's activation runs before anything has set the clock, and a
    # commit first met by such a boot would otherwise have no moment
    # until the next switch, which most often brings another commit.
    # Where the activation kept the line this leaves it as it is. A run
    # that fails is a failed unit, which a person reads after the boot
    # where the activation's own words have scrolled away. A switch has
    # its activation and a set clock, so it doesn't start the unit
    # again, and a unit that fails can fail no switch.
    systemd.services.mycelium-system-since = {
      description = "Keep when this system first met its commit, once the clock is set";
      wantedBy = [ "multi-user.target" ];
      wants = [ "time-sync.target" ];
      after = [ "time-sync.target" ];
      restartIfChanged = false;
      serviceConfig = {
        Type = "oneshot";
        ExecStart = keep;
      };
    };
  };
}
