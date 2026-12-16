# A workstation in a realm of its own, written the way a machine repository
# writes one: it reaches core.nix only through its outputs, and adds to the
# workstation the three things a machine says for itself before agents can
# work on it. The realm, since a node runs only where one is named. The pi
# its sessions start as, since core offers one and installs none. And the
# agents daemon, which the graphical role brings and a machine with no
# desktop names alone. The harness needs no word: pi's packages take it from
# this repository's harness folder unless a machine says otherwise.
#
# It is the machine's own module and not a whole system, unlike the examples
# beside it, because it is booted and not only evaluated: the VM test that
# holds it (tests/vm/admin/core-alone.nix) adds what a VM needs and shows
# that the node answers, a sprout begins a session of the harness that says
# its address, the agents daemon lists it from the node and the portal opens
# it. Nothing here is a machine repository's own, so what it shows holds
# wherever core is all a machine has.
{ core }:
{ pkgs, ... }:
{
  imports = [ core.nixosModules.workstation ];

  networking.hostName = "alone";
  users.users.joel.isNormalUser = true;

  home-manager.users.joel = {
    imports = [ core.homeModules.agents ];
    home.stateVersion = "26.05";
    jitsusama.identity.email = "joel@example.com";

    # The realm this machine's node carries. Its sessions start as `pi`
    # (modules/pi/agents.nix), which is the pi below.
    jitsusama.mycelium.realm = "personal";
    home.packages = [ (core.lib.windowedPi pkgs) ];
  };

  system.stateVersion = "26.05";
}
