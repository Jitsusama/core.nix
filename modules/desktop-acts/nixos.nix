# The acts a NixOS desktop declares beside those every desktop does
# (system.nix, which this imports): each moves what the session's niri
# holds, which a Mac has no niri to be asked for, and copy-text is among
# them since it copies only once the desktop's shell shows a sign of the
# copy, which a Mac has none to show. A machine declares none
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
  # It asks the shell with the machine's own build of Quickshell, the one
  # its shell is.
  copy = pkgs.callPackage ./copy-text.nix { inherit niri; };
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

  options.jitsusama.desktop-acts.copy-text.bytes = lib.mkOption {
    # The shell signs no copy of more bytes, and one it signs none of is
    # never made.
    type = lib.types.nullOr (lib.types.ints.between 1 65536);
    default = null;
    example = 65536;
    description = ''
      The most bytes of text a session of the realm may ask this
      machine's node to put on the clipboard of the desktop its account
      is signed in at: the `copy-text` act is fed that text as its
      input, and its node hands it the address of the session that
      asks. The copy is made only once the desktop's shell says it
      showed a sign of it, a line naming that session and the bytes it
      copies, and the shell signs none of more than 65536. The next
      paste there is then text the asking session chose, and a paste
      into a terminal runs as whoever pastes, so name a count only on a
      machine whose node holds each ask to sessions its person is at.
      Left null, the machine declares no such act.
    '';
  };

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
      (lib.mkIf (cfg.copy-text.bytes != null) {
        copy-text = {
          as = "account";
          command = [ (lib.getExe copy) ];
          takes.input = cfg.copy-text.bytes;
          # Its one word is its asker's own address, which the node proved
          # and no asker says, so the sign names the session that copies
          # and no other.
          asker = true;
          inherit (cfg) typedWithin;
          says = "puts text on the clipboard of the desktop here, once its sign is shown there";
          # The shell is asked for five seconds at the most, and then niri.
          lasts = 30;
        };
      })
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
