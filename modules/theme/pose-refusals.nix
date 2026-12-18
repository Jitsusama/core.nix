# The margin's animals' pose rules shown refusing what they're for as well as
# passing, for modules/theme/checks.nix's check that every pose fault is
# refused; its own file, as it changes only with the faults planted for them.
# The reader of the cat's walk is shown refusing in walk-refusals.nix.
{
  lib,
  poseFaults,
  posesOf,
}:
let
  # The cat's sitting and strides as they're drawn today, copied and read
  # from nothing else, so a cat redrawn or renamed fails its own pose check
  # rather than these plants, which are made from them.
  theirs = lib.mapAttrs (_: pixels: { inherit pixels; }) {
    nothingHere = [
      "#...#..."
      "#####..."
      "#.#.#..."
      "#####..."
      ".###...."
      "#####..#"
      "#####..#"
      "#######."
    ];
    walkingA = [
      ".......#"
      "#.#...#."
      "###...#."
      "#.#####."
      "#######."
      ".######."
      ".#...#.."
      "#.#.#.#."
    ];
    walkingB = [
      "......#."
      "#.#...#."
      "###...#."
      "#.#####."
      "#######."
      ".######."
      ".#...#.."
      "##..##.."
    ];
    walkingC = [
      "......#."
      "#.#...#."
      "###...#."
      "#.#####."
      "#######."
      ".######."
      ".#...#.."
      "##..#.#."
    ];
    walkingD = [
      ".......#"
      "#.#...#."
      "###...#."
      "#.#####."
      "#######."
      ".######."
      ".#...#.."
      "#.#.##.."
    ];
  };
  # The cat's walk as it's drawn, so the planted poses are held to it
  # whether or not its code is read.
  drawnWalk = [
    "walkingA"
    "walkingC"
    "walkingB"
    "walkingD"
  ];
  rows = theirs.nothingHere.pixels;
  # The sitting cat, 37 pixels, with a pixel lit alone at its top right;
  # with six of its bottom row's seven gone, over 15% fewer, or five,
  # under it; and with its top four rows filled and a pixel by them, six
  # more, over 15% more, or its top three, five more, under it.
  filled = lib.genList (_: "#####...") 5;
  # A row with column `x` lit if it wasn't, or unlit if it was.
  flip =
    x: row:
    builtins.substring 0 x row
    + (if builtins.substring x 1 row == "#" then "." else "#")
    + builtins.substring (x + 1) 8 row;
  # A stride with the pixel at row `y`, column `x` flipped.
  flipped =
    pose: y: x:
    let
      moved = at: row: if at == y then flip x row else row;
    in
    lib.imap0 moved theirs.${pose}.pixels;
  small = lib.take 4 filled;
  # Stride A with its feet's row drawn as `row`.
  feet = row: lib.init theirs.walkingA.pixels ++ [ row ];
  # Stride A cut to an odd width, seven columns.
  odd = map (row: builtins.substring 0 7 row) theirs.walkingA.pixels;
  planted = theirs // {
    # Stride C with a pixel of its body moved: on its top row by the
    # tail's tip, on the row below, high in it, or just above its feet.
    topped.pixels = flipped "walkingC" 0 5;
    necked.pixels = flipped "walkingC" 1 3;
    shifted.pixels = flipped "walkingC" 3 1;
    edged.pixels = flipped "walkingC" 3 7;
    raised.pixels = flipped "walkingC" 6 2;
    # Stride C with only its tail's tip moved, a pixel along the top
    # row's last two columns, which no body rule reads.
    tippedC.pixels = flipped "walkingC" 0 7;
    # Stride C with a pixel lit at its second row's end, beside its tail:
    # its body's, unless its tail's box is said two rows by three.
    tailed.pixels = flipped "walkingC" 1 7;
    # The sitting drawn in a shade's letter rather than ink's, as lit as
    # it was.
    shaded.pixels = map (builtins.replaceStrings [ "#" ] [ "=" ]) rows;
    # Stride A with one foot moved, either side of the feet's middle,
    # and on an odd width with its middle column's or its last moved,
    # both the hind half's.
    foreFoot.pixels = flipped "walkingA" 7 3;
    hindFoot.pixels = flipped "walkingA" 7 4;
    # Stride A with that foot moved and a pixel of its body too, as a
    # walk drawn whole moves from one drawing to the next.
    strode.pixels = lib.imap0 (y: row: if y == 3 then flip 1 row else row) (flipped "walkingA" 7 3);
    # Stride A's feet stepping fore, hind, fore, hind and fore again,
    # back to A, so the walk shuffles only across its end.
    wrapB.pixels = feet "#.###.#.";
    wrapC.pixels = feet "#.##..#.";
    wrapD.pixels = feet "####..#.";
    wrapE.pixels = feet "#####.#.";
    oddA.pixels = odd;
    oddB.pixels = lib.init odd ++ [ (flip 3 (lib.last odd)) ];
    oddC.pixels = lib.init odd ++ [ (flip 6 (lib.last odd)) ];
    # The sitting with a pixel joined to the rest by a corner alone.
    cornered.pixels = lib.imap0 (y: row: if y == 4 then flip 5 row else row) rows;
    # A sitting of 20, and 3 more or fewer, 15% on the line, or 4; and
    # one of 13, and 2 more or fewer, just past it.
    small.pixels = small;
    atLine.pixels = small ++ [ "###....." ];
    pastLine.pixels = small ++ [ "####...." ];
    underAt.pixels = lib.take 3 filled ++ [ "##......" ];
    underPast.pixels = lib.take 3 filled ++ [ "#......." ];
    tight.pixels = lib.take 2 filled ++ [ "###....." ];
    justPast.pixels = lib.take 3 filled;
    justShort.pixels = lib.take 2 filled ++ [ "#......." ];
    strayed.pixels = [ "${builtins.substring 0 7 (lib.head rows)}#" ] ++ lib.tail rows;
    # A pixel two cells from the rest, no nearer.
    reached.pixels = [ "${builtins.substring 0 6 (lib.head rows)}#." ] ++ lib.tail rows;
    shrunk.pixels = lib.init rows ++ [ "#......." ];
    trimmed.pixels = lib.init rows ++ [ "##......" ];
    grown.pixels = lib.take 4 filled ++ [ "####...." ] ++ lib.drop 5 rows;
    fuller.pixels = lib.take 3 filled ++ lib.drop 3 rows;
  };
  plantedFaults =
    pose:
    poseFaults {
      sitting = "nothingHere";
      poses = [ pose ];
      strides = drawnWalk;
      walkedFrom = null;
      meant = null;
      glyphs = planted;
    };
  shown = [
    {
      pose = "strayed";
      reason = "stray [\"strayed\"]";
    }
    {
      pose = "reached";
      reason = "stray [\"reached\"]";
    }
    {
      pose = "shrunk";
      reason = "unlike [\"shrunk\"]";
    }
    {
      pose = "grown";
      reason = "unlike [\"grown\"]";
    }
  ];
  unshown =
    lib.filter (
      one: (plantedFaults one.pose).ok || !lib.hasInfix one.reason (plantedFaults one.pose).said
    ) shown
    ++ lib.optional (!(plantedFaults "trimmed").ok) {
      pose = "trimmed";
      reason = "trimmed, just under 15% fewer, held as one";
    }
    ++ lib.optional (!(plantedFaults "fuller").ok) {
      pose = "fuller";
      reason = "fuller, just under 15% more, held as one";
    };
  said =
    strides:
    poseFaults {
      sitting = "nothingHere";
      poses = [ "nothingHere" ];
      walkedFrom = "here";
      meant = null;
      glyphs = planted;
      inherit strides;
    };
  # Each rule at its edge, so a rule loosened or tightened by a pixel,
  # or a name it reads dropped, fails: on a sitting of 20, a pose 15%
  # more held and one past it refused, and on one of 13, a pose 15.4%
  # more refused, as no 16% would; a misnamed sitting said undrawn,
  # rather than every pose unlike it, and a pose listed but undrawn, as a
  # leap's tuck taken out would be, said so; a stride no pose lists
  # still held to the stray and size rules; and a stride meant otherwise
  # than the words its animal's poses are picked by refused for it alone,
  # the same strides all meant so held, all meant alike but not as asked
  # refused, a sitting meant otherwise held, and an undrawn one said
  # undrawn rather than meant otherwise.
  sized = poseFaults {
    sitting = "small";
    walkedFrom = null;
    poses = [
      "atLine"
      "pastLine"
      "underAt"
      "underPast"
    ];
    strides = drawnWalk;
    meant = null;
    glyphs = planted;
  };
  # The same four, the two past the line each laden by a pixel: the one
  # lit more is held by it, the one lit less refused as before.
  sizedLaden = poseFaults {
    sitting = "small";
    walkedFrom = null;
    poses = [
      "atLine"
      "pastLine"
      "underAt"
      "underPast"
    ];
    strides = drawnWalk;
    meant = null;
    glyphs = planted;
    laden = {
      pastLine = 1;
      underPast = 1;
    };
  };
  # The same four, the two past the line each lain by a pixel: the one
  # lit less is held by it, the one lit more refused as before.
  sizedLain = poseFaults {
    sitting = "small";
    walkedFrom = null;
    poses = [
      "atLine"
      "pastLine"
      "underAt"
      "underPast"
    ];
    strides = drawnWalk;
    meant = null;
    glyphs = planted;
    lain = {
      pastLine = 1;
      underPast = 1;
    };
  };
  sizedTight = poseFaults {
    sitting = "tight";
    walkedFrom = null;
    poses = [
      "justPast"
      "justShort"
    ];
    strides = drawnWalk;
    meant = null;
    glyphs = planted;
  };
  misnamed = poseFaults {
    sitting = "nothingHer";
    walkedFrom = null;
    poses = [ "walkingA" ];
    strides = drawnWalk;
    meant = null;
    glyphs = planted;
  };
  untucked = poseFaults {
    walkedFrom = null;
    sitting = "nothingHere";
    poses = [
      "nothingHere"
      "tucked"
    ];
    strides = drawnWalk;
    meant = null;
    glyphs = planted;
  };
  unlisted = poseFaults {
    walkedFrom = null;
    sitting = "nothingHere";
    poses = [ "nothingHere" ];
    strides = drawnWalk ++ [
      "strayed"
      "shrunk"
    ];
    meant = null;
    glyphs = planted;
  };
  # The rules as an animal drawn finer says its shape to them, on the same
  # copies: its legs two rows, its fore pair three columns, its tail's box
  # two rows by three columns and its poses within 40% of its sitting, so
  # a rule that reads the bottom row, the middle, the tip's two pixels or
  # 15% whatever it's told fails here.
  finer =
    strides: poses:
    poseFaults {
      sitting = "nothingHere";
      walkedFrom = null;
      meant = null;
      glyphs = planted;
      legs = 2;
      fore = 3;
      tail = {
        rows = 2;
        columns = 3;
      };
      within = 40;
      inherit strides poses;
    };
  finerRaised = finer [ "walkingC" "raised" ] [ "nothingHere" ];
  finerFoot = finer [ "walkingA" "foreFoot" ] [ "nothingHere" ];
  finerTailed = finer [ "walkingA" "tailed" "walkingB" "walkingD" ] [ "nothingHere" ];
  finerShrunk = finer drawnWalk [ "shrunk" ];
  # The rule a walk drawn whole is held to, on the same copies: each
  # drawing moves its feet and what's above them from the one before.
  wholly =
    strides:
    poseFaults {
      sitting = "nothingHere";
      poses = [ "nothingHere" ];
      walkedFrom = null;
      meant = null;
      glyphs = planted;
      whole = true;
      inherit strides;
    };
  whollyStrode = wholly [
    "walkingA"
    "strode"
  ];
  whollyStiff = wholly [
    "walkingA"
    "foreFoot"
  ];
  whollySkidding = wholly [
    "walkingC"
    "shifted"
  ];
  whollyPairs = wholly drawnWalk;
  # The words the planted strides mean unless a plant says otherwise.
  ownPose = "its own pose";
  meantAs =
    {
      otherwise,
      strides,
      meant ? ownPose,
    }:
    poseFaults {
      sitting = "nothingHere";
      poses = [ "nothingHere" ];
      walkedFrom = null;
      inherit strides meant;
      glyphs = lib.mapAttrs (
        name: mark: mark // { means = if name == otherwise then "another's" else ownPose; }
      ) planted;
    };
  meaning = meantAs {
    otherwise = "walkingC";
    strides = drawnWalk;
  };
  allMeant = meantAs {
    otherwise = null;
    strides = drawnWalk;
  };
  meantUndrawn = meantAs {
    otherwise = null;
    strides = drawnWalk ++ [ "unseen" ];
  };
  # The same strides, every one agreeing, held to words none of them mean,
  # so a rule weighing the strides against each other rather than against
  # `meant` fails.
  meantElse = meantAs {
    otherwise = null;
    strides = drawnWalk;
    meant = "another's";
  };
  # The sitting meant otherwise, as a pose other than a stride may be, so a
  # rule holding every pose to `meant` rather than the strides alone fails.
  sittingElse = meantAs {
    otherwise = "nothingHere";
    strides = drawnWalk;
  };
  # What poseFaults says of the strides meant otherwise than `meant`.
  meantOtherwise =
    meant: strides: "meant otherwise than ${builtins.toJSON meant} ${builtins.toJSON strides}";
  edges = [
    {
      faults = finerRaised;
      reason = "a pixel moved on the row above the feet, a step of the fore pair where legs are two rows";
      holds =
        !lib.hasInfix "the body moved" finerRaised.said
        && lib.hasInfix "walkingC to raised, the fore pair again" finerRaised.said;
    }
    {
      faults = said [
        "walkingC"
        "raised"
      ];
      reason = "the same pixel, the body moved where legs are the bottom row";
      holds =
        lib.hasInfix "walkingC to raised, the body moved"
          (said [
            "walkingC"
            "raised"
          ]).said;
    }
    {
      faults = whollyStrode;
      reason = "a walk drawn whole, its feet and its body moved each drawing, held";
      holds = whollyStrode.ok;
    }
    {
      faults = whollyStiff;
      reason = "a walk drawn whole with only a foot moved, refused as stiff";
      holds =
        !whollyStiff.ok && lib.hasInfix "walkingA to foreFoot, nothing but its feet moved" whollyStiff.said;
    }
    {
      faults = whollySkidding;
      reason = "a walk drawn whole with only its body moved, refused as no foot moved";
      holds = !whollySkidding.ok && lib.hasInfix "walkingC to shifted, no foot moved" whollySkidding.said;
    }
    {
      faults = whollyPairs;
      reason = "the pairs' walk, its body still, refused where a walk is drawn whole";
      holds = !whollyPairs.ok && lib.hasInfix "nothing but its feet moved" whollyPairs.said;
    }
    {
      faults = finerFoot;
      reason = "a foot in the fourth column, the hind pair's where the fore pair has three";
      holds = lib.hasInfix "walkingA to foreFoot, the hind pair again" finerFoot.said;
    }
    {
      faults = finerTailed;
      reason = "a pixel moved in a tail's box of two rows by three, held";
      holds = finerTailed.ok;
    }
    {
      faults = said [
        "walkingA"
        "tailed"
        "walkingB"
        "walkingD"
      ];
      reason = "the same pixel, the body moved where the tail's box is its tip";
      holds =
        lib.hasInfix "walkingA to tailed, the body moved"
          (said [
            "walkingA"
            "tailed"
            "walkingB"
            "walkingD"
          ]).said;
    }
    {
      faults = finerShrunk;
      reason = "shrunk, over 15% fewer, held where its poses are within 40%";
      holds = finerShrunk.ok;
    }
    {
      faults = plantedFaults "shaded";
      reason = "a sitting drawn in a shade's letter, as lit as in ink's, held as one";
      holds = (plantedFaults "shaded").ok;
    }
    {
      faults = meaning;
      reason = "walkingC, a stride meant otherwise, refused for it alone";
      holds = !meaning.ok && lib.hasInfix (meantOtherwise ownPose [ "walkingC" ]) meaning.said;
    }
    {
      faults = allMeant;
      reason = "the same strides, every one meant as its poses are, held";
      holds = allMeant.ok && lib.hasInfix (meantOtherwise ownPose [ ]) allMeant.said;
    }
    {
      faults = meantUndrawn;
      reason = "an undrawn stride said undrawn, not meant otherwise";
      holds =
        !meantUndrawn.ok
        && lib.hasInfix ''undrawn ["unseen"]'' meantUndrawn.said
        && lib.hasInfix (meantOtherwise ownPose [ ]) meantUndrawn.said;
    }
    {
      faults = meantElse;
      reason = "the same strides, all meant alike but not as asked, each refused";
      holds = !meantElse.ok && lib.hasInfix (meantOtherwise "another's" drawnWalk) meantElse.said;
    }
    {
      faults = sittingElse;
      reason = "the sitting meant otherwise than its strides, held";
      holds = sittingElse.ok && lib.hasInfix (meantOtherwise ownPose [ ]) sittingElse.said;
    }
    {
      faults = sized;
      reason = "atLine and underAt, 15% off, held, and pastLine and underPast refused";
      holds =
        let
          refusing = builtins.match ''.*unlike \["pastLine","underPast"[],].*'' sized.said != null;
          holding = !lib.hasInfix ''"atLine"'' sized.said && !lib.hasInfix "underAt" sized.said;
        in
        refusing && holding;
    }
    {
      faults = sizedLaden;
      reason = "pastLine laden by the pixel it's past by held, and underPast, laden too, refused";
      holds =
        builtins.match ''.*unlike \["underPast"[],].*'' sizedLaden.said != null
        && !lib.hasInfix ''"pastLine"'' sizedLaden.said;
    }
    {
      faults = sizedLain;
      reason = "underPast lain by the pixel it's under by held, and pastLine, lain too, refused";
      holds =
        builtins.match ''.*unlike \["pastLine"[],].*'' sizedLain.said != null
        && !lib.hasInfix ''"underPast"'' sizedLain.said;
    }
    {
      faults = sizedTight;
      reason = "justPast and justShort, 2 more and fewer than a sitting of 13, refused";
      holds = builtins.match ''.*unlike \["justPast","justShort"[],].*'' sizedTight.said != null;
    }
    {
      faults = misnamed;
      reason = "a misnamed sitting said undrawn, and nothing unlike it";
      holds =
        let
          saying = text: lib.hasInfix text misnamed.said;
        in
        saying ''undrawn ["nothingHer"]'' && saying "unlike []";
    }
    {
      faults = untucked;
      reason = "tucked, listed but undrawn, said undrawn";
      holds = lib.hasInfix ''undrawn ["tucked"]'' untucked.said;
    }
    {
      faults = unlisted;
      reason = "a stride no pose lists held to the stray and size rules";
      holds =
        lib.hasInfix ''stray ["strayed"]'' unlisted.said
        && builtins.match ''.*unlike \[[^]]*"shrunk".*'' unlisted.said != null;
    }
    {
      faults = plantedFaults "cornered";
      reason = "cornered, a pixel joined by a corner, held as one";
      holds = (plantedFaults "cornered").ok;
    }
    {
      faults = said tipped;
      reason = "tippedC, its tail's tip alone moved, held as stepping";
      holds = (said tipped).ok;
    }
  ];
  # A sitting, a stride and marks drawn as either's glyph, named for the
  # animal or meant as its poses are its poses, and no other mark: not one
  # with the name inside its own, nor one meant otherwise in another
  # glyph, nor one drawn as no glyph but a sitting drawn so, even when the
  # sitting or a stride isn't drawn at all.
  markedAs = glyph: { inherit glyph; };
  marks = {
    sat = markedAs "s";
    strode = markedAs "w";
    asSitting = markedAs "s";
    asStride = markedAs "w";
    petNamed = markedAs "x";
    other = markedAs "x";
    carpet = markedAs "x";
    bare = { };
    unmarked = { };
    ownMeant = {
      glyph = "m";
      means = "its own pose";
    };
    otherMeant = {
      glyph = "m";
      means = "another's";
    };
  };
  picked =
    sitting: named:
    posesOf {
      inherit sitting;
      strides = [ "strode" ];
      glyphs = marks;
      meant = null;
      inherit named;
    };
  picks = [
    {
      found = posesOf {
        sitting = "sat";
        strides = [ "strode" ];
        glyphs = marks;
        named = null;
        meant = "its own pose";
      };
      wanted = [
        "asSitting"
        "asStride"
        "ownMeant"
        "sat"
        "strode"
      ];
    }
    {
      found = picked "sat" "pet";
      wanted = [
        "asSitting"
        "asStride"
        "petNamed"
        "sat"
        "strode"
      ];
    }
    {
      found = picked "sat" null;
      wanted = [
        "asSitting"
        "asStride"
        "sat"
        "strode"
      ];
    }
    {
      found = picked "bare" null;
      wanted = [
        "asStride"
        "bare"
        "strode"
      ];
    }
    {
      found = posesOf {
        sitting = "gone";
        strides = [
          "strode"
          "absent"
        ];
        glyphs = marks;
        named = null;
        meant = null;
      };
      wanted = [
        "asStride"
        "strode"
      ];
    }
  ];
  tipped = [
    "walkingA"
    "tippedC"
    "walkingB"
    "walkingD"
  ];
  # A walk is refused when the pose rules refuse its strides, by its reason.
  refused = walk: !(said walk.strides).ok && lib.hasInfix walk.reason (said walk.strides).said;
  strideWalks = [
    {
      strides = [
        "walkingA"
        "walkingB"
        "walkingC"
        "walkingD"
      ];
      reason = "walkingA to walkingB, both pairs moved";
    }
    {
      strides = [ "walkingA" ];
      reason = "walkingA to walkingA, no pair moved";
    }
    {
      strides = [
        "walkingA"
        "walkingC"
      ];
      reason = "never stepping [\"hind\"]";
    }
    {
      strides = [
        "nothingHere"
        "walkingA"
      ];
      reason = "nothingHere to walkingA, the body moved";
    }
    {
      strides = [
        "walkingA"
        "topped"
      ];
      reason = "walkingA to topped, the body moved";
    }
    {
      strides = [
        "walkingA"
        "necked"
      ];
      reason = "walkingA to necked, the body moved";
    }
    {
      strides = [
        "walkingA"
        "shifted"
      ];
      reason = "walkingA to shifted, the body moved";
    }
    # One foot moved each way, so the fore half is the first four
    # columns, and the hind the rest.
    {
      strides = [
        "walkingA"
        "foreFoot"
      ];
      reason = "never stepping [\"hind\"]";
    }
    {
      strides = [
        "walkingA"
        "hindFoot"
      ];
      reason = "never stepping [\"fore\"]";
    }
    {
      strides = [
        "walkingA"
        "edged"
      ];
      reason = "walkingA to edged, the body moved";
    }
    {
      strides = [
        "walkingA"
        "raised"
      ];
      reason = "walkingA to raised, the body moved";
    }
    {
      strides = [
        "walkingA"
        "walkingZ"
      ];
      reason = "undrawn [\"walkingZ\"]";
    }
    # The fore pair stepping twice, then the hind: each step moves one
    # pair, and each pair steps, but out of turn.
    {
      strides = [
        "walkingA"
        "walkingC"
        "walkingA"
        "walkingD"
      ];
      reason = "walkingC to walkingA, the fore pair again";
    }
    {
      strides = [
        "walkingA"
        "wrapB"
        "wrapC"
        "wrapD"
        "wrapE"
      ];
      reason = "walkingA to wrapB, the fore pair again";
    }
    {
      strides = [ ];
      reason = "no strides";
    }
    {
      strides = [
        "oddA"
        "oddB"
      ];
      reason = "never stepping [\"fore\"]";
    }
    {
      strides = [
        "oddA"
        "oddC"
      ];
      reason = "never stepping [\"fore\"]";
    }
  ];
in
{
  inherit drawnWalk;
  poses =
    map (walk: "${walk.reason}, said ${(said walk.strides).said}") (
      lib.filter (walk: !refused walk) strideWalks
    )
    ++ map (one: "${one.reason}, said ${(plantedFaults one.pose).said}") unshown
    ++ map (one: "${one.reason}, said ${one.faults.said}") (lib.filter (one: !one.holds) edges)
    ++ map (one: "poses ${builtins.toJSON one.wanted}, found ${builtins.toJSON one.found}") (
      lib.filter (one: one.found != one.wanted) picks
    );
}
