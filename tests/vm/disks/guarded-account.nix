# What both disk guard tests' machines share: the machine's guard, and
# an account, joel, with home-manager's guard, whose home lies on the
# disk each test mounts over /home.
{ self }:
{
  imports = [
    self.nixosModules.home-manager
    self.nixosModules.disk-guard
  ];

  users.users.joel = {
    isNormalUser = true;
    uid = 1000;
  };
  # Activation makes the home before the disk mounts over /home, so it's
  # made again on the disk, ahead of home-manager.
  systemd.tmpfiles.rules = [ "d /home/joel 0700 joel users -" ];
  home-manager.users.joel = {
    imports = [ self.homeModules.disk-guard ];
    home.stateVersion = "26.05";
  };
}
