# Slack as a source the machine's mycelium nodes take readings of, said in
# their table of senses where the machine reads Slack for cells (home.nix's
# senseWorkspace): the shapes a unit of it takes and the fields slack-unreads
# says of one, each a stamp, a count or an id (src/sense.rs). So the grammar
# is written once, beside the reader that keeps to it, and a machine turns
# the reading on with the workspace's word and a line opening its units.
#
# Saying the source opens nothing. Which units cells may sense is the
# machine's to say (mycelium's `senses`), since each is a reading made with
# the person's own sign-in; what it opens and what is read here are held
# together by the two warnings below, said as the machine is built.
{
  config,
  lib,
  options,
  ...
}:
let
  inherit (config.jitsusama.slack) senseWorkspace;
  # A home without mycelium's module has no table to say a source in.
  joined = options.jitsusama ? mycelium;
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
          # opened it, and what waits on the person signed in, by their id.
          units = [
            [
              [ senseWorkspace ]
              [ "channels" ]
              "id"
            ]
            [
              [ senseWorkspace ]
              [ "channels" ]
              "id"
              "stamp"
            ]
            [
              [ senseWorkspace ]
              [ "mentions" ]
              "id"
            ]
          ];
          fields = {
            latest = "stamp";
            replies = "count";
            waiting = "count";
            where = "id";
          };
        };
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
        );
    }
  ];
}
