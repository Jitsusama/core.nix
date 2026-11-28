# How a rule's waiting list is read from its folder, `<rule>-waiting/` beside
# the rule, which holds a README.md saying what waits and one file for each
# entry. Each list was one file once, and two changes adding or taking off
# entries next to each other conflicted in it, so the second waited on a
# rebase and a fresh review. An entry's file is named for its key, each "/"
# as "+" and each space as "@", which no path in the repository holds, so two
# changes meet in one file only when they change the same entry.
#
# `list` reads a folder whose files each hold a path in quotes, as the list
# of them; `set` reads one whose files each hold an attribute set of one
# entry, a path's count or a name's points, as one set of them all. Either
# refuses a file named for another entry, or holding another kind, saying
# which, as it does anything in the folder but its note and its entries.
{ lib }:
let
  # The file the entry `key` lives in.
  fileFor = key: lib.replaceStrings [ "/" " " ] [ "+" "@" ] key + ".nix";

  # Each entry of `folder`, as the key `keyOf` finds in what its file holds,
  # or says it can't, and that value.
  entries =
    folder: keyOf:
    lib.mapAttrsToList (
      name: type:
      let
        where = "${baseNameOf folder}/${name}";
        refuse = why: throw "${where} ${why}";
        value = import (folder + "/${name}");
        key = keyOf value refuse;
        named = fileFor key;
      in
      if type != "regular" || !lib.hasSuffix ".nix" name then
        refuse "isn't an entry: a waiting folder holds its README.md and a .nix file for each"
      else if named != name then
        refuse "holds ${key}, so it's named ${named}, where a change adding it again meets it"
      else
        { inherit key value; }
    ) (lib.filterAttrs (name: _: name != "README.md") (builtins.readDir folder));
in
{
  list =
    folder:
    map (entry: entry.value) (
      entries folder (
        value: refuse:
        if builtins.isString value then
          value
        else
          refuse "holds a ${builtins.typeOf value}, where this list's entries are each a path"
      )
    );

  set =
    folder:
    lib.foldl' (all: entry: all // entry.value) { } (
      entries folder (
        value: refuse:
        if builtins.isAttrs value && lib.length (lib.attrNames value) == 1 then
          lib.head (lib.attrNames value)
        else
          refuse "holds a ${builtins.typeOf value}, where this list's entries are each a set of one"
      )
    );
}
