# The rules the margin's animals' drawings are held to, and how an animal's
# poses are found among the theme's marks, for modules/theme/checks.nix's
# checks that each animal reads as one and for pose-refusals.nix's plants;
# its own file, as it changes only with what a drawing must keep.
{ lib }:
{
  # Whether every pose of one of the margin's animals reads as that one
  # animal (RSCH-20261113-24R2QV's rule 3, with VKCF3Z's c234c1d4): no lit
  # pixel stands alone, a diagonal counting as touching, since a lone pixel
  # at this size reads as dirt, not detail; and each pose's lit pixels are
  # within 15% of its sitting's, so a tuck or a stretch doesn't read as a
  # smaller or bigger animal. Each is held to its own sitting, as a puppy is
  # stockier than the cat. Its strides, in the order it walks them, each
  # step one pair of feet, so its paws are seen walking rather than the
  # animal skidding (Joel, 2026-11-14 17:19: "i always want to see its paws
  # moving when it is walking or running"): around the walk's cycle, from
  # one stride to the next and from the last back to the first, all but the feet on the bottom row
  # and the tail's tip, the top row's last two columns, holds still, and of
  # the feet only the fore half or the hind half changes. Over the whole
  # walk each half changes, since a pair that never steps is being dragged
  # however the other one walks; with feet apart or gathered, that takes
  # four strides or more. Strides are drawn facing left: the fore half is
  # the left one, and the tail's tip is at the top right. What's found, as
  # whether it holds and what it says, for readsAsOne and for the checks
  # showing each fault refused; `walkedFrom` is where the strides were
  # read from, or null where nowhere says, and `glyphs` the drawings,
  # the theme's unless that check plants its own. Given `meant`, the
  # words the animal's poses are picked by (posesOf), each stride drawn
  # must mean them, so rewording what the strides mean fails rather than
  # quietly picking none by meaning.
  # Those are the rules as a drawing of one tone on 8 cells is read, and
  # what the planted faults prove. An animal drawn finer and in shades
  # (animals.nix) says its own shape: every letter but `.` is lit, its
  # outline too; its feet are its bottom `legs` rows, the outline under
  # them among them; its fore pair is the `fore` columns from its left,
  # where the drawing keeps the two pairs apart rather than the middle
  # being it; its tail may move anywhere in a box `tail.rows` by
  # `tail.columns` at its top right; and its poses are `within` that many
  # hundredths of its sitting's, since one seen from the front is lit more
  # than the same animal stretched in a leap. A pose drawn with a thing it
  # wears is `laden` by that thing's pixels, so many more it may be lit by
  # and no fewer, since the thing is none of the animal: a puppy under a
  # bag bigger than a letter is still the one puppy. A pose that is a
  # smaller shape of the animal is `lain` by the pixels fewer it's lit
  # by, so many fewer it may be and no more, named so that the rest
  # keep the one line: a puppy lying flat is the one puppy.
  # An animal whose walk is drawn `whole` is held to another walk's rule
  # in place of the pairs': every drawing of its walk, each stride and the
  # one between it and the next, in the order they're shown, moves its
  # feet from the drawing before, so its paws are still seen walking, and
  # moves what's above them too, its body, head or tail, so no part of it
  # is carried stiff while its legs go (Joel, 2026-12-14: "i want more
  # action in each part of her body, i don't want any part of her to look
  # stiff when she is moving"). Its legs take the walk in turn rather than
  # a pair a stride, as an animal's do, so no pair is asked to hold still
  # and none is called dragged or shuffling.
  poseFaults =
    {
      sitting,
      poses,
      strides,
      walkedFrom,
      meant,
      glyphs ? import ./glyphs.nix { inherit lib; },
      legs ? 1,
      fore ? null,
      tail ? {
        rows = 1;
        columns = 2;
      },
      within ? 15,
      whole ? false,
      laden ? { },
      lain ? { },
    }:
    let
      # The sitting is named among the undrawn when it's missing or misnamed,
      # rather than every pose being called unlike a sitting of nothing, and
      # so is a stride, which is held to the stray and size rules too rather
      # than only being called skidding.
      named = lib.unique (poses ++ strides ++ [ sitting ]);
      px = name: glyphs.${name}.pixels or [ ];
      drawn = lib.filter (name: (glyphs.${name}.pixels or [ ]) != [ ]) named;
      missing = lib.subtractLists drawn named;
      # The columns of a row that are lit.
      isLit = row: x: builtins.substring x 1 row != ".";
      litIn = row: lib.filter (isLit row) (lib.range 0 (lib.stringLength row - 1));
      # Each lit pixel, as its column and row.
      lit = rows: lib.concatLists (lib.imap0 (y: row: map (x: { inherit x y; }) (litIn row)) rows);
      alone =
        cells: at:
        !lib.any (
          other:
          other != at
          && lib.max (other.x - at.x) (at.x - other.x) <= 1
          && lib.max (other.y - at.y) (at.y - other.y) <= 1
        ) cells;
      stray = lib.filter (
        name: lib.any (alone (lit glyphs.${name}.pixels)) (lit glyphs.${name}.pixels)
      ) drawn;
      sat = lib.length (lit (glyphs.${sitting}.pixels or [ ]));
      # Within 15% of sitting's, or as many hundredths as `within` says, in
      # whole pixels: 100 times the gap at most that many times sitting's,
      # a pose laden as many pixels more as it's laden by, and one lain as
      # many fewer.
      unlike = lib.optionals (sat > 0) (
        lib.filter (
          name:
          let
            gap = lib.length (lit glyphs.${name}.pixels) - sat;
          in
          100 * lib.max (gap - (laden.${name} or 0)) (-gap - (lain.${name} or 0)) > within * sat
        ) drawn
      );
      steps = lib.imap0 (i: from: {
        inherit from;
        to = lib.elemAt strides (lib.mod (i + 1) (lib.length strides));
      }) strides;
      # Which halves of the feet's rows, fore and hind, differ between two;
      # on an odd width the middle column is the hind half's, so every
      # column is compared, and where `fore` says how many columns the
      # fore pair has, the rest are the hind's.
      moved =
        a: b:
        let
          width = lib.stringLength (lib.last a);
          half = if fore == null then width / 2 else fore;
          feet =
            rows:
            let
              low = lib.sublist (lib.length rows - legs) legs rows;
            in
            {
              fore = map (builtins.substring 0 half) low;
              hind = map (builtins.substring half (width - half)) low;
            };
        in
        lib.filter (pair: (feet a).${pair} != (feet b).${pair}) [
          "fore"
          "hind"
        ];
      # Why a step skids, or null when it steps one pair; an undrawn stride
      # is said among the undrawn instead.
      why =
        { from, to }:
        let
          a = px from;
          b = px to;
          # A row without the tail's box, where it's one of the box's.
          back =
            y: row:
            if y < tail.rows then builtins.substring 0 (lib.stringLength row - tail.columns) row else row;
          body = rows: lib.imap0 back (lib.take (lib.length rows - legs) rows);
          pairs = lib.length (moved a b);
        in
        if a == [ ] || b == [ ] then
          null
        else if whole then
          let
            feet = rows: lib.sublist (lib.length rows - legs) legs rows;
            above = rows: lib.take (lib.length rows - legs) rows;
          in
          if feet a == feet b then
            "no foot moved"
          else if above a == above b then
            "nothing but its feet moved"
          else
            null
        else if lib.length a != lib.length b || body a != body b then
          "the body moved"
        else if pairs == 2 then
          "both pairs moved"
        else if pairs == 0 then
          "no pair moved"
        else
          null;
      skidding = map (step: "${step.from} to ${step.to}, ${why step}") (
        lib.filter (step: why step != null) steps
      );
      stepping = pair: lib.any (step: lib.elem pair (moved (px step.from) (px step.to))) steps;
      # A walk with no skid nor shuffle alternates its pairs, so both step:
      # a pair never stepping comes only beside one of those, and is said
      # for what it tells of the walk rather than to fail one they pass.
      dragged = lib.optionals (!whole && strides != [ ] && lib.all (name: px name != [ ]) strides) (
        lib.filter (pair: !stepping pair) [
          "fore"
          "hind"
        ]
      );
      # Each pair steps in its turn, the two alternating as the cat's walk
      # does: a pair stepping twice running shuffles, though each step
      # moves one.
      paired = map (step: moved (px step.from) (px step.to)) steps;
      shuffling = lib.optionals (!whole && lib.all (name: px name != [ ]) strides) (
        map
          (
            i:
            let
              step = lib.elemAt steps i;
            in
            "${step.from} to ${step.to}, the ${lib.head (lib.elemAt paired i)} pair again"
          )
          (
            lib.filter (
              i:
              let
                was = lib.elemAt paired (lib.mod (i + lib.length steps - 1) (lib.length steps));
              in
              lib.length was == 1 && was == lib.elemAt paired i
            ) (lib.range 0 (lib.length steps - 1))
          )
      );
      meansOtherwise = stride: (glyphs.${stride}.means or null) != meant;
      unmeant = lib.optionals (meant != null) (
        lib.filter (stride: lib.elem stride drawn && meansOtherwise stride) strides
      );
      # The words they must mean as well, as the strides' marks in
      # glyphs.nix say them.
      meantSaid = "meant otherwise than ${builtins.toJSON meant} ${builtins.toJSON unmeant}";
      readFrom = lib.optionalString (walkedFrom != null) " read from ${walkedFrom}";
    in
    {
      ok =
        lib.all (found: found == [ ]) [
          stray
          unlike
          skidding
          shuffling
          dragged
          missing
          unmeant
        ]
        && strides != [ ];
      said = lib.concatStringsSep ", " (
        [
          "stray ${builtins.toJSON stray}"
          "unlike ${builtins.toJSON unlike}"
          "skidding ${builtins.toJSON skidding}"
          "shuffling ${builtins.toJSON shuffling}"
          "never stepping ${builtins.toJSON dragged}"
          "undrawn ${builtins.toJSON missing}"
        ]
        ++ lib.optional (meant != null) meantSaid
        # Where they came from, so a pose failing on a change to the code
        # it's walked by says so.
        ++ lib.optional (strides == [ ] || walkedFrom != null) (
          (if strides == [ ] then "no strides" else "strides") + readFrom
        )
      );
    };

  # An animal's poses: its sitting and every mark drawn as its sitting's or
  # a stride's glyph, named for it when it has a name of its own, or meant
  # as one of its poses in the words its strides mean (poseFaults), so a
  # pose added for it can't skip its rules, nor one drawn in a glyph of
  # its own meant so, nor every pose but its sitting when the sitting's
  # glyph alone changes, nor every pose but its strides when theirs does.
  # One in a glyph of its own whose meaning alone is reworded drops out,
  # which only a list of its poses by name would see.
  posesOf =
    {
      sitting,
      strides,
      named,
      meant,
      glyphs ? import ./glyphs.nix { inherit lib; },
    }:
    let
      its = lib.filter (glyph: glyph != null) (
        map (name: glyphs.${name}.glyph or null) ([ sitting ] ++ strides)
      );
    in
    lib.attrNames (
      lib.filterAttrs (
        name: mark:
        let
          drawnAs = lib.elem (mark.glyph or null) its;
          namedFor = named != null && lib.hasPrefix named name;
          meantFor = meant != null && (mark.means or null) == meant;
        in
        name == sitting || drawnAs || namedFor || meantFor
      ) glyphs
    );
}
