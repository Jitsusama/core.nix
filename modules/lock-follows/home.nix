# Keeps core's lock on the inputs named following their upstreams by
# itself: every 15 minutes, lock-follows (lock-follows.sh) opens a pull
# request moving each to the commit its upstream's green branch names,
# the newest whose checks all passed, once main's lock is behind, and
# closes a draft it replaces. It opens it ready, for the merge train that
# boards each by itself and lands it once its checks pass, with no person
# reading it, and opens no other while one of its own is open ready. It
# never merges itself; `ready = false` puts a person back before each
# lands, and closing one by hand declines only its rev. Cadence's
# mycelium-to-lock measure bars the wait at an hour, and a bump by hand
# waits on someone noticing.
#
# It works in a clone of its own under the account's state folder, and
# runs git, gh and nix as the account does, with the account's settings,
# so its commits are signed as the account's are and its pull requests
# are the account's; the machine gives nix. Each run adds a JSON line to
# runs.jsonl beside the clone.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.lock-follows;
  program = pkgs.callPackage ./package.nix { };
  state = "${config.xdg.stateHome}/lock-follows";
  # The account's own tools come first, the machine's next, and gh last,
  # for an account without its own.
  path = lib.concatStringsSep ":" [
    "/etc/profiles/per-user/${config.home.username}/bin"
    "${config.home.homeDirectory}/.nix-profile/bin"
    "/run/wrappers/bin"
    "/run/current-system/sw/bin"
    (lib.makeBinPath [ pkgs.gh ])
  ];
in
{
  options.jitsusama.lock-follows = {
    checkout = lib.mkOption {
      description = ''
        The clone lock-follows works in, its own, made from `repository`
        on its first run. Anything left in it is thrown away each run.
      '';
      type = lib.types.str;
      default = "${state}/core.nix";
      defaultText = lib.literalExpression ''"''${config.xdg.stateHome}/lock-follows/core.nix"'';
    };
    repository = lib.mkOption {
      description = "Where the clone comes from and its pull requests go.";
      type = lib.types.str;
      default = "https://github.com/Jitsusama/core.nix";
    };
    inputs = lib.mkOption {
      description = ''
        The flake inputs to follow, each by its name in flake.nix. Every
        other input is left as main locks it.
      '';
      type = lib.types.listOf lib.types.str;
      default = [ "mycelium" ];
    };
    branchPrefix = lib.mkOption {
      description = ''
        The start of each branch it pushes, as PREFIX/INPUT-REV8, which is
        how it knows its own pull requests.
      '';
      type = lib.types.strMatching "[A-Za-z0-9._-]+(/[A-Za-z0-9._-]+)*";
      default = "lock-follows";
    };
    green = lib.mkOption {
      description = ''
        The ref of each followed input's upstream naming its newest
        commit whose checks all passed, moved forward only by its owner:
        that commit is locked, rather than the upstream's newest, while
        it's on the first-parent line of the branch flake.lock follows and
        after main's lock. An input whose upstream has no such branch isn't
        followed at all. Null follows the newest.
      '';
      type = lib.types.nullOr (lib.types.strMatching "refs/heads/.+");
      default = "refs/heads/green";
    };
    ready = lib.mkOption {
      description = ''
        Whether each pull request opens ready, for a merge train that boards
        each new one by itself and lands it with no person reading it,
        rather than as a draft. While one of its own is open ready, no
        other opens; it is the train's until it merges or is closed.
      '';
      type = lib.types.bool;
      default = true;
    };
    prCommand = lib.mkOption {
      description = ''
        The command pull requests are listed, opened, commented on and
        closed with, taking gh's words: gh from the account's PATH unless
        named.
      '';
      type = lib.types.str;
      default = "gh";
    };
  };

  config = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
    # With none named, every run would only be asked wrongly.
    assertions = [
      {
        assertion = cfg.inputs != [ ];
        message = "jitsusama.lock-follows.inputs names no input, so every run of lock-follows would be asked wrongly. Name at least one, or don't import lock-follows.";
      }
    ];

    home.packages = [ program ];

    systemd.user.services.lock-follows = {
      Unit.Description = "Opens a pull request moving core's lock on each followed input forward";
      Service = {
        Type = "oneshot";
        ExecStart = lib.escapeShellArgs (
          [
            (lib.getExe program)
            "--checkout"
            cfg.checkout
            "--repository"
            cfg.repository
            "--prefix"
            cfg.branchPrefix
            "--record"
            "${state}/runs.jsonl"
            "--pr"
            cfg.prCommand
          ]
          ++ lib.optionals (cfg.green != null) [
            "--green"
            cfg.green
          ]
          ++ lib.optional cfg.ready "--ready"
          ++ [ "--" ]
          ++ cfg.inputs
        );
        Environment = [ "PATH=${path}" ];
        # A run takes seconds, so one hung on the network is stopped well
        # before the next quarter's, not after core's three hours.
        TimeoutStartSec = "10min";
        # Whatever the account runs comes first.
        Slice = "background.slice";
      };
    };
    systemd.user.timers.lock-follows = {
      Unit.Description = "Follows core's locked inputs to their upstreams every 15 minutes";
      Timer = {
        OnCalendar = "*:0/15";
        # A quarter slept through runs once the machine wakes.
        Persistent = true;
      };
      Install.WantedBy = [ "timers.target" ];
    };
  };
}
