# The meetings call-transcripts' naming of voices it has heard before is
# measured on: three of the AMI Meeting Corpus's series (CC BY 4.0, by the
# AMI Consortium), each four meetings of the same four people, under the
# same letters and on the same headsets throughout (AMI's
# corpusResources/meetings.xml).
#
# A series is a folder. Its `voices` holds each of its people alone, as the
# far end of a call with only them on it would sound: their headset through
# the whole of the series' first meeting, turned down wherever they aren't
# talking and sent through Opus as ami.nix says, beside a reference of what
# they said and when. The rest of the folder is the first ten minutes of
# each later meeting laid out as a call, as meetings.nix lays its own, with
# the same speaker's headset as Joel's side: a far end of two or three of
# the people `voices` holds, all there from the start, so nothing but how
# each sounds says who is who. `call-transcripts known` reads it.
{
  callPackage,
  ffmpeg-headless,
  lib,
  runCommand,
  sox,
}:
let
  ami = callPackage ./ami.nix { };
  # Whose headset is Joel's side through each series, as in meetings.nix,
  # and the later meetings of it that are laid out.
  series = {
    ES2004 = {
      mine = "B";
      later = [
        "b"
        "c"
        "d"
      ];
    };
    IS1009 = {
      mine = "A";
      later = [
        "b"
        "c"
        "d"
      ];
    };
    TS3003 = {
      mine = "B";
      later = [
        "b"
        "c"
        "d"
      ];
    };
  };
  # One of a series' people alone, through the whole of its first meeting.
  alone =
    name: speaker: headset:
    let
      reference = ./tests/series/${name}a.ref;
    in
    ''
      ffmpeg -loglevel error -i ${headset} -af "${ami.ownVoice reference speaker}" \
        -c:a pcm_s16le alone.wav
      ffmpeg -loglevel error -i alone.wav -c:a libopus -b:a 24k -application voip alone.opus
      ffmpeg -loglevel error -i alone.opus -ar 16000 -ac 1 -c:a pcm_s16le \
        $out/${name}/voices/${speaker}.wav
      rm alone.wav alone.opus
      grep -E '^[0-9.]+ [0-9.]+ ${speaker} ' ${reference} > $out/${name}/voices/${speaker}.ref
    '';
  recordings = ami.recordings (
    lib.concatLists (
      lib.mapAttrsToList (name: { later, ... }: map (letter: "${name}${letter}") ([ "a" ] ++ later)) series
    )
  );
  laid =
    name:
    { mine, later }:
    let
      meeting =
        letter:
        let
          meeting = "${name}${letter}";
        in
        ami.laid "$out/${name}" ./tests/series/${meeting}.ref meeting {
          inherit mine;
          headsets = recordings.${meeting};
        };
    in
    ''
      mkdir -p $out/${name}/voices
      ${lib.concatStrings (lib.zipListsWith (alone name) ami.speakers recordings."${name}a")}
      ${lib.concatMapStrings meeting later}
    '';
in
runCommand "call-transcripts-series"
  {
    nativeBuildInputs = [
      ffmpeg-headless
      sox
    ];
  }
  ''
    mkdir $out
    ${lib.concatStrings (lib.mapAttrsToList laid series)}
  ''
