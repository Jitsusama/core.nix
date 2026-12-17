# The checks of gcp-image, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  bareNixos,
  holds,
  onLinux,
  passesClippy,
  pkgs,
  self,
  ...
}:
let
  # What the output a repository built on core reads gives of a machine
  # built as a Compute Engine image, nixpkgs' own.
  published = self.lib.gcpImagePublished {
    machine = bareNixos [ ./as-compute-image.nix ];
    prefix = "made-gcp-machine-node-";
  };
  # The program as a repository built on core takes it, by the output.
  built = self.lib.gcpImage pkgs {
    prefix = "made-gcp-machine-node-";
    landedAs = "landed";
  };
  shapes = import ./shapes.nix;
  said = took: if took then "yes" else "no";
  # Each word shapes.nix is tried on, and what it says of it as a prefix
  # and as the log's field.
  shaped = pkgs.writeText "gcp-image-shapes-tried" (
    pkgs.lib.concatMapStrings (
      word: "${word}|${said (shapes.isPrefix word)}|${said (shapes.isLandedField word)}\n"
    ) shapes.tried
  );
  # Whether the output refuses the settings as it's evaluated.
  refuses = settings: !(builtins.tryEval (self.lib.gcpImage pkgs settings).drvPath).success;
in
# It makes images for Compute Engine from a NixOS machine's build, and
# builds only on Linux.
onLinux {
  # Its tests run as it builds, against stand-ins for gcloud, git and
  # curl: a URL signed for more than one PUT of the build's md5 is never
  # printed or used, a tarball unlike its build is never sent, each of
  # the three refusals around the one PUT must come as it must, and no
  # image is made from an object other than the build's, of a commit off
  # main's first-parent line, or kept when the object moved under it, and
  # one already made is never replaced or deleted; a make's log names the
  # landed commit by the field it was built with, and a step built
  # without its prefix or that field asks nothing
  # (modules/gcp-image/tests/steps.rs).
  gcp-image-sends-only-its-build = pkgs.callPackage ./package.nix { };

  # clippy finds nothing in gcp-image, its tests included.
  gcp-image-passes-clippy = passesClippy "gcp-image-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );

  # The hashes the image's object is checked by are of its one tarball,
  # and none are written for an image holding none or two
  # (modules/gcp-image/the-image-hashes-are-of-its-one-tarball.sh).
  the-image-hashes-are-of-its-one-tarball =
    pkgs.runCommandLocal "the-image-hashes-are-of-its-one-tarball"
      {
        nativeBuildInputs = [
          pkgs.coreutils
          pkgs.openssl
        ];
      }
      ''
        ${pkgs.lib.getExe pkgs.bash} ${./the-image-hashes-are-of-its-one-tarball.sh} ${./image-hashes.sh}
        touch $out
      '';

  # What core.lib.gcpImagePublished gives of a machine is what gcp-image
  # takes: a name of the prefix and twelve of the image's build's own
  # letters, and one line of that name, the image's build and its hashes'
  # build, as plain words that bring no build with them.
  a-published-gcp-image-is-named-by-its-build =
    holds "a-published-gcp-image-is-named-by-its-build"
      "core.lib.gcpImagePublished names an image ${published.name} and publishes ${published.publish}, not the prefix with twelve letters of the image's build, then that build and its hashes' build as plain words"
      (
        builtins.match "made-gcp-machine-node-[0-9a-z]{12}" published.name != null
        && pkgs.lib.hasInfix (pkgs.lib.removePrefix "made-gcp-machine-node-" published.name) published.image.drvPath
        && builtins.getContext published.publish == { }
        &&
          published.publish
          == builtins.unsafeDiscardStringContext "${published.name} ${published.image.drvPath} ${published.hashes.drvPath}"
      );

  # gcp-image as program.nix builds it knows its prefix and its log's
  # field: a sign of a name under another prefix is refused by name,
  # where the crate's own program, told neither, ends 78 before it reads
  # a word; the output refuses at its build a prefix or a field the
  # program would, and the program and shapes.nix say the same of each
  # word tried (modules/gcp-image/a-built-gcp-image-knows-its-prefix.sh).
  a-built-gcp-image-knows-its-prefix =
    assert pkgs.lib.assertMsg (
      refuses {
        prefix = "Made-";
        landedAs = "landed";
      }
      && refuses {
        prefix = "made-";
        landedAs = "id";
      }
    ) "core.lib.gcpImage built a program on a prefix or a field it would refuse at its first word";
    pkgs.runCommandLocal "a-built-gcp-image-knows-its-prefix"
      {
        nativeBuildInputs = [ pkgs.coreutils ];
      }
      ''
        ${pkgs.lib.getExe pkgs.bash} ${./a-built-gcp-image-knows-its-prefix.sh} \
          ${pkgs.lib.getExe built} ${pkgs.lib.getExe (pkgs.callPackage ./package.nix { })} ${shaped}
        touch $out
      '';
}
