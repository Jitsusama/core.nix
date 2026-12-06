# The checks of update-to-main, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves. Its VM
# test is checks.nix's vm-updates-itself-to-signed-main.
{
  bareDarwin,
  bareNixos,
  holds,
  lib,
  passesClippy,
  pkgs,
  self,
  ...
}:
let
  settings = {
    jitsusama.update-to-main = {
      repository = "https://example.com/machines";
      output = "system";
      askers = [ "someone" ];
    };
  };
  nixos =
    (bareNixos [
      self.nixosModules.update-to-main
      settings
    ]).config;
  darwin =
    (bareDarwin [
      self.darwinModules.update-to-main
      settings
    ]).config;
  service = nixos.systemd.services.update-to-main;
  daemon = darwin.launchd.daemons.update-to-main.serviceConfig;
  followed =
    (bareDarwin [
      self.darwinModules.update-to-main
      settings
      { jitsusama.update-to-main.follower = "someone"; }
    ]).config;
  follows = followed.launchd.user.agents.update-to-main-follows.serviceConfig;
  followsOnNixos =
    (bareNixos [
      self.nixosModules.update-to-main
      settings
      { jitsusama.update-to-main.follower = "someone"; }
    ]).config.systemd.user.services.update-to-main-follows.serviceConfig;
  refusesOnAMac =
    why: lib.filter (refusal: refusal.why == why) followed.jitsusama.update-to-main.refuseWhile;
  # A NixOS machine whose switches go with someone there when they
  # restart nothing it spares.
  whileHere =
    (bareNixos [
      self.nixosModules.update-to-main
      settings
      {
        jitsusama.update-to-main.switchesWhileHere = {
          enable = true;
          spares = [ "niri.service" ];
        };
      }
    ]).config.jitsusama.update-to-main.refuseWhile;
  # The same, going once the person is away by the shell's mark, with a
  # cap past the hour.
  awayHere =
    (bareNixos [
      self.nixosModules.update-to-main
      settings
      {
        jitsusama.update-to-main.switchesWhileHere = {
          enable = true;
          spares = [ "niri.service" ];
          away = {
            mark = "quickshell-away";
            says = "away";
            seconds = 600;
          };
          waitsAtMost = 3 * 60 * 60;
        };
      }
    ]).config.jitsusama.update-to-main.refuseWhile;
  someoneHere = lib.findFirst (refusal: refusal.why == "someone is at the machine") null;
  # What a Mac's daemon reads of each, from the config it serves by.
  servesOnAMac =
    why:
    lib.filter (busy: busy.why == why)
      (builtins.fromJSON (
        builtins.unsafeDiscardStringContext followed.jitsusama.update-to-main.configFile.text
      )).refuse_while;
