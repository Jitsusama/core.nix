# What's wrong with the net's quarantine list kept as a file for each test,
# `<test>.json` in tools/merge-net/quarantine/, as the net, changed-checks,
# nix-offload and run-subtests refuse it (src/quarantine.rs): a file named
# for no test, one holding no entry, which a test taken off leaves as no
# file, or one holding another test's entry, which would hide it from a
# reader that reads only its test's file. Every reader refuses the whole
# list over one such file, so the-quarantine-holds-one-test-a-file refuses
# it before it merges. A file that isn't JSON stops the evaluation itself,
# which fails the check as surely. The folder's README.md is its note.
{ lib }:
rec {
  # What's wrong with the file `name`, holding `entries` as JSON reads them.
  file =
    name: entries:
    let
      test = lib.removeSuffix ".json" name;
      named = lib.hasSuffix ".json" name && test != "" && !lib.hasPrefix "." test;
      testOf = entry: if builtins.isAttrs entry then entry.test or null else null;
    in
    if !named then
      [ "${name} isn't named for a test, <test>.json" ]
    else if !builtins.isList entries || entries == [ ] then
      [ "${name} holds no entry: a test taken off has no file" ]
    else
      map (entry: "${name} holds an entry for ${builtins.toJSON (testOf entry)}, not ${test}") (
        lib.filter (entry: testOf entry != test) entries
      );

  # What's wrong with each file of `folder`, none where there's no folder.
  folder =
    path:
    let
      names = lib.attrNames (lib.removeAttrs (builtins.readDir path) [ "README.md" ]);
      # A misnamed file is said by its name alone, never read as JSON.
      read = name: if lib.hasSuffix ".json" name then lib.importJSON (path + "/${name}") else null;
    in
    if builtins.pathExists path then lib.concatMap (name: file name (read name)) names else [ ];
}
