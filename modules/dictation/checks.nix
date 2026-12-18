# The checks of dictation, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  account,
  graphical,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  shellFolderLint,
  ...
}:
{
  # A switch restarts dictation after it reloads the units, so the service
  # the shell's watch reaches is never the one from before the switch.
  dictation-switches-to-the-new-one =
    holds "dictation-switches-to-the-new-one"
      "A switch stops dictation before reloading, so the shell's watch starts the old one again."
      (((account graphical).systemd.user.services.dictation.Unit.X-SwitchMethod or null) == "restart");

  # Holding to talk needs the chord to run `dictation hold`, whose release
  # dictation-chord hears; a bind back on `toggle` would only toggle.
  dictation-stops-by-its-chord =
    let
      bound =
        lib.any (b: lib.hasInfix ''spawn "dictation" "hold";'' b.action)
          (account graphical).jitsusama.niri.binds;
    in
    holds "dictation-stops-by-its-chord"
      "No chord runs dictation hold, so dictation can't be held to talk."
      bound;
}
# Dictation runs on OpenVINO and its surface in Quickshell, both only on
# Linux, so a Mac doesn't evaluate these.
// onLinux {
  # A switch restarts dictation's service only for what it's built from.
  # Its unit runs the package built from its own crate
  # (service/package.nix), that package's source holds its crate and the
  # terminal kit and nothing else, and the unit names the crate above's
  # package nowhere, its environment included, so a change under that
  # crate's own files, where call-transcripts, screen-text, meaning and
  # noise-cancelled live, moves nothing the unit says. While the unit
  # named that crate's package each such change restarted the service,
  # which then loads 1.3 GiB whatever memory is free. A crate added to
  # what it's built from is named here too, so what restarts it is chosen
  # rather than found out. It can't tell what in dictation's crate only
  # the crate above runs (service/src/lib.rs names it): a change there
  # still restarts the service. Nor does it read through a script the
  # unit might come to run.
  dictation-starts-again-for-its-own-alone =
    let
      # Both packages as the machine's own packages build them, so an
      # overlay on the role moves them here as it does in the unit.
      service = graphical.pkgs.callPackage ./service/package.nix { };
      above = graphical.pkgs.callPackage ./package.nix { };
      unit = (account graphical).systemd.user.services.dictation;
      # home-manager keeps what a unit runs as a list, of one line here.
      runs = toString unit.Service.ExecStart;
      # What failed is said without the paths' context, or saying it would
      # build every package the unit names first.
      said = builtins.unsafeDiscardStringContext;
      own = [
        "dictation/service/"
        "terminal-kit/"
      ];
      source = "${service.src}";
      files = map (lib.removePrefix "${source}/") (lib.filesystem.listFilesRecursive source);
      others = lib.filter (file: !lib.any (folder: lib.hasPrefix folder file) own) files;
      runsOwn = lib.hasPrefix "${service}/bin/dictation serve " runs;
      namesAbove = lib.hasInfix (said "${above}") (said (builtins.toJSON unit));
    in
    holds "dictation-starts-again-for-its-own-alone" (
      if others != [ ] then
        "Dictation's service is built from more than its own crate and the kit: ${said (toString others)}"
      else if !runsOwn then
        "Dictation's unit runs another package than its own crate's: ${said runs}"
      else
        "Dictation's unit names the crate above's package, whose changes then restart it: ${said "${above}"}"
    ) (others == [ ] && runsOwn && !namesAbove);

  # What dictation's surface says in each state, its wave and its count
  # down, as tests/speaking.qml holds them, in Qt's own engine.
  dictation-says-what-its-doing =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "dictation-says-what-its-doing" { } ''
      cp ${./tests/speaking.qml} speaking.qml
      cp ${./Speaking.js} Speaking.js
      cp ${./Dictated.js} Dictated.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${pkgs.makeFontsConf { fontDirectories = [ ]; }}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml speaking.qml
      touch $out
    '';

  # The shell follows dictation as its service says (tests/dictation-watch.py
  # stands in for it): each state said, a service that stops watched again
  # once its socket starts it, and a socket nothing listens on tried once,
  # never in a loop.
  the-desktop-follows-dictation = pkgs.runCommandLocal "the-desktop-follows-dictation" { } ''
    cp ${./Dictation.qml} Dictation.qml
    cp ${./tests/dictation.qml} shell.qml
    cp ${./tests/Niri.qml} Niri.qml
    export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime
    export LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen QT_FORCE_STDERR_LOGGING=1
    export FONTCONFIG_FILE=${pkgs.makeFontsConf { fontDirectories = [ ]; }}
    mkdir -m 700 $XDG_RUNTIME_DIR
    timeout 120 ${lib.getExe pkgs.python3} ${./tests/dictation-watch.py} \
      ${lib.getExe' graphical.pkgs.quickshell "qs"}
    touch $out
  '';

  # dictation's tests run as it builds: its spectrogram matches the one that
  # transcribed a clip word for word, its transform the plain sum, and its
  # vocabulary reads back into text and words into tokens. The crate above
  # runs its own as it builds for each check below that runs one of its
  # programs: Parakeet's vocabulary gives each word its text has, and
  # silence or a moment isn't heard.
  dictation-works-it-out = pkgs.callPackage ./service/package.nix { };

  # The whole of dictation's Whisper, on the CPU as a machine with no NPU
  # runs it: whisper.cpp's public clip, read and typed back word for word.
  dictation-hears-the-clip =
    let
      dictation = pkgs.callPackage ./service/package.nix { };
      model = pkgs.callPackage ./model.nix { };
      clip = "${pkgs.whisper-cpp.src}/samples/jfk.wav";
      want = lib.concatStringsSep " " [
        "And so my fellow Americans, ask not what your country can do for you,"
        "ask what you can do for your country."
      ];
    in
    pkgs.runCommand "dictation-hears-the-clip" { } ''
      heard=$(DICTATION_DEVICE=CPU ${lib.getExe dictation} transcribe ${model} ${clip})
      if [ "$heard" != ${lib.escapeShellArg want} ]; then
        echo "dictation heard: $heard"
        exit 1
      fi
      touch $out
    '';

  # Whisper writes a name it reads in the words file as it's spelled there.
  # espeak-ng says a sentence with Penetanguishene in it, which Whisper
  # alone hears as "Pennett and Wishing"; so the name missing without the
  # words proves the clip needs them, and present with them, that they
  # reach the decoder.
  dictation-writes-the-words-it-knows =
    let
      dictation = pkgs.callPackage ./service/package.nix { };
      model = pkgs.callPackage ./model.nix { };
      name = "Penetanguishene";
      words = pkgs.writeText "dictation-words" "${name}\n";
    in
    pkgs.runCommand "dictation-writes-the-words-it-knows"
      {
        nativeBuildInputs = [
          pkgs.espeak-ng
          pkgs.sox
        ];
      }
      ''
        espeak-ng -v en-us -s 160 -w said.wav "The drive from ${name} takes about three hours."
        sox said.wav -r 16000 -c 1 -b 16 clip.wav
        export DICTATION_DEVICE=CPU
        alone=$(${lib.getExe dictation} transcribe ${model} clip.wav)
        echo "without the words: $alone"
        if echo "$alone" | grep -q ${name}; then
          echo "Whisper knew the name without the words, so this proves nothing"
          exit 1
        fi
        knowing=$(DICTATION_WORDS=${words} ${lib.getExe dictation} transcribe ${model} clip.wav)
        echo "with the words: $knowing"
        if ! echo "$knowing" | grep -q ${name}; then
          echo "Whisper didn't write the name it was given"
          exit 1
        fi
        touch $out
      '';

  # A call's two sides, each its own recording from the call's start, come
  # out as one transcript in the order they spoke: Joel asks, the far end
  # answers in another voice while his side is quiet, and Joel answers
  # back. Each side's pauses cut it into takes, so three paragraphs, the
  # middle one the others', prove the cutting, the times and the order.
  # Parakeet hears them on the CPU, as a machine with no NPU runs it.
  call-transcripts-writes-down-both-sides =
    let
      dictation = pkgs.callPackage ./package.nix { };
      model = pkgs.callPackage ./parakeet.nix { };
    in
    pkgs.runCommand "call-transcripts-writes-down-both-sides"
      {
        nativeBuildInputs = [
          pkgs.espeak-ng
          pkgs.sox
        ];
      }
      ''
        say() {
          espeak-ng -v "$1" -s 160 -w said.wav "$2"
          sox said.wav -r 16000 -c 1 -b 16 "$3"
        }
        say en-us "Can we move the review to Thursday?" ask.wav
        say en-gb "Thursday morning works for everyone." answer.wav
        say en-us "Perfect, thank you so much." thanks.wav
        sox ask.wav asked.wav pad 0.5 6
        sox asked.wav thanks.wav mine.wav
        sox answer.wav theirs.wav pad 4 4
        DICTATION_DEVICE=CPU ${dictation}/bin/call-transcripts transcribe ${model} \
          mine.wav theirs.wav > transcript.md
        cat transcript.md
        grep '^\*\*' transcript.md > said
        if [ "$(wc -l < said)" != 3 ]; then
          echo "the transcript doesn't have three turns"
          exit 1
        fi
        turn() { sed -n "$1p" said; }
        if turn 1 | grep -q '^\*\*Others\*\*' || ! turn 1 | grep -qi review; then
          echo "the first turn isn't Joel's question"
          exit 1
        fi
        if ! turn 2 | grep -q '^\*\*Others\*\*, 0:0[34]: ' || ! turn 2 | grep -qi morning; then
          echo "the second turn isn't the others' answer, about four seconds in"
          exit 1
        fi
        if turn 3 | grep -q '^\*\*Others\*\*' || ! turn 3 | grep -qi thank; then
          echo "the last turn isn't Joel's answer"
          exit 1
        fi
        touch $out
      '';

  # A call writes down only what was said. Joel's side is a quiet room, a
  # second of loud noise with no speech in it, then his question; the far
  # end's is silence with a click, a breath, a cough, a ringtone, a chime,
  # a chord and a mains hum, all but the click loud and long enough to be
  # takes by loudness alone. Parakeet writes "Yeah." for the breath; it
  # and the cough rise and fade, never holding steady for the half second
  # of the line's own sound that would end its gate, so they're takes by
  # loudness, which the voice test stops. The last four repeat as a voice
  # does, so they may reach Parakeet. One turn, Joel's question, with no
  # "[static]" for the noise, proves none of the sounds gave one, whatever
  # stopped it, though a take of filler alone is kept.
  call-transcripts-writes-only-what-was-said =
    let
      dictation = pkgs.callPackage ./package.nix { };
      model = pkgs.callPackage ./parakeet.nix { };
    in
    pkgs.runCommand "call-transcripts-writes-only-what-was-said"
      {
        nativeBuildInputs = [
          pkgs.espeak-ng
          pkgs.sox
        ];
      }
      ''
        espeak-ng -v en-us -s 160 -w said.wav "Can we move the review to Thursday?"
        sox said.wav -r 16000 -c 1 -b 16 ask.wav
        made() { sox -R -n -r 16000 -c 1 -b 16 "$@"; }
        made room.wav synth 4 pinknoise vol 0.001
        made noise.wav synth 1 pinknoise vol 0.03
        made click.wav synth 0.02 square 1000 vol 0.3
        made breath.wav synth 0.7 brownnoise vol 0.3 fade q 0.2 0.7 0.4
        made cough.wav synth 0.6 pinknoise vol 0.6 fade 0 0.6 0.3
        made silence.wav trim 0 5
        made low.wav synth 2 sine 440 vol 0.1
        made high.wav synth 2 sine 480 vol 0.1
        sox -R -m low.wav high.wav ring.wav
        made chime.wav synth 1.5 pluck A5 vol 0.3 fade 0 1.5 1.4
        made c.wav synth 3 pluck C4 vol 0.15
        made e.wav synth 3 pluck E4 vol 0.15
        made g.wav synth 3 pluck G4 vol 0.15
        sox -R -m c.wav e.wav g.wav chord.wav
        made hum.wav synth 3 square 60 vol 0.05
        sox room.wav noise.wav room.wav ask.wav room.wav mine.wav
        sox silence.wav click.wav silence.wav breath.wav silence.wav cough.wav silence.wav \
          ring.wav silence.wav chime.wav silence.wav chord.wav silence.wav hum.wav silence.wav \
          theirs.wav
        DICTATION_DEVICE=CPU ${dictation}/bin/call-transcripts \
          transcribe ${model} mine.wav theirs.wav > transcript.md
        cat transcript.md
        if grep -qE '[][()]' transcript.md; then
          echo "the transcript says what the noise sounded like, which nobody said"
          exit 1
        fi
        grep '^\*\*' transcript.md > said
        if [ "$(wc -l < said)" != 1 ] || grep -q '^\*\*Others\*\*' said || ! grep -qi review said; then
          echo "the transcript isn't Joel's question alone"
          exit 1
        fi
        touch $out
      '';

  # call-transcripts hears three AMI meetings, each laid out as a call
  # (meetings.nix), at least as well as it last did: the share of their
  # words it gets wrong, as it writes them down, stays under the ceiling.
  # Parakeet hears them on the CPU, as a machine with no NPU runs it. A
  # change that hears better lowers the ceiling to what it reaches.
  call-transcripts-hears-meetings-as-well-as-it-did =
    let
      dictation = pkgs.callPackage ./package.nix { };
      model = pkgs.callPackage ./parakeet.nix { };
      meetings = pkgs.callPackage ./meetings.nix { };
      # Cutting the far end's words from Joel's by word time and loudness
      # took the rate from 17.5% to 17.4%, 594 words wrong to 590: the four
      # cut are one of theirs heard in his microphone. The ceiling fails
      # the code from before it. The meetings hold no echo, so the check
      # also names each line of Joel's the filter leaves out. His side has
      # a ceiling of its own, 12.0% when echo far below theirs is cut, so a
      # rule cutting his words can't pass on the far end's alone.
      ceiling = "17.4";
      joels = "12.0";
    in
    pkgs.runCommand "call-transcripts-hears-meetings-as-well-as-it-did" { } ''
      DICTATION_DEVICE=CPU ${dictation}/bin/call-transcripts score ${model} ${meetings} ${lib.escapeShellArg ceiling} ${lib.escapeShellArg joels}
      touch $out
    '';

  # The same meetings with the far end heard again in Joel's microphone, as
  # a call on speakers with no echo cancelling hears it (echoed-meetings.nix):
  # what of their echo is written as his words, and what of his own goes
  # with it, stays under the ceiling.
  call-transcripts-hears-echoed-meetings-as-well-as-it-did =
    let
      dictation = pkgs.callPackage ./package.nix { };
      model = pkgs.callPackage ./parakeet.nix { };
      meetings = pkgs.callPackage ./echoed-meetings.nix {
        meetings = pkgs.callPackage ./meetings.nix { };
      };
      # Cutting their echo from Joel's lines by word time and loudness,
      # rather than leaving out only whole lines that repeat theirs, took
      # the rate from 25.8% to 21.7%, and his side's from 37.0% to 24.6%.
      # Carrying a run of their echo past a word only his microphone heard
      # took it on to 21.5%, his side to 24.0%. Cutting a word of his far
      # below theirs, however spelled, took it to 19.8%, his side to 19.1%.
      # Judging each word of his by his voice near it rather than across
      # the call took his side to 19.0%.
      # The ceiling is what it reaches, as the clean meetings' is, and his
      # side's own ceiling is what his side reaches.
      ceiling = "19.8";
      joels = "19.0";
    in
    pkgs.runCommand "call-transcripts-hears-echoed-meetings-as-well-as-it-did" { } ''
      DICTATION_DEVICE=CPU ${dictation}/bin/call-transcripts score ${model} ${meetings} ${lib.escapeShellArg ceiling} ${lib.escapeShellArg joels}
      touch $out
    '';

  # call-transcripts tells the far end's voices apart on the same three AMI
  # meetings at least as well as it last did: their side cut into takes as
  # a call's is, each take embedded in 3 s pieces with TitaNet small on
  # the CPU and the pieces grouped with no count of the people, a piece
  # left out taking its take's nearest voice, of the speech given a voice
  # at least `right` is its voice's speaker's, and at least `handled` of
  # the speech is handled as it should be: given a voice, or left under
  # Others where one talker holds all but a tenth of a far end, as
  # TS3003a's holds 97%. A change that tells them apart better raises the
  # floors to what it reaches, and one that trades naming for words heard
  # lowers them, saying so: a second's pause before a take is cut hears
  # a point more of the words and names the voices worse. Each sits half
  # a point under what was measured on 2026-11-21, 85.6% and 97.1%;
  # whole takes gave 82.7% and 96.9%, and 2 s pieces 37.3% and 43.8%,
  # TitaNet hearing one talker as several in pieces that short. Each
  # piece is scored under its own voice: the lines the daemon splits from
  # them where the voice changes are proved by split.rs's cases instead.
  call-transcripts-tells-voices-apart-as-well-as-it-did =
    let
      dictation = pkgs.callPackage ./package.nix { };
      voices = pkgs.callPackage ./titanet.nix { };
      meetings = pkgs.callPackage ./meetings.nix { };
      right = "85.1";
      handled = "96.6";
    in
    pkgs.runCommand "call-transcripts-tells-voices-apart-as-well-as-it-did" { } ''
      ${dictation}/bin/call-transcripts voices ${voices} ${meetings} \
        ${lib.escapeShellArg right} ${lib.escapeShellArg handled}
      touch $out
    '';

  # call-transcripts names the far end's voices on the same three AMI
  # meetings from who was in the Meet as each spoke at least as well as it
  # last did. Nobody joined those meetings, so naming.rs has their far
  # ends join one at a time and leaves out what anyone said before they
  # came. Of the speech given a name, at least `right` is that person's,
  # and at least `named` of the speech is given one. A change that names
  # better raises the floors to what it reaches; each sits half a point
  # under what the last measurement on 2026-11-21 gave, 84.5% and 30.6%,
  # with takes embedded in pieces as the voices check's are; whole takes
  # gave 83.5% and 27.9%. Each piece is named on its own, not the lines
  # the daemon splits from them (split.rs).
  # Waiting a second before cutting a take lowered `right` from 93.4%:
  # a take that runs through a short pause holds more of a second voice.
  # TS3003a names none, since one talker holds nearly all of its far end.
  call-transcripts-names-voices-as-well-as-it-did =
    let
      dictation = pkgs.callPackage ./package.nix { };
      voices = pkgs.callPackage ./titanet.nix { };
      meetings = pkgs.callPackage ./meetings.nix { };
      right = "84.0";
      named = "30.1";
    in
    pkgs.runCommand "call-transcripts-names-voices-as-well-as-it-did" { } ''
      ${dictation}/bin/call-transcripts names ${voices} ${meetings} \
        ${lib.escapeShellArg right} ${lib.escapeShellArg named}
      touch $out
    '';

  # call-transcripts names the far end's voices from voices kept on
  # earlier calls at least as well as it last did, on three AMI series,
  # each four meetings of the same four people (series.nix). A person's
  # voice is kept from them alone through their series' first meeting, as
  # a call with only them on it gives it, and each later meeting's first
  # ten minutes are a call with everyone there from its start, so who was
  # in the Meet names nobody and only kept/mod.rs can. Of the speech given a
  # name at least `right` is that person's, at least `named` of the
  # speech is given one, and no voice is given a name not its own: with
  # every kept voice to choose from, with each kept voice of the call's
  # own people alone, the voices kept under which a wrong name is
  # likeliest, as when everyone else on a call is new, and with each kept
  # voice of someone not on the call alone, held to be on it, as when
  # someone kept is in the Meet and says nothing. Each floor sits
  # half a point under what was measured on 2026-12-17, 96.2% and 48.0%,
  # with no voice named wrongly: what is named and not right is
  # another's words in a voice that is mostly the one named. Nine voices
  # were named, the smallest heard in 28 pieces, each 0.04 to 0.26 from
  # its own person's kept voice and 0.50 or more from anyone else's.
  # Three of the twelve, ES2004 B, IS1009 A and TS3003 B, are Joel's side
  # of their series and on no far end, so kept or not they can only
  # stand between a voice and a name. What goes unnamed: of the nine who
  # can be named two aren't kept, ES2004 C for a second group of pieces
  # holding a tenth or more of what they said alone and TS3003 C for
  # being heard in eight pieces, and ES2004 C says most of that series'
  # far ends; and IS1009b and IS1009c, where one talker holds all but a
  # twentieth of the far end, so no voices are told apart to name.
  #
  # The floors' half point is not the check's margin. Who is kept turns
  # on a threshold, and a person crossing it moves `named` by all they
  # say: IS1009 B is kept with a second group at 9.7% of what they said,
  # 0.3 points under the tenth, and IS1009 C with a largest group at
  # 55.8% against the half, heard in 17 pieces against ten. A builder
  # whose arithmetic rounds otherwise could leave either unkept and turn
  # this red with nothing changed; its log says who is kept and by how
  # much, which is where to look first.
  #
  # The people sit in one room at headsets, days apart at most, which is
  # kinder than calls weeks apart over other microphones. The service
  # doesn't name from kept voices yet; this holds the rule it will name
  # by. It runs on the CPU, a little over two minutes on eight cores. A
  # store without the recordings fetches them first (ami.nix), and
  # nothing built here holds them or the series laid out from them in
  # the store. So on a store collected since, the next change to
  # dictation's source, which builds this anew, lays the series out
  # again and fetches all of them first.
  call-transcripts-names-kept-voices-as-well-as-it-did =
    let
      dictation = pkgs.callPackage ./package.nix { };
      voices = pkgs.callPackage ./titanet.nix { };
      series = pkgs.callPackage ./series.nix { };
      right = "95.7";
      named = "47.5";
    in
    pkgs.runCommand "call-transcripts-names-kept-voices-as-well-as-it-did" { } ''
      ${dictation}/bin/call-transcripts kept ${voices} ${series} \
        ${lib.escapeShellArg right} ${lib.escapeShellArg named}
      touch $out
    '';

  # screen-text reads a screenshot's words: a picture drawn as the check
  # builds, wider and taller than the detector's tile, holds a heading,
  # then a row of two lines apart, the first across where two tiles
  # overlap. Read on the CPU, as a machine with no NPU reads it, each line
  # must come back whole, in reading order.
  screen-text-reads-a-screenshot =
    let
      dictation = pkgs.callPackage ./package.nix { };
      models = pkgs.callPackage ../screen-text/models.nix { };
      font = "${pkgs.dejavu_fonts}/share/fonts/truetype/DejaVuSans.ttf";
      want = pkgs.writeText "screen-text-wants" ''
        Quarterly planning review
        Move the review to Thursday morning at ten
        Owner: Joel
      '';
    in
    pkgs.runCommand "screen-text-reads-a-screenshot" { nativeBuildInputs = [ pkgs.imagemagick ]; } ''
      magick -size 1600x900 xc:white -font ${font} -fill black \
        -pointsize 40 -annotate +80+120 'Quarterly planning review' \
        -pointsize 24 -annotate +80+220 'Move the review to Thursday morning at ten' \
        -annotate +1100+220 'Owner: Joel' \
        screenshot.png
      SCREEN_TEXT_DEVICE=CPU ${dictation}/bin/screen-text read ${models} screenshot.png > read.txt
      if ! diff -u ${want} read.txt; then
        echo "screen-text read the screenshot wrong"
        exit 1
      fi
      touch $out
    '';

  # The tidying model is data alone: its IRs and its JSON, each fetched by
  # hash, with no code, no library and no chat template of the export's,
  # whose Jinja GenAI would otherwise render (tidy-model.nix).
  dictation-tidies-from-data-alone =
    let
      inherit (pkgs.callPackage ./tidy-model.nix { }) files;
      data = lib.all (
        name: builtins.match "openvino_[a-z_]+\\.(xml|bin)|([a-z]+_)?config\\.json" name != null
      ) files;
    in
    holds "dictation-tidies-from-data-alone"
      "The tidying model fetches a file that isn't an IR or a config: ${toString files}"
      (data && !(lib.elem "tokenizer_config.json" files));

  # A take is tidied whole: its filler words and false start gone, every
  # other word kept, punctuated, on the CPU as a machine with no GPU runs
  # it. A take the model mustn't change reads the same after: on the CPU it
  # spells the 2 out, which the guard refuses, so the take is typed as said.
  dictation-tidies-a-take =
    let
      dictation = pkgs.callPackage ./service/package.nix { };
      model = pkgs.callPackage ./tidy-model.nix { };
      takes = pkgs.writeText "dictation-takes" ''
        um so I think we should uh we should merge it tomorrow morning
        Don't merge it until the 2 reviews are in.
      '';
      want = pkgs.writeText "dictation-tidies" ''
        So I think we should merge it tomorrow morning.
        Don't merge it until the 2 reviews are in.
      '';
    in
    pkgs.runCommand "dictation-tidies-a-take" { } ''
      export DICTATION_TIDY_DEVICE=CPU
      export OPENVINO_TOKENIZERS_PATH_GENAI=${dictation.openvino-tokenizers}/lib/libopenvino_tokenizers.so
      ${lib.getExe dictation} tidy ${model} < ${takes} > tidied
      if ! diff -u ${want} tidied; then
        echo "dictation tidied the takes wrong"
        exit 1
      fi
      touch $out
    '';

  # clippy finds nothing in dictation's own crate, its tests included.
  dictation-service-passes-clippy = passesClippy "dictation-service-passes-clippy" (
    pkgs.callPackage ./service/package.nix { }
  );

  # clippy finds nothing in the crate above it, call-transcripts,
  # screen-text, meaning and noise-cancelled, its tests included.
  dictation-passes-clippy = passesClippy "dictation-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
}
