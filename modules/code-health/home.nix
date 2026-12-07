# How messy each repository is getting, read each hour: code-health, a
# program of core's own (src/main.rs), reads every repository named in
# `jitsusama.code-health.repos` as its ref holds it in a checkout already on
# the machine, fetching nothing, and writes the day's figures to
# ~/.local/state/code-health/<date>.json: long files and crowded folders
# that don't say why, suppressions, lines repeated from elsewhere, tests
# in quarantine and the points of docs/daemons.md daemons still break;
# lint rules turned off, files nothing reaches, folders with no note and
# VM test lines; and Terraform not as tofu fmt writes it, what tflint
# finds held to all its own rules and Google's, what trivy finds insecure, what tofu validate refuses or warns of, what
# says nothing of what it is and what no tofu test tests.
# It writes hour.json beside them, each figure against the target and
# owner a repository's `targets`, `owner` and `owners` give it, with the
# reason its `notes` give a target, for cadence's hour to tell Joel, a
# repository's own figures in the file its `heldIn` names taken ahead of
# its `targets` as the ref read holds them, and the
# figure the hour before, with the first files counted, those of a file
# holding more than the day before's counts by file first, and each of
# those files' entries by the owner `folders` gives its folder;
# `cadence hour` reads it at ten past. A read keeps about two thirds of a
# core busy for a minute and a half. It runs before `cadence day`, which
# holds each figure against the days before it, so a repository getting
# messier is named the day it does.
# jitsusama.code-health.path puts a machine's own programs ahead of core's
# git, for a repository kept by a git of its own that stock git refuses;
# core's coreutils come after, for such a git that is a script.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.code-health;
  package = pkgs.callPackage ./package.nix { };
  # A target, its day, a note or an owner as its flag takes it,
  # NAME/MEASURE=VALUE.
  byMeasure =
    flag: name: values:
    lib.concatLists (
      lib.mapAttrsToList (measure: value: [
        flag
        "${name}/${measure}=${toString value}"
      ]) values
    );
  # A real day of the calendar as YYYY-MM-DD, since code-health refuses any
  # other, and a refused flag would stop it for every repository.
  calendarDay = lib.types.addCheck (lib.types.strMatching "[0-9]{4}-[0-9]{2}-[0-9]{2}") (
    text:
    let
      part = start: length: lib.toIntBase10 (builtins.substring start length text);
      year = part 0 4;
      month = part 5 2;
      day = part 8 2;
      leap = lib.mod year 4 == 0 && (lib.mod year 100 != 0 || lib.mod year 400 == 0);
      february = if leap then 29 else 28;
      lengths = [
        31
        february
        31
        30
        31
        30
        31
        31
        30
        31
        30
        31
      ];
    in
    month >= 1 && month <= 12 && day >= 1 && day <= builtins.elemAt lengths (month - 1)
  );
  # A repository's set days, each for a measure it gives a target, since
  # code-health refuses a day with none, which would stop it for all.
  setDays =
    name: repo:
    let
      untargeted = lib.filter (measure: !(repo.targets ? ${measure})) (lib.attrNames repo.setOn);
    in
    lib.throwIf (untargeted != [ ])
      "code-health: ${name}'s setOn names ${lib.concatStringsSep ", " untargeted}, which its targets don't"
      repo.setOn;
  judged = lib.concatLists (
    lib.mapAttrsToList (
      name: repo:
      byMeasure "--target" name repo.targets
      ++ byMeasure "--set-on" name (setDays name repo)
      # systemd expands a % or $ in ExecStart, which a note's prose may hold.
      ++ byMeasure "--note" name (
        lib.mapAttrs (_: lib.replaceStrings [ "%" "$" ] [ "%%" "$$" ]) repo.notes
      )
      ++ lib.optionals (repo.owner != null) [
        "--owner"
        "${name}=${repo.owner}"
      ]
      ++ byMeasure "--owner" name repo.owners
      ++ lib.concatLists (
        lib.mapAttrsToList (folder: owner: [
          "--owner"
          "${name}:${folder}=${owner}"
        ]) repo.folders
      )
    ) cfg.repos
  );
  each =
    flag: value:
    lib.concatLists (
      lib.mapAttrsToList (name: repo: [
        flag
        "${name}=${value repo}"
      ]) cfg.repos
    );
