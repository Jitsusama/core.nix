# update-to-main on NixOS: root's service, on a socket only root and the
# update-ask group write, that updates the machine to its repository's main
# when asked (system.nix says what it's told). A machine imports this and
# says its repository, its system and whose signatures count.
#
# The service starts from the running system's path with the config at a
# fixed one, and a switch never restarts it: it's what's switching, and it
# starts itself again once the switch is done. It never starts or switches
# while a call is on, as calls counts one, since a switch restarts the
# sound server under it.
#
# A follower, when one is named, is that account's service asking whenever
# main moves, so a merge needn't wait for someone to ask (src/follow.rs).
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.update-to-main;
  whileHere = cfg.switchesWhileHere;
  # Whether someone is at the machine, by swayidle's mark and logind's word
  # of the lock (someone-is-here.sh); a machine without them has nobody at
  # it.
  someoneIsHere = pkgs.writeShellScript "update-to-main-someone-is-here" ''
    PATH=${hereTools}
    exec ${lib.getExe pkgs.bash} ${./someone-is-here.sh}
  '';
  hereTools = lib.makeBinPath [
    pkgs.gawk
    config.systemd.package
  ];
  # The same, but a switch whose restart list names nothing it spares
  # goes with someone there (while-here.sh).
  readsWhatItRestarts = [
    (lib.getExe pkgs.bash)
    "${pkgs.replaceVars ./while-here.sh {
      here = someoneIsHere;
      path = lib.makeBinPath [
        pkgs.coreutils
        pkgs.gnugrep
        pkgs.gnused
        pkgs.jq
        pkgs.sd-switch
        pkgs.util-linux
        config.systemd.package
      ];
    }}"
    "${pkgs.writeText "update-to-main-while-here.json" (
      builtins.toJSON {
        inherit (whileHere)
          spares
          sparesSlices
          handsOver
          waitsWhile
          away
          ;
      }
    )}"
  ];
