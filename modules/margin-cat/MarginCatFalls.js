// What the margin cat does when the windows change under it
// (MarginCatPaths.js's walk): a window grown into it shoves it clear; a
// window gone from under it, or shrunk or moved away, leaves it in the
// air, where it grabs an edge in reach, or falls with weight onto
// whatever is below, lands on its feet and shakes it off (Joel,
// 2026-11-13, by WCJQSG 2bd7c7c6: "the kitten also needs to handle
// resizing windows, even if those leave it suspended in air").
.pragma library
.import "MarginCat.js" as MarginCat
.import "MarginCatRoutes.js" as Routes
.import "MarginCatWays.js" as Ways

// How long a window takes at least to shove it clear, in ms, and how fast
// at most, in its heights a second: half its body between two frames at
// 120 Hz, near enough, so a long shove is never a jump.
const SHOVES = 140;
const SHOVED_AT_MOST = 54;
// How far off an edge it can grab as it starts to fall, in its widths
// across and its heights down.
const GRABS_ACROSS = 1;
const GRABS_DOWN = 1.5;
// How long it shakes itself off after a fall, in ms, and the two drawings its shake goes
// between, by the theme's names, each shown a sixth of that: on its feet and in profile, as
// it landed, where it once froze, half turned to Joel, in the one drawing it washes in
// (Joel, 2026-12-15: "the self cleaning looks bizarre").
const SHAKES = 320;
const SHAKEN = ["shakingA", "shakingB"];
// How far above it, in its cells, a ledge may be that it scrambles onto
// rather than falls past.
const SCRAMBLES = 2;

// How far its box at `place` lies in a window of `cols`, beyond half a
// pixel each way: the row's { column, row }, or null.
function within(place, cols, at) {
    for (const column of cols) {
        if (place.x < column.right - 0.5 && place.x + at.wide > column.left + 0.5) {
            const row = column.rows.find(one => place.y < one.bottom - 0.5
                && place.y + at.tall > one.top + 0.5);
            if (row) {
                return { column, row };
            }
        }
    }
    return null;
}

// The nearest place to `place` clear of every window of `cols` and on
// the screen: above the window it's in, or beside it, or under it.
function clear(place, cols, at, inWindow) {
    const { column, row } = inWindow;
    const tries = [
        { x: place.x, y: row.top - at.tall - at.air },
        { x: column.left - at.wide, y: place.y },
        { x: column.right, y: place.y },
        { x: place.x, y: row.bottom + at.air }
    ].filter(one => Routes.onScreen(one.x, at) && one.y >= 0
        && one.y + at.tall <= (at.height ?? Infinity) && within(one, cols, at) === null);
    const far = one => Math.hypot(one.x - place.x, one.y - place.y);
    return tries.reduce((most, one) => most === null || far(one) < far(most) ? one : most, null);
}

// Where it can stand or hang at `place` on `cols`: a stop as
// MarginCatRoutes.js's are, or null where it's in the air. A ledge
// counts within `reach` cells of it, a cell unless said. In a lane as wide as she is she
// hangs by a side of each window along it: the one she's drawn turned to (`at.drawnTurn`).
function holding(place, cols, at, reach) {
    if (at.height === undefined) {
        // With no screen's height, it walks the margin at the height
        // it's at.
        return { kind: "ledge", c: -1, x: place.x, y: place.y, row: 0, how: "stands" };
    }
    // With no windows, nothing holds it but the floor, so a workspace
    // emptied under it lets it fall there (VKCF3Z, e5a3ee44).
    if (cols.length === 0) {
        return Math.abs(place.y - Routes.floor(at)) <= at.cell
            ? { kind: "floor", c: -1, x: place.x, y: Routes.floor(at), row: 0, how: "stands" }
            : null;
    }
    const on = Routes.standing(cols, place, at, reach);
    if (on !== null) {
        const y = Routes.stands(cols[on.c].rows[on.row].top, at);
        return { kind: "ledge", c: on.c, x: place.x, y, row: on.row, how: "stands" };
    }
    if (at.height !== undefined && Math.abs(place.y - Routes.floor(at)) <= at.cell) {
        return { kind: "floor", c: -1, x: place.x, y: Routes.floor(at), row: 0, how: "stands" };
    }
    const sides = [];
    for (const [c, column] of cols.entries()) {
        for (const side of [-1, 1]) {
            const hangs = Math.abs(place.x - Routes.sideX(column, side, at)) <= 0.5
                && place.y >= column.top - at.tall - 1e-6
                && place.y <= column.bottom - at.tall + 1e-6;
            if (hangs) {
                const row = column.rows.findIndex(one => place.y <= one.bottom - at.tall + 1e-6);
                sides.push({ kind: "side", c, side, x: place.x, y: place.y, row, how: "hangs" });
            }
        }
    }
    // Of those whose window shows, where any does, the one she's drawn turned to.
    const shown = sides.filter(one => Routes.hangs(cols[one.c], one.side, at));
    const held = shown.length > 0 ? shown : sides;
    return held.find(one => one.side === at.drawnTurn) ?? held[0] ?? null;
}

