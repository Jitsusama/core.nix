# The checks of the module that keeps a Mac's mycelium node at the newest
# green its own check passed at, which checks.nix gathers with every
# other folder's; its opening comment says what each kind of check
# proves. The first reads a Mac's evaluation and runs nothing; the second
# runs the agent's script over stand-ins of its tools. Neither builds
# mycelium on a Mac or asks an update: the first Mac that takes it is
# where a look is read whole.
{
  bareDarwin,
  holds,
  lib,
  pkgs,
  self,
  ...
}:
let
  settings = {
    system.primaryUser = "someone";
    users.users.someone.home = "/Users/someone";
    jitsusama.mycelium-keeps-up = {
      remote = "https://example.com/core";
      flake = "github:example/core";
      input = "node-core";
    };
  };
  mac =
    (bareDarwin [
      self.darwinModules.mycelium-keeps-up
      settings
    ]).config;
  agent = mac.launchd.user.agents.mycelium-keeps-up.serviceConfig;
  # What the module refuses a Mac for, by what it is given: nothing more
  # than the module, or update-to-main beside it told this.
  refusals =
    modules:
    map (said: said.message) (
      lib.filter (said: !said.assertion && lib.hasInfix "mycelium-keeps-up" said.message)
        (bareDarwin (
          [
            self.darwinModules.mycelium-keeps-up
            settings
          ]
          ++ modules
        )).config.assertions
    );
  refusedWith =
    updates:
    refusals [
      self.darwinModules.update-to-main
      {
        jitsusama.update-to-main = {
          repository = "https://example.com/machines";
          output = "darwinConfigurations.example.system";
        }
        // updates;
      }
    ];
  followed = asked: {
    node-core = {
      repository = "https://example.com/core";
      inherit asked;
      signers.ssh = [ ''someone namespaces="git" ssh-ed25519 AAAAexample'' ];
    };
  };
  told =
    (bareDarwin [
      self.darwinModules.mycelium-keeps-up
      settings
      {
        jitsusama.mycelium-keeps-up.tells = [
          "/run/current-system/sw/bin/tell"
          "builders"
        ];
      }
    ]).config.launchd.user.agents.mycelium-keeps-up.serviceConfig;
  # The same Mac given a command that reads the node, and one whose
  # telling holds the word that parts the two.
  reading =
    tells:
    bareDarwin [
      self.darwinModules.mycelium-keeps-up
      settings
      {
        jitsusama.mycelium-keeps-up = {
          inherit tells;
          reads = [
            "/run/current-system/sw/bin/answers"
            "machines"
          ];
        };
      }
    ];
  read =
    (reading [ "/run/current-system/sw/bin/tell" ])
    .config.launchd.user.agents.mycelium-keeps-up.serviceConfig;
  parted = map (said: said.message) (
    lib.filter (said: !said.assertion && lib.hasInfix "holds a word `--`" said.message)
      (reading [
        "/run/current-system/sw/bin/tell"
        "--"
      ]).config.assertions
  );
  # The words the script is given: what follows the shell, its line and
  # the name it runs the command under.
  words = lib.drop 4 agent.ProgramArguments;
  program = "/run/current-system/sw/bin/mycelium-keeps-up";
  # The command's own words: the PATH it sets and the script it runs.
  look =
    builtins.unsafeDiscardStringContext
      (lib.findFirst (package: (package.name or "") == "mycelium-keeps-up") {
        text = "";
      } mac.environment.systemPackages).text;
  # The folders it finds its tools in, first to last.
  path = lib.splitString ":" (
    lib.removePrefix "export PATH=" (
      lib.findFirst (lib.hasPrefix "export PATH=") "" (lib.splitString "\n" look)
    )
  );
