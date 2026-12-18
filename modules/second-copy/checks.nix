# The checks of second-copy, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  bareDarwin,
  bareNixos,
  holds,
  lib,
  onLinux,
  pkgs,
  self,
  ...
}:
let
  program = name: lib.getExe (pkgs.callPackage ./package.nix { program = name; });
  alone = settings: {
    home-manager.users.someone = {
      imports = [ self.homeModules.second-copy ];
      jitsusama.second-copy = settings;
    };
  };
  keeps.keeps.a-machine = {
    from = "a-machine.local";
    hostKey = "ssh-ed25519 AAAAhost";
    signer = "ssh-ed25519 AAAAsigner";
    minute = 7;
  };
  keeperMac = account (bareDarwin [ (alone keeps) ]);
in
{
  # A Mac that keeps a machine's copies asks it each hour from a launchd
  # agent, behind everything the account runs, with the keeper's program
  # and no other.
  second-copy-is-fetched-by-a-mac =
    let
      agent = keeperMac.launchd.agents.second-copy-keeps-a-machine;
      starts = agent.config.ProgramArguments;
      # launchd's interval carries every field, null where none is said.
      each = lib.filterAttrs (_: said: said != null) (lib.head agent.config.StartCalendarInterval);
    in
    holds "second-copy-is-fetched-by-a-mac"
      "a Mac's account that keeps a machine's copies doesn't ask it each hour at the minute named, with second-copy-keep run and its settings, at the lowest priority and saying how each run went in ~/Library/Logs/second-copy-keeps-a-machine.log."
      (
        agent.enable
        && lib.length starts == 3
        && lib.hasSuffix "/bin/second-copy-keep" (lib.head starts)
        && lib.elemAt starts 1 == "run"
        && lib.length agent.config.StartCalendarInterval == 1
        && each == { Minute = 7; }
        && agent.config.ProcessType == "Background"
        && agent.config.LowPriorityIO
        && agent.config.Nice == 19
        && agent.config.StandardOutPath == "/Users/someone/Library/Logs/second-copy-keeps-a-machine.log"
        && agent.config.StandardErrorPath == agent.config.StandardOutPath
      );
}
// onLinux {
  # second-copy-keep run whole against second-copy serve, through a
  # stand-in for ssh, with keys made in the build: what is fetched is
  # sealed and signed, reads back byte for byte, and is refused where
  # another hand laid it (reads-back-what-it-sealed.sh).
  second-copy-reads-back-what-it-sealed =
    pkgs.runCommandLocal "second-copy-reads-back-what-it-sealed"
      {
        nativeBuildInputs = [
          pkgs.age
          pkgs.gnutar
          pkgs.jq
          pkgs.openssh
          pkgs.zstd
        ];
      }
      ''
        ${lib.getExe pkgs.bash} ${./reads-back-what-it-sealed.sh} ${program "second-copy"} ${program "second-copy-keep"}
        touch $out
      '';

  # An account that names its keeper's key answers it by one line, the
  # key pinned to serve and to no shell, in a unit bounded in processor
  # and memory, and looks each hour at what the asks found; a Linux
  # account that keeps a machine's copies asks it each hour in the
  # background, catching up on an hour slept through; one that names
  # neither runs nothing and lets no key in.
  second-copy-stays-in-the-background =
    let
      named = account (bareNixos [
        self.nixosModules.workstation
        (alone {
          machine = "a-machine";
          keptBy = {
            machine = "its-keeper";
            key = "ssh-ed25519 AAAAkeeper";
          };
          recipients = [ "age1someone" ];
          sign = {
            key = "/a/key.pub";
            signer = "ssh-ed25519 AAAAsigner";
          };
        })
      ]);
      keeper = account (bareNixos [
        self.nixosModules.workstation
        (alone keeps)
      ]);
      unnamed = account (bareNixos [
        self.nixosModules.workstation
        (alone { machine = "a-machine"; })
      ]);
      copy = named.jitsusama.second-copy;
      looks = named.systemd.user.services.second-copy.Service;
      asks = keeper.systemd.user.services.second-copy-keeps-a-machine;
      timer = keeper.systemd.user.timers.second-copy-keeps-a-machine.Timer;
    in
    holds "second-copy-stays-in-the-background"
      "second-copy answers its keeper outside background.slice, on more than one core or with no bound on its memory, or by a line that isn't the keeper's key pinned to serve with no shell; or its hourly look does more than check; or a Linux keeper asks outside background.slice, counts a run that stood down as failed, misses an hour slept through or is restarted by a switch; or an account that names neither runs something or lets a key in."
      (
        copy.bounds.Slice == "background.slice"
        && copy.bounds.CPUQuota == "100%"
        && copy.bounds.IOSchedulingClass == "idle"
        && copy.bounds.MemoryMax == "3G"
        && lib.hasPrefix ''restrict,command="${program "second-copy"} serve /nix/store/'' copy.keptBy.line
        && lib.hasSuffix ''.json" ssh-ed25519 AAAAkeeper'' copy.keptBy.line
        && lib.hasPrefix "${program "second-copy"} check " (toString looks.ExecStart)
        && named.systemd.user.timers.second-copy.Timer.Persistent
        && asks.Service.Slice == "background.slice"
        && asks.Service.SuccessExitStatus == "75"
        && lib.hasPrefix "${program "second-copy-keep"} run " (toString asks.Service.ExecStart)
        && asks.Unit.X-RestartIfChanged == false
        && timer.OnCalendar == "*-*-* *:07:00"
        && timer.Persistent
        && !(unnamed.systemd.user.services ? second-copy)
        && unnamed.jitsusama.second-copy.keptBy.line == null
        && !(named.systemd.user.services ? second-copy-keeps-a-machine)
      );
}
