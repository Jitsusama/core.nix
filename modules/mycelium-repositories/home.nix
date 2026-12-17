# The repositories a machine lays commits of, each under a name, for a
# run at a commit: `mycelium run --need machine=MACHINE --commit
# NAME@ID -- COMMAND`, asked on any machine of the realm, has this
# machine lay commit ID of the repository it declares as NAME in a
# scratch folder of its own and run the command there, strictly fenced.
# Whoever asks names the repository by this name alone, so where a
# commit is fetched from is written here and nowhere else.
#
#   jitsusama.mycelium.repositories.some-work = {
#     source = "https://example.org/someone/some-work.git";
#     says = "the work this machine builds and tests";
#   };
#
# The node runs no git of its own. The declaration hands it, for each
# name, the words that lay a commit (`declared`): one program
# (lays-a-commit.sh), which of the source's commits it lays (`held`)
# and the source, after which the node adds the commit's id and a new
# folder. The program is named where the system
# links the account's packages, as the call probe is
# (../mycelium/home.nix, which takes this file in): by its
# store path a new git would move the declared file and start a Mac's
# node again, ending its sessions, though no repository changed.
#
# Any session of the realm may ask for any commit the source holds
# where `held` says, and the command it names then runs here with what
# that commit holds, in the strict fence. The program lays no other
# commit: a forge hands out by id the head of a change a stranger
# proposes, which no branch of the source holds. Unsaid, `held` is
# `trunk`: only what the source's own branch holds, which is what was
# let in there. `branch` lays any branch's commit, so a session has
# its pushed work run before it merges; and since whoever may push to
# a source adds a branch to it, a person, a program a forge lets write
# or a key that got out, it is for a source whose every writer's work
# may run so on this machine. And declare only a source that is
# fetched with no name or password: the program is given none.
#
# What a commit holds is the person's own code only where nobody else
# pushes to its source. Unsaid, others do (`othersPush`), and the
# declaration says so of the repository: its node then runs every
# command at a commit of it as a stranger's, through the words the
# machine's strict fence declares for one, and refuses it where it
# declares none, as a node from before the word refuses the whole
# row. Say `othersPush = false` only of a source the person's own
# account and sessions alone push to.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.mycelium;
  # As mycelium takes a repository's name: one to sixty-four letters,
  # digits, dashes and underscores.
  named = name: builtins.match "[A-Za-z0-9_-]{1,64}" name != null;
  # A source git reads as a place and never as an option or as two
  # words: it opens with no dash and holds no space or line's end.
  placed = source: builtins.match "[^-[:space:]][^[:space:]]*" source != null;
  program = pkgs.writeShellApplication {
    name = "mycelium-lays-a-commit";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.git
    ];
    # The node gives it no path, and it takes none of anyone's.
    inheritPath = false;
    runtimeEnv.GIT_SSL_CAINFO = "${pkgs.cacert}/etc/ssl/certs/ca-bundle.crt";
    text = builtins.readFile ./lays-a-commit.sh;
  };
  linked = "/etc/profiles/per-user/${config.home.username}/bin/${program.meta.mainProgram}";
in
{
  options.jitsusama.mycelium = {
    repositories = lib.mkOption {
      type = lib.types.attrsOf (
        lib.types.submodule {
          options = {
            source = lib.mkOption {
              type = lib.types.str;
              example = "https://example.org/someone/some-work.git";
              description = ''
                Where git fetches the repository from, as `git fetch` takes
                it. This machine's node fetches it as its own account,
                given no name, password or key, so it is a source that
                asks for none.
              '';
            };
            held = lib.mkOption {
              type = lib.types.enum [
                "trunk"
                "branch"
              ];
              default = "trunk";
              description = ''
                Which of the source's commits this machine lays: `trunk`,
                only those the branch the source names its own holds, or
                `branch`, those any of its branches holds. Whoever may push
                to the source adds a branch to it, so say `branch` only of
                a source whose every writer's work may run on this machine.
                Neither lays a commit no branch holds, as a forge holds the
                head of a change a stranger proposes.
              '';
            };
            othersPush = lib.mkOption {
              type = lib.types.bool;
              default = true;
              description = ''
                Whether anyone but the person's own account and sessions
                pushes to the source. Where they do, as when this says
                nothing, a commit of it holds a stranger's code: this
                machine runs a command there only through the words its
                strict fence declares for a stranger's run, and refuses it
                where it declares none. Say `false` only of a source the
                person alone writes, whose commits then run as their own
                code does.
              '';
            };
            says = lib.mkOption {
              type = lib.types.str;
              example = "the work this machine builds and tests";
              description = "What the repository is, in a line, for whoever lists them.";
            };
          };
        }
      );
      default = { };
      description = ''
        The repositories this machine lays commits of, each under the name
        a run at a commit asks for it by. Any session of the realm may
        have a command run here, strictly fenced, in any commit a source
        named here holds where its `held` says: on its trunk, unless
        `held` says any branch. It runs as a stranger's code unless
        the repository's `othersPush` says false.
      '';
    };

    repositoriesDeclared = lib.mkOption {
      type = lib.types.attrsOf (lib.types.attrsOf lib.types.anything);
      internal = true;
      readOnly = true;
      description = "Each repository as the machine's declaration says it to the node: the words that lay a commit of it, and what it is.";
    };

    laysACommit = lib.mkOption {
      type = lib.types.package;
      internal = true;
      readOnly = true;
      description = "The program the declared words name, which lays one commit of a source in a folder.";
    };
  };

  config = {
    assertions = [
      {
        assertion = cfg.repositories == { } || cfg.declares != null;
        message = "jitsusama.mycelium.repositories needs a machine that declares itself, in jitsusama.mycelium.declares: its node reads them from that declaration.";
      }
      {
        assertion = lib.all named (lib.attrNames cfg.repositories);
        message = "Each name in jitsusama.mycelium.repositories is 1 to 64 letters, digits, dashes and underscores.";
      }
      {
        assertion = lib.all (repository: placed repository.source) (lib.attrValues cfg.repositories);
        message = "Each source in jitsusama.mycelium.repositories is one word that opens with no dash, as git fetch takes a place.";
      }
    ];

    jitsusama.mycelium = {
      laysACommit = program;
      # A repository only the person pushes to says no `others_push`,
      # so a node from before the word still reads its row.
      repositoriesDeclared = lib.mapAttrs (
        _: repository:
        {
          lays = [
            linked
            repository.held
            repository.source
          ];
          inherit (repository) says;
        }
        // lib.optionalAttrs repository.othersPush { others_push = true; }
      ) cfg.repositories;
    };

    # Where the declared words find the program.
    home.packages = lib.optional (cfg.repositories != { }) program;
  };
}
