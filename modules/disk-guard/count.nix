# A machine that counts its disks each night and runs no guard: one that
# is made, used and unmade, whose store and caches are its owner's to
# keep, so nothing on it may be cleared, collected or linked. A timer
# asks the guard's own command for a count of each disk named, `disk-guard
# account --count`, which keeps what it found where the machine's guard
# would (`/var/lib/disk-guard/account.json`, and what a count told to
# end had read of a disk in `account-ended.json` beside it), for
# whatever reads a machine's account. README.md beside this says how a
# count is made.
#
# The classes are the machine's to say, in jitsusama.disk-guard.settings
# as a machine that runs the guard says them (system.nix), with the files
# a count rests for, `account.rests_while_locked`, and the share of its
# work kept waiting on disks it rests at, `account.rests_while_stalled`.
# A machine takes this or nixos.nix, never both: the guard counts by
# night itself, and a machine that took both would have its store
# collected, which the assertion below refuses.
{
  config,
  lib,
  pkgs,
  utils,
  ...
}:
let
  package = pkgs.callPackage ./package.nix { };
  inherit (config.jitsusama.disk-guard) configFile count;
  # Each disk is asked whatever the count before it came to, and the unit
  # fails where any count did; what ends the unit itself, as its span or
  # its memory's most, ends the night with the disks after left unasked.
  # The journal holds each disk's account as the command says it.
  counted = pkgs.writeShellScript "disk-guard-count" ''
    failed=0
    # Told to end, the count under way keeps what it read and ends by
    # itself: the shell waits for it, then begins no disk after it.
    trap 'exit 1' TERM
    for disk in "$@"; do
      ${lib.getExe package} account --count "$disk" || failed=1
    done
    exit "$failed"
  '';
in
{
  imports = [ ./system.nix ];

  options.jitsusama.disk-guard.count = {
    disks = lib.mkOption {
      type = lib.types.listOf lib.types.path;
      default = [ "/" ];
      description = ''
        Anything on each disk the night counts, one after another in this
        order. A disk that isn't Btrfs is counted by a walk of each class's
        roots on it, so each disk named holds a root of some class: the
        count of one that holds none fails, saying so, and the night's unit
        with it. Name a disk once, since two names of one disk count it
        twice.
      '';
    };
    at = lib.mkOption {
      type = lib.types.str;
      default = "*-*-* 03:00";
      description = ''
        When the night's count starts, as systemd writes a calendar time. A
        machine that was off then is counted the next night, never as it
        starts.
      '';
    };
    within = lib.mkOption {
      type = lib.types.str;
      default = "20h";
      description = ''
        How long the night's count may take, its rests included, as systemd
        writes a span of time. One still going then is told to end, which
        the journal says: a disk counted by walking keeps what was read of
        it by then as a part, beside the count kept before and never in
        its place, and a disk counted by its trees keeps what a stop
        keeps. No disk after it is begun.
      '';
    };
  };

  config = {
    assertions = [
      {
        assertion = !(config.systemd.services ? disk-guard);
        message = ''
          A machine takes disk-guard-count or disk-guard, never both: the
          guard's daemon counts by night itself, and collects the store,
          expires generations and clears caches, which a machine that only
          counts its disks must never have done to it.
        '';
      }
    ];

    jitsusama.disk-guard.settings = {
      # Read by nothing here: the guard's config names one for a machine,
      # and a count asks after none.
      boot = lib.mkDefault config.boot.loader.efi.efiSysMountPoint;
      sources = { };
    };

    # For `disk-guard account`, which reads what the night kept.
    environment.systemPackages = [ package ];
    environment.etc."disk-guard/config.json".source = configFile;

    systemd.services.disk-guard-count = {
      description = "Counts where each disk's bytes are";
      # A switch neither starts a count nor ends one under way: the
      # count rests for the switch's own lock where the machine names it.
      restartIfChanged = false;
      serviceConfig = {
        Type = "oneshot";
        ExecStart = utils.escapeSystemdExecArgs ([ counted ] ++ count.disks);
        TimeoutStartSec = count.within;
        # What a count told to end has to run out and keep its part in,
        # whatever the machine gives its other units to stop in.
        TimeoutStopSec = "5min";
        # Behind everything else the machine runs: the processor only
        # when nothing else wants it, and the disk likewise where its
        # scheduler knows the idle class.
        Nice = 19;
        CPUSchedulingPolicy = "idle";
        IOSchedulingClass = "idle";
        # The journal says the bytes a count read as the unit ends.
        IOAccounting = true;
        # Any account may pass through to what the count kept, but not
        # list the folder, as on a machine that runs the guard.
        StateDirectory = "disk-guard";
        StateDirectoryMode = "0711";
        # A walk holds what it has seen of files with more than one name
        # and reclaims the page cache it fills under the high mark, as the
        # guard's own does (nixos.nix).
        MemoryHigh = "1G";
        MemoryMax = "2G";

        # Nothing that changes what a count sees: it reads every folder
        # of every class and the kernel's list of locks as root outside
        # every namespace of processes. What it never needs goes, and it
        # writes nowhere but its state folder: a count removes nothing.
        ProtectSystem = "strict";
        ProtectKernelTunables = true;
        ProtectKernelModules = true;
        ProtectKernelLogs = true;
        ProtectClock = true;
        ProtectHostname = true;
        LockPersonality = true;
        NoNewPrivileges = true;
        RestrictRealtime = true;
        RestrictAddressFamilies = [ "AF_UNIX" ];
        SystemCallArchitectures = "native";
      };
    };

    systemd.timers.disk-guard-count = {
      description = "Count where each disk's bytes are each night";
      wantedBy = [ "timers.target" ];
      timerConfig.OnCalendar = count.at;
    };
  };
}
