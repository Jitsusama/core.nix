# pain-points names, every ten minutes, the interactions with the
# launcher, pi and Chrome that slowed Joel most today (src/main.rs says
# how), in $XDG_STATE_HOME/pain-points/<local day>.jsonl, so the day's
# health can say what slowed him down without anyone watching for it. It
# reads what he typed to pi, and when and how he visited pages in Chrome,
# so it can reach no network and write nowhere but its own state; what he
# typed is never written or sent, and no page is ever read. It's built for
# Linux alone, so it never reads a work laptop's pi logs or Chrome.
#
# `pain-points hear`, its listener, runs every five minutes beside it and
# is the one part that keeps his words: it hears what hurt him in each pi
# session he typed in, keeps each pain in its own state, and sends it as a
# finding to the cell that was working on it through the machine's
# mycelium socket alone (src/hear.rs says how), though a send's words sit
# in mycelium's command line while it runs. A pain no live cell of its own
# takes, said to the void, in a session that has ended or in a window he
# opened himself on this machine, which is sent no question, goes with his
# words to a live holder of its subject that the subject's hub names, and
# only with no hub to take it to the fallback routes.json names. A pain
# said in a cell routes.json's `apart` names goes to that cell alone, and
# to no one once it has ended; the ledgers' keeper never hears of it. A
# build older than `apart` refuses a routes.json naming it, so take it out
# before rolling back. The keeper routes.json names is sent no note of a
# pain an owner was sent, and is asked only to steer one heard too late
# for its owner; a `told` key there is still taken and read for nothing.
# It reads the misses ledger, never the asks list beside it; a build that
# still read that list took a pain alike to one of its open lines as
# carried and sent it to no one, so move asks.jsonl aside before rolling
# back to one. It writes into the misses ledger a line for each pain it
# sent but those kept apart, with his words, kept until its fix runs, and
# into the harness's needs folder a need for each pain put to a hub, holding the
# subject's words and never his; it never sends to the void, and sends
# and writes nothing until routes.json, beside its state, names who it
# sends as. On a listener that was set up, routes.json gone, unread or naming
# no one to send as can't say which cells are kept apart, so its hour then
# quotes and names nothing, keeping its counts, and a pain first heard then
# is sent, named and ledgered nowhere until a run that sends places its
# session. A listener was set up once a run found a routes.json, whole or
# not: that run lays the file was-set-up beside it, kept for good, so
# routes.json taken away fails each run until it is put back; to stand a
# listener down, take was-set-up and heard.jsonl away with it. A build
# older than this one keeps no word of a pain it hasn't placed, so mend
# routes.json before rolling back past it. It reads the mesh's messages
# for who took each pain up, and asks git, of the core cadence keeps
# fetched, whether the landing that answered one is in the core
# integration last switched to.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  package = pkgs.callPackage ./package.nix { };
  realm = config.home.sessionVariables.MYCELIUM_REALM or null;
  # The harness's needs folder, under the state folder, where hear keeps
  # each pain it put to a hub.
  needs = "pi/agentic-harness.pi/mesh-workflow/needs";
in
{
  home.packages = [ package ];

  # Made at login, so hear's first run can write there before any pi
  # session has made it. Its lines say what one session needed of
  # another, so only his account reads it. The harness names no mode of
  # its own, and runs as his account, so this one costs it nothing.
  systemd.user.tmpfiles.rules = [ "d ${config.xdg.stateHome}/${needs} 0700 - - -" ];

  systemd.user.services.pain-points = {
    Unit.Description = "Names the launcher's, pi's and Chrome's interactions that slowed Joel most today";
    Service = {
      Type = "oneshot";
      ExecStart = lib.concatStringsSep " " [
        (lib.getExe package)
        "read"
        "--journalctl ${pkgs.systemd}/bin/journalctl"
        "--date ${pkgs.coreutils}/bin/date"
      ];
      # It reads what's new in a few records each run, and nothing waits
      # on it.
      Slice = "background.slice";
      StateDirectory = "pain-points";
      # Both units share the folder, and systemd sets its mode as each
      # starts, so read keeps it as closed as hear does.
      StateDirectoryMode = "0700";
      ProtectHome = "read-only";
      ReadWritePaths = "%S/pain-points";
      # A user unit can't hold IP filters, so a network namespace of its
      # own is what keeps it off the network.
      PrivateNetwork = true;
      # A day's first read passes a gigabyte or more of pi's logs through
      # the page cache, charged to this unit; past this, the kernel takes
      # those pages back first rather than what Joel is using.
      MemoryHigh = "128M";
    };
  };

  systemd.user.services.pain-hear = {
    Unit.Description = "Hears what hurt Joel in his pi sessions and sends each pain to its owner";
    Service = {
      Type = "oneshot";
      ExecStart = lib.concatStringsSep " " [
        (lib.getExe package)
        "hear"
        # The account's own mycelium, the one its node and sessions run.
        "--mycelium ${config.home.profileDirectory}/bin/mycelium"
        "--date ${pkgs.coreutils}/bin/date"
        "--git ${lib.getExe pkgs.git}"
      ];
      # Findings go to the realm his sessions are in.
      Environment = lib.optional (realm != null) "MYCELIUM_REALM=${toString realm}";
      Slice = "background.slice";
      StateDirectory = "pain-points";
      # What it keeps holds his own words, so only his account reads it.
      StateDirectoryMode = "0700";
      ProtectHome = "read-only";
      # The misses ledger's folder, where it writes each pain it sent, and
      # the harness's needs folder, where it keeps each pain it put to a
      # hub. Login makes that one; should a run start before it is made,
      # the unit still starts, its write a trouble said.
      ReadWritePaths = [
        "%S/pain-points"
        "-%S/mission"
        "-%S/${needs}"
      ];
      # The mycelium's socket is a file under the runtime folder, which a
      # network namespace of its own leaves reachable while keeping it off
      # every network.
      PrivateNetwork = true;
      # A first run reads a day of pi's logs a line at a time; past this,
      # the kernel takes those pages back first.
      MemoryHigh = "256M";
      # A run ends in seconds; one held past this by a node that never
      # answers is stopped before the next is due, five minutes on. The
      # run ends its sends by SENDS_END and its asks of git by ASKS_END,
      # three minutes and three and a half in, so it writes what it heard
      # inside this. Those are fixed in the Rust, not read from here, so
      # shortening this means shortening them too; pain-points' tests read
      # this line and fail when they no longer fit.
      TimeoutStartSec = "4min";
    };
  };

  systemd.user.timers.pain-hear = {
    Unit.Description = "Hears what hurt Joel in his pi sessions, every five minutes";
    Timer.OnCalendar = "*:0/5";
    Install.WantedBy = [ "timers.target" ];
  };

  systemd.user.timers.pain-points = {
    Unit.Description = "Names what slowed Joel most in the launcher, pi and Chrome, every ten minutes";
    Timer.OnCalendar = "*:0/10";
    Install.WantedBy = [ "timers.target" ];
  };
}
