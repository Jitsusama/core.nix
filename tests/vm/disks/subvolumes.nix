# Boots a machine whose /home is Btrfs, as a workstation's is, and checks an
# account's folders are moved into subvolumes of their own as its manager
# starts: one moves, its files all there and the folder as it was kept;
# one a process holds open stays, and one it only maps; one whose writer
# runs, holding nothing open, stays, as at a switch; one a program opens as
# it's copied stays whole; each a process held moves once that process
# quits; and one that can't be copied is left whole, its unit failing,
# with the writer it comes before started all the same; and a copy kept
# for what was written in it as it moved keeps the folder until it's dealt
# with, while a mark that kept nothing is cleared; and a waiter that held
# nothing a minute three times running starts the move no more; and a folder
# kept past three days goes by the day's timer alone. Each turns on
# Btrfs's own answers, a subvolume's root, a reflink across subvolumes and
# an account removing one it emptied, so only a machine with Btrfs shows
# them. The test is subvolumes-vm-test.py, which
# pytest runs inside the driver (tests/lib/vm_pytest.py).
{ self, pkgs }:
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "subvolumes";

  nodes.machine = {
    imports = [ self.nixosModules.home-manager ];
    users.users.joel = {
      isNormalUser = true;
      uid = 1000;
    };
    # Activation makes the home before the disk mounts over /home, so it's
    # made again on the disk, ahead of home-manager.
    systemd.tmpfiles.rules = [ "d /home/joel 0700 joel users -" ];
    home-manager.users.joel = {
      imports = [ self.homeModules.subvolumes ];
      home.stateVersion = "26.05";
      jitsusama.subvolumes.folders = {
        moved.seconds = 30;
        held = { };
        mapped = { };
        unreadable.before = [ "writer.service" ];
        missing = { };
        busy.before = [ "busy.service" ];
        quitting = { };
        raced.seconds = 30;
      };
      # Stands in for Joel opening Slack as its folder is copied: the copy
      # being made starts it, once, and as Slack does it writes in the
      # folder as it opens, then holds a file there open.
      systemd.user.paths.racer = {
        Path.PathExists = "%h/raced.subvolume-new";
        Install.WantedBy = [ "default.target" ];
      };
      systemd.user.services.racer = {
        Unit.ConditionPathExists = "!%h/raced-once";
        Service.ExecStart = pkgs.writeShellScript "racer" ''
          touch ~/raced-once
          echo opened >> ~/raced/f2
          exec 3< ~/raced/f1
          exec ${pkgs.coreutils}/bin/sleep infinity
        '';
      };
      # Stands in for a program that writes in its folder, as the node
      # does in its state, started by the account's manager.
      systemd.user.services.writer = {
        Service.ExecStart = "${pkgs.coreutils}/bin/sleep infinity";
        Install.WantedBy = [ "default.target" ];
      };
      # Stands in for a writer running between writes, as a switch finds
      # the node, with nothing in its folder open.
      systemd.user.services.busy = {
        Service.ExecStart = "${pkgs.coreutils}/bin/sleep infinity";
        Install.WantedBy = [ "default.target" ];
      };
    };
    virtualisation.emptyDiskImages = [ 1024 ];
    virtualisation.fileSystems."/home" = {
      device = "/dev/vdb";
      fsType = "btrfs";
      autoFormat = true;
    };
  };

  tests = ./subvolumes-vm-test.py;
}
