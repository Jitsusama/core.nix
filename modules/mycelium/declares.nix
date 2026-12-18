# The shapes of what a machine says of itself to mycelium (home.nix): what
# its node can't measure (`declares`), with the taints it refuses work by,
# the fences its agents run in and the doors each opens, the machine it runs
# within or that run within it, the program that proves a surface of the
# person's, the program that says where their keys go, and the one-way
# flows text crosses between realms by. They
# change only when what a machine can declare does, apart from how the
# node is run.
{
  lib,
  isLinux,
  name,
}:
rec {
  taint = lib.types.submodule {
    options = {
      key = lib.mkOption {
        type = name;
        description = "What work names to tolerate the taint.";
      };
      effect = lib.mkOption {
        type = lib.types.enum [
          "never"
          "prefer_not"
        ];
        description = ''
          How hard it refuses work that doesn't tolerate it: never, or only
          while anywhere else will do.
        '';
      };
      why = lib.mkOption {
        type = lib.types.str;
        description = "Why, for a person reading where work went.";
      };
    };
  };
  declares = lib.types.submodule {
    options = {
      reach = lib.mkOption {
        type = lib.types.listOf name;
        example = [
          "home"
          "internet"
        ];
        description = "The networks work on this machine always reaches, wherever it is.";
      };
      probes = lib.mkOption {
        type = lib.types.attrsOf (lib.types.either lib.types.str (lib.types.listOf lib.types.str));
        default = { };
        example = {
          home = "router.lan:53";
          office = [
            "/run/current-system/sw/bin/test"
            "-e"
            "/run/office"
          ];
        };
        # The node tries each every 30 seconds, giving it 3 to answer. A
        # command suits a network an address can't tell apart, such as one
        # known by its Wi-Fi or a tunnel's link; it runs with no shell.
        description = "Networks reached at times, each by a host:port or command answering only then.";
      };
      outlives = lib.mkOption {
        type = lib.types.listOf (
          lib.types.enum [
            "window_close"
            "node_restart"
            "sleep"
            "reboot"
          ]
        );
        # A held session's holder is a process of its own, apart from its
        # window and the node, which Linux keeps through a suspend.
        default = lib.optionals isLinux [
          "window_close"
          "node_restart"
          "sleep"
        ];
        description = "What a session held on this machine outlives.";
      };
      costsMoney = lib.mkOption {
        type = lib.types.bool;
        default = false;
        description = "Whether work on this machine costs money.";
      };
      # The realm's other machines take new work first, so the person's own
      # use of this one stays quick: placement ranks it after every other
      # machine heard with room, and past its ceiling after every machine
      # heard, never refusing a start nothing else takes.
      keptLively = lib.mkOption {
        type = lib.types.nullOr (
          lib.types.submodule {
            options = {
              cpu = lib.mkOption {
                type = lib.types.ints.between 0 100;
                description = ''
                  The processor pressure it stays at or under, in percent of
                  the last minute some work waited on a processor,
                  machine-wide, or of the last ten seconds where its node
                  says no minute.
                '';
              };
              memoryAvailable = lib.mkOption {
                type = lib.types.nullOr lib.types.ints.unsigned;
                default = null;
                description = "The memory it keeps available at least, in bytes.";
              };
              memoryFull = lib.mkOption {
                type = lib.types.nullOr (lib.types.ints.between 0 100);
                default = null;
                description = ''
                  The memory pressure it stays at or under, in percent of
                  the last minute all work at once waited on memory,
                  machine-wide; null where it holds to none. A node that
                  measures no memory stall, a Mac's or one whose kernel
                  keeps no pressure files, is never past it, and a mycelium
                  that predates it ignores it.
                '';
              };
              ioFull = lib.mkOption {
                type = lib.types.nullOr (lib.types.ints.between 0 100);
                default = null;
                description = ''
                  The disk pressure it stays at or under, in percent of the
                  last minute all work at once waited on its disks,
                  machine-wide or in the groups of ioFullFrom; null where it
                  holds to none. A node that measures no disk stall, a Mac's
                  or one whose kernel keeps no pressure files, is never past
                  it, and a mycelium that predates it ignores it.
                '';
              };
              ioFullFrom = lib.mkOption {
                type = lib.types.listOf lib.types.str;
                default = [ ];
                example = [ "agents.slice" ];
                description = ''
                  The control groups, as paths below the kernel's root of
                  them, whose disk pressure is read in place of the
                  machine's, the worst of them; empty reads the machine's.
                  Machine-wide counts a task held back by its own cap, as a
                  capped disk survey, so a machine can read past a ceiling
                  its work never feels.
                '';
              };
            };
          }
        );
        default = null;
        example = {
          cpu = 28;
          memoryAvailable = 24 * 1024 * 1024 * 1024;
        };
        description = ''
          The ceiling this machine is kept lively under, where the person
          works at it and the realm's other machines are to take new work
          first; null where it is ranked as any machine is.
        '';
      };
      # A Mac's pi in pi-fence's launcher can't reach its own state, so the
      # realm's agent program, pi unless `agents` names another, held there
      # for a fenced kind starts alone where the machine declares pi fences
      # itself, so it is fenced only as it fences each command it runs.
      piFencesItself = lib.mkOption {
        type = lib.types.bool;
        default = false;
        description = ''
          Whether pi here lays a sandbox profile round each command it runs,
          as a Mac's pi does from its harness, so the realm's agent program,
          as `agents` names it or else pi, held fenced or strict, starts
          alone rather than within the fence's launcher, told which fence to
          keep. Then the fence rests on that program: only the commands it
          runs are fenced, and only as it fences them itself, as pi does,
          never its own reads and calls. Refused on Linux, whose pi fences
          each command with Landlock instead, and whose node holds it so
          unasked.
        '';
      };
      # A program here has a session carried between two machines made
      # for agents, and off this machine only in the one unit named
      # here, so a module names it and no node reads it from a path a
      # program could write.
      leavesBy = lib.mkOption {
        type = lib.types.nullOr (lib.types.strMatching "[^/[:space:]]{1,128}");
        default = null;
        example = "session-mover.service";
        description = ''
          The one unit whose asking carries a session off this machine to
          a machine made for agents, by its own name: the last part of
          the path the kernel's control group of its process ends with,
          128 bytes at most, no path and no space in it. The node holds
          whoever asks to it letter for letter, takes it only from a
          unit agents' commands run in, and carries the session itself,
          judged as a session an orchestrator orders carried is; a
          session the person wrote in inside a day, and one strictly
          fenced, stay. Null names none, and then no program's asking
          carries a session off this machine. Whatever may start a unit
          of the account's may start one of this name, so name one only
          where every such program may move this machine's sessions.
        '';
      };
      taints = lib.mkOption {
        type = lib.types.listOf taint;
        default = [ ];
        description = ''
          What this machine refuses, or would rather not take, each by a key
          work tolerates it by. The machine enforces its own.
        '';
      };
      within = lib.mkOption {
        type = lib.types.nullOr another;
        default = null;
        example = {
          machine = "host-machine";
          file = "/run/host/said.json";
        };
        description = ''
          The machine this one runs within, as a virtual machine runs in its
          host, and the file, as this machine reaches it, in which the host
          says its power and room, which this machine then has as its own.
        '';
      };
      hosts = lib.mkOption {
        type = lib.types.listOf another;
        default = [ ];
        description = ''
          The machines that run within this one, each with the file, as this
          machine reaches it, that its node writes its power and room to
          each minute.
        '';
      };
      # The node adds these only to a sprout placement chooses for, so one
      # naming a machine, asking needs of its own or staying here starts as
      # asked; a mycelium that predates them ignores them.
      needsIn = lib.mkOption {
        type = lib.types.listOf needRule;
        # A rule naming neither folders nor words would name no work, so
        # it's refused rather than taken as meaning none.
        apply = map (
          rule:
          lib.throwIf (rule.folders == [ ] && rule.words == [ ])
            "jitsusama.mycelium.declares.needsIn: the rule needing ${lib.concatStringsSep ", " rule.needs} names no folder and no word"
            rule
        );
        default = [ ];
        example = [
          {
            folders = [ "src/inner" ];
            words = [ "forge.example" ];
            needs = [ "reach=inner" ];
          }
        ];
        description = ''
          What work sprouted here needs wherever placement sends it: work
          begun in one of a rule's folders or below, or whose words hold
          one of its words in any case, needs each of its needs. Work met
          only by a probe is refused while no machine's probe answers,
          rather than started where it can't work. It keeps work from a
          machine it can't work on, and is no fence: a sprout naming its
          own machine or needs, an agent's included, starts as it asks. A
          mycelium that predates this ignores it.
        '';
      };
      # The node adds these only to a sprout placement chooses for, as it
      # does needsIn; of these, only the first rule naming it applies.
      prefersIn = lib.mkOption {
        type = lib.types.listOf preferRule;
        # A rule naming neither folders nor words would name no work.
        apply = map (
          rule:
          lib.throwIf (rule.folders == [ ] && rule.words == [ ])
            "jitsusama.mycelium.declares.prefersIn: the rule preferring ${lib.concatStringsSep ", " rule.prefers} names no folder and no word"
            rule
        );
        default = [ ];
        example = [
          {
            folders = [ "src/repo" ];
            words = [ "forge.example/repo" ];
            prefers = [
              "machine=box-1"
              "cloud"
            ];
            beginsIn = "src/repo/trees";
          }
        ];
        description = ''
          What work sprouted here would rather a machine were, and where it
          then begins: work a rule's folders or words name, as needsIn
          judges them, ranks machines meeting more of its preferences
          first. It begins in the rule's beginsIn, a folder every machine it
          would rather go to must have, wherever this machine has that
          folder too, and wherever it lands, a machine placement falls
          back to included; its start stays strict, so a machine it lands
          on without the folder refuses it. Work's words are its asker's,
          so a word rule moves, and tells, any sprout whose asker names
          one, though one naming its folder with --in moves only for its
          folder. Only the first rule naming the
          work applies, so where two may name the same work, order them
          with lib.mkBefore or lib.mkOrder rather than by import. A
          preference only ranks: it opens no machine booked for another,
          never sets a need aside, and where no machine it would rather
          takes the work, placement chooses as it would have. A mycelium
          that predates this ignores it.
        '';
      };
      # A carry an orchestrator orders lands only in a kind at least as
      # strict as the session's own, behind no door it lacked, judged from
      # what each machine says here; a kind left unsaid is one no ordered carry lands in, so the
      # default refuses them all.
      fence = lib.mkOption {
        type = lib.types.submodule {
          options = lib.genAttrs [ "none" "fence" "strict" ] (
            kind:
            lib.mkOption {
              type = lib.types.nullOr doors;
              default = null;
              description = "The doors a session run ${kind} opens here, or null if none runs.";
            }
          );
        };
        default = { };
        example.strict = {
          builders = [ "remote" ];
          forges = [ "github" ];
          secrets = [ ];
        };
        description = ''
          The fences an agent session runs in here, by kind, unfenced (none),
          fenced (fence) or strictly fenced (strict), each with the doors it
          opens, so an orchestrator's carry never lands in a weaker kind, as
          each machine names it, or behind a door it lacked. The kinds aren't
          the same on each system: a Mac's strict reads the home folder but
          what pi's fence hides, where Linux's reads only what it lists, and
          it writes the account's temporary folder, yet both say strict. So a carry from Linux to a
          Mac lands looser in what its commands may read and write. Where
          the realm's agent program is held alone, on Linux and on a
          Mac declaring piFencesItself, the kind fences only the commands
          it runs, as it fences them itself, while its own reads, writes
          and calls stand outside it. So a carry from a Mac that doesn't
          declare it, to Linux or to a Mac that does, lands looser for the
          agent itself, which the carry's judge, reading kinds, can't see.
        '';
      };
    };
  };
  # Mycelium compares folders part by part, expanding nothing, so a folder
  # written from `~` or `$`, with an empty, `.` or `..` part (home itself,
  # the root alone or a trailing `/` among them), or with space at an end,
  # would match nothing, or everything.
  folder =
    lib.types.addCheck lib.types.str (
      folder:
      builtins.match "[~$].*|[[:space:]].*|.*[[:space:]]|.*/[$].*" folder == null
      && lib.all (part: part != "" && part != "." && part != "..") (
        lib.splitString "/" (lib.removePrefix "/" folder)
      )
    )
    // {
      description = "folder within home or whole, of plain parts";
    };
  # A word work may name, such as a link's host; an empty one would name
  # all work.
  word = lib.types.nonEmptyStr;
  # Each value in the shape a machine says it: a machine as a realm names
  # one, an accelerator of a kind mycelium knows, and a reach, always or by
  # a probe, system, architecture or tool as a lowercase name; cloud and
  # trees, a machine cutting them, alone. Only the shape is judged here;
  # which machine says it is placement's to find.
  need = lib.types.strMatching (
    lib.concatStringsSep "|" [
      "cloud"
      "trees"
      "machine=[a-z0-9][a-z0-9-]*"
      "accelerator=(gpu|npu)"
      "(reach|system|arch|tool)=[a-z0-9][a-z0-9_.-]*"
    ]
  );
  # Work begun in some folders, or naming some words, and what it needs,
  # each need as `mycelium sprout --need` takes it.
  needRule = lib.types.submodule {
    options = {
      folders = lib.mkOption {
        type = lib.types.listOf folder;
        default = [ ];
        example = [ "src/inner" ];
        description = "The folders, each within home unless whole, of plain parts never from ~ or $, whose work or work below needs these.";
      };
      words = lib.mkOption {
        type = lib.types.listOf word;
        default = [ ];
        example = [ "forge.example" ];
        description = "The words, such as a link's host, whose naming anywhere in work's words, in any case, needs these.";
      };
      needs = lib.mkOption {
        type = lib.types.nonEmptyListOf need;
        example = [ "reach=inner" ];
        description = "What such work needs: cloud, trees (a machine cutting them), or kind=value, as `mycelium sprout --need` takes it.";
      };
    };
  };
  # Work begun in some folders, or naming some words, as a need rule names
  # it, what it would rather a machine were, and where it then begins.
  preferRule = lib.types.submodule {
    options = {
      folders = lib.mkOption {
        type = lib.types.listOf folder;
        default = [ ];
        example = [ "src/repo" ];
        description = "The folders, each within home unless whole, of plain parts never from ~ or $, whose work or work below would rather these.";
      };
      words = lib.mkOption {
        type = lib.types.listOf word;
        default = [ ];
        example = [ "forge.example/repo" ];
        description = "The words whose naming anywhere in work's words, in any case, would rather these.";
      };
      prefers = lib.mkOption {
        type = lib.types.nonEmptyListOf need;
        example = [
          "machine=box-1"
          "cloud"
        ];
        description = "What such work would rather a machine were, at least one, a machine meeting more of them ranking first: cloud, trees (a machine cutting them), or kind=value, as `mycelium sprout --need` takes it.";
      };
      beginsIn = lib.mkOption {
        type = lib.types.nullOr folder;
        default = null;
        example = "src/repo/trees";
        description = "The folder such work begins in instead, within home unless whole, which every machine it would rather go to must have, since one without it refuses the start; it moves the work only where this machine has it too. Null begins it where it was asked.";
      };
      told = lib.mkOption {
        type = lib.types.nullOr lib.types.nonEmptyStr;
        default = null;
        example = "Cut a tree of your own and push each commit.";
        description = "What its session is told after its first words, such as how to cut a tree of its own where it begins, or null to tell it nothing more.";
      };
    };
  };
  # What a fence opens, each door named as the fence's settings name it.
  # Each is said, since a door left out would read as one shut.
  doors = lib.types.submodule {
    options = {
      builders = lib.mkOption {
        type = lib.types.listOf lib.types.str;
        description = "The builders a fenced command may build on.";
      };
      forges = lib.mkOption {
        type = lib.types.listOf lib.types.str;
        description = "The forges a fenced command may reach.";
      };
      secrets = lib.mkOption {
        type = lib.types.listOf lib.types.str;
        description = "The secrets released to a fenced command.";
      };
      # A carry lands only where no door is wider than here's, but the
      # person may allow one machine a wider door for sessions carried
      # from here. The machine there still declares every door it opens,
      # so the gain is said beside the allowance, never hidden. A name no
      # realm could give a machine fails here, rather than leaving the
      # carry refused with nothing said; a well-shaped name for a machine
      # that isn't there can't be caught here, since realms are read live.
      # Every realm's node reads this of the declaration, so a name holds in
      # each realm with a machine of that name, and a mycelium older than
      # accepted doors ignores them, so the description says both.
      accepts = lib.mkOption {
        type = byMachine accepted;
        default = { };
        example.other-machine.secrets = [ "tokens" ];
        description = "The doors each other machine, by name, may open beyond these for a session carried from here. A name holds in every realm this machine joins, and a mycelium that predates accepted doors ignores them, refusing the carry as before.";
      };
    };
  };
  # An attribute set of `type`, keyed by machines as the realm names them.
  byMachine = type: namingMachines (lib.types.attrsOf type);
  # `machines`, whose merge refuses a key no realm could name a machine,
  # saying which. `addCheck` can't: the module system rebuilds a set of
  # submodules from its functor to give them their file, dropping any
  # check added beside it, so the rebuilt set is wrapped again too. The
  # names are read from the merged set, so one under a false `mkIf` is
  # dropped first, as attrsOf drops it. The functor is still attrsOf's, so
  # two declarations of this option merged by type would lose the check;
  # declares declares it once.
  namingMachines =
    machines:
    machines
    // {
      merge =
        loc: defs:
        let
          merged = machines.merge loc defs;
          misnamed = lib.filter (machine: !name.check machine) (lib.attrNames merged);
        in
        if misnamed == [ ] then
          merged
        else
          throw "${lib.showOption loc} names ${lib.concatStringsSep ", " misnamed}, which no realm could name a machine: ${name.description}.";
      substSubModules = modules: namingMachines (machines.substSubModules modules);
    };
  # The doors of each kind a session carried from here may gain there.
  accepted = lib.types.submodule {
    options = lib.genAttrs [ "builders" "forges" "secrets" ] (
      door:
      lib.mkOption {
        type = lib.types.listOf lib.types.str;
        default = [ ];
        description = "The ${door} a carried session may gain there.";
      }
    );
  };
  # It stands beside `declares`, not within it, so a module may name its
  # own program and make no machine declare by it: `declares` is null or
  # whole. The node holds the unit whole and the program by where it
  # leads, so a shape it would pass over is refused here instead: a slash
  # at either end of the unit or at the program's end, a line break in
  # either, and a program in the store, whose path changes at each switch
  # under a node that still runs.
  provesSurfaces = lib.mkOption {
    type = lib.types.nullOr (
      lib.types.submodule {
        options = {
          unit = lib.mkOption {
            type = lib.types.strMatching "[^/\n]([^\n]*[^/\n])?";
            example = "background.slice/agents.service";
            description = ''
              The unit the program runs in, as the kernel's control group of
              its process ends after the person's service manager
              (`user@UID.service/`): its slice, where it has one, then the
              unit, on one line, opening and ending with no slash. On a Mac
              it is the label launchd starts the program under.
            '';
          };
          program = lib.mkOption {
            type = linked;
            example = "/etc/profiles/per-user/someone/bin/agents";
            description = ''
              The whole path of the program that unit runs, or of a link to
              it that only root writes, such as the per-user profile's,
              which a switch moves with the program. The node reads where
              it leads at each proof and holds that against the program
              the kernel names, so name no link an account could repoint:
              any program of the account's would then be read as the
              person's. Name no path in the store either: each switch
              changes it, and a node that still runs would go on holding
              that program to the path from before.
            '';
          };
        };
      }
    );
    default = null;
    description = ''
      The program this machine's node takes for a surface of the
      person's, such as the launcher: a start it asks, saying which
      surface asked, the node reads as the person's own. Null names none,
      and then no start is proved so. The node holds whoever asks to
      both: the unit the kernel says its process runs in, whole, and the
      program the kernel says it runs, which must be where the program
      named here leads. It is written with what the
      machine declares, so a machine declaring nothing says none. On a
      Mac the unit is launchd's label: the node holds whoever asks to
      launchd itself having started that process under the label, and to
      launchd's own word that the process runs under it. A mycelium from
      before this option passes it over.
    '';
  };
  # A program a node proves an asker by, as a path it reads where it
  # leads at each proof: whole, on one line, ending with no slash, and
  # outside the store, whose path changes at each switch under a node
  # that still runs.
  linked =
    lib.types.addCheck (lib.types.strMatching "/[^\n]*[^/\n]") (
      program: !lib.hasPrefix "${builtins.storeDir}/" program
    )
    // {
      description = "whole path on one line, ending with no slash and outside the store";
    };
  # Beside `declares` as `provesSurfaces` is, and for the same reason. It
  # names no unit: the program runs in whatever terminal the person
  # opened it in, under no unit of its own.
  provesKeys = lib.mkOption {
    type = lib.types.nullOr (
      lib.types.submodule {
        options.program = lib.mkOption {
          type = linked;
          example = "/etc/profiles/per-user/someone/bin/portal";
          description = ''
            The whole path of the program that hands the person's keys on
            to a cell's terminal, or of a link to it that only root
            writes, such as the per-user profile's, which a switch moves
            with the program. The node reads where it leads at each proof
            and holds that against the program the kernel names, so name
            no link an account could repoint, and no path in the store.
          '';
        };
      }
    );
    default = null;
    description = ''
      The program whose word this machine's node takes that the person's
      keys went to a cell, such as the portal: the node then keeps that
      it saw them write to that cell, which lets an act held to their
      line (`typedWithin`) run for it. Null names none, and then the node
      takes that word from nobody. The node holds whoever says it to
      being the person's own login, outside every session, and to running
      the program named here, read where it leads. That holds against
      habit and mistake alone: a process of the account that no fence
      holds can start the program on a terminal it made and write keys to
      it. It is written with what the machine declares, so a machine
      declaring nothing says none. A Mac's node takes that word only
      where it can tell which program a process runs, and a mycelium from
      before this option passes it over.
    '';
  };
  # One machine within another, as either names it.
  another = lib.types.submodule {
    options = {
      machine = lib.mkOption {
        type = name;
        description = "The other machine's name in the realm.";
      };
      file = lib.mkOption {
        type = lib.types.str;
        description = "The file the two share, as this machine reaches it.";
      };
    };
  };
  flow = lib.types.submodule {
    options = {
      from = lib.mkOption {
        type = name;
        description = "The realm whose text may cross.";
      };
      to = lib.mkOption {
        type = name;
        description = "The realm it may cross into.";
      };
    };
  };
}
