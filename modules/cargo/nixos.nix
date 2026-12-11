# A filesystem of cargo's own, where every account's builds keep their
# intermediates. On a Btrfs disk, an editor's careful save (write, fsync,
# rename, fsync the folder) waits on the filesystem's log, which every
# writer on that filesystem shares. With twelve cargo builds writing beside
# it, saves took 942.8 ms and 1,247.5 ms at the 99th percentile in two
# rounds; with the builds writing to an ext4 image instead, 13.6 ms and
# 74.6 ms. A subvolume of their own made no difference, since a subvolume
# shares the log.
#
# The image is a file on the system's disk made without copy-on-write, so
# Btrfs never copies a block builds write over, and ext4 keeps its own
# journal. The image's size is a ceiling: it holds only the blocks its
# builds write, and hands each back as a build deletes it, so a 96 GB image
# holding 21 GB of builds takes about 21 GB of the disk. About, since Btrfs
# keeps a run of blocks whole while any block in it is still written: an
# image made with every byte reserved, as older machines', and trimmed
# since kept nearly all of it, 45.3 GiB of the disk for 1.3 GB on 10
# December, so one holding far more than its filesystem uses is copied
# afresh at a start, before it's mounted, while what it uses is a quarter
# of its size or less, and in the small hours of a machine that stays up,
# where nothing holds its folder (builds.sh). The file is root's alone,
# as each account's folder in it is that account's. At 48 GB, on 13
# November, one workspace's 25 GiB of intermediates beside the others'
# filled it while the disk had 313 GiB free, and links failed with "Disk
# full?"; a build still running holds its folder, so the guard can't help. Reserving it whole kept
# Btrfs from ever placing a block, yet saves measured beside a sparse image
# with holes punched as builds deleted were no slower: p99 456 ms against
# 379 ms reserved, the median of three rounds each, within the load's noise. What's
# in it is cache: the disk guard collects a build folder there once no
# process holds it, as it does a target.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.cargo.builds;
  accounts = lib.filterAttrs (_: user: user.isNormalUser) config.users.users;
  owners = lib.mapAttrsToList (name: user: "${name}:${user.group}") accounts;
  # The program asked, in the words given, over the machine's image.
  asked =
    words:
    lib.escapeShellArgs (
      [ (lib.getExe script) ]
      ++ words
      ++ [
        cfg.image
        cfg.size
        cfg.folder
      ]
      ++ owners
    );
  script = pkgs.writeShellApplication {
    name = "cargo-builds";
    runtimeInputs = [
      # Says what an image holds of a Btrfs disk, each run counted whole.
      pkgs.compsize
      pkgs.coreutils
      pkgs.e2fsprogs
      pkgs.findutils
      pkgs.util-linux
      # udevadm comes on NixOS's default path for every unit, the running
      # systemd's, which speaks to its own udevd.
    ];
    text = builtins.readFile ./builds.sh;
  };
in
{
  options.jitsusama.cargo.builds = {
    folder = lib.mkOption {
      type = lib.types.str;
      default = "/var/cache/cargo-builds";
      readOnly = true;
      description = ''
        Where cargo's own filesystem is mounted, with a folder in it for each
        account, which the account's cargo builds its intermediates in.
      '';
    };
    image = lib.mkOption {
      type = lib.types.str;
      default = "/var/cache/cargo-builds.img";
      readOnly = true;
      description = ''
        The file on the system's disk that holds cargo's own filesystem,
        which the disk's account counts as a class of its own.
      '';
    };
    size = lib.mkOption {
      type = lib.types.str;
      default = "96G";
      description = ''
        The most the image may hold, as truncate reads a size, or half what
        the disk would have free without it, when that's less. It takes only
        what its builds use of the system's disk. Raising it grows the image
        at the next boot or switch; lowering it leaves the image as it is.
      '';
    };
  };

  config.systemd.services.cargo-builds =
    let
      attach = asked [ "attach" ];
    in
    {
      description = "Gives cargo's builds a filesystem of their own";
      # Mounted before anyone logs in, so no build starts in the folder
      # underneath and is hidden once the image covers it.
      wantedBy = [ "multi-user.target" ];
      before = [ "systemd-user-sessions.service" ];
      after = [ "local-fs.target" ];
      # A switch that changes it attaches again, which only adds a new
      # account's folder or grows the image, rather than restarting it, which
      # would unmount the folder under any build running in it.
      reloadIfChanged = true;
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
        ExecStart = attach;
        ExecReload = attach;
        ExecStop = lib.escapeShellArgs [
          (lib.getExe script)
          "detach"
          cfg.folder
        ];
      };
    };

  # A start copies an image afresh, and a machine that stays up for weeks
  # has none: on 10 December a laptop up since 29 November held 45.3 GiB
  # of its disk for 0.2 GB of builds, and no account there may restart the
  # unit. So each night the same copy is asked of the mounted image, which
  # is unmounted for it only where nothing holds the folder, a build above
  # all, and mounted again (builds.sh). In the small hours, since a build
  # begun in the seconds it takes finds no folder of its own and fails:
  # the program itself copies only from 01:00 to 06:00, by the machine's
  # own time zone as the timer is, since a laptop asleep at 04:15 fires
  # the timer as it wakes, when it says what it would copy and waits;
  # and not caught up after a night missed, since the next start copies
  # it. It's given no lower weight, since the folder is away for as long
  # as the copy takes. A switch leaves a run alone, and one that fails or
  # is killed is started again, three times at most, since the program
  # then mounts the folder it left unmounted, at any hour. A run is given
  # half an hour, twice its longest wait for the lock, and one past it is
  # ended, so it doesn't hold the lock while every switch after waits a
  # quarter of an hour on it and fails. Ended so, or by any signal it
  # takes, the program mounts the folder itself before it ends, so that
  # run isn't started again, which would unmount and copy the night
  # through. A step the kernel can't end, as on a disk that has stopped
  # answering, keeps the lock whatever a unit does.
  config.systemd.services.cargo-builds-let-go = {
    description = "Copies cargo's image afresh where it holds far more than it uses";
    after = [ "cargo-builds.service" ];
    restartIfChanged = false;
    unitConfig = {
      StartLimitIntervalSec = "30min";
      StartLimitBurst = 4;
    };
    serviceConfig = {
      Type = "oneshot";
      ExecStart = asked [
        "let-go"
        "--by-night"
      ];
      TimeoutStartSec = "30min";
      Restart = "on-failure";
      RestartSec = "30s";
      # Another verb holding the lock a quarter of an hour isn't mended
      # by waiting on it again, and a run ended by a hang-up, an
      # interrupt or a stop has mended itself.
      RestartPreventExitStatus = "75 129 130 143";
    };
  };
  config.systemd.timers.cargo-builds-let-go = {
    description = "Copies cargo's image afresh each night, where nothing holds it";
    wantedBy = [ "timers.target" ];
    timerConfig.OnCalendar = "*-*-* 04:15";
  };
}
