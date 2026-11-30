# What's wrong with calls-heard's unit in a machine's configuration, one
# sentence each, for the check in checks.nix, which reads the example
# laptop, one with every stopping shape planted in it and one with right
# shapes in systemd's other spellings: an empty list when it's shaped
# right. modules/shaper's nixos.nix says why each part is so.
{ lib }:
config:
let
  unit = config.systemd.user.services.calls-heard;
  # NixOS gives every session's activation fragments as one script, each
  # between lines naming it: a comment above it and a printf saying it
  # failed. Every other line naming calls-heard, with its .service or
  # without, is a fragment's own.
  inherit (config.system.userActivationScripts) script;
  starts = "${config.systemd.package}/bin/systemctl --user --no-block start calls-heard.service || true";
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
  # restarts nothing a job stopped, and a unit it takes its stop from stops
  # it alike; one stopped when unneeded, or that refuses a start by hand,
  # the switch's own start among them, is as stopped. Conflicting with the
  # manager's own end, as units here habitually do, stops it only then.
  # systemd splits a list on any run of spaces and tabs. It reads a
  # boolean in any case, as 1, yes, y, true, t or on, or 0, no, n, false,
  # f or off, line by line, the last it can read winning; a line it can't
  # read it skips, keeping the one before. NixOS copies the conflicts
  # option into unitConfig.Conflicts, so that is read alone.
  managersEnd = [
    "shutdown.target"
    "exit.target"
  ];
  words =
    value:
    lib.filter (word: lib.isString word && word != "") (
      lib.concatMap (part: builtins.split "[[:space:]]+" (toString part)) (lib.toList value)
    );
  conflicting = lib.subtractLists managersEnd (words (unit.unitConfig.Conflicts or [ ]));
  trues = [
    "1"
    "yes"
    "y"
    "true"
    "t"
    "on"
  ];
  falses = [
    "0"
    "no"
    "n"
    "false"
    "f"
    "off"
  ];
  # Each line as systemd would read it, a Nix boolean as NixOS writes it.
  asText = line: if lib.isBool line then lib.boolToString line else toString line;
  # A key that isn't set reads as systemd's own default, no.
  said = key: lib.toList (unit.unitConfig.${key} or [ ]);
  lines = key: map (line: lib.toLower (lib.trim (asText line))) (said key);
  readable = line: lib.elem line (trues ++ falses);
  turnedOn = key: lib.elem (lib.last ([ "no" ] ++ lib.filter readable (lines key))) trues;
  unreadable = key: !lib.all readable (lines key);
  # Another service stops it too, by conflicting with it or passing it its
  # own stop, whether a system's user service or a home's. A target,
  # socket or timer could as well, and isn't read yet.
  stopsIt = values: lib.elem "calls-heard.service" (lib.concatMap words values);
  rivals =
    lib.attrNames (
      lib.filterAttrs (
        name: other:
        name != "calls-heard"
        && stopsIt [
          (other.unitConfig.Conflicts or [ ])
          (other.unitConfig.PropagatesStopTo or [ ])
        ]
      ) config.systemd.user.services
    )
    ++ lib.concatMap (
      home:
      lib.attrNames (
        lib.filterAttrs (
          _: other:
          stopsIt [
            (other.Unit.Conflicts or [ ])
            (other.Unit.PropagatesStopTo or [ ])
          ]
        ) home.systemd.user.services
      )
    ) homes;
  stopping =
    lib.optional (conflicting != [ ]) "conflicts with ${lib.concatStringsSep ", " conflicting}"
    ++ lib.filter turnedOn [
      "StopWhenUnneeded"
      "RefuseManualStart"
    ]
    # A skipped line keeps whatever an earlier one said, so it's refused
    # whether or not that was a yes: nobody writes one on purpose.
    ++ map (key: "${key} holds a line systemd skips") (
      lib.filter unreadable [
        "StopWhenUnneeded"
        "RefuseManualStart"
      ]
    )
    ++ lib.optional (unit.unitConfig ? StopPropagatedFrom) "StopPropagatedFrom"
    ++ map (name: "${name}, which stops it") rivals;
  # The rest reads the NixOS option, so a unit or drop-in written beside
  # it, in the system's files or a home's, would add what's refused here
  # unseen. Each file is matched where it's written, as its own unit or a
  # drop-in of it or of the calls- prefix systemd also reads.
  itsFiles =
    files:
    lib.filter (
      target:
      lib.hasInfix "systemd/user/calls-heard.service" target
      || lib.hasInfix "systemd/user/calls-.service.d" target
    ) (map (file: file.target) (lib.filter (file: file.enable) (lib.attrValues files)));
  homes = lib.attrValues config.home-manager.users;
  beside =
    itsFiles config.environment.etc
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
in
# A unit switched off is written as a link to /dev/null, so it never
# starts.
lib.optional (!unit.enable) "it's masked, so it never starts"
++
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
) "it may be stopped for good by ${lib.concatStringsSep "; " stopping}"
++ lib.optional (
  beside != [ ]
) "it's written beside its option, where this can't see: ${lib.concatStringsSep ", " beside}"
++ lib.optional (
  naming != [ starts ]
) "a switch doesn't only start it: ${lib.concatStringsSep "; " naming}"
