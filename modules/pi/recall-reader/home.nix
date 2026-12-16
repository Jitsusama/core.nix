# What pi tells mycelium of its reader, where mycelium's module is
# loaded: the command the home realm's node runs to answer a search of
# what this machine's sessions wrote
# (../../mycelium/node-readers/recalls.nix), so the person's portal
# finds a word in a cell it can't read from its own machine's logs. It
# is the harness's own reader from the store (package.nix), so the
# switch warns of nothing. Only on Linux, only on a machine in a
# realm, and only where the node is built from the
# mycelium core's own lock names (mycelium's `takesAReaderByDefault`):
# a Mac's node is told none until its own line says so, a machine in no
# realm runs no node to tell, and a node a machine's repository put in
# the lock's place may not know the flag, so that machine says its own.
#
# A machine that says its own says `jitsusama.pi.recallReader`, the
# reader by a link the system lays where it lays one: a node named
# apart from core (mycelium's `nodeFrom`) is one the machine means to
# hold still while core moves, and the reader's store path moves with
# every change to the harness.
#
# The same copy's reader of one session's entries (scripts/pi-record.ts)
# is offered the same way, `jitsusama.pi.recordReader`, for a machine
# to hand its node as `jitsusama.mycelium.entriesWith`. pi tells no
# node that one by default: a node told it says what a session wrote to
# whoever its judging answers, so a machine says so itself.
{
  config,
  lib,
  options,
  pkgs,
  ...
}:
let
  reader = pkgs.callPackage ./package.nix { };
  inherit (config.jitsusama) mycelium;
  tells =
    pkgs.stdenv.hostPlatform.isLinux && mycelium.realm != null && mycelium.takesAReaderByDefault;
  # Where the system lays what this home puts under share/mycelium, a
  # way only root writes (mycelium's `laidAt`), or null where it lays
  # none or mycelium's module isn't loaded.
  laidAt = if options ? jitsusama.mycelium.laidAt then mycelium.laidAt else null;
  # Where the reader's link lies under it.
  under = "readers/recalls";
  # Where the link to the reader of a session's entries lies under it.
  entriesUnder = "readers/entries";
in
{
  options.jitsusama.pi.recallReader = lib.mkOption {
    type = lib.types.listOf lib.types.str;
    default = if laidAt == null then reader.words else [ "${laidAt}/${under}" ];
    defaultText = lib.literalExpression ''
      [ "/etc/profiles/per-user/\''${config.home.username}/share/mycelium/readers/recalls" ]
      where the system links the account's packages and that folder of them, else the
      reader's own words, each path its store path
    '';
    readOnly = true;
    description = ''
      The words that run pi's reader of what this machine's sessions
      wrote, for a machine to hand its node itself
      (`jitsusama.mycelium.recallsWith`): one word, the link the system
      lays to the reader among the account's packages, where it lays
      them, every folder and link on its way root's alone. The node
      runs whichever reader the last switch laid there, so the reader
      moves with the harness and no word of the node does: a Mac's
      node, which a switch starts again when a word of it moves, isn't
      started again by a change to the harness, and a node held at a
      build of its own stays as it is while core moves. Where no system
      lays the link they are the reader's own words, each path its
      store path, which move with every change to the harness.
    '';
  };

  options.jitsusama.pi.recordReader = lib.mkOption {
    type = lib.types.listOf lib.types.str;
    default = if laidAt == null then reader.entriesWords else [ "${laidAt}/${entriesUnder}" ];
    defaultText = lib.literalExpression ''
      [ "/etc/profiles/per-user/\''${config.home.username}/share/mycelium/readers/entries" ]
      where the system links the account's packages and that folder of them, else the
      reader's own words, each path its store path
    '';
    readOnly = true;
    description = ''
      The words that run pi's reader of the entries of one session's
      log on this machine, for a machine to hand its node itself
      (`jitsusama.mycelium.entriesWith`): one word, the link the system
      lays to that reader among the account's packages, where it lays
      them, as `jitsusama.pi.recallReader` is and for its reasons: the
      reader moves with the harness and no word of the node does.
      Where no system lays the link they are the reader's own words,
      each path its store path. pi hands no node this reader by itself.
    '';
  };

  config = lib.mkMerge [
    # The link, laid wherever the system lays it, so the machine that
    # names it finds it and one that doesn't pays a link.
    (lib.mkIf (laidAt != null) {
      home.packages = [
        (pkgs.linkFarm "pi-recall-reader-laid" [
          {
            name = "share/mycelium/${under}";
            path = reader.command;
          }
          {
            name = "share/mycelium/${entriesUnder}";
            path = reader.entriesCommand;
          }
        ])
      ];
    })
    (lib.optionalAttrs (options ? jitsusama.mycelium.recallsWith) {
      # A machine's own word wins over pi's, null included, which leaves
      # its node with no reader.
      jitsusama.mycelium.recallsWith = lib.mkIf tells (lib.mkDefault reader.words);
    })
  ];
}