// A corner it can grab from `place`: the top of a window's side, a
// little below it and near across, as a stop, or null.
function grabbed(place, cols, at) {
    let found = null;
    let far = Infinity;
    for (const [c, column] of cols.entries()) {
        for (const side of [-1, 1]) {
            const x = Routes.sideX(column, side, at);
            for (const [r, row] of column.rows.entries()) {
                const y = row.top - at.tall;
                const off = Math.hypot(x - place.x, y - place.y);
                const reaches = Math.abs(x - place.x) <= GRABS_ACROSS * at.wide
                    && y >= place.y && y - place.y <= GRABS_DOWN * at.tall;
                const free = within({ x, y }, cols, at) === null
                    && Routes.hangs(column, side, at);
                if (reaches && free && off < far) {
                    far = off;
                    found = { kind: "side", c, side, x, y, row: r, how: "grabs" };
                }
            }
        }
    }
    return found;
}

// What it lands on falling from `place`: the nearest ledge of `cols`
// below it, a column's top or the gap between two of its windows, or
// the screen's bottom; or one a little above it, `scrambles` cells at most
// (SCRAMBLES unsaid), which it scrambles up onto. Let go of by Joel's
// hand it scrambles up nothing, since nothing let go rises (VKCF3Z,
// 9ead6710).
function under(place, cols, at, scrambles) {
    const up = (scrambles ?? SCRAMBLES) * at.cell;
    let found = { kind: "floor", c: -1, x: place.x, y: Routes.floor(at), row: 0, how: "falls" };
    for (const [c, column] of cols.entries()) {
        if (place.x < column.right && place.x + at.wide > column.left) {
            for (const ledge of Routes.ledges(column, at)) {
                if (ledge.y >= place.y - up && ledge.y < found.y) {
                    found = { kind: "ledge", c, x: place.x, y: ledge.y, row: ledge.row,
                        how: "falls" };
                }
            }
        }
    }
    return found;
}

// `cols` with no row told across the top of the row under it: such a one ends where it
// stands on that row instead. No row of a column lies over the next, so one told there is
// told from before it shrank, the shell hearing the two a word apart while it wants every tile
// (a real niri at a sixteenth, 2026-12-18: its ride to its window's row in a stack was refused
// as through the face of the window over it, and it stood in the air where its window had
// been and climbed down after it).
function parted(cols, at) {
    const cut = (row, next) => {
        const ends = next ? Routes.stands(next.top, at) : row.bottom;
        return next && row.bottom > next.top && ends > row.top
            ? Object.assign({}, row, { bottom: ends }) : row;
    };
    return cols.map(one => Object.assign({}, one,
        { rows: one.rows.map((row, i) => cut(row, one.rows[i + 1])) }));
}

