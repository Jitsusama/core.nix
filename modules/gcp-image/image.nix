# How a repository built on core names and publishes the image its
# provider's machines boot, given the machine and what every image's name
# starts with: the name is the machine's derivation's own hash, so each
# change to the machine is an image of its own, and gcp-provider boots
# one built from another configuration only while its own isn't
# published (provider.sh's logged_image).
# gcp-image puts it in the project under that name, from a lender that
# built it, checked against `hashes`: its tarball's sha256 in hex and md5
# in base64, as Cloud Storage gives an object's, and the image's `name`
# beside them. `hashes` holds no path of
# the image, so the machine that signs can fetch it alone, a few bytes,
# and sign for and check the object by the build's own hashes; and since
# it names its image, a store key's signature of that one folder vouches
# for the name and the hashes together, which is what gcp-provider-act
# makes an image by (modules/gcp-provider/acts/acts.sh). Those are
# written by the lender that built the image, so they show that the
# object is what that lender built, sent once and never swapped; that it
# is what this configuration gives rests on the lender, as every Nix
# remote build does.
# `publish` is the name and the two derivations, a word each, as words
# only, for the publish's run lines: it carries no context, so neither
# derivation nor anything they build joins the closure of what says it.
{
  # The NixOS machine the image is of, as `nixosSystem` gives it, built
  # with Google's image module.
  machine,
  # What every image's name starts with, as gcp-image is built to know
  # (program.nix) and the provider is told (its `namePrefix` and `node-`).
  prefix,
}:
let
  shapes = import ./shapes.nix;
  image = machine.config.system.build.googleComputeImage;
  name =
    prefix + builtins.substring 0 12 (builtins.unsafeDiscardStringContext (baseNameOf image.drvPath));
  hashes =
    machine.pkgs.runCommand "${prefix}hashes"
      {
        nativeBuildInputs = [ machine.pkgs.openssl ];
      }
      ''
        bash ${./image-hashes.sh} ${image} $out ${name}
      '';
in
# A name gcp-image would refuse is refused before an image is built.
assert
  shapes.isPrefix prefix || throw "core.lib.gcpImagePublished's prefix: ${shapes.notAPrefix prefix}";
{
  inherit image hashes name;
  publish = builtins.unsafeDiscardStringContext "${name} ${image.drvPath} ${hashes.drvPath}";
}
