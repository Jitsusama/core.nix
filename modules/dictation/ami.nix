# How a meeting of the AMI Meeting Corpus (CC BY 4.0, by the AMI Consortium)
# is laid out as a call, for meetings.nix and series.nix: each speaker on a
# headset of their own, fetched from AMI's mirror, and a reference of what
# each said and when (tests/meetings says how it's made).
#
# One speaker's headset is Joel's side, and the others', mixed, are the far
# end's, sent through Opus at 24 kbit/s as Meet sends a voice, each at its
# own level. A headset hears the whole room, so each is turned down 30 dB
# wherever its own speaker isn't talking, as the reference times it:
# otherwise the far end would hear Joel's side, which a call's never does,
# and every word of his would be counted twice. That stands in for what a
# call does already, Meet's noise suppression on the far end and the
# distance between rooms on Joel's, and it leaves room tone and the others
# 30 dB down rather than silence, so the cutter still finds its own pauses;
# it does find them more easily than in a noisy room, which a reference call
# with real Meet sound measures.
{ fetchurl, lib }:
rec {
  # AMI's speakers A to D wear headsets 0 to 3 in each of these meetings.
  speakers = [
    "A"
    "B"
    "C"
    "D"
  ];
  # Each meeting's headset recordings, in the speakers' order, whole.
  headsets = {
    ES2004a = [
      "sha256-q7SRdxnG4DOwZvvUALbTf+Rt3WLIm1E/dwFqUfVOKtE="
      "sha256-m+joTk75Pqfu9mlHDNbbAXhW849zIeAFQZmtc5OhGZw="
      "sha256-pPL46n2WXt4sAQ42v8McFMd5LQdBm9W8lRnI3dHIvCg="
      "sha256-Wzz1mBbVFg13/wAxXcf224FsF17bZeDWFpFnn65jNXI="
    ];
    ES2004b = [
      "sha256-gkwn/3pc/yVoz6ec5JO8CntaCc7bZ+QHtcVf0ms6yKQ="
      "sha256-tsgD9KZlukZdXtgeug4Jd9v+JYA7WWWCP/CGPIfXkyU="
      "sha256-rM8WODbc/qtaVwc7EZvnNoQLGGXxU9FlKKZdoS78E1U="
      "sha256-9rfMwo2KgZPs0m8UeYzFxElQra4zW3DRVbqeL0rDhhE="
    ];
    ES2004c = [
      "sha256-TfgbvfejOYqIE+ot3SUeTXBAqQmiWHDF3e9Z7tsIDGY="
      "sha256-Wg9X5nqr3fF15glpYjPxVPejv4jauYcuJXid+B4MU5s="
      "sha256-oAmE5kZTQ3ZatK2jO/7NAEz569Wrzr55LjnrHv3h/b0="
      "sha256-XjszBTxwqeferGIAqWVsbVLRUAWSVxaXmlom8UO1+E8="
    ];
    ES2004d = [
      "sha256-IQBY7ZqQg+cfqmNQVmLWLprk/hDgp9ivYG6pmxPk7pA="
      "sha256-LuEwdVslAbs+iuCFpJH3av9tNLhCTdfbFzUFj50i718="
      "sha256-AGH5KKkpbK4+acMu7dnHUgN6J5qrMpqhb1hjLzbc1B0="
      "sha256-sdrnbDc/Pno3jx5Pg1X31ZMRryB19Ra9Rt3bGOZtCXM="
    ];
    IS1009a = [
      "sha256-Y09CIH5Iiw6rOzSoH/FtVlcF+PxeN758w8O1ZheuMlc="
      "sha256-25jRdd2g0HYTeVxxVmenK5nFNyqr0U7k3LlNH6nCc+4="
      "sha256-nii/1VcnsH1qYCC3vyeX0ROzXGmho60lzEFQvgk3vyg="
      "sha256-egsEGtLyzZrxyPzuCOWY1tiL2Pd6MXTX654oGjDKBBM="
    ];
    IS1009b = [
      "sha256-4x+g5BPmYueHIJP8AGeI9lNO+KCnrqI4f6GuU019Mag="
      "sha256-SyJvLJVSZQ8YnVLPYrEoY3ZM3Uje3aJ/tOjLNEhjrRA="
      "sha256-owGrO+geJJVj6WUY3r2b0xgMozr7w5eRYixkVanLcFA="
      "sha256-13H1e2koECZib05OspBBCZgvp7s8M8rSjfrzSJaqNiQ="
    ];
    IS1009c = [
      "sha256-LQtxOpoQrTs+oXGchFqzdYvgktCc/O1KNxiKUISvQS0="
      "sha256-+VY4yQieBPHFI4h9GKGKYSzHT/54BfugrZ/sqlXr1i0="
      "sha256-Kli0yT802vb9r8P0p/hgILnDx0RbaAStMlQNUFUIH4g="
      "sha256-ByjC5OYSO+AVH0MVMDZUuV4BEyRGVKvsL/HP+14znSQ="
    ];
    IS1009d = [
      "sha256-ZsczFfwj3+Tb8gqmK91j2NA0dXLkhG03CIV8LXdmfe4="
      "sha256-tJE1Y5LZl/btr2u4A+6rtmozYLq6v6OriIVgXLHJgWg="
      "sha256-v8RmH45NbsgnkkEcJovrCgZjzbm5JOzuQ9w4glXO53I="
      "sha256-RRBcZcayFiNoyPMFAp22kT7dJNlittD32T3soQl4tAI="
    ];
    TS3003a = [
      "sha256-PAJ8PMmeQ5qcCFCyLFFIZ08VXzLOF4tDpp1KOb4osXM="
      "sha256-izUm3b27r70oXVLAgyI5XnnjtxXOkNa3SaXXEiQMtR8="
      "sha256-7HaOo90q4aKM44P8NaX2RVaZNBbcKOTS2H6pEW7opcY="
      "sha256-cFW33aesLVpaM257XX5wCSd98hd00qBjPdl3Kwjqqsw="
    ];
    TS3003b = [
      "sha256-K60+SrHA/QRIkdfvCtNoT4NQkfduzK6m6yY2xpe3bJ0="
      "sha256-e3ZYcsuGa4tjhCwb+J4IYUXITcPdG5Uv6Iw4Pwbmf9Y="
      "sha256-aUCFy4zSRQSGno15vlBGnZY+FSz6Sltl9Z5tJlf4n0E="
      "sha256-sQ1Hn71ygxZwycqtx5PwKm5yiA48bPtheoeZgLVLUCM="
    ];
    TS3003c = [
      "sha256-IBHIJieHAW/NWQBk0fHPV7s29YxZaXL/8NCk057qOzM="
      "sha256-lpidQnDRg8o98FUv7VplXuRTeMsgWetTTgwYVJy+XwI="
      "sha256-ABckC7JdgGfAaaGZ+OAXBv4yiObq6auHMkQp0u+icX4="
      "sha256-EhXwIGBL7s5/Pi0OrJyuQ59wu8dJpSCf6pTmWbhRd84="
    ];
    TS3003d = [
      "sha256-uLpInSUtxvfnDRwoEIO9CG3eGQoUaKM+zwkszwFzhQI="
      "sha256-VzgPSqgzvxHj3uJ2SzdIwazYpNTMN/9P8TBpgRA6nHQ="
      "sha256-iyeeBrDCQ7W3e/c4fLb17CkQ73eS6t9iSm9ikrxREJc="
      "sha256-GOqiVYlxL9nB/LxmvKKL8RoCl6UU93zSeBC+ZMUfUoc="
    ];
  };
  # How much of the sound around a speaker's own words stays loud.
  around = 0.3;
  # An ffmpeg filter keeping `speaker`'s headset loud only while the
  # `reference` has them talking, and 30 dB down the rest of the time.
  ownVoice =
    reference: speaker:
    let
      said = lib.filter (line: line != "" && !lib.hasPrefix "#" line) (
        lib.splitString "\n" (builtins.readFile reference)
      );
      fields = map (lib.splitString " ") said;
      theirs = lib.filter (line: lib.elemAt line 2 == speaker) fields;
      seconds = text: builtins.fromJSON text;
      span =
        line:
        "between(t,${toString (seconds (lib.elemAt line 0) - around)},${
          toString (seconds (lib.elemAt line 1) + around)
        })";
      spans = map span theirs;
      # ffmpeg reads a sum of a hundred terms or more as nested too deep
      # and refuses it, as a speaker's through a whole meeting is, so a
      # sum that long is said as a sum of sums of fifty. A shorter one
      # stays as it was, and so does every recording made from it.
      sums = lib.genList (at: "(${lib.concatStringsSep "+" (lib.sublist (at * 50) 50 spans)})") (
        (lib.length spans + 49) / 50
      );
      talking =
        if spans == [ ] then
          "0"
        else if lib.length spans < 100 then
          lib.concatStringsSep "+" spans
        else
          lib.concatStringsSep "+" sums;
    in
    "volume=volume='if(${talking},1,0.0316)':eval=frame";
  headset =
    name: i: hash:
    fetchurl {
      url = lib.concatStrings [
        "https://groups.inf.ed.ac.uk/ami/AMICorpusMirror/amicorpus/"
        "${name}/audio/${name}.Headset-${toString i}.wav"
      ];
      # The mirror answers 503 for minutes at a time and then answers
      # again, so each asks every twenty seconds for a quarter of an hour
      # before it gives up: asked ten times, each wait twice the last,
      # one recording was refused every time while others came between.
      curlOptsList = [
        "--retry"
        "45"
        "--retry-delay"
        "20"
      ];
      inherit hash;
    };
  # Each meeting's recordings, in the speakers' order, and each fetched
  # only once the one before it has been: asked for twenty or so at once,
  # the mirror answered 503 to every fetch for a quarter of an hour and
  # more, where thirty-six asked for one at a time had all come. They
  # wait in one order whoever asks, each series' first meeting and then
  # the rest, so no two are asked for at once however many checks are
  # built together, and the first meetings, all that meetings.nix lays
  # out, wait on none of the rest. What a recording waits for is no part
  # of what it is, so one fetched before stays as it was. A store with
  # none of them fetches all forty-eight whole, 3.0 GB, though only the
  # first meetings are heard past their first ten minutes. Each waits a
  # quarter of an hour at most while the mirror refuses and the whole has
  # no such bound, so a build may sit at its fetches for hours; what
  # came stays in the store for the next try.
  recordings =
    let
      names = lib.attrNames headsets;
      first = lib.filter (lib.hasSuffix "a") names;
      order = first ++ lib.subtractLists first names;
      each = name: lib.imap0 (i: hash: { inherit name i hash; }) headsets.${name};
      wanted = lib.concatMap each order;
      after =
        fetched:
        {
          name,
          i,
          hash,
        }:
        let
          one = headset name i hash;
        in
        fetched
        ++ [
          (
            if fetched == [ ] then
              one
            else
              one.overrideAttrs (_: {
                after = lib.last fetched;
              })
          )
        ];
      inOrder = lib.foldl' after [ ] wanted;
      of = at: lib.sublist (at * lib.length speakers) (lib.length speakers) inOrder;
    in
    lib.listToAttrs (lib.imap0 (at: name: lib.nameValuePair name (of at)) order);
  # The shell that lays the first ten minutes of the meeting `name` out in
  # the folder `into`, by its `reference`: its two sides, its reference, and
  # a line in `sides` naming whose voice, `mine`, is Joel's side; the others'
  # are the far end. Its `headsets` are its recordings, in the speakers'
  # order.
  laid =
    into: reference: name:
    { mine, headsets }:
    let
      voice = lib.listToAttrs (lib.zipListsWith lib.nameValuePair speakers headsets);
      others = lib.remove mine speakers;
      own = speaker: ''
        ffmpeg -loglevel error -i ${voice.${speaker}} -t 600 -af "${ownVoice reference speaker}" \
          -c:a pcm_s16le ${speaker}.wav
      '';
    in
    ''
      ${lib.concatMapStrings own speakers}
      mv ${mine}.wav ${into}/${name}.mine.wav
      # Each voice at its own level, since sox would turn each of three
      # down to a third, and repeatably, since its dither is otherwise
      # seeded anew each run.
      sox -R -m ${lib.concatMapStringsSep " " (speaker: "-v 1 ${speaker}.wav") others} far.wav
      rm ${lib.concatMapStringsSep " " (speaker: "${speaker}.wav") others}
      ffmpeg -loglevel error -i far.wav -c:a libopus -b:a 24k -application voip far.opus
      ffmpeg -loglevel error -i far.opus -ar 16000 -ac 1 -c:a pcm_s16le ${into}/${name}.theirs.wav
      rm far.wav far.opus
      cp ${reference} ${into}/${name}.ref
      echo "${name} ${mine}" >> ${into}/sides
    '';
}
