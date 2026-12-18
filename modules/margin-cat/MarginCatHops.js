// The way the margin's puppy has to her seat on a window whose top isn't
// level with its own, in sight: by a leap from top to top, never off the
// screen and in again (Joel, 2026-12-16: "the puppy, when moving across
// windows, needs to jump like the kitty instead of disappearing and
// reappearing"). Her own way there climbs a side; it can't climb, so it
// goes by the margin beside a window as she does and never across a
// window's face, but to and from a window that floats, which has no
// margin of its own. This file finds the tops and the hops between them;
// MarginCatLeaps.js plays them. Imported as Hops.
.pragma library
.import "MarginCatFollows.js" as Follows
.import "MarginCatLetters.js" as Letters
.import "MarginCatMail.js" as Mail

// The narrowest top it lands on and runs across, two of its squares; the
// widest gap between two columns it goes down or up through, past which
// they aren't neighbours; and how far clear of a top's corner its ink
// stays beside it, in its pixels.
const WIDE = 2 * Letters.SQUARE;
const NEAR = 2 * Letters.SQUARE;
const CLEAR = 4;
// How far in from its square's edge its nose is, the way it faces.
const NOSE = 3;
// How far a hop rises over the higher of its two tops, as its jump over
// a gap does (Follows.LEAPS).
const RISES = Follows.LEAPS.rises;
// The longest a hop may take, in ms: beside a window's side it takes what
// its height gives, and across to a floating window it's an arc that's
// seen whole. And how far across such an arc goes: never under two of its
// squares, so it's a leap and no step off an edge, from no further off
// than `easy` where its top lets it choose, and never over `most`.
const LONGEST = { beside: 1900, across: 1300 };
const ACROSS = { least: 2 * Letters.SQUARE, easy: 240, most: 480 };

// How long a hop from a top `up` its pixels over her ground to one `on`
// that far over it takes, in ms, rising `over` the higher of the two: up
// to its top and down from it as a thing thrown goes.
function lasts(up, on, over) {
    const top = Math.max(up, on) + over;
    const fall = high => Math.sqrt((2 * (top - high)) / Follows.LEAPS.gravity);
    return 1000 * (fall(up) + fall(on));
}

// Where it stands beside a column's side on its way down or up it: its
// square's nearer edge, in its pixels out from her middle, past the end
// of the column's top at `ends`, with `room` there before the next
// column or the screen's edge. With room for it whole it keeps its ink
// CLEAR of the side; in a gap narrower than it is it's in the gap's
// middle, over a few pixels of the windows either side, as she is where
// she climbs there.
function beside(ends, room) {
    return Math.round(room > Letters.SQUARE ? ends + CLEAR - NOSE
        : ends + (room - Letters.SQUARE) / 2);
}

// One hop beside a side, from its square's edge at `from.x` on a top
// `from.up` over her ground to `to` likewise, by the `lane` it keeps to
// between (beside()); `backs` where it's off the end of its own column,
// which it faces, and backs off: null where it's longer than a hop
// beside a side may be.
function hop(from, to, lane, backs) {
    const ms = lasts(from.up, to.up, RISES);
    return ms > LONGEST.beside ? null
        : { hops: backs ? "backs" : "drops", from, to, lane, rises: RISES, ms };
}

// Its way from one of its own column's tops to another, `stack` their
// tops from where it stands to hers, down or up the column's side on
// the pile's side of her, which has `room` beside it: out to that end,
// turned to face the window, a hop back off it and in on the next top's
// end, and so to hers. Null where a hop is too long.
function stacked(stack, room) {
    const ends = stack[0].to;
    const x = Math.floor(ends - Letters.SQUARE);
    const legs = [{ runs: x, up: stack[0].up, gaps: [], turns: true }];
    for (let nth = 1; nth < stack.length; nth += 1) {
        const one = hop({ x, up: stack[nth - 1].up }, { x, up: stack[nth].up },
            beside(ends, room), true);
        if (one === null) {
            return null;
        }
        legs.push(one);
    }
    return legs;
}

