# The acts a NixOS desktop declares beside those every desktop does
# (system.nix, which this imports): each moves what the session's niri
# holds, which a Mac has no niri to be asked for. A machine declares none
# it names nothing for, and none with no mycelium. It takes core's
# mycelium for the program that asks the machine's nodes where a session's
# window is. What a session sent is shown as one of three kinds, each an
# act of its own, since an act's words are its machine's and whoever asks
# names none. A file is opened only under the folders the machine names,
# which its node holds the asker's path to and the act's words hand the
# program.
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
  open = pkgs.callPackage ./open-file.nix { inherit niri; };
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

  options.jitsusama.desktop-acts.open-file.roots = lib.mkOption {
    type = lib.types.listOf lib.types.str;
    default = [ ];
    example = [ "/home/someone/notes" ];
    description = ''
      The folders a session of the realm may ask this machine's node to
      open a file under, in a window of the desktop its account is signed
      in at, to be read: the `open-file` act takes one word, a path from
      the root under one of them. Its node holds the word to these
      folders by its letters, and the program then follows every link
      and opens only a plain file that still ends under one, each
      followed the same way. The window runs nothing of the file and
      changes nothing, and takes the keys as it opens. Whoever asks is
      shown nothing of the file, and learns whether one the account can
      read stands at a path under these folders, so name only folders
      where that may be known. Each is a path from the root with no
      space, quote or backslash in it. Left empty, the machine declares
      no such act.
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
      (lib.mkIf (cfg.open-file.roots != [ ]) {
        open-file = {
          as = "account";
          command = [
            (lib.getExe open)
          ]
          ++ lib.concatMap (root: [
            "--under"
            root
          ]) cfg.open-file.roots;
          # The node holds the asker's word to these folders by its
          # letters alone. The program is told them too, since only it
          # follows a link, and it opens nothing a link leads out to.
          takes.path = cfg.open-file.roots;
          inherit (cfg) typedWithin;
          # Each run opens one more window, which takes the keys, and
          # nothing else counts the windows a session opens: the seconds
          # stand between any two here, whoever asks. A machine whose
          # person wants them rarer says more of the act itself.
          apart = lib.mkDefault 5;
          says = "opens a file under folders this machine names, to be read, on the desktop here";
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
