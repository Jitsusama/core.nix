# How a node is run as a service: a systemd user unit on Linux and a
# launchd agent on a Mac, each given its words (home.nix's `node` and its
# further realms'). It changes only when how the service manager starts,
# stops and limits a node does, apart from what the node is told to do.
{
  config,
  lib,
  pkgs,
  servesIn,
  kits,
}:
let
  # What a node's service adds to its environment where the machine
  # has its nodes begin no session again after a boot (home.nix's
  # `bootBeginsNone`): the variable set to one word, since mycelium
  # reads an empty one as unsaid. It is said here and not among the
  # node's words, so a build from before the word, as a node's link may
  # name, reads past it where a flag would end it as it starts.
  beginsNone = lib.optionalAttrs config.jitsusama.mycelium.bootBeginsNone {
    MYCELIUM_BOOT_BEGINS_NONE = "1";
  };
  # Where the machine says its sessions' harness keeps its work
  # (harness-state.nix's `harnessState`), the folder as it was written. A
  # machine that says none names the variable nowhere, and a node told
  # nothing reads its own account's state home, as before the word.
  harnessKeeps = lib.optionalAttrs (config.jitsusama.mycelium.harnessState != null) {
    MYCELIUM_HARNESS_STATE = config.jitsusama.mycelium.harnessState;
  };
  # What each node's environment is told beyond its words.
  told = beginsNone // harnessKeeps;
  # The store's own commands, the account's where its home names them.
  nix = if config.nix.package != null then config.nix.package else pkgs.nix;
  store = lib.getExe' nix "nix-store";
  # What roots, as a node starts, the kit its link leads to
  # (kits/roots-its-kit.sh says why).
  rootsItsKit = pkgs.callPackage ./kits/roots-its-kit.nix { inherit nix; };
