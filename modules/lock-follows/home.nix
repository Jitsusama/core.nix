# Keeps core's lock on the inputs named following their upstreams by
# itself: every 15 minutes, lock-follows (lock-follows.sh) opens a pull
# request moving each to the commit its upstream's green branch names,
# the newest whose checks all passed, once main's lock is behind, and
# closes a draft it replaces. It opens it ready and opens no other while
# one of its own is open ready, and it is that pull request's writer, so
# it lands it as a writer does: each run gates its own open one once at
# its head and merges it once `merge-net ready` passes there, with no
# person reading it. A merge train landed these until 7 December 2026;
# with none, one opened ready stood until a hand merged it. `merge =
# false` leaves each to a hand, `ready = false` puts a person back
# before each lands, and closing one by hand declines only its rev.
# A bump by hand waits on someone noticing. It follows none unless the
# account names one: mycelium, the one it followed by default, has been
# a folder of core since its move here and no input.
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
  net = pkgs.callPackage ../../tools/merge-net/package.nix { };
  state = "${config.xdg.stateHome}/lock-follows";
  merging = cfg.ready && cfg.merge;
  # The account's own tools come first, the machine's next, and gh and
  # merge-net last, for an account without its own. nix-offload, which
  # runs its gate, is the account's alone, as its settings are.
  path = lib.concatStringsSep ":" [
    "/etc/profiles/per-user/${config.home.username}/bin"
    "${config.home.homeDirectory}/.nix-profile/bin"
    "/run/wrappers/bin"
    "/run/current-system/sw/bin"
    (lib.makeBinPath [
      pkgs.gh
      net
    ])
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
        other input is left as main locks it. With none named, as by
        default, nothing runs.
      '';
      type = lib.types.listOf lib.types.str;
      default = [ ];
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
        Whether each pull request opens ready, to land with no person
        reading it, rather than as a draft. While one of its own is open
        ready, no other opens, until it merges or is closed.
      '';
      type = lib.types.bool;
      default = true;
    };
    merge = lib.mkOption {
      description = ''
        Whether it lands each pull request it opened ready itself, as
        its writer: it runs the gate once at its head, with each VM
        test `merge-net needs` names to run first, and merges it once
        `merge-net ready` passes there. It merges only its own commit,
        moving the input's rev, narHash and lastModified alone, to a
        rev at or behind `green`'s on the first-parent line of the
        branch flake.lock follows, or on that line where `green` is
        null. False leaves each one opened ready to a hand. It merges
        nothing while `ready` is false.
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

  # With none named, every run would only be asked wrongly, so none is
  # made: an account that followed mycelium alone by default keeps
  # building across its move into core and follows nothing after it.
  config = lib.mkIf (pkgs.stdenv.hostPlatform.isLinux && cfg.inputs != [ ]) {
    home.packages = [ program ];

    systemd.user.services.lock-follows = {
      Unit.Description = "Opens, and lands, a pull request moving core's lock on each followed input forward";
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
          ++ lib.optional merging "--merge"
          ++ [ "--" ]
          ++ cfg.inputs
        );
        Environment = [ "PATH=${path}" ];
        # A run that only opens takes seconds, so one hung on the network
        # is stopped well before the next quarter's. One that lands its
        # own runs a gate, which waits its turn for up to an hour and
        # then builds what the lock moved, and a VM test after it.
        TimeoutStartSec = if merging then "3h" else "10min";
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
