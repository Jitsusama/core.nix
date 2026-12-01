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
