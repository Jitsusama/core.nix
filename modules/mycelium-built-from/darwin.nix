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
# either is none. What differs is when the command runs. nix-darwin
# runs a system's activation at a switch alone, with /etc laid before
# its last step, which is where the command goes; what it runs as a Mac
# starts lays /etc and no step of a module's. So no unit runs the
# command once more in a boot: a Mac first meets a commit by a switch,
# with its clock long set, and a boot of the same system finds the
# line kept.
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
in
{
  config = lib.mkIf (whole && counted) {
    environment.etc."mycelium/system.json".text = builtins.toJSON { inherit commit; };

    # After everything else the activation does, /etc among it, so the
    # moment is written once the commit's file is the new one. A line
    # that can't be kept is said and fails no activation.
    system.activationScripts.postActivation.text = lib.mkAfter ''
      ${lib.getExe since} ${commit} /var/lib/mycelium-system/since ${toString floor} ||
        echo "mycelium: when this system first met ${commit} couldn't be kept" >&2
    '';
  };
}
