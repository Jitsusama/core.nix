# Gives the home folders of the programs Joel waits on, and of the ones that
# write beside them all day, Btrfs subvolumes of their own, moved there as
# the account's manager starts (own-subvolumes.sh says how, and how it
# fails open).
#
# A home is one Btrfs tree, and every write in it takes the lock on that
# tree's root in turn. Probed on 24 November under agents' load, a small
# write and fsync, as SQLite commits one, waited a median of 137 to 981 ms
# a minute in the home's tree, most of it on that lock, and 9 to 27 ms in a
# fresh subvolume beside it, where the lock never showed. Both still took
# the stalls the whole filesystem takes as it commits.
#
# Each module whose folder should be its own adds it to
# jitsusama.subvolumes.folders, with the units that write in it, so the
# folder goes wherever the program does, and the machines that don't
# import it never see it.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.subvolumes;
  ownSubvolumes = pkgs.writeShellApplication {
    name = "own-subvolumes";
    runtimeInputs = [
      pkgs.btrfs-progs
      pkgs.coreutils
      pkgs.findutils
      pkgs.gawk
      pkgs.systemd
    ];
    text = builtins.readFile ./own-subvolumes.sh;
  };
  # A unit's name from the folder's path: .config/google-chrome gives
  # own-subvolume-config-google-chrome.
  unitOf =
    folder:
    "own-subvolume-"
    + lib.concatStringsSep "-" (
      lib.filter (part: part != "") (lib.splitString "/" (lib.replaceStrings [ "." ] [ "" ] folder))
    );
  # One move a folder, so a folder waits only for its own writers and a
  # slow copy holds back nothing but them, and one waiter beside it. It's wanted by the account's
  # manager, never needed by a writer: a run that fails leaves the folder
  # as it was, and they start all the same.
  unitsFor =
    folder: settings:
    let
      # A switch starts the unit with its writers already running, and one
      # between writes may hold nothing open, so they're named to it too.
      # Named, a writer a timer starts is held as well: its start waits
      # behind the move, being ordered after it, and one mid-run as the
      # move starts is waited for. A timer or a path unit is never named:
      # it writes nothing, and ordered after the move it would close a
      # cycle through the timers' target, which systemd breaks by
      # dropping a start.
      writers = lib.concatMapStrings (writer: "--writer ${writer} ") settings.before;
      named = "${lib.getExe ownSubvolumes} ${writers}";
      waiter = "${unitOf folder}-after-quit.service";
      move = "${named}--waiter ${waiter} ${toString settings.seconds}";
      # The waiter is named to itself, as the move names it, so both keep
      # its counts under one name.
      waits = "${named}--waiter ${waiter} --after-quit ${unitOf folder}.service";
    in
    [
      {
        name = unitOf folder;
        value = {
          Unit = {
            Description = "Moves ~/${folder} into a subvolume of its own";
            Before = settings.before;
          };
          Service = {
            Type = "oneshot";
            RemainAfterExit = true;
            ExecStart = "${move} %h/${folder}";
            # The copy is bounded, and so is the wait before it for a
            # writer mid-run, at half a minute. Past them come up to three
            # walks of the folder and five of /proc, seconds each under
            # agents' load, and a few renames, so this is only a backstop.
            TimeoutStartSec = settings.seconds + 150;
          };
          Install.WantedBy = [ "default.target" ];
        };
      }
      # Started by the move when a process holds the folder, as Chrome or
      # Slack does at a switch, so the folder moves the first time that
      # program quits rather than at the next boot. It waits on nothing
      # but what holds the folder and the writers named, and nothing starts
      # it otherwise.
      {
        name = lib.removeSuffix ".service" waiter;
        value = {
          Unit.Description = "Moves ~/${folder} into a subvolume once nothing holds it";
          Service.ExecStart = "${waits} %h/${folder}";
        };
      }
    ];
  units = lib.concatLists (lib.mapAttrsToList unitsFor cfg.folders);
  # A move keeps the folder as it was for three days, and a run of its
  # own removes those past their three a little each hour, moving nothing.
  # No move removes one, and none goes whole: a move runs as the account's
  # manager starts and as a switch starts it again, and removing a folder
  # of many small files makes the disk write many times what it frees. On
  # 10 December a switch's moves removed four copies, one of 8 GiB, and
  # the drive wrote 14.8 GiB in that minute, with the shell's restart 21 s
  # wide where it took 3; a removal measured alone that day took 47 s
  # over 563,000 files and wrote 15 GiB. So a run removes for two seconds
  # at most, which at that removal's mean is about 24,000 files and
  # 0.6 GiB written; no run of two seconds has been measured, and the
  # disk writes what rm removed once rm has ended. The rest waits an hour. Each folder is quoted,
  # so a name with a space in it is one folder to systemd and stops no
  # other's.
  seconds = 2;
  kept = lib.concatMapStringsSep " " (folder: ''"%h/${folder}"'') (lib.attrNames cfg.folders);
