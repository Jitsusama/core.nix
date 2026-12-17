# A program that can't name the harness says its own pain by a line in
# the journal. The harness keeps a count of the pains a machine meets, and
# takes a program's own by one command (its scripts/own-pain.ts). A unit
# of the account's runs that command itself (unit-pain/). The portal, the
# node and the launcher's daemon can't: each is core's, may name nothing
# built on it, and runs where no harness may be laid. So the door for them
# is one they already have. A line they write to the journal is a pain
# where it carries OWN_PAIN=failed or OWN_PAIN=refused and, in
# OWN_PAIN_WORDS, the fixed words of what happened; its name in the count
# is its SYSLOG_IDENTIFIER. One unit follows the account's journal for
# those lines and says each into the count (heard.sh), so a program gains
# two fields and no dependency, and what it says in MESSAGE stays its own.
# A program that writes plain lines and speaks no fields, as the node
# does, changes nothing at all: lines.nix names the lines it already
# writes that are pains, and the unit reads those as they are said.
# A line with the fields written from one of the slices pi's sessions
# and their jobs run in (host.nix, modules/slices) is passed over: a
# session's commands are fenced from where the count is kept, and the
# journal must not be a way round that.
# Only the account's journal: what root's programs write is kept in none
# of the account's counts yet. The unit names no realm, so a line is kept
# in the home realm's count. It starts with the account's session where
# the harness is laid by then, and where it isn't, at the next start of
# the session or switch of the home. A Mac, with no journal, gets none.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  harness = config.jitsusama.pi-packages.harness.install;
  # The table as the unit's program reads it: the slices the sessions run
  # in, and each row's writer, words and what the count is told, without
  # the source file checks.nix holds it to.
  lines = pkgs.writeText "pi-journal-pain-lines.json" (
    builtins.toJSON {
      sessions = [
        "agents"
        "jobs"
      ];
      lines = map (row: removeAttrs row [ "said" ]) (import ./lines.nix);
    }
  );
  heard = pkgs.writeShellApplication {
    name = "pi-journal-pain";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.jq
      pkgs.nodejs
    ];
    text = builtins.readFile ./heard.sh;
  };
in
{
  config = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
    systemd.user.services.pi-journal-pain = {
      Unit = {
        Description = "Says into the machine's count the pains its programs write to the journal";
        ConditionPathExists = "${harness}/current/scripts/own-pain.ts";
      };
      Service = {
        ExecStart = lib.concatStringsSep " " [
          (lib.getExe heard)
          "${harness}/current/scripts/own-pain.ts"
          (lib.getExe' pkgs.systemd "journalctl")
          "${lines}"
          "${./pain-of.jq}"
        ];
        # Beneath what Joel uses: it sleeps on the journal, and a pain
        # starts a node that reads the count's files.
        Slice = "background.slice";
        # The journal's follower ends when the journal is rotated away
        # under it or can't be read. It begins again after the last pain
        # it handled, a minute on so a journal that can't be read isn't
        # asked without end.
        Restart = "always";
        RestartSec = "1min";
      };
      Install.WantedBy = [ "default.target" ];
    };
  };
}
