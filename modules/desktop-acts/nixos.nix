# The acts a machine's node does on the desktop its account is signed in
# at, for a session on any machine of the realm (README.md). A machine
# names what each may take, as the hosts whose pages may be asked for, and
# declares no act it names nothing for. Each does something before the person, so each is
# held to a session they wrote to lately. One with no mycelium has no node
# to do an act, so it declares none whatever it names. It takes core's
# mycelium for the program that asks the machine's nodes where a session's
# window is.
{ mycelium }:
{
  config,
  lib,
  options,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.desktop-acts;
  niri = config.programs.niri.package;
  raise = pkgs.callPackage ./raise-window.nix {
    inherit niri;
    mycelium = mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
  };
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
    open-page.hosts = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ ];
      example = [ "pages.example" ];
      description = ''
        The hosts whose pages a session of the realm may ask this machine's
        node to open, in the browser of the desktop its account is signed
        in at: the `open-page` act takes one https address on one of them.
        The page opens as whoever is signed in to that browser and at an
        address the asking session chose, so name only hosts where opening
        a page does no more than show it. Left empty, the machine declares
        no such act.
      '';
    };
    raise-window.typedWithin = lib.mkOption {
      type = lib.types.nullOr lib.types.ints.positive;
      default = null;
      example = 120;
      description = ''
        How many seconds old the person's own line to a session may be for
        this machine's node to bring that session's own window to the front
        of the desktop its account is signed in at: the `raise-window` act
        takes no word, and its node hands it the address of the session
        that asks. The window takes the keys, so what the person types as
        it comes lands in that session's line: name few seconds, enough
        for a session to answer a line that asked for its window. Where
        `typedWithin` above is fewer, that holds. Left unset, the machine
        declares no such act.
      '';
    };
  };

  # No act here says `reads`, `reaches` or `sees`: each runs the program
  # behind a fence that hides the account's runtime folder, where the
  # session's niri listens, so nothing would happen. niri answers at once
  # or not at all, so none lasts long: what it starts is nothing the act
  # waits on.
  config = lib.optionalAttrs (options ? jitsusama.mycelium.acts) {
    jitsusama.mycelium.acts = lib.mkMerge [
      (lib.mkIf (cfg.open-page.hosts != [ ]) {
        open-page = {
          as = "account";
          command = [ (lib.getExe (pkgs.callPackage ./open-page.nix { inherit niri; })) ];
          takes.https = cfg.open-page.hosts;
          inherit (cfg) typedWithin;
          says = "opens a page in the browser of the desktop here";
          lasts = 30;
        };
      })
      (lib.mkIf (cfg.raise-window.typedWithin != null) {
        raise-window = {
          as = "account";
          command = [ (lib.getExe raise) ];
          # Its one word is its asker's own address, which the node proved
          # and no asker says, so a session raises no window but its own.
          asker = true;
          typedWithin = lib.min cfg.typedWithin cfg.raise-window.typedWithin;
          # The seconds stand between any two raises here, whoever asks, so
          # they only keep one session from taking the keys over and over.
          apart = 5;
          says = "brings the asking session's own window to the front of the desktop here";
          # It asks each of the machine's nodes, five seconds at the most
          # for each, and then niri.
          lasts = 30;
        };
      })
    ];
  };
}
