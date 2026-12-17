# What an image's prefix and its log's landed field must each be, said
# once for the three builds that take them: gcp-image as a repository
# built on core runs it (program.nix), the image's name (image.nix) and
# the provider that reads the log (gcp-provider's package.nix). The
# program holds both again as it starts (src/lib.rs's image_prefix and
# landed_field), and a check gives each word here to it, so the two
# can't come to differ unseen.
rec {
  # The fields a line of make's log has of its own, which the landed
  # commit's can't be named as.
  logFields = [
    "at"
    "image"
    "sha256"
    "md5"
    "generation"
    "id"
    "refused"
  ];
  # Whether `text` can open an image's name: small letters, digits and
  # hyphens, a letter first and a hyphen last, leaving the twelve of the
  # build's hash room in Compute Engine's 63.
  isPrefix = text: builtins.isString text && builtins.match "[a-z][a-z0-9-]{0,49}-" text != null;
  # Whether a line of the log can carry `text` as a field beside its own.
  isLandedField =
    text:
    builtins.isString text
    && builtins.match "[a-z][a-z0-9_-]{0,31}" text != null
    && !builtins.elem text logFields;
  # What each is refused in.
  notAPrefix =
    text:
    "${builtins.toJSON text} can't open an image's name: small letters, digits and hyphens, a letter first and a hyphen last, 51 at most";
  notALandedField =
    text:
    "${builtins.toJSON text} can't be the field a log's line names its landed commit by: small letters, digits, hyphens and underscores, a letter first, 32 at most, and none of ${toString logFields}";
  # Words either shape might be given, for the check that holds this
  # file and the program to one answer on each.
  tried = [
    "made-gcp-machine-node-"
    "a-"
    "landed"
    "landed-from"
    "landed_from"
    ""
    "a"
    "-"
    "Made-"
    "made"
    "9th"
    "9th-"
    "id"
    "image"
    "at"
    "md5"
    "sha256"
    "generation"
    "refused"
    "landed from"
    "made.node-"
    "a-prefix-of-fifty-one-letters-which-is-the-longest-"
    "a-prefix-of-fifty-two-letters-which-is-one-too-long-"
    "a_field_of_thirty_two_letters_123"
    "a_field_of_thirty_two_letters_12"
  ];
}
