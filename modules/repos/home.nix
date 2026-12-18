# repos lists every repository on the machine once, with every checkout of
# it and every tree cut from each (src/lib.rs says how). It reads git's own
# files as it runs, and merges in what GitHub last held, which a timer asks
# every five minutes through the GitHub broker (src/github.rs says why).
# Where it looks differs between machines: a machine whose trees lie in a
# folder of their own, under no checkout, adds that folder. So do the few
# repositories the App can't see that a machine has read through gh's
# sign-in instead (src/gh.rs says how narrowly). A second timer counts how
# far each head is from the branch it follows, with git, and keeps the
# counts for every reading to merge in too (src/upstreams.rs says why).
#
# On Linux it's also a daemon, holding the record ready over
# $XDG_RUNTIME_DIR/daemons/repos.sock in the shell's daemon interface, read
# again as git writes, for the local sites' Code page (src/serve.rs says
# how).
#
# Each refresh also says to the machine's realm, as its GitHub receptor,
# how many open changes the owners declared for that realm hold, how many
# ask the declared login's review, or a declared team's, and which, each
# as owner/name#N, followed by @login where a person's account wrote it,
# which a mycelium from #1257 on takes. A sound read names those owners
# too, so mycelium can clear what it kept; a failed read names neither
# (src/receptor.rs). The declared login, teams and owners come from here
# alone, never from a file repos reads, and a machine declaring no realm
# or no login says nothing.
{ mycelium }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  repos = pkgs.callPackage ./package.nix { };
  inherit (config.jitsusama.repos)
    roots
    throughGh
    receptorLogin
    receptorOwners
    receptorTeams
    receptorSaysAsked
    ;
  realm = config.jitsusama.mycelium.realm or null;
  # What the refresh's unit gives it to say the receptor with, set in the
  # unit alone rather than as the command's defaults, so what is counted is
  # what the machine declares. Every realm's owners are given, so an owner
  # declared for two is counted in neither, joined by ';' into one word,
  # since home-manager writes each item unquoted and systemd splits an
  # unquoted one at whitespace, which would lose a realm's owners.
  myceliumProgram = lib.getExe mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
  owner = lib.types.strMatching "[A-Za-z0-9._-]+";
  owned = name: owners: "${name}=${lib.concatStringsSep "," owners}";
  teams = lib.concatStringsSep "," receptorTeams;
  # The teams, joined by ',' into one word as well, are given only where
  # one is declared.
  receptor = lib.optionals (realm != null && receptorLogin != null) (
    [
      "MYCELIUM=${myceliumProgram}"
      "MYCELIUM_REALM=${realm}"
      "REPOS_RECEPTOR_LOGIN=${receptorLogin}"
      "REPOS_RECEPTOR_OWNERS=${lib.concatStringsSep ";" (lib.mapAttrsToList owned receptorOwners)}"
    ]
    ++ lib.optional (receptorTeams != [ ]) "REPOS_RECEPTOR_TEAMS=${teams}"
    ++ lib.optional receptorSaysAsked "REPOS_RECEPTOR_SAYS_ASKED=1"
  );
  # The command's settings, as defaults a caller may still set for one
  # run. gh is named only where a machine lists repositories for it, so
  # it's never asked elsewhere.
  settings = {
    REPOS_ROOTS = lib.concatStringsSep ":" roots;
    REPOS_GIT = lib.getExe config.programs.git.package;
  }
  // lib.optionalAttrs (throughGh != [ ]) {
    REPOS_THROUGH_GH = lib.concatStringsSep " " throughGh;
    REPOS_GH = lib.getExe config.programs.gh.package;
  };
  # The login whose review the receptor counts is the one the collection
  # leads with what waits on, and whose asked reviews a refresh keeps. It's
  # set, not a default, and unset where none is declared, so what leads is
  # what the machine declares and never what a caller's environment says.
  login =
    if receptorLogin != null then
      "--set REPOS_LOGIN ${lib.escapeShellArg receptorLogin}"
    else
      "--unset REPOS_LOGIN";
  wrapped = pkgs.symlinkJoin {
    name = "repos-${repos.version}";
    paths = [ repos ];
    nativeBuildInputs = [ pkgs.makeWrapper ];
    postBuild = ''
      wrapProgram $out/bin/repos ${
        lib.concatStringsSep " " (
          lib.mapAttrsToList (name: value: "--set-default ${name} ${lib.escapeShellArg value}") settings
        )
      } ${login}
    '';
    inherit (repos) meta;
  };
