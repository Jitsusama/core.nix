# How a node is run as a service: a systemd user unit on Linux and a
# launchd agent on a Mac, each given its words (home.nix's `node` and its
# further realms'). It changes only when how the service manager starts,
# stops and limits a node does, apart from what the node is told to do.
{
  config,
  lib,
  pkgs,
  servesIn,
}:
{
  # The node NAME, as a unit, and the unit that restarts it when a switch
  # changes how it runs, named follows-NAME, which no node's name can be,
  # as each begins with mycelium. HELD is what else its service is given,
  # such as its memory floor, which a change restarts it for too.
  linuxNode =
    name: description: words: key: realm: held:
    let
      # The node reads what it serves only as it starts, so a change to it
      # restarts the node, which the sessions outlive: on 2026-11-06 a
      # switch added the runs and the node served none.
      serves = builtins.hashString "sha256" (builtins.toJSON (servesIn realm));
      unit = {
        Description = description;
        Wants = lib.optional (key != null) "${key}.socket";
        After = lib.optional (key != null) "${key}.socket";
      };
      service = held // {
        ExecStart = lib.escapeShellArgs words;
        Environment = lib.optional (key != null) "SSH_AUTH_SOCK=%t/${key}.sock";
        # The node lets go of the sessions it carried when told to stop,
        # and redials a dropped link itself. It is started again however
        # it ends, unless systemd stopped it: a terminate signal from
        # anything else ends it cleanly too, and on 2026-11-14 one left
        # the work realm's node down for seven minutes.
        Restart = "always";
        RestartSec = "5s";
        # A stop lets the model calls it lends end first, for at most the
        # 240 s home.nix gives --lends-drain-within, while its links
        # carry the answers back. systemd's own control-group kill would
        # end each link's ssh at the same moment, cutting every call it
        # lends and charging the rooms for each retry, so the terminate
        # goes to the node alone, which ends its links itself once the
        # calls are in; whatever it leaves running when it exits, or at
        # the timeout, is killed outright. The stop timeout is said here
        # because the drain is sized within it, with a minute past it for
        # the links' ends and the store's sweep; no switch waits on it,
        # and checks.nix holds the two clocks together. A logout or
        # reboot stops the user manager on its own, shorter clock, which
        # bounds the drain there.
        KillMode = "mixed";
        TimeoutStopSec = "300s";
        # Each client, link and session it holds is a file, and at
        # systemd's 1024 a failed accept once ended the node (mycelium
        # #372). A bare number would set the hard limit too, so the hard
        # limit is named as systemd's own default, 524288, rather than
        # lowered.
        LimitNOFILE = "65536:524288";
        # It wakes with every session it carries, so it runs among them,
        # not among Joel's programs, whose tasks each wakeup would
        # preempt. What it swaps out stays compressed in memory
        # (checks.nix has the numbers): waking to read it back from the
        # disk held its calls up to 44 s.
        Slice = "agents.slice";
        MemoryZSwapWriteback = false;
      };
      # What the node runs as, and what it serves, which each start writes
      # down and the follower compares with what the switch installed. It
      # is read from every word above rather than the unit as the modules
      # left it, which would be read through the line writing it down; a
      # setting another module adds to the unit isn't followed.
      runsAs = builtins.hashString "sha256" (builtins.toJSON { inherit unit service; });
      startedAs = "${serves}-${runsAs}";
      said = "\${XDG_RUNTIME_DIR}/${name}.started-as";
      writesDown = pkgs.writeShellScript "${name}-writes-how-it-starts" ''
        printf '%s' ${startedAs} > "${said}"
      '';
      # Only a node running now is asked: one starting or draining starts
      # with what the last switch installed, so it needs no second restart.
      follows = pkgs.writeShellScript "follows-${name}" ''
        if ${config.systemd.user.systemctlPath} --user is-active --quiet ${name}.service \
          && [ "$(cat "${said}" 2> /dev/null)" != ${startedAs} ]; then
          echo "${name} started other than this switch installed it, so it restarts"
          exec ${config.systemd.user.systemctlPath} --user --no-block try-restart ${name}.service
        fi
      '';
    in
    {
      ${name} = {
        # A switch leaves the node be, and the follower below restarts it
        # without waiting on it. A switch that restarted it waited on the
        # stop, and sd-switch gives each job 120 s, shorter than a drain
        # that lets a model call end: the switch at 05:53 on 2026-11-29
        # restarted it with 134 lends in flight, failed the switch, and
        # cut 125 of them.
        Unit = unit // {
          X-SwitchMethod = "keep-old";
        };
        Service = service // {
          # A start that can't write down how it began still starts: the
          # follower then restarts it at the next switch that changes how
          # it runs, or the next login, which costs a drain, where a node
          # that didn't start would carry nothing.
          ExecStartPre = "-${writesDown}";
        };
        Install.WantedBy = [ "default.target" ];
      };
      # A switch that changes how the node runs, what it serves included,
      # restarts this, which asks for the node's restart and returns at
      # once, so the node drains while the switch goes on and starts again
      # with what the switch installed: a lowered cap, a revoked key or a
      # narrowed serve takes hold within the drain, and the store files the
      # old one named are held only that long. It isn't ordered after the
      # node: a start ordered after a node mid-restart waits for the drain,
      # and a second switch during one would wait on it past sd-switch's
      # 120 s. At login both start, and this finds the node not yet running
      # or started as installed, and asks nothing.
      "follows-${name}" = {
        Unit = {
          Description = "Restarts ${name} when a switch changes how it runs";
          X-Restart-Triggers = [
            serves
            runsAs
          ];
        };
        Service = {
          Type = "oneshot";
          RemainAfterExit = true;
          ExecStart = follows;
          Slice = "agents.slice";
        };
        Install.WantedBy = [ "default.target" ];
      };
    };
  macNode = words: log: realm: {
    enable = true;
    config = {
      ProgramArguments = words;
      # The system's own ssh first, which reads the machine's SSH config
      # and the login session's agent. The account's profile follows it,
      # since a carry runs the harness's pi-carry by name, as the Linux
      # node finds it through the session's PATH.
      EnvironmentVariables = {
        PATH = "/usr/bin:/bin:${config.home.profileDirectory}/bin";
        # What the node starts is driven from another machine, where
        # nobody can touch this one's sensor, so its commits sign with
        # the agents' key, even in a held terminal.
        SIGN_AS = "agent";
        # The node reads what it serves only as it starts, and launchd
        # reloads an agent only when its own file changes, so what it
        # serves is written into it, as a Linux node's follower is
        # restarted by it.
        MYCELIUM_SERVES = builtins.hashString "sha256" (builtins.toJSON (servesIn realm));
      };
      RunAtLoad = true;
      # Started again whenever it stops, but not more than every 30 s.
      KeepAlive = true;
      ThrottleInterval = 30;
      # Each client, link and session it holds is a file, and launchd
      # gives an agent 256. 10240 is macOS's OPEN_MAX, and the kernel
      # quietly lowers a soft limit above its kern.maxfilesperproc to that.
      # No hard limit is named, so launchd's stays, unlimited unless
      # someone lowered it.
      SoftResourceLimits.NumberOfFiles = 10240;
      StandardErrorPath = "${config.home.homeDirectory}/Library/Logs/${log}.log";
    };
  };
}
