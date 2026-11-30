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
  # stops restarting leaves the shaper unsure for the whole session.
  calls-heard-starts-in-each-persons-session-pulling-in-nothing =
    let
      unit = exampleLaptop.config.systemd.user.services.calls-heard;
      # NixOS gives every session's activation fragments as one script,
      # each between lines naming it: a comment above it and a printf
      # saying it failed. Every other line naming calls-heard, with its
      # .service or without, is a fragment's own.
      inherit (exampleLaptop.config.system.userActivationScripts) script;
      starts = "${exampleLaptop.config.systemd.package}/bin/systemctl --user --no-block start calls-heard.service || true";
      naming = lib.filter (
        line:
        lib.hasInfix "calls-heard" line
        && !(lib.hasPrefix "#" line)
        && !(lib.hasPrefix "printf \"Activation script snippet " line)
      ) (map lib.trim (lib.splitString "\n" script));
      # A condition or an assertion besides whose session it is can keep it
      # from starting, or from starting again, for the whole session, as an
      # ExecCondition does, since a start it skips isn't restarted. An exit
      # status that prevents restarts ends them, even under Restart=always;
      # one only counted a success doesn't, since always restarts past it.
      conditions =
        lib.filter (
          key: (lib.hasPrefix "Condition" key || lib.hasPrefix "Assert" key) && key != "ConditionUser"
        ) (lib.attrNames unit.unitConfig)
        ++ lib.optional (unit.serviceConfig ? ExecCondition) "ExecCondition";
      ending = lib.filter (lib.flip lib.hasAttr unit.serviceConfig) [ "RestartPreventExitStatus" ];
      # A unit it conflicts with stops it as that one starts, and systemd
      # restarts nothing a job stopped, and a unit it takes its stop from
      # stops it alike; one stopped when unneeded, or that refuses a start by hand, the
      # switch's own start among them, is as stopped. Conflicting with the
      # manager's own end, as units here habitually do, stops it only then.
      managersEnd = [
        "shutdown.target"
        "exit.target"
      ];
      words = value: lib.concatMap (lib.splitString " ") (lib.toList value);
      conflicting = lib.subtractLists managersEnd (
        unit.conflicts ++ words (unit.unitConfig.Conflicts or [ ])
      );
      turnedOn =
        key:
        lib.elem (unit.unitConfig.${key} or false) [
          true
          "yes"
          "true"
          "on"
          "1"
        ];
      stopping =
        lib.optional (conflicting != [ ]) "conflicts with ${lib.concatStringsSep ", " conflicting}"
        ++ lib.filter turnedOn [
          "StopWhenUnneeded"
          "RefuseManualStart"
        ]
        ++ lib.optional (unit.unitConfig ? StopPropagatedFrom) "StopPropagatedFrom";
      # The rest reads the NixOS option, so a unit or drop-in written
      # beside it, in the system's files or a home's, would add what's
      # refused here unseen. Each file is matched where it's written, as
      # its own unit or a drop-in of it or of the calls- prefix systemd
      # also reads.
      itsFiles =
        files:
        lib.filter (
          target:
          lib.hasInfix "systemd/user/calls-heard.service" target
          || lib.hasInfix "systemd/user/calls-.service.d/" target
        ) (map (file: file.target) (lib.filter (file: file.enable) (lib.attrValues files)));
      homes = lib.attrValues exampleLaptop.config.home-manager.users;
      beside =
        itsFiles exampleLaptop.config.environment.etc
        ++ lib.concatMap (
          home:
          itsFiles home.home.file
          ++ lib.optional (home.systemd.user.services ? calls-heard) "a home's own calls-heard unit"
        ) homes;
      # Each way a unit pulls another in, as an option and as written.
      pulling = {
        bindsTo = "BindsTo";
        requires = "Requires";
        requisite = "Requisite";
        wants = "Wants";
        partOf = "PartOf";
        upholds = "Upholds";
      };
      pulled = lib.filter (name: unit.${name} != [ ]) (lib.attrNames pulling);
      written = lib.filter (lib.flip lib.elem (lib.attrValues pulling)) (lib.attrNames unit.unitConfig);
      wrong =
        lib.optional (pulled ++ written != [ ])
          "it pulls in units by ${lib.concatStringsSep ", " (pulled ++ written)}"
        ++ lib.optional (unit.wantedBy != [ "default.target" ]) "the session doesn't alone want it"
        ++ lib.optional (
          unit.unitConfig.ConditionUser or null != "!@system"
        ) "it isn't kept from system accounts"
        ++ lib.optional (
          unit.serviceConfig.Restart or null != "always" || unit.unitConfig.StartLimitIntervalSec or null != 0
        ) "it may stop restarting"
        ++ lib.optional (
          conditions != [ ]
        ) "it may be kept from starting by ${lib.concatStringsSep ", " conditions}"
        ++ lib.optional (
          ending != [ ]
        ) "an exit status may end its restarts: ${lib.concatStringsSep ", " ending}"
        ++ lib.optional (
          stopping != [ ]
        ) "it may be stopped for good by ${lib.concatStringsSep ", " stopping}"
        ++ lib.optional (
          beside != [ ]
        ) "it's written beside its option, where this can't see: ${lib.concatStringsSep ", " beside}"
        ++ lib.optional (
          naming != [ starts ]
        ) "a switch doesn't only start it: ${lib.concatStringsSep "; " naming}";
    in
    holds "calls-heard-starts-in-each-persons-session-pulling-in-nothing"
      "calls-heard's unit is shaped wrong: ${lib.concatStringsSep "; " wrong}"
      (wrong == [ ]);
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
