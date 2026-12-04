# How fast a node sends the files it shares, and the arguments that tell
# it. Every realm's node is told, since a share to a room goes through the
# work realm's node as one to a machine goes through the home realm's, and
# both go up the one home line. Each node paces itself apart, so two
# realms sharing at once may send twice the rate between them.
{
  config,
  lib,
  osConfig,
  isLinux,
  callIsOn,
}:
let
  cfg = config.jitsusama.mycelium.paceShares;
  # swayidle-away's mark is in the account's runtime folder, which a file
  # in the store can name only by the account's uid. Where the system
  # leaves the uid to be picked, or on a Mac, which keeps no mark, rhythm's
  # minutes and the calls still say Joel is there, the minutes a minute
  # later than the mark would.
  uid = if isLinux then osConfig.users.users.${config.home.username}.uid or null else null;
  # Written by the evaluation rather than built, as it names no store
  # path, so a Mac's settings are read on any machine.
  settings = builtins.toFile "mycelium-pace-shares.json" (
    builtins.toJSON (
      {
        inherit (cfg) bytesPerMinute afterSeconds;
        seen = "${config.xdg.stateHome}/rhythm/seen";
        call = [ callIsOn ];
      }
      // lib.optionalAttrs (cfg.awayBytesPerMinute != null) {
        inherit (cfg) awayBytesPerMinute;
      }
      // lib.optionalAttrs (uid != null) {
        mark = "/run/user/${toString uid}/someone-at-the-machine";
      }
    )
  );
in
{
  options.paceShares = {
    bytesPerMinute = lib.mkOption {
      type = lib.types.nullOr lib.types.ints.positive;
      default = 6000000;
      description = ''
        The most a node sends of the files it shares, over all its links,
        in a minute while Joel is at the machine or in a call, so a share
        leaves the home line to him: about a tenth of its upload, as a
        session backup's copy is paced. Null never paces a share.
      '';
    };
    awayBytesPerMinute = lib.mkOption {
      type = lib.types.nullOr lib.types.ints.positive;
      default = 40000000;
      description = ''
        The most a node sends in a minute while Joel is away, so a share
        still never fills the line others at home use; null sends it as
        fast as the line takes it then.
      '';
    };
    afterSeconds = lib.mkOption {
      type = lib.types.ints.positive;
      default = 600;
      description = ''
        How long after rhythm last saw Joel at the machine he still counts
        as there.
      '';
    };
  };

  args = lib.optionals (cfg.bytesPerMinute != null) [
    "--pace-shares"
    "${settings}"
  ];
}
