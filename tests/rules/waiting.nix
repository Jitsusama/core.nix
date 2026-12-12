# How a rule's waiting list is read from its folder, `<rule>-waiting/` beside
# the rule, which holds a README.md saying what waits and one file for each
# entry. Each list was one file once, and two changes adding or taking off
# entries next to each other conflicted in it, so the second waited on a
# rebase and a fresh review. An entry's file is named for its key, each "/"
# as "+" and each space as "@", so two changes meet in one file only when
# they change the same entry; a key holding a "+" or an "@" is refused, since
# its file's name would be another key's too.
#
# `list` reads a folder whose files each hold a path in quotes, as the list
# of them. `counts` reads one whose files each hold a set of one path and how
# many times it waits, above 0, and `points` one whose files each hold a set
# of one name and the points it waits on, each as one set of them all.
# `dated` reads one whose files each hold a set of one path and its row: how
# many `lines` of it wait, above 0, the `head` that lowers them, on one
# line and with no tab, and the day they're gone `by`, as YYYY-MM-DD, and
# nothing more; whether that day is one of the calendar and whether it has
# passed are its rule's to say. Each
# refuses a file named for another entry, or holding another kind, saying
# which, as it does anything in the folder but its note and its entries, and
# the list's old file come back beside the folder, as a rebase keeping a
# change's edit to it would bring it: nothing reads it, so that edit would be
# lost without a sound; it looks beside the folder it's given, so the folder
# has to be a path in the tree, as checks.nix gives each. A refusal is a
# throw, which changed-checks reads as that one check broken.
{ lib }:
let
  # The file the entry `key` lives in.
  fileFor = key: lib.replaceStrings [ "/" " " ] [ "+" "@" ] key + ".nix";

  # Each entry of `folder`, as the key `keyOf` finds in what its file holds,
  # or says it can't, and that value.
  entries =
    folder: keyOf:
    if builtins.pathExists (folder + ".nix") then
      throw (
        "${baseNameOf folder}.nix is back beside ${baseNameOf folder}/, and read by nothing: "
        + "put each entry it changes in a file of ${baseNameOf folder}/ and delete it"
      )
    else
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
        else if lib.hasInfix "+" key || lib.hasInfix "@" key then
          refuse "holds ${key}, whose + or @ a file's name can't tell from a / or a space"
        else if named != name then
          refuse "holds ${key}, so it's named ${named}, where a change adding it again meets it"
        else
          { inherit key value; }
      ) (lib.filterAttrs (name: _: name != "README.md") (builtins.readDir folder));

  # A folder whose files each hold a set of one entry, whose value `fits`
  # says is the `kind` its list holds, as one set of them all.
  ofOne =
    kind: fits: folder:
    lib.foldl' (all: entry: all // entry.value) { } (
      entries folder (
        value: refuse:
        let
          key = lib.head (lib.attrNames value);
        in
        if !builtins.isAttrs value || lib.length (lib.attrNames value) != 1 then
          refuse "holds a ${builtins.typeOf value}, where this list's entries are each a set of one"
        else if !fits value.${key} then
          refuse "holds ${key} = ${builtins.toJSON value.${key}}, where it waits on ${kind}"
        else
          key
      )
    );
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

  counts = ofOne "a count above 0" (count: builtins.isInt count && count > 0);

  points = ofOne "a list of points" (
    points: builtins.isList points && points != [ ] && lib.all builtins.isString points
  );

  dated = ofOne "lines above 0, the head that lowers them and the day they're gone by" (
    row:
    builtins.isAttrs row
    &&
      lib.attrNames row == [
        "by"
        "head"
        "lines"
      ]
    && builtins.isInt row.lines
    && row.lines > 0
    && builtins.isString row.head
    && builtins.match "[^\t\n]+" row.head != null
    && builtins.isString row.by
    && builtins.match "[0-9]{4}-[0-9]{2}-[0-9]{2}" row.by != null
  );
}