in
{
  imports = [ ./system.nix ];

  options.jitsusama.update-to-main.switchesWhileHere = {
    enable = lib.mkEnableOption ''
      a switch the follower asked for going while someone is at the machine,
      when what it would stop or restart, read beforehand, names no unit it
      spares and none of its checks waits. A list it can't read whole waits
      for them to step away, as without this'';
    spares = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ ];
      example = [
        "niri.service"
        "pipewire*"
        "NetworkManager*"
      ];
      description = ''
        Units, as shell globs of their names, whose stop or restart a switch
        waits for nobody at the machine to make: what the person sees or
        leans on, from the compositor and the bar to audio and the network.
        Read in the system's half and in each account's.
      '';
    };
    handsOver = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      # The shell's unit keeps its process at a switch and takes the new
      # files by its own reload once the launcher is idle
      # (../quickshell/takes-new-files.sh), so sd-switch's dry run lists it
      # as kept while the switch hands it over: at 01:28 UTC on 6 December
      # its process was new though the list had kept it.
      default = [ "quickshell.service" ];
      example = [ "quickshell.service" ];
      description = ''
        Units, as shell globs of their names, that a switch keeps running
        and that then take the new system's files by a hand-over of their
        own, so one an account's dry run lists as kept counts as restarted:
        it waits when spares or sparesSlices spares it.
      '';
    };
    sparesSlices = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ ];
      example = [ "app.slice" ];
      description = ''
        Slices whose every unit it spares, as spares does a unit, with the
        slices under each: app.slice spares app-graphical.slice's units too.
        While any is set, a unit whose slice it can't read waits.
      '';
    };
    waitsWhile = lib.mkOption {
      type = lib.types.listOf (
        lib.types.submodule {
          options = {
            command = lib.mkOption {
              type = lib.types.nonEmptyListOf lib.types.str;
              description = ''
                Run as root while someone is at the machine and the list is
                clean, it succeeds while the switch must still wait and exits
                1 while it needn't. It shares 25 seconds with the reads before
                it and the other checks, and is killed once they're spent.
                Anything else waits.
              '';
            };
            why = lib.mkOption {
              type = lib.types.str;
              example = "the person's programs are short of memory";
              description = "Why the switch waits, as the follower's journal says it.";
            };
          };
        }
      );
      default = [ ];
      description = ''
        What else a switch with someone at the machine waits on, such as
        their programs' memory pressure. A call needs none: no switch goes
        during one.
      '';
    };
    away = lib.mkOption {
      type = lib.types.nullOr (
        lib.types.submodule {
          options = {
            mark = lib.mkOption {
              type = lib.types.strMatching "[A-Za-z0-9._-]+";
              example = "quickshell-away";
              description = ''
                The file in each account's runtime folder that says whether
                anything was typed or moved lately, read only as a file and
                not a link.
              '';
            };
            says = lib.mkOption {
              type = lib.types.strMatching "[A-Za-z0-9._-]+";
              example = "away";
              description = ''
                The word the mark says once nothing is typed or moved, of
                the characters the mark is read by.
              '';
            };
            seconds = lib.mkOption {
              type = lib.types.ints.between 1 999999999;
              example = 600;
              description = ''
                How long the mark must have said it, by the time it was
                written: the shell's says away ten minutes after the last
                key, so 600 goes twenty minutes after it.
              '';
            };
          };
        }
      );
      default = null;
      description = ''
        A mark that lets a switch naming a unit it spares go with someone at
        the machine, once the account of each unlocked session on the
        screens has one saying its word for its seconds, with no swayidle
        mark beside it, and none of waitsWhile's commands waits. The
        shell's own idle (../quickshell/Away.qml) holds through a screen
        kept awake, which logind's lock doesn't, so a person asleep with it
        on is no longer read as there. Read only with enable set.
      '';
    };
    waitsAtMost = lib.mkOption {
      type = lib.types.ints.positive;
      default = 45 * 60;
      example = 3 * 60 * 60;
      description = ''
        Seconds a switch the follower asked for waits at most while someone
        is at the machine, after which it goes once nothing else refuses it;
        past the hour, the whole wait runs as long. A machine whose away
        lets a spared switch go may wait longer for the rest. Read only
        with enable set.
      '';
    };
  };

  config = {
    jitsusama.update-to-main.system = {
      kind = "nixos";
      # Where an asker grants a switch a held daemon's restart, in a
      # folder only root and the askers write.
      hold_given = "/run/update-to-main-hold/given";
      state = "/var/lib/update-to-main";
      socket = "/run/update-to-main/ask.sock";
      ended = "/run/update-to-main/last.json";
      running = "/run/update-to-main/running.json";
      profile = "/nix/var/nix/profiles/system";
      booted = "/run/booted-system";
      power_supplies = "/sys/class/power_supply";
      cpu_pressure = "/proc/pressure/cpu";
      tools = {
        # Root's git, in a scope with its memory capped (roots-git.sh).
        git = lib.getExe (pkgs.callPackage ./roots-git.nix { systemd = config.systemd.package; });
        nix = lib.getExe' config.nix.package "nix";
        nix_env = lib.getExe' config.nix.package "nix-env";
        pmset = null;
        journalctl = lib.getExe' config.systemd.package "journalctl";
      };
    };

    jitsusama.update-to-main.refuseWhile = lib.mkBefore [
      {
        command = [ (lib.getExe (pkgs.callPackage ../calls/package.nix { })) ];
        why = "a call is on";
      }
      # A switch cut off by shutdown leaves the machine between two systems:
      # on 8 November an ask was still running when Joel restarted, three
      # minutes after a switch.
      {
        command = [
          "${pkgs.writeShellScript "update-to-main-shutting-down" ''
            ${lib.getExe' config.systemd.package "systemctl"} list-jobs --no-legend \
              | ${lib.getExe pkgs.gnugrep} -qE \
                ' (shutdown|reboot|poweroff|halt|kexec|soft-reboot)\.target '
          ''}"
        ];
        why = "the machine is shutting down";
      }
      # A switch restarts the desktop's shell, and on 9 November a launcher
      # stopped taking keys after five switches the follower asked for in
      # half an hour. So one it asked for waits, once built, while someone
      # is at the machine: while swayidle's mark is up, two minutes from a
      # key or touch (../swayidle/home.nix), and after it until the lock
      # has the screens, as logind hears it (someone-is-here.sh). That
      # evening no such gap came for two hours while 26 merges waited, so
      # after 45 minutes it waits only for the launcher to close, which the
      # shell writes in its quickshell-launcher file, and for no call. A
      # machine with no mark and no graphical session never waits. With
      # switchesWhileHere, a switch that restarts nothing the person sees
      # doesn't wait for them at all, one that does goes after away's
      # seconds with no key or pointer when away is set, and the 45
      # minutes are its waitsAtMost.
      {
        command = if whileHere.enable then readsWhatItRestarts else [ "${someoneIsHere}" ];
        why = "someone is at the machine";
        followerWaits = true;
        followerWaitsAtMost = if whileHere.enable then whileHere.waitsAtMost else 45 * 60;
        saysWhy = whileHere.enable;
      }
      # No ask waits on the launcher: a switch leaves the shell running, and
      # the shell takes its new files itself once the launcher is idle
      # (../quickshell/takes-new-files.sh).
    ];

    # The follower's person is told on their desktop, since a pause left
    # for twelve days on a NixOS machine was said only in its journal.
    # The why follows the summary as the notice's body, after `--`, so a
    # why opening with a dash isn't read as an option.
    jitsusama.update-to-main.followerTells = lib.mkDefault [
      (lib.getExe' pkgs.libnotify "notify-send")
      "--app-name=update-to-main"
      "--"
      "This machine isn't updating itself"
    ];

    users.groups.update-ask.members = cfg.askers;
    systemd.tmpfiles.rules = [ "d /run/update-to-main-hold 0770 root update-ask -" ];

    systemd.user.services.update-to-main-follows = lib.mkIf (cfg.follower != null) {
      description = "Asks for an update whenever main moves";
      wantedBy = [ "default.target" ];
      unitConfig.ConditionUser = cfg.follower;
      serviceConfig = {
        # It starts the system's newer update-to-main in its own place,
        # and waits out a config it can't read, so it ends only when that
        # start fails; coming back then starts the newest.
        ExecStart = "/run/current-system/sw/bin/update-to-main follow";
        Restart = "always";
        RestartSec = 30;
        # Its looks, and the copies a build elsewhere makes, are the
        # machine's own work, so they yield to the person's programs
        # rather than share app.slice's weight with them, its sockets
        # going as bulk with the rest of the slice. A follower already
        # running keeps its slice until its unit next starts, as it
        # starts a newer one in its own place.
        Slice = "background.slice";
      };
    };

    systemd.services.update-to-main = {
      description = "Updates the machine to its repository's main when asked";
      wantedBy = [ "multi-user.target" ];
      after = [ "network-online.target" ];
      wants = [ "network-online.target" ];
      restartIfChanged = false;
      stopIfChanged = false;
      serviceConfig = {
        ExecStart = "/run/current-system/sw/bin/update-to-main serve --config /etc/update-to-main/config.json";
        Restart = "always";
        RestartSec = 5;
        StateDirectory = "update-to-main";
        StateDirectoryMode = "0700";
        RuntimeDirectory = "update-to-main";
        RuntimeDirectoryMode = "0755";
        # A switch it runs may restart much of the machine, but never what
        # it started: the switch is its child.
        KillMode = "process";
      };
    };
  };
}
