# Says, on a Mac whose configuration imports it, the commit of core the
# Mac's system was built from, where a node reads it
# (mycelium/src/facts/built_from.rs): the commit in
# /etc/mycelium/system.json, and in /var/lib/mycelium-system/since the
# second this Mac first activated a system of that commit. A Mac said
# nothing, so every count of what a change reached left it out, and a
# landing read as reached on the laptop and not known on the Mac.
#
# It is nixos.nix's word for word where the two systems agree: the same
# file, the same command and the same refusals, handed the commit and
# its floor by the flake as that one is, and laying nothing where
# either is none. What differs is what runs the command. nix-darwin has
# no step a module names and orders: its activation, which runs at a
# switch alone, lays /etc and then runs the one step modules add to,
# where the command goes. And a Mac's unit is a launchd daemon, which
# runs the command as it is loaded: as the Mac starts, and at each
# switch that brings another commit, since its words name the commit.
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
  # The one command the activation and the daemon both run, by its
  # words.
  keep = [
    (lib.getExe since)
    commit
    "/var/lib/mycelium-system/since"
    (toString floor)
  ];
in
{
  config = lib.mkIf (whole && counted) {
    environment.etc."mycelium/system.json".text = builtins.toJSON { inherit commit; };

    # In the step nix-darwin runs once /etc is laid, so the moment is
    # written once the commit's file is the new one. A line that can't
    # be kept is said and fails no activation.
    system.activationScripts.postActivation.text = ''
      ${lib.concatStringsSep " " keep} ||
        echo "mycelium: when this system first met ${commit} couldn't be kept" >&2
    '';

    # The same command once more as it is loaded. An activation ends at
    # the first step that fails, which may be one before the command's,
    # and would leave the commit said with no moment until the next
    # switch, which most often brings another commit: this keeps the
    # moment at the Mac's next start instead. Where the activation kept
    # the line this leaves it as it is. It is run once and not kept
    # running, and what it says is kept where the Mac's other daemons'
    # words are.
    launchd.daemons.mycelium-system-since.serviceConfig = {
      Label = "org.jitsusama.mycelium-system-since";
      ProgramArguments = keep;
      RunAtLoad = true;
      StandardErrorPath = "/var/log/mycelium-system-since.log";
    };
  };
}
