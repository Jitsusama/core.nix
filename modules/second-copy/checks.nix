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
  keeperMac = bareDarwin [ (alone keeps) ];
  # The settings a keeper's account hands its program, whole, as the file
  # it is run with: made here the way the module makes it, by its
  # machine's own packages, so the two are one store path exactly where
  # every word is the same. It asks by the ssh given, then by the
  # machine's one host key, then with what the account adds for that
  # machine, which comes after the key because ssh keeps the first
  # value it is given of a setting.
  handed =
    machine: asksBy:
    let
      inherit (machine) pkgs;
      home = (account machine).home.homeDirectory;
    in
    "${pkgs.writeText "second-copy-keeps-a-machine.json" (
      builtins.toJSON {
        machine = "a-machine";
        from = "a-machine.local";
        most = 8 * 1024 * 1024 * 1024;
        signer = "ssh-ed25519 AAAAsigner";
        folder = "${home}/.local/state/second-copy/a-machine";
        key = "${home}/.ssh/second-copy-a-machine";
        ssh = asksBy ++ [
          "-o"
          "BatchMode=yes"
          "-o"
          "ConnectTimeout=10"
          "-o"
          "ServerAliveInterval=30"
          "-o"
          "ServerAliveCountMax=4"
          "-o"
          "UserKnownHostsFile=${pkgs.writeText "second-copy-a-machine-host-key" "a-machine.local ssh-ed25519 AAAAhost\n"}"
          "-o"
          "GlobalKnownHostsFile=/dev/null"
          "-o"
          "StrictHostKeyChecking=yes"
          "-l"
          "someone-there"
        ];
      }
    )}";
in
{
  # A Mac that keeps a machine's copies asks it each hour from a launchd
  # agent, behind everything the account runs, with the keeper's program
  # and no other; and by Apple's ssh, reading no configuration file, since
  # the ssh nix builds says «No route to host» to every machine of the
  # home network from a Mac (home.nix's asksBy).
  second-copy-is-fetched-by-a-mac =
    let
      agent = (account keeperMac).launchd.agents.second-copy-keeps-a-machine;
      starts = agent.config.ProgramArguments;
      # launchd's interval carries every field, null where none is said.
      each = lib.filterAttrs (_: said: said != null) (lib.head agent.config.StartCalendarInterval);
    in
    holds "second-copy-is-fetched-by-a-mac"
      "a Mac's account that keeps a machine's copies doesn't ask it each hour at the minute named, with second-copy-keep run and its settings, at the lowest priority and saying how each run went in ~/Library/Logs/second-copy-keeps-a-machine.log; or it asks by another ssh than Apple's /usr/bin/ssh with -F /dev/null, as the bare ssh nix builds, which reaches no machine of the home network from a Mac; or the settings its program is handed don't go on with that ssh's words, then the machine's one host key and no other, then what the account adds for the machine, or say another folder, key, bound or signer than the account does."
      (
        agent.enable
        && lib.length starts == 3
        && lib.hasSuffix "/bin/second-copy-keep" (lib.head starts)
        && lib.elemAt starts 1 == "run"
        &&
          lib.elemAt starts 2 == handed keeperMac [
            "/usr/bin/ssh"
            "-F"
            "/dev/null"
          ]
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
  # sealed and signed, reads back byte for byte, a path at a time or all
  # of it in one run, opens by the line the keeper's note gives, and is
  # refused where another hand laid it (reads-back-what-it-sealed.sh).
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
  # background, by the ssh nix builds, which a Linux machine has no
  # other than, catching up on an hour slept through; one that names
  # neither runs nothing and lets no key in. A folder past a root's
  # bound is taken apart two folders down, held here because it is a
  # ruling and not a taste: one fewer and the small things beside a large
  # folder are left out with it, where both lie in a folder that holds
  # nothing else.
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
      keeper = bareNixos [
        self.nixosModules.workstation
        (alone keeps)
      ];
      unnamed = account (bareNixos [
        self.nixosModules.workstation
        (alone { machine = "a-machine"; })
      ]);
      copy = named.jitsusama.second-copy;
      looks = named.systemd.user.services.second-copy.Service;
      asks = (account keeper).systemd.user.services.second-copy-keeps-a-machine;
      timer = (account keeper).systemd.user.timers.second-copy-keeps-a-machine.Timer;
    in
    holds "second-copy-stays-in-the-background"
      "second-copy answers its keeper outside background.slice, on more than one core or with no bound on its memory, or by a line that isn't the keeper's key pinned to serve with no shell; or takes a folder past a root's bound apart other than two folders down; or its hourly look does more than check; or a Linux keeper asks outside background.slice, by another ssh than the one nix builds or with settings that don't go on with that ssh's words, the machine's one host key and what the account adds for the machine after it, counts a run that stood down as failed, misses an hour slept through or is restarted by a switch; or an account that names neither runs something or lets a key in."
      (
        copy.bounds.Slice == "background.slice"
        && copy.rootDepth == 2
        && copy.bounds.CPUQuota == "100%"
        && copy.bounds.IOSchedulingClass == "idle"
        && copy.bounds.MemoryMax == "3G"
        && lib.hasPrefix ''restrict,command="${program "second-copy"} serve /nix/store/'' copy.keptBy.line
        && lib.hasSuffix ''.json" ssh-ed25519 AAAAkeeper'' copy.keptBy.line
        && lib.hasPrefix "${program "second-copy"} check " (toString looks.ExecStart)
        && named.systemd.user.timers.second-copy.Timer.Persistent
        && asks.Service.Slice == "background.slice"
        && asks.Service.SuccessExitStatus == "75"
        && toString asks.Service.ExecStart == "${program "second-copy-keep"} run ${handed keeper [ "ssh" ]}"
        && asks.Unit.X-RestartIfChanged == false
        && timer.OnCalendar == "*-*-* *:07:00"
        && timer.Persistent
        && !(unnamed.systemd.user.services ? second-copy)
        && unnamed.jitsusama.second-copy.keptBy.line == null
        && !(named.systemd.user.services ? second-copy-keeps-a-machine)
      );
}
