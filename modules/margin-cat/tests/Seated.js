// What the cat's cases share, kept once so no two files' can drift apart: the cat as the cases
// of its plays and the puppy's visits set it down, and whether a frame of a walk has her in a
// window's face. the-margin-cat-sits-above-its-column copies it beside them.
.pragma library
.import "MarginCat.js" as MarginCat
.import "MarginCatDrawings.js" as Drawings

// A small cat, 8 cells of 1 across where the theme's is 16, sitting at 100, 20 on a window
// across the whole of a screen 1,000 by 600 with nothing to keep off, thinking 200 ms, with
// `more` over any of that.
function sat(more) {
    return Object.assign({
        seat: { x: 100, y: 20 }, column: { left: 0, top: 30, width: 1000 }, across: 1000,
        height: 600, keeps: [], cell: 1, wide: 8, tall: 8, pause: 200
    }, more ?? {});
}

// Whether `one`, a frame of a walk (Paths.frame), is her in a drawing set against a window's
// corner, planted where the drawing says and not where her way has her: crouched at a top's
// edge or bent over it, or stepping down off a side onto the ledge beside it.
function cornered(one) {
    return one.planted === true;
}

// Her drawing in `one`, a frame of a walk, mirrored and turned as the screen draws it.
function drawnIn(one) {
    const mirrored = MarginCat.turned(Drawings.poses[one.drawing], one.facing);
    return MarginCat.quartered(mirrored, one.turn);
}

// Where the middle of her ink is in `one`, a frame of a walk, her square `wide` across: the
// mean of her drawing's lit pixels, on the screen.
function middle(one, wide) {
    const drawn = drawnIn(one);
    const lit = [];
    drawn.forEach((row, r) => {
        row.split("").forEach((ink, c) => {
            if (ink !== ".") {
                lit.push([c + 0.5, r + 0.5]);
            }
        });
    });
    const cell = wide / drawn.length / lit.length;
    const sum = axis => lit.reduce((all, at) => all + at[axis], 0);
    return { x: one.x + sum(0) * cell, y: one.y + sum(1) * cell };
}

// Whether `one`, a frame of a walk, has her in the face of `box` ({ left, top, width, height }),
// her square `wide` across: by her square, more than half a pixel into it. Set against a
// window's corner (cornered) her square is over the window's by design, so there it's by her
// ink: any lit pixel of her drawing, mirrored and turned as the screen draws it, whose middle
// is in the box.
function faced(one, box, wide) {
    const [across, down] = [one.x - box.left, one.y - box.top];
    if (!cornered(one)) {
        return across < box.width - 0.5 && across + wide > 0.5 && down < box.height - 0.5
            && down + wide > 0.5;
    }
    const drawn = drawnIn(one);
    const lit = drawn.length / wide;
    const within = (from, over, far) => from + over / lit > 0 && from + over / lit < far;
    return drawn.some((row, r) => within(down, r + 0.5, box.height)
        && row.split("").some((ink, c) => ink !== "." && within(across, c + 0.5, box.width)));
}