in
{
  options.jitsusama.code-health.repos = lib.mkOption {
    type = lib.types.attrsOf (
      lib.types.submodule {
        options = {
          checkout = lib.mkOption {
            type = lib.types.str;
            description = "A checkout of the repository, or its git folder.";
          };
          ref = lib.mkOption {
            type = lib.types.str;
            default = "origin/main";
            description = "The ref read, so what's measured is what was merged.";
          };
          under = lib.mkOption {
            type = lib.types.coercedTo lib.types.str lib.toList (lib.types.listOf lib.types.str);
            default = [ ];
            example = [
              "apps/web"
              "infra/web"
            ];
            description = "The repository's folders in a larger one, each path said from its top when there are several; the whole one when none.";
          };
          heldIn = lib.mkOption {
            type = lib.types.nullOr lib.types.str;
            default = null;
            example = "tests/rules/held-counts.nix";
            description = "The file of the repository that says the figures it holds itself at and the day each was set, as core's tests/rules/held-counts.nix does, by its path as the repository's files are said. Each figure it gives is read at the ref and judged by ahead of the measure's target here, so a figure raised in the repository holds from the hour it's merged rather than from the machine's next build; with none, or a file that can't be read, the targets here hold alone.";
          };
          targets = lib.mkOption {
            type = lib.types.attrsOf lib.types.number;
            default = { };
            example = {
              long-files = 0;
            };
            description = "The most each measure should be, by its name; a measure left out is unjudged.";
          };
          setOn = lib.mkOption {
            type = lib.types.attrsOf calendarDay;
            default = { };
            example = {
              suppressions = "2026-11-30";
            };
            description = "The day a measure's target was set, by its name, as YYYY-MM-DD on the machine's own calendar, as its day records are named, so the records before it don't lower it: a target raised to a figure ruled on is held there, not read as past for the week before it. A measure named here needs a target, and a day that isn't on the calendar is refused when the machine is built.";
          };
          notes = lib.mkOption {
            # No control character nor backslash, since systemd unescapes a
            # backslash in ExecStart and ends its line at a line feed or a
            # carriage return, and a broken ExecStart stops code-health for
            # every repository.
            type = lib.types.attrsOf (lib.types.strMatching "[^[:cntrl:]\\\\]*");
            default = { };
            example = {
              suppressions = "held at today's count, since each already says why";
            };
            description = "Why a measure's target is what it is, by its name, in one line with no control character or backslash, told Joel through cadence's hour when it first appears or changes.";
          };
          owner = lib.mkOption {
            type = lib.types.nullOr lib.types.str;
            default = null;
            description = "Who is told when one of the repository's measures is past its target.";
          };
          owners = lib.mkOption {
            type = lib.types.attrsOf lib.types.str;
            default = { };
            description = "Who owns a measure, by its name, ahead of the repository's owner.";
          };
          folders = lib.mkOption {
            type = lib.types.attrsOf lib.types.str;
            default = { };
            example = {
              "modules/net" = "someone";
            };
            description = "Who owns what the hour names in a folder, by its path from the repository's top, the deepest first, ahead of the measure's owner.";
          };
        };
      }
    );
    default = { };
    description = "The repositories read each hour, by the name cadence says them by.";
  };

  options.jitsusama.code-health.path = lib.mkOption {
    type = lib.types.listOf (lib.types.either lib.types.package lib.types.str);
    default = [ ];
    description = ''
      Programs code-health finds first on its PATH, ahead of the git core
      gives it, such as a git that reads a repository stock git refuses:
      packages, or the folders of profiles kept outside the store, each of
      whose bin is searched.
    '';
  };

  config = lib.mkIf (cfg.repos != { }) {
    home.packages = [ package ];

    systemd.user.services.code-health = {
      Unit = {
        Description = "Reads how messy each repository is getting";
        # A laptop asleep at both times starts both on waking; the day is
        # read once its figures are written.
        Before = [ "cadence-day.service" ];
      };
      Service = {
        Type = "oneshot";
        ExecStart = lib.escapeShellArgs (
          [ (lib.getExe package) ]
          ++ each "--repo" (repo: repo.checkout)
          ++ each "--ref" (repo: repo.ref)
          ++ lib.concatLists (
            lib.mapAttrsToList (
              name: repo:
              lib.concatMap (folder: [
                "--under"
                "${name}=${folder}"
              ]) repo.under
              ++ lib.optionals (repo.heldIn != null) [
                "--held-in"
                "${name}=${repo.heldIn}"
              ]
            ) cfg.repos
          )
          ++ judged
        );
        Environment = [
          "PATH=${
            lib.makeBinPath (
              cfg.path
              ++ [
                pkgs.git
                pkgs.coreutils
              ]
            )
          }"
        ];
        Slice = "background.slice";
        # A read keeps about two thirds of a core busy for a minute and a
        # half, and at the top of the hour on 7 December Joel's apps waited
        # for CPU past their bar beside it, at a load of 34. So it takes at
        # most one core. Its slice already sits below his apps, so its weight
        # orders it only among the background, where it still has to be done
        # by ten past: half another's, not so little that it starves.
        CPUQuota = "100%";
        CPUWeight = 50;
        # No git it asks is timed, and a timed run saying no bound of its
        # own is ended only after three hours (home-manager/home.nix), so
        # one that hung held back the next two hours' reads unsaid. The
        # longest of two days' runs on the main machine took 66 s
        # (6 December), so twenty minutes ends only a hang, in time for
        # the next hour's.
        TimeoutStartSec = "20min";
      };
    };
    systemd.user.timers.code-health = {
      Unit.Description = "Reads how messy each repository is getting, each hour";
      Timer = {
        # Clear of the hour, when most timers fire, yet with seven minutes
        # for a read held to a core before `cadence hour` reads its file at
        # ten past, and the 17:03 read in before cadence's day. To the second,
        # since systemd's minute of slack would spend one of those seven.
        OnCalendar = "*-*-* *:03:00";
        AccuracySec = "1s";
        Persistent = true;
      };
      Install.WantedBy = [ "timers.target" ];
    };
  };
}
