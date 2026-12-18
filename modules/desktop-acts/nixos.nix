# The acts a NixOS desktop declares beside those every desktop does
# (system.nix, which this imports): each moves what the session's niri
# holds, which a Mac has no niri to be asked for. A machine declares none
# it names nothing for, and none with no mycelium. It takes core's
# mycelium for the program that asks the machine's nodes where a session's
# window is. What a session sent is shown as one of three kinds, each an
# act of its own, since an act's words are its machine's and whoever asks
# names none.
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
  sent = pkgs.callPackage ./open-sent.nix { inherit niri; };
  # Each kind open-sent shows, by how its act says it.
  kinds = {
    text = "text";
    diff = "a diff";
    markdown = "markdown";
  };
  raise = pkgs.callPackage ./raise-window.nix {
    inherit niri;
    mycelium = mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
  };
in
{
  imports = [ ./system.nix ];

  options.jitsusama.desktop-acts.open-sent.bytes = lib.mkOption {
    type = lib.types.nullOr lib.types.ints.positive;
    default = null;
    example = 262144;
    description = ''
      The most bytes a session of the realm may ask this machine's node
      to show in a window of the desktop its account is signed in at, to
      be read: the `open-sent-text`, `open-sent-diff` and
      `open-sent-markdown` acts are each fed those bytes as input and
      show them as that kind. The window runs nothing of what it shows
      and keeps no file of it, and takes the keys as it opens. Left
      null, the machine declares no such act.
    '';
  };

  options.jitsusama.desktop-acts.raise-window.typedWithin = lib.mkOption {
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
      `typedWithin` is fewer, that holds. Left unset, the machine
      declares no such act.
    '';
  };

  config = lib.optionalAttrs (options ? jitsusama.mycelium.acts) {
    jitsusama.mycelium.acts = lib.mkMerge [
      (lib.mkIf (cfg.open-sent.bytes != null) (
        lib.mapAttrs' (
          kind: said:
          lib.nameValuePair "open-sent-${kind}" {
            as = "account";
            command = [
              (lib.getExe sent)
              kind
            ];
            takes.input = cfg.open-sent.bytes;
            inherit (cfg) typedWithin;
            says = "shows ${said} a session sent, to be read, on the desktop here";
            lasts = 30;
          }
        ) kinds
      ))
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
          # A machine whose person wants them rarer says more of the act
          # itself.
          apart = lib.mkDefault 5;
          says = "brings the asking session's own window to the front of the desktop here";
          # It asks each of the machine's nodes, five seconds at the most
          # for each, and then niri.
          lasts = 30;
        };
      })
    ];
  };
}