// `cols` with those of one left and right as the one column they were, its rows in order
// down it. Put out of a stack, niri tells a window's new column a word before its new
// place, so the windows kept from that word have it a column of its own where it lay, under
// the one it was stacked with: the first column there held no row at its top, nothing held
// it, and it fell to the floor (a real niri, 2026-12-18, each word of its tiles printed).
function stacked(cols) {
    return cols.reduce((found, one) => {
        const at = found.findIndex(had => had.left === one.left && had.right === one.right);
        const rows = (at < 0 ? [] : found[at].rows).concat(one.rows)
            .sort((upper, lower) => upper.top - lower.top);
        const whole = Object.assign({}, one, { rows, top: rows[0].top,
            bottom: Math.max(...rows.map(row => row.bottom)) });
        return at < 0 ? found.concat([whole]) : found.map((had, i) => i === at ? whole : had);
    }, []);
}

// `at` with its `cols` so parted.
function unlapped(at) {
    return Object.assign({}, at, { cols: parted(at.cols ?? [], at) });
}

// Where a ride ends that would set it down at `place`: on the `seat` its walk goes to, where
// that's on the same top and within its own width of there (its seat isn't always the dead
// middle: a column part off the screen, the corner's things), so no walk follows.
function seated(place, seat, at) {
    const near = seat && Math.abs(seat.y - place.y) < 1e-6
        && Math.abs(seat.x - place.x) <= at.wide;
    return near ? { x: seat.x, y: seat.y } : place;
}

// Carried as niri moves the top or side it held before the windows
// changed (`at.before`, columns() of the tiles as they were, each row
// its window's `id`), a window grown or shrunk against it: on niri's own
// spring, so it goes exactly as the window's edge does, never through a
// window's face (the GPU rig, 2026-11-13). Its top gone, or no longer
// under it, it's left where it is, in the air. Only before it sets off:
// the change came first. The windows as they were are parted first: the screen keeps them
// as its seat last moved, and taken into a stack its seat moved a word before the window
// over it was told shrunk, so that window was kept across its own, nothing held it there,
// and put out of the stack on a walk it fell to the floor (a real niri, 2026-12-18).
function rides(way, cols, at) {
    const before = at.before?.length && at.spring && way.legs.length === 0
        ? parted(stacked(at.before), at) : [];
    const held = before.length > 0 ? holding(way, before, at) : null;
    if (held === null || held.c < 0) {
        return;
    }
    const was = before[held.c];
    // Where the window it stood on is now, or, hung by a side or that window gone, where
    // any of its column is: put out of a stack to the right with every tile heard, the
    // first column with any of them was the one it left, its own row not in it, and it
    // fell to the floor (a real niri, 2026-12-18, a step short of its seat on a walk;
    // sat, it hears only its own window, and rode).
    const own = held.kind === "side" ? undefined : was.rows[held.row]?.id;
    const ids = was.rows.map(one => one.id).filter(id => id !== undefined);
    const holds = wanted => one => one.rows.some(row => wanted.includes(row.id));
    const column = cols.find(holds(own === undefined ? [] : [own])) ?? cols.find(holds(ids));
    if (!column) {
        return;
    }
    let to = null;
    // How far it may fall behind a top going from under it: none under
    // another window, whose bottom comes down as close behind it. Sitting,
    // it hears only its own window (Niri.wantTile), so niri's row for it
    // says one is over it as well as the window over it would.
    let room = Number.POSITIVE_INFINITY;
    if (held.kind === "side") {
        to = { x: Routes.sideX(column, held.side, at), y: Math.min(Math.max(way.y,
            column.top - at.tall), column.bottom - at.tall) };
    } else {
        const stood = was.rows[held.row];
        const id = stood.id;
        // The row it sat on closed, it rides no other: niri may have
        // moved the row below up into its place before the shell heard of
        // the close, and drops() has it fall ahead of the window over it.
        if (at.closed && at.on !== undefined && at.on !== null && id !== at.on) {
            return;
        }
        const row = column.rows.find(one => id !== undefined && one.id === id);
        // Its window moved or made wider or narrower under it (taken into a column, put
        // out of one, or resized where it is), it keeps its share across its window, not
        // how far it is from the left edge: sat at the window's middle it's at its middle
        // all the way, as niri slides and sizes a window on one spring, and so at its seat
        // on a top narrower or wider (Joel, 2026-12-16 06:19Z: "instead of staying fixed on
        // the window it is perched on"; E6N55C, 2026-12-18: it walked to its seat after
        // each width he pressed, and the puppy packed, followed and laid his row again; a
        // window made narrower left from under it, and it fell). Its window's sides where
        // they were, a window over it only grown or shrunk, it rides straight up or down.
        const shifted = column.left !== was.left || column.right !== was.right;
        const share = (way.x + at.wide / 2 - was.left) / (was.right - was.left);
        const middle = column.left + share * (column.right - column.left);
        if (row && middle >= column.left && middle <= column.right) {
            to = seated({ x: middle - at.wide / 2, y: Routes.stands(row.top, at) },
                shifted ? at.seat : null, at);
            room = column.rows.indexOf(row) > 0 || (row.row ?? 1) > 1 ? 0 : room;
        }
    }
    if (to === null || Math.hypot(to.x - way.x, to.y - way.y) < 0.01
        || within(to, cols, at) !== null || !Routes.onScreen(to.x, at)) {
        return;
    }
    // Told of the resize `ahead` ms after niri set its edge going, it
    // starts as far in (MarginCat.behind), and a frame further where its
    // top comes up into it, since behind is in the window's face.
    const spring = Object.assign({}, at.spring, { slowdown: at.slowdown ?? 1 });
    const ms = MarginCat.slides(spring);
    const away = held.kind !== "side" && to.y > way.y;
    const ahead = Math.min((at.ahead ?? 0) + (away ? 0 : at.frame ?? 0), ms);
    Ways.rides(way, to, { ms: ms - ahead, edge: t => MarginCat.slid(t + ahead, spring),
        away, room, frame: at.frame });
}

