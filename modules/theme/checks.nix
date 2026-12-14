# The checks of theme, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
  holds,
  lib,
  onLinux,
  pkgs,
  self,
  workstation,
  ...
}:
let
  # What a pose must keep and which marks are an animal's poses (pose-rules.nix).
  inherit (import ./pose-rules.nix { inherit lib; }) poseFaults posesOf;

  # Whether every pose of one of the margin's animals reads as that one
  # animal, by poseFaults, its poses found by posesOf by its `named` and
  # by the `meant` its strides are held to, with `also` those named
  # outright. Each is asked for, `named` as null where the animal has no
  # name of its own and `also` empty where it has no such poses, and
  # `meant` must be words, so a live check that stops passing one fails to
  # evaluate rather than quietly holding its poses to fewer rules. poseFaults
  # and posesOf ask for theirs too, so dropping one on the way fails the
  # same. Its shape is asked for as well (`legs`, `fore`, `tail` and
  # `within`, as poseFaults reads them), so an animal redrawn says where
  # its feet and tail now are rather than being read as 8 cells, and
  # whether its walk is drawn `whole`, every part of it moving, or a
  # pair of feet a stride.
  readsAsOne =
    {
      check,
      animal,
      sitting,
      strides,
      walkedFrom,
      meant,
      named,
      also,
      legs,
      fore,
      tail,
      within,
      whole,
    }:
    assert lib.assertMsg (lib.isString meant) "${check}: meant must be the words its poses mean";
    let
      found = poseFaults {
        inherit
          sitting
          strides
          walkedFrom
          meant
          legs
          fore
          tail
          within
          whole
          ;
        poses = lib.unique (
          posesOf {
            inherit
              sitting
              strides
              named
              meant
              ;
          }
          ++ also
        );
      };
    in
    holds check "The ${animal}'s poses must read as one ${animal}: ${found.said}." found.ok;

  # The walk the cat's code takes, read from the code that walks it, so its
  # check proves the walk that's drawn rather than a copy (walk-read.nix
  # says how, and what it can't see).
  walkRead = import ./walk-read.nix { inherit lib; };
  catWays = walkRead (builtins.readFile ../margin-cat/MarginCatWays.js);
  catWalk = catWays.walk;
  catWalkedFrom =
    "STRIDING's WALKS in modules/margin-cat/MarginCatWays.js"
    + lib.optionalString (catWays.faults != [ ]) (
      ", which wanted " + lib.concatStringsSep ", " catWays.faults
    );
  # Where the puppy's feet and tail are in its drawings (animals.nix), for
  # the pairs' walk's rule: it's drawn 24 square in the middle of a square
  # of 32, eight rows clear above it and four columns either side, so its
  # legs and the outline under them are the bottom 7 rows, the fore pair
  # and its outline keep to the 19 columns at the left, 15 of its own, and
  # the hind pair to the rest, and its tail sways within the top 13 rows'
  # last 10 columns, 5 by 6 of its own.
  puppyShape = {
    legs = 7;
    fore = 19;
    tail = {
      rows = 13;
      columns = 10;
    };
  };
  # And the cat's, whose walk is drawn whole: her legs and the outline
  # under them are the bottom 6 rows of her 32. Nothing of her is asked to
  # hold still, so her fore pair's columns and her tail's box are unread.
  catShape = {
    legs = 6;
    fore = null;
    tail = {
      rows = 0;
      columns = 0;
    };
  };
  # Her walk as it's drawn, eight drawings: each stride her code steps by
  # and, after it, the drawing between it and the next, named for it
  # (modules/margin-cat/MarginCatPosed.js's ON and stepsOn).
  catWalkDrawn = lib.concatMap (stride: [
    stride
    "${stride}On"
  ]) catWalk;
  # Her gallop as her code turns it: the drawings RUNNING lists in
  # modules/margin-cat/MarginCatRuns.js, read from its one line there, so
  # the gallop's check holds the drawings she runs in rather than a copy.
  # Only that line as it's written is read, quoted words with a comma and
  # a space between; written any other way, or twice, it reads as no
  # gallop, which the check refuses as it would one undrawn.
  catGallop =
    let
      listed = lib.concatMap (
        line:
        let
          found = builtins.match ''const RUNNING = \[(("[A-Za-z]+"(, )?)+)];'' line;
        in
        lib.optional (found != null) (lib.head found)
      ) (lib.splitString "\n" (builtins.readFile ../margin-cat/MarginCatRuns.js));
    in
    lib.optionals (lib.length listed == 1) (
      map (lib.replaceStrings [ "\"" ] [ "" ]) (lib.splitString ", " (lib.head listed))
    );
  # The pose rules, and the reader of the cat's walk, each shown refusing
  # what it's for as well as passing, for the two checks that say so.
  refusals = import ./pose-refusals.nix { inherit lib poseFaults posesOf; };
  walkRefusals = import ./walk-refusals.nix { inherit lib walkRead; };
  # The margin's animals' drawings by name, each list in the order names
  # sort: the cat's poses, the puppy's, the yarn's and the string's, said
  # once for the check that each shares one meaning and the one that each
  # is drawn.
  catPoses = [
    "batting"
    "battingLeft"
    "blinking"
    "curled"
    "earFlick"
    "falling"
    "grooming"
    "leaning"
    "leaningLeft"
    "leaping"
    "licking"
    "lookingAbout"
    "lookingOut"
    "pouncing"
    "runningA"
    "runningB"
    "runningC"
    "runningD"
    "scratchingA"
    "scratchingB"
    "scruffed"
    "sitting"
    "standing"
    "stretching"
    "stretchingA"
    "stretchingB"
    "stretchingDeep"
    "tailSwish"
    "tucked"
    "walkingA"
    "walkingAOn"
    "walkingB"
    "walkingBOn"
    "walkingC"
    "walkingCOn"
    "walkingD"
    "walkingDOn"
    "washing"
    "yawning"
  ];
  puppyPoses = [
    "puppyBowing"
    "puppyCarrying"
    "puppySitting"
    "puppyWaiting"
    "puppyWalkingA"
    "puppyWalkingB"
    "puppyWalkingC"
    "puppyWalkingD"
  ];
  yarnDrawings = [
    "yarn"
    "yarnRollingA"
    "yarnRollingB"
  ];
  stringDrawings = [
    "string"
    "stringWigglingA"
    "stringWigglingB"
  ];
  # The marks drawn as a made thing standing in the gap's corner
  # (things.nix), for the check that each is drawn and the one that they
  # stand one height. The letter lies beside the cat instead.
  cornerThings = [
    "call"
    "camera"
    "low"
    "markedAway"
    "quiet"
    "recording"
    "sharing"
  ];

