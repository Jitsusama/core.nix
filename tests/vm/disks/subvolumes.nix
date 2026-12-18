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
# nothing a minute three times running starts the move no more; and one a
# writer rewrites four times a second, by a timer, stays while that writer
# isn't named to its move and moves once it is, the writer's starts held
# behind the move; one whose writer is mid-run moves once that run ends;
# and one whose writer stands with no process moves, while one with a
# process left in such a writer's group stays. Each turns on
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
        ticked.before = [ "ticker.service" ];
        unticked = { };
        passed.before = [ "passer.service" ];
        stood.before = [ "stander.service" ];
        # Two, the one with a process first, so a real manager's answer for
        # several units is read a unit at a time: read as one, only the
        # last would count, and the folder would move.
        strayed.before = [
          "strayer.service"
          "stander.service"
        ];
      };
      # Stands in for a reader's rounds, which say how the reader stands by
      # writing a record in the node's state through a name beside it, and
      # hold nothing open between two: a timer starts it four times a
      # second, in a folder whose move names it and in one whose move
      # doesn't (subvolumes-ticker.sh). The copy of the one that doesn't
      # starts it too, again and again for as long as that copy is there,
      # so a write lands in that folder as it's copied however fast the
      # disk is, and no tick has to fall inside the copy. The test starts
      # the timer and the path unit. systemd refuses a unit's sixth start
      # in ten seconds, so the count is lifted, as a reader's is, and a
      # path unit's two hundredth in two seconds, so that is lifted too.
      systemd.user.paths.ticker.Path = {
        PathExists = "%h/unticked.subvolume-new";
        TriggerLimitIntervalSec = 0;
      };
      systemd.user.timers.ticker.Timer = {
        OnActiveSec = "250ms";
        OnUnitInactiveSec = "250ms";
        AccuracySec = "1ms";
      };
      systemd.user.services.ticker = {
        Unit.StartLimitIntervalSec = 0;
        Service = {
          Type = "oneshot";
          ExecStart = "${pkgs.bash}/bin/bash ${./subvolumes-ticker.sh}";
          Environment = "PATH=${pkgs.coreutils}/bin";
        };
      };
      # Stands in for a round under way as its folder's move starts, which
      # ends by itself: once the test, having seen the move wait for it,
      # lays the file it looks for, so their order decides and no count of
      # seconds does.
      systemd.user.services.passer.Service = {
        Type = "oneshot";
        ExecStart = pkgs.writeShellScript "passer" ''
          until [ -e ~/passer-ends ]; do
            ${pkgs.coreutils}/bin/sleep 0.1
          done
        '';
      };
      # Stands in for the unit that says a reader off as it stops: active
      # once its one command has exited, with no process to write.
      systemd.user.services.stander.Service = {
        Type = "oneshot";
        RemainAfterExit = true;
        ExecStart = "${pkgs.coreutils}/bin/true";
      };
      # The same, but its command left a process behind in the unit's
      # group, which may write for as long as it lives.
      systemd.user.services.strayer.Service = {
        Type = "oneshot";
        RemainAfterExit = true;
        ExecStart = pkgs.writeShellScript "strayer" ''
          ${pkgs.coreutils}/bin/sleep infinity &
        '';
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
