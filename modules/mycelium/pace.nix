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
  # leaves the uid to be picked, rhythm's minutes and the calls still say
  # Joel is there, the minutes a minute later than the mark would.
  uid = if isLinux then osConfig.users.users.${config.home.username}.uid or null else null;
  # A Mac keeps no mark and runs no rhythm, so only a call would say Joel
  # is there and he'd count as away while he works: it shares at the rate
  # for while he's there whenever it paces, and names no minutes.
  away = if isLinux then cfg.awayBytesPerMinute else cfg.bytesPerMinute;
  # Written by the evaluation rather than built, as it names no store
  # path, so a Mac's settings are read on any machine.
  settings = builtins.toFile "mycelium-pace-shares.json" (
    builtins.toJSON (
      {
        inherit (cfg) bytesPerMinute afterSeconds;
        call = [ callIsOn ];
      }
      // lib.optionalAttrs (away != null) {
        awayBytesPerMinute = away;
      }
      // lib.optionalAttrs isLinux {
        seen = "${config.xdg.stateHome}/rhythm/seen";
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
      default = 20000000;
      description = ''
        The most one node sends of the files it shares, over all its
        links, in a minute while Joel is at the machine or in a call, so
        a share leaves the home line to him. One node's 20 MB is about a
        quarter of the line's upload, and each realm's node paces apart,
        so a machine with a node in two realms may send twice this
        between them. It was 6 MB, the pace of a session backup's copy,
        which was too little once a node shared it between 36 links: on
        4 December 2026, over ten minutes, a file asked of it went two
        minutes unanswered 304 times. Null never paces a share. Nothing
        holds this under `awayBytesPerMinute`: a Linux node given more
        here shares faster while Joel is there than while he's away. A
        Linux node reads its pace as it starts and a switch leaves it
        running, so a new pace takes a restart of each realm's node; a
        Mac's start again as it is switched.
      '';
    };
    awayBytesPerMinute = lib.mkOption {
      type = lib.types.nullOr lib.types.ints.positive;
      default = 40000000;
      description = ''
        The most one node sends in a minute while Joel is away, so its
        shares still leave some of the line to others at home; null
        sends them as fast as the line takes them then. Each realm's
        node paces apart here too, so a machine with a node in two
        realms may send twice this, which at the defaults is about the
        whole of the line's upload. A Mac, which can't tell he's away,
        shares at the rate for while he's there instead.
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
