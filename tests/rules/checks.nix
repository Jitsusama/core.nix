# The rules held over every file, run on this repository with its waiting
# lists, each a folder of a file an entry that waiting.nix reads, which
# checks.nix gathers with every other folder's; README.md beside this says
# what each rule holds.
#
# Long because commands-agree's list of every command it runs, with the
# package each is built from, is most of it, and it stays one list until
# issue #7793 gives each command a file of its own.
{
  exampleLaptop,
  nix-darwin,
  treefmtSettings,
  onLinux,
  pkgs,
  self,
  ...
}:
let
  # Read as a machine repository reads its own, so what core gives it for
  # that is what every list here passes through.
  waitingLists = self.lib.waitingLists pkgs;
  # Held counts as held-counts.nix might be edited, each with what it
  # should be read as: the day each figure was set on, or refused.
  dated = import ./held-counts-name-their-days.nix;
  takes = counts: (builtins.tryEval (builtins.deepSeq (dated counts) true)).success;
  plantedCounts = {
    dated = {
      held.duplicated-lines = 10;
      setOn.duplicated-lines = "2026-12-02";
    };
    leap-days = {
      held = {
        duplicated-lines = 10;
        suppressions = 5;
        vm-test-lines = 3;
      };
      setOn = {
        duplicated-lines = "2028-02-29";
        suppressions = "2000-02-29";
        vm-test-lines = "2026-11-30";
      };
    };
    no-leap-day = {
      held.duplicated-lines = 10;
      setOn.duplicated-lines = "2026-02-29";
    };
    no-leap-day-a-century = {
      held.duplicated-lines = 10;
      setOn.duplicated-lines = "1900-02-29";
    };
    no-thirtieth-of-february = {
      held.duplicated-lines = 10;
      setOn.duplicated-lines = "2026-02-30";
    };
    no-thirty-first-of-november = {
      held.duplicated-lines = 10;
      setOn.duplicated-lines = "2026-11-31";
    };
    undated = {
      held = {
        duplicated-lines = 10;
        suppressions = 5;
      };
      setOn.duplicated-lines = "2026-12-02";
    };
    misdated = {
      held.duplicated-lines = 10;
      setOn.duplicated-lines = "2 December 2026";
    };
    unpadded = {
      held.duplicated-lines = 10;
      setOn.duplicated-lines = "2026-12-2";
    };
    no-such-month = {
      held.duplicated-lines = 10;
      setOn.duplicated-lines = "2026-13-02";
    };
    not-a-string = {
      held.duplicated-lines = 10;
      setOn.duplicated-lines = 20261202;
    };
    unheld = {
      held.duplicated-lines = 10;
      setOn = {
        duplicated-lines = "2026-12-02";
        suppressions = "2026-11-30";
      };
    };
  };
  misread =
    builtins.filter (name: !takes plantedCounts.${name}) taken
    ++ builtins.filter (name: takes plantedCounts.${name}) (
      pkgs.lib.subtractLists taken (builtins.attrNames plantedCounts)
    )
    ++ pkgs.lib.optional (!takes (import ./held-counts.nix)) "core's own";
  taken = [
    "dated"
    "leap-days"
  ];
  misreadSaid = builtins.concatStringsSep ", " misread;
