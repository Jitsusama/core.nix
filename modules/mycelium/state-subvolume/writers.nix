# Names services that write in the nodes' state folder to that folder's
# move into a subvolume of its own (default.nix), for whichever
# module runs them: the nodes' own beside it, and each daemon elsewhere
# that says a receptor, since `mycelium receptors say` writes the
# receptor's record in that folder itself, node or no node
# (../../../mycelium/src/receptor.rs). A move goes only while no writer runs
# and none can start, and one it isn't told of rewrites a file as the
# folder is copied, which leaves the folder where it is: on 18 December
# the readers' rounds, then unnamed, had kept one machine's from moving
# for eight days. So a module whose unit is given the mycelium program
# to write with imports this beside the unit, with the same condition.
#
# A service is named, never the timer or path unit that starts it
# (../../subvolumes/home.nix says why).
{
  # Whether the units are given mycelium to write with on this machine.
  when,
  # The services, each by its unit's whole name.
  writers,
}:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  # Every realm's node keeps its state under this one folder, named as a
  # path from the home, which is how a folder is given its own subvolume.
  stateFolder = lib.removePrefix "${config.home.homeDirectory}/" "${config.xdg.stateHome}/mycelium";
in
{
  imports = [ ../../subvolumes/home.nix ];

  config.jitsusama.subvolumes.folders = lib.mkIf (pkgs.stdenv.hostPlatform.isLinux && when) {
    ${stateFolder}.before = writers;
  };
}
