# The checks of the reader pi hands mycelium for a search of what a
# machine's sessions wrote (package.nix, home.nix). That the node core's
# lock names, started with it, answers a recall over its socket is
# vm-the-locked-node-recalls-by-pi-s-reader's (tests/vm/admin).
{
  account,
  holds,
  macWorkstation,
  onLinux,
  pkgs,
  self,
  workstation,
  ...
}:
let
  inherit (pkgs) lib;
  # A machine's account with `home` added to it.
  given =
    machine: home:
    account (machine.extendModules { modules = [ { home-manager.users.someone = home; } ]; });
  on = machine: settings: given machine { jitsusama.mycelium = settings; };
  inRealm = {
    realm = "home";
  };
  # The link a home lays to the reader among its packages, where its
  # system lays them: none where it lays no link.
  laid = home: lib.filter (build: (build.name or null) == "pi-recall-reader-laid") home.home.packages;
  # Where the system lays that link for the account.
  link = "/etc/profiles/per-user/someone/share/mycelium/readers/recalls";
  # And the link to the reader of one session's entries.
  entriesLink = "/etc/profiles/per-user/someone/share/mycelium/readers/entries";
in
onLinux {
  # The reader, as core builds it from the harness's source, run by the
  # words a node is handed, loads and answers a search from a log; and
  # so does the link a home lays to it among its packages, gathered by
  # the paths the system links as it gathers an account's, which a node
  # handed the link runs. The same of the reader of one session's
  # entries, by its words and by its link: it says a log's header, its
  # entries and that it is caught up.
  pi-recall-reader-answers =
    let
      gathered = pkgs.buildEnv {
        name = "pi-recall-reader-gathered";
        paths = laid (on workstation inRealm);
        inherit (workstation.config.environment) pathsToLink;
      };
    in
    pkgs.runCommandLocal "pi-recall-reader-answers" { } ''
      ${lib.getExe pkgs.bash} ${./answers.sh} \
        ${lib.escapeShellArgs (pkgs.callPackage ./package.nix { }).words}
      ${lib.getExe pkgs.bash} ${./answers.sh} ${gathered}/share/mycelium/readers/recalls
      ${lib.getExe pkgs.bash} ${./says.sh} \
        ${lib.escapeShellArgs (pkgs.callPackage ./package.nix { }).entriesWords}
      ${lib.getExe pkgs.bash} ${./says.sh} ${gathered}/share/mycelium/readers/entries
      touch $out
    '';
}
// {
  # A machine that says its node's reader itself says pi's by the link
  # its system lays to it, one word that names no store path, so a
  # change to the harness moves the reader and no word of the node: on
  # Linux and on a Mac the home lays the link among its packages and
  # `jitsusama.pi.recallReader` names where the system lays it, a
  # machine handing its node that is warned of nothing and its node is
  # started with it, and a home that can't ask its system lays none and
  # is given the reader's own words, each path its store path. The same
  # holds of the reader of one session's entries, which the same link
  # farm lays beside it and `jitsusama.pi.recordReader` names, and
  # which pi hands no node by itself.
  pi-lays-its-reader-by-a-link =
    let
      inherit ((workstation.pkgs.callPackage ./package.nix { })) words entriesWords;
      offered = home: home.jitsusama.pi.recallReader;
      entriesOffered = home: home.jitsusama.pi.recordReader;
      # A machine in the realm that hands its node what pi offers.
      handing =
        machine:
        given machine (
          { config, ... }:
          {
            jitsusama.mycelium = inRealm // {
              recallsWith = config.jitsusama.pi.recallReader;
              entriesWith = config.jitsusama.pi.recordReader;
            };
          }
        );
      # A Linux machine whose home asks its system nothing.
      alone = account (
        workstation.extendModules {
          modules = [
            { home-manager.users.someone.jitsusama.mycelium = inRealm; }
            (
              { config, ... }:
              {
                home-manager.extraSpecialArgs.osConfig = removeAttrs config [ "home-manager" ];
              }
            )
          ];
        }
      );
      warned =
        home:
        lib.filter (
          warning: lib.hasInfix "recallsWith" warning || lib.hasInfix "entriesWith" warning
        ) home.warnings;
      said = lib.escapeShellArg (builtins.toJSON [ link ]);
      entriesSaid = lib.escapeShellArg (builtins.toJSON [ entriesLink ]);
    in
    holds "pi-lays-its-reader-by-a-link"
      "A home whose system links its account's packages, on Linux or on a Mac, doesn't lay a link to pi's reader of its sessions' logs among them, or one to its reader of one session's entries, or doesn't offer the path the system lays each at as the one word of jitsusama.pi.recallReader and of jitsusama.pi.recordReader, a machine handing its node those words is warned of one or its node isn't started with them, pi hands a node a reader of entries by itself, or a home that can't ask its system lays a link or is offered other than each reader's own words by their store paths."
      (
        offered (on workstation inRealm) == [ link ]
        && offered (on macWorkstation inRealm) == [ link ]
        && lib.length (laid (on workstation inRealm)) == 1
        && lib.length (laid (on macWorkstation inRealm)) == 1
        && warned (handing workstation) == [ ]
        && warned (handing macWorkstation) == [ ]
        && lib.hasInfix " --recalls-with ${said} " (
          toString (handing workstation).systemd.user.services.mycelium.Service.ExecStart
        )
        &&
          lib.elem (builtins.toJSON [ link ])
            (handing macWorkstation).launchd.agents.mycelium.config.ProgramArguments
        && laid alone == [ ]
        && offered alone == words
        && entriesOffered (on workstation inRealm) == [ entriesLink ]
        && entriesOffered (on macWorkstation inRealm) == [ entriesLink ]
        && lib.hasInfix " --entries-with ${entriesSaid} " (
          toString (handing workstation).systemd.user.services.mycelium.Service.ExecStart
        )
        &&
          lib.elem (builtins.toJSON [ entriesLink ])
            (handing macWorkstation).launchd.agents.mycelium.config.ProgramArguments
        && (on workstation inRealm).jitsusama.mycelium.entriesWith == null
        && entriesOffered alone == entriesWords
        && lib.hasSuffix "/scripts/pi-record.ts" (lib.last entriesWords)
      );

  # pi tells mycelium its reader on a Linux machine in a realm, each
  # path by its store path so the switch warns of nothing, and the home
  # realm's node is started with it; a machine's own word wins, none
  # included; and a machine in no realm, a Mac, and a machine that
  # names another mycelium for its nodes are told none.
  pi-hands-mycelium-its-reader =
    let
      inherit ((workstation.pkgs.callPackage ./package.nix { })) words;
      own = [ "${builtins.storeDir}/a-reader/bin/reader" ];
      # A Linux machine in the realm whose node is built from `input`.
      from =
        input: settings:
        given workstation {
          disabledModules = [ (toString ../../mycelium/home.nix) ];
          imports = [ (lib.modules.importApply ../../mycelium/home.nix { mycelium = input; }) ];
          jitsusama.mycelium = inRealm // settings;
        };
      # One that names another mycelium for its nodes (`nodeFrom`): the
      # same source, so it reads the flag, yet not the one this
      # repository holds.
      another =
        settings:
        given workstation {
          jitsusama.mycelium = inRealm // { nodeFrom = self.lib.mycelium; } // settings;
        };
      # One built in this repository's place whose source names no such
      # flag, as this repository's never is, so each half of the bar is
      # held apart.
      flagless = from (self.lib.mycelium // { outPath = ../../mycelium/tests/stale-mycelium/without; });
      told = on workstation inRealm;
      started = home: toString home.systemd.user.services.mycelium.Service.ExecStart;
      hands = lib.hasInfix " --recalls-with ";
      # The words as the unit says them, as text alone: a word to look
      # for may carry no store path of its own.
      said = builtins.unsafeDiscardStringContext (lib.escapeShellArg (builtins.toJSON words));
      warned = home: lib.filter (lib.hasInfix "recallsWith") home.warnings;
      inStore = word: !lib.hasInfix "/" word || lib.hasPrefix "${builtins.storeDir}/" word;
      reader = home: home.jitsusama.mycelium.recallsWith;
    in
    holds "pi-hands-mycelium-its-reader"
      "pi doesn't hand a Linux machine's home realm's node the store's own reader of its sessions' logs, the switch warns of it, a machine's own word loses to pi's, or a machine in no realm, a Mac or one that names another mycelium for its nodes is told one."
      (
        reader told == words
        && lib.length words == 3
        && lib.all inStore words
        && lib.hasSuffix "/scripts/pi-recall.ts" (lib.last words)
        && warned told == [ ]
        && lib.hasInfix " --recalls-with ${said} " (started told)
        && reader (on workstation { }) == null
        && reader (on workstation (inRealm // { recallsWith = null; })) == null
        && !(hands (started (on workstation (inRealm // { recallsWith = null; }))))
        && reader (on workstation (inRealm // { recallsWith = own; })) == own
        && reader (on macWorkstation inRealm) == null
        && reader (another { }) == null
        && !(hands (started (another { })))
        && warned (another { }) == [ ]
        &&
          reader (another {
            recallsWith = own;
          }) == own
        && reader (flagless { }) == null
      );
}
