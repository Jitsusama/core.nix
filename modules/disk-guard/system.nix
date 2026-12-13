# What the machine's disk guard is given the same way on NixOS and on a Mac:
# its config, which nixos.nix and darwin.nix each fill with that system's
# sources, and the file the guard reads it from. The file is rendered as the
# config is, its null sources, classes and budgets dropped, and the build
# refuses one the guard's check-config refuses. A machine whose builder
# can't run its code, and whose system no check runs on, is warned that
# nothing ran its guard's scenarios, until it names the source its guard
# is built from, which the warning says.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  inherit (pkgs.stdenv) buildPlatform hostPlatform;
  package = pkgs.callPackage ./package.nix { };
  # Whether the machine's code can't be run where it is built.
  crossed = !buildPlatform.canExecute hostPlatform;
  # The guard that refuses the config as it is built, which is the
  # builder's to run: the machine's own guard wherever its builder can
  # run that, and otherwise one made for the builder. That one is asked
  # for with no scenario, whatever its system would be given: a
  # scenario's change alone would otherwise make a new config file,
  # whose path each daemon is started with.
  refuser =
    if crossed then pkgs.buildPackages.callPackage ./package.nix { scenarios = false; } else package;
  # Each as text alone, since they are compared and said and neither
  # is built: what the machine's guard is built from, and what the
  # machine names as passing its scenarios.
  plainly = path: builtins.unsafeDiscardStringContext (toString path);
  built = plainly package.src;
  vouched = lib.mapNullable plainly config.jitsusama.disk-guard.scenariosVouchedSource;
  option = "jitsusama.disk-guard.scenariosVouchedSource";
  json = pkgs.formats.json { };
  settings = config.jitsusama.disk-guard.settings;

  dropped = lib.filterAttrs (_: value: value != null);
  account = settings.account or { };
  rendered = settings // {
    version = 1;
    scope = "system";
    sources = dropped settings.sources;
    account =
      account
      // {
        classes = dropped (account.classes or { });
      }
      # A budget by a class's name is dropped as the class is, by null,
      # so a machine that drops a class another module holds to one
      # needn't force the whole of them.
      // lib.optionalAttrs (account ? budgets) {
        budgets = lib.mapAttrs (_: most: if builtins.isAttrs most then dropped most else most) (
          dropped account.budgets
        );
      }
      # A kind of the store's holders is dropped by null as a class is.
      // lib.optionalAttrs (account ? store) {
        store = account.store // {
          holders = dropped (account.store.holders or { });
        };
      };
  };
in
{
  options.jitsusama.disk-guard = {
    settings = lib.mkOption {
      type = lib.types.submodule { freeformType = json.type; };
      default = { };
      description = ''
        The machine's guard's config: its bands, its sources, and its policy
        for Nix's garbage, generations and linking. A source set to null is
        dropped, and so is a class of `account.classes`, a budget of
        `account.budgets` or a kind of `account.store.holders`. The name of a
        class or of a kind, its `made_by` and its `for` hold no `/`: the build
        refuses one that does, naming it, since a record of the account tells a
        word that holds one as nothing. `keep` names what the machine keeps, a
        reason by path, which the guard never offers to clear or asks about.
      '';
    };
    scenariosVouchedSource = lib.mkOption {
      type = lib.types.nullOr lib.types.path;
      default = null;
      description = ''
        The machine's word that its guard's source passed its scenarios on
        this machine's system, which nothing checks. A machine built where
        its code can't be run is given a guard with no scenario, since its
        builder can't run them, and no check runs them for its system, so
        the machine warns, which a check that a machine evaluates without
        warnings refuses. The warning says the source the guard is built
        from, a store path that holds no scenario. Name that path here, as
        the text the warning gives, once this machine built on its own
        system has built its guard: that build is of the same source with
        the scenarios beside it, and runs them. While the path named is
        what the guard is built from, the machine says nothing. Once the
        guard's source moves, the machine warns again and says both
        paths, so a source changed later doesn't go unproven unsaid; a
        move of the compiler, of how the guard is built, or of a scenario
        alone, moves no source and isn't said. A source named by the expression that gives it, and
        not as text, follows each later one and vouches for them all
        unproven. A machine built where its code runs, or for
        x86_64-linux, whose scenarios the checks run, warns of nothing
        either way.
      '';
    };
    configFile = lib.mkOption {
      type = lib.types.package;
      internal = true;
      readOnly = true;
      description = "The config as the guard reads it, refused at build by the guard itself.";
    };
  };

  # A guard built where its code can't be run holds no scenario
  # (package.nix). Where no check runs them for its system either, the
  # machine is told that the guard that clears its disk is unproven,
  # until it names what that guard is built from. The warning says
  # that source, which nothing else of a machine does, and says a
  # source named that the guard has moved on from apart from none
  # named: a machine that set the option is otherwise told to set it.
  config.warnings =
    lib.optional (crossed && hostPlatform.system != "x86_64-linux" && vouched != built)
      (
        "the disk guard's scenarios were run by nothing for this machine: "
        + "${buildPlatform.system}, which builds it, can't run ${hostPlatform.system}'s code, "
        + "so the guard that clears its disk is one no build tried first; build the machine on "
        + "${hostPlatform.system} to have them run, "
        + (
          if vouched == null then
            "or, once a build there has run them, name the source its guard is built from, "
            + "${built}, in ${option}"
          else
            "since ${option} names ${vouched} and its guard is built from ${built} now, which "
            + "is named there once a build on ${hostPlatform.system} has run them"
        )
      );

  config.jitsusama.disk-guard.configFile =
    pkgs.runCommandLocal "disk-guard-system.json"
      {
        text = builtins.toJSON rendered;
        passAsFile = [ "text" ];
      }
      ''
        ${lib.getExe refuser} check-config "$textPath"
        cp "$textPath" $out
      '';
}
