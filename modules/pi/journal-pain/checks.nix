# The checks of a journal line saying a program's pain, which pi's
# checks.nix gathers beside its own, kept apart since they change with
# default.nix and the script it runs, beside it.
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
let
  # What the Linux workstation's account runs to follow its journal.
  follower = (account workstation).systemd.user.services.pi-journal-pain;
  # A unit's value, which the account's module may hold as a list of one.
  one = value: lib.head (lib.toList value);
  ran = lib.splitString " " (one follower.Service.ExecStart);
  rows = import ./lines.nix;
  # Whether a row is one the count takes and its source still writes:
  # a program the count can name, a kind of pain, words of a length the
  # count keeps with no digit in them, and every word it looks for
  # written, on one line, in the file it names.
  sound =
    row:
    builtins.match "[A-Za-z0-9_.][A-Za-z0-9_.-]{0,59}" row.program != null
    && lib.elem row.kind [
      "failed"
      "refused"
    ]
    && builtins.match "[^0-9\n]{1,160}" row.words != null
    && row.holds != [ ]
    && lib.all (held: held != "" && lib.hasInfix held (builtins.readFile row.said)) row.holds;
in
# They read the Linux workstation's own units, which a Mac can't evaluate.
onLinux {
  # One unit of the account's follows its journal for as long as its
  # session lasts, in the background, begun again a minute after it ends,
  # given the count's script, journalctl and the table, only where the
  # harness's count is installed; and a Mac gets none.
  pi-has-a-journal-line-say-a-pain =
    holds "pi-has-a-journal-line-say-a-pain"
      "The unit that says the journal's pains into the harness's count isn't wanted by the account's session, runs outside background.slice, isn't begun again a minute after it ends, isn't given the count's script, journalctl and the table, runs where the harness has no count, or a Mac is given one."
      (
        follower.Install.WantedBy == [ "default.target" ]
        && follower.Service.Slice == "background.slice"
        && follower.Service.Restart == "always"
        && follower.Service.RestartSec == "1min"
        && lib.length ran == 4
        && lib.hasSuffix "/bin/pi-journal-pain" (lib.elemAt ran 0)
        && lib.hasSuffix "/current/scripts/own-pain.ts" (lib.elemAt ran 1)
        && one follower.Unit.ConditionPathExists == lib.elemAt ran 1
        && lib.hasSuffix "/bin/journalctl" (lib.elemAt ran 2)
        && lib.hasSuffix "-pi-journal-pain-lines.json" (lib.elemAt ran 3)
        && !((account macWorkstation).systemd.user.services ? pi-journal-pain)
      );

  # Each line the table reads as a pain is one the count takes and the
  # source it names still writes, so a line reworded in a program's
  # source fails here rather than being read by nothing from then on.
  pi-reads-lines-their-programs-still-write =
    holds "pi-reads-lines-their-programs-still-write"
      "A row of modules/pi/journal-pain/lines.nix names a program or a kind the count doesn't take, tells it words that are empty, too long or hold a digit, looks for no words, or looks for words the source file it names no longer writes on one line."
      (lib.all sound rows);

  # The program the unit runs is held to each case in hears-a-pain.sh,
  # with a stand-in count and journalctl: which lines it says and under
  # what name, which it passes over, where it begins, how often it says
  # one pain, and that the count failing fails nothing.
  pi-hears-a-pain-in-the-journal = pkgs.runCommandLocal "pi-hears-a-pain-in-the-journal" { } ''
    ${lib.getExe pkgs.bash} ${./hears-a-pain.sh} ${lib.elemAt ran 0}
    touch $out
  '';
}