in
import ./waiting-checks.nix { inherit pkgs self waitingLists; }
// {
  # A code file past 800 lines, or a folder of more than 40 entries, says
  # why it stays whole or is split, since one that grew past them is
  # usually several things a reader has to tell apart. Those over before
  # the rule wait in tests/rules/every-long-file-says-why-waiting/, and
  # the check fails once one is split, says why or is gone, so the list
  # only shrinks.
  every-long-file-says-why = self.lib.everyLongFileSaysWhy pkgs {
    src = ../..;
    waiting = waitingLists.list ./every-long-file-says-why-waiting;
  };

  # A program past five lines lives in a file of its own language rather
  # than a Nix string, since no linter, type checker or editor reads a
  # string and the values spliced into one are where quoting breaks. Those
  # in strings before the rule wait, counted by file, in
  # tests/rules/programs-live-in-their-own-files-waiting/, and a count
  # may only fall.
  programs-live-in-their-own-files = self.lib.programsLiveInTheirOwnFiles pkgs {
    src = ../..;
    waiting = waitingLists.counts ./programs-live-in-their-own-files-waiting;
  };

  # A test waits on the event it needs, and a fixed wait stands only for
  # "nothing happens for this long" and says so, since a guess at how long
  # a loaded machine takes fails or wastes time when it's wrong. Those
  # before the rule wait, counted by file, in
  # tests/rules/every-fixed-wait-says-why-waiting/, and a count may only
  # fall.
  every-fixed-wait-says-why = self.lib.everyFixedWaitSaysWhy pkgs {
    src = ../..;
    waiting = waitingLists.counts ./every-fixed-wait-says-why-waiting;
  };

  # A file read whose failure becomes empty text counts a file lost, torn
  # or barred as holding nothing, so what it feeds reads as met while
  # nothing was looked at; such a read says why nothing is true there, or
  # says it couldn't read. Those before the rule wait, counted by file, in
  # tests/rules/every-failed-read-says-why-waiting/, and a count may
  # only fall.
  every-failed-read-says-why = self.lib.everyFailedReadSaysWhy pkgs {
    src = ../..;
    waiting = waitingLists.counts ./every-failed-read-says-why-waiting;
  };

  # A bound on how long a test's step took is stated at idle, and a busy
  # builder or laptop makes every step take several times as long, so a
  # bound that doesn't allow for the host's pace fails changes that never
  # touched it. Those before the rule wait, counted by file, in
  # tests/rules/every-timed-step-allows-for-load-waiting/, and a count
  # may only fall.
  every-timed-step-allows-for-load = pkgs.callPackage ./every-timed-step-allows-for-load.nix { } {
    src = ../..;
    waiting = waitingLists.counts ./every-timed-step-allows-for-load-waiting;
  };

  # A folder's rules are read by every session that works there before it
  # does anything else, so each line added to them is paid for by all of
  # them, and the harness says a tree's rules to a session whole only up to
  # 16 KB. Rules grow a correction at a time and nothing takes one out.
  # Those past the limit before the rule wait, each at its size in
  # kilobytes, in tests/rules/every-rules-file-can-be-said-whole-waiting/,
  # and a size may only fall.
  every-rules-file-can-be-said-whole = pkgs.callPackage ./every-rules-file-can-be-said-whole.nix { } {
    src = ../..;
    waiting = waitingLists.counts ./every-rules-file-can-be-said-whole-waiting;
  };

  # A failure that says only "assertion failed" makes the reader run the test
  # again to learn anything, so an assertion the language can't show both
  # sides of carries a message. Those before the rule wait, counted by
  # file, in tests/rules/every-assert-says-what-was-wrong-waiting/, and a
  # count may only fall.
  every-assert-says-what-was-wrong = self.lib.everyAssertSaysWhatWasWrong pkgs {
    src = ../..;
    waiting = waitingLists.counts ./every-assert-says-what-was-wrong-waiting;
  };

  # A test that can't run, for want of a filesystem, a device or a tool,
  # fails rather than passing, since a skip nobody sees passes a gate that
  # proved nothing. Those before the rule wait, counted by file, in
  # tests/rules/every-test-runs-or-fails-waiting/, and a count may only
  # fall.
  every-test-runs-or-fails = self.lib.everyTestRunsOrFails pkgs {
    src = ../..;
    waiting = waitingLists.counts ./every-test-runs-or-fails-waiting;
  };

  # A FileView's reload reads in the background, and a read right after it
  # waits for that load only where the view waits on every read, so a
  # function that reloads a file and reads it at once is answered with what
  # the file said before: a reopening was paced by the machine queue's
  # verdict from the look before its own (2026-12-18). Those before the rule
  # wait, counted by file, in
  # tests/rules/every-read-after-a-reload-waits-for-it-waiting/, and a count
  # may only fall.
  every-read-after-a-reload-waits-for-it = self.lib.everyReadAfterAReloadWaitsForIt pkgs {
    src = ../..;
    waiting = waitingLists.counts ./every-read-after-a-reload-waits-for-it-waiting;
  };

  # A suppression is a judgement that the linter is wrong here, and one with
  # no reason can't be checked again when the code or the linter changes.
  # Those before the rule wait, counted by file, in
  # tests/rules/every-suppression-says-why-waiting/, and a count may only
  # fall.
  every-suppression-says-why = self.lib.everySuppressionSaysWhy pkgs {
    src = ../..;
    waiting = waitingLists.counts ./every-suppression-says-why-waiting;
  };

  # A comment saying where something lives is a guide, and one left behind
  # when that thing moved sends its reader looking for nothing, as a doc
  # does; docs-name-what-exists holds the markdown. One that must wait on
  # its owner is listed in tests/rules/comments-name-what-exists-waiting/,
  # and the check fails once it's fixed, so the list only shrinks.
  comments-name-what-exists = self.lib.commentsNameWhatExists pkgs {
    src = ../..;
    # Each entry holds how many times its comment names its path, and the
    # check takes a line for each.
    waiting = pkgs.lib.concatLists (
      pkgs.lib.mapAttrsToList (line: times: pkgs.lib.replicate times line) (
        waitingLists.counts ./comments-name-what-exists-waiting
      )
    );
  };

  # WCJQSG ruled suppressions a ratchet at 30 November's count, and repeated
  # lines and VM tests' lines at 1 December's, under Joel's word against busy
  # work, rather than paid back to earlier targets; a VM case moves to nested
  # niri when it's itself the hurt, and its figure lowers with it. A
  # change may not raise any above its figure in held-counts.nix, so one
  # that does is asked of its author at its own review, and raising a
  # figure is an edit there its reviewer weighs. A change bringing one down
  # lowers its figure to keep it; the check says to. VM tests' lines stand
  # apart while held-counts.nix holds them a block above their count: a
  # change under the block edits nothing there.
  no-change-raises-a-held-count = self.lib.noChangeRaisesAHeldCount pkgs {
    src = ../..;
    inherit (self.lib.heldCounts) held;
  };

  # A reader of core.lib.heldCounts holds core from each figure's day on,
  # so a figure in held-counts.nix with no day, or one it can't read,
  # fails here, where the figure was edited, rather than in that reader.
  held-counts-name-their-days =
    if misread == [ ] then
      pkgs.writeText "held-counts-name-their-days" ""
    else
      pkgs.runCommandLocal "held-counts-name-their-days" { } ''
        echo ${pkgs.lib.escapeShellArg "held-counts-name-their-days.nix misread: ${misreadSaid}"}
        exit 1
      '';

  # shellcheck's optional checks for a hidden failure, a set -e turned off,
  # an uppercase variable nothing sets and a case with no default find
  # faults, but too many scripts break them for treefmt to run them yet.
  # Those findings wait, counted by script, in
  # tests/rules/every-script-meets-shellcheck-at-its-strictest-waiting/,
  # and a count may only fall.
  every-script-meets-shellcheck-at-its-strictest =
    self.lib.everyScriptMeetsShellcheckAtItsStrictest pkgs
      {
        src = ../..;
        waiting = waitingLists.counts ./every-script-meets-shellcheck-at-its-strictest-waiting;
        includes = [ "modules/quickshell/in-a-terminal/tests/qs" ];
      };

  # A test's function copied into a second file drifts from the first the
  # next time one is fixed. Those before the rule wait, counted by file, in
  # tests/rules/every-test-function-lives-once-waiting/, and a count may
  # only fall.
  every-test-function-lives-once = self.lib.everyTestFunctionLivesOnce pkgs {
    src = ../..;
    waiting = waitingLists.counts ./every-test-function-lives-once-waiting;
  };

  # A Cargo.lock names each dependency its crates' manifests take, since Nix
  # builds them offline but not locked: a lock left behind a manifest passes
  # there, rewritten in the sandbox, while every cargo run beside it rewrites
  # it in the working tree. Every lock agreed when the rule came in, so none
  # waits.
  every-lock-agrees-with-its-manifests = self.lib.everyLockAgreesWithItsManifests pkgs {
    src = ../..;
  };

  # A ruff rule switched off for some files, once nothing there breaks it,
  # only waves through the next finding unseen, so each per-file exception
  # in ruff.toml has to hide one. Every exception hid one once its five
  # stale ones went, so none waits. Repositories built on core lint with
  # core's ruff.toml, so it's core's alone, with no `core.lib` entry. It's
  # given only what ruff reads, so an edit to anything else runs it again
  # nowhere.
  every-ruff-exception-hides-a-finding =
    pkgs.callPackage ./every-ruff-exception-hides-a-finding.nix { }
      {
        src = pkgs.lib.fileset.toSource {
          root = ../..;
          fileset = pkgs.lib.fileset.unions [
            (pkgs.lib.fileset.fileFilter (file: file.hasExt "py" || file.hasExt "pyi") ../..)
            ../../ruff.toml
          ];
        };
      };

  # A machine repository holds only what is its owner's, so each of its
  # modules says in its opening what of its owner's it holds, and one that
  # names nothing is told it belongs here. Core holds nothing of an
  # owner's, so the rule is a machine repository's alone and judges no
  # tree of core's: given an empty one, the check is the rule seen to
  # judge its planted repository as planted
  # (every-module-says-whose-it-is.sh).
  every-module-says-whose-it-is-refuses-one-that-names-nothing =
    self.lib.everyModuleSaysWhoseItIs pkgs
      {
        name = "every-module-says-whose-it-is-refuses-one-that-names-nothing";
        src = pkgs.emptyDirectory;
        under = [ ];
        names = [ "Acme" ];
        whose = "Acme";
      };

  # A repository built on core reads it by its outputs and never by a path
  # into its source (docs/architecture.md, The Library's Interface), since
  # such a path breaks when core moves the file. The examples are machines
  # built as a machine repository builds them, so they're held to it, once
  # the rule is seen to judge its planted repository as planted
  # (core-is-read-by-its-outputs.sh). None reads inside core, so none waits.
  # It sees a path after the name `core` alone: one written from a file's
  # own folder, or after `self`, as core's tests name their own files, is
  # unseen. rules-here gives every rule the whole tree, so there it holds
  # all of core to the same, which names no path after `core` either.
  the-examples-read-core-by-its-outputs = self.lib.coreIsReadByItsOutputs pkgs {
    name = "the-examples-read-core-by-its-outputs";
    src = ../../examples;
  };
}
# The example laptop is a NixOS machine, which a Mac doesn't evaluate, and
# the linters read Linux's Python, as the formatting check does.
// onLinux {
  # `nix fmt` hands mypy only the scripts that changed, so a script that
  # imports from another folder fails the first time it changes alone,
  # as every session's did when the shell's cases moved. Each folder's
  # scripts are handed to core's mypy alone. Every folder passed when the
  # rule came in, so none waits. It's given only Python and core's treefmt
  # settings, so an edit to anything else doesn't run it again.
  every-script-finds-what-it-imports = self.lib.everyScriptFindsWhatItImports pkgs {
    src = pkgs.lib.fileset.toSource {
      root = ../..;
      fileset = pkgs.lib.fileset.fileFilter (file: file.hasExt "py" || file.hasExt "pyi") ../..;
    };
    inherit (treefmtSettings) excludes;
    inherit (treefmtSettings.formatter) mypy;
  };

  # Every daemon keeps docs/daemons.md's convention, so `ps`, systemctl and
  # the socket all say one name and every client asks the same way. It reads
  # the example laptop's account, which carries every module Linux has, so a
  # daemon no role brings, such as Slack's, is held too. Those that
  # broke a point before the rule wait in tests/rules/daemons-agree-waiting/,
  # with the points each still breaks, and the check fails once one keeps a
  # point it waits on, so the list only shrinks.
  daemons-agree = self.lib.daemonsAgree pkgs {
    src = ../..;
    home = exampleLaptop.config.home-manager.users.joel;
    waiting = waitingLists.points ./daemons-agree-waiting;
  };

  # Every command keeps docs/commands.md's convention, so learning one teaches
  # them all and an agent reads each the same way. Each on the terminal kit is
  # run for its help, as JSON and in a terminal at four widths, which it has to
  # fit (docs/commands.md, Width and What Gives Way); each script whose help
  # is in our shape is run for it at the same widths. lag-watch, the first,
  # builds only on Linux, as
  # github-broker and session-backup do. Those
  # that broke a point before the check held it wait in
  # tests/rules/commands-agree-waiting/, with the points each still
  # breaks, and the check fails once one keeps a point it waits on, so the
  # list only shrinks after the change that adds a point. It's given only
  # what it reads of the tree (commands-agree-reads.nix), so a change that
  # moves none of that, and none of the commands, leaves it as built, where
  # the whole tree had every change build it again, with every command.
  commands-agree = self.lib.commandsAgree pkgs {
    src = import ./commands-agree-reads.nix { inherit (pkgs) lib; } ../..;
    commands =
      let
        deviceCheck = pkgs.callPackage ../../modules/device-check/package.nix { };
        dictation = pkgs.callPackage ../../modules/dictation/service/package.nix { };
        hears = pkgs.callPackage ../../modules/dictation/package.nix { };
        google = pkgs.callPackage ../../modules/google/package.nix { };
        lastSeconds = pkgs.callPackage ../../modules/last-seconds/package.nix { };
        slack = pkgs.callPackage ../../modules/slack/package.nix { };
        pineapple = pkgs.callPackage ../../modules/pineapple/package.nix { };
        recentFiles = pkgs.callPackage ../../modules/open-with/recent-files.nix { };
        clipboardDoor = pkgs.callPackage ../../modules/pi/clipboard-door/package.nix { };
        portal = pkgs.callPackage ../../modules/portal/package.nix { };
        quarantineList = pkgs.callPackage ../../modules/quarantine-list/programs/package.nix { };
        # A script whose help is in our shape, run as its module's wrapper
        # runs it: `before` sets what the wrapper sets, and `words` go ahead
        # of a person's, as the wrapper's own do. Only its help is asked.
        script =
          name: file:
          {
            before ? "",
            words ? "",
          }:
          pkgs.writeShellScriptBin name ''
            ${before}
            exec ${pkgs.lib.getExe pkgs.bash} ${file} ${words} "$@"
          '';
      in
      {
        "1password-in-its-unit" =
          script "1password-in-its-unit" ../../modules/onepassword/in-its-unit.sh
            { };
        bluetooth-pairing-seal =
          script "bluetooth-pairing-seal" ../../modules/bluetooth-disk-prompt/seal.sh
            { };
        boot-fell-back = script "boot-fell-back" ../../modules/lanzaboote/fell-back.sh { };
        boot-fell-back-told = script "boot-fell-back-told" ../../modules/lanzaboote/fell-back-told.sh { };
        cadence-path = script "cadence-path" ../../modules/cadence/path.sh { };
        cadence-site = script "cadence-site" ../../modules/cadence/site.sh { };
        camera = script "camera" ../../modules/camera/camera.sh { };
        camera-loopback = script "camera-loopback" ../../modules/v4l2loopback/loopback.sh { };
        cargo-builds = script "cargo-builds" ../../modules/cargo/builds.sh { };
        chrome-maps-in-memory = script "chrome-maps-in-memory" ../../modules/chrome/maps-in-memory.sh { };
        chrony-network-servers =
          script "chrony-network-servers" ../../modules/chrony/network-servers.sh
            { };
        chunks-given-back = script "chunks-given-back" ../../modules/disko/chunks-given-back.sh { };
        collect = script "collect" ../../modules/linux-builder/collect.sh { };
        console-setup = script "console-setup" ../../modules/console/setup.sh { };
        copy-held = script "copy-held" ../../modules/desktop-acts/copy-held.sh { };
        copy-text = script "copy-text" ../../modules/desktop-acts/copy-text.sh { };
        declared-last = script "declared-last" ../../modules/git/declared-last.sh { };
        desktop-session = script "desktop-session" ../../modules/desktop-acts/desktop-session.sh { };
        disk-dirtiers-as-root =
          script "disk-dirtiers-as-root" ../../modules/disk-dirtiers/dirtiers-as-root.sh
            { };
        disk-guard-merged-on-github =
          script "disk-guard-merged-on-github" ../../modules/disk-guard/merged-on-github.sh
            { };
        disk-order = script "disk-order" ../../modules/slices/disk-order.sh { };
        du = script "du" ../../modules/du/du.sh {
          words = "/usr/bin/du ${../../modules/ripgrep/ignore} /System/Volumes/Data /Users/someone";
        };
        efficient-cores = script "efficient-cores" ../../modules/slices/efficient-cores.sh { };
        ergodox = script "ergodox" ../../modules/ergodox/ergodox.sh { };
        find = script "find" ../../modules/find/find.sh {
          words = "/usr/bin/find ${../../modules/ripgrep/ignore} /System/Volumes/Data";
        };
        firmware-errors-keep = script "firmware-errors-keep" ../../modules/firmware-errors/keep.sh { };
        git-upkeep = script "git-upkeep" ../../modules/git-upkeep/upkeep.sh { };
        git-upkeep-a-build-is-on =
          script "git-upkeep-a-build-is-on" ../../modules/git-upkeep/a-build-is-on.sh
            { };
        git-upkeep-may-start = script "git-upkeep-may-start" ../../modules/git-upkeep/may-start.sh { };
        git-upkeep-once-free = script "git-upkeep-once-free" ../../modules/git-upkeep/once-free.sh { };
        git-upkeep-unkept = script "git-upkeep-unkept" ../../modules/git-upkeep/unkept.sh { };
        gnome-keyring-unlock = script "gnome-keyring-unlock" ../../modules/gnome-keyring/unlock.sh { };
        google-opens = script "google-opens" ../../modules/google/opens.sh {
          words = "a-window an-opener";
        };
        inkscape-drawings = script "inkscape-drawings" ../../modules/inkscape/drawings.sh { };
        ir-camera-pipeline =
          script "ir-camera-pipeline" ../../hardware/dell-xps-14-da14260/camera/ir-camera-pipeline.sh
            { };
        kswapd-wakes = script "kswapd-wakes" ../../modules/memory/kswapd-wakes.sh { };
        launched = script "launched" ../../modules/open-with/launched.sh { };
        lid-held = script "lid-held" ../../modules/quickshell/lid-held.sh { };
        loader-first-in-boot-order =
          script "loader-first-in-boot-order" ../../modules/lanzaboote/loader-first.sh
            { };
        lock-follows = script "lock-follows" ../../modules/lock-follows/lock-follows.sh { };
        lock-follows-lands = script "lock-follows-lands" ../../modules/lock-follows/lands.sh { };
        lock-for-sleep = script "lock-for-sleep" ../../modules/swayidle/lock-for-sleep.sh { };
        lock-screen = script "lock-screen" ../../modules/swayidle/lock-screen.sh { };
        look-whole = pkgs.callPackage ../../modules/looks/package.nix { };
        mpv-command = script "mpv-command" ../../modules/mpv/command.sh { };
        mpv-stopped = script "mpv-stopped" ../../modules/mpv/stopped.sh { };
        mycelium-empties-a-machine =
          script "mycelium-empties-a-machine" ../../modules/mycelium/empties/a-machine.sh
            { };
        mycelium-map-check = script "mycelium-map-check" ../../modules/mycelium/site/map-check.sh { };
        mycelium-health = script "mycelium-health" ../../modules/gcp-node/health/node-health.sh { };
        mycelium-lend = script "mycelium-lend" ../../modules/gcp-node/lend-serves.sh { };
        mycelium-node = script "mycelium-node" ../../modules/gcp-node/node-starts.sh { };
        mycelium-taken-publish =
          script "mycelium-taken-publish" ../../modules/gcp-node/taken/mycelium-taken-publish.sh
            { };
        mycelium-way = script "mycelium-way" ../../modules/gcp-node/ways/node-way.sh { };
        mycelium-ways-read = script "mycelium-ways-read" ../../modules/gcp-node/ways/node-ways-read.sh { };
        room-nix-free = script "room-nix-free" ../../modules/gcp-node/store/room-nix-free.sh { };
        room-store-collects =
          script "room-store-collects" ../../modules/gcp-node/store/room-store-collects.sh
            { };
        mycelium-refs-git = script "mycelium-refs-git" ../../modules/mycelium/readers/refs-git.sh { };
        mycelium-runs-ended = script "mycelium-runs-ended" ../../modules/mycelium/readers/runs-ended.sh { };
        mycelium-spend-counts =
          script "mycelium-spend-counts" ../../modules/mycelium/readers/spend-counts.sh
            { };
        mycelium-system-since =
          script "mycelium-system-since" ../../modules/mycelium-built-from/since.sh
            { };
        mycelium-keeps-up = script "mycelium-keeps-up" ../../modules/mycelium-keeps-up/keeps-up.sh { };
        mycelium-lays-a-commit =
          script "mycelium-lays-a-commit" ../../modules/mycelium-repositories/lays-a-commit.sh
            { };
        mycelium-says-needed = script "mycelium-says-needed" ../../modules/mycelium/tells/needed.sh { };
        mycelium-tells-moved = script "mycelium-tells-moved" ../../modules/mycelium/tells/moved.sh { };
        mycelium-tells-paid = script "mycelium-tells-paid" ../../modules/mycelium/tells/paid.sh { };
        mycelium-tells-unlisted =
          script "mycelium-tells-unlisted" ../../modules/mycelium/tells/unlisted.sh
            { };
        mycelium-tells-unneeded =
          script "mycelium-tells-unneeded" ../../modules/mycelium/tells/unneeded.sh
            { };
        mycelium-typed-lines =
          script "mycelium-typed-lines" ../../modules/mycelium/readers/typed-lines.sh
            { };
        # Only its help is asked, which needs no libraries beside mypy.
        mypy = pkgs.callPackage ../../modules/treefmt/mypy.nix {
          python = pkgs.python3.withPackages (python: [ python.mypy ]);
        };
        netconsole = script "netconsole" ../../modules/netconsole/netconsole.sh { };
        niri-deadline = script "niri-deadline" ../../modules/niri/niri-deadline.sh { };
        niri-off-cpu = script "niri-off-cpu" ../../modules/niri-off-cpu/niri-off-cpu.sh { };
        niri-off-cpu-as-root =
          script "niri-off-cpu-as-root" ../../modules/niri-off-cpu/off-cpu-as-root.sh
            { };
        niri-off-cpu-begun = script "niri-off-cpu-begun" ../../modules/niri-off-cpu/off-cpu-begun.sh { };
        open-file = script "open-file" ../../modules/desktop-acts/open-file.sh { };
        open-page = script "open-page" ../../modules/desktop-acts/open-page.sh { };
        open-sent = script "open-sent" ../../modules/desktop-acts/open-sent.sh { };
        option-rom-check = script "option-rom-check" ../../modules/lanzaboote/option-rom-check.sh { };
        own-subvolumes = script "own-subvolumes" ../../modules/subvolumes/own-subvolumes.sh { };
        pi-agent-proxy-os-login =
          script "pi-agent-proxy-os-login" ../../modules/pi/agent-proxy/os-login.sh
            { };
        pi-ask = script "pi-ask" ../../modules/pi/ask.sh { };
        pi-claude = script "pi-claude" ../../modules/pi/claude/claude.sh { };
        pi-compress-logs = script "pi-compress-logs" ../../modules/pi/timers/compress-logs.sh { };
        pi-host-down = script "pi-host-down" ../../modules/pi/host-down.sh { };
        pi-journal-pain = script "pi-journal-pain" ../../modules/pi/journal-pain/heard.sh { };
        pi-sweep-room = script "pi-sweep-room" ../../modules/pi/timers/sweep-room.sh { };
        pi-settings = script "pi-settings" ../../modules/pi/settings.sh { };
        pi-unit-pain = script "pi-unit-pain" ../../modules/pi/unit-pain/said.sh { };
        roots-its-kit = script "roots-its-kit" ../../modules/mycelium/kits/roots-its-kit.sh { };
        qt-javascript-lint = script "qt-javascript-lint" ../../modules/treefmt/qt-javascript-lint.sh { };
        quickshell-starts-warm =
          script "quickshell-starts-warm" ../../modules/quickshell/starts-warm.sh
            { };
        raise-window = script "raise-window" ../../modules/desktop-acts/raise-window.sh { };
        recording-sound = script "recording-sound" ../../modules/quickshell/recording-sound.sh { };
        rests-on-battery = script "rests-on-battery" ../../modules/rests-on-battery/rests-on-battery.sh { };
        saves-while-open = script "saves-while-open" ../../modules/backlight/saves-while-open.sh { };
        say-back = script "say-back" ../../modules/quickshell/say-back.sh { };
        screen-kept = script "screen-kept" ../../modules/swayidle/screen-kept.sh { };
        se-keys = script "se-keys" ../../modules/secure-enclave-signing/se-keys.sh { };
        second-copy = script "second-copy" ../../modules/second-copy/second-copy.sh { };
        second-copy-keep = script "second-copy-keep" ../../modules/second-copy/second-copy-keep.sh { };
        secure-boot-signed-check =
          script "secure-boot-signed-check" ../../modules/lanzaboote/signed-check.sh
            { };
        shots-changed = script "shots-changed" ../../tools/shots-changed/shots-changed.sh { };
        show-file = script "show-file" ../../modules/desktop-acts/show-file.sh { };
        sign = script "sign" ../../modules/signing/sign.sh { before = "export name=sign"; };
        # Its wrapper says away.sh ahead of a host's words.
        someone-is-at-the-machine =
          script "someone-is-at-the-machine" ../../modules/pi/harness-swap/someone-is-at-the-machine.sh
            { words = "away"; };
        ssh-askpass = script "ssh-askpass" ../../modules/quickshell/askpass.sh { };
        # Its help is its own, so it runs neither of what it's given.
        sudo-by-touch = pkgs.callPackage ../../modules/sudo/by-touch.nix {
          run0 = "run0";
          sudo = "sudo";
        };
        starts-its-link = script "starts-its-link" ../../modules/mycelium/starts-its-link.sh { };
        swap-file-sized = script "swap-file-sized" ../../modules/disko/swap-file-sized.sh { };
        swayidle-away = script "swayidle-away" ../../modules/swayidle/away.sh { };
        swayimg-command = script "swayimg-command" ../../modules/swayimg/command.sh { };
        switch-system = script "switch-system" ../../modules/switch-system/switch-system.sh { };
        switch-system-as-root =
          script "switch-system-as-root" ../../modules/switch-system/switch-as-root.sh
            { };
        switch-system-known =
          script "switch-system-known" ../../modules/switch-system/switch-system-known.sh
            { };
        # Its help is its own, so it never runs systemd's.
        systemd-run = pkgs.callPackage ../../modules/slices/systemd-run.nix { };
        tpm-follows-a-firmware-update =
          script "tpm-follows-a-firmware-update" ../../modules/lanzaboote/firmware-update.sh
            { };
        watchdog-sleeps = script "watchdog-sleeps" ../../modules/hang-panic/watchdog-sleeps.sh { };
        watchdog-wakes-again =
          script "watchdog-wakes-again" ../../hardware/microsoft-surface-laptop-4-1958/watchdog-wakes-again.sh
            { };
        wifi-power-save = script "wifi-power-save" ../../modules/wpa_supplicant/power-save.sh { };
        writeback-goal = script "writeback-goal" ../../modules/slices/writeback-goal.sh { };
        xdg-open = script "xdg-open" ../../modules/open-with/xdg-open.sh { };
        yubikey-keys = script "yubikey-keys" ../../modules/yubikey-signing/yubikey-keys.sh { };
        yubikey-once-in = script "yubikey-once-in" ../../modules/yubikey/once-in.sh { };
        zoom-opens = script "zoom-opens" ../../modules/zoom/opens.sh { words = "a-window"; };
        a-call-is-on = pkgs.callPackage ../../modules/calls/package.nix { };
        agents = pkgs.callPackage ../../modules/agents/package.nix { };
        asker-says = pkgs.callPackage ../../modules/quickshell/asker-says/package.nix { };
        backlight = pkgs.callPackage ../../modules/backlight/package.nix { };
        bluetooth-again = pkgs.callPackage ../../modules/bluetooth-again/package.nix { };
        bluetooth-links = pkgs.callPackage ../../modules/bluetooth-links/package.nix { };
        boot-stopped = pkgs.callPackage ../../modules/console/stopped/package.nix { };
        cadence = pkgs.callPackage ../../modules/cadence/package.nix { };
        cadence-spec = pkgs.callPackage ../../modules/cadence/spec/package.nix { };
        call-transcripts = hears;
        call-under-load = pkgs.callPackage ../../modules/call-under-load/package.nix { };
        calls-heard = pkgs.callPackage ../../modules/calls/package.nix { };
        calls-senses = pkgs.callPackage ../../modules/call-transcripts/package.nix { };
        camera-guard = pkgs.callPackage ../../modules/camera-guard/package.nix { };
        changed-checks = pkgs.callPackage ../../tools/changed-checks/package.nix { };
        changes-github = pkgs.callPackage ../../modules/mycelium/changes-github/package.nix { };
        chrome-pack-extension = pkgs.callPackage ../../modules/chrome/pack-extension/package.nix { };
        chrome-open-tabs = pkgs.callPackage ../../modules/chrome/open-tabs/host/package.nix { };
        chrome-recent-sites = pkgs.callPackage ../../modules/chrome/recent-sites/package.nix { };
        chrome-session = pkgs.callPackage ../../modules/chrome/session/package.nix { };
        claude-plan-feed = pkgs.callPackage ../../modules/spend-watch/feeds/claude/package.nix { };
        claude-statusline = pkgs.callPackage ../../modules/claude/statusline/package.nix { };
        clipboard-history = pkgs.callPackage ../../modules/quickshell/clipboard/package.nix { };
        clock-follows = pkgs.callPackage ../../modules/quickshell/clock-follows/package.nix { };
        code-health = pkgs.callPackage ../../modules/code-health/package.nix { };
        collector = pkgs.callPackage ../../modules/collector/package.nix { };
        console-font = pkgs.callPackage ../../modules/console/font/package.nix { };
        device-check = deviceCheck;
        device-check-disk = deviceCheck;
        inherit dictation;
        dictation-chord = dictation;
        disk-account = pkgs.callPackage ../../modules/disk-account/package.nix { };
        disk-guard = pkgs.callPackage ../../modules/disk-guard/package.nix { };
        eero = pkgs.callPackage ../../modules/eero/package.nix { };
        file-preview = pkgs.callPackage ../../modules/open-with/file-preview.nix { };
        firmware-errors = pkgs.callPackage ../../modules/firmware-errors/package.nix { };
        firmware-notice = pkgs.callPackage ../../modules/firmware-notice/package.nix { };
        firmware-settings = pkgs.callPackage ../../modules/firmware-settings/package.nix { };
        gcloud-broker = pkgs.callPackage ../../modules/gcloud-broker/package.nix { };
        gcp-image = pkgs.callPackage ../../modules/gcp-image/package.nix { };
        # On the settings its own checks make up, since it has none of its own.
        gcp-provider = pkgs.callPackage ../../modules/gcp-provider/package.nix (
          import ../../modules/gcp-provider/made-up.nix { inherit pkgs; }
        );
        # On made-up settings, since a machine gives it its own.
        gcp-provider-act = pkgs.callPackage ../../modules/gcp-provider/acts/package.nix {
          project = "made-up-project";
          actsAs = "made-agents@made-up-project.iam.gserviceaccount.com";
          imagePrefix = "made-gcp-machine-node-";
          imagesBucket = "made-images";
          carryBucket = "made-carry";
          stateFolder = "kept-apart/gcp-provider";
          landedAs = "landed";
        };
        git-engine = pkgs.callPackage ../../modules/git-engine/package.nix { };
        github-broker = pkgs.callPackage ../../modules/github-broker/package.nix { };
        inherit google;
        google-people = google;
        google-rows = google;
        google-senses = google;
        guide = pkgs.callPackage ../../modules/guide/package.nix { };
        hardware-report = pkgs.callPackage ../../modules/hardware-report/package.nix { };
        health = pkgs.callPackage ../../modules/health/package.nix { };
        hibernate-unlock = pkgs.callPackage ../../modules/hibernate/unlock/package.nix { };
        house-report = pkgs.callPackage ../../modules/house-report/package.nix { };
        ir-camera = pkgs.callPackage ../../modules/ir-camera/package.nix { };
        jobs-broker = pkgs.callPackage ../../modules/jobs-broker/package.nix { };
        jobs-sorter = pkgs.callPackage ../../modules/slices/jobs-sorter/package.nix { };
        key-counts = pkgs.callPackage ../../modules/key-counts/package.nix { };
        lag-watch = pkgs.callPackage ../../modules/lag-watch/package.nix { };
        last-seconds = lastSeconds;
        last-seconds-keep = lastSeconds;
        last-seconds-sleeps = script "last-seconds-sleeps" ../../modules/last-seconds/sleeps.sh { };
        launcher = pkgs.callPackage ../../modules/quickshell/in-a-terminal/package.nix { };
        launcher-say = pkgs.callPackage ../../modules/quickshell/launcher-say/package.nix { };
        lid-docked = pkgs.callPackage ../../modules/lid/docked/package.nix { };
        load-proof = pkgs.callPackage ../../modules/load-proof/package.nix { };
        local-sites = pkgs.callPackage ../../modules/local-sites/package.nix { };
        location = pkgs.callPackage ../../modules/quickshell/whereabouts/package.nix { };
        loopback-holders = pkgs.callPackage ../../modules/v4l2loopback/holders/package.nix { };
        machine = pkgs.callPackage ../../modules/machine/package.nix { };
        meaning = hears;
        merge-net = pkgs.callPackage ../../tools/merge-net/package.nix { };
        memory-modules = pkgs.callPackage ../../modules/memory-modules/package.nix { };
        model-relay = pkgs.callPackage ../../modules/model-relay/package.nix { };
        mycelium-link = pkgs.callPackage ../../modules/quickshell/mycelium-link/package.nix { };
        net = pkgs.callPackage ../../modules/net/package.nix { };
        network-revive = pkgs.callPackage ../../modules/network-revive/package.nix { };
        night-shift = pkgs.callPackage ../../modules/night-shift/package.nix { };
        nix-offload = pkgs.callPackage ../../modules/nix-offload/offload/package.nix { };
        node-keys = pkgs.callPackage ../../modules/node-keys/package.nix { };
        node-maker = script "node-maker" ../../modules/gcp-node/node-maker.sh { };
        node-said = import ../../modules/gcp-node/node-said.nix { inherit pkgs; };
        noise-cancelled = hears;
        notices = pkgs.callPackage ../../modules/notices/package.nix { };
        omni = pkgs.callPackage ../../modules/omni/package.nix { };
        open-now = recentFiles;
        open-with = pkgs.callPackage ../../modules/open-with/package.nix { };
        open-work = pkgs.callPackage ../../modules/open-quests/open-work/package.nix { };
        ostioles = pkgs.callPackage ../../modules/ostioles/package.nix { };
        pain-points = pkgs.callPackage ../../modules/pain-points/package.nix { };
        passwords = pkgs.callPackage ../../modules/passwords/package.nix { };
        passwords-1password = pkgs.callPackage ../../modules/onepassword/manager/package.nix { };
        pause-for-calls = pkgs.callPackage ../../modules/spotify/pause-for-calls/package.nix { };
        people = pkgs.callPackage ../../modules/people/package.nix { };
        pi-agent-proxy = pkgs.callPackage ../../modules/pi/agent-proxy/package.nix { };
        pi-clipboard-door = clipboardDoor;
        pi-clipboard-shim = clipboardDoor;
        pi-fence = pkgs.callPackage ../../modules/pi/fence-run/package.nix { };
        pi-fence-display = pkgs.callPackage ../../modules/pi/fence-display/package.nix { };
        pi-github-door = pkgs.callPackage ../../modules/pi/github-door/package.nix { };
        pi-keys = pkgs.callPackage ../../modules/pi-keys/package.nix { };
        pi-packages = pkgs.callPackage ../../modules/pi-packages/package.nix { };
        pi-spawner = pkgs.callPackage ../../modules/pi/spawner/package.nix { };
        inherit pineapple;
        pineapple-github = pineapple;
        pineapple-slack = pineapple;
        plymouth-waits = pkgs.callPackage ../../modules/plymouth/waits/package.nix { };
        inherit portal;
        portal-record = portal;
        processor-telemetry = pkgs.callPackage ../../modules/processor-telemetry/package.nix { };
        programs = pkgs.callPackage ../../modules/programs/package.nix { };
        quarantine-at = quarantineList;
        quarantine-holds = quarantineList;
        quest-backup = pkgs.callPackage ../../modules/quest-backup/package.nix { };
        quest-backup-notice = script "quest-backup-notice" ../../modules/quest-backup/notice.sh { };
        quests = pkgs.callPackage ../../modules/quests/package.nix { };
        quickshell-hands-over = import ../../modules/quickshell/hands-over.nix { inherit pkgs; };
        reader = pkgs.callPackage ../../modules/reader/package.nix { };
        recent-files = recentFiles;
        record-window = pkgs.callPackage ../../modules/quickshell/record-window/package.nix { };
        repos = pkgs.callPackage ../../modules/repos/package.nix { };
        rhythm = pkgs.callPackage ../../modules/rhythm/package.nix { };
        screen-text = hears;
        secret-asks = pkgs.callPackage ../../modules/secret-asks/package.nix { };
        sense-reader = pkgs.callPackage ../../modules/mycelium/sense-reader/package.nix { };
        session-backup = pkgs.callPackage ../../modules/session-backup/package.nix { };
        sessions-come-back = pkgs.callPackage ../../modules/sessions-come-back/package.nix { };
        shaper = pkgs.callPackage ../../modules/shaper/package.nix { };
        shell-preview = pkgs.callPackage ../../tools/shell-preview/package.nix { };
        shell-weighs = pkgs.callPackage ../../modules/quickshell/shell-weighs/package.nix { };
        shutdown-status = pkgs.callPackage ../../modules/systemd/shutdown-status/package.nix { };
        slack-people = slack;
        slack-senses = slack;
        slack-unreads = slack;
        sound = pkgs.callPackage ../../modules/sound/package.nix { };
        spend-watch = pkgs.callPackage ../../modules/spend-watch/package.nix { };
        spotify-recent = pkgs.callPackage ../../modules/spotify/spotify-recent/package.nix { };
        store-key-line-signs = import ../../modules/gcp-node/store/line-signer.nix { inherit pkgs; };
        surface-clock =
          pkgs.callPackage ../../hardware/microsoft-surface-laptop-4-1958/clock/package.nix
            { };
        system = pkgs.callPackage ../../modules/system/package.nix { };
        timekeeping = pkgs.callPackage ../../modules/quickshell/timekeeping/package.nix { };
        timers = pkgs.callPackage ../../modules/quickshell/timers/package.nix { };
        to-do = pkgs.callPackage ../../modules/to-do/package.nix { };
        transcripts-people = pkgs.callPackage ../../modules/call-transcripts/package.nix { };
        try-lines = pkgs.callPackage ../../modules/try-lines/try-lines.nix { };
        tuple-call = pkgs.callPackage ../../modules/tuple/call/package.nix { };
        update-to-main = pkgs.callPackage ../../modules/update-to-main/package.nix { };
        vm-first = pkgs.callPackage ../../modules/nix-daemon/vm-first/package.nix { };
        warp = pkgs.callPackage ../../modules/warp/package.nix { };
        wifid = pkgs.callPackage ../../modules/wifid/package.nix { };
        wifid-calls = pkgs.callPackage ../../modules/wifid/calls/package.nix { };
        wifid-sign-in = pkgs.callPackage ../../modules/wifid/sign-in/package.nix { };
        windows = pkgs.callPackage ../../modules/windows/package.nix { };
        without-syncfs = pkgs.callPackage ../../modules/nix-daemon/without-syncfs/package.nix { };
        xwayland-satellite = pkgs.callPackage ../../modules/niri/xwayland-satellite.nix { };
        zathura-command = pkgs.callPackage ../../modules/zathura/command/package.nix { };
        zathura-next-document = pkgs.callPackage ../../modules/zathura/next-document/package.nix { };
      };
    waiting = waitingLists.points ./commands-agree-waiting;
    # The units read are the example laptop's: its system's, its users'
    # and its account's. It imports neither nix-offload nor house-report,
    # so they are brought in here, and a unit passes some words only where
    # a machine sets them, so each setting found that adds a word or a
    # unit is set here: the line that carries it is read too. A line no
    # setting here brings out is not read, as the one nix-offload runs in
    # place of its lender where it's given no helper.
    machine = exampleLaptop.extendModules {
      modules = [
        self.nixosModules.nix-offload
        self.nixosModules.house-report
        {
          jitsusama = {
            shaper = {
              vpns = [ "wg0" ];
              networks.home.up = 12000;
            };
            nix-offload.account = "joel";
            house-report = {
              to = "192.0.2.3";
              keyFile = "/etc/house.key";
              interface = "wlan0";
            };
          };
          home-manager.users.joel.imports = [ self.homeModules.nix-offload ];
          home-manager.users.joel.jitsusama = {
            nix-offload = {
              helper = "/run/current-system/sw/bin/false";
              prefix = "example-offload-";
              rate = "0.68";
              longest = "12:00";
              whenNoneAnswers = "/run/current-system/sw/bin/true";
              more.prefix = "example-offload-more-";
              vmTests = {
                prefix = "example-offload-vm-";
                builds = 6;
                more.prefix = "example-offload-vm2-";
                extra = [ { prefix = "example-offload-vm3-"; } ];
              };
              standing = [
                {
                  address = "192.0.2.4:22";
                  line = "ssh-ng://builder@192.0.2.4 x86_64-linux - 8 1 big-parallel";
                }
              ];
              beside = [
                {
                  address = "192.0.2.5:22";
                  line = "ssh-ng://builder@192.0.2.5 x86_64-linux - 8 1 big-parallel";
                }
              ];
              gateRepos = [ "github:joel/core.nix" ];
            };
            night-shift.jobs.example = {
              description = "A job with every bar set";
              command = [ "/run/current-system/sw/bin/true" ];
              stopIo = 40;
              waitsAtMost = 4;
              runsAtMost = 2;
              memoryHigh = "4G";
              memoryMax = "6G";
              swapMax = "1G";
              readsAtMost."/dev/nvme0n1" = "50M";
            };
            cadence = {
              watcher = "W";
              orchestrator = "O";
              owners.crashes = "A";
              checkouts.mycelium = "/src/mycelium";
              openWork = "/kept/open-work-counts.json";
              revive = {
                restart = "pi";
                orchestrators = [ "R" ];
                skip = [ "S" ];
              };
            };
            mycelium.realm = "example";
            secret-asks.account = "my.example.com";
            pineapple.sites.example = {
              origin = "https://code.example.com/api/v3";
              authoredBy = "joel@example.com";
              login = "joel";
              repos = [ "example/example" ];
              signIn = "/run/current-system/sw/bin/true";
              live = true;
            };
          };
        }
      ];
    };
    # The jobs read are the example Mac's: its daemons, its agents and
    # its account's agents, with the key and interface house-report passes
    # only where a machine sets them.
    mac =
      (import ../../examples/darwin.nix {
        core = self;
        inherit nix-darwin;
      }).extendModules
        {
          modules = [
            {
              jitsusama.house-report = {
                keyFile = "/etc/house.key";
                interface = "en0";
              };
            }
          ];
        };
    views =
      let
        # A stand-in a script builds, where kept files would be folders a
        # dozen deep with no note each.
        built = name: script: builtWith name [ ] script;
        # The same, with the programs it needs on PATH.
        builtWith =
          name: inputs: script:
          pkgs.runCommand name { nativeBuildInputs = inputs; } ''
            ${pkgs.runtimeShell} ${script} $out
          '';
        history = builtWith "a-profile-with-history" [
          pkgs.sqlite
        ] ../../modules/chrome/recent-sites/tests/a-profile-with-history.sh;
      in
      {
        # Six sites and three downloads, one site and one file long-named,
        # and what's left out of each.
        chrome-recent-sites = [
          {
            state = history;
            args = [
              "sites"
              "--profile"
              "@HERE@"
            ];
          }
          {
            state = history;
            args = [
              "downloads"
              "--profile"
              "@HERE@"
            ];
          }
        ];
        # Five tabs in two windows, one titled past any width and one of
        # Chrome's own pages.
        chrome-session = [
          {
            state = built "a-profile-with-tabs" ../../modules/chrome/session/tests/a-profile-with-tabs.sh;
            args = [ "@HERE@" ];
          }
        ];
        # A clock moved hours ago, with a zone put back from and held.
        clock-follows = [ { state = ../../modules/quickshell/clock-follows/tests/a-moved-clock; } ];
        # A laptop with a failed device, a missing one and a disk's fault.
        device-check = [
          {
            state = built "a-failing-laptop" ../../modules/device-check/tests/a-failing-laptop.sh;
            env = {
              DEVICE_CHECK_ROOT = "@HERE@/root";
              DEVICE_CHECK_EXPECTED = "@HERE@/expected";
              DEVICE_CHECK_STATE = "@HERE@/found";
              DEVICE_CHECK_NOTIFY = "true";
              DEVICE_CHECK_SUSPENDED = "0";
            };
          }
        ];
        # The made-up home network eero's golden pages are drawn from, as
        # the daemon keeps it, read long ago, so each page opens saying the
        # daemon may have stopped; each view is set from it, with a name
        # for those of one node, device or profile, and two old spellings
        # beside the new, since old callers keep them.
        eero =
          let
            state = pkgs.runCommand "a-home-network" { } ''
              mkdir -p $out/runtime/eero
              cp ${../../modules/eero/home-network.json} $out/runtime/eero/home-network.json
            '';
            view = args: { inherit args state; };
          in
          map view [
            [ "status" ]
            [ "nodes" ]
            [
              "nodes"
              "Study"
            ]
            [
              "node"
              "Study"
            ]
            [
              "nodes"
              "Study"
              "devices"
            ]
            [
              "nodes"
              "Study"
              "radios"
            ]
            [ "mesh" ]
            [ "devices" ]
            [
              "devices"
              "unknown computer 1"
            ]
            [ "internet" ]
            [
              "internet"
              "sqm"
            ]
            [ "speeds" ]
            [ "firmware" ]
            [ "radios" ]
            [ "radio" ]
            [ "traffic" ]
            [ "profiles" ]
            [
              "profiles"
              "profile 1"
            ]
            [
              "profiles"
              "profile 1"
              "devices"
            ]
            [ "events" ]
          ];
        # Four kept boots, the newest reset by the controller, one that lost
        # power, a cold boot whose error region was cut short and one whose
        # reason has no name: the list, and the newest in full.
        firmware-errors =
          let
            script = ../../modules/firmware-errors/tests/a-few-kept-boots.sh;
            state = built "a-few-kept-boots" script;
            env = {
              FIRMWARE_ERRORS_STATE = "@HERE@/state";
              FIRMWARE_ERRORS_CPUINFO = "@HERE@/cpuinfo";
            };
          in
          [
            { inherit state env; }
            {
              inherit state env;
              args = [ "1a2b3c4d" ];
            }
          ];
        # Firmware off two of its declared settings, which a bare run names
        # and exits 1 for, as diff does.
        firmware-settings = [
          {
            state = built "a-laptop-off-its-settings" ../../modules/firmware-settings/tests/a-laptop-off-its-settings.sh;
            env = {
              FIRMWARE_ATTRIBUTES = "@HERE@/fw";
              FIRMWARE_SETTINGS = "@HERE@/declared";
              FIRMWARE_SETTINGS_WAITING = "@HERE@/waiting";
            };
            exits = 1;
          }
        ];
        # An hour across two generations and every load, its last window
        # stalled under a unit with a long name.
        lag-watch =
          let
            state = built "a-busy-hour" ../../modules/lag-watch/a-busy-hour.sh;
          in
          [
            { inherit state; }
            {
              args = [ "report" ];
              inherit state;
            }
          ];
        # Two boots of a stand-in machine, one stopped at a shutdown and
        # one cut short: the list, and the cut one's last seconds as a
        # table, which gives way column by column as the room narrows.
        last-seconds =
          let
            state = builtWith "a-machine-kept-two-boots" [
              (pkgs.callPackage ../../modules/last-seconds/package.nix { })
            ] ../../modules/last-seconds/tests/a-machine-kept-two-boots.sh;
            env.LAST_SECONDS_STATE = "@HERE@/state";
          in
          [
            { inherit state env; }
            {
              inherit state env;
              args = [ "949a397c" ];
            }
          ];
        # A loaded reading that fell short of idle in five signals, which
        # judge names and exits 1 for.
        load-proof = [
          {
            args = [
              "judge"
              "@HERE@/idle.txt"
              "@HERE@/busy.txt"
            ];
            state = ../../modules/load-proof/tests/a-loaded-reading;
            exits = 1;
          }
        ];
        # A record of open work just come, wrapped at a hundred columns,
        # as its count and where the work sits, and whole.
        open-work =
          let
            view = args: {
              inherit args;
              state = ../../modules/open-quests/open-work/tests/a-kept-record;
            };
          in
          map view [
            [ "show" ]
            [ "list" ]
          ];
        # One package swapped in and one not yet, under a hold whose reason
        # wraps, put in place first as a person would.
        pi-packages = [
          {
            args = [
              "--config"
              "@HERE@/settings.json"
            ];
            state = ../../modules/pi-packages/tests/a-held-swap;
            first = [
              [
                "--config"
                "@HERE@/settings.json"
                "hold"
                "the"
                "launcher's"
                "demo"
                "at"
                "three,"
                "so"
                "nothing"
                "moves"
                "under"
                "it"
              ]
            ];
          }
        ];
        # A machine with logs still to send, and logs sent with no row.
        session-backup = [
          {
            args = [
              "status"
              "--config"
              "@HERE@/settings.json"
            ];
            state = ../../modules/session-backup/tests/a-machine-behind;
          }
        ];
        # A week of three sessions, one serving a quest with a long title
        # and rebuilding its context after a pause, imported first as a
        # person would before reading a report.
        spend-watch =
          let
            state = ../../modules/spend-watch/tests/a-busy-week;
            first = [ [ "import" ] ];
          in
          [
            { inherit state first; }
            {
              args = [
                "report"
                "30"
                "days"
                "by"
                "quest"
              ];
              inherit state first;
            }
            {
              args = [
                "report"
                "waste"
              ];
              inherit state first;
            }
            {
              args = [ "budgets" ];
              inherit state first;
            }
          ];
        # A guard whose disk is nearly full, with the longest holders and
        # clears it says, which is when its status is read, and the long
        # paths its journal names.
        disk-guard =
          let
            state = ../../modules/disk-guard/tests/a-full-disk;
          in
          [
            { inherit state; }
            {
              args = [ "status" ];
              inherit state;
            }
            {
              args = [ "journal" ];
              inherit state;
            }
          ];
      };
  };

  # The check's reading of what starts a command goes red, which the tree's
  # own lines, all sound, never show: over house-report and disk-guard alone,
  # stand-in units and a Mac's stand-in jobs that pass an option no help
  # lists each fail it by name, a leaf under a name and a line sh hands
  # over among them, as a line that can't be parted does; sound lines beside
  # them pass, one to a leaf that hands its words on too, with an agent
  # switched off whose unlisted option would fail them were it read; and a
  # machine whose units, or a Mac whose jobs, start neither command is
  # refused in words that name what to leave out, where an empty read would
  # pass. A level it can't reach is said as well, where neither its options
  # nor a line that starts it would be held: a stand-in command lists, under
  # a name, a word that answers no help, or its level's, and a level that
  # lists itself without end, and with no name another that does. And a
  # wrapper whose programs' names Nix works out, which the tree's own are
  # too few to show: over commands-agree-planted.nix, the programs of one
  # given to it are held by name, whatever file it reads first, to what
  # they exit with as built, one given none of and two that spell no name
  # fail it, and all three pass once the programs agree and the rest wait.
  # And a tree that lacks the script a wrapper reads fails it by the
  # script's name, so a tree narrowed too far is never read as whole.
  commands-agree-refuses-an-unlisted-unit-option =
    let
      inherit (pkgs) lib;
      house = lib.getExe (pkgs.callPackage ../../modules/house-report/package.nix { });
      guard = lib.getExe (pkgs.callPackage ../../modules/disk-guard/package.nix { });
      agrees =
        name: given:
        self.lib.commandsAgree pkgs (
          {
            inherit name;
            src = lib.fileset.toSource {
              root = ../..;
              fileset = lib.fileset.unions [
                ../../modules/house-report/Cargo.toml
                ../../modules/house-report/src
                ../../modules/disk-guard/Cargo.toml
                ../../modules/disk-guard/src
              ];
            };
            commands = {
              house-report = pkgs.callPackage ../../modules/house-report/package.nix { };
              disk-guard = pkgs.callPackage ../../modules/disk-guard/package.nix { };
            };
            # What disk-guard waits on in the tree, it waits on here.
            waiting = lib.filterAttrs (name: _: name == "disk-guard") (
              waitingLists.points ./commands-agree-waiting
            );
          }
          // given
        );
      # As much of a machine as the check reads: its units, each one line.
      units = lines: {
        config.systemd = {
          services = lib.mapAttrs (_: line: { serviceConfig.ExecStart = line; }) lines;
          user.services = { };
        };
      };
      # As much of a Mac: its daemons, and one account's agents.
      jobs = daemons: agents: {
        launchd = {
          inherit daemons;
          agents = { };
          user.agents = { };
        };
        home-manager.users.someone.launchd.agents = agents;
      };
      sound = agrees "sound-units-agree" {
        machine = units {
          keyed = "${house} --key /etc/house.key 192.0.2.3:47110";
          handed-on = "${guard} keeps /srv/vms add --not an option, but a reason";
          under-a-name = "${guard} keeps /srv/vms remove --json";
        };
        # The agent switched off stands among the sound lines, where being
        # read fails the build: among the unsound it would be one more
        # than the few the check names.
        mac.config = jobs { } {
          keyed = {
            enable = true;
            config.ProgramArguments = [
              house
              "--key"
              "/etc/house.key"
              "192.0.2.3:47110"
            ];
          };
          off = {
            enable = false;
            config.ProgramArguments = [
              house
              "--off"
            ];
          };
        };
      };
      failed = pkgs.testers.testBuildFailure (
        agrees "unlisted-unit-options-agree" {
          machine = units {
            loud = "${house} --loud 192.0.2.3:47110";
            unparted = "${house} \"192.0.2.3:47110";
            under-a-name = "${guard} keeps /srv/vms remove --loud";
          };
          mac.config =
            jobs
              {
                waits.serviceConfig.ProgramArguments = [
                  "/bin/sh"
                  "-c"
                  "/bin/wait4path /nix/store && exec ${guard} system --loud"
                ];
              }
              {
                loud = {
                  enable = true;
                  config.ProgramArguments = [
                    house
                    "--loud"
                    "192.0.2.3:47110"
                  ];
                };
              };
        }
      );
      said = [
        "its unit loud.service starts house-report with --loud, which house-report --help doesn't"
        "its unit unparted.service starts house-report with a line that can't be parted into words"
        "someone's agent loud on a Mac starts house-report with --loud, which house-report --help"
        "its unit under-a-name.service starts disk-guard keeps NAME remove with --loud, which"
        "a Mac's daemon waits starts disk-guard system with --loud, which disk-guard system --help"
      ];
      unreached = pkgs.testers.testBuildFailure (
        self.lib.commandsAgree pkgs {
          name = "unreached-levels-agree";
          # A crate by each of the stand-in's names, so the check takes it
          # as two commands.
          src = pkgs.runCommandLocal "stand-in-source" { } ''
            for name in stand-in stand-by; do
              mkdir -p $out/$name/src
              printf '[package]\nname = "%s"\n' $name > $out/$name/Cargo.toml
              touch $out/$name/src/main.rs
            done
          '';
          commands = lib.genAttrs [ "stand-in" "stand-by" ] (
            name: pkgs.writeShellScriptBin name (builtins.readFile ./commands-agree-stand-in.sh)
          );
        }
      );
      lost = [
        "stand-in deep x gone --help answers no help of its own"
        "stand-by deep x gone --help answers no help of its own"
        "stand-in deep x deep x deep x deep x deep x lists commands deeper than the check walks"
        "stand-in far far far far far far far far far lists commands deeper than the check walks"
      ];
      # The planted wrappers' own programs, each ending with `text`, and
      # the check over a tree that holds their file and the script it reads.
      planted =
        text:
        (import ./commands-agree-planted.nix {
          inherit (pkgs) lib writeShellApplication writeShellScriptBin;
          inherit text;
        }).acts;
      wrapped =
        name: given:
        self.lib.commandsAgree pkgs (
          {
            inherit name;
            src = pkgs.runCommandLocal "planted-wrappers" { } ''
              mkdir $out
              cp ${./commands-agree-planted.nix} $out/planted.nix
              cp ${./commands-agree-planted-act.sh} $out/commands-agree-planted-act.sh
            '';
          }
          // given
        );
      named = wrapped "named-wrappers-agree" {
        commands = planted "exit 64";
        waiting = {
          planted-door-NAME = [ "helps" ];
          "planted.nix" = [ "helps" ];
        };
      };
      unnamed = pkgs.testers.testBuildFailure (
        wrapped "unnamed-wrappers-agree" { commands = planted "exit 3"; }
      );
      # A tree given without the script the planted wrappers read.
      unheld = pkgs.testers.testBuildFailure (
        wrapped "unheld-wrappers-agree" {
          src = pkgs.runCommandLocal "planted-wrappers-alone" { } ''
            mkdir $out
            cp ${./commands-agree-planted.nix} $out/planted.nix
          '';
          commands = planted "exit 64";
        }
      );
      lacked = [
        "planted.nix has a wrapper read ./commands-agree-planted-act.sh, which the tree the check"
      ];
      unseen = [
        "planted-act-one (planted.nix) breaks exits; it exits 3"
        "planted-act-two (planted.nix) breaks exits; it exits 3"
        "planted-door-NAME (planted.nix) breaks helps; it's each program its wrapper builds"
        "planted.nix breaks helps; it's what a wrapper builds at lines"
      ];
      # The lines that have each of these words in a failed build's log.
      says = failed: words: ''
        log=${failed}/testBuildFailure.log
        for words in ${lib.escapeShellArgs words}; do
          if ! grep -qF "$words" $log; then
            echo "commands-agree failed without saying '$words'; its log:"
            cat $log
            exit 1
          fi
        done
      '';
      # What is given that starts neither command fails in words that name
      # the argument to leave out.
      unread = given: pkgs.testers.testBuildFailure (agrees "none-agree" given);
      none =
        whose: given:
        "none-agree is given ${whose} that start none of its commands, so none would be held: "
        + "leave `${given}` out where nothing starts them. A line a script inside one runs "
        + "isn't read, so one given only such lines holds nothing either.";
      noUnits = unread {
        machine = units { other = "/run/current-system/sw/bin/true --loud"; };
      };
      # One that starts none is said beside one that starts some, as core's
      # own machine and Mac are given.
      noJobsBeside = unread {
        machine = units { keyed = "${house} --key /etc/house.key 192.0.2.3:47110"; };
        mac.config = jobs {
          other.serviceConfig.ProgramArguments = [ "/usr/bin/true" ];
        } { };
      };
      noJobs = unread {
        mac.config = jobs {
          other.serviceConfig.ProgramArguments = [
            "/usr/bin/true"
            "--loud"
          ];
        } { };
      };
    in
    # Kept in Nix because it only looks for the words set just above in the
    # failed builds' logs, which a file of its own would take back as
    # arguments.
    pkgs.runCommandLocal "commands-agree-refuses-an-unlisted-unit-option" { } ''
      test -e ${sound}
      ${says failed said}
      ${says unreached lost}
      test -e ${named}
      ${says unnamed unseen}
      ${says unheld lacked}
      ${says noUnits [ (none "a machine's units" "machine") ]}
      ${says noJobs [ (none "a Mac's jobs" "mac") ]}
      ${says noJobsBeside [ (none "a Mac's jobs" "mac") ]}
      touch $out
    '';
}
