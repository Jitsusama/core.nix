# The checks of spend-watch, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  self,
  workstation,
  ...
}:
{
  # spend-watch only watches, so it yields to whatever the account runs, and
  # comes back when it fails, waiting longer each time it fails again.
  spend-watch-stays-in-the-background =
    let
      service = (account workstation).systemd.user.services.spend-watch.Service;
    in
    holds "spend-watch-stays-in-the-background"
      "spend-watch runs outside background.slice, isn't restarted when it fails, restarts a failing start without waiting longer each time, or takes its status with it when it stops."
      (
        service.Slice == "background.slice"
        && service.Restart == "on-failure"
        && service.RestartSteps > 0
        && service ? RestartMaxDelaySec
        && service.RuntimeDirectoryPreserve == "yes"
      );

  # What spend-watch reads and writes through the cache is charged to its
  # unit: 2.1 GiB of it on 12 December, in the eight minutes after a start,
  # where the daemon itself never held 700 MiB. Past this line the kernel
  # takes memory back from the unit alone and slows it, its cache where
  # that is what it holds over the line, and the unit names no line past
  # which it is killed. This reads the unit's text, not what a machine
  # runs: a figure set by hand on one outranks it there.
  spend-watch-holds-its-cache-back =
    let
      service = (account workstation).systemd.user.services.spend-watch.Service;
    in
    holds "spend-watch-holds-its-cache-back"
      "spend-watch's unit names no line past which its cache is taken back, or another than 1536M, or names one past which it is killed, so a start may again charge gigabytes of cache to the slice the machine asks first for memory, or the watch may die of its own reading."
      ((service.MemoryHigh or null) == "1536M" && !(service ? MemoryMax));
}
// onLinux {
  # spend-watch reads the config an account gets: it's refused at build by
  # the watch's own check-config, which builds it and runs its tests on the
  # way, and the service starts the watch with that file.
  spend-watch-accepts-its-configuration =
    let
      home = account workstation;
      file = home.xdg.configFile."spend-watch/config.json".source;
      # Every option set, so each shape the module renders is one the
      # daemon reads: a feed for a budget, the Claude plan's as a machine
      # names it for its plan, budgets with their allowances and a price, a
      # cap of the account's own, a zone, and another machine whose logs are
      # brought here.
      fed = account (bareNixos [
        self.nixosModules.workstation
        {
          home-manager.users.someone.jitsusama.spend-watch = {
            feeds.provider = {
              label = "the provider";
              command = [
                "provider-feed"
                "run"
              ];
              environment.REGION = "north";
              budget = "provider";
            };
            budgets = {
              provider = {
                label = "the provider's cap";
                kind = "cap";
                whose = "employer";
                default = true;
                allowances.week = {
                  allowance = 400;
                  windowHours = 168;
                  resets = "2026-11-09T05:00:00Z";
                };
              };
              plan = {
                label = "the plan";
                kind = "plan";
                whose = "own";
                providers = [ "plan-code" ];
                price.dollars = 20;
                allowances.window = {
                  unit = "share";
                  windowHours = 5;
                  warn = 0.8;
                };
              };
            };
            feeds.claude = {
              label = "Claude";
              command = [ (lib.getExe home.jitsusama.spend-watch.claudePlanFeed) ];
              budget = "plan";
            };
            cap.allowance = 4000;
            rent = {
              samples = "/var/lib/someone/machines.jsonl";
              named = [ "rent-" ];
              shapes.big = 2;
              disks.fast = 0.1;
            };
            zone = "America/Toronto";
            premium = [ "big-model" ];
            detectors.notesOnly = [ "spikes" ];
            machine = "slate";
            machines.teal = { };
          };
        }
      ]);
    in
    pkgs.runCommandLocal "spend-watch-accepts-its-configuration"
      {
        inherit file;
        fed = fed.xdg.configFile."spend-watch/config.json".source;
        service = home.systemd.user.services.spend-watch.Service.ExecStart;
      }
      ''
        case "$service" in
          *"--config $file run") ;;
          *)
            echo "The service doesn't start spend-watch with the account's config: $service"
            exit 1
            ;;
        esac
        touch $out
      '';

  # spend-watch's tests run as it builds: each cap counting only its
  # budget's spend, a burn found and named, and a finding settled once.
  spend-watch-counts-each-budget-apart = pkgs.callPackage ./package.nix { };

  # clippy finds nothing in spend-watch, its tests included.
  spend-watch-passes-clippy = passesClippy "spend-watch-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
}
