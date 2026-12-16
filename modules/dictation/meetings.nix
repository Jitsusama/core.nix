# The meetings call-transcripts' hearing is measured on: the first ten
# minutes of three of the AMI Meeting Corpus's test meetings (CC BY 4.0, by
# the AMI Consortium), each speaker on a headset of their own, every word
# written down by hand (tests/meetings, from AMI's manual annotations 1.6.2).
#
# Each is laid out as a call, as ami.nix says: one speaker's headset is
# Joel's side, and the other three, mixed and sent through Opus, are the
# far end's.
#
# A folder holds each meeting's two sides and its reference, and `sides`
# names whose voice is Joel's side in each; the others' are the far end.
# `call-transcripts score` reads it.
{
  callPackage,
  ffmpeg-headless,
  lib,
  runCommand,
  sox,
}:
let
  ami = callPackage ./ami.nix { };
  # Whose headset is Joel's side in each meeting: the speaker who says the
  # most in the first ten minutes, as Joel does on his calls, save
  # TS3003a's, which is a talk the far end gives.
  mine = {
    ES2004a = "B";
    IS1009a = "A";
    TS3003a = "B";
  };
  recordings = ami.recordings (lib.attrNames mine);
  laid =
    name: mine:
    ami.laid "$out" ./tests/meetings/${name}.ref name {
      inherit mine;
      headsets = recordings.${name};
    };
in
runCommand "call-transcripts-meetings"
  {
    nativeBuildInputs = [
      ffmpeg-headless
      sox
    ];
  }
  ''
    mkdir $out
    ${lib.concatStrings (lib.mapAttrsToList laid mine)}
  ''
