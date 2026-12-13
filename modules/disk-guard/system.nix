# What the machine's disk guard is given the same way on NixOS and on a Mac:
# its config, which nixos.nix and darwin.nix each fill with that system's
# sources, and the file the guard reads it from. The file is rendered as the
# config is, its null sources, classes and budgets dropped, and the build
# refuses one the guard's check-config refuses. A machine whose builder
# can't run its code, and whose system no check runs on, is warned that
# nothing ran its guard's scenarios, until it names the source that
# passed them.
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
  vouched = config.jitsusama.disk-guard.scenariosVouchedSource;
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
        The guard's source known to pass its scenarios on this machine's
        system, which a machine built where its code can't be run may run
        unproven, saying nothing, while it is what the machine's guard is
        built from. Its builder can't run the scenarios and no check runs
        them for its system, so the machine warns, which a check that a
        machine evaluates without warnings refuses. Name the source, the
        `src` of the machine's guard, once a guard built from it with
        `scenarios = true` on the machine's own system passed them. Given
        another source, the machine warns again, so a guard changed later
        doesn't go unproven unsaid, unless it is named by the expression
        giving the guard's source, which vouches unproven for each later
        one. A machine built where its code runs, or for x86_64-linux,
        whose scenarios the checks run, is proven either way.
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
  # until it names the source that passed them.
  config.warnings =
    lib.optional
      (crossed && hostPlatform.system != "x86_64-linux" && toString vouched != toString package.src)
      (
        "the disk guard's scenarios were run by nothing for this machine: "
        + "${buildPlatform.system}, which builds it, can't run ${hostPlatform.system}'s code, "
        + "so the guard that clears its disk is one no build tried first; build the machine on "
        + "${hostPlatform.system} to have them run, or name the source that passed them there in "
        + "jitsusama.disk-guard.scenariosVouchedSource"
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
