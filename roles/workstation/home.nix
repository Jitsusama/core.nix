# A machine Joel writes code on: Neovim and coding agents, the broker that
# hands their sandboxes GitHub tokens an hour each, the one that makes
# their fenced commands' scopes, mycelium to carry their
# mesh to his other machines, the portal that opens any one of their cells
# in his terminal, the daemon that is the one address programs ask about
# its windows, the program that copies out the whole file a look from
# another machine names, the sweep that keeps what each ended session
# leaves, the hourly list of what every open hypha leaves open, where a
# folder is named for it, the to-do daemon that clears what the agents ask of him by itself,
# and the ErgoDox he plugs into each one.
{ homeModules }:
{
  imports = [
    homeModules.base
    homeModules.neovim
    homeModules.claude
    homeModules.opencode
    homeModules.pi
    homeModules.github-broker
    homeModules.jobs-broker
    homeModules.looks
    homeModules.gcloud-broker
    homeModules.model-relay
    homeModules.mycelium
    homeModules.necromass
    homeModules.open-quests
    homeModules.ostioles
    homeModules.portal
    homeModules.to-do
    homeModules.ergodox
  ];
}
