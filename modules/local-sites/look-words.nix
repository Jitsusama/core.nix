# Holds the launcher's acts on a look to core's own names for them, on
# every machine that imports the local sites: a switch is refused where the
# machine's words rename one, or where its words can't be read to tell. In
# a file of its own since it changes with the launcher's words and with
# nothing else of the sites (home.nix imports it).
{ config, lib, ... }:
let
  # The sites' ask row refuses a choice or act posing as one of the
  # launcher's acts on a look by core's own names for them (kit/ask.ts), so
  # a machine renaming one would let a page offer what For You refuses.
  lookActs = import ./look-acts.nix;
  # Words as the shell's Words.qml reads them: as words.json writes them,
  # by toJSON, which writes a set with an outPath or __toString as that,
  # whether it's a thing or its id. A store path's context, which fromJSON
  # refuses, says nothing of a word, so it goes.
  asRead = words: builtins.fromJSON (builtins.unsafeDiscardStringContext (builtins.toJSON words));
  coreWords = asRead (import ../quickshell/launcher/words.nix).value;
  # The file Words.qml reads, as this machine writes it; none where it has
  # no launcher, whose words are then no one's.
  wordsFile = config.xdg.configFile."quickshell/launcher/words.json" or null;
  # Whether the file is made from its text, as the launcher writes it: a
  # source given in its place wins over the text, which then says words
  # the launcher never reads. Such a source isn't read, since reading it
  # would build it while the machine is evaluated, so it's refused below.
  # Home-manager makes a text's source with writeTextFile, which carries the
  # text; were it not to, every machine with the launcher's words would be
  # refused, not let through, which local-sites-refuses-renamed-look-acts
  # holds.
  fromText =
    wordsFile.text or null != null
    && lib.isAttrs wordsFile.source
    && (wordsFile.source.text or null) == wordsFile.text;
  unreadWords = wordsFile != null && !fromText;
  # The machine's words as the file holds them, even where a machine writes
  # that text itself.
  machineWords =
    if fromText then
      builtins.fromJSON (builtins.unsafeDiscardStringContext wordsFile.text)
    else
      coreWords;
  # A thing's id as Words.qml keys it, made a string: a list of one id is
  # that id; no act's id holds a comma or is empty, or reads as an object,
  # so no other id can be one.
  keyOf =
    id:
    if builtins.isString id then
      id
    else if builtins.isList id && builtins.length id == 1 then
      keyOf (builtins.head id)
    else
      null;
  # A word's name as Words.qml names it: by the last thing of its id, so a
  # rename appended after core's own still counts, null where that thing
  # names none.
  nameIn =
    words: id:
    let
      things = words.things or [ ];
      thing = lib.findFirst (thing: keyOf (thing.id or null) == id) null (
        lib.reverseList (if builtins.isList things then things else [ ])
      );
    in
    if thing == null then id else thing.name or null;
  # A name as the refusal writes it, one that isn't words as JSON writes it.
  shownIn =
    words: id:
    let
      name = nameIn words id;
    in
    if name == null then
      "no name"
    else if builtins.isString name then
      name
    else
      builtins.toJSON name;
  renamedActs = lib.filter (id: nameIn machineWords id != nameIn coreWords id) lookActs;
in
{
  config.assertions = [
    # A machine renaming the launcher's acts on a look (renamedActs above).
    # A words file local-sites can't read, as a source given in its text's
    # place, could rename them unseen (fromText above).
    {
      assertion = !unreadWords;
      message = lib.concatStrings [
        "the launcher's words.json is given as a source, which local-sites can't read "
        "to hold the launcher's acts on a look to core's names: write it as text"
      ];
    }
    {
      assertion = renamedActs == [ ];
      message = lib.concatStrings [
        "the launcher's words.json, as jitsusama.quickshell.launcher.words or the machine "
        "writes it, renames the launcher's acts on a look ("
        (lib.concatMapStringsSep ", " (
          id: "${id} from ${shownIn coreWords id} to ${shownIn machineWords id}"
        ) renamedActs)
        "), which the sites' ask row knows only by core's names, "
        "so a page would offer a choice For You refuses: keep core's names for them"
      ];
    }
  ];
}