in
{
  options.jitsusama.subvolumes.folders = lib.mkOption {
    type = lib.types.attrsOf (
      lib.types.submodule {
        options = {
          before = lib.mkOption {
            type = lib.types.listOf lib.types.str;
            default = [ ];
            description = ''
              The account's services that write in the folder, every one
              of them, whether a file there stays open or not: a daemon,
              and a run a timer or a path unit starts. Each is ordered
              after the move, so one starting with the account's manager,
              or fired while the move runs, waits for it rather than
              finds it. While one goes on running, as at a switch, the
              folder stays where it is, and the move says every one that
              does; one only starting, stopping or mid-run is waited for,
              half a minute at most; and one with no process, as a unit
              kept active once its command has exited or one that ended
              and waits to be started again, doesn't count. Where the
              account's manager doesn't say how they stand, the folder
              stays. Name the service, never its timer or path unit,
              which write nothing and can't be ordered after the move. A
              writer the session waits on makes the session wait too.
            '';
          };
          seconds = lib.mkOption {
            type = lib.types.ints.positive;
            default = 300;
            description = ''
              How long the copy may take before it's given up, the folder
              left as it was and tried again as the account's manager next
              starts. Under
              agents' load on 25 November, Slack's profile of 53,000 files
              took 165 s, and Chrome's of 12,000, 25 s.
            '';
          };
        };
      }
    );
    default = { };
    description = ''
      Folders under the home, by their paths from it, each moved into a
      Btrfs subvolume of its own as the account's manager starts, or,
      when a process held it then, once that process quits.
    '';
  };

  config = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
    systemd.user.services = lib.listToAttrs units // {
      own-subvolumes-kept = lib.mkIf (cfg.folders != { }) {
        Unit.Description = "Removes the folders kept beside their subvolumes past three days";
        Service = {
          Type = "oneshot";
          ExecStart = "${lib.getExe ownSubvolumes} --kept ${toString seconds} ${kept}";
          # It removes from the home's tree, whose root's lock this module
          # spares the folders Joel waits on, so it yields to everything
          # else that runs or reads, and runs in the background's slice:
          # with none named it would run beside his programs, in the apps'
          # own.
          Nice = 19;
          IOSchedulingClass = "idle";
          Slice = "background.slice";
          # The run bounds itself by the day's clock, which can be set as
          # it runs, so systemd ends one that has gone on a minute.
          TimeoutStartSec = "1min";
        };
      };
    };
    # Each hour, so a machine up an hour of any day has a run, and a copy
    # of half a million files is gone in about a day. An hour missed is
    # never caught up, since the next comes; a laptop that wakes past the
    # hour runs one as it wakes, which is why a run is short. The service
    # is wanted by nothing, so only the timer starts it.
    systemd.user.timers.own-subvolumes-kept = lib.mkIf (cfg.folders != { }) {
      Unit.Description = "Removes kept folders past three days, a little each hour";
      Timer.OnCalendar = "hourly";
      Install.WantedBy = [ "timers.target" ];
    };

    # systemd orders nothing against a unit it doesn't have, so a writer
    # named wrongly would race its folder's move unseen.
    assertions = lib.concatLists (
      lib.mapAttrsToList (
        folder: settings:
        map (writer: {
          assertion = config.systemd.user.services ? ${lib.removeSuffix ".service" writer};
          message = "~/${folder}'s move comes before ${writer}, which isn't a user service here";
        }) settings.before
      ) cfg.folders
    );
  };
}