in
{
  # The node NAME, as a unit. HELD is what else its service is given, such
  # as its memory floor.
  linuxNode =
    name: description: words: key: held:
    let
      # The node starts as the build its own link names, where a take
      # pointed it at one and it is given a key, and as this build
      # otherwise, with the key a take must be signed by
      # (starts-its-link.sh says how). `own`
      # keeps the build's string context, so `holds` still roots it; a
      # build taken is rooted by the node, as `links/mycelium.taken`.
      # With no --state the node finds its folder from the service
      # manager's XDG_STATE_HOME, or ~/.local/state, which is what %S
      # says.
      own = lib.removeSuffix "/bin/mycelium" (lib.head words);
      at = lib.lists.findFirstIndex (word: word == "--state") null words;
      state = if at == null then "%S/mycelium" else lib.elemAt words (at + 1);
      takeKey = config.jitsusama.mycelium.takeKey;
      # The first word is the key a build that knows one key reads,
      # '' where there is none, and the words after it the rest.
      takeKeys = lib.concatStringsSep " " (
        [ (if takeKey == null then "" else takeKey) ] ++ config.jitsusama.mycelium.takeKeysAlso
      );
      startsItsLink = pkgs.writeShellApplication {
        name = "starts-its-link";
        runtimeInputs = [ pkgs.coreutils ];
        text = builtins.readFile ./starts-its-link.sh;
      };
      start = lib.escapeShellArgs (
        [
          (lib.getExe startsItsLink)
          state
          own
          takeKeys
          "--"
        ]
        ++ lib.tail words
      );
      # The node's start written whole into one file, which refers to
      # every store path it names, its build, lend and kit among them, so
      # rooting it keeps them all. A kit the node is given by a link, which
      # its words name no store path of, is kept by a root of its own, of
      # the folder the link leads to as the node starts (`kit` below): the
      # node keeps that folder for its runs and its record, whatever the
      # link leads to since. What it serves is read through the config
      # folder, outside the store, so the generation keeps that.
      holds = pkgs.writeText "${name}-holds" start;
      timeout = lib.getExe' pkgs.coreutils "timeout";
      root = "%S/mycelium/${name}.running";
      # The link the node is given its kit by, where it is given one,
      # and where the folder it leads to is rooted.
      kit = kits.followed words;
      kitRoot = "%S/mycelium/${name}.kit";
      unit = {
        Description = description;
        Wants = lib.optional (key != null) "${key}.socket";
        After = lib.optional (key != null) "${key}.socket";
      };
      service = held // {
        # A kept node reads the store files its start named for as long as
        # it runs, and a switch no longer restarts it (below), so its own
        # generation was all that kept them: five newer generations and a
        # collection later, a node running for days could find its lend
        # gone. Each start roots what it names in the node's own state
        # folder, replacing the last start's root, so the files stay until
        # the next start reads newer ones. A failed root is said in the
        # journal and the node starts anyway, as it did before; one held
        # up by a stuck daemon is asked to end after 30 s and killed 5 s
        # on, inside systemd's start timeout, rather than keeping the node
        # down. Its stop lets the root go, so a node that has stopped keeps
        # nothing alive. The kit a link leads to is rooted by a step of its
        # own, bounded the same way, which names the link and no store path
        # of a kit, so a switch that lays another kit moves no word here.
        ExecStartPre = [
          "-${timeout} -k 5 30 ${store} --add-root ${root} --realise ${holds}"
        ]
        ++ lib.optional (kit != null) "-${lib.getExe rootsItsKit} ${kitRoot} ${kit}";
        ExecStopPost =
          "-${lib.getExe' pkgs.coreutils "rm"} -f ${root}" + lib.optionalString (kit != null) " ${kitRoot}";
        ExecStart = start;
        # The store a take's build must be an entry of is set here, so one
        # the service manager's environment names can't loosen the rule;
        # only starts-its-link's tests name another. Whether the node
        # begins no session again after a boot is said here too, and
        # where its sessions' harness keeps its work (`told` above).
        Environment = [
          "STARTS_ITS_LINK_STORE=${builtins.storeDir}"
        ]
        ++ lib.optional (key != null) "SSH_AUTH_SOCK=%t/${key}.sock"
        ++ lib.mapAttrsToList (name: said: "${name}=${said}") told;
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
        # the links' ends and the store's sweep; no switch stops it, and
        # checks.nix holds the two clocks together. A logout or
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
    in
    {
      # No switch stops or restarts a running node, whatever it changes:
      # sd-switch reads the method from the unit the switch installs, so
      # the switch bringing this in keeps the node too. A switch that
      # restarted it waited on the stop, which sd-switch gives 120 s,
      # shorter than a drain that lets a model call end: the switch at
      # 05:53 on 2026-11-29 restarted it with 134 lends in flight, failed,
      # and cut 125 of them, and the one at 11:45 cut 142 and let 257 go.
      # A new build, lend, key or serve takes hold at the node's next
      # start: a restart someone asks for (systemctl --user restart, which
      # drains first), a reboot, or a start after it ended. Until then it
      # reads the store files its start named, which its start rooted.
      # X-RestartIfChanged says the same to anything reading the older
      # word.
      ${name} = {
        Unit = unit // {
          X-SwitchMethod = "keep-old";
          X-RestartIfChanged = false;
        };
        Service = service;
        Install.WantedBy = [ "default.target" ];
      };
    };
  macNode = words: log: realm: {
    enable = true;
    config = {
      # A node given its kit by a link is started through what roots the
      # folder that link leads to and then becomes the node, since
      # launchd gives a service no step before its start: a Mac keeps few
      # generations, so the kit a node checked as it started would else be
      # collected under it within days. The root lies in the node's state
      # folder under the agent's name. A node given a folder, or no kit,
      # is started as its words alone, the folder being one of them.
      ProgramArguments =
        let
          kit = kits.followed words;
        in
        lib.optionals (kit != null) [
          (lib.getExe rootsItsKit)
          "${config.xdg.stateHome}/mycelium/${log}.kit"
          kit
          "--"
        ]
        ++ words;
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
        # serves is written into it, and a switch that changes it
        # restarts the node, unlike a Linux node, which keeps running.
        MYCELIUM_SERVES = builtins.hashString "sha256" (builtins.toJSON (servesIn realm));
      }
      # Whether the node begins no session again after a boot, and where
      # its sessions' harness keeps its work, where the machine says
      # either (`told` above).
      // told;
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