in
{
  # update-to-main's tests run as it builds: a signed main is built and
  # switched to, main where it was builds nothing, a hosted main whose
  # folder is where it was is neither fetched nor built, an unsigned main, one
  # signed by a key not given and a rewritten one are refused, a failed
  # build leaves the machine as it was, a failed switch and a machine not
  # whole after it go back, a new kernel's userland runs at once and goes
  # back if it isn't whole while the kernel waits for the next boot, a low
  # battery starts nothing, asks during an update join it, anything but the
  # one ask is refused, the socket is only its group's to write, a switch
  # that would restart a held daemon or change a held kernel waits for an
  # asker's grant, and the
  # follower asks when a head moves, soon again after a busy refusal, not
  # again at heads that failed, and never past a held daemon's refusal.
  update-to-main-updates-to-signed-main = pkgs.callPackage ./package.nix { };
  # clippy finds nothing in update-to-main, its tests included.
  update-to-main-passes-clippy = passesClippy "update-to-main-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
  # A switch restarts what changed, and update-to-main is what's switching,
  # so neither system may restart it mid-switch: NixOS never restarts its
  # service, and the Mac's daemon names no store path, so activate reloads
  # it only when its definition itself changes, and the switch outlives it
  # then, since it writes to a file rather than to the daemon. Both start it
  # from the running system's path, the Mac's once that path holds it, and
  # its askers are its group's members. The commands it refuses while are
  # read too, each word a string: on 8 November one given as a derivation
  # broke every NixOS machine following main, and nothing here read them.
  # Neither config names the running system's path, which a binary from
  # before it would refuse, and a reloaded Mac daemon runs that binary.
  update-to-main-outlives-its-switch =
    holds "update-to-main-outlives-its-switch"
      "A switch could restart update-to-main while it switches, the Mac's daemon doesn't wait for its program, its askers aren't its group's, a command it refuses while isn't strings, or its config names a field an older update-to-main refuses."
      (
        !(nixos.jitsusama.update-to-main.system ? current)
        && !(darwin.jitsusama.update-to-main.system ? current)
        && !service.restartIfChanged
        && !service.stopIfChanged
        && lib.hasPrefix "/run/current-system/sw/bin/update-to-main " service.serviceConfig.ExecStart
        && !(lib.hasInfix "/nix/store" (builtins.toJSON daemon))
        &&
          lib.take 2 daemon.ProgramArguments == [
            "/bin/sh"
            "-c"
          ]
        && lib.hasPrefix "until [ -x /run/current-system/sw/bin/update-to-main ]; do sleep 1; done; exec /run/current-system/sw/bin/update-to-main serve " (
          lib.last daemon.ProgramArguments
        )
        && nixos.users.groups.update-ask.members == [ "someone" ]
        && darwin.users.groups.update-ask.members == [ "someone" ]
        && lib.all (refusal: lib.all builtins.isString refusal.command) (
          nixos.jitsusama.update-to-main.refuseWhile ++ darwin.jitsusama.update-to-main.refuseWhile
        )
        && lib.any (
          refusal:
          refusal.followerWaits
          && refusal.why == "someone is at the machine"
          && refusal.followerWaitsAtMost == 45 * 60
        ) nixos.jitsusama.update-to-main.refuseWhile
      );
  # When a NixOS machine can't update, its follower tells its person on
  # their desktop, with why as the notice's body, rather than only its
  # journal.
  update-to-main-tells-on-nixos =
    holds "update-to-main-tells-on-nixos"
      "A NixOS machine's follower would tell nobody but its journal when the machine can't update."
      (
        let
          tells = nixos.jitsusama.update-to-main.followerTells;
        in
        tells != null
        && lib.hasSuffix "/bin/notify-send" (lib.head tells)
        && lib.last tells == "This machine isn't updating itself"
        # So a why opening with a dash, which follows, isn't an option.
        && lib.elemAt tells (lib.length tells - 2) == "--"
      );
  # On NixOS root's git is update-to-main's own bin/git, roots-git.nix,
  # rather than git as it is; update-to-main-runs-roots-git-in-a-scope says
  # what that does, and the VM test runs every root git of an update
  # through it.
  update-to-main-caps-roots-git =
    holds "update-to-main-caps-roots-git"
      "A NixOS machine's update-to-main names a root's git other than roots-git.nix's, so its reads of a big repository aren't capped."
      (
        let
          served = builtins.fromJSON (
            builtins.unsafeDiscardStringContext nixos.jitsusama.update-to-main.configFile.text
          );
        in
        builtins.match "/nix/store/[a-z0-9]{32}-update-to-main-git/bin/git" served.tools.git != null
      );
  # Root's git asks systemd-run for a scope capped at 4G high, 8G at most
  # and 1G of swap, and runs git once inside it, its words, output and
  # answer passed on; a scope not made runs git uncapped rather than
  # answering systemd-run's 1 for it; anyone but root runs git as it is
  # (roots-git-test.sh).
  update-to-main-runs-roots-git-in-a-scope =
    pkgs.runCommandLocal "update-to-main-runs-roots-git-in-a-scope" { }
      ''
        $BASH ${./roots-git-test.sh} ${./roots-git.sh}
        touch $out
      '';
  # A NixOS follower runs in its person's background.slice, so its looks and
  # a build elsewhere's copies yield to their programs in app.slice.
  update-to-main-follows-in-the-background =
    holds "update-to-main-follows-in-the-background"
      "A NixOS follower would run outside background.slice, its looks and copies weighed with its person's programs."
      ((followsOnNixos.Slice or null) == "background.slice");
  # A Mac's follower is its primary user's launchd agent, started again
  # whenever follow ends, as it does when it can't start a newer one, and
  # naming no store path, so a switch never reloads it under its own ask.
  # Every Mac refuses an update during a call, and refuses the ask alone,
  # for two hours at most, while mac-room.sh says it's short of memory,
  # with the floor 35% and its record in the daemon's state, its refusal
  # ending with the readings it judged, as the config it serves by says,
  # and a call's never ending with the call check's cautions; and the
  # follower's switch waits while someone is at the Mac, for 45 minutes at
  # most. When the Mac can't update, the follower tells its person.
  update-to-main-follows-on-a-mac =
    holds "update-to-main-follows-on-a-mac"
      "A Mac's follower wouldn't start again after follow ends, names a store path a switch would reload it for, tells nobody when the Mac can't update, or a Mac would switch during a call or under someone at it, or build while short of memory, or let that hold its own switch or every update for good, or a refusal would lose the Mac's readings or carry the call check's cautions."
      (
        follows.Label == "org.jitsusama.update-to-main-follows"
        && follows.RunAtLoad
        && !follows.KeepAlive.SuccessfulExit
        && !(lib.hasInfix "/nix/store" (builtins.toJSON follows.ProgramArguments))
        && lib.hasSuffix "/run/current-system/sw/bin/update-to-main follow; exit 75" (
          lib.last follows.ProgramArguments
        )
        && !(darwin.launchd.user.agents ? update-to-main-follows)
        && followed.jitsusama.update-to-main.followerTells != null
        && lib.all (refusal: !refusal.followerWaits) (refusesOnAMac "a call is on")
        && lib.all (refusal: !refusal.saysWhy) (refusesOnAMac "a call is on")
        && refusesOnAMac "a call is on" != [ ]
        && servesOnAMac "a call is on" != [ ]
        && lib.all (busy: busy.says == "beside") (servesOnAMac "a call is on")
        && servesOnAMac "the Mac is short of memory" != [ ]
        && lib.all (busy: busy.says == "why") (servesOnAMac "the Mac is short of memory")
        && lib.any (
          refusal:
          !refusal.followerWaits
          && refusal.refusesTheAskAlone
          && refusal.refusesAtMost == 2 * 60 * 60
          && refusal.saysWhy
          && lib.hasSuffix "/bin/bash" (lib.head refusal.command)
          && lib.hasSuffix "mac-room.sh" (builtins.elemAt refusal.command 1)
          &&
            lib.drop 2 refusal.command == [
              "/usr/sbin/sysctl"
              "/usr/bin/vm_stat"
              "${followed.jitsusama.update-to-main.system.state}/mac-room"
              "35"
            ]
        ) (refusesOnAMac "the Mac is short of memory")
        && lib.any (refusal: refusal.followerWaits && refusal.followerWaitsAtMost == 45 * 60) (
          refusesOnAMac "someone is at the machine"
        )
      );
  # A Mac has room for its update only from two readings a minute apart,
  # both at the floor or over it with nothing swapped out between, and
  # can't tell, never room, from what it can't read or keep
  # (mac-room-test.sh).
  update-to-main-waits-for-a-macs-memory =
    pkgs.runCommandLocal "update-to-main-waits-for-a-macs-memory" { }
      ''
        $BASH ${./mac-room-test.sh} ${./mac-room.sh}
        touch $out
      '';
  # Someone at the machine holds a switch the follower asked for only
  # while what it would stop or restart, read whole beforehand in the
  # system's half and each account's, names a unit spared by name or
  # slice, or one of its own checks says wait; everything it can't read
  # whole waits; nobody there, by swayidle's mark and the shell's lock, it
  # reads nothing; a kept unit that hands itself over counts as
  # restarted; a list is kept a minute and said to the journal once;
  # with away set, one naming what it spares goes once each unlocked
  # session's account has said it is away by its mark for away's seconds,
  # with no swayidle mark beside it, and anything else waits
  # (while-here-test.sh). The script a machine runs is the one tested
  # with its path filled in, and the settings it's given hold the keys
  # it reads, away's among them, as Nix writes them.
  update-to-main-reads-what-a-switch-stops =
    let
      inherit (someoneHere whileHere) command;
      script = builtins.elemAt command 1;
      given = builtins.elemAt command 2;
      givenAway = builtins.elemAt (someoneHere awayHere).command 2;
    in
    pkgs.runCommandLocal "update-to-main-reads-what-a-switch-stops"
      {
        nativeBuildInputs = [
          pkgs.jq
          pkgs.util-linux
        ];
      }
      ''
        $BASH ${./while-here-given.sh} ${./while-here-test.sh} ${./while-here.sh} ${./someone-is-here.sh} ${script} ${given} ${givenAway}
        touch $out
      '';
  # With switchesWhileHere, the wait for someone at the machine is
  # while-here.sh's, its why kept, bounded at 45 minutes unless
  # waitsAtMost says otherwise; without it, the marks alone hold the
  # switch, by one script and no why.
  update-to-main-switches-while-here-by-what-it-stops =
    holds "update-to-main-switches-while-here-by-what-it-stops"
      "A NixOS machine with switchesWhileHere on doesn't read what a switch restarts before waiting for someone at the machine, or forgets the 45-minute bound, the waitsAtMost it was given or its why; or one with it off does."
      (
        lib.any (
          refusal:
          refusal.why == "someone is at the machine" && lib.length refusal.command == 1 && !refusal.saysWhy
        ) nixos.jitsusama.update-to-main.refuseWhile
        && lib.any (
          refusal:
          refusal.why == "someone is at the machine"
          && refusal.followerWaits
          && refusal.followerWaitsAtMost == 45 * 60
          && refusal.saysWhy
          && lib.hasSuffix "/bin/bash" (lib.head refusal.command)
          && lib.hasSuffix "while-here.sh" (builtins.elemAt refusal.command 1)
          && lib.hasSuffix "update-to-main-while-here.json" (builtins.elemAt refusal.command 2)
        ) whileHere
        && (someoneHere awayHere).followerWaitsAtMost == 3 * 60 * 60
      );
  # launchd gives a job 256 open files unless it says otherwise, and git
  # opens every pack it reads: on 16 November a Mac's update failed with
  # "Could not read" an object, its main's checkout holding about 489
  # packs. So the daemon and the follower each open up to 8192, their hard
  # limit left as launchd's unlimited one, so nothing they start gets less.
  update-to-main-opens-enough-files-on-a-mac =
    holds "update-to-main-opens-enough-files-on-a-mac"
      "A Mac's update-to-main daemon or follower keeps launchd's 256 open files, too few for git to read a checkout of many packs."
      (
        lib.all
          (
            job:
            (job.SoftResourceLimits.NumberOfFiles or 0) >= 8192
            && (job.HardResourceLimits.NumberOfFiles or null) == null
          )
          [
            daemon
            follows
          ]
      );
}
