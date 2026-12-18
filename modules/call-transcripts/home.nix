# Call transcripts: every call Joel has is written down as it goes, on this
# machine, into a folder of its own in ~/Documents/Calls, named by when it
# started and what it was, so the file picker and search find it. A call
# is what modules/calls counts as one, the rule pause-for-calls follows.
# Nothing of a call's sound is kept: it's held in memory until it's been
# heard, and only the words are written.
#
# The program is dictation's second, call-transcripts, sharing its code
# but not its Whisper: it hears through NVIDIA's Parakeet
# (modules/dictation/parakeet.nix), which misheard a fifth fewer words of
# meetings. Whisper's one gain, the words dictation is given, a call never
# had: told them, Whisper wrote them back for a take with no speech, and a
# call came out as those words. Parakeet's encoder runs on the NPU at its
# background priority, behind dictation and anything live, and the service
# in background.slice, since nobody waits on a transcript; it's loaded
# with a call's first words and let go after. Its compiled models are kept
# in a cache of its own, since a load removes whatever else is in the
# folder it's given.
#
# Where the calendar or Tuple doesn't name their side for certain, its
# voices are told apart by how each take sounds, through TitaNet small
# (modules/dictation/titanet.nix) on the CPU, and written as Voice 1,
# Voice 2 and on; who each voice is, the transcript says, isn't known.
#
# A machine may keep voices (`keepsVoices`), and by default keeps none.
# One that does keeps how the other person sounded on a Meet of two, as
# numbers under their name and never as sound, in the state folder's
# call-transcripts/voices/kept.json, which only Joel can read and no
# program here copies anywhere; never from a call he stopped the transcribing
# of. Once two such calls with someone, begun half a day apart or more,
# have sounded alike, a voice clearly like theirs on a later call of
# several is written under their name, and any other stays a numbered
# voice
# (../dictation/src/bin/call-transcripts/kept/mod.rs says the rule and
# kept/store.rs what's kept). Unsaid again, the service removes the file
# as it next starts, so the one setting forgets every voice, and nothing
# forgets one person's alone. A machine that drops this module, or goes
# back to a generation from before voices were kept, leaves the file
# where it is, for Joel to remove.
#
# Once a call is written down whole, it's summed up in its own words:
# Gemma 4 E4B (summarizer-smaller.nix), or the model the machine names
# (nixos.nix says why it isn't the 26B the summaries were first made
# with), on the GPU picks the lines worth
# reading and the words in each worth keeping, and the daemon copies
# those words from the line, keeping none it doesn't find there, so the
# summary holds only quotes, each with who said it to whom and when.
# It's kept in the call's one file, transcript.md, under a Summary
# heading over the Transcript heading's whole transcript, so the call
# is read and shared as one; a call from before keeps its summary.md.
# Every model before wrote sentences of its own, and each bent or made
# up what was said, and a wrong summary is worse than none. The model
# runs in a process of its own, `call-transcripts ask`, for one summary
# at a time: only on the charger, never during a call, with a delay on
# sleep held, and only once the memory it needs is free
# (src/bin/call-transcripts/summarizer.rs says how). Its compiled model
# is kept in a cache of its own. Where the machine names a smaller
# model beside it, that one sums up the same hour, in its place, a
# call the first has no memory to load into or fails, its summary
# saying so, with a cache of its own as well. Only a machine whose
# hardware names a
# device for it sums calls up (nixos.nix); elsewhere they're only written
# down, and the model isn't fetched.
#
# The shell reads the calls from the service, over
# $XDG_RUNTIME_DIR/daemons/calls.sock in the shell's daemon interface,
# never from the folder (Transcripts.qml). Each call is a thing in the
# launcher, in its Transcripts (Transcribed.qml): Return opens its
# transcript in the reader, and inside it can be opened, its folder
# opened or its path copied, with its summary, or its first lines, in
# the drawer.
# It's in the Last Met of whoever a Tuple call was with, served whole by
# the people daemon through transcripts-people (src/main.rs), which
# follows the same socket, so People makes no row of it itself; and a
# meeting whose call was written down offers Open the Transcript.
#
# How many calls there were, and the calendar event of each summed up by
# its id alone, the daemon says to the machine's realm as its calls
# receptor, a cell on the mycelium map: it runs mycelium by its store
# path, given only fixed words, counts and ids, never a title, person or
# summary (src/bin/call-transcripts/receptor.rs). A machine in no realm
# says nothing, and an event is named only when the call's meeting was on
# the Google account the realm declares (jitsusama.google.receptorAccount),
# as kept with the call, so another account's meetings never reach it.
#
# And the calls are read for the realm's cells that sense them, where the
# machine gives its calls a word (senses.nix): when a call ended, and
# whether its transcript and its summary stand, from what the daemon
# holds, so a cell waiting on a call's transcript is told when it stands
# and reads no folder on a timer.
{
  mycelium,
  people,
  quickshell,
}:
{
  config,
  lib,
  pkgs,
  # The machine's own settings, which Home Manager gives when it's part of
  # one, for where it sums calls up.
  osConfig ? { },
  ...
}:
let
  dictation = pkgs.callPackage ../dictation/package.nix { };
  transcriptsPeople = pkgs.callPackage ./package.nix { };
  # The launcher's words, which transcripts-people says each call in.
  words = pkgs.writeText "words.json" (builtins.toJSON config.jitsusama.quickshell.launcher.words);
  model = pkgs.callPackage ../dictation/parakeet.nix { };
  voices = pkgs.callPackage ../dictation/titanet.nix { };
  cfg = config.jitsusama.call-transcripts;
  device = cfg.summarizerDevice;
  realm = config.jitsusama.mycelium.realm or null;
  account = config.jitsusama.google.receptorAccount or null;
  myceliumProgram = lib.getExe mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
  # The summarizer's model: the one the machine makes room for where it
  # names one (nixos.nix), so the room root makes is this model's.
  summarizerModel =
    osConfig.jitsusama.call-transcripts.summarizerModel
      or (pkgs.callPackage ./summarizer-smaller.nix { });
  smallerModel = osConfig.jitsusama.call-transcripts.summarizerSmallerModel or null;
  # The least memory free a room's making begins with, which the
  # machine names (nixos.nix) and holds root's makings to as well; an
  # account on no such machine is told none, and holds none back.
  leastFree = osConfig.jitsusama.call-transcripts.summarizerLeastFree or null;
  # The share of the idle cache a making is counted on to free, the
  # machine's too; told none, the summarizer counts on all of it.
  idleCounted = osConfig.jitsusama.call-transcripts.summarizerIdleCounted or null;
  # What the memory free and the machine's inactive file cache must
  # come to before a making begins, the machine's too; told none, the
  # summarizer holds no making to it.
  loadCovered = osConfig.jitsusama.call-transcripts.summarizerLoadCovered or null;
  # The most a room's asks may cost what the user touches in waits
  # for memory, the machine's too; told none, the summarizer's own
  # asks are held to none.
  mostWaited = osConfig.jitsusama.call-transcripts.summarizerMostWaited or null;
  # The program the daemon asks a summary's questions of, which runs in
  # a group of its own held to a soft bar (barred.nix says why).
  summarizer =
    pkgs.callPackage ./barred.nix { }
      "${dictation}/bin/call-transcripts ask ${summarizerModel}";
  # The program turned to where that one's model has no memory to load
  # into or fails, around the smaller model a machine may name beside
  # it, barred the same way and compiling into a cache folder of its
  # own (barred-smaller.nix says why).
  smaller =
    pkgs.callPackage ./barred-smaller.nix { }
      "${dictation}/bin/call-transcripts ask ${smallerModel}";
