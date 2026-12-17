# The checks of code-health, which checks.nix gathers with every other
# folder's.
{
  account,
  bareNixos,
  holds,
  onLinux,
  passesClippy,
  pkgs,
  self,
  ...
}:
{
  # code-health's tests run as it builds: a long file or crowded folder
  # counts only without its reason, a reason must open a sentence, a
  # suppression is read in its own language's way and not in a string, a
  # run of lines repeated from elsewhere is counted once where it repeats
  # and braces alone repeat nothing, each quarantined test is counted by
  # its name and a repository keeping no quarantine has no figure for it,
  # each point a daemon waits on is counted by its daemon and a repository
  # holding no daemons to docs/daemons.md has no figure for it, each line a
  # list lets name what builds on the repository is counted by its place
  # and a repository keeping no such list has no figure for them, git's batch
  # answer is split by its sizes, a repository's ref and folder go to it, a
  # folder on the disk is read as git's tree would hold it and what the
  # stale-paths measure finds there is held to a waiting list by file and
  # path, the day's file is the form cadence reads, and the hour's holds each
  # measure against its target, the hour before and its owner. As the
  # quality standard has them, it names each lint rule a config turns off,
  # each file nothing reaches, each folder that says nothing of what it
  # holds and each VM test's lines; and of its Terraform, each file not as
  # tofu fmt writes it, each finding of tflint's, held to all its own
  # rules and Google's, a workspace it can't load among them, each of trivy's security findings, with the real
  # tools, each error and each warning tofu validate finds, each variable or output with
  # no description, and each workspace with no README or no tofu test.
  code-health-counts-what-got-messier = pkgs.callPackage ./package.nix { };
  # code-health and core's every-long-file-says-why name the same planted
  # folders crowded and files long, each one's note or opening comment
  # giving its reason in another way or failing to (reasons-as-core-does.sh),
  # so what that rule passes is never counted in the hourly figures, nor
  # what it fails let by.
  code-health-reads-reasons-as-core-does =
    pkgs.runCommandLocal "code-health-reads-reasons-as-core-does"
      {
        nativeBuildInputs = [
          (pkgs.callPackage ./package.nix { })
          pkgs.git
          pkgs.python3
        ];
      }
      ''
        HOME=$TMPDIR bash ${./reasons-as-core-does.sh} \
          ${../../tests/rules/every-long-file-says-why.py}
        touch $out
      '';
  # A repository can be several folders of a larger one, such as one
  # team's Terraform kept in a few places of a monorepo; each is handed
  # to code-health, so none goes unread.
  code-health-reads-each-folder-it-is-given =
    let
      home = account (bareNixos [
        {
          home-manager.sharedModules = [
            self.homeModules.code-health
            {
              jitsusama.code-health.repos = {
                some = {
                  checkout = "/home/someone/src/mono";
                  under = [
                    "apps/web"
                    "infra/web"
                  ];
                };
                one = {
                  checkout = "/home/someone/src/mono";
                  under = "apps/one";
                };
              };
            }
          ];
        }
      ]);
      started = pkgs.lib.concatStringsSep " " (
        pkgs.lib.toList home.systemd.user.services.code-health.Service.ExecStart
      );
      handed =
        folder:
        pkgs.lib.hasInfix (pkgs.lib.escapeShellArgs [
          "--under"
          folder
        ]) started;
    in
    holds "code-health-reads-each-folder-it-is-given"
      "code-health isn't handed every folder a repository is given."
      (handed "some=apps/web" && handed "some=infra/web" && handed "one=apps/one");
  # cadence's hourly read holds each measure against the target and owner
  # a machine sets, so code-health is handed both, and reads once a day,
  # as its figures are held to targets a week of days sets: at the first
  # of three starts where code-health says a read is due and no call is
  # on in the account, a start either stops ending unfailed, and past a
  # mark of memory the kernel takes its pages first, with no limit that
  # would kill it. It's handed a repository's owner, a measure's own
  # owner, and each target, with the day it was set and the note saying
  # why, its % and $ doubled, as systemd expands them in ExecStart. A
  # note holding a backslash, a line feed or a carriage return is
  # refused when the machine is built, as
  # systemd would unescape the one and end the line at the others, and
  # code-health would stop for every repository; so is a set day that isn't
  # on the calendar or names a measure with no target, which code-health
  # would refuse. The file a repository says its own figures in is handed
  # too, so the hour holds it where the ref read does.
  code-health-reads-once-a-day-against-targets =
    let
      judgedBy =
        { note, setOn }:
        account (bareNixos [
          {
            home-manager.sharedModules = [
              self.homeModules.code-health
              {
                jitsusama.code-health.repos.some = {
                  checkout = "/home/someone/src/some";
                  targets.long-files = 3;
                  inherit setOn;
                  notes.long-files = note;
                  owner = "someone";
                  owners.suppressions = "another";
                  heldIn = "rules/held.nix";
                };
              }
            ];
          }
        ]);
      noted =
        note:
        judgedBy {
          inherit note;
          setOn.long-files = "2026-11-30";
        };
      dayed =
        setOn:
        judgedBy {
          note = "held at three";
          inherit setOn;
        };
      # home-manager keeps ExecStart as a list of its one command line.
      startedBy =
        home:
        pkgs.lib.concatStringsSep " " (
          pkgs.lib.toList home.systemd.user.services.code-health.Service.ExecStart
        );
      home = noted "held at 50% of $HOME's = three";
      service = home.systemd.user.services.code-health.Service;
      # What a start is stopped by: code-health's own word that no read
      # is due, asked first by a shell that stops a start only where it
      # ends at 1, its no, so a fault of its own stops none; then a shell
      # asked for the reverse of a-call-is-on's answer about this machine,
      # given ten seconds to answer in. Each program is the machine's own
      # build, so it's told by its name, not its path.
      built = "/nix/store/[^ /]+";
      stoppedBy = [
        "${built}/bin/(ba)?sh -c '${built}-code-health-[^ /]+/bin/code-health due; [[] [$][$][?] -ne 1 []]'"
        "${built}/bin/(ba)?sh -c '! ${built}/bin/timeout 10 ${built}-a-call-is-on-[^ /]+/bin/a-call-is-on --here'"
      ];
      stops =
        builtins.length service.ExecCondition == 2
        && pkgs.lib.all (stop: stop) (
          pkgs.lib.zipListsWith (
            pattern: condition: builtins.match pattern condition != null
          ) stoppedBy service.ExecCondition
        );
      started = startedBy home;
      handed = pair: pkgs.lib.hasInfix (pkgs.lib.escapeShellArgs pair) started;
      refusedFrom = home: !(builtins.tryEval (builtins.deepSeq (startedBy home) true)).success;
      refused = note: refusedFrom (noted note);
      refusedDay = setOn: refusedFrom (dayed setOn);
    in
    holds "code-health-reads-once-a-day-against-targets"
      "code-health doesn't start three times a day at forty past, one missed made up for, or a start isn't stopped unfailed where it says no read is due, a fault of its own stopping none, or while a call is on in the account, or it isn't in the background slice on at most one core at half the weight of other background work with its pages taken first past 2G and no limit that kills it, or a read that hangs isn't ended in twenty minutes, or it isn't handed a repository's targets, the days they were set, notes, owners and the file of its own figures, or a day it would refuse was built."
      (
        home.systemd.user.timers.code-health.Timer.OnCalendar == "*-*-* 05,11,17:40:00"
        && home.systemd.user.timers.code-health.Timer.Persistent
        && stops
        && service.Slice == "background.slice"
        && service.MemoryHigh == "2G"
        && !(service ? MemoryMax)
        && service.CPUQuota == "100%"
        && service.CPUWeight == 50
        && service.TimeoutStartSec == "20min"
        && handed [
          "--target"
          "some/long-files=3"
        ]
        && handed [
          "--set-on"
          "some/long-files=2026-11-30"
        ]
        && handed [
          "--note"
          "some/long-files=held at 50%% of $$HOME's = three"
        ]
        && refused "held as C:\\dev holds it"
        && refused "held at\nthree"
        && refused "held at\rthree"
        && refusedDay { long-files = "2026-02-30"; }
        && refusedDay { long-files = "2026-13-01"; }
        && refusedDay { long-files = "2100-02-29"; }
        && refusedDay { long-files = "2027-02-29"; }
        && refusedDay { long-files = "2026-04-31"; }
        && refusedDay { long-files = "2026-00-10"; }
        && refusedDay { long-files = "2026-11-00"; }
        && refusedDay { suppressions = "2026-11-30"; }
        && !refusedDay { long-files = "2028-02-29"; }
        && !refusedDay { long-files = "2000-02-29"; }
        && handed [
          "--owner"
          "some=someone"
        ]
        && handed [
          "--owner"
          "some/suppressions=another"
        ]
        && handed [
          "--held-in"
          "some=rules/held.nix"
        ]
      );
  # A day is read once, and again only where its read left a repository
  # out: code-health's own word, asked before each of the day's starts
  # (src/due.rs, home.nix), is that a read is due before any is made,
  # that one is due again after a read that couldn't reach a repository,
  # naming it, and that none is once a read reached them all, ending at
  # 1, the one end the unit takes as its no. It's asked as the unit asks
  # it, with no folder named, of the account's own state. Read by the
  # day's figures file alone, a read that left one out stood for the day,
  # and what an hourly read mended within the hour stayed unread until
  # the next day.
  code-health-reads-again-after-a-partial-read =
    pkgs.runCommandLocal "code-health-reads-again-after-a-partial-read"
      {
        nativeBuildInputs = [
          (pkgs.callPackage ./package.nix { })
          pkgs.git
        ];
      }
      # Kept in Nix because it is this check's whole body, run only inside
      # this derivation on the code-health Nix builds, and what it asks is
      # judged in Rust, by src/due.rs's own cases.
      ''
        export HOME=$TMPDIR XDG_STATE_HOME=$PWD/state
        export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null
        git init -q repo
        echo 'a line' > repo/file
        git -C repo add -A
        git -C repo -c user.name=someone -c user.email=someone@example.com commit -q -m "a file"
        if ! code-health due; then
          echo "no read was due before any was made" >&2
          exit 1
        fi
        code-health --repo some=$PWD/repo --ref some=HEAD --repo gone=$PWD/gone > /dev/null
        if ! code-health due | grep -q 'left out gone'; then
          echo "a read that left a repository out wasn't due again, naming it" >&2
          exit 1
        fi
        code-health --repo some=$PWD/repo --ref some=HEAD > /dev/null
        ended=0
        code-health due || ended=$?
        if [ "$ended" -ne 1 ]; then
          echo "asked again the day a read reached every repository, it ended $ended, not 1" >&2
          exit 1
        fi
        touch $out
      '';
  # The hour holds a repository to the figures the ref read holds in the
  # file it names, ahead of its machine's, so a figure raised with its
  # reason holds from the read after it's merged: read from the machine alone,
  # core's raised figures were asked of a folder's owner as counts past
  # the figure of the copy the machine was last built from. A file that
  # can't be read leaves the machine's target holding, and is warned of
  # (held-where-its-ref-does.sh).
  code-health-holds-a-repository-where-its-ref-does =
    pkgs.runCommandLocal "code-health-holds-a-repository-where-its-ref-does"
      {
        nativeBuildInputs = [
          (pkgs.callPackage ./package.nix { })
          pkgs.git
          pkgs.python3
        ];
      }
      ''
        HOME=$TMPDIR bash ${./held-where-its-ref-does.sh}
        touch $out
      '';
  # Core's own held figures reach the hour from held-counts.nix as the ref
  # read holds it, which code-health reads line by line rather than as Nix
  # does. It says here each figure and day of that file as the flake gives
  # them to core's own check, so a figure written in a form it would
  # misread, or leave out, fails at the change that wrote it rather than
  # in an hour's warning on a machine.
  code-health-reads-held-counts-as-the-flake-does =
    let
      inherit (self.lib.heldCounts) held setOn;
      wanted = pkgs.lib.concatMapStrings (measure: ''
        ${measure}=${toString held.${measure}} ${setOn.${measure}}
      '') (builtins.attrNames held);
    in
    pkgs.runCommandLocal "code-health-reads-held-counts-as-the-flake-does"
      {
        nativeBuildInputs = [ (pkgs.callPackage ./package.nix { }) ];
        inherit wanted;
        passAsFile = [ "wanted" ];
      }
      ''
        code-health own ${../../tests/rules/held-counts.nix} > read
        if ! diff "$wantedPath" read; then
          echo "code-health reads held-counts.nix otherwise than the flake does (above: the flake's, then code-health's)."
          exit 1
        fi
        touch $out
      '';

  # clippy finds nothing in code-health, its tests included.
  code-health-passes-clippy = passesClippy "code-health-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
}
# What follows runs the Linux workstation's own programs, which a Mac can't run.
// onLinux {
  # A machine's own programs come first on code-health's PATH, with core's
  # git after: stock git refuses a repository its own git keeps with an
  # extension stock git doesn't know, and left such a one unread. Core's
  # coreutils come last, for a git of the machine's that is a script: on
  # 13 November one called tr about 60 times a read and found none.
  code-health-finds-a-machines-programs-first =
    let
      # A package, and a profile kept outside the store, whose bin is searched.
      first = [
        pkgs.hello
        "/home/someone/.local/state/tools/profile"
      ];
      home = account (bareNixos [
        {
          home-manager.sharedModules = [
            self.homeModules.code-health
            {
              jitsusama.code-health = {
                path = first;
                repos.some.checkout = "/home/someone/src/some";
              };
            }
          ];
        }
      ]);
      # Written out rather than built as the module builds it.
      profile = "/home/someone/.local/state/tools/profile/bin";
      wanted = "PATH=${pkgs.hello}/bin:${profile}:${pkgs.git}/bin:${pkgs.coreutils}/bin";
    in
    holds "code-health-finds-a-machines-programs-first"
      "code-health doesn't find a machine's programs first, or lost core's git or coreutils."
      (home.systemd.user.services.code-health.Service.Environment == [ wanted ]);
}
