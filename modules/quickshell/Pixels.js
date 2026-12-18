// How a pixel drawing of the theme's (jitsusama.theme.marks' `pixels`: the
// margin's animals, the things beside them and the empty places' cat) is
// laid on a screen: as runs of inked cells, each cell a whole number of the
// screen's own pixels, so its edges are as sharp at 1.5 as at 2 rather than
// blurred across a pixel's split. Used by PixelMark.qml, by the margin and
// by the margin's cat, whose changing drawings PixelCells.qml keeps laid.
.pragma library

// The inked cells of `rows` drawn in shades, each cell a letter naming its
// shade (Theme.tone, or Theme.made for a made thing) and . clear: as runs
// along each row of one shade, where it starts, which row, how many cells
// across and its shade's letter as `tone`. One run a row's stretch of a
// shade, so a drawing is a few hundred rectangles at the most.
function toned(rows) {
    const found = [];
    rows.forEach((row, line) => {
        let start = 0;
        for (let x = 1; x <= row.length; x++) {
            if (x < row.length && row[x] === row[start]) {
                continue;
            }
            if (row[start] !== ".") {
                found.push({ x: start, y: line, across: x - start, tone: row[start] });
            }
            start = x;
        }
    });
    return found;
}

// How many drawings a thing that changes drawing keeps laid
// (PixelCells.qml): a stride of the cat's walk is eight and the puppy's
// trot four, so a walk shows each from a place it's already laid in, and
// a dozen drawings of a few hundred rectangles each is all it holds.
const KEPT = 12;

// Which place shows the drawing named `key`, among the places whose
// drawings `keys` names, each last shown at its turn in `used`: the one
// that holds it already, so showing it again lays nothing; else a place
// never used; else, with all KEPT in use, the one shown longest ago,
// whose drawing gives way.
function kept(keys, used, key) {
    const held = keys.indexOf(key);
    if (held >= 0) {
        return held;
    }
    if (keys.length < KEPT) {
        return keys.length;
    }
    return used.indexOf(used.reduce((least, turn) => Math.min(least, turn)));
}

// How many of the screen's pixels a cell takes, for a drawing `cells`
// across standing about `size` logical pixels at `ratio` device pixels to
// one: the nearest whole number, never none, so every cell is the same.
function cell(size, cells, ratio) {
    return Math.max(1, Math.round((size * ratio) / cells));
}

// About how tall the margin's cat sits in a gap between windows of `gap`
// logical pixels, seven eighths of it (modules/margin-cat/MarginCat.js's
// STANDS), for the empty places to draw her at the size she is there.
function sits(gap) {
    return (gap * 7) / 8;
}

// How far to move something at `at` logical pixels so it starts on one of
// the screen's pixels at `ratio`: at 1.5 a logical pixel is a pixel and a
// half, so a drawing at an odd one would split every edge.
function snap(at, ratio) {
    return Math.round(at * ratio) / ratio - at;
}
