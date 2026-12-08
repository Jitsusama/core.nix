# The checks of open-quests, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
  holds,
  lib,
  onLinux,
  pkgs,
  self,
  workstation,
  ...
}:
onLinux {
  # A pass lists each open quest with its unticked lines, each under its
  # heading with the lines that carry it on, cut where it runs long; lists
  # an ended quest by its id alone and counts an ended document's lines
  # apart; names a quest by its folder whatever its README claims; says of
  # a quest that keeps its documents home, by any word or by front matter
  # that can't be read, only how much it leaves open; withholds a title,
  # heading or line shaped like a secret; takes a box inside a fence as no
  # open line; lists what fits of a quest larger than a part and counts
  # the rest; lists the sessions its record calls active, a room's laid
  # over the README's; lays parts no larger than a part may be, named by
  # an index whose sizes and hashes they match, under the letter the last
  # pass didn't use, so a pass that stops midway leaves the last list
  # whole; reads again only a file that moved, a ticked box among them;
  # follows no link and waits on no pipe, naming in its index a quest it
  # can't read and counting a document; and fails where there are no
  # quests to read (tests/open-quests-test.py), as the command itself,
  # built.
  open-quests-lists-what-each-quest-leaves-open =
    pkgs.runCommandLocal "open-quests-lists-what-each-quest-leaves-open"
      { nativeBuildInputs = [ pkgs.python3 ]; }
      ''
        python3 ${./tests/open-quests-test.py} ${pkgs.callPackage ./package.nix { }}/bin/open-quests
        touch $out
      '';

  # A machine Joel writes code on that names a folder writes the list into
  # it each hour, in the background, under a bound on its memory and its
  # time, able to write that folder and its own state alone and reaching
  # no network, only where the account keeps quests, catching up on an
  # hour slept through, by a timer that starts with the account's others;
  # one that names none lays neither the unit nor the timer.
  open-quests-are-listed-each-hour =
    let
      named = account (bareNixos [
        self.nixosModules.workstation
        { home-manager.users.someone.jitsusama.open-quests.into = "/kept/ledger"; }
      ]);
      unnamed = (account workstation).systemd.user;
      inherit (named.systemd.user) services timers;
      line = toString services.open-quests.Service.ExecStart;
    in
    holds "open-quests-are-listed-each-hour"
      "A workstation's account that names a folder for the list of open quests doesn't write it there each hour from the account's quests, fails each hour where the account keeps none, writes it outside background.slice or with no bound on its memory or its time, can write more of the account's than that folder and its own state, reaches a network, misses an hour slept through, or has a timer nothing starts; or one that names none lays the unit or the timer all the same."
      (
        services.open-quests.Service.Slice == "background.slice"
        && services.open-quests.Service.MemoryHigh == "256M"
        && services.open-quests.Service.RuntimeMaxSec == "5min"
        &&
          services.open-quests.Unit.ConditionPathExists
          == "${named.xdg.dataHome}/pi/agentic-harness.pi/quest-workflow/quests"
        && services.open-quests.Service.ProtectHome == "read-only"
        &&
          services.open-quests.Service.ReadWritePaths == [
            "-/kept/ledger"
            "%S/open-quests"
          ]
        && services.open-quests.Service.StateDirectory == "open-quests"
        && services.open-quests.Service.StateDirectoryMode == "0700"
        && services.open-quests.Service.PrivateNetwork
        && services.open-quests.Service.PrivateUsers
        && lib.hasInfix " write --quests ${named.xdg.dataHome}/pi/agentic-harness.pi/quest-workflow/quests --into /kept/ledger --seen %S/open-quests/seen.json" line
        && timers.open-quests.Timer.OnCalendar == "*:10"
        && timers.open-quests.Timer.Persistent
        && timers.open-quests.Install.WantedBy == [ "timers.target" ]
        && !(unnamed.services ? open-quests)
        && !(unnamed.timers ? open-quests)
      );
}