// It shakes a fall off where it landed: a beat of `way` held SHAKES, its drawings turning by
// the clock at the theme's slowdown, as a run's do.
function shakes(way) {
    const each = (SHAKES / 6) * (way.at.slowdown ?? 1);
    Ways.leg(way, "holds", way, { name: "shakes", pose: SHAKEN[0], ms: SHAKES, ease: null,
        posed: into => SHAKEN[Math.floor(into / each + 1e-6) % SHAKEN.length] });
}

// The window it sat on closed (`at.closed`), and the one over it in its
// column grown down over where it sat, as niri lays a column out again
// as a row goes: it falls at once onto what's under where that window's
// edge stops, lands and shakes it off, rather than hanging there or
// shoved across the face (Joel, 2026-11-14 17:24: "it seems to hang out
// in the middle then walk across, that is not believable"). It falls by
// its weight from where it sat, as any fall of its does, over the windows
// for the fall alone (`aboard`), the one grown into its place behind it,
// and under them again as it lands in the gap. It rode that window's
// edge down on niri's spring, which is done in a fifth of a second: told
// of it 72 ms late its first frame was three quarters of the way down
// (Joel, 2026-12-14: "things don't ever just pop into view"). True where
// it fell.
function drops(way, cols, at) {
    if (!at.closed || way.legs.length !== 0) {
        return false;
    }
    const inWindow = within(way, cols, at);
    const bottom = inWindow === null ? closedUnder(way, at) : inWindow.row.bottom;
    const over = inWindow !== null && inWindow.row.top <= way.y && !risen(inWindow.row, at);
    if (bottom === null || (inWindow !== null && !over)) {
        return false;
    }
    // Not yet grown over it, it lands on what's under it now: niri may
    // have moved the row below up into the closed one's place first (the
    // GPU rig, 2026-11-15: from the closed row's old bottom it fell
    // through that row's face to the floor).
    const lands = under({ x: way.x, y: inWindow === null ? way.y : bottom + at.air }, cols, at);
    way.turn = 0;
    Ways.falls(way, { x: way.x, y: lands.y });
    way.legs[0].aboard = true;
    Ways.holds(way, "lands", MarginCat.LANDS);
    shakes(way);
    return true;
}

