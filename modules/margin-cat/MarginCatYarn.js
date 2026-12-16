// The margin cat's ball of yarn where it leaves the ground, and where its
// thread lies (MarginCatGames.js rolls it and plays the cat beside it).
// Joel, 2026-12-16: "the ball of yarn should drop down from above and then
// when knocked off the side it should unravel and disappear off the edge of
// the window down to the bottom of the screen where it disappears", and "i
// see things like balls and butterflies disappearing at a window edge
// instead of a screen edge". So it's drawn over the whole screen, never
// only within a room: it drops in from over the screen's top and bounces
// to rest, wound, with no thread lying. Sent off, the cat's paw keeps the
// thread's end where she pinned the ball, and the ball pays its thread out
// as it rolls to its window's side, tips over the corner and falls down
// that side to under the screen's bottom, unwinding as it falls; then she
// lets the end go and the thread runs after it, along the top and down the
// side. Where its window's side is off the screen it rolls off the screen's
// edge instead, and its thread after it. Each stretch of that is a track
// for Games.frame, a beat of the cat's each. Imported as Yarn.
.pragma library

// How fast it falls, in the cat's cells a ms each ms; how high each bounce
// of its landing goes, in cells; and how long it takes to tip over its
// window's corner, and how far down that brings it, in cells: as far as
// its art is across by half.
const FALLS = 0.001;
const BOUNCES = [6, 2];
const TIPS = { ms: 200, down: 4 };
// Sent off it rolls for at least so long, and no longer however far its
// window's side is; between, as long as a roll setting off at a fifth of
// a cell a ms and slowing to a stop takes.
const ROLLS = { least: 1400, most: 3000, fastest: 0.2 };
// Let go, its thread runs after it so many cells a ms, taking no less and
// no more than these in ms.
const SLIPS = { pace: 2.5, least: 300, most: 900 };
// Its drawing's pixels across its square; how far in from the square's
// side the wound ball's art stands, and how thick its thread is, in them.
const ACROSS = 32;
const INSET = 8;
const THICK = 3;
// Its drawings as it unwinds, by the theme's names, wound still and then
// smaller each, with how far in from its square's side and down from its
// top each one's art stands, in its pixels: it hangs against its window's
// side by its thread, which meets it a little under its top (MEETS).
const UNWINDS = [{ pose: "yarn", inset: INSET, top: 16 },
    { pose: "yarnUnwindingA", inset: 10, top: 20 },
    { pose: "yarnUnwindingB", inset: 11, top: 23 },
    { pose: "yarnUnwindingC", inset: 13, top: 26 }];
const MEETS = 3;

// How long a fall of `cells` from rest takes, in ms.
function fallsIn(cells) {
    return Math.sqrt((2 * Math.max(0, cells)) / FALLS);
}

// Dropping in to lie with its left at `x`, as the cat sits at `at` (as
// Games.play takes it): from wholly over the screen's top straight down
// to the ground the cat sits on, then each bounce of BOUNCES, lower each
// time. Each a beat's `ms` and its `track`.
function dropsIn(x, at) {
    const high = at.seat.y + at.tall;
    const lies = air => ({ from: x, to: x, air });
    return [{ ms: fallsIn(high / at.cell), track: lies({ from: -high, to: 0 }) }]
        .concat(BOUNCES.map(cells => (
            { ms: 2 * fallsIn(cells), track: lies({ hops: cells * at.cell }) })));
}