// The cheapest choice of one top in each of the `columns` between its
// own and hers, each a list of tops from its `first` to hers: the hops
// between neighbours in turn, a jump where two are level and a hop
// beside the nearer's side where they aren't, by how long they take.
// Null where two columns are too far apart or a hop too long.
function chosen(columns) {
    let best = [{ top: columns[0][0], ms: 0, hops: [] }];
    for (const column of columns.slice(1)) {
        const next = [];
        for (const top of column) {
            let least = null;
            for (const was of best) {
                const gap = was.top.from - top.to;
                const level = Math.abs(was.top.up - top.up) < 0.5;
                const ms = level ? 300 : lasts(was.top.up, top.up, RISES);
                const fits = gap >= 0 && gap <= NEAR && (level || ms <= LONGEST.beside);
                if (fits && (least === null || was.ms + ms < least.ms)) {
                    least = { top, ms: was.ms + ms, hops: was.hops.concat([{ was: was.top, top,
                        level, gap }]) };
                }
            }
            if (least !== null) {
                next.push(least);
            }
        }
        best = next;
    }
    return best.length > 0 ? best[0].hops : null;
}

// Its way over the columns between its own and hers as legs: a run
// along level tops with a jump over each gap between them (Follows.jumps)
// to the inner end of the last, and a hop beside the next column's side
// where its top is higher or lower, forward all the way.
function crossed(hops) {
    const legs = [];
    let gaps = [];
    for (const one of hops) {
        if (one.level) {
            gaps.push({ from: one.top.to, to: one.was.from });
        } else {
            const off = Math.ceil(one.was.from);
            legs.push({ runs: off, up: one.was.up, gaps });
            gaps = [];
            const lane = beside(one.top.to, one.gap);
            legs.push(hop({ x: off, up: one.was.up },
                { x: Math.floor(one.top.to - Letters.SQUARE), up: one.top.up }, lane, false));
        }
    }
    return { legs, gaps };
}

// Its one arc to or from a window that floats, from the top it stands on
// `from`, at `x`, to `to`: from as near where it stands as leaves it a
// leap, and from no further off than is easy where its top lets it
// choose; rising a sixth of the way across over the higher top and
// never less than its jump does, down whole on the other as near the
// bag's place as that leap is easy, never nearer her than it. Null
// where no such arc is short enough, or it would come up through the
// corner of a top beside it.
function arced(from, to, x) {
    const least = Math.max(to.from, Mail.OVER);
    const lands = Math.floor(Math.min(to.to - Letters.SQUARE,
        from.to - Letters.SQUARE - ACROSS.least, Math.max(least, x - ACROSS.easy)));
    const off = Math.round(Math.max(from.from,
        Math.min(from.to - Letters.SQUARE, Math.max(lands + ACROSS.least,
            Math.min(x, lands + ACROSS.easy)))));
    const across = off - lands;
    const rises = Math.max(RISES, Math.round(across / 6));
    const ms = lasts(from.up, to.up, rises);
    if (lands < least || across < ACROSS.least || across > ACROSS.most
        || ms > LONGEST.across) {
        return null;
    }
    // Where it comes up to a top beside it, over that top's corner yet.
    const up = Math.sqrt((2 * (Math.max(from.up, to.up) + rises - from.up))
        / Follows.LEAPS.gravity);
    const t = ((off - to.to) / across) * (ms / 1000);
    const high = from.up + Follows.LEAPS.gravity * (up * t - (t * t) / 2);
    if (to.up > from.up && to.to <= off && high < to.up + CLEAR) {
        return null;
    }
    return [{ runs: off, up: from.up, gaps: [], turns: off > x },
        { hops: "arcs", from: { x: off, up: from.up }, to: { x: lands, up: to.up }, rises, ms }];
}