// Whether `row` has risen since `before`: the row below moved up into
// the closed one's place, partway down the fall, rather than a window
// grown down over it, so it is shoved up onto that row's top, never
// through its face to the floor (a council's trace, 2026-11-17).
function risen(row, at) {
    for (const column of at.before ?? []) {
        const was = column.rows.find(one => one.id !== undefined && one.id === row.id);
        if (was !== undefined) {
            return was.top > row.top + 0.5;
        }
    }
    return false;
}

// Where the row it stood on (`at.on`) reached down to, as it was
// `before`, when a window over it in its column is still to grow down
// over where it sat: niri can say the row closed before it lays the
// column out again (a nested niri, 2026-11-14). Sitting, it hears
// only its own window's tile, so the row over it is known by niri's
// row for its own. Null otherwise.
function closedUnder(way, at) {
    for (const column of at.before ?? []) {
        const r = column.rows.findIndex(one => one.id !== undefined && one.id === at.on);
        const row = column.rows[r];
        const on = row !== undefined && way.x < column.right && way.x + at.wide > column.left
            && Math.abs(Routes.stands(row.top, at) - way.y) <= at.cell;
        if (on && (r > 0 || (row.row ?? 1) > 1)) {
            return row.bottom;
        }
    }
    return null;
}

// Set off again in the air in front of the tiled windows (`at.drawnAboard`, as
// MarginCat.above draws her), dropping onto a floating window or down off one, she's in the
// face of the window behind her: she falls on, onto the floating window under her or what
// any fall lands on, in front of them still, and lands, shaking it off at the screen's
// bottom. She was shoved clear of that window as if it had grown into her: crouched, up
// its face to its top in 140 ms (Joel, 2026-12-15: "consistent animation speeds,
// particularly when traveling over distances"). Not where she stands on a floating
// window, or on one closed from under her (`at.floated`), which has its own way off; nor
// partway down her fall from a row closed under her, which drops() takes on.
function fallsOn(way, cols, at) {
    if (!at.drawnAboard || way.legs.length !== 0 || within(way, cols, at) === null
        || drops(way, cols, at)) {
        return;
    }
    const tops = floats => (floats ?? []).filter(one => way.x >= one.left - 0.5
        && way.x + at.wide <= one.right + 0.5).map(one => Routes.stands(one.top, at))
        .filter(top => top > way.y - at.cell);
    if (tops(at.floats).concat(tops(at.floated)).some(top => top - way.y <= at.cell)) {
        return;
    }
    const ground = under(way, cols, at, 0);
    const y = Math.min(ground.y, ...tops(at.floats));
    way.turn = 0;
    Ways.falls(way, { x: way.x, y });
    Ways.holds(way, "lands", MarginCat.LANDS);
    way.legs[0].aboard = true;
    way.legs[1].aboard = y < ground.y;
    if (y === ground.y && ground.kind === "floor") {
        shakes(way);
    }
}

// Set off again on a window's side the other way along it from the way she was drawn
// climbing (`at.facing`), she turns about there before she climbs, through her front with
// her feet to the window (MarginCatPosed.js's ends()): she was mirrored head for tail in
// the one frame (Joel, 2026-12-15: "profiles for walking up and down the screens from
// various mirrored positions and that it looks natural"). The same where she sets off
// with no climb, straight into the drawings that take her off the side from its other end,
// head down where she was drawn head up (`at.drawnTurn`, the side) or up where down. `from`
// is the first leg she sets off on.
function turnsBack(way, from, at) {
    const first = way.legs[from];
    const off = first?.kind === "leaps" ? first.stages?.[0] : null;
    const back = first?.kind === "climbs" ? first.turn && first.facing === -at.facing
        : Boolean(off?.turn) && off.facing * off.turn === -at.facing * at.drawnTurn;
    if (back) {
        way.legs.splice(from, 0, { kind: "holds", from: first.from, to: first.from,
            facing: -at.facing, turn: off ? at.drawnTurn : first.turn, name: "turns",
            pose: Ways.HOLDS.turns, ms: MarginCat.TURNS, ease: null });
    }
}

