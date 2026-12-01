# What each check proves, read from a folder, check-descriptions/ for core's
# own, which holds a README.md saying why and one file for each check, named
# for it, holding what it proves as a sentence's predicate. They were one
# table once, which nearly every change adding a check edited, so two changes
# describing checks near each other conflicted, and the second waited on a
# rebase and a fresh review; now two changes meet in one file only when they
# describe the same check.
#
# `descriptions` gives each check's sentence, its lines joined however they're
# wrapped. `wrong` says what in the folder isn't a description, anything but
# its note and a .nix file holding a string, for every-check-says-what-it-proves
# to fail on, naming each file: a throw would stop every check, since each
# check's meta.description is read from here. It says so too of the table come
# back beside the folder, as a rebase keeping a change's edit to it would bring
# it: nothing reads it, so that edit would be lost without a sound. It looks
# beside the folder it's given, so the folder has to be a path in the tree, as
# checks.nix gives it, not a copy of the folder alone.
{ lib }:
folder:
let
  files = removeAttrs (builtins.readDir folder) [ "README.md" ];
  isEntry = name: type: type == "regular" && lib.hasSuffix ".nix" name;
  held = lib.mapAttrs' (
    name: _: lib.nameValuePair (lib.removeSuffix ".nix" name) (import (folder + "/${name}"))
  ) (lib.filterAttrs isEntry files);
  strays = lib.attrNames (lib.filterAttrs (name: type: !isEntry name type) files);
  unwritten = lib.attrNames (lib.filterAttrs (_: text: !lib.isString text) held);
  listed = names: lib.concatStringsSep ", " names;
  strayed = "these files in ${baseNameOf folder}/ are no check's description";
  unsaid = "these files in ${baseNameOf folder}/ hold no sentence";
  back =
    "${baseNameOf folder}.nix is back beside ${baseNameOf folder}/, and read by nothing: "
    + "put each sentence it changes in a file of ${baseNameOf folder}/ and delete it";
in
{
  descriptions = lib.mapAttrs (
    _: text: lib.concatStringsSep " " (lib.splitString "\n" (lib.trim text))
  ) (lib.filterAttrs (_: lib.isString) held);
  wrong =
    lib.optional (strays != [ ]) "${strayed}: ${listed strays}"
    ++ lib.optional (unwritten != [ ]) "${unsaid}: ${listed (map (name: "${name}.nix") unwritten)}"
    ++ lib.optional (builtins.pathExists (folder + ".nix")) back;
}
