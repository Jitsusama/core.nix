# A Mac's mycelium node keeps up with the newest green by itself: its
# primary user's launchd agent, each quarter of an hour, builds mycelium's
# check on the Mac at the commit a ref names and, where it passes, asks
# update-to-main for the input the node is built from at that commit
# (keeps-up.sh says each step and each wait). A machine imports this
# beside update-to-main, follows that input only when asked
# (`jitsusama.update-to-main.follows.<input>.asked`), names the account
# among its askers, and says here where the green is read and what is
# built.
#
# No signed build of mycelium is made for a Mac, so a Mac takes none as
# Linux's machines do, and its own check is the only word that a commit's
# node runs there. Before this that check ran only when a session started
# it, and the commit moved only by a change to the machine's repository.
{
  config,
  lib,
  options,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.mycelium-keeps-up;
  # update-to-main's settings, where the machine imports it beside this.
  asks = config.jitsusama.update-to-main;
  inherit (lib) mkOption types;
  account = config.system.primaryUser;
  inherit (config.users.users.${account}) home;
  # The machine's own Nix: nix-darwin's when it manages Nix, and otherwise
  # the installer's, never another beside it.
  nixBin =
    if config.nix.enable then
      "${lib.getBin config.nix.package}/bin"
    else
      "/nix/var/nix/profiles/default/bin";
  count = types.ints.positive;
  program = "/run/current-system/sw/bin/mycelium-keeps-up";
  # One look, as a command of the system's: the agent names it by the
  # system's own path and no store path, so a switch never reloads the
  # agent under a build half an hour in, or under its own ask, and the
  # next look runs the newer script. The Mac's own tools stand ahead of
  # the system's on its PATH, so df, pmset, find and the rest are
  # macOS's whatever the system's packages hold; git is ahead of them,
  # since macOS's own asks a person to install it, the system's folder
  # is there for update-to-main, and timeout is the one a Mac lacks.
  look = pkgs.writeShellScriptBin "mycelium-keeps-up" ''
    export PATH=${
      lib.concatStringsSep ":" [
        "${pkgs.git}/bin"
        nixBin
        "/usr/bin"
        "/bin"
        "/usr/sbin"
        "/run/current-system/sw/bin"
        "${pkgs.coreutils}/bin"
      ]
    }
    exec ${pkgs.bash}/bin/bash ${./keeps-up.sh} "$@"
  '';
in
{
  options.jitsusama.mycelium-keeps-up = {
    remote = mkOption {
      type = types.str;
      example = "https://github.com/someone/core";
      description = "The repository whose ref names the green, as git fetches it.";
    };
    ref = mkOption {
      type = types.strMatching "refs/[A-Za-z0-9._/-]+";
      default = "refs/mycelium/green";
      description = ''
        The ref on the remote that names the green: the newest commit of
        main at which mycelium's checks left for main passed.
      '';
    };
    flake = mkOption {
      type = types.str;
      example = "github:someone/core";
      description = ''
        The same repository as a flake, in a form that takes a commit as
        its next part: the check is built from it at the green.
      '';
    };
    check = mkOption {
      type = types.strMatching "[A-Za-z0-9_.-]+";
      default = "checks.${pkgs.stdenv.hostPlatform.system}.mycelium";
      defaultText = lib.literalExpression ''"checks.''${pkgs.stdenv.hostPlatform.system}.mycelium"'';
      description = "The flake's attribute that builds mycelium and runs its tests on this Mac.";
    };
    input = mkOption {
      type = types.strMatching "[A-Za-z0-9_./-]+";
      example = "core-for-nodes";
      description = ''
        The input of the machine's own flake its node is built from, by
        its name there, which update-to-main is asked for at each green
        that passes here. The machine follows it only when asked.
      '';
    };
    every = mkOption {
      type = count;
      default = 900;
      description = "The seconds between two looks at the green.";
    };
    pace = mkOption {
      type = count;
      default = 6 * 60 * 60;
      description = ''
        The least seconds between a build that passed, a move of the
        node or a red kept, and the next build: a move starts the node
        again, which drops its links for some seconds, and a build
        takes its jobs' cores for about half an hour, at Nix's daemon's
        own priority.
      '';
    };
    freeMiB = mkOption {
      type = count;
      default = 30720;
      description = "The least MiB free under /nix for a build to start.";
    };
    memoryLevel = mkOption {
      type = types.ints.between 1 100;
      default = 25;
      description = "The least share of memory macOS reckons free, in percent, for a build to start.";
    };
    jobs = mkOption {
      type = count;
      default = 4;
      description = ''
        The most pieces the build makes at once. With the cores, this is
        all that bounds the build: Nix's daemon runs it, whatever the
        agent's own priority.
      '';
    };
    cores = mkOption {
      type = count;
      default = 4;
      description = "The cores each piece may use.";
    };
    idle = mkOption {
      type = count;
      default = 120;
      description = ''
        The seconds nobody must have touched a key or the pointer for
        before the node is asked to move, since the move cuts a terminal
        joined to a session through the node.
      '';
    };
    tells = mkOption {
      type = types.listOf types.str;
      default = [ ];
      example = lib.literalExpression ''
        [ "/run/current-system/sw/bin/mycelium" "send" "--from" "keeps-up" "--intent" "finding" "--text" "-" "builders" ]
      '';
      description = ''
        The command told of a check that failed here twice running, of
        an ask that failed twice or was given up, of a pass given up
        because the green was set back behind it, and of a node that
        `reads` finds not answering after an ask, its words and then
        the line on its standard input: the commit and what became of
        it, which is the failed tests' names, how the ask ended or that
        the green was set back behind it, and for the first two where
        the words are kept. It is given a minute, killed five seconds
        on where it doesn't end when told to,
        and what it answers is kept with the commit's words; it is
        judged by how it ends alone, so name one that ends
        unsuccessfully where nothing was sent, which `mycelium send`
        by itself doesn't. An ask given up after a switch began is
        told once more, in words that open by saying so, where the
        first telling ended unsuccessfully and `reads` has read the
        node since, unless that read found it silent and what was
        told of that failed too; so one that was stopped at its
        minute may be told twice. Empty, each is kept in the record
        alone.
      '';
    };
    reads = mkOption {
      type = types.listOf types.str;
      default = [ ];
      example = lib.literalExpression ''
        [ "/run/current-system/sw/bin/mycelium" "--realm" "work" "machines" ]
      '';
      description = ''
        The command that reads whether the node answers, run once an
        ask went through or one failed having said it was switching,
        since either may have started the node again and what is told
        goes through it: it ends successfully where the node answers.
        The agent is no session, so name the realm where the command
        needs one. It is given twenty seconds, killed five seconds on where
        it doesn't end when told to, and is run again each ten seconds
        while it ends otherwise, seven times in all; what it found is
        kept in the record with what it came after, and a node that
        doesn't answer is told as well. Empty, nothing reads the node
        after a move. Its first word can't be `--`, which is what parts
        it from the telling.
      '';
    };
  };

  config.environment.systemPackages = [ look ];

  config.launchd.user.agents.mycelium-keeps-up.serviceConfig = {
    Label = "org.jitsusama.mycelium-keeps-up";
    # launchd loads the agent before that path names a system holding
    # the command, in the switch that first brings it, and never tries a
    # missing program again; so it waits for its program rather than be
    # one, as update-to-main's agents do.
    ProgramArguments = [
      "/bin/sh"
      "-c"
      "until [ -x ${program} ]; do sleep 1; done; exec ${program} \"$@\""
      "mycelium-keeps-up"
      cfg.remote
      cfg.ref
      cfg.flake
      cfg.check
      cfg.input
      # What it keeps lies under mycelium's own state, which a Mac's
      # fence hides from a fenced command whole (the harness's
      # fence-seatbelt.ts), so none can say a green passed that didn't
      # or lay a file git would run there. The lock lies apart, where
      # any builder makes it.
      "${home}/.local/state/mycelium/keeps-up"
      "${home}/.local/state/mycelium-keeps-up/building"
      (toString cfg.pace)
      (toString cfg.freeMiB)
      (toString cfg.memoryLevel)
      (toString cfg.jobs)
      (toString cfg.cores)
      (toString cfg.idle)
      # An ask waits for nobody at the Mac until the next look is due.
      (toString (cfg.every - 60))
    ]
    ++ cfg.tells
    # Two dashes part the two commands, and stand only where the
    # second is given.
    ++ lib.optionals (cfg.reads != [ ]) ([ "--" ] ++ cfg.reads);
    RunAtLoad = true;
    StartInterval = cfg.every;
    # A look is the least of what the Mac does: launchd runs it, and its
    # reading of the remote and of the flake, behind everything a person
    # waits on. The build itself is Nix's daemon's, which this doesn't
    # reach.
    ProcessType = "Background";
    LowPriorityIO = true;
    StandardOutPath = "${home}/Library/Logs/mycelium-keeps-up.log";
    StandardErrorPath = "${home}/Library/Logs/mycelium-keeps-up.log";
  };

  config.assertions = [
    {
      assertion = cfg.every > 60;
      message = "jitsusama.mycelium-keeps-up.every is the seconds between two looks, and an ask waits for nobody at the Mac for a minute less: say more than 60.";
    }
    {
      assertion = !lib.elem "--" cfg.tells;
      message = "jitsusama.mycelium-keeps-up.tells holds a word `--`, which is what parts the telling from the command that reads the node, so what follows it would be run as that command.";
    }
  ]
  # What update-to-main must be told for an ask of this to move anything:
  # left out, each green would be built for half an hour and its ask
  # refused, at every look. A machine that doesn't import it at all has
  # no update-to-main to ask, so it is refused too.
  ++ lib.optional (!(options.jitsusama ? update-to-main)) {
    assertion = false;
    message = "jitsusama.mycelium-keeps-up asks update-to-main for the node: import darwinModules.update-to-main beside it.";
  }
  ++ lib.optionals (options.jitsusama ? update-to-main) [
    {
      assertion = asks.follows ? ${cfg.input} && asks.follows.${cfg.input}.asked;
      message = "jitsusama.mycelium-keeps-up.input is ${cfg.input}, which jitsusama.update-to-main.follows has to name with asked = true: update-to-main refuses an ask for any other.";
    }
    {
      assertion = lib.elem account asks.askers;
      message = "jitsusama.mycelium-keeps-up asks as ${account}, who has to be among jitsusama.update-to-main.askers.";
    }
  ];
}
