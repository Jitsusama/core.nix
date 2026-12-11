# What the machine's disk guard is given the same way on NixOS and on a Mac:
# its config, which nixos.nix and darwin.nix each fill with that system's
# sources, and the file the guard reads it from. The file is rendered as the
# config is, its null sources, classes and budgets dropped, and the build
# refuses one the guard's check-config refuses. A machine whose builder
# can't run its code is warned that nothing ran its guard's scenarios.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  # The guard that refuses the config as it is built, which is the
  # builder's to run: one made for the machine that builds this one,
  # the machine's own guard wherever it is built by its own kind.
  refuser = pkgs.buildPackages.callPackage ./package.nix { };
  inherit (pkgs.stdenv) buildPlatform hostPlatform;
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
        `account.budgets` or a kind of `account.store.holders`. `keep` names what
        the machine keeps, a reason by path, which the guard never offers to
        clear or asks about.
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
  # (package.nix), and no check runs them for its system either: the
  # machine is told that the guard that clears its disk is unproven.
  config.warnings = lib.optional (!buildPlatform.canExecute hostPlatform) (
    "the disk guard's scenarios were run by nothing for this machine: "
    + "${buildPlatform.system}, which builds it, can't run ${hostPlatform.system}'s code, "
    + "so the guard that clears its disk is one no build tried first; build the machine on "
    + "${hostPlatform.system} to have them run"
  );

  config.jitsusama.disk-guard.configFile =
    pkgs.runCommandLocal "disk-guard-system.json"
      {
        text = builtins.toJSON rendered;
        passAsFile = [ "text" ];
        passthru = { inherit refuser; };
      }
      ''
        ${lib.getExe refuser} check-config "$textPath"
        cp "$textPath" $out
      '';
}
