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
    sshAlso = [
      "-l"
      "someone-there"
    ];
  };
  keeperMac = account (bareDarwin [ (alone keeps) ]);
  # What a keeper's ask ends on, whichever ssh it asks by: the machine's
  # one host key, then what the account adds for that machine, which
  # can say no other key after it, ssh keeping the first it is given.
  endsOnItsHostKey =
    asks:
    let
      last = lib.sublist (lib.length asks - 8) 8 asks;
      known = lib.elemAt last 1;
    in
    lib.head last == "-o"
    && lib.hasPrefix "UserKnownHostsFile=/nix/store/" known
    && lib.hasSuffix "-second-copy-a-machine-host-key" known
    &&
      lib.drop 2 last == [
        "-o"
        "GlobalKnownHostsFile=/dev/null"
        "-o"
        "StrictHostKeyChecking=yes"
        "-l"
        "someone-there"
      ];
in
{
  # A Mac that keeps a machine's copies asks it each hour from a launchd
  # agent, behind everything the account runs, with the keeper's program
  # and no other; and by Apple's ssh, reading no configuration file, since
  # the ssh nix builds says «No route to host» to every machine of the
  # home network from a Mac (home.nix's asksBy).
  second-copy-is-fetched-by-a-mac =
    let
      keep = keeperMac.jitsusama.second-copy.keeps.a-machine;
      agent = keeperMac.launchd.agents.second-copy-keeps-a-machine;
      starts = agent.config.ProgramArguments;
      # launchd's interval carries every field, null where none is said.
      each = lib.filterAttrs (_: said: said != null) (lib.head agent.config.StartCalendarInterval);
    in
    holds "second-copy-is-fetched-by-a-mac"
      "a Mac's account that keeps a machine's copies doesn't ask it each hour at the minute named, with second-copy-keep run and its settings, at the lowest priority and saying how each run went in ~/Library/Logs/second-copy-keeps-a-machine.log; or it asks by another ssh than Apple's /usr/bin/ssh with -F /dev/null, as the bare ssh nix builds, which reaches no machine of the home network from a Mac; or its ask doesn't go on with that ssh's words, then the machine's one host key and no other, then what the account adds for the machine."
      (
        lib.take 3 keep.ssh == [
          "/usr/bin/ssh"
          "-F"
          "/dev/null"
        ]
        && lib.take (lib.length keep.ssh) keep.asks == keep.ssh
        && lib.length keep.asks == lib.length keep.ssh + 8
        && endsOnItsHostKey keep.asks
        && agent.enable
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
  # background, by the ssh nix builds, catching up on an hour slept
  # through; one that names neither runs nothing and lets no key in. A
  # folder past a root's bound is taken apart two folders down, which is
  # what carries the small things beside a large folder where both lie
  # in a folder that holds nothing else.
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
      keep = keeper.jitsusama.second-copy.keeps.a-machine;
      timer = keeper.systemd.user.timers.second-copy-keeps-a-machine.Timer;
    in
    holds "second-copy-stays-in-the-background"
      "second-copy answers its keeper outside background.slice, on more than one core or with no bound on its memory, or by a line that isn't the keeper's key pinned to serve with no shell; or takes a folder past a root's bound apart other than two folders down; or its hourly look does more than check; or a Linux keeper asks outside background.slice, by another ssh than the one nix builds or with other than that ssh's words, the machine's one host key and what the account adds for the machine after it, counts a run that stood down as failed, misses an hour slept through or is restarted by a switch; or an account that names neither runs something or lets a key in."
      (
        copy.bounds.Slice == "background.slice"
        && copy.rootDepth == 2
        && lib.head keep.ssh == "ssh"
        && lib.take (lib.length keep.ssh) keep.asks == keep.ssh
        && lib.length keep.asks == lib.length keep.ssh + 8
        && endsOnItsHostKey keep.asks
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
