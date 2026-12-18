# Slack as a source the machine's mycelium nodes take readings of, said in
# their table of senses where the machine reads Slack for cells (home.nix's
# senseWorkspace): the shapes a unit of it takes and the fields slack-unreads
# says of one, each a stamp, a count or an id (src/sense.rs). The grammar is
# written once, in senses.json, which this says to the node beneath the
# workspace's word and the reader's own tests hold every unit it takes and
# every field it hands on to (src/sense/tests.rs); a check hands the locked
# mycelium's node the table and a line of each shape, so the three agree or
# a check fails. A machine turns the reading on with the workspace's word
# and a line opening its units.
#
# Saying the source opens nothing. Which units cells may sense is the
# machine's to say (mycelium's `senses`), since each is a reading made with
# the person's own sign-in; what it opens and what is read here are held
# together by the warnings below, said as the machine is built, as is a
# word or an id said where it can take no effect.
#
# Where the machine reads, the harness's sessions are given the workspace's
# word too, as a setting of the harness's (pi's harness-settings.nix): a
# session that reads one thread twice asks the node to tell it when the
# thread moves, by a unit it spells with that word, and the node matches a
# unit byte for byte. Said here from the one option, the word the daemon
# reads by and the word sessions sense by differ only where a machine
# forces another, and nobody types it twice. Where nothing is read none
# is declared.
#
# The word reaches further than the reading in two ways, and in both a
# session asks, is told nothing and lets its watch go in silence, as the
# harness's interceptor is written to where a node takes a sense it never
# reads. The harness's settings are one file an account, so a session in
# a further realm the machine joins has the word too, and asks its own
# realm's node, which the daemon never asks. And a setting taken out of a
# machine's words stays in that file until it is taken out there
# (harness-settings.nix), so a machine that stops reading keeps the word.
{
  config,
  lib,
  options,
  ...
}:
let
  inherit (config.jitsusama.slack) senseTeam senseWorkspace;
  # A unit's shapes after the workspace's word, and a unit's fields.
  said = builtins.fromJSON (builtins.readFile ./senses.json);
  # A home without mycelium's module has no table to say a source in.
  joined = options.jitsusama ? mycelium;
  # One without pi's has no harness to give the word to.
  harnessed = options.jitsusama ? pi && options.jitsusama.pi ? harness;
  realm = config.jitsusama.mycelium.realm or null;
  senses = realm != null && senseWorkspace != null;
  table = config.jitsusama.mycelium.senses;
  opened = lib.optionals joined (table.open ++ table.fenced ++ table.unfenced);
  ofSlack = lib.filter (lib.hasPrefix "slack/") opened;
  # Whether `unit` is the workspace's own or beneath it.
  read =
    unit:
    senseWorkspace != null
    && (unit == "slack/${senseWorkspace}" || lib.hasPrefix "slack/${senseWorkspace}/" unit);
  strays = lib.filter (unit: !read unit) ofSlack;
in
{
  config = lib.mkMerge [
    (lib.optionalAttrs joined {
      jitsusama.mycelium.senses.sources = lib.mkIf senses {
        slack = {
          # A channel by its id, a thread by the stamp of the message that
          # opened it, and what waits on the person signed in, by their id,
          # each beneath the workspace's word, with what the grammar says
          # of itself for a cell that asks what it may sense.
          units = map (shape: [ [ senseWorkspace ] ] ++ shape) said.units;
          inherit (said) fields about means;
        };
      };
    })
    (lib.optionalAttrs harnessed {
      jitsusama.pi.harness.settings = lib.mkIf senses {
        sections.slack-read-interceptor.workspace = senseWorkspace;
      };
    })
    {
      warnings =
        lib.optional (joined && senses && !lib.any read ofSlack) (
          "jitsusama.slack.senseWorkspace is ${senseWorkspace}, and jitsusama.mycelium.senses "
          + "opens no unit of slack/${senseWorkspace}, so no cell can sense Slack and nothing "
          + "is read for one. Open the units cells may sense, as slack/${senseWorkspace}/channels."
        )
        ++ lib.optional (strays != [ ]) (
          "jitsusama.mycelium.senses opens ${lib.concatStringsSep ", " strays}, which nothing on "
          + "this machine reads: Slack is read for cells only beneath slack/WORD, where "
          + "jitsusama.slack.senseWorkspace is WORD and the machine has a realm, so a cell "
          + "sensing one of these is never told anything."
        )
        ++ lib.optional (senseWorkspace != null && realm == null) (
          "jitsusama.slack.senseWorkspace is ${senseWorkspace}, and this machine says no "
          + "jitsusama.mycelium.realm, so there is no node to ask what cells sense of Slack and "
          + "nothing is read for one. Say the realm, or leave the word unsaid."
        )
        ++ lib.optional (senseTeam != null && senseWorkspace == null) (
          "jitsusama.slack.senseTeam is ${senseTeam}, and jitsusama.slack.senseWorkspace is "
          + "unsaid, so the id names a workspace nothing is read from for cells. Say the word "
          + "the workspace's units go by, or leave the id unsaid."
        );
    }
  ];
}
