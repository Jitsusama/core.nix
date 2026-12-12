# The checks of lock-follows, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
  holds,
  lib,
  onLinux,
  pkgs,
  self,
  ...
}:
onLinux {
  # lock-follows runs against a bare origin, an upstream git reaches in
  # GitHub's place, and stand-ins for gh, nix, merge-net and nix-offload
  # (lock-follows-test.sh):
  # up to date it does nothing; behind it opens one draft pull request
  # locking mycelium alone, each upstream subject in a code span so a
  # "Fixes #12" closes nothing; behind with that one open it does
  # nothing; a newer upstream, after main moved on, opens the newer and
  # replaces the older draft, naming it, commenting, closing, then
  # deleting its branch; the newest replaces none of an older whose lock
  # commit someone amended (another input's rev, or its message), one
  # marked ready, another input's or a fork's, keeping each branch; a rev
  # whose draft was closed by hand isn't opened again or pushed over, nor
  # once its branch is deleted; a branch of its name holding the tool's
  # commit with someone's file amended in is left as taken; a failed
  # create ends it non-zero, and the next run opens on the branch already
  # pushed, a fork's closed draft of that name declining nothing; a
  # failed close leaves the older open, its branch kept; a refused delete
  # leaves the olders closed, their branches kept, and says so; a
  # failed listing or fetch ends it with 75, its line written; and given
  # a green ref it does nothing while the ref is missing, off the branch
  # followed, merged into it from the side, at or behind main's lock, or
  # while main's lock is off upstream's main; opens ready locking the green
  # commit with the move in full on a line of its own, replacing its own
  # older draft and its own ready one moving from a rev main no longer
  # locks; waits on its own ready one, says it's stuck past two hours and
  # ends 1, and replaces it once a hand moves main's lock under it;
  # stops before pushing, naming the step, when nix moves more than the
  # rev; and given --merge too, lands its own open ready one: it waits,
  # saying why, with no merge-net on its PATH, with its gate failed, run
  # once for a head and naming the mark to remove and how it ended,
  # with subtests needs names for a hand, with a needs line naming no
  # tests, with a VM test failed, and with ready refusing a head whose
  # gate passed, gated no more and naming its mark; tries next run a
  # gate that found nowhere to run or no builder answered, and four
  # times one whose command wasn't found or a signal ended, or a VM
  # test nix-offload's own fault ended, then marks the head as failed;
  # gates again a head an older tool marked with no words; merges it at
  # its head
  # once its gate, the VM test needs names and ready pass, saying both
  # revs and a line for the person, the one it waited on while green
  # moved on too; says a refused merge and merges on the next run with
  # no gate run again; merges none whose lock writes a revCount too,
  # whose node's repo moved, or whose rev is past the green it now
  # follows; and takes no --merge without --ready.
  lock-follows-opens-one-change-per-rev =
    pkgs.runCommandLocal "lock-follows-opens-one-change-per-rev"
      {
        nativeBuildInputs = [
          pkgs.bash
          pkgs.git
          pkgs.jq
        ];
      }
      ''
        mkdir work
        cd work
        bash ${./lock-follows-test.sh} ${lib.getExe (pkgs.callPackage ./package.nix { })}
        touch $out
      '';

  # An account importing lock-follows and naming an input runs it every
  # 15 minutes in the background, catching up on a quarter slept
  # through, for that input alone, following its upstream's green branch
  # with ready pull requests it lands itself, stopped after three hours,
  # as a gate takes; one saying it merges none, or opens drafts, is
  # given no --merge and stopped after 10 minutes; one naming no input,
  # as by default, is given no unit and no timer.
  lock-follows-runs-every-quarter-hour =
    let
      importing =
        settings:
        account (bareNixos [
          self.nixosModules.workstation
          {
            home-manager.users.someone.imports = [
              self.homeModules.lock-follows
              settings
            ];
          }
        ]);
      naming = {
        jitsusama.lock-follows.inputs = [ "some-input" ];
      };
      followed = importing naming;
      service = followed.systemd.user.services.lock-follows.Service;
      serviceOf =
        settings:
        (importing (lib.recursiveUpdate naming settings)).systemd.user.services.lock-follows.Service;
      unmerged = serviceOf { jitsusama.lock-follows.merge = false; };
      drafted = serviceOf { jitsusama.lock-follows.ready = false; };
      unnamed = (importing { }).systemd.user;
      endsWith = suffix: service: lib.all (lib.hasSuffix suffix) (lib.toList service.ExecStart);
      timer = followed.systemd.user.timers.lock-follows.Timer;
    in
    holds "lock-follows-runs-every-quarter-hour"
      "lock-follows runs other than every 15 minutes, misses a quarter slept through, runs outside background.slice, runs past three hours, follows more than the input named, follows other than its green branch with ready pull requests it merges itself by default, is given --merge or over 10 minutes where it merges none or opens drafts, or makes a unit or a timer where no input is named."
      (
        timer.OnCalendar == "*:0/15"
        && timer.Persistent
        && service.Slice == "background.slice"
        && service.TimeoutStartSec == "3h"
        && endsWith " --green refs/heads/green --ready --merge -- some-input" service
        && unmerged.TimeoutStartSec == "10min"
        && endsWith " --green refs/heads/green --ready -- some-input" unmerged
        && drafted.TimeoutStartSec == "10min"
        && endsWith " --green refs/heads/green -- some-input" drafted
        && !(unnamed.services ? lock-follows)
        && !(unnamed.timers ? lock-follows)
      );
}
