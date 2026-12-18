# The checks of the quests daemon, which checks.nix gathers with every
# other folder's; its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
  graphical,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  self,
  ...
}:
# It serves the shell, which runs only on Linux.
onLinux {
  # The daemon's tests run as it builds: every quest open and ended is a
  # row in Quests' order, open before ended by priority and rank, then
  # the newest, then A to Z with numbers as numbers; a row says its kind,
  # its priority or the day it ended, and the session holding it, running
  # before parked; an open one reads what its cell is for and where its
  # session says it stands, its side saying that it waits or is parked,
  # then how many parts it has and how many of those are held up, the
  # parts listed with those held up first, and who asked for it;
  # one open that no session works on comes last of those open, says so
  # with the day it last moved in place of its priority, and counts as
  # driving nothing; a quest in both lists is the open one; the
  # summary says how many are open and driving; a change tells a watch
  # only the rows that read differently; and a session said again makes
  # no row unless it moves who holds a quest or where its holder says it
  # stands, and then the rows of the quests whose holder moved and of
  # the quest each is a part of alone, as
  # an ask moved or a date come due makes only What Moved.
  the-launchers-hyphae-daemon-makes-its-rows = pkgs.callPackage ./package.nix { };
  # clippy finds nothing in the quests daemon, its tests included.
  the-launchers-hyphae-daemon-passes-clippy =
    passesClippy "the-launchers-hyphae-daemon-passes-clippy"
      (pkgs.callPackage ./package.nix { });
  # The daemon runs in each account of a machine in a realm, following
  # that realm's node, its socket systemd's, and a switch restarts it; a
  # machine in no realm, with no quests to show, runs none.
  the-launchers-hyphae-daemon-runs-in-each-account =
    let
      home = account (bareNixos [
        self.nixosModules.workstation
        self.nixosModules.graphical
        { home-manager.users.someone.jitsusama.mycelium.realm = "harbour"; }
      ]);
      service = home.systemd.user.services.quests;
      socket = home.systemd.user.sockets.quests;
      # Home Manager keeps a unit's ExecStart as a list of its lines.
      started = lib.concatStringsSep " " (lib.toList service.Service.ExecStart);
    in
    holds "the-launchers-hyphae-daemon-runs-in-each-account"
      "The quests daemon lacks its words, node or socket, outlives a switch, or runs with no realm."
      (
        lib.hasInfix "-words.json" started
        && lib.hasInfix "--node %t/mycelium/harbour.sock" started
        && lib.hasInfix "--socket %t/daemons/quests.sock" started
        && socket.Socket.ListenStream == "%t/daemons/quests.sock"
        && service.Unit.Requires == [ "quests.socket" ]
        && service.Unit.X-SwitchMethod == "restart"
        && !((account graphical).systemd.user.services ? quests)
      );
}
