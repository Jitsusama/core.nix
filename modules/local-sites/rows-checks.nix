# The check of what a switch refuses of the rows a machine declares for its
# live sites, which local-sites' checks.nix gathers beside its own. It is
# apart since it evaluates a machine of its own, one whose rows are wrong,
# where the rest share the machines checks.nix evaluates.
{
  account,
  holds,
  # An account on a machine in a realm, which checks.nix evaluates once and
  # hands here: the rows core declares, which nothing here refuses.
  inRealm,
  lib,
  pkgs,
  self,
  workstation,
  ...
}:
{
  # What a switch refuses of a declared row before the home's builder would,
  # as the machine switches (home.py's ours and unlisted): a row with no name
  # and one whose path leads off the sites, each said with its rows, and
  # neither said of the rows core declares. One machine is evaluated for both.
  local-sites-refuses-a-row-the-home-would =
    let
      planted = account (
        workstation.extendModules {
          modules = [
            {
              home-manager.users.someone = {
                imports = [ self.homeModules.local-sites ];
                jitsusama.local-sites = {
                  mounts = {
                    "../up" = pkgs.emptyDirectory;
                    wren = pkgs.emptyDirectory;
                  };
                  rows = {
                    "../up" = {
                      name = "Up";
                      what = "A site named off the sites.";
                    };
                    wren = {
                      name = "";
                      what = "A site with no name.";
                    };
                    # One of core's own, its name taken away.
                    system.name = lib.mkForce "";
                  };
                };
              };
            }
          ];
        }
      );
      # What the home module says refusing, in words holding `infix`, or nothing.
      refusal =
        infix: of:
        (lib.findFirst (check: !check.assertion && lib.hasInfix infix check.message) {
          message = "nothing";
        } of.assertions).message;
      nameless = refusal "sites with no name" planted;
      astray = refusal "lead off the sites" planted;
      ofCore = map (infix: refusal infix inRealm) [
        "sites with no name"
        "lead off the sites"
      ];
    in
    holds "local-sites-refuses-a-row-the-home-would"
      (lib.concatStrings [
        "A switch doesn't refuse the declared rows the home's builder would, and those alone: "
        "of the rows with no name it says ${nameless}; of the row off the sites, ${astray}; "
        "and of the rows core declares, ${toString ofCore}."
      ])
      (
        lib.hasInfix "sites with no name: system wren;" nameless
        && lib.hasInfix "lead off the sites: ../up;" astray
        && lib.all (said: said == "nothing") ofCore
      );
}
