# The acts a machine's node does on the desktop its account is signed in
# at, for a session on any machine of the realm (README.md), on NixOS and
# on a Mac alike: what a machine names and what its node is told are the
# same on both, and only the program that reaches the desktop differs. A machine
# names what each may take, as the hosts whose pages may be asked for, the
# shapes their paths may take and the most bytes of text its clipboard may
# be handed, and declares no act it names nothing
# for. Each does something before the person, so each is
# held to a session they wrote to lately. One with no mycelium has no node
# to do an act, so it declares none whatever it names.
{
  config,
  lib,
  options,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.desktop-acts;
  # A NixOS desktop is asked through the niri its session started. A Mac's
  # node is its account's own agent, started in the account's desktop
  # session, so its programs start macOS' own tools themselves.
  onMac = pkgs.stdenv.hostPlatform.isDarwin;
  niri = config.programs.niri.package;
  copy =
    if onMac then
      pkgs.callPackage ./copy-text-mac.nix { }
    else
      pkgs.callPackage ./copy-text.nix { inherit niri; };
  open =
    if onMac then
      pkgs.callPackage ./open-page-mac.nix { }
    else
      pkgs.callPackage ./open-page.nix { inherit niri; };
in
{
  options.jitsusama.desktop-acts = {
    typedWithin = lib.mkOption {
      type = lib.types.ints.positive;
      default = 1800;
      example = 600;
      description = ''
        How many seconds old the person's own line to the asking session
        may be for any act here: each does something on the desktop they
        sit at, so the machine's node runs one only for a session it saw
        them write to no longer ago, and refuses every other. Half an
        hour covers a session still working on what they last asked of
        it.
      '';
    };
    open-page.https = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ ];
      example = [ "pages.example" ];
      description = ''
        The hosts whose pages a session of the realm may ask this machine's
        node to open, in the browser of the desktop its account is signed
        in at: the `open-page` act takes one https address on one of them.
        The page opens as whoever is signed in to that browser and at an
        address the asking session chose, so name only hosts where opening
        a page does no more than show it, or name the paths that only
        show beside them. Left empty, the machine declares no such act.
      '';
    };
    open-page.paths = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ ];
      example = [ "/notes/[0-9]+" ];
      description = ''
        The shapes the path of a page asked for may take, each an extended
        regular expression held against the whole path. Naming any,
        `open-page` opens only an address whose path is of one, with no
        query, no escape and no part that is dots: on many hosts another
        path or a query makes of a page a download or an act, and a deny
        list would leave open every shape nobody listed. Left empty, any
        page on the hosts named opens.
      '';
    };
    copy-text.bytes = lib.mkOption {
      type = lib.types.nullOr lib.types.ints.positive;
      default = null;
      example = 65536;
      description = ''
        The most bytes of text a session of the realm may ask this
        machine's node to put on the clipboard of the desktop its account
        is signed in at: the `copy-text` act is fed that text as its
        input. The next paste there is then text the asking session
        chose, and a paste into a terminal runs as whoever pastes, so
        name a count only on a machine whose node holds each ask to
        sessions its person is at. Left null, the machine declares no
        such act.
      '';
    };
  };

  # No act here says `reads`, `reaches`, `sees`, `writes` or `told`: each runs the program
  # behind a fence that hides the account's runtime folder, where the
  # session's niri listens, so nothing would happen, and a Mac has no such
  # fence. The desktop answers at once or not at all, so none lasts long:
  # what it starts is nothing the act waits on.
  config = lib.optionalAttrs (options ? jitsusama.mycelium.acts) {
    jitsusama.mycelium.acts = lib.mkMerge [
      (lib.mkIf (cfg.open-page.https != [ ]) {
        open-page = {
          as = "account";
          command = [
            (lib.getExe open)
          ]
          ++ lib.concatMap (shape: [
            "--path"
            shape
          ]) cfg.open-page.paths;
          takes.https = cfg.open-page.https;
          inherit (cfg) typedWithin;
          says = "opens a page in the browser of the desktop here";
          lasts = 30;
        };
      })
      (lib.mkIf (cfg.copy-text.bytes != null) {
        copy-text = {
          as = "account";
          command = [ (lib.getExe copy) ];
          takes.input = cfg.copy-text.bytes;
          inherit (cfg) typedWithin;
          says = "puts text on the clipboard of the desktop here";
          lasts = 30;
        };
      })
    ];
  };
}
