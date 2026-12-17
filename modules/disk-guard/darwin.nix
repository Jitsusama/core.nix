# The Mac's disk guard: the daemon that owns what lies outside every home,
# as nixos.nix's does on Linux. It collects Nix's garbage by its own policy
# beside whatever collects it already, expires generations, links the
# store's identical files in a spare moment, takes root's caches, the build
# folders a Nix build that died left and what's left in the temporary
# directories, and once nearly full has Time Machine thin its local
# snapshots. Each account's guard asks it to collect when
# they share a filesystem, and to vouch for processes the account can't
# read. README.md beside this says how it decides.
#
# jitsusama.disk-guard.settings is the guard's own config, declared and
# rendered in system.nix. Each source core gives is a default, replaced whole
# by a machine's own, or dropped by setting it null.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  package = pkgs.callPackage ./package.nix { };
  inherit (config.jitsusama.disk-guard) configFile;

  # The machine's own Nix: nix-darwin's when it manages Nix, and otherwise
  # the installer's, as Determinate's is, never another beside it.
  nix =
    if config.nix.enable then
      lib.getExe' config.nix.package "nix"
    else
      "/nix/var/nix/profiles/default/bin/nix";
in
{
  imports = [ ./system.nix ];

  config = {
    jitsusama.disk-guard.settings = {
      status_file = lib.mkDefault true;
      # A Mac boots no generation from a partition of entries, so none is
      # kept for one.
      boot = lib.mkDefault "/var/empty";
      nix.bin = lib.mkDefault nix;
      # A Mac has no scopes to confine a run to, and no cgroups to limit.
      dedupe.systemd_run = lib.mkDefault null;
      # So a Mac's guard links no file of its store unless its machine
      # names a span: a run there reads the whole store unconfined, and
      # while one went programs from outside the system waited minutes
      # to start.
      dedupe.every = lib.mkDefault null;
      # A Mac asleep through the night would measure what holds its disk
      # in no night's hours, so a measure begins at any hour, by how far
      # the disk moved.
      holders.hours = lib.mkDefault null;
      sources = {
        nix = lib.mkDefault {
          kind = "cache";
          path = "/var/root/.cache/nix";
          rank = 20;
        };
        # A build that dies leaves its folder, which Nix clears at no later
        # start or collection; a build user owns its files, so only this
        # guard can take it. Nix's settings are nix-darwin's to read only
        # where it manages Nix; an installer's Nix builds where Nix does
        # unless told.
        nix-builds = lib.mkDefault {
          kind = "nix-builds";
          path =
            if config.nix.enable then
              config.nix.settings.build-dir or "/nix/var/nix/builds"
            else
              "/nix/var/nix/builds";
        };
        # /tmp and /var/tmp are links into /private.
        tmp = lib.mkDefault {
          kind = "temp";
          path = "/private/tmp";
        };
        var-tmp = lib.mkDefault {
          kind = "temp";
          path = "/private/var/tmp";
        };
        # Local snapshots hold what's been deleted since the last backup;
        # thinning them frees it, most urgently first, and loses only
        # restore points the backup disk has anyway. It names the whole
        # disk and takes none of its files, so no keep holds it off: held
        # as a command that clears its folder is, every keep stopped it.
        time-machine = lib.mkDefault {
          kind = "producer";
          command = [
            "/usr/bin/tmutil"
            "thinlocalsnapshots"
            "/"
            "21474836480"
            "4"
          ];
          path = "/";
          leaves_files = true;
          from = "nearly-full";
          timeout = "10m";
        };
      };
    };

    environment.systemPackages = [ package ];
    environment.etc."disk-guard/config.json".source = configFile;

    launchd.daemons.disk-guard.serviceConfig = {
      Label = "org.jitsusama.disk-guard";
      # At boot launchd starts the job before the store's volume is
      # mounted, finds no program and tries it no more, so sh waits
      # for the store first, as nix-darwin's own daemons do, and then
      # becomes the guard. The guard's line is the wait's last words,
      # the shape the check of every command's words reads through.
      ProgramArguments = [
        "/bin/sh"
        "-c"
        "/bin/wait4path /nix/store && exec ${
          lib.escapeShellArgs [
            (lib.getExe package)
            "system"
            "--config"
            "${configFile}"
          ]
        }"
      ];
      RunAtLoad = true;
      # Started again whenever it stops, as systemd's on-failure does, but
      # not more than every 30 s.
      KeepAlive = true;
      ThrottleInterval = 30;
      # launchd's own soft limit is 256 open files. A walk holds a folder
      # open for each of up to 128 levels and a removal one for each of
      # up to 256: a deep removal alone, or two deep walks at once, would
      # meet it. Only the soft limit rises, since launchd's hard one is
      # unlimited.
      SoftResourceLimits.NumberOfFiles = 8192;
      StandardOutPath = "/var/log/disk-guard.log";
      StandardErrorPath = "/var/log/disk-guard.log";
    };
  };
}
