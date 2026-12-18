# The checks of gcp-provider-act, which checks.nix gathers with every
# other folder's; its opening comment says what each kind of check
# proves. Each builds the program as a repository built on core does,
# by `core.lib.gcpProviderActs`, on made-up settings, so none reaches a
# cloud.
{
  holds,
  lib,
  onLinux,
  pkgs,
  self,
  ...
}:
let
  # The program on made-up settings and any `settings` given, its
  # gcp-image a stand-in found by the check's environment
  # (a-provider-act-does-only-what-its-ask-names.sh).
  actsOn =
    settings:
    self.lib.gcpProviderActs pkgs (
      {
        project = "made-up-project";
        actsAs = "made-agents@made-up-project.iam.gserviceaccount.com";
        imagePrefix = "made-gcp-machine-node-";
        imagesBucket = "made-images";
        carryBucket = "made-carry";
        carryFolder = "sys/";
        stateFolder = "kept-apart/gcp-provider";
        dataDisk = "world";
        landedAs = "landed";
        gcpImage = pkgs.writeShellScriptBin "gcp-image" ''
          exec ${lib.getExe pkgs.bash} "$STAND_IN_GCP_IMAGE" "$@"
        '';
        family = "made-family";
        labels = "made=up";
        checkout = "/made/checkout";
        makesGit = "/made/git";
        walkerPrefix = "made-gcp-machine-";
      }
      // settings
    );
  # Whether the output refuses `settings` as it's evaluated.
  actsRefuse = settings: !(builtins.tryEval (actsOn settings).drvPath).success;
in
# Its lock is util-linux's flock, which is Linux's.
onLinux {
  # It signs, makes, joins, lays and reads only what its ask names, and
  # refuses every other ask before it asks the cloud
  # (modules/gcp-provider/acts/a-provider-act-does-only-what-its-ask-names.sh).
  a-provider-act-does-only-what-its-ask-names =
    pkgs.runCommandLocal "a-provider-act-does-only-what-its-ask-names"
      { nativeBuildInputs = [ pkgs.jq ]; }
      ''
        ${lib.getExe pkgs.bash} ${./a-provider-act-does-only-what-its-ask-names.sh} \
          ${lib.getExe (actsOn { })}
        touch $out
      '';

  # It builds on the settings a machine gives, and refuses as it's
  # evaluated each it would misread: a carry bucket that is the images
  # bucket, a prefix or field gcp-image refuses, a state folder from
  # the top of the machine, and a project or account of another shape.
  gcp-provider-act-refuses-settings-it-would-misread =
    holds "gcp-provider-act-refuses-settings-it-would-misread"
      "core.lib.gcpProviderActs built on settings it would misread, or refused the ones a machine gives"
      (
        !actsRefuse { }
        && !actsRefuse {
          gcpImage = null;
          family = null;
          labels = null;
          checkout = null;
          makesGit = null;
          walkerPrefix = null;
          carryFolder = null;
        }
        && lib.all actsRefuse [
          { carryBucket = "made-images"; }
          { imagePrefix = "made-gcp-machine-node"; }
          { landedAs = "id"; }
          { stateFolder = "/home/someone/state"; }
          { dataDisk = "world disk"; }
          { project = "Made Up"; }
          { actsAs = "someone@example.com"; }
          { carryBucket = "gs://made-carry"; }
          { checkout = "made/checkout"; }
          { makesGit = "git"; }
          { walkerPrefix = "made gcp machine"; }
          { carryFolder = "sys"; }
          { carryFolder = "../sys/"; }
          {
            makesGit = null;
            walkerPrefix = "made-gcp-machine-";
          }
        ]
      );
}