// Sent off the way `dir` from where it lies with its left at `from`, as
// the cat sits at `at`, her paw on its thread's end where its middle was:
// it rolls to its window's side, slowing to a stop with its middle over
// the corner; tips over, quickening, till it's clear of the side; falls
// down beside it to under the screen's bottom, unwinding; and its thread,
// let go, runs after it. Where that side is at the screen's edge or past
// it, it rolls off the screen instead and its thread runs after it along
// the top. Each a beat's `ms` and its `track`, the last the thread's alone.
function sentOff(from, dir, at) {
    const c = at.cell;
    const side = at.column ? at.column.left + (dir > 0 ? at.column.width : 0)
        : dir > 0 ? at.across : 0;
    const off = dir > 0 ? side >= at.across : side <= 0;
    const ground = at.seat.y + at.tall;
    const fine = at.wide / ACROSS;
    const thread = { held: from + at.wide / 2, half: at.wide / 2, y: at.seat.y, ground,
        corner: off ? null : side + (dir * THICK * fine) / 2, end: side + dir * THICK * fine,
        floor: at.height, cell: c };
    const rolls = to => ({ ms: Math.min(ROLLS.most,
        Math.max(ROLLS.least, (2 * Math.abs(to - from)) / c / ROLLS.fastest)),
    track: { from, to, thread } });
    const slips = (x, along) => ({ ms: Math.min(SLIPS.most,
        Math.max(SLIPS.least, along / c / SLIPS.pace)),
    track: { from: x, to: x, air: { from: at.height, to: at.height },
        thread: Object.assign({ slips: true }, thread) } });
    if (off) {
        const gone = dir > 0 ? at.across : -at.wide;
        thread.end = gone + at.wide / 2;
        return [rolls(gone), slips(gone, Math.abs(thread.end - thread.held))];
    }
    const brink = side - at.wide / 2;
    const beside = inset => (dir > 0 ? side - inset * fine : side - at.wide + inset * fine);
    const clear = beside(INSET);
    // It leaves the corner as fast as its tipping left it, and falls from
    // there till its square is under the screen's bottom.
    const down = (at.height - at.seat.y) / c - TIPS.down;
    const leaves = (2 * TIPS.down) / TIPS.ms;
    const takes = (Math.sqrt(leaves * leaves + 2 * FALLS * down) - leaves) / FALLS;
    return [
        rolls(brink),
        { ms: TIPS.ms, track: { from: brink, to: clear, gathers: true, thread,
            air: { from: 0, to: TIPS.down * c } } },
        { ms: takes, track: { from: clear, to: clear, thread,
            unwinds: UNWINDS.map(one => (
                { pose: one.pose, x: beside(one.inset), top: (one.top + MEETS) * fine })),
            air: { from: TIPS.down * c, to: at.height - at.seat.y,
                lead: (leaves * takes) / down } } },
        slips(clear, Math.abs(thread.end - thread.held) + at.height - ground)
    ];
}

// How far under the ground a track's `air` has it `p` of the way through
// its beat, in pixels on whole steps of `grain`: up and down again on a
// bounce, as a thing thrown goes; or from where it's let go to where it
// comes down, quickening as it falls, from the speed it already had
// (`lead`, that speed's share of the way). None with no `air`.
function aloft(air, p, grain) {
    if (!air) {
        return 0;
    }
    const lead = air.lead ?? 0;
    const down = air.hops !== undefined ? -air.hops * 4 * p * (1 - p)
        : air.from + (air.to - air.from) * (lead * p + (1 - lead) * p * p);
    return Math.round(down / grain) * grain;
}

// How it's drawn `p` of the way through a beat it unwinds over, each of the
// track's `unwinds` in turn and as long as each other: its `pose`, its
// left `x` with its art against its window's side, and how far down from
// its square's `top` its thread meets it.
function unwound(unwinds, p) {
    return unwinds[Math.min(unwinds.length - 1, Math.floor(p * unwinds.length))];
}

// Where its thread lies `p` of the way through a beat whose track holds
// `thread`, the ball's square at `ball`: along the ground at `y` from the
// end the cat holds (`from`) to under the ball's middle (`to`), or, the
// ball over its window's side, to just past the corner, and from there
// down the side (`hangs`, its middle's x and from what y to what) to
// where it meets the ball (`ball.top` under its square's top, its middle
// where it says none). Let go (`slips`), the held end runs along that way after
// the ball, quickening, till all of it is under the screen's bottom, or
// off its edge. Undefined with no thread.
function lay(thread, p, ball) {
    if (!thread) {
        return undefined;
    }
    const dir = Math.sign(thread.end - thread.held);
    const middle = ball.x + thread.half;
    const over = thread.corner !== null && dir * (middle - thread.corner) > 0;
    if (!thread.slips) {
        return { from: thread.held, to: over ? thread.end : middle, y: thread.y,
            hangs: over ? { x: thread.corner, from: thread.ground,
                to: Math.max(thread.ground, ball.y + (ball.top ?? thread.half)) } : null };
    }
    const along = Math.abs(thread.end - thread.held);
    const down = thread.corner === null ? 0 : thread.floor - thread.ground;
    const run = Math.round(((along + down) * p * p) / thread.cell) * thread.cell;
    return { from: thread.held + dir * Math.min(run, along), to: thread.end, y: thread.y,
        hangs: thread.corner === null ? null
            : { x: thread.corner, from: thread.ground + Math.max(0, run - along),
                to: thread.floor } };
}

// Where a thread lying as lay() says is drawn along the ground, in pixels
// as the screen `snap`s each to its own: from `x`, `width` on, and whether
// it's held at the right (`fromRight`), where its squares are laid from.
function laid(thread, snap) {
    const held = snap(thread.from);
    const paid = snap(thread.to);
    return { x: Math.min(held, paid), width: Math.abs(held - paid), fromRight: held > paid };
}
