# The checks of what a switch does with the home's rows, which local-sites'
# checks.nix gathers beside its own: what it refuses of the rows a machine
# declares for its live sites, and that the home's own step ends it only
# for a fault of the machine's own, never for what sessions write.
# The first is apart since it evaluates a machine of its own, one whose rows
# are wrong, where the rest share the machines checks.nix evaluates.
{
  account,
  holds,
  # An account on a machine in a realm, which checks.nix evaluates once and
  # hands here: the rows core declares, which nothing here refuses.
  inRealm,
  lib,
  onLinux,
  pkgs,
  self,
  workstation,
  ...
}:
{
  # What a switch refuses of a declared row before the home's builder would,
  # as the machine switches (faults.py's ours and unlisted): a row with no name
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
# The step below is a Linux machine's, naming that system's Python, so it
# runs, and its check builds, only there.
// onLinux {
  # The home's step at a switch, run as home-manager runs its steps, under
  # `set -eu`. On a record that can't be opened, which is what sessions
  # write, the builder says whether the last build stays or a first home
  # is built without the record, the step says the same in a line of its
  # own with the command that builds the home again once that is mended,
  # and the step after it still runs. So it does where a folder stands in
  # the documents in the way of a file of the home's own, which the builder
  # says stays until what is in its way is moved. On a sound record the step says
  # no such line and the builder's own reaches the switch's output. On a
  # builder that ends 1, which is the machine's own fault, the switch ends
  # there, as it does on the real builder with rows declared wrongly or no
  # sources to build from. The step is
  # the one a machine in a realm switches by, its
  # documents moved into the build's own folder, where a record can be
  # planted (tests/home-lets-a-switch-go-on.sh).
  local-sites-home-lets-a-switch-go-on =
    pkgs.runCommandLocal "local-sites-home-lets-a-switch-go-on"
      {
        step = inRealm.home.activation.localSitesHome.data;
        documents = inRealm.jitsusama.local-sites.documents;
        passAsFile = [ "step" ];
      }
      ''
        ${lib.getExe pkgs.bash} ${./tests/home-lets-a-switch-go-on.sh} "$stepPath" "$documents"
        touch $out
      '';
}