// Whether it can go after her in sight where her way climbs, stood with
// its bag on as the `puppy` is on the ledge that `lies`, to her seat to
// be, the ledge laid `at` it (as Letters.laid takes it): `around` are
// the `tiles` of her workspace whole on the glass, each a { left, top,
// width }, and its `perch`, the tile it stood on as the ledge was last
// laid, which may float or lie part off the glass and so be none of
// those. It gives the `side` the pile lies on next, the one it comes
// from, since it never passes her; the `puppy` as it's counted from her
// seat there without a step, `lifted` as far as its top is over hers;
// and its `legs` to the bag's place beside her: runs along a top and
// hops between tops, each as Leaps.goes plays it. Null where no top
// serves, and it goes after her by the air (Follows.aloft). Down or up
// its own column it goes by the end that's the shorter way round, and
// so may come to her other side than the one it stood on.
function heads(lies, at, puppy, around) {
    if (!lies || !puppy || !at.seat || !at.column || !around.tiles) {
        return null;
    }
    const told = { lies, at, puppy, around };
    const stands = Letters.put(lies, puppy.x) + (Letters.SQUARE * lies.pixel) / 2;
    const side = stands < at.seat.x + at.wide / 2 ? -1 : 1;
    const near = sided(told, side);
    const other = near === null || near.stacked ? sided(told, -side) : null;
    return other?.stacked && (near === null || other.ran + NEAR < near.ran) ? other : near;
}

// How far its `legs` run along tops in all, from `x`.
function ran(legs, x) {
    let from = x;
    let all = 0;
    for (const leg of legs) {
        all += leg.hops ? 0 : Math.abs(leg.runs - from);
        from = leg.hops ? leg.to.x : leg.runs;
    }
    return all;
}

// The puppy as it's counted from her seat to be, the ledge laid `at` it
// with the pile on that `side`, from where it stands on the ledge that
// `lies`: the ledge laid `next`, how far `out` a pixel of the screen is
// there, its square's nearer edge `x` and how far its top is `lifted`
// over hers.
function counted(lies, at, puppy, side) {
    const wide = Letters.SQUARE * lies.pixel;
    const stands = Letters.put(lies, puppy.x);
    const next = Letters.laid(Object.assign({}, at, { side }));
    const out = px => (side > 0 ? px - next.middle : next.middle - px) / next.pixel;
    return { next, out, x: Math.round(out(side > 0 ? stands : stands + wide)),
        lifted: Math.round((next.y - lies.y) / next.pixel + (puppy.lifted ?? 0)) };
}

// Its fall to the floor forward off the end, on that `side`, of the
// `perch` it stands on under her seat to be, the ledge laid `at` it:
// down the gap there as a hop falls (hop()), the puppy as it `stands`
// counted from her seat (counted()), `around` as heads() takes it
// with the `floor` (Grounds.floor). It gives the `end` it runs to, the
// `fall` and where it lands `under` her ground. Null from the floor,
// from over her, come off that perch already (to her top, where the
// perch it left is kept yet), among floating windows or with no gap to
// fall down.
function sinks(stands, at, around, side) {
    const { next, out, x, lifted } = stands;
    const { floor, tiles, perch } = around;
    if (!floor || !next || perch.floors || at.column.top >= perch.top
        || Math.abs(lifted - (at.column.top - perch.top) / next.pixel) >= 1
        || tiles.some(tile => tile.floats)) {
        return null;
    }
    const ends = out(side > 0 ? perch.left + perch.width : perch.left);
    const room = Math.min.apply(null, [next.ends + next.screen.ends].concat(tiles
        .map(tile => Math.min(out(tile.left), out(tile.left + tile.width)))
        .filter(from => from >= ends - 0.5))) - ends;
    const [lane, end] = [beside(ends, room), Math.floor(ends - Letters.SQUARE)];
    const under = { x: lane, lifted: Math.round((at.column.top - floor.top) / next.pixel) };
    const fall = hop({ x: end, up: lifted }, { x: lane, up: under.lifted }, lane, false);
    return room < 1 || x > end || fall === null ? null
        : { end, under, fall: Object.assign(fall, { faces: 1 }) };
}

