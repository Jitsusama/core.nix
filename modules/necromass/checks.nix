# The checks of necromass, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
  holds,
  lib,
  onLinux,
  pkgs,
  self,
  workstation,
  ...
}:
onLinux {
  # A sweep writes one line for each session that has ended, with what its
  # log, its record and its presence say of it and how it ended in the
  # mycelium's words, leaves a live, a parked and a still-written one alone
  # until thirty days unwritten drop it, writes a newer line for one resumed
  # and ended again, counts a fork's own entries only, gets past a log, a
  # state file or a humus line it can't read, holds little however long a
  # line runs, counts a day's cells ended and those that left their own
  # words, and writes the line of a log from elsewhere when asked
  # (tests/necromass-test.py), as the command itself, built. The test names
  # /proc for the processes it makes up, and reads a process's peak as
  # Linux counts it, so it runs on Linux.
  necromass-is-left-by-each-ended-cell =
    pkgs.runCommandLocal "necromass-is-left-by-each-ended-cell"
      { nativeBuildInputs = [ pkgs.python3 ]; }
      ''
        python3 ${./tests/necromass-test.py} ${pkgs.callPackage ./package.nix { }}/bin/necromass
        touch $out
      '';

  # The gatherer writes, under its machine's name, the line of each cell
  # that ended on a machine this one made, from the log, record and
  # presence it fetches and lets go, asks nothing of a machine another
  # made, leaves a running, a parked and an unsettled session alone, writes
  # none where a session moved from, judging another machine's word of a
  # move each pass, says a later log's carrying on as a septum, gets past
  # a machine out of reach, fetches only so many in a pass, passes a log
  # too long over once, reads what a machine answers as a stranger's,
  # holding nothing that swells past what it listed, asks about many
  # sessions in runs the node carries, gathers from that
  # machine alone when the node says a session on it ended, one the node
  # alone vouches for included, lays each line it writes back once in the
  # humus of the machine its cell ended on and says the one it couldn't,
  # and writes every log's line for a machine being let go
  # (tests/gather-test.py), as the commands themselves, built, with
  # tests/node-stand-in.sh for the node. The stand-in runs what a machine
  # is asked with GNU's stat and util-linux's flock, as such a machine's
  # login does, so it runs on Linux.
  necromass-is-gathered-from-machines-this-one-made =
    let
      package = pkgs.callPackage ./package.nix { };
      node = pkgs.writeShellScript "mycelium" ''exec ${pkgs.runtimeShell} ${./tests/node-stand-in.sh} "$@"'';
    in
    pkgs.runCommandLocal "necromass-is-gathered-from-machines-this-one-made"
      {
        nativeBuildInputs = [
          pkgs.python3
          pkgs.util-linux
          pkgs.zstd
        ];
      }
      ''
        python3 ${./tests/gather-test.py} ${package}/bin/necromass-gather ${package}/bin/necromass ${node}
        touch $out
      '';

  # What the gatherer counts a run's command against is what core's locked
  # mycelium holds one asked at its worker socket to, read from its source,
  # so a lock that moves the node's bound fails here rather than at a
  # machine, where an ask past it is refused before it leaves.
  necromass-asks-no-more-than-a-run-carries =
    let
      figures =
        pattern: file:
        lib.concatMap (
          line:
          let
            found = builtins.match pattern line;
          in
          lib.optional (found != null) (lib.head found)
        ) (lib.splitString "\n" (builtins.readFile file));
      carried = figures "const COMMAND_MOST: usize = ([0-9]+);" "${self.inputs.mycelium}/src/node/worker/run.rs";
      counted = figures "RUN_AT_MOST = ([0-9]+)" ./gather.py;
    in
    holds "necromass-asks-no-more-than-a-run-carries"
      "The gatherer counts a run's command against another bound than the one core's locked mycelium holds a run asked at its worker socket to, so an ask it takes to fit is refused before it leaves, or one that fits is never made."
      (lib.length carried == 1 && carried == counted);

  # A machine whose node may make others, by a provider of its realm,
  # watches that node and gathers as cells end on them, in the background
  # under a bound on its memory, with the node's own command and necromass
  # by their store paths, started with the account and again where it
  # fails, with no fence of its own, which the node would take for an
  # agent's, and gives whatever lets one of them go that realm's gatherer
  # as a program with both in place; a machine whose node makes none
  # runs no gatherer and gives none.
  necromass-is-gathered-as-cells-end-elsewhere =
    let
      making = account (bareNixos [
        self.nixosModules.workstation
        {
          home-manager.users.someone.jitsusama.mycelium = {
            realm = "harbour";
            providers = [ "/bin/cell" ];
          };
        }
      ]);
      inherit (making.systemd.user) services;
      gatherer = services.necromass-gather-harbour;
      started = lib.concatStringsSep " " (lib.toList gatherer.Service.ExecStart);
      inherit (making.jitsusama.necromass) gathers;
      none = name: lib.all (unit: !lib.hasPrefix "necromass-gather" unit) (lib.attrNames name);
      fences = [
        "NoNewPrivileges"
        "PrivateTmp"
        "PrivateMounts"
        "ProtectSystem"
        "ProtectHome"
      ];
    in
    holds "necromass-is-gathered-as-cells-end-elsewhere"
      "A machine whose node makes others doesn't watch that node for cells ending on them, runs its gatherer outside background.slice, with no bound or no ceiling on its memory, unstarted or in a fence of its own, which the node takes for an agent's, gives whatever lets a machine go no gatherer of that realm with the node's command and necromass in place, or a machine that makes none runs or gives one."
      (
        lib.hasInfix "/bin/necromass-gather watch --node %t/mycelium/harbour.sock" started
        && lib.hasInfix " --mycelium /nix/store/" started
        && lib.hasInfix " --necromass /nix/store/" started
        && gatherer.Service.Environment == [ "MYCELIUM_REALM=harbour" ]
        && gatherer.Service.Slice == "background.slice"
        && gatherer.Service.MemoryHigh == "256M"
        && gatherer.Service.MemoryMax == "1G"
        && lib.all (fence: !(gatherer.Service ? ${fence})) fences
        && gatherer.Service.Restart == "on-failure"
        && gatherer.Install.WantedBy == [ "default.target" ]
        && lib.attrNames gathers == [ "harbour" ]
        && lib.hasInfix "export MYCELIUM_REALM=harbour\n" gathers.harbour.text
        && lib.hasInfix "/bin/necromass-gather --mycelium /nix/store/" gathers.harbour.text
        && lib.hasInfix " --necromass /nix/store/" gathers.harbour.text
        && lib.hasInfix " \"$@\"\n" gathers.harbour.text
        && none (account workstation).systemd.user.services
        && (account workstation).jitsusama.necromass.gathers == { }
      );

  # A machine Joel writes code on sweeps every quarter of an hour, in the
  # background, held to a bound on what it and its reading may keep in
  # memory, catching up on one slept through, by a timer that starts with
  # the account's others.
  necromass-sweeps-in-the-background =
    let
      inherit ((account workstation).systemd.user) services timers;
    in
    holds "necromass-sweeps-in-the-background"
      "A workstation's account doesn't sweep for necromass every quarter of an hour, sweeps outside background.slice or with no bound on its memory, misses a quarter slept through, or has a timer nothing starts."
      (
        services.necromass.Service.Slice == "background.slice"
        && services.necromass.Service.MemoryHigh == "256M"
        # The account's unit holds its commands as a list.
        && lib.all (lib.hasSuffix " sweep") (lib.toList services.necromass.Service.ExecStart)
        && timers.necromass.Timer.OnCalendar == "*:0/15"
        && timers.necromass.Timer.Persistent
        && timers.necromass.Install.WantedBy == [ "timers.target" ]
      );

  # A machine that sweeps reaches necromass through omni alone: its program
  # is on omni's own PATH, and the account installs no package named
  # necromass, so `omni necromass list` is the one way in. It reads the
  # omni the account installs, built: its program has to name necromass's
  # bin folder, so an omni left unwrapped, or wrapped without necromass,
  # fails it, whatever the option says.
  necromass-is-reached-through-omni =
    let
      name = "necromass-is-reached-through-omni";
      message = "A workstation's account installs necromass, or its omni doesn't reach it.";
      inherit (account workstation) home jitsusama;
      named = wanted: lib.findFirst (package: lib.getName package == wanted) null;
      omni = named "omni" home.packages;
      necromass = named "necromass" jitsusama.omni.behind;
    in
    if named "necromass" home.packages != null || omni == null || necromass == null then
      holds name message false
    else
      pkgs.runCommandLocal name { } ''
        if ! grep -qF ${necromass}/bin ${omni}/bin/omni; then
          echo ${lib.escapeShellArg message}
          exit 1
        fi
        touch $out
      '';

  # necromass takes a process for a pi host, while a roster is torn, by its
  # command line alone, which pi's host.nix writes: so each host's and
  # conversation's unit line is run, with a node that writes down its own
  # command line, with the harness's .mjs installed and then its .ts alone,
  # and necromass is asked of each (tests/pi-hosts-are-known-to-necromass.py).
  pi-hosts-are-known-to-necromass =
    let
      # Writes its command line as /proc holds it, each word ended by a NUL.
      node = pkgs.writeShellScriptBin "node" ''printf '%s\0' "$0" "$@" > "$CMDLINE"'';
      # A runtime's proof as the harness's host-prove writes it, built from
      # nothing, since only its being named is read here.
      proof = builtins.toFile "pi-host-proof.json" (
        builtins.toJSON {
          kind = "pi-host-runtime-proof";
          version = 1;
          harness = "0000000000000000000000000000000000000000";
          files = 14;
          cases = 71;
          provenAt = "2026-11-10T11:00:00.000Z";
          runtime = builtins.unsafeDiscardStringContext "${pkgs.emptyDirectory}";
        }
      );
      someone = account (bareNixos [
        self.nixosModules.workstation
        {
          home-manager.users.someone.jitsusama.pi.hosts.one = {
            inherit proof;
            pi = "${pkgs.emptyDirectory}/pi";
            node = lib.getExe node;
          };
        }
      ]);
      inherit (someone.systemd.user) services;
      starting = lib.filter (
        name: lib.hasPrefix "pi-host-one-" name || lib.hasPrefix "pi-conversation-one-" name
      ) (lib.attrNames services);
      # systemd makes its doubled $ and % single before it runs the line.
      lineOf =
        name:
        lib.replaceStrings [ "$$" "%%" ] [ "$" "%" ] (
          lib.head (lib.toList services.${name}.Service.ExecStart)
        );
    in
    assert lib.length starting == 4;
    pkgs.runCommandLocal "pi-hosts-are-known-to-necromass" { nativeBuildInputs = [ pkgs.python3 ]; } ''
      python3 ${./tests/pi-hosts-are-known-to-necromass.py} \
        ${./necromass.py} \
        ${lib.escapeShellArg someone.jitsusama.pi-packages.root} \
        ${lib.escapeShellArgs (map lineOf starting)}
      touch $out
    '';
}
