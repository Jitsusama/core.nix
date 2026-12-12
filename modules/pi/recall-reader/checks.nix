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
in
onLinux {
  # The reader, as core builds it from the harness's source, run by the
  # words a node is handed, loads and answers a search from a log.
  pi-recall-reader-answers = pkgs.runCommandLocal "pi-recall-reader-answers" { } ''
    ${lib.getExe pkgs.bash} ${./answers.sh} \
      ${lib.escapeShellArgs (pkgs.callPackage ./package.nix { }).words}
    touch $out
  '';
}
// {
  # pi tells mycelium its reader on a Linux machine in a realm, each
  # path by its store path so the switch warns of nothing, and the home
  # realm's node is started with it; a machine's own word wins, none
  # included; and a machine in no realm, a Mac, and a machine that
  # names another mycelium for its nodes are told none.
  pi-hands-mycelium-its-reader =
    let
      # A machine's account with `home` added to it.
      given =
        machine: home:
        account (machine.extendModules { modules = [ { home-manager.users.someone = home; } ]; });
      on = machine: settings: given machine { jitsusama.mycelium = settings; };
      inRealm = {
        realm = "home";
      };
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
