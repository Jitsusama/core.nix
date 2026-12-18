# gcp-provider-act (acts.sh), the program a machine holding the
# provider's account declares its acts by, so a session elsewhere asks
# it to sign, make, join, lay and read rather than being seated where
# the account is. Every setting is the machine's to say and has no
# default: which acts it declares, who may ask and how each is fenced
# are said where the machine declares them, never here.
{
  lib,
  writeShellApplication,
  coreutils,
  jq,
  util-linux,
  # The project, and the account every call acts as.
  project,
  actsAs,
  # What every node image's name opens with, the bucket an image's
  # tarball goes through to be made one, and the bucket carried objects
  # lie in, the one carry-urls signs for.
  imagePrefix,
  imagesBucket,
  carryBucket,
  # The folder of the carry bucket every object carry-urls signs lies
  # under, ending in a slash, so a machine that declares the act for
  # one asker hands it that asker's carried objects alone; or null,
  # for the whole bucket.
  carryFolder ? null,
  # The provider's state folder from the top of the account's state,
  # and its data disk's name, which names the data snapshot's file
  # there, each as the provider is given them (gcp-provider's
  # `stateFolder` and `dataDisk`), so an act lays and reads them where
  # the provider does.
  stateFolder,
  dataDisk ? "data",
  # The field the made log names a landed commit by
  # (gcp-provider's `imageLandedAs`).
  landedAs,
  # gcp-image, built as `core.lib.gcpImage` builds it, and what its
  # make names each image's family and labels by and reads main in; or
  # none, which signs and makes no image and still lays, joins and reads.
  gcpImage ? null,
  family ? null,
  labels ? null,
  checkout ? null,
  # The program make runs as git, by its whole path, as gcp-image's
  # GCP_IMAGE_GIT names it, for a machine that reads main elsewhere
  # than a checkout it fetches; or null, for the git on the path.
  # Not named `git`, which callPackage would fill with nixpkgs' own.
  makesGit ? null,
  # What names every machine that git may read main on open with, for a
  # git that reads it on a machine of the provider's: an ask then names
  # one (`walker`), handed to git as GCP_PROVIDER_ACT_WALKER. Null, an
  # ask naming one is refused.
  walkerPrefix ? null,
}:
let
  imageShapes = import ../../gcp-image/shapes.nix;
  shaped = pattern: value: builtins.isString value && builtins.match pattern value != null;
  bucket = "[a-z0-9][a-z0-9._-]{1,61}[a-z0-9]";
  wholePath = "/[A-Za-z0-9/._+-]+";
  refused =
    setting: value: wanted:
    "gcp-provider-act's ${setting} is ${builtins.toJSON value}, not ${wanted}";
  orNone = value: if value == null then "" else value;
  settings = {
    GCP_PROVIDER_ACT_PROJECT = project;
    GCP_PROVIDER_ACT_AS = actsAs;
    GCP_PROVIDER_ACT_IMAGE_PREFIX = imagePrefix;
    GCP_PROVIDER_ACT_IMAGES_BUCKET = imagesBucket;
    GCP_PROVIDER_ACT_CARRY_BUCKET = carryBucket;
    GCP_PROVIDER_ACT_CARRY_FOLDER = orNone carryFolder;
    GCP_PROVIDER_ACT_STATE = stateFolder;
    GCP_PROVIDER_ACT_DATA_DISK = dataDisk;
    GCP_PROVIDER_ACT_LANDED_AS = landedAs;
    GCP_PROVIDER_ACT_GCP_IMAGE = if gcpImage == null then "" else lib.getExe gcpImage;
    GCP_PROVIDER_ACT_FAMILY = orNone family;
    GCP_PROVIDER_ACT_LABELS = orNone labels;
    GCP_PROVIDER_ACT_CHECKOUT = orNone checkout;
    GCP_PROVIDER_ACT_GIT = orNone makesGit;
    GCP_PROVIDER_ACT_WALKER_PREFIX = orNone walkerPrefix;
  };
  # Each in single quotes, as the provider's package.nix says its own, since
  # runtimeEnv writes a word with dashes bare and shellcheck fails it.
  told = lib.concatStrings (
    lib.mapAttrsToList (
      name: value: "export ${name}='${lib.replaceStrings [ "'" ] [ "'\\''" ] value}'\n"
    ) settings
  );
in
# Each reaches a word of gcloud's or a path the act writes as it is
# written, so one of another shape is refused here, not at an ask.
assert lib.assertMsg (shaped "[a-z][a-z0-9-]{4,28}[a-z0-9]" project) (
  refused "project" project "a project's id of small letters, digits and hyphens"
);
assert lib.assertMsg (shaped "[a-z][a-z0-9-]*@[a-z0-9.-]+\\.iam\\.gserviceaccount\\.com" actsAs) (
  refused "actsAs" actsAs "a service account's address"
);
assert lib.assertMsg (imageShapes.isPrefix imagePrefix)
  "gcp-provider-act's imagePrefix: ${imageShapes.notAPrefix imagePrefix}";
assert lib.assertMsg (imageShapes.isLandedField landedAs)
  "gcp-provider-act's landedAs: ${imageShapes.notALandedField landedAs}";
assert lib.assertMsg (shaped bucket imagesBucket) (
  refused "imagesBucket" imagesBucket "a bucket's name"
);
assert lib.assertMsg (shaped bucket carryBucket) (
  refused "carryBucket" carryBucket "a bucket's name"
);
# A carried object is signed for anyone who holds its URL, and the
# images bucket's are made machines' disks, so the two are never one.
assert lib.assertMsg (imagesBucket != carryBucket)
  "gcp-provider-act's carryBucket is its imagesBucket, so carry-urls would sign for what images are made of";
assert lib.assertMsg (shaped "[a-z0-9][a-z0-9._-]*(/[a-z0-9][a-z0-9._-]*)*" stateFolder) (
  refused "stateFolder" stateFolder "a folder's path from the top of the account's state"
);
assert lib.assertMsg (shaped "[a-z][a-z0-9]{0,15}" dataDisk) (
  refused "dataDisk" dataDisk "one short word of small letters and digits"
);
assert lib.assertMsg (checkout == null || shaped wholePath checkout) (
  refused "checkout" checkout "null or a checkout by its whole path"
);
assert lib.assertMsg (carryFolder == null || shaped "([A-Za-z0-9][A-Za-z0-9._=-]*/)+" carryFolder) (
  refused "carryFolder" carryFolder "null or a folder's name ending in a slash"
);
assert lib.assertMsg (makesGit == null || shaped wholePath makesGit) (
  refused "makesGit" makesGit "null or a program by its whole path"
);
assert lib.assertMsg (
  walkerPrefix == null || (makesGit != null && imageShapes.isPrefix walkerPrefix)
) (refused "walkerPrefix" walkerPrefix "null, or a machine name's opening beside a git");
writeShellApplication {
  name = "gcp-provider-act";
  # gcloud is the account's own, found on its path, as the provider's is.
  runtimeInputs = [
    coreutils
    jq
    util-linux
  ];
  text = told + builtins.readFile ./acts.sh;
}
