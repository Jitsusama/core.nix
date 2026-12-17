# What commands-agree.py reads of a repository's tree, as a source of that
# alone, so the check over it is built again only by a change to a file it
# reads: each Cargo.toml, the Rust under a folder named src, and, outside
# the tests and checks, each Nix file and each script, the scripts being
# what a wrapper's text reads by its path. A wrapper that reads any other
# file fails the check by the file's name, until it's let through here.
{ lib }:
root:
let
  under = "${toString root}/";
  reads =
    path: type:
    let
      parts = lib.splitString "/" (lib.removePrefix under path);
      name = lib.last parts;
      aside = lib.any (part: part == "tests" || part == "checks") parts;
    in
    type == "directory"
    || name == "Cargo.toml"
    || lib.hasSuffix ".rs" name && lib.elem "src" parts
    ||
      !aside && (lib.hasSuffix ".sh" name || lib.hasSuffix ".nix" name && !lib.hasPrefix "checks" name);
in
# Made a file set on the way, which keeps no folder that holds none of
# them, so a new folder of anything else moves nothing either.
lib.fileset.toSource {
  inherit root;
  fileset = lib.fileset.fromSource (
    lib.cleanSourceWith {
      src = root;
      filter = reads;
    }
  );
}
