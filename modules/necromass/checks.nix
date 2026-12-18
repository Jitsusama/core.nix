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
  # and ended again, counts a fork's own entries only, carries the last its
  # session was told of its own record, by when it was said and never from a
  # line the harness wouldn't write or a day older than one unread, says a
  # session that ended itself unfinished, as the harness's fallow record
  # holds its end, ended by autolysis and where what it held went, never
  # from an end it carried on past or one another made, gets past a log, a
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

  # The gatherer keeps, under its machine's name, the line of each cell
  # that ended on a machine this one made, as that machine's own necromass
  # answers it of the log read where it lies, which writes it into that
  # machine's own humus too, a log an ask, at the lowest priority there
  # and stopped at the seconds given; takes no more of a log than its line, and
  # says what a pass took of a machine, its asks, their bytes and their
  # seconds, no pause among them; asks
  # nothing of a machine another made or of one named as this one is,
  # leaves a running, a parked and an unsettled session alone, takes none
  # where a session moved from, though one carried from this machine
  # ended where it went, judging another machine's word of a move each
  # pass, says a later log's carrying on beside it as a septum, gets past
  # a machine out of reach and a log one fails to answer for, has only so
  # many read in a pass, eight unless told, counting only logs read,
  # passes a log too long over until its bound moves, reads what a
  # machine answers as a stranger's, an answer past its bytes or its
  # lines left unread and only the end kept of what its run complains of,
  # takes a line only as the line it asked for, by its known fields and
  # up to its length, under the machine the node's run reached, asks a
  # machine with no necromass nothing more, saying it once, passes over a
  # log a machine's necromass fails on at no other's cost, for as long as
  # that necromass is the one it has, ends as its unit expects when asked
  # to stop, asks about many sessions a few at a time, asks machines one
  # at a time and a pause apart, says each machine as it is done where it
  # watches and a log it left alone again only once what became of it
  # changes, gathers from that machine alone, once its log has settled,
  # when the node says a session on it ended, one the node alone vouches
  # for included, tries an end it couldn't read and a machine a pass
  # wasn't done with so often and says each it gives up, says an end on a
  # machine since let go, watches on past a pass that fails, soon again
  # and said once where the node didn't answer, ends itself as its unit
  # reads it, saying which, where one machine's part of a pass ran past
  # its seconds or its bytes, a run was refused or the node refuses the
  # watch, a pass asked for going on past each, gives an ask no longer
  # than is left of what the watch gives a machine, so one slow to read a
  # log leaves it for a later pass, uncounted, and the watch goes on,
  # asks a machine that takes only work tolerating what it minds again as
  # tolerating it, the watch too where that machine's own node refuses
  # the run for it, and says the end of what a run complained of last,
  # and has every log's line for a machine being let go, naming who let
  # it go on what still ran there, and ending as one owed a line wherever
  # it can't tell that none is, whoever reads its answer
  # (tests/gather-test.py), as the commands themselves, built, with
  # tests/node-stand-in.sh for the node. The stand-in runs what a machine
  # is asked with GNU's stat, nice and timeout, as such a machine's login
  # does, so it runs on Linux.
  necromass-is-gathered-from-machines-this-one-made =
    let
      package = pkgs.callPackage ./package.nix { };
      node = pkgs.writeShellScript "mycelium" ''exec ${pkgs.runtimeShell} ${./tests/node-stand-in.sh} "$@"'';
    in
    pkgs.runCommandLocal "necromass-is-gathered-from-machines-this-one-made"
      { nativeBuildInputs = [ pkgs.python3 ]; }
      ''
        python3 ${./tests/gather-test.py} ${package}/bin/necromass-gather ${package}/bin/necromass ${node}
        touch $out
      '';

  # What the gatherer counts a run's command against is what core's locked
  # mycelium holds one asked at its worker socket to, read from its source,
  # so a lock that moves the node's bound fails here rather than at a
  # machine, where an ask past it is refused before it leaves. It is
  # counted there as here: each word and the space before the next.
  # tests/node-stand-in.sh counts so too, and on one made machine's own
  # node a run of 8,192 bytes was taken and one of 8,193 refused.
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
      run = "${self.lib.mycelium}/src/node/worker/run.rs";
      carried = figures "const COMMAND_MOST: usize = ([0-9]+);" run;
      over = figures " *if command\\.iter\\(\\)\\.map\\(\\|word\\| word\\.len\\(\\) \\+ 1\\)\\.sum::<usize>\\(\\) > (COMMAND_MOST \\+ 1) \\{" run;
      counted = figures "RUN_AT_MOST = ([0-9]+)" ./gather.py;
    in
    holds "necromass-asks-no-more-than-a-run-carries"
      "The gatherer counts a run's command against another bound than the one core's locked mycelium holds a run asked at its worker socket to, or that node no longer counts a run as its words joined by spaces, so an ask the gatherer takes to fit is refused before it leaves, or one that fits is never made."
      (lib.length carried == 1 && carried == counted && over == [ "COMMAND_MOST + 1" ]);

  # What the gatherer reads by name is still named so by who says it: the
  # machine that made one, in the row core's locked mycelium answers of a
  # machine, without which it would take every machine for another's and
  # say it made none, and when that row says the machine booted and was
  # measured, without which one stopped and started between two looks
  # would go ungathered; what necromass says first of a log it couldn't
  # read, by which a log passed over for good is told from one tried
  # again; what necromass takes to write one log's line and answers
  # of it, by which a machine is asked and its line taken; and what
  # core's locked mycelium says of a run a machine's node refused, by
  # which the watch ends itself, and of a machine that takes only work
  # tolerating what it minds, by which such a machine is asked again. A
  # machine's
  # necromass is its image's, so this holds the two only as this
  # repository has them together. And where the harness writes what it
  # summed of a closed day's idle cells, the word such a file names itself
  # by and the bytes it may be, by which a machine's sum is found, taken
  # and kept: a harness that moved any of the three would write sums the
  # gatherer passes over, saying nothing. And the words the harness's
  # count of a machine's own pains takes one by, which the watch says its
  # own in: a count that took others would keep none of them, and say so
  # only to a program that reads nothing it says. And the words core's
  # locked mycelium takes an ask of how sessions stand on another machine
  # by and says an end and its asker in, by which a line names who asked
  # its end: a node that said them otherwise would be asked in vain, and
  # every line would say no asker, as its log alone does.
  necromass-gathers-by-words-still-said =
    let
      saying = file: words: lib.all (some: lib.hasInfix some (builtins.readFile file)) words;
      taken = [
        "\"--machine\""
        "\"--state\""
        "\"--humus\""
        "\"--format\""
        "\"--ended-by\""
        "choices=[\"count\", \"sweep\", \"write\"]"
        "{\"schema\": \"necromass.written/1\", \"into\": str(day), \"line\": line}"
      ];
    in
    holds "necromass-gathers-by-words-still-said"
      "Core's locked mycelium no longer names the machine that made one `made_by` in what it answers of a machine, or when it booted `booted.at` and was measured `measured_at`, so the gatherer takes none for booted since its pass, no longer says of a run a machine's node refused what the gatherer's watch ends itself on, or of a machine that takes only tolerating work the flags the gatherer asks it again with, or no longer names the key a machine being emptied refuses work by, or one whose work disk is full, as the gatherer says each, necromass no longer says of a log it couldn't read what the gatherer tells that by, or no longer takes the words a machine is asked to write a line with or answers the line as the gatherer reads it, so the gatherer finds no machine it made, watches on past a refusal, reads no machine being emptied or too full for new work, tries for good a log no necromass reads, or takes no line; or the harness no longer writes what it summed of a day's idle cells where the gatherer looks for it, under the word and within the bytes the gatherer takes one by, so no machine's sum comes home; or the harness's count of a machine's own pains no longer takes one in the words the gatherer's watch says its own in, so a watch the node doesn't hear is found by nobody; or core's locked mycelium no longer takes `stands --on` or says an end, how it came and who asked it in the words the gatherer reads them by, so no line names who asked its end; or core's locked mycelium no longer says whether a machine takes work in the word the gatherer's watch reads it by, so no machine come back into reach is gathered."
      (
        saying "${self.lib.mycelium}/src/facts.rs" [
          "    pub made_by: Option<String>,"
          "    pub state: Readiness,"
          "    pub measured_at: String,"
          "    pub booted: Option<Booted>,"
          "#[serde(rename_all = \"lowercase\")]\npub enum Readiness {\n    /// It takes work.\n    Ready,"
        ]
        && saying ./gather.py [
          "READY = \"ready\""
          "name: Ours(within(row, \"state\") == READY, boot_of(row))"
          "moment(within(row, \"booted\", \"at\")), moment(within(row, \"measured_at\"))"
        ]
        && saying "${self.lib.mycelium}/src/facts/booted.rs" [ "    pub at: String," ]
        && saying "${self.lib.mycelium}/src/link/runs.rs" [ "{here} refused the run: {why}" ]
        && saying ./gather.py [ "REFUSED = \"refused the run: \"" ]
        && saying "${self.lib.mycelium}/src/placement/said.rs" [
          "format!(\" --tolerate {}\", taint.key)"
          "format!(\": ask again with{}\", flags.concat())"
        ]
        && saying ./gather.py [ "MINDS = re.compile(r\": ask again with((?: --tolerate " ]
        && saying "${self.lib.mycelium}/src/placement.rs" [
          "pub const CORDONED: &str = \"cordoned\";"
        ]
        && saying ./gather.py [ "EMPTYING = \"cordoned\"" ]
        && saying "${self.lib.mycelium}/src/placement.rs" [
          "pub const DISK_FULL: &str = \"disk-full\";"
        ]
        && saying ./gather.py [ "FULL = \"disk-full\"" ]
        && saying ./necromass.py [ "fail(FAILED, \"the log couldn't be read\"" ]
        && saying ./necromass.py taken
        && saying ./gather.py [
          "\"x the log couldn't be read\""
          "within(held, \"line\"), Path(words(within(held, \"into\"))"
        ]
        && saying ./far.sh [
          "necromass write \"$log\" --machine \"$machine\""
          "--state \"$state\" --humus \"$humus\" --format json"
        ]
        && saying ./gather.py [ "asked += [\"--ended-by\", by] if by else []" ]
        && saying ../../harness/scripts/idle-cells-day.ts [
          "export const DAY_SCHEMA = \"idle-day.v1\";"
          "export const DAY_MOST_BYTES = 2048;"
        ]
        && saying ../../harness/extensions/observability-workflow/idle-day.ts [
          "folder: string = stateDir(\"idle-day\"),"
          "return join(folder, `\${day}.json`);"
        ]
        && saying ./gather.py [
          "SUM_SCHEMA = \"idle-day.v1\""
          "SUM_AT_MOST = 2048"
        ]
        && saying ../../harness/scripts/own-pain.ts [
          "if (argv[0] === \"met\") return said(argv.slice(1), say, now, uid);"
          "const [kind, name, ...rest] = argv;"
          "(kind !== \"refused\" && kind !== \"failed\") ||"
          "const NAME = /^[A-Za-z0-9_.-]{1,60}$/u;"
        ]
        && saying "${self.lib.mycelium}/src/main/stands_asked.rs" [
          "    #[arg(long, value_name = \"MACHINE\")]\n    on: Option<String>,"
        ]
        && saying "${self.lib.mycelium}/src/wire/stands.rs" [
          "#[serde(tag = \"is\", rename_all = \"lowercase\")]"
          "    Ended {"
          "        how: Option<String>,"
          "        asked_by: Option<String>,"
        ]
        && saying ./gather.py [
          "[ask.mycelium, \"stands\", \"--on\", machine, *sessions, \"-o\", \"json\"]"
          "(within(one, \"is\"), within(one, \"how\")) == (\"ended\", \"asked\")"
          "words(within(one, \"asked_by\"))"
        ]
        && saying ./gather.py [
          "[runs, quiet, count, \"met\", \"failed\", PAINED, said]"
          "PAINED = \"necromass-gather\""
        ]
        && saying ./far.sh [
          "idle=\"$state/idle-day\""
          "summed=2049"
          "\"$idle\"/[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].json"
        ]
      );

  # A machine whose node may make others, by a provider of its realm,
  # watches that node and gathers as cells end on them, in the background
  # under a bound and a ceiling on its memory, what it reads and writes
  # counted, with the node's own command by its store
  # path, told what runs the machine's count of its own pains and where
  # the harness keeps it, started with the account and again where it
  # fails, more slowly each time, a stop it was asked for being no
  # failure and one it made itself, at what it is held to, being its
  # last, and with no fence of its own, which the
  # node would take for an agent's, and one for each further realm it
  # joins whose node may, and gives whatever lets one of them go each such
  # realm's gatherer as a program with both in place; a machine whose node
  # makes none, in a realm or in none, runs no gatherer and gives none.
  necromass-is-gathered-as-cells-end-elsewhere =
    let
      making = account (bareNixos [
        self.nixosModules.workstation
        {
          home-manager.users.someone.jitsusama.mycelium = {
            realm = "harbour";
            providers = [ "/bin/cell" ];
            alsoJoins.strand.providers = [ "/bin/cell" ];
            alsoJoins.shoal = { };
          };
        }
      ]);
      joining = account (bareNixos [
        self.nixosModules.workstation
        { home-manager.users.someone.jitsusama.mycelium.realm = "harbour"; }
      ]);
      inherit (making.systemd.user) services;
      gatherer = services.necromass-gather-harbour;
      further = services.necromass-gather-strand.Service;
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
      "A machine whose node makes others doesn't watch that node for cells ending on them, or a further realm's node that does, runs its gatherer outside background.slice, with no bound or no ceiling on its memory, what it reads and writes uncounted or what it writes a second unheld, told of no count of the machine's own pains to say its own into, unstarted, restarted as fast each time or after it ended itself at what it is held to, by another exit than the gatherer ends itself with, failed by a stop it was asked for or in a fence of its own, which the node takes for an agent's, gives whatever lets a machine go no gatherer of such a realm with the node's command in place, or a machine whose node makes none, in a realm or in none, runs or gives one."
      (
        lib.hasInfix "/bin/necromass-gather watch --node %t/mycelium/harbour.sock" started
        && lib.hasInfix " --mycelium /nix/store/" started
        && !lib.hasInfix "--necromass" started
        && lib.hasInfix " --says-pain /nix/store/" started
        && lib.hasSuffix "/current/scripts/own-pain.ts" started
        && gatherer.Service.Environment == [ "MYCELIUM_REALM=harbour" ]
        && gatherer.Service.Slice == "background.slice"
        && gatherer.Service.MemoryHigh == "256M"
        && gatherer.Service.MemoryMax == "1G"
        && gatherer.Service.IOAccounting
        && gatherer.Service.IOWriteBandwidthMax == "%h 1M"
        && lib.all (fence: !(gatherer.Service ? ${fence})) fences
        && gatherer.Service.Restart == "on-failure"
        && gatherer.Service.SuccessExitStatus == 143
        && gatherer.Service.RestartSteps == 6
        && gatherer.Service.RestartMaxDelaySec == "1h"
        && gatherer.Service.RestartPreventExitStatus == 70
        && lib.hasInfix "\nOVER = 70\n" (builtins.readFile ./gather.py)
        && gatherer.Install.WantedBy == [ "default.target" ]
        && lib.hasInfix " watch --node %t/mycelium/strand.sock" (
          lib.concatStringsSep " " (lib.toList further.ExecStart)
        )
        && further.Environment == [ "MYCELIUM_REALM=strand" ]
        && !(services ? necromass-gather-shoal)
        &&
          lib.attrNames gathers == [
            "harbour"
            "strand"
          ]
        && lib.hasInfix "export MYCELIUM_REALM=strand\n" gathers.strand.text
        && lib.hasInfix "/bin/necromass-gather --mycelium /nix/store/" gathers.harbour.text
        && !lib.hasInfix "--necromass" gathers.harbour.text
        && lib.hasInfix " --humus /home/" gathers.harbour.text
        && lib.hasInfix "/humus \\\n" gathers.harbour.text
        && lib.hasInfix "/necromass/gathered \\\n" gathers.harbour.text
        && lib.hasInfix "/.pi/agent/sessions \\\n" gathers.harbour.text
        && lib.hasInfix " \"$@\"\n" gathers.harbour.text
        && none (account workstation).systemd.user.services
        && none joining.systemd.user.services
        && (account workstation).jitsusama.necromass.gathers == { }
        && joining.jitsusama.necromass.gathers == { }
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
