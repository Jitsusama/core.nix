# The checks of the example machines, which use core only through its
# outputs and so evaluate every module there is; checks.nix gathers them with
# every other folder's.
{
  evaluates,
  exampleLaptop,
  holds,
  lib,
  nix-darwin,
  nixpkgs,
  pkgs,
  self,
  ...
}:
{
  example-nixos = evaluates "example-nixos" (
    import ./nixos.nix {
      core = self;
      inherit nixpkgs;
    }
  );
  # Evaluated once in checks.nix, since the rules' daemons-agree reads it too.
  example-laptop = evaluates "example-laptop" exampleLaptop;
  # The laptop's initrd alone, by its derivation, so changed-checks says when
  # a change moves what boots and unlocks the disk: merge-net needs then runs
  # the VM tests that boot through it before the change merges. #4513 moved
  # it through a library hibernate-unlock reads, which no area names. Only
  # the path is written, so building it builds no initrd.
  example-laptop-initrd = pkgs.writeText "example-laptop-initrd" (
    builtins.unsafeDiscardStringContext exampleLaptop.config.system.build.initialRamdisk.drvPath
  );

  # A system account whose manager runs, as one lingering for a builder's
  # logins does, starts none of a person's services: their home is
  # /var/empty, so a unit keeping files there fails and restarts all day, as
  # linux-id did 2,700 times in a builder's account on 15 November. Each user
  # unit core starts by itself says whose it is, with ConditionUser.
  system-accounts-start-no-persons-services =
    let
      inherit (exampleLaptop.config.systemd) user;
      # nixpkgs' own, which core leaves as nixpkgs has them: what every
      # manager needs (its bus, activation and tmpfiles' cleaning), and the
      # sockets of sound, podman and speech, which start nothing until
      # something connects.
      theirs = [
        "nixos-activation.service"
        "systemd-tmpfiles-clean.timer"
        "dbus.socket"
        "pipewire.socket"
        "pipewire-pulse.socket"
        "podman.socket"
        "speech-dispatcher.socket"
      ];
      startsItself =
        unit:
        lib.any (target: lib.elem target unit.wantedBy) [
          "default.target"
          "timers.target"
          "sockets.target"
          "paths.target"
        ];
      unsaid =
        kind: units:
        lib.mapAttrsToList (name: _: "${name}.${kind}") (
          lib.filterAttrs (
            name: unit:
            startsItself unit && !(unit.unitConfig ? ConditionUser) && !(lib.elem "${name}.${kind}" theirs)
          ) units
        );
      found = lib.concatLists [
        (unsaid "service" user.services)
        (unsaid "timer" user.timers)
        (unsaid "socket" user.sockets)
        (unsaid "path" user.paths)
      ];
    in
    holds "system-accounts-start-no-persons-services"
      "every account's manager starts these, a system account's too, with no ConditionUser saying whose they are: ${lib.concatStringsSep ", " found}"
      (found == [ ]);
  # calls-heard's unit took five review rounds to shape (modules/shaper's
  # nixos.nix says why each part is so), and each wrong shape still
  # evaluates: one naming a PipeWire unit starts PipeWire in system
  # accounts' managers, since systemd queues it before ConditionUser is
  # read, and a unit it pulls in, as wireplumber's does, can pull PipeWire
  # in turn; one restarting it at a switch flaps a call on; one that
  # stops restarting leaves the shaper unsure for the whole session. A
  # machine with each stopping shape planted in it shows those clauses
  # fail rather than pass whatever they're given.
  calls-heard-starts-in-each-persons-session-pulling-in-nothing =
    let
      shapedWrong = import ./calls-heard-shape.nix { inherit lib; };
      planted =
        shapedWrong
          (exampleLaptop.extendModules {
            modules = [
              {
                systemd.user.services.calls-heard.unitConfig = {
                  StopWhenUnneeded = "Y";
                  Conflicts = "planted-a.service\tplanted-b.service";
                };
                systemd.user.services.planted-stopper = {
                  unitConfig.PropagatesStopTo = "calls-heard.service";
                };
                home-manager.users.joel.systemd.user.services.planted-rival.Unit.Conflicts = [
                  "calls-heard.service"
                ];
              }
            ];
          }).config;
      meant = [
        "StopWhenUnneeded"
        "conflicts with planted-a.service, planted-b.service"
        "planted-stopper"
        "planted-rival"
      ];
      missed = lib.filter (part: !lib.hasInfix part (lib.concatStringsSep "; " planted)) meant;
      wrong = shapedWrong exampleLaptop.config;
    in
    holds "calls-heard-starts-in-each-persons-session-pulling-in-nothing" (lib.concatStringsSep " " (
      lib.optional (
        wrong != [ ]
      ) "calls-heard's unit is shaped wrong: ${lib.concatStringsSep "; " wrong}."
      ++ lib.optional (
        missed != [ ]
      ) "The check passes planted shapes that stop it: ${lib.concatStringsSep ", " missed}."
    )) (wrong == [ ] && missed == [ ]);

  example-apple-laptop = evaluates "example-apple-laptop" (
    import ./apple-laptop.nix {
      core = self;
      inherit nixpkgs;
    }
  );
  example-darwin = evaluates "example-darwin" (
    import ./darwin.nix {
      core = self;
      inherit nix-darwin;
    }
  );
}
