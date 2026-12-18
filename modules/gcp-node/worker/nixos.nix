# How a run on a made machine (../nixos.nix says what the machine is)
# is run as worker rather than as the node's account, which holds the
# node's socket, its lend and its record of runs.
#
# mycelium starts each run through a launcher its declaration names
# for the run's level. The launcher (run-as-worker.sh) hands the run
# to worker through the one program sudo lets the node's account run
# as worker for that level, holds it in a scope of its own, and at the
# node's stop has worker end what that sudo began
# (stop-worker-runs.sh).
#
# What a level runs, the sudo rule that lets it and the declaration
# that names its launcher are the machine's repository's: they name a
# fence, a session and a way to cut a tree, none of which is this
# module's. So nothing here starts a launcher. The module gives the
# repository what it builds one from: `worker.launcher`, given a
# level's programs, is that level's launcher, and `worker.entered` is
# the lines each level's program opens with (worker-enters.sh).
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.gcp-node;
  # What a launcher has worker run, at the unfenced level, to end what
  # its sudo began when the node stops the run (HBZALA b50583fe). Kept
  # in Nix because its one line past the stopper names the store path
  # the stopper finds its tools by.
  stopRuns = pkgs.writeShellScript "stop-worker-runs" ''
    export PATH=${pkgs.coreutils}/bin:$PATH
    ${builtins.readFile ./stop-worker-runs.sh}
  '';
  # One level's launcher, built from what the level is given.
  launcher =
    {
      # The level's name, which names the launcher in the store.
      name,
      # The program sudo lets the node's account run as worker for
      # this level.
      level,
      # The unfenced level's program, which a start's cut is run by.
      cut,
      # The one program a start may name as its tree's cut, and the one
      # it may name to make a folder of its own.
      treeCut,
      treeOwn,
      # The program that cuts a session's trees where it would land,
      # run before the node's pass that lays its scratch ahead, which
      # waits for it, or none where this level cuts none ahead. Only
      # a level that starts sessions may name one: the beside
      # launcher and a level whose pi runs as any command never run it.
      treeAhead ? "",
      # What starts a session as worker and the level it is asked, or
      # neither where this level's pi runs as any command.
      session ? "",
      sessionLevel ? "",
      # Whether this is the launcher of a run sent from another
      # machine to this one's door, which starts no session.
      besideOnly ? false,
    }:
    assert lib.assertMsg (treeAhead == "" || (session != "" && !besideOnly)) ''
      gcp-node's launcher ${name} names a treeAhead program it never
      runs: only a level that starts sessions cuts trees ahead.
    '';
    # Kept in Nix because each line but the last sets a store path or
    # word the launcher reads, and the launcher itself is
    # run-as-worker.sh.
    pkgs.writeShellScript "run-as-worker-${name}" ''
      sudo=/run/wrappers/bin/sudo
      level=${lib.escapeShellArg level}
      cut=${lib.escapeShellArg cut}
      treeCut=${lib.escapeShellArg treeCut}
      treeOwn=${lib.escapeShellArg treeOwn}
      treeAhead=${lib.escapeShellArg treeAhead}
      session=${lib.escapeShellArg session}
      sessionLevel=${lib.escapeShellArg sessionLevel}
      besideOnly=${if besideOnly then "1" else "0"}
      landsParked=${if cfg.worker.landsParked then "1" else "0"}
      stops=${lib.escapeShellArg cfg.worker.stops}
      trees=${lib.escapeShellArg cfg.worker.trees}
      jq=${lib.getExe pkgs.jq}
      mv=${pkgs.coreutils}/bin/mv
      rm=${pkgs.coreutils}/bin/rm
      stopRuns=${stopRuns}
      systemdRun=${config.systemd.package}/bin/systemd-run
      cgroups=/sys/fs/cgroup
      runtimes=/run/user
      sleep=${pkgs.coreutils}/bin/sleep
      timeout=${pkgs.coreutils}/bin/timeout
      say=${pkgs.util-linux}/bin/logger
      mycelium=${lib.getExe cfg.asTaken}
      ${builtins.readFile ./run-as-worker.sh}
    '';
  # Kept in Nix because its one line past worker-enters.sh names the
  # store path that script asks where it is by.
  entered = ''
    pwd=${pkgs.coreutils}/bin/pwd
    ${builtins.readFile ./worker-enters.sh}
  '';