in
{
  # Most of the icon font's marks lie past U+FFFF, which a single JSON escape
  # can't reach: written as one, U+F075D read as U+F075 and a stray "d".
  marks-past-the-basic-plane =
    let
      nerd = import ./nerd.nix { inherit lib; };
    in
    holds "marks-past-the-basic-plane" "A mark past U+FFFF came out as two characters." (
      nerd "f075d" != nerd "f075" + "d" && builtins.stringLength (nerd "f075d") == 4
    );

  # No two marks share a glyph unless they mean one thing, so a mark never
  # asks Joel to remember which of two meanings it has here (Joel, 2026-11-07:
  # "icon pairs: we need them to be obvious and not require memory"). Heat
  # and temperature both say how hot, so they share the thermometer, and the
  # margin's cat's own poses are all the margin's cat, so they share the paw,
  # as its yarn's drawings, lying and rolling, are all its yarn, and the
  # margin's puppy's poses are all the puppy, sharing the dog glyph.
  each-mark-means-one-thing =
    let
      glyphs = import ./glyphs.nix { inherit lib; };
      oneMeaning = [
        catPoses
        puppyPoses
        [
          "heat"
          "temperature"
        ]
        yarnDrawings
        stringDrawings
      ];
      sharing = lib.filter (names: lib.length names > 1) (
        lib.attrValues (lib.groupBy (name: glyphs.${name}.glyph) (lib.attrNames glyphs))
      );
      twoMeanings = lib.filter (names: !lib.elem (lib.sort lib.lessThan names) oneMeaning) sharing;
    in
    holds "each-mark-means-one-thing"
      "These marks share a glyph but mean different things: ${builtins.toJSON twoMeanings}."
      (twoMeanings == [ ]);

  # Every mark drawn in pixels where a glyph would stand (the empty places'
  # cat) stands as level as a glyph does (docs/design.md, Marks one
  # height): square, its ink touching its top and bottom rows, and centred
  # across to within a cell. The margin's cat, its puppy and its yarn stand
  # in the gap rather than in a line of type, where what they share is the
  # ground: each is drawn in the sitting cat's own square of pixels and
  # stands on its bottom row, the cat's ground line, however low it lies
  # or far it leans, so a pose crouched, stretched or mid-leap isn't made
  # to touch the top or sit in the middle. The made things beside them
  # stand on that ground too. The three empty places' marks, the margin's
  # cat's and puppy's poses named below, the cat's yarn, the corner's
  # things and the letter are drawn, so it can't pass on none.
  every-pixel-mark-stands-level =
    let
      glyphs = import ./glyphs.nix { inherit lib; };
      drawn = lib.filterAttrs (_: mark: (mark.pixels or [ ]) != [ ]) glyphs;
      # Where along a row its ink is.
      inked =
        row: lib.filter (at: builtins.substring at 1 row != ".") (lib.range 0 (lib.stringLength row - 1));
      level =
        rows:
        let
          cells = lib.length rows;
          across = lib.concatMap inked rows;
          left = lib.foldl' lib.min cells across;
          right = cells - 1 - lib.foldl' lib.max 0 across;
        in
        lib.all (row: lib.stringLength row == cells) rows
        && inked (lib.head rows) != [ ]
        && inked (lib.last rows) != [ ]
        && lib.max left right - lib.min left right <= 1;
      grounded =
        rows:
        let
          cells = lib.length glyphs.sitting.pixels;
        in
        lib.length rows == cells
        && lib.all (row: lib.stringLength row == cells) rows
        && inked (lib.last rows) != [ ];
      inType = [
        "forYouEmpty"
        "nothingFound"
        "nothingHere"
      ];
      stands = name: if lib.elem name inType then level else grounded;
      crooked = lib.attrNames (lib.filterAttrs (name: mark: !stands name mark.pixels) drawn);
      missing = lib.filter (name: !(drawn ? ${name})) (
        inType ++ catPoses ++ puppyPoses ++ yarnDrawings ++ stringDrawings ++ cornerThings ++ [ "letter" ]
      );
      said = "crooked ${builtins.toJSON crooked}, undrawn ${builtins.toJSON missing}";
    in
    holds "every-pixel-mark-stands-level" "Pixel marks must stand level or on their ground: ${said}." (
      crooked == [ ] && missing == [ ]
    );

  # What stands in the gap's corner stands one height (docs/design.md,
  # Marks one height): each thing's ink begins on its eleventh row and it
  # stands on its last (every-pixel-mark-stands-level), 22 rows of the
  # animals' 32, so a row of them is level whichever are true. And every
  # made thing, the letter too, is drawn only in letters the shell has a
  # shade for (modules/quickshell/home.nix's `made`), since one it has
  # none for would be drawn in the voice, as an animal. Read from the
  # drawings themselves (things.nix), so one added there is held whether or
  # not anybody names it here.
  every-corner-thing-stands-one-height =
    let
      things = import ./things.nix;
      cells = lib.stringToCharacters;
      known = cells ".#=@+'o!vw";
      clear = row: lib.all (cell: cell == ".") (cells row);
      above = rows: lib.lists.findFirstIndex (row: !clear row) null rows;
      uneven = lib.attrNames (lib.filterAttrs (name: rows: name != "letter" && above rows != 10) things);
      unknown = lib.attrNames (
        lib.filterAttrs (
          _: rows: !lib.all (row: lib.all (cell: lib.elem cell known) (cells row)) rows
        ) things
      );
      said = "another height ${builtins.toJSON uneven}, a letter with no shade ${builtins.toJSON unknown}";
    in
    holds "every-corner-thing-stands-one-height"
      "The corner's things must stand 22 rows tall in shades the shell knows: ${said}."
      (uneven == [ ] && unknown == [ ]);

  # Every pose of the margin's cat reads as the same cat (readsAsOne), its
  # poses all drawn as its sitting's glyph or its paw or meant as its own
  # (posesOf), so they're held whether or not its walk is read. A leap's
  # rise, tuck and fall are named as well, so they're held to its rules
  # whatever glyph or meaning they're drawn with, and one taken out is
  # said undrawn here, by the cat's own check, as every fall can take the
  # last.
  every-cat-pose-reads-as-one-cat = readsAsOne {
    check = "every-cat-pose-reads-as-one-cat";
    animal = "cat";
    sitting = "sitting";
    strides = catWalkDrawn;
    walkedFrom = catWalkedFrom;
    meant = "the margin's cat, in one of its own poses";
    named = null;
    also = [
      "leaping"
      "tucked"
      "falling"
    ];
    inherit (catShape) legs fore tail;
    whole = true;
    # Its sitting faces him, lit across its whole face and chest, where a
    # leap is the same cat stretched thin in profile, and tucked in the
    # air it's smaller still: 385 pixels to sitting's 598.
    within = 40;
  };

  # Every drawing of the cat's gallop moves all of her, as her walk's must
  # (Joel, 2026-12-14: "i don't want any part of her to look stiff when
  # she is moving", and of her run, "even then i want it to look nicer"):
  # round the four her code turns (catGallop) and back to the first, each
  # moves her feet from the one before and what's above them too, by the
  # rule a walk drawn whole is held to (pose-rules.nix), which the pose
  # faults' check shows refusing a drawing that moves only its feet or
  # none. It says nothing of how far each part moves, nor that a run
  # looks nice, which his eye says.
  every-drawing-of-the-cats-gallop-moves-her =
    let
      found = poseFaults {
        sitting = "sitting";
        poses = [ ];
        strides = catGallop;
        walkedFrom = "RUNNING in modules/margin-cat/MarginCatRuns.js";
        meant = "the margin's cat, in one of its own poses";
        inherit (catShape) legs fore tail;
        within = 40;
        whole = true;
      };
    in
    holds "every-drawing-of-the-cats-gallop-moves-her"
      "The cat's gallop must move all of her in each drawing: ${found.said}."
      found.ok;

  # Every pose of the margin's puppy reads as the same puppy (readsAsOne),
  # held to its own sitting, as the cat's are to the cat's, its poses every
  # mark named or meant for it as well (posesOf), its bow named as the
  # cat's leap is, so it's said undrawn if taken out. Its strides are drawn
  # for the cat's walk, so they're the cat's, read from the cat's code and
  # each named for the puppy, as runningA would be puppyRunningA, rather
  # than a copy that could drift.
  every-puppy-pose-reads-as-one-puppy =
    let
      asPuppy =
        pose:
        "puppy"
        + lib.toUpper (builtins.substring 0 1 pose)
        + builtins.substring 1 (lib.stringLength pose) pose;
    in
    readsAsOne {
      check = "every-puppy-pose-reads-as-one-puppy";
      animal = "puppy";
      sitting = "puppySitting";
      walkedFrom = catWalkedFrom;
      strides = map asPuppy catWalk;
      meant = "the margin's puppy, in one of its own poses";
      named = "puppy";
      also = [ "puppyBowing" ];
      inherit (puppyShape) legs fore tail;
      whole = false;
      within = 15;
    };

  # The pose rules refuse what they're for: the cat's own strides out of
  # order, alone, with a pair never stepping, a pair stepping twice
  # running, across the walk's end too, after a pose that isn't a stride,
  # undrawn, and none at all, each by its reason; a stride planted with
  # its body moved on its top row, the row below, its middle or the row
  # above its feet, and held with only its tail's tip moved; a foot moved
  # either side of the feet's middle, on an odd width in its middle and
  # its last column; a pose planted with a pixel two cells from the rest
  # refused, and one joined by a corner held; on the cat's sitting of 37,
  # just under 15% fewer or more held and just over refused, on one of 20,
  # 15% held and past it refused, and on one of 13, 2 more or fewer
  # refused; a sitting misnamed, or a pose listed but undrawn, said
  # undrawn; a stride no pose lists held to the stray and size rules, and
  # one meant otherwise than its animal's poses are picked by refused,
  # the same strides all meant so held, all meant alike but not as asked
  # refused, a sitting meant otherwise held, and an undrawn one said
  # undrawn rather than meant otherwise; and the shape a finer animal
  # says read rather than 8 cells': a pixel above the feet a step where
  # its legs are two rows, a foot the hind pair's where the fore pair has
  # three columns, a pixel by the tail held where its box is two rows by
  # three, a pose 16% smaller held where they're within 40%, each the
  # body's or refused when unsaid, and a sitting in a shade's letter as
  # lit as in ink's;
  # all planted on copies of the cat's own drawings; and an animal's poses
  # found by its glyphs, the start of its name and what a mark means,
  # though a sitting or stride is undrawn, and no mark meant otherwise nor
  # drawn as no glyph beside a sitting drawn so (refusals).
  every-pose-fault-is-refused =
    let
      # Each on a line of its own, as it says itself, rather than as JSON,
      # whose escaped quotes would bury what each one read.
      unrefused = lib.concatMapStrings (one: "\n  ${one}") refusals.poses;
      must = "Every pose fault must be refused by its reason";
      also = "its near misses held and its poses found";
    in
    holds "every-pose-fault-is-refused" "${must}, ${also}; these weren't:${unrefused}" (
      refusals.poses == [ ]
    );

  # The cat's walk is read only from its frozen lists: its code read as no
  # walk, by the rule it breaks, when WALKS holds anything but frozen
  # quoted words or either is declared again, though as its walk when
  # they're only spaced, quoted or commented otherwise, a long comment too,
  # or read where it's used, and past a copy commented out (walkRefusals); the
  # forms walk-read.nix says it doesn't see pass unseen.
  the-cats-walk-is-read-only-from-its-lists =
    let
      check = "the-cats-walk-is-read-only-from-its-lists";
      whole = walkRefusals.reread == refusals.drawnWalk;
      # Only the half that failed is said, so a failing half never comes
      # beside the other's passing report as though it were a fault too.
      failed =
        lib.optionals (walkRefusals.code != [ ]) (
          map (one: "not refused or read as meant: ${one}") walkRefusals.code
        )
        ++ lib.optional (!whole) (
          "spaced otherwise, it read ${builtins.toJSON walkRefusals.reread}, wanted "
          + "${builtins.toJSON refusals.drawnWalk}, for want of ${walkRefusals.rereadSaid}"
        );
    in
    holds check (
      "The cat's walk must be read only from its frozen lists, and whole however it's "
      + "spaced:${lib.concatMapStrings (one: "\n  ${one}") failed}"
    ) (walkRefusals.code == [ ] && whole);

  # A theme that draws text too faint to read doesn't build, by WCAG's ratio
  # or by APCA's lightness contrast. WCAG's black on white is 21:1, and
  # #777777 on white just misses 4.5:1; Osaka Jade's own muted, at 2.90:1, is
  # the faint text it was made to catch. APCA's black on white is Lc 106.0
  # and white on black 107.9, its own reference values; Osaka Jade's old
  # text, parchment, passes 4.5:1 yet is Lc 67.6, too dim for body text. A
  # terminal's page clear by a tenth draws Osaka Jade's words at Lc 74.9 over
  # a picture that gets as light as white, where 0.92 keeps 76.0; over the
  # lightest its own woods get, the 0.88 it ships with keeps 75.6 and 0.86
  # falls to 74.7; and with no picture it clears nothing and is refused
  # nothing. Dark words on a light page are dimmed by the picture's darkest
  # and not by its lightest, and a page more than whole is refused by name.
  a-faint-theme-is-refused =
    let
      contrast = import ./contrast.nix { inherit lib; };
      apca = import ./apca.nix { inherit lib; };
      refusedOf =
        theme:
        map (check: check.message) (
          lib.filter (check: !check.assertion)
            (account (bareNixos [
              {
                home-manager.users.someone = {
                  imports = [ ./home.nix ];
                  jitsusama.theme = theme;
                };
              }
            ])).assertions
        );
      refused = colours: refusedOf { inherit colours; };
      tooClear = refusedOf {
        window.opacity = "0.9";
        wallpaper.lightest = "#ffffff";
      };
      tooClearOverWoods = refusedOf { window.opacity = "0.86"; };
      clearOverNothing = refusedOf {
        window.opacity = "0.9";
        wallpaper.desktop = null;
      };
      clearAndLight = refusedOf {
        window.opacity = "0.5";
        terminal = {
          background = "#ffffff";
          foreground = "#000000";
        };
      };
      tooWhole = refusedOf { window.opacity = "1.5"; };
      # Words that pass 4.5:1 on the page and are Lc 67.6 there are held
      # through a page that clears, and aren't through one that's whole.
      clearAndDim = refusedOf { terminal.foreground = "#C1C497"; };
      wholeAndDim = refusedOf {
        window.opacity = "1";
        terminal.foreground = "#C1C497";
      };
      words = "terminal foreground on a page letting the picture's";
      faint = refused { muted = "#53685B"; };
      dim = refused { text = "#C1C497"; };
      faintMark = refused { person = "#D2689C"; };
      # Reads on the ground but not on a selected row, as floating surfaces
      # draw one.
      faintSelected = refused { person = "#D77AA8"; };
      # A warning's and an alert's marks are held as every mark is, Osaka
      # Jade's old red among them, so a problem never reads fainter than
      # the rows around it.
      faintAlert = refused { alert = "#FF5345"; };
      faintWarning = refused { warning = "#FF5345"; };
    in
    holds "a-faint-theme-is-refused" "A faint theme wasn't refused, or one that reads was." (
      contrast.show (contrast.ratio "#000000" "#ffffff") == "21.00"
      && contrast.show (contrast.ratio "#777777" "#ffffff") == "4.47"
      && lib.any (lib.hasInfix "muted on background: 2.90:1") faint
      && apca.show (apca.lc "#000000" "#ffffff") == "106.0"
      && apca.show (apca.lc "#ffffff" "#000000") == "107.9"
      && apca.lc "#ffffff" "#000000" < 0
      && lib.any (lib.hasInfix "text on background: Lc 67.6, under 75") dim
      && lib.any (lib.hasInfix "person on background: Lc 39.5, under 45") faintMark
      && lib.any (lib.hasInfix "person on a selected row: Lc 42.1, under 45") faintSelected
      && !lib.any (lib.hasInfix "person on background") faintSelected
      && lib.any (lib.hasInfix "alert on background: Lc 42.5, under 45") faintAlert
      && lib.any (lib.hasInfix "alert on a selected row: Lc 39.2, under 45") faintAlert
      && lib.any (lib.hasInfix "warning on a selected row: Lc 39.2, under 45") faintWarning
      && lib.any (lib.hasInfix "${words} lightest (#ffffff) through: Lc 74.9, under 75") tooClear
      && !lib.any (lib.hasInfix "${words} darkest") tooClear
      && lib.any (lib.hasInfix "says, 0.9 here: nearer 1 it clears less") tooClear
      && lib.any (lib.hasInfix "${words} lightest (#dcc58a) through: Lc 74.7, under 75") tooClearOverWoods
      && !lib.any (lib.hasInfix "nearer 1") dim
      && lib.any (lib.hasInfix "${words} lightest (#dcc58a) through") clearAndDim
      && wholeAndDim == [ ]
      && clearOverNothing == [ ]
      && lib.any (lib.hasInfix "${words} darkest (#090f0d) through") clearAndLight
      && !lib.any (lib.hasInfix "${words} lightest") clearAndLight
      && lib.any (lib.hasInfix "window.opacity is 1.5: a page is whole at 1") tooWhole
      && !lib.any (lib.hasInfix "letting") tooWhole
      && refused { } == [ ]
    );

  # The picture behind the desktop holds nothing lighter or darker, in red,
  # green or blue, than the theme says it does. A terminal's words are held
  # through its page over those two colours (colour.nix), which holds them
  # over every part of the picture only while that's so.
  the-picture-is-within-its-ends =
    let
      check = "the-picture-is-within-its-ends";
      inherit ((account workstation).jitsusama.theme) wallpaper;
      picture =
        if lib.hasPrefix "/" wallpaper.desktop then
          wallpaper.desktop
        else
          "${self.inputs.wallpapers}/${wallpaper.desktop}";
      channels =
        colour:
        lib.concatMapStringsSep " " (
          index: toString (lib.fromHexString (builtins.substring (1 + index * 2) 2 colour))
        ) (lib.range 0 2);
      least = "%[fx:round(255*minima.r)] %[fx:round(255*minima.g)] %[fx:round(255*minima.b)]";
      most = "%[fx:round(255*maxima.r)] %[fx:round(255*maxima.g)] %[fx:round(255*maxima.b)]";
    in
    if wallpaper.desktop == null then
      holds check "" true
    else
      pkgs.runCommandLocal check { nativeBuildInputs = [ pkgs.imagemagick ]; } ''
        read -r r g b R G B < <(magick ${picture} -alpha off -format '${least} ${most}\n' info:)
        read -r dr dg db <<< '${channels wallpaper.darkest}'
        read -r lr lg lb <<< '${channels wallpaper.lightest}'
        past=
        if [ "$R" -gt "$lr" ] || [ "$G" -gt "$lg" ] || [ "$B" -gt "$lb" ]; then
          past+="its most red, green and blue are $R $G $B, past the $lr $lg $lb of "
          past+="wallpaper.lightest, ${wallpaper.lightest}. "
        fi
        if [ "$r" -lt "$dr" ] || [ "$g" -lt "$dg" ] || [ "$b" -lt "$db" ]; then
          past+="its least red, green and blue are $r $g $b, past the $dr $dg $db of "
          past+="wallpaper.darkest, ${wallpaper.darkest}. "
        fi
        if [ -n "$past" ]; then
          echo "The desktop's picture, ${wallpaper.desktop}, isn't within what the theme says: $past"
          echo "A terminal's words are held through its page over those two, so say the picture's own."
          exit 1
        fi
        touch $out
      '';

  # A number the theme gives is one JSON reads, which is how every number
  # of it is read: a whole part with no zero leading it, then at most one
  # point with digits after.
  a-number-is-one-json-reads =
    let
      inherit
        (import ./shared.nix {
          inherit lib;
          cfg.file = ./osaka-jade.toml;
        })
        number
        ;
      read = [
        "0"
        "0.92"
        "1"
        "12"
        "10.5"
        "1.05"
      ];
      unread = [
        "00"
        "00.92"
        "012"
        "01.5"
        ".5"
        "1."
        "1.5.2"
        "-1"
        ""
      ];
    in
    holds "a-number-is-one-json-reads" "A number JSON can't read was taken, or one it reads refused." (
      lib.all number.check read
      && lib.all (one: (builtins.tryEval (builtins.fromJSON one)).success) read
      && !lib.any number.check unread
    );

  # Claude Code's theme is drawn from the machine's, every colour a hex one
  # its format reads, and a diff's tint sits between the background and the
  # colour it's a tint of.
  claude-wears-the-theme =
    let
      home = account workstation;
      theme = builtins.fromJSON home.home.file.".claude/themes/jitsusama.json".text;
      colours = lib.attrValues theme.overrides;
      mix = import ./mix.nix { inherit lib; };
    in
    holds "claude-wears-the-theme" "Claude Code's theme isn't the machine's, or mixes wrong." (
      theme.overrides.text == home.jitsusama.theme.colours.text
      && lib.all (colour: builtins.match "#[0-9a-fA-F]{6}" colour != null) colours
      && mix 0.5 "#000000" "#ffffff" == "#808080"
      && mix 0.25 "#ff0000" "#000000" == "#400000"
    );

  # A program reading theme.json draws a mark the shell turns the way the
  # shell does, so it must be told which turn: the down triangle is the
  # triangle turned, and drawn bare it reads as pointing up. Every other mark
  # says it isn't turned rather than leaving the reader to guess.
  theme-json-says-which-marks-turn =
    let
      home = account workstation;
      inherit ((builtins.fromJSON home.xdg.configFile."jitsusama/theme.json".text)) marks;
      turned = lib.attrNames (lib.filterAttrs (_: mark: mark.turned or null == true) marks);
      unsaid = toString (lib.length (lib.attrNames (lib.filterAttrs (_: m: !(m ? turned)) marks)));
    in
    holds "theme-json-says-which-marks-turn"
      "theme.json turns ${builtins.toJSON turned}, and says nothing of ${unsaid} marks."
      (turned == [ "shapeDownTriangle" ] && unsaid == "0");
}
# What follows runs the Linux workstation's own programs, which a Mac can't run.
// onLinux {
  # Picking another theme changes everything the account draws: the desktop
  # rendered in Flexoki Light keeps none of Osaka Jade's colours anywhere in
  # its files, so no surface was left behind in the old one. The design
  # document installed for agents beside the aesthetic skill is passed over:
  # it describes themes, Osaka Jade among them, and draws nothing. So are the
  # web-design skill's examples, which describe sites drawn in it, and the
  # web kit's theme.css, which carries the dark look beside the light one on
  # purpose, for a site's reader to choose; the-web-kit-carries-the-theme
  # proves its own side follows the machine's theme. gh's markdown style is
  # read too, though no home file holds it: glamour finds it by the session
  # variable naming it. Flexoki Light has no picture behind the desktop, so
  # its terminal's page is whole, where Osaka Jade's lets its picture through.
  a-theme-changes-everything =
    let
      osakaJade = (builtins.fromTOML (builtins.readFile ./osaka-jade.toml)).palette;
      machine = bareNixos [
        self.nixosModules.workstation
        self.nixosModules.graphical
        { home-manager.users.someone.jitsusama.theme.name = "flexoki-light"; }
      ];
      home = account machine;
      colours = pkgs.writeText "osaka-jade-colours" (lib.concatLines (lib.attrValues osakaJade));
      page = home.xdg.configFile."kitty/theme.conf".source;
      # Said where the page isn't whole; a Flexoki Light that gained a picture
      # would say it too, and this would want a theme without one.
      clear = "Flexoki Light has no desktop picture, and its terminal's page isn't whole.";
    in
    pkgs.runCommandLocal "a-theme-changes-everything" { nativeBuildInputs = [ pkgs.ripgrep ]; } ''
      test ${lib.escapeShellArg home.jitsusama.theme.colours.background} = '#FFFCF0'
      grep -qx 'background_opacity 1' ${page} || { echo ${lib.escapeShellArg clear}; exit 1; }
      $BASH ${./a-theme-changes-everything-test.sh} ${./a-theme-changes-everything.sh} ${colours}
      $BASH ${./a-theme-changes-everything.sh} ${colours} \
        ${home.home-files}/ ${home.home.sessionVariables.GLAMOUR_STYLE}
      touch $out
    '';

  # The web kit a site copies holds every role of both looks at the theme's
  # own values, the machine's in its own scheme and core's other theme in the
  # other, so a site that names the properties can never drift from the
  # theme as the hand-copied sites did; and it sends a first view's three
  # faces, the upright, the italic a heading's turn draws and the mono, in
  # under 350 KB, the budget the web-design skill sets, so cutting them can't
  # silently grow back to the 1.5 MB of whole font files. Every type step
  # starts at 12 px or more, and code, keycaps and samples set in small text
  # do too, so a small step on an interface's 15 px body can't fall back to
  # the 11.76 px forage drew.
  the-web-kit-carries-the-theme =
    let
      home = account workstation;
      kit = home.xdg.dataFile."jitsusama/web".source;
      flexoki =
        let
          theme = builtins.fromTOML (builtins.readFile ./flexoki-light.toml);
        in
        lib.mapAttrs (_: pigment: theme.palette.${pigment}) theme.colours;
      declares =
        colours:
        lib.concatMapStringsSep " " (
          role: lib.escapeShellArg "--${lib.replaceStrings [ "_" ] [ "-" ] role}: ${colours.${role}};"
        ) (lib.attrNames colours);
    in
    pkgs.runCommandLocal "the-web-kit-carries-the-theme" { } ''
      dark=$(sed -n '/^:root,$/,/^}/p' ${kit}/theme.css)
      light=$(sed -n '/^:root\[data-theme="light"\] {$/,/^}/p' ${kit}/theme.css)
      for line in ${declares home.jitsusama.theme.colours}; do
        grep -qF -- "$line" <<<"$dark" || { echo "The dark look lacks $line"; exit 1; }
      done
      for line in ${declares flexoki}; do
        grep -qF -- "$line" <<<"$light" || { echo "The light look lacks $line"; exit 1; }
      done
      first=$(( $(stat -c %s ${kit}/fonts/fraunces.woff2) \
        + $(stat -c %s ${kit}/fonts/fraunces-italic.woff2) \
        + $(stat -c %s ${kit}/fonts/monaspace.woff2) ))
      if [ "$first" -gt 358400 ]; then
        echo "A first view's faces come to $first bytes, past 350 KB."
        exit 1
      fi
      # grep counts none with a failure, which would end the build unsaid.
      steps=$(grep -c -- '--step-[a-z0-9-]*: clamp(' ${kit}/theme.css || true)
      held=$(grep -c -- '--step-[a-z0-9-]*: clamp(max(12px, ' ${kit}/theme.css || true)
      if [ "$steps" -eq 0 ] || [ "$held" -ne "$steps" ]; then
        echo "Only $held of theme.css's $steps type steps start at 12 px or more."
        exit 1
      fi
      grep -qF 'font-size: max(0.85em, 12px);' ${kit}/base.css \
        || { echo "base.css lets code, keycaps and samples go under 12 px."; exit 1; }
      touch $out
    '';

  # The kit's mono is a Modified Version of Monaspace, whose licence
  # reserves Monaspace and its five subfamilies' names (web/reserved-mono.nix),
  # so both of the kit's cuts are read back: each is named Site Mono and
  # spells none of the six outside the copyright, trademark, makers,
  # description and licence, in any case, and its sheet names no face by one,
  # in a font-family or in --mono. Each of the five faces, cut upright and
  # slanted as the kit cuts them and renamed, keeps those records as
  # released and spells its PostScript names without a space. On Neon, a
  # read-back refuses the face as released, and a rename that would leave a
  # name behind or names another face is refused, each by its message. The
  # cut's faulty flags are refused on a face that isn't there, which proves
  # they are refused before the font is read.
  the-web-kit-names-no-reserved-face =
    let
      kit = (account workstation).xdg.dataFile."jitsusama/web".source;
      python = pkgs.python3.withPackages (packages: [
        packages.fonttools
        packages.brotli
      ]);
      faces = "${pkgs.monaspace}/share/fonts/truetype";
      reserved = lib.concatStringsSep "," (import ./web/reserved-mono.nix);
    in
    pkgs.runCommandLocal "the-web-kit-names-no-reserved-face" { } ''
      $BASH ${./the-web-kit-names-no-reserved-face.sh} ${python}/bin/python3 ${./web/fonts.py} \
        ${./the-web-kit-keeps-its-records.py} ${kit} ${lib.escapeShellArg faces} \
        ${lib.escapeShellArg reserved}
      touch $out
    '';
}