// Whether her seat to be, the ledge laid `at` it, is on the very top
// the `puppy` stands on with its bag on, as where she turned back while
// it waited for her on its own: the `side` the pile lies on next, the
// one it stands on, and the `puppy` as it's counted from that seat
// without a step, no nearer her than the bag's place. Null where it
// isn't, or is nearer.
function back(lies, at, puppy) {
    if (!lies || !puppy || !at.seat || !at.column) {
        return null;
    }
    const stands = Letters.put(lies, puppy.x) + (Letters.SQUARE * lies.pixel) / 2;
    const side = stands < at.seat.x + at.wide / 2 ? -1 : 1;
    const { out, x, lifted } = counted(lies, at, puppy, side);
    const ends = [out(at.column.left), out(at.column.left + at.column.width)];
    const on = lifted === 0 && x >= Mail.OVER && x + Letters.SQUARE <= Math.max(ends[0], ends[1]);
    return on ? { side, puppy: { x, faces: puppy.faces * lies.side * side, past: 1, lifted } }
        : null;
}

// What heads() gives, were the pile to lie on that `side` of her seat
// to be: with whether it's down or up its own column, `stacked`, and
// how far it `ran`.
function sided(told, side) {
    const { lies, at, puppy, around } = told;
    const { next, out, x, lifted } = counted(lies, at, puppy, side);
    const spanned = tile => {
        const ends = [out(tile.left), out(tile.left + tile.width)];
        return { from: Math.max(-next.screen.back - next.back, Math.min(ends[0], ends[1])),
            to: Math.min(next.ends + next.screen.ends, Math.max(ends[0], ends[1])),
            up: Math.round((at.column.top - tile.top) / next.pixel),
            floats: tile.floats === true };
    };
    const same = (one, other) => Math.abs(one.from - other.from) < 1
        && Math.abs(one.to - other.to) < 1;
    const hers = spanned(at.column);
    const tops = around.tiles.concat(around.perch ? [around.perch] : []).map(spanned);
    const mine = tops.filter(top => Math.abs(top.up - lifted) < 0.5 && x >= top.from - 0.5
        && x + Letters.SQUARE <= top.to + 0.5)[0];
    if (!mine || next.ends < Letters.REACH || (same(mine, hers) && Math.abs(mine.up) < 0.5)) {
        return null;
    }
    const tiled = tops.filter(top => !top.floats && top.to - top.from >= WIDE);
    let legs = null;
    let gaps = [];
    if (mine.floats || hers.floats) {
        legs = arced(mine, hers, x);
    } else if (same(mine, hers)) {
        const low = Math.min(mine.up, hers.up);
        const high = Math.max(mine.up, hers.up);
        const stack = tiled.filter(top => same(top, hers) && top.up > low + 0.5
            && top.up < high - 0.5).concat([mine, hers])
            .sort((one, other) => (mine.up > hers.up ? other.up - one.up : one.up - other.up));
        const past = tops.filter(top => top.from >= hers.to - 0.5)
            .reduce((least, top) => Math.min(least, top.from), next.ends + next.screen.ends);
        legs = stacked(stack, past - hers.to);
    } else if (mine.from >= hers.to - 0.5) {
        const between = tiled.filter(top => top.from > hers.to && top.to < mine.from);
        const starts = between.map(top => top.from)
            .filter((from, nth, all) => all.findIndex(other => Math.abs(other - from) < 1) === nth)
            .sort((one, other) => other - one);
        const columns = [[mine]].concat(starts.map(from => between.filter(top =>
            Math.abs(top.from - from) < 1)), [[hers]]);
        const hops = chosen(columns);
        const way = hops === null ? null : crossed(hops);
        legs = way === null ? null : way.legs;
        gaps = way === null ? [] : way.gaps;
    }
    if (legs === null || legs.indexOf(null) >= 0) {
        return null;
    }
    const whole = legs.concat([{ runs: Mail.OVER, up: 0, gaps }]);
    return { side, puppy: { x, faces: puppy.faces * lies.side * side, past: 1, lifted },
        legs: whole, stacked: !mine.floats && !hers.floats && same(mine, hers),
        ran: ran(whole, x) };
}