in
{
  options.jitsusama.gcp-node.worker = {
    trees = lib.mkOption {
      # From the root, with no slash at its end and no part that is a
      # dot or two, since the launcher tells a start standing in it by
      # the kernel's own name for where the start stands, letter for
      # letter. A link in it can't be told here, so the description
      # says it.
      type = lib.types.strMatching "(/([^/.]|[.][^/.]|[.][.][^/])[^/]*)+";
      example = "/srv/trees";
      description = ''
        The folder every tree a session works in is cut in, as the
        kernel names it: from the root, through no link, with no slash
        at its end. A session asked for no tree that would begin in
        this folder itself is refused by its launcher, as its tree
        never came. Read only where a launcher is built, so a machine
        that builds none sets nothing.
      '';
    };
    stops = lib.mkOption {
      type = lib.types.str;
      example = "/var/lib/pineapple/stops";
      description = ''
        The folder a launcher keeps the person's stops in, as the
        node's account, which alone writes it. The machine's
        repository lays the folder. Read only where a launcher is
        built.
      '';
    };
    landsParked = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = ''
        Whether the `session` program this machine's launchers are
        given lands a parked arrival: a fact of that program, which
        is the machine's repository's, and no choice of this
        module's. Such a program, given after its level
        `--arrive QUEST FROM SESSION --by=BY --why=WHY --parked` and
        no word more, lays the carried session down as worker, starts
        no pi, and ends as its `pi-carry arrive --parked` ended, 75
        where the session landed parked.

        Where it does, each launcher hands it mycelium's parked
        arrival, nine words read by place, and the machine declares
        `lands_parked` to its realm, so a node moving a session at
        rest may land it here with no pi started. Where it doesn't,
        a launcher runs those words as any command and the machine
        declares nothing of it. Say so only of a machine whose
        harness's pi-carry takes `--parked` and whose mycelium reads
        the parked arrival too: the declaration is told to every
        node of the realm as it stands.

        The word hangs from this one setting, so no machine says it
        of a launcher that takes no parked arrival: a repository
        that writes `lands_parked` into `declared` itself is refused
        as the machine is built.
      '';
    };
    launcher = lib.mkOption {
      type = lib.types.functionTo lib.types.package;
      default = launcher;
      defaultText = lib.literalMD "the launcher built from `run-as-worker.sh`";
      readOnly = true;
      description = ''
        Given a level's `name`, the `level` program sudo lets the
        node's account run as worker, the unfenced level's as `cut`,
        the `treeCut` and `treeOwn` programs a start may name, and for
        a level that starts sessions its `session` program and
        `sessionLevel`, or `besideOnly` for the launcher of runs sent
        from another machine: that level's launcher, which the node's
        declaration names. A level that starts sessions may name a
        `treeAhead` program too, which its launcher runs as worker
        through `cut`, before the node's pass that lays a session's
        scratch ahead, with that pass's hypha, session and machine
        and, where the landing was dropped, the word `dropped`. The
        pass waits for it, and it is ended 150 seconds in. Each
        launcher hands the `session` program a parked arrival only
        where `landsParked` says that program lands one.

        The machine's repository lays the sudo rules a launcher runs
        by, each for the node's account and with no password: as
        worker, the `level` and `cut` programs; as root, the
        `session` program. A launcher with no rule for one fails only
        when it first needs it, at a run, a stop or a session's start.

        The `session` program is run as root with its level and then
        the words of the start as its asker gave them, so it reads
        each as an asker's and trusts none as the launcher's own. The
        `treeAhead` program's three names are an asker's too, since
        any run with the pass's words reaches it: a fenced session
        can start it for any names, as often as it likes and twice
        at once, and it may be killed part-way. So it reads each name
        as a claim, bounds what it leaves on the disk, holds against
        another of itself and leaves nothing running once it ends.
        It is started in `/` with no input, and what it says goes to
        the journal.
      '';
    };
    entered = lib.mkOption {
      type = lib.types.lines;
      default = entered;
      defaultText = lib.literalMD "the lines of `worker-enters.sh`";
      readOnly = true;
      description = ''
        What each level's program opens with, so a run asked for no
        folder starts where worker can work.
      '';
    };
  };
}