in
{
  # Told mycelium, each refresh says GitHub's receptors by running it,
  # which writes their records in the nodes' state folder, so that
  # folder's move is told of the refresh: the service, which its timer
  # starts, never the timer.
  imports = [
    (import ../mycelium/state-subvolume/writers.nix {
      when = receptor != [ ];
      writers = [ "repos-refresh.service" ];
    })
  ];

  options.jitsusama.repos.roots = lib.mkOption {
    type = lib.types.listOf lib.types.str;
    default = [ "${config.home.homeDirectory}/src" ];
    description = ''
      The folders repos looks under for checkouts, four folders deep. A
      tree is found from the checkout it was cut from, wherever it lies,
      so only a folder of trees whose checkout is under no root needs
      naming.
    '';
  };

  options.jitsusama.repos.throughGh = lib.mkOption {
    type = lib.types.listOf (lib.types.strMatching "github:[^/ ]+/[^/ ]+");
    default = [ ];
    example = [ "github:someone/private" ];
    description = ''
      Repositories, by their keys, whose open changes are read through
      gh's own sign-in rather than the GitHub App, which can't see them.
      Read-only and fixed: one query, to GitHub's GraphQL endpoint alone,
      with the token held in memory for each refresh. None by default.
    '';
  };

  options.jitsusama.repos.receptorLogin = lib.mkOption {
    type = lib.types.nullOr (lib.types.strMatching "[A-Za-z0-9](-?[A-Za-z0-9])*");
    default = null;
    example = "someone";
    description = ''
      The GitHub login whose asked reviews the GitHub receptor counts and
      names to mycelium, as GitHub matches logins, case aside, and whose
      waiting changes `repos` leads with. None by default, and with none
      the receptor is never said and `repos` leads with nothing.

      The receptor names who wrote each change after it, which a mycelium
      node takes from mycelium #1257 on. No switch restarts a running
      node, so one started on an older build keeps running it and can't
      read what this says: start it again once after the switch that
      brings this in (`systemctl --user restart` of the realm's node,
      which drains first), or its feeding of GitHub's changes stands
      still until its next start.
    '';
  };

  options.jitsusama.repos.receptorTeams = lib.mkOption {
    type = lib.types.listOf (lib.types.strMatching "[A-Za-z0-9](-?[A-Za-z0-9])*/[A-Za-z0-9._-]+");
    default = [ ];
    example = [ "some-company/some-team" ];
    description = ''
      The GitHub teams, each as its organisation's login and its slug,
      whose asked reviews the GitHub receptor counts and names to
      mycelium as it does the declared login's, as GitHub matches them,
      case aside. With `receptorSaysAsked` on, a change asking one of
      them and not the login is said to be asked through it, and
      mycelium feeds it to a cell whose hypha claims it but to no desk;
      with it off, a desk is fed it as one asking the login. None by
      default, and the receptor then counts only reviews asked of the
      login. Where GitHub won't name a team to
      the App's token, its asks go uncounted, as with none declared.
    '';
  };

  options.jitsusama.repos.receptorSaysAsked = lib.mkOption {
    type = lib.types.bool;
    default = false;
    description = ''
      Whether the GitHub receptor tells mycelium how each change it names
      asks the review: of the declared login directly, or through one of
      the declared teams. The cell fed the change is then told which.
      Off by default: a mycelium node from before it took the word reads
      the receptor's changes as unsound, and an older mycelium refuses
      the word whole, so turn it on only where the realm's node runs a
      build that takes it, started since the switch that brought it.
    '';
  };

  options.jitsusama.repos.receptorOwners = lib.mkOption {
    type = lib.types.attrsOf (lib.types.listOf owner);
    default = { };
    example = {
      work = [ "some-company" ];
      personal = [ "someone" ];
    };
    description = ''
      The GitHub owners whose repositories each realm's receptor counts and
      names changes of, by realm; mycelium is told them too, and takes no
      other owner's change. A machine counts only its own realm's, and an
      owner listed under two realms is counted in neither.
    '';
  };

  config = {
    home.packages = [ wrapped ];
    # How agents are to ask it, and the Code words to answer in.
    home.file.".pi/agent/skills/repos/SKILL.md".source = ./SKILL.md;

    # A realm's name, like an owner's, holds no whitespace, ';' or '=', so
    # it can't break the one word every realm's owners are given in.
    assertions = [
      {
        assertion = lib.all (name: builtins.match "[A-Za-z0-9._-]+" name != null) (
          lib.attrNames receptorOwners
        );
        message = "jitsusama.repos.receptorOwners names a realm with more than letters, digits, '.', '_' or '-'.";
      }
    ];

    # The refresh asks only through the broker's socket, so a machine
    # without one skips it rather than failing every five minutes.
    systemd.user.services.repos-refresh = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
      Unit = {
        Description = "Asks GitHub after each repository's open changes, for repos";
        After = [ "github-broker.socket" ];
        Wants = [ "github-broker.socket" ];
        ConditionPathExists = "%t/github-broker.sock";
        # Three tries in two minutes before it counts as failed, as set
        # out under RestartForceExitStatus.
        StartLimitIntervalSec = "2min";
        StartLimitBurst = 3;
      };
      Service = {
        Type = "oneshot";
        ExecStart = "${lib.getExe wrapped} refresh";
        Slice = "background.slice";
        # Exit 69 (unavailable) is GitHub or the broker out of reach, which
        # is mostly a moment's blip: on 16 November one failed name lookup
        # failed the unit, and the next run, five minutes on, was clean.
        # So it's tried again twice, 30 seconds apart, and an outage that
        # lasts still fails the unit within a minute. Any other failure,
        # such as GitHub refusing, fails it at once, as before.
        RestartForceExitStatus = "69";
        RestartSec = "30s";
        Environment = receptor;
      };
    };
    systemd.user.timers.repos-refresh = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
      Unit.Description = "Refreshes repos's GitHub changes every five minutes";
      Timer = {
        OnBootSec = "1min";
        OnUnitActiveSec = "5min";
      };
      Install.WantedBy = [ "timers.target" ];
    };

    # The counting needs only git, so it runs apart from the refresh, which
    # waits on the broker. Its first run counts every head apart from its
    # branch, about a minute on a machine with hundreds of trees; each
    # after counts only the pairs of commits that moved.
    systemd.user.services.repos-count = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
      Unit.Description = "Counts how far each head is from its branch, for repos";
      Service = {
        Type = "oneshot";
        ExecStart = "${lib.getExe wrapped} count";
        Slice = "background.slice";
      };
    };
    systemd.user.timers.repos-count = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
      Unit.Description = "Counts how far repos's heads are from their branches every five minutes";
      Timer = {
        OnBootSec = "2min";
        OnUnitActiveSec = "5min";
      };
      Install.WantedBy = [ "timers.target" ];
    };

    # In background.slice: it reads the disk as git writes, which agents
    # do all day, and a view a moment behind costs Joel nothing.
    systemd.user.services.repos = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
      Unit = {
        Description = "Holds every repository ready for its views, read again as git writes";
        # Restarted after a switch reloads the units, it comes back as the
        # new one.
        X-SwitchMethod = "restart";
        # Its socket is systemd's, handed to it as it starts.
        Requires = [ "repos.socket" ];
        After = [ "repos.socket" ];
      };
      Service = {
        # Run by its name, so ps -ef reads repos rather than a store path
        # (docs/daemons.md, Shown). The wrapper would exec it under its own
        # path, so it runs bare, given the wrapper's settings here.
        ExecStart = "@${lib.getExe repos} repos serve";
        Environment = lib.mapAttrsToList (name: value: ''"${name}=${value}"'') settings;
        Restart = "on-failure";
        RestartSec = 5;
        Slice = "background.slice";
      };
      Install.WantedBy = [ "default.target" ];
    };

    # Its socket, held by systemd whether or not the daemon runs, so a view
    # asking while it starts waits on it rather than finding no socket.
    systemd.user.sockets.repos = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
      Unit.Description = "Where the views ask the repos daemon";
      Socket = {
        ListenStream = "%t/daemons/repos.sock";
        SocketMode = "0600";
        DirectoryMode = "0700";
      };
      Install.WantedBy = [ "sockets.target" ];
    };
  };
}
