# Dictation: a chord (niri's binds.nix) runs `dictation hold`, which
# starts listening and, pressed again, types what was said into the focused
# window; held, it types when let go, which the system's dictation-chord
# (nixos.nix) hears. The service starts from its socket, and holds Whisper's
# models in app.slice beside the apps from the first press; it lets them go
# after ten minutes unused. Quickshell watches the same socket
# (Dictation.qml), and while it listens or types a surface of its own at the
# bottom centre says so (Speaking.qml), so what's heard is never heard unseen.
#
# Whisper runs whole on the NPU through GenAI's static pipeline
# (service/src/genai.rs), whose plugin finds Level Zero only on the library path,
# and whose tokenizer is a library GenAI looks for beside its own unless
# it's named; on a machine with no NPU the encoder runs on the CPU and the
# decoder after it, several times slower. What's compiled is kept in the
# cache, so the NPU's compile, about 85 s under load, is paid once, and
# later loads take about a second.
#
# Whisper writes a name it doesn't know as a word it does, Sarnia as
# "Sanita", so the words Joel uses that it gets wrong are declared, and it
# reads them before each transcription as what came before (service/src/words.rs).
#
# Where the account names a device for it, a small model there tidies each
# take that lands as prose before it's typed: punctuation, capitals, filler
# words and false starts, never a word of its own (tidy-model.nix, and
# service/src/tidy.rs on what it may change). A take waits 2 s at most for it, and
# a terminal's never does. Elsewhere nothing is tidied and the model isn't
# fetched. It reads the take and nothing else, and what it compiles is
# kept in a cache of its own.
#
# Where there's an NPU the service loads its models once as it starts,
# 1.3 GiB, and a switch restarts it whenever the store path its unit names
# moves. So it names a package built from its own crate alone
# (service/package.nix), which a change to call-transcripts, screen-text,
# meaning or noise-cancelled leaves as built: such a switch leaves it
# running, and nothing is loaded.
{ quickshell }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  dictation = pkgs.callPackage ./service/package.nix { };
  model = pkgs.callPackage ./model.nix { };
  inherit (config.jitsusama.dictation) words tidyDevice;
  wordsFile = pkgs.writeText "dictation-words" (lib.concatLines words);
in
{
  imports = [ quickshell ];

  options.jitsusama.dictation.words = lib.mkOption {
    type = lib.types.listOf lib.types.str;
    default = [ ];
    example = [
      "NixOS"
      "Quickshell"
    ];
    description = ''
      Words and names Whisper should write as they're given here, one
      word or phrase each. Whisper reads them before each transcription,
      as text it already heard, and leans toward their spelling.
    '';
  };

  options.jitsusama.dictation.tidyDevice = lib.mkOption {
    type = lib.types.nullOr lib.types.str;
    default = null;
    example = "GPU";
    description = ''
      The OpenVINO device a small model tidies each take on before it's
      typed, taking out filler words and false starts and punctuating
      what's left, within 2 s or not at all; or null, which types each
      take as heard.
    '';
  };

  config = {
    home.packages = [ dictation ];

    xdg.configFile."quickshell/Dictation.qml".source = ./Dictation.qml;
    # A row in the launcher's Desktop, so dictation is found where Joel
    # looks rather than only by its key; after the desktop's own actions.
    xdg.configFile."quickshell/Dictated.js".source = ./Dictated.js;
    jitsusama.quickshell.launcher.providers.dictation = {
      order = 46;
      source = ./Dictated.qml;
    };
    # Its own surface rather than a glyph in the margin, since it's for the
    # moment it's used and says more than a glyph can: the time, a wave.
    jitsusama.quickshell.surfaces.Speaking = ./Speaking.qml;
    xdg.configFile."quickshell/surfaces/Speaking.js".source = ./Speaking.js;

    systemd.user.sockets.dictation = {
      Unit.Description = "Dictation's socket, which a chord and the shell reach it by";
      Socket.ListenStream = "%t/dictation.sock";
      Install.WantedBy = [ "sockets.target" ];
    };

    systemd.user.services.dictation = {
      Unit = {
        Description = "Dictation, Whisper on the NPU";
        # Stopped before a switch reloads the units, the shell's watch
        # starts it again through the socket at once, from the old unit,
        # and the switch's start then finds it running; restarted after the
        # reload, it comes back as the new one. A switch restarts it only
        # where this unit changed, which is where what it runs did.
        X-SwitchMethod = "restart";
      };
      Service = {
        ExecStart = "${lib.getExe dictation} serve ${model}";
        # Everything it reaches, niri, PipeWire, wtype's compositor and
        # notices' D-Bus, is a Unix socket, and netlink is how devices are
        # found, so no IP socket can be opened: nothing said leaves the
        # machine, whatever a model does. A user manager can't attach the
        # BPF that IPAddressDeny and DevicePolicy need and ignores both,
        # so neither is set; the address families already deny every IP
        # socket.
        RestrictAddressFamilies = [
          "AF_UNIX"
          "AF_NETLINK"
        ];
        NoNewPrivileges = true;
        CacheDirectory = [
          "dictation"
          "dictation-tidy"
        ];
        Environment = [
          "DICTATION_CACHE=%C/dictation"
          "LD_LIBRARY_PATH=${lib.makeLibraryPath [ pkgs.level-zero ]}"
          "OPENVINO_TOKENIZERS_PATH_GENAI=${dictation.openvino-tokenizers}/lib/libopenvino_tokenizers.so"
          "OV_NPU_LOG_LEVEL=LOG_ERROR"
          "PATH=${
            lib.makeBinPath [
              pkgs.libnotify
              pkgs.pipewire
              pkgs.wireplumber
              pkgs.wtype
            ]
          }"
        ]
        ++ lib.optional (words != [ ]) "DICTATION_WORDS=${wordsFile}"
        ++ lib.optionals (tidyDevice != null) [
          "DICTATION_TIDY=${pkgs.callPackage ./tidy-model.nix { }}"
          "DICTATION_TIDY_DEVICE=${tidyDevice}"
          "DICTATION_TIDY_CACHE=%C/dictation-tidy"
        ];
      };
    };
  };
}
