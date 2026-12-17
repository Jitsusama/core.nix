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
  # laptop with every stopping shape planted in it shows each of those
  # clauses fail, and one with right shapes in systemd's other spellings
  # shows they don't refuse what systemd would run.
  calls-heard-starts-in-each-persons-session-pulling-in-nothing =
    let
      shapedWrong = import ./calls-heard-shape.nix { inherit lib; };
      shapedWith = plant: shapedWrong (exampleLaptop.extendModules { modules = [ plant ]; }).config;
      planted = shapedWith {
        systemd.user.services = {
          calls-heard = {
            enable = false;
            conflicts = [ "planted-a.service" ];
            unitConfig = {
              Conflicts = [ "planted-b.service\tshutdown.target" ];
              # The last line of these two is one systemd skips, keeping the
              # yes before it.
              StopWhenUnneeded = [
                "Y"
                ""
              ];
              RefuseManualStart = [
                "on"
                ""
              ];
              StopPropagatedFrom = "planted-from.service";
            };
          };
          planted-stopper.unitConfig.PropagatesStopTo = "calls-heard.service";
          planted-conflicter.conflicts = [ "calls-heard.service" ];
          planted-tabbed.unitConfig.Conflicts = "planted-x.service\tcalls-heard.service";
        };
        home-manager.users.joel.systemd.user.services = {
          planted-rival.Unit.Conflicts = [ "calls-heard.service" ];
          planted-passer.Unit.PropagatesStopTo = [ "calls-heard.service" ];
        };
      };
      # Each clause of what's said, split where the stopping sentence joins
      # its clauses, and each conflict apart within its own clause, so a
      # part matches only the clause that says it. Conflicts are listed in
      # the order their definitions merge, which isn't pinned.
      opening = "it may be stopped for good by ";
      conflicts = "conflicts with ";
      partsOf =
        clause:
        if lib.hasPrefix conflicts clause then
          map (name: conflicts + name) (lib.splitString ", " (lib.removePrefix conflicts clause))
        else
          [ clause ];
      parts = lib.concatMap (
        sentence:
        if lib.hasPrefix opening sentence then
          lib.concatMap partsOf (lib.splitString "; " (lib.removePrefix opening sentence))
        else
          [ sentence ]
      );
      said = parts planted;
      meant = [
        "it's masked, so it never starts"
        "conflicts with planted-a.service"
        "conflicts with planted-b.service"
        "StopWhenUnneeded"
        "StopWhenUnneeded holds a line systemd skips"
        "RefuseManualStart"
        "RefuseManualStart holds a line systemd skips"
        "StopPropagatedFrom"
        "planted-stopper, which stops it"
        "planted-conflicter, which stops it"
        "planted-tabbed, which stops it"
        "planted-rival, which stops it"
        "planted-passer, which stops it"
      ];
      # A skipped line alone, with no yes before it, is refused for itself
      # and not read as turned on.
      skipped = parts (shapedWith {
        systemd.user.services.calls-heard.unitConfig.StopWhenUnneeded = [ "" ];
      });
      missed =
        lib.filter (part: !lib.elem part said) meant
        ++ lib.optional (
          skipped != [ "StopWhenUnneeded holds a line systemd skips" ]
        ) "a skipped line alone, read as ${lib.concatStringsSep "; " skipped}";
      # Turned off at last, conflicting only with the manager's end, and
      # neighbours naming other units: what systemd runs as it should.
      spelled = shapedWith {
        systemd.user.services = {
          calls-heard = {
            conflicts = [
              "shutdown.target"
              "exit.target"
            ];
            unitConfig = {
              StopWhenUnneeded = [
                "yes"
                "OFF"
              ];
              RefuseManualStart = false;
            };
          };
          spelled-neighbour.unitConfig.Conflicts = "not-calls-heard.service\tcalls-heardx.service";
        };
        home-manager.users.joel.systemd.user.services.spelled-neighbour.Unit.Conflicts = [
          "calls-heard.target"
        ];
      };
      wrong = shapedWrong exampleLaptop.config;
    in
    holds "calls-heard-starts-in-each-persons-session-pulling-in-nothing" (lib.concatStringsSep " " (
      lib.optional (
        wrong != [ ]
      ) "calls-heard's unit is shaped wrong: ${lib.concatStringsSep "; " wrong}."
      ++ lib.optional (
        missed != [ ]
      ) "The check passes planted shapes that stop it: ${lib.concatStringsSep ", " missed}."
      ++ lib.optional (
        spelled != [ ]
      ) "The check refuses right shapes systemd runs: ${lib.concatStringsSep "; " spelled}."
    )) (wrong == [ ] && missed == [ ] && spelled == [ ]);

  example-apple-laptop = evaluates "example-apple-laptop" (
    import ./apple-laptop.nix {
      core = self;
      inherit nixpkgs;
    }
  );
  example-cloud-node = evaluates "example-cloud-node" (
    import ./cloud-node.nix {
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
