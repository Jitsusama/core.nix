# The checks of the reader pi hands mycelium for a search of what a
# machine's sessions wrote (package.nix, home.nix).
{
  account,
  holds,
  lib,
  macWorkstation,
  onLinux,
  pkgs,
  workstation,
  ...
}:
onLinux {
  # The reader, as core builds it from the harness's source, run by the
  # words a node is handed, loads and answers a search from a log.
  pi-recall-reader-answers = pkgs.runCommandLocal "pi-recall-reader-answers" { } ''
    ${pkgs.lib.getExe pkgs.bash} ${./answers.sh} \
      ${lib.escapeShellArgs (pkgs.callPackage ./package.nix { }).words}
    touch $out
  '';
}
// {
  # pi tells mycelium its reader on a Linux machine in a realm, each
  # path by its store path so the switch warns of nothing, and the home
  # realm's node is started with it; a machine's own word wins, none
  # included; and a machine in no realm and a Mac are told none.
  pi-hands-mycelium-its-reader =
    let
      on =
        machine: settings:
        account (
          machine.extendModules {
            modules = [ { home-manager.users.someone.jitsusama.mycelium = settings; } ];
          }
        );
      inRealm = {
        realm = "home";
      };
      inherit ((workstation.pkgs.callPackage ./package.nix { })) words;
      own = [ "${builtins.storeDir}/a-reader/bin/reader" ];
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
      "pi doesn't hand a Linux machine's home realm's node the store's own reader of its sessions' logs, the switch warns of it, a machine's own word loses to pi's, or a machine in no realm or a Mac is told one."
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
      );
}