in
{
  imports = [
    people
    quickshell
    # Told mycelium, the daemon says the calls' receptor each minute by
    # running it, which writes the receptor's record in the nodes' state
    # folder, so that folder's move is told of it.
    (import ../mycelium/state-subvolume/writers.nix {
      when = realm != null;
      writers = [ "call-transcripts.service" ];
    })
    # Given the mycelium this was, with the identity a path import has,
    # as flake.nix gives a module what it takes.
    {
      key = toString ./senses.nix;
      imports = [ (lib.modules.importApply ./senses.nix { inherit mycelium; }) ];
    }
  ];

  options.jitsusama.call-transcripts.summarizerDevice = lib.mkOption {
    type = lib.types.nullOr lib.types.str;
    default = osConfig.jitsusama.call-transcripts.summarizerDevice or null;
    defaultText = lib.literalExpression "osConfig.jitsusama.call-transcripts.summarizerDevice or null";
    description = ''
      The OpenVINO device calls are summed up on, or null for none, which
      leaves each call written down with no summary.
    '';
  };

  options.jitsusama.call-transcripts.keepsVoices = lib.mkOption {
    type = lib.types.bool;
    default = false;
    description = ''
      Whether this machine keeps how people sound on its calls, to name
      their voices on later ones. It differs by machine since whose calls
      a machine hears, and what may be kept of them, does. Where it's
      false, no voice is kept, and those kept before are removed as the
      service next starts.
    '';
  };

  # call-transcripts on the path, to be typed in a terminal. Its package holds
  # the crate's other programs too, which their modules put there the same.
  config.home.packages = [ dictation ];

  config.xdg.configFile = {
    "quickshell/Transcripts.qml".source = ./Transcripts.qml;
    "quickshell/Transcripts.js".source = ./Transcripts.js;
  };

  # Just after Tuple's calls, since a transcript is what a call leaves.
  config.jitsusama.quickshell.launcher.providers.transcripts = {
    order = 46;
    source = ./Transcribed.qml;
  };

  # After the programs that know who someone is, since it knows nobody of
  # its own and only lists what was said with them. The people daemon runs
  # it, asking it of whoever it lists, finds or Joel steps into, and it
  # answers each at once from what call-transcripts' daemon holds. It's
  # handed the vocabulary through env, which becomes transcripts-people,
  # since the daemon runs a source's command as it's given.
  config.jitsusama.people.sources.transcripts = {
    order = 40;
    daemon = [
      "${pkgs.coreutils}/bin/env"
      "LAUNCHER_WORDS=${words}"
      (lib.getExe transcriptsPeople)
    ];
  };

  # What Whisper compiled for calls before they moved to Parakeet, 0.9 GB
  # that nothing reads any more. Kept until no machine still has it.
  # And what Phi-3.5-mini compiled for the NPU, the summarizer before
  # Gemma, that nothing reads either.
  # And, made rather than removed, the folder kept voices lie in: it's
  # there before any call is heard, whether or not this machine keeps
  # them, so that what hides it from a program run for Joel finds it. A
  # folder made after such a program began isn't hidden from it.
  config.systemd.user.tmpfiles.rules = [
    "d %S/call-transcripts 0700 - - -"
    "d %S/call-transcripts/voices 0700 - - -"
    "R %C/call-transcripts/whisper - - - -"
    "R %C/call-transcripts/summarizer - - - -"
  ];

  config.systemd.user.services.call-transcripts = {
    Unit = {
      Description = "Writes down what's said on each call";
      # Restarted after a switch reloads the units, it comes back as the
      # new one, and a call it was hearing goes on in the same transcript.
      X-SwitchMethod = "restart";
    };
    Service = {
      ExecStart = lib.concatStringsSep " " (
        [
          "${dictation}/bin/call-transcripts serve"
          "%t/daemons/calls.sock ${model}"
        ]
        ++ lib.optionals (device != null) (
          [ "${summarizer}" ] ++ lib.optional (smallerModel != null) "${smaller}"
        )
        ++ [ "%h/Documents/Calls" ]
      );
      ExecStopPost = "${pkgs.coreutils}/bin/rm -f %t/daemons/calls.sock";
      Slice = "background.slice";
      # What's said on a call is Joel's alone, so whatever the daemon makes
      # is closed to others even where it doesn't say a mode itself
      # (private.rs says the modes of each call's folder and files).
      UMask = "0077";
      CacheDirectory = "call-transcripts";
      Restart = "on-failure";
      RestartSec = 5;
      Environment = [
        "DICTATION_CACHE=%C/call-transcripts/parakeet"
        "CALL_TRANSCRIPTS_VOICES=${voices}"
        # Said either way, so it's read from the unit which a machine does.
        "CALL_TRANSCRIPTS_KEEPS_VOICES=${if cfg.keepsVoices then "1" else "0"}"
        "SUMMARIZER_CACHE=%C/call-transcripts/gemma"
        "SUMMARIZER_SMALLER_CACHE=%C/call-transcripts/gemma-smaller"
        "SUMMARIZER_DEVICE=${toString device}"
        # Where the machine makes the model's room on request
        # (nixos.nix); on an account whose machine has no such socket the
        # summarizer finds none and asks its own groups.
        "SUMMARIZER_ROOM=/run/summarizer-room.sock"
      ]
      ++ lib.optional (leastFree != null) "SUMMARIZER_LEAST_FREE=${toString leastFree}"
      ++ lib.optional (idleCounted != null) "SUMMARIZER_IDLE_COUNTED=${toString idleCounted}"
      ++ lib.optional (loadCovered != null) "SUMMARIZER_LOAD_COVERED=${toString loadCovered}"
      ++ lib.optional (mostWaited != null) "SUMMARIZER_MOST_WAITED=${toString mostWaited}"
      ++ [
        "LD_LIBRARY_PATH=${lib.makeLibraryPath [ pkgs.level-zero ]}"
        "OPENVINO_TOKENIZERS_PATH_GENAI=${dictation.openvino-tokenizers}/lib/libopenvino_tokenizers.so"
        "OV_NPU_LOG_LEVEL=LOG_ERROR"
      ]
      ++ lib.optionals (realm != null) [
        "MYCELIUM=${myceliumProgram}"
        "MYCELIUM_REALM=${realm}"
      ]
      ++ lib.optional (realm != null && account != null) "MYCELIUM_ACCOUNT=${account}"
      ++ [
        # The profile's last, for the program a transcript opens in:
        # xdg-open finds it by its desktop entry, which names it bare. A
        # file opens through systemd-run, in a unit of its own given this
        # PATH, so it has the session's screen (notices.rs says why).
        "PATH=${
          lib.makeBinPath [
            # cat, which systemd-inhibit runs to keep the laptop awake
            # through a call (follow.rs says why), and to hold a delay on
            # sleep while a summary is made (summarizer.rs).
            pkgs.coreutils
            # gdbus, which hears logind say the laptop is about to sleep.
            pkgs.glib.bin
            pkgs.libnotify
            pkgs.pipewire
            pkgs.systemd
            # wl-copy, which puts the line for a call's chat on the clipboard.
            pkgs.wl-clipboard
            pkgs.xdg-utils
          ]
        }:${config.home.profileDirectory}/bin"
      ];
    };
    Install.WantedBy = [ "default.target" ];
  };
}
