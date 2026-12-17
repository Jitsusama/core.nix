# The check that every command a repository's crates and script wrappers
# build keeps the convention docs/commands.md sets, for core and for any repository built on
# it, as `core.lib.commandsAgree pkgs`: commands-agree.py, beside this, says
# what each point holds.
{
  lib,
  python3,
  runCommandLocal,
  writeText,
}:
{
  # The repository's tree, as its flake sees it, whose crates and Nix
  # wrappers build the commands.
  src,
  # The commands on the terminal kit, built, by name: the check runs each
  # for its help, so every one on the kit is given here.
  commands ? { },
  # The points of the convention each command broke before the rule, by its
  # name, while it comes to agree. The check fails on a command breaking a
  # point it doesn't wait on, and on one waiting on a point it keeps.
  waiting ? { },
  # What each command given here answers a person from a machine's state,
  # by its name: a list of views, each the words after the program, as
  # `args`, and the folder of stand-in state it reads, as `state`, whose
  # config, state, cache, data and runtime folders are its XDG folders.
  # A view may set variables of its own, as `env`, and its words and
  # variables, and its state's .in files, may name the folder its state is
  # put in as @HERE@. Its .in files' times are @NOW-N@ in seconds since
  # the epoch, or @ISO-N@ in RFC 3339. Steps to run first, in the same
  # state, are `first`, a list of words each. It ends with 0, or the
  # `exits` it names, as 1 where it says something differs.
  # Each is set at the widths its help is, and has to fit as help does.
  views ? { },
  # An evaluated NixOS machine, whose systemd units start the commands:
  # its system's, its users' and each Home Manager account's. Every option
  # such a unit's line passes a command given here has to be one the help
  # of the level it starts lists, so a command that holds its leaves to
  # their help can't refuse a unit read here. Only the lines this machine
  # has as it's set are read, and of those only the ones that start a
  # command given here, so a change to any other unit leaves the check as
  # built. With none, no unit is read; one whose units start none of the
  # commands fails the check, since nothing of it would be held.
  machine ? null,
  # An evaluated nix-darwin machine, whose launchd jobs start the commands:
  # its daemons, its agents and each Home Manager account's agents. Their
  # lines are held as a unit's are, to the help of the commands as built
  # here, and one that starts none of the commands fails the check as well.
  mac ? null,
  name ? "commands-agree",
}:
let
  runs = lib.mapAttrs (program: package: lib.getExe' package program) commands;
  # A unit's words as written, without what building them would need, since
  # the check reads a command line and builds none of the programs in it.
  said = value: builtins.unsafeDiscardStringContext (toString value);
  # Every line a unit runs a program with: to start, to stop and to reload.
  lines =
    unit:
    lib.concatMap (key: map said (lib.toList (unit.${key} or [ ]))) [
      "ExecStartPre"
      "ExecStart"
      "ExecStartPost"
      "ExecReload"
      "ExecStop"
      "ExecStopPost"
    ];
  # The line a launchd job runs: its words, each as a shell reads it back.
  # Where sh only waits before it hands over to the program, for the store
  # as nix-darwin's own daemons do or for the program itself, the line is
  # the one it ends on with `exec`.
  spoken =
    job:
    let
      words = map said (
        if (job.ProgramArguments or null) != null then
          job.ProgramArguments
        else
          lib.optional ((job.Program or null) != null) job.Program
      );
      waited = builtins.match "(.*[;&] )?exec ([^;&|]+)" (lib.last words);
    in
    if
      lib.length words == 3
      &&
        lib.take 2 words == [
          "/bin/sh"
          "-c"
        ]
      && waited != null
    then
      [ (lib.last waited) ]
    else
      lib.optional (words != [ ]) (lib.escapeShellArgs words);
  # Whether a line starts a command given: its program is its first word,
  # the marks systemd reads before one and a quote around it aside.
  ours =
    line:
    let
      program = builtins.match "[-@:+!|]*[\"']?([^\"']+)[\"']?" (
        builtins.head (builtins.split "[ \t\n]" line)
      );
    in
    program != null && commands ? ${baseNameOf (builtins.head program)};
  # What a machine's lines start of the commands, by what runs each line.
  held = read: lib.filterAttrs (_: kept: kept != [ ]) (lib.mapAttrs (_: lib.filter ours) read);
  named = name: lines: lib.mapAttrs' (unit: said: lib.nameValuePair (name unit) (lines said));
  # Each machine given, with the argument it's given as.
  reads =
    lib.optional (machine != null) {
      given = "machine";
      whose = "a machine's units";
      starts = held (
        let
          inherit (machine.config.systemd) services user;
          service = whose: named (unit: "${whose} unit ${unit}.service");
        in
        service "its" (service: lines service.serviceConfig) services
        // service "a user's" (service: lines service.serviceConfig) user.services
        // lib.concatMapAttrs (
          who: account:
          service "${who}'s" (service: lines (service.Service or { })) account.systemd.user.services
        ) (machine.config.home-manager.users or { })
      );
    }
    ++ lib.optional (mac != null) {
      given = "mac";
      whose = "a Mac's jobs";
      starts = held (
        let
          inherit (mac.config.launchd) daemons agents user;
          job = what: named (job: "a Mac's ${what} ${job}") (job: spoken job.serviceConfig);
        in
        job "daemon" daemons
        // job "agent" agents
        // job "user agent" user.agents
        // lib.concatMapAttrs (
          who: account:
          named (agent: "${who}'s agent ${agent} on a Mac") (agent: spoken agent.config) (
            lib.filterAttrs (_: agent: agent.enable) (account.launchd.agents or { })
          )
        ) (mac.config.home-manager.users or { })
      );
    };
  starts = lib.mergeAttrsList (map (read: read.starts) reads);
  # One that starts none of the commands isn't read at all, whatever was
  # meant, so the check fails saying so before it reads anything.
  unread = map (
    read:
    "${name} is given ${read.whose} that start none of its commands, so none would be held: "
    + "leave `${read.given}` out where nothing starts them. A line a script inside one runs "
    + "isn't read, so one given only such lines holds nothing either."
  ) (lib.filter (read: read.starts == { }) reads);
in
runCommandLocal name { } (
  if unread != [ ] then
    ''
      printf '%s\n' ${lib.escapeShellArgs unread}
      exit 1
    ''
  else
    ''
      ${lib.getExe python3} ${./commands-agree.py} ${import ../lib/as-stored.nix src} \
        ${writeText "runs.json" (builtins.toJSON runs)} \
        ${writeText "waiting.json" (builtins.toJSON waiting)} \
        ${writeText "views.json" (builtins.toJSON views)} \
        ${writeText "starts.json" (builtins.toJSON starts)}
      touch $out
    ''
)
