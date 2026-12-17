# gcp-image as a repository built on core runs it: the crate's program
# (package.nix), told what every image's name starts with and the field
# its make's log names a landed commit by, the two things that differ by
# who makes machines. Both go by its environment, so whoever runs it
# types neither and no run can name another's images.
{
  lib,
  callPackage,
  makeBinaryWrapper,
  runCommand,
  # What every image's name starts with, as image.nix names them.
  prefix,
  # The field make's log names the landed commit by, which the provider
  # reads the same (gcp-provider's `imageLandedAs`).
  landedAs,
}:
let
  package = callPackage ./package.nix { };
  shapes = import ./shapes.nix;
in
# The program refuses either as it starts, ending 78, which whoever
# built it would meet at the first image signed, after it was built.
assert lib.assertMsg (shapes.isPrefix prefix) "gcp-image's prefix: ${shapes.notAPrefix prefix}";
assert lib.assertMsg (shapes.isLandedField landedAs)
  "gcp-image's landedAs: ${shapes.notALandedField landedAs}";
runCommand "gcp-image-${package.version}"
  {
    nativeBuildInputs = [ makeBinaryWrapper ];
    inherit (package) meta;
  }
  ''
    makeWrapper ${lib.getExe package} $out/bin/gcp-image \
      --set GCP_IMAGE_PREFIX ${lib.escapeShellArg prefix} \
      --set GCP_IMAGE_LANDED_AS ${lib.escapeShellArg landedAs}
  ''