in
{
  # A Mac that imports the module looks at the green every quarter of an
  # hour and as it loads, as its primary user, by a command of the
  # system's that runs the script this folder tests and names no store
  # path to launchd, so a switch never reloads the agent under its build
  # or its ask, waited for until the system holds it, since launchd
  # never tries a missing program again, given the remote, the ref, the
  # flake, this Mac's own check of mycelium, the input, a state folder
  # of the account's that a Mac's fence hides, a lock apart from it, the
  # six hours' pace, the floors of disk and memory, four jobs of four
  # cores, two minutes of nobody at the keys and a wait for them a
  # minute short of the next look, in the order the script reads them;
  # what it tells follows them, and nothing does where it tells nobody;
  # the command that reads the node after a move follows that, past two
  # dashes that stand only where it is given, and a telling that holds
  # them itself is refused.
  # The Mac's own tools stand ahead of the system's and of the one it
  # lacks, and launchd runs the look behind what a person waits on. And
  # a Mac whose asks would move nothing is refused as it evaluates: one
  # with no update-to-main beside the module, one whose update-to-main
  # doesn't follow the input when asked, and one whose primary user is
  # no asker, each for that alone, and none that says all three.
  a-mac-keeps-its-mycelium-at-the-green =
    holds "a-mac-keeps-its-mycelium-at-the-green"
      "A Mac importing mycelium-keeps-up doesn't look at the green each 900 s and as it loads with keeps-up.sh, names a store path a switch would reload it for, doesn't part the command that reads its node from its telling by two dashes, doesn't wait for its command as the switch that first brings it needs, is let evaluate with no update-to-main beside it, with one that doesn't follow the input when asked or with its primary user no asker, or is refused though it says all three, isn't given the remote, ref, flake, its own check, the input, its account's state folder under mycelium's own, the lock apart from it, the pace, the floors, the jobs, the cores, the idle floor and the wait in the script's order, gives a command to tell where none is named or none where one is, finds the system's df, pmset or sysctl ahead of macOS's own or no timeout, or isn't run in the background."
      (
        agent.Label == "org.jitsusama.mycelium-keeps-up"
        && map (lib.hasInfix "import darwinModules.update-to-main beside it") (refusals [ ]) == [ true ]
        &&
          map (lib.hasInfix "follows has to name with asked = true") (refusedWith {
            follows = followed false;
            askers = [ "someone" ];
          }) == [ true ]
        &&
          map (lib.hasInfix "has to be among jitsusama.update-to-main.askers") (refusedWith {
            follows = followed true;
          }) == [ true ]
        &&
          refusedWith {
            follows = followed true;
            askers = [ "someone" ];
          } == [ ]
        && agent.RunAtLoad
        && agent.StartInterval == 900
        && agent.ProcessType == "Background"
        && agent.LowPriorityIO
        &&
          lib.take 4 agent.ProgramArguments == [
            "/bin/sh"
            "-c"
            "until [ -x ${program} ]; do sleep 1; done; exec ${program} \"$@\""
            "mycelium-keeps-up"
          ]
        && !(lib.hasInfix "/nix/store" (builtins.toJSON agent))
        && lib.hasInfix "/bin/bash ${builtins.unsafeDiscardStringContext "${./keeps-up.sh}"} \"$@\"" look
        &&
          words == [
            "https://example.com/core"
            "refs/mycelium/green"
            "github:example/core"
            "checks.aarch64-darwin.mycelium"
            "node-core"
            "/Users/someone/.local/state/mycelium/keeps-up"
            "/Users/someone/.local/state/mycelium-keeps-up/building"
            "21600"
            "30720"
            "25"
            "4"
            "4"
            "120"
            "840"
          ]
        &&
          lib.drop 18 told.ProgramArguments == [
            "/run/current-system/sw/bin/tell"
            "builders"
          ]
        &&
          lib.drop 18 read.ProgramArguments == [
            "/run/current-system/sw/bin/tell"
            "--"
            "/run/current-system/sw/bin/answers"
            "machines"
          ]
        && lib.length parted == 1
        && lib.hasInfix "-git-" (lib.head path)
        &&
          lib.take 4 (lib.drop 2 path) == [
            "/usr/bin"
            "/bin"
            "/usr/sbin"
            "/run/current-system/sw/bin"
          ]
        && lib.length path == 7
        && lib.hasInfix "-coreutils-" (lib.last path)
        && agent.StandardErrorPath == "/Users/someone/Library/Logs/mycelium-keeps-up.log"
      );

  # One look builds the check at a new green and asks for the input there
  # once it passes, or at a later look whatever the green then is, and
  # gives a pass up where the green is behind it; two reds running are
  # kept, told once and left, and so is an ask that fails twice, while
  # one refused is asked again, and given up once its refusals have
  # counted a pace, the time between two for a sixth of it at the
  # most, so the green after it is built; the pace, the Mac's floors,
  # a cargo, a held lock, a person's hold and someone at the keys are
  # each a wait kept once; what it can't read builds and asks
  # nothing, nor does a build or an ask whose words it can't keep,
  # which the record holds once; it builds nothing where it can't
  # keep a pass or a red, and asks for nothing where it can't keep
  # an ask or a failure, each a line of the record once; one of
  # those, or a put-off, that can't be kept once the build or the
  # ask has ended is said and ends the look 69 once the node is
  # read, a giving up told to nobody; what only one look tells is
  # told though the record or the log can't be written by then; and,
  # over git itself, a green the remote's main doesn't
  # hold is neither built nor read, nor one behind what it asked for
  # built; and it says it asks before it does, and where a command
  # reads the node it is run once an ask went through, or one failed
  # having said it was switching and that failure is kept and, where
  # given up, told, twenty seconds a read and killed five on, seven
  # reads at most while the node doesn't answer, with what it found
  # and what it came after kept in the record and a node that doesn't
  # answer told, by a telling killed as a read is (keeps-up-test.sh).
  a-macs-mycelium-moves-only-to-a-green-that-passed-there =
    pkgs.runCommandLocal "a-macs-mycelium-moves-only-to-a-green-that-passed-there"
      {
        nativeBuildInputs = [
          pkgs.gitMinimal
          pkgs.jq
        ];
      }
      ''
        $BASH ${./keeps-up-test.sh} ${./keeps-up.sh} ${../update-to-main/src/line.rs}
        touch $out
      '';
}