// A way begun at `from` over `at`. Set off again while she's set against a window's corner
// (`at.rounding`, what's left of it as Posed.remains says), she finishes it first: its
// drawings from the one she's in, planted where they were, each for as long as it had left,
// and she sets off from where it ends, faced and turned as she'd have been there. Cut off
// midway she was shoved out of the window as if it had grown into her, slid crouched and
// snapped onto her way (Joel, 2026-12-15 19:39Z: "i do fine her wrapping around window
// corners looking stupid"). Not where the window closed under her, on a floating window,
// or where nothing of `at.cols` holds her at its end any more, by the side she'd be turned
// to where it's a side: there she's shoved clear, grabs or falls as she did.
function finishes(at, from) {
    const rest = at.rounding ?? null;
    const held = rest === null || at.closed || at.drawnAboard ? null
        : holding(rest.to, at.cols ?? [], Object.assign({}, at, { drawnTurn: rest.turn }));
    if (held === null || (held.kind === "side" && held.side !== rest.turn)) {
        return Ways.begun(at, from);
    }
    const after = { facing: rest.facing, turn: rest.turn };
    const way = Object.assign(Ways.begun(Object.assign({}, at, { facing: rest.facing,
        drawnTurn: rest.turn, drawnIn: null }), rest.was), rest.was);
    Ways.leg(way, "leaps", rest.to, { name: rest.name, pose: "leaping", stages: rest.stages,
        begun: rest.begun, apex: Math.max(way.y, rest.to.y), clears: false, flows: rest.flows,
        paced: true, min: rest.ms / (at.slowdown ?? 1) });
    return Object.assign(way, after);
}

// From wherever it is on a way, onto something that holds it on
// `cols`: fallen from a row closed under it, or shoved clear of a
// window grown into it, then, in the air, a grab at an edge in reach or
// a fall onto what's below, landing on its feet and shaking it off. The
// stop it ends on.
function settle(way, cols, at) {
    rides(way, cols, at);
    const inWindow = drops(way, cols, at) ? null : within(way, cols, at);
    if (inWindow !== null) {
        const out = clear(way, cols, at, inWindow);
        if (out !== null) {
            way.turn = 0;
            const far = Math.hypot(out.x - way.x, out.y - way.y);
            const ms = Math.max(SHOVES, (far / (SHOVED_AT_MOST * at.tall)) * MarginCat.MS);
            Ways.leg(way, "holds", out, { name: "shoved", pose: "pouncing", ms, ease: null,
                pushed: true });
        }
    }
    if (at.height !== undefined && cols.length > 0 && way.y > Routes.floor(at) + 1e-6) {
        // Under the screen, as on its way up from the workspace below:
        // it comes up the way MarginCatPaths.js's walk finds.
        return { kind: "below" };
    }
    const held = holding(way, cols, at);
    if (held !== null) {
        if (Math.abs(held.y - way.y) > 1e-6) {
            // A little off the ledge it's on, as it lands from a hop.
            Ways.goes(way, way.x, held.y);
        }
        return held;
    }
    // Over its ledge by no more than a leap rises there, as a key ends a
    // hop at its top: it comes down onto it as the hop would have and
    // lands, with no grab at a corner and no shake, which are a fall's.
    const over = holding(way, cols, at, Ways.ROOM_OVER);
    if (over !== null && over.kind === "ledge" && over.y > way.y) {
        way.turn = 0;
        Ways.falls(way, { x: way.x, y: over.y });
        Ways.holds(way, "lands", MarginCat.LANDS);
        return over;
    }
    const grab = grabbed(way, cols, at);
    if (grab !== null) {
        Ways.clings(way, grab.side, -1);
        Ways.leap(way, grab, 0, "grabs");
        return grab;
    }
    const lands = under(way, cols, at);
    way.turn = 0;
    Ways.falls(way, lands);
    Ways.holds(way, "lands", MarginCat.LANDS);
    shakes(way);
    return lands;
}
