# necromass keeps what each cell leaves when it ends: every quarter of an
# hour a sweep reads the account's pi session logs and writes one JSON line,
# a necromass, for each session that has ended and has none yet, into the
# humus, ~/.local/state/humus/<machine>/<day>.jsonl (necromass.py says what a
# line holds, how it says a cell ended and when a session has ended).
# `omni necromass list` counts a day's cells ended and those of them that
# left words of their own, for whoever tends the mycelium, and `omni
# necromass new` writes the line of a log brought from another machine,
# which no sweep here reaches. The program is on omni's PATH alone
# (../omni/home.nix), so its bare name isn't a second way in, and only
# where this module sweeps, so omni never counts against a humus nothing
# writes.
#
# It is a program a timer runs, with no daemon: a sweep after the first
# reads the humus once and then only the logs of sessions ended since, and
# whatever the account runs comes first.
#
# A machine whose node may make others, by a provider of a realm it keeps,
# gathers their necromass too, since what a made machine keeps goes with
# it when it is given back: necromass-gather (gather.py says how) watches
# that realm's node, and as a session on a machine this one made ends it
# reads that machine's ended logs over the node's run and writes each one's
# line here, under that machine's name. It gathers as it starts and once a
# day besides, so an end the node never told is still found, and `omni
# necromass gather` does it when asked. Each line it writes it lays back,
# once, in that machine's own humus, where the next cell on its quest there
# reads it. A provider that lets such a machine go runs the realm's
# gatherer first, by `jitsusama.necromass.gathers`, since the logs go with
# the machine. It lays no program on the machine it reads, starts no
# session and asks nothing of a person.
{ omni, mycelium }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  package = pkgs.callPackage ./package.nix { };
  node = lib.getExe mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
  joined = config.jitsusama.mycelium or { };
  # The realms whose node here may make machines, the home one first. One
  # that makes none has nothing to gather, so it runs no gatherer.
  makes =
    lib.optional ((joined.realm or null) != null && (joined.providers or [ ]) != [ ]) joined.realm
    ++ lib.attrNames (lib.filterAttrs (_: realm: realm.providers != [ ]) (joined.alsoJoins or { }));
  gatherer = realm: {
    Unit = {
      Description = "Brings home the necromass of cells ended on machines ${realm}'s node made";
      # Restarted after a switch reloads the units, it comes back as the
      # new one, and gathers as it starts.
      X-SwitchMethod = "restart";
    };
    Service = {
      ExecStart = lib.escapeShellArgs [
        "${package}/bin/necromass-gather"
        "watch"
        "--node"
        "%t/mycelium/${realm}.sock"
        "--mycelium"
        node
        "--necromass"
        (lib.getExe package)
      ];
      Environment = [ "MYCELIUM_REALM=${realm}" ];
      Slice = "background.slice";
      # It holds a log's line at a time and little else; what it reads of
      # a fetched log stays in the kernel's cache against this unit, as a
      # sweep's does.
      MemoryHigh = "256M";
      # What it takes of a machine's answer is bounded as it reads; this
      # is the ceiling should a bound be missed, which ends it rather
      # than the account's other work.
      MemoryMax = "1G";
      # It is given no fence of its own, no NoNewPrivileges and no mounts
      # apart from the account's, since the node takes a program with
      # either for an agent's, whose run reaches no other machine.
      # It ends only where the node's command or the humus fails it, and
      # a node restarting is back within the minute.
      Restart = "on-failure";
      RestartSec = 60;
    };
    Install.WantedBy = [ "default.target" ];
  };
  # The gatherer as whatever lets a machine go runs it, outside the
  # account's login: of this realm's node, with that node's command and
  # necromass by their store paths, and the words it is given after them.
  gathers =
    realm:
    pkgs.writeShellScript "necromass-gather-${realm}" ''
      export MYCELIUM_REALM=${lib.escapeShellArg realm}
      exec ${package}/bin/necromass-gather --mycelium ${node} --necromass ${lib.getExe package} "$@"
    '';
in
{
  imports = [ omni ];

  options.jitsusama.necromass.gathers = lib.mkOption {
    type = lib.types.attrsOf lib.types.package;
    readOnly = true;
    default = lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux (lib.genAttrs makes gathers);
    defaultText = lib.literalMD "a program for each realm whose node here may make machines";
    description = ''
      The gatherer of each realm whose node here may make machines, as a
      program that needs nothing of a login: `once <machine>` before one
      is stopped, `once --leaving <machine>` before one is let go for
      good, which takes its logs with it. Read it rather than setting
      it; a realm whose node makes none has no entry.
    '';
  };

  config.jitsusama.omni.behind = lib.mkIf pkgs.stdenv.hostPlatform.isLinux [ package ];

  config.systemd.user = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
    services =
      lib.listToAttrs (map (realm: lib.nameValuePair "necromass-gather-${realm}" (gatherer realm)) makes)
      // {
        necromass = {
          Unit = {
            Description = "Writes a necromass for each pi session that has ended";
            # An account that has never run pi has nothing to sweep, which is
            # no failure.
            ConditionPathExists = "%h/.pi/agent/sessions";
          };
          Service = {
            # Started once it runs, not once it's done: the first sweep reads
            # every log the account has, and a oneshot's start job would hold
            # the account's manager "starting" for as long.
            Type = "exec";
            ExecStart = "${lib.getExe package} sweep";
            Slice = "background.slice";
            # What it reads stays in the kernel's cache against this unit, and
            # the first sweep reads every log there is: 38 GB on one machine
            # peaked at 4.6 GB held, all but 6 MB of it cache. Past this the
            # kernel takes the cache back as the sweep goes, which cost the
            # same sweep no time; the program itself holds under 50 MB.
            MemoryHigh = "256M";
            # The first sweep reads every log and takes minutes; one still
            # running after an hour is stuck, and the next quarter starts over.
            RuntimeMaxSec = "1h";
          };
        };
      };
    timers.necromass = {
      Unit.Description = "Writes a necromass for each ended pi session every quarter of an hour";
      Timer = {
        OnCalendar = "*:0/15";
        RandomizedDelaySec = "2min";
        # A quarter slept through is swept once the machine wakes.
        Persistent = true;
      };
      Install.WantedBy = [ "timers.target" ];
    };
  };
}
