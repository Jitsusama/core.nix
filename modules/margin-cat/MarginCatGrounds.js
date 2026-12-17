// How the margin's ledge keeps the ground under it as windows change
// (Joel, 2026-12-16 19:24Z: "the puppy is not racing across the screen,
// he jumps up and down from the top"; 2026-12-14: "I want to make sure
// that things don't ever just pop into view, I want them to be brought
// in"). The ledge knew the top it lay on only as the tile it was drawn
// on. Her window taken into a column, that tile was gone from the glass
// though the column's upper row lay under the pile, and the puppy had no
// way from it: it sprang off the screen's top and dropped in at her seat
// six seconds on. Her window closed, it packed on a top that was no
// longer there, in the air or behind the window grown into its place,
// and sprang from there (a real niri, 2026-12-17). Now another top under
// the row at its level is the row's, and with none the row goes down
// with her as one piece, the letters, the laid bag and the puppy keeping
// their places, to the top or the floor under it. Imported as Grounds.
.pragma library
.import "MarginCatLetters.js" as Letters
.import "MarginCatMail.js" as Mail
.import "MarginCatRounds.js" as Rounds
.import "MarginCatWays.js" as Ways

// How far a top's end may stop short of the row's and hold it yet, in
// the screen's pixels, a quarter of the puppy's square on his laptop: a
// column's row is a pixel or two narrower than the lone window was.
const SHORT = 8;

// Whether `one` is a tile among `tiles`, each a { left, top, width }.
function among(tiles, one) {
    return Boolean(one) && (tiles ?? []).some(tile => Math.abs(tile.left - one.left) < 1
        && Math.abs(tile.top - one.top) < 1 && Math.abs(tile.width - one.width) < 1);
}

// Whether a tile's top lies under all of a row that `spans` the screen
// `from` one place `to` another, but for SHORT at either end.
function holds(tile, spans) {
    return tile.left <= spans.from + SHORT && tile.left + tile.width >= spans.to - SHORT;
}

// The tile the row stands on, from the `tiles` on the glass, the one it
// was drawn `on` and what the row `spans`: that one while it's on the
// glass yet; else another whose top is level with it under the row, as
// the column's upper row is where her window is taken into that column;
// null where the row has no ground. With no tiles said nothing is known
// gone, and it stands on its own.
function under(tiles, on, spans) {
    if (!on || on.floors || !tiles || among(tiles, on)) {
        return on ?? null;
    }
    return (tiles ?? []).find(tile => Math.abs(tile.top - on.top) < 1 && holds(tile, spans))
        ?? null;
}

// Whether the row's ground is gone from under it (under()).
function gone(tiles, on, spans) {
    return Boolean(on) && under(tiles, on, spans) === null;
}

// The screen's floor as a tile, its top the screen's `bottom`, all the
// way `across`: the ground under everything, which a row may land on,
// and lie on where her workspace is left empty (Letters.floor()).
function floor(across, bottom) {
    return { left: 0, top: bottom, width: across, floors: true };
}

// The ground a row comes down on from a top at `level`, its own gone:
// the highest top lower than that under her seat there, which `spans`
// so much of the screen, or the floor (floor()): where she comes down
// herself, falling from that seat (MarginCatFalls.js's under).
function lands(tiles, spans, level, ground) {
    return (tiles ?? []).filter(tile => !tile.floats && tile.top > level + 1
        && tile.top < ground.top && tile.left <= spans.from
        && tile.left + tile.width >= spans.to)
        .sort((one, other) => one.top - other.top)[0] ?? ground;
}

// The stretch of the screen a row takes up, the ledge as it `lies`
// drawn at her seat `drawn`, she so `wide` and the `puppy` on it as
// the ledge stands, or null: her seat and all out to its far edge.
function spans(lies, drawn, wide, puppy) {
    const his = puppy ? Letters.put(lies, puppy.x) : drawn.x;
    return { from: Math.min(drawn.x, his),
        to: Math.max(drawn.x + wide, his + (puppy ? Letters.SQUARE * lies.pixel : 0)) };
}

// What the ledge makes of the ground under a row that's up, drawn `on`
// a tile with no top of the puppy's own apart from it (`kept`: that
// tile, what the row `spans`, and whether her seat is said), as she
// does `now` over her own `column`. Her screen hears every tile only
// while somebody asks, and her own always (MarginCat.travels), so the
// row `asks` wherever its tile is no longer hers, and judges nothing
// until they're `heard`. Then it's `on` the tile under it (under()),
// which it `holds` to, nothing planned, for as long as she sits with
// no seat said, as she does for the moment niri takes her window into
// a column (a real niri, 2026-12-17: pile and puppy were gone in that
// frame); and with none under it, it `falls` once she's left.
function reads(kept, now, column) {
    const asks = Boolean(kept.on) && !kept.on.floors && !among([column], kept.on);
    if (!(asks && now.heard)) {
        return { asks, on: kept.on, holds: false, falls: false, waits: asks };
    }
    const on = under(now.tiles, kept.on, kept.spans);
    const unsat = !kept.seated && Boolean(now.sitting);
    return { asks, on: on ?? kept.on, holds: on !== null && unsat, falls: on === null && !unsat,
        waits: on === null && unsat };
}

// What she does `now` as the ledge takes it, a row up and drawn at
// `drawn`: fallen or ridden from her seat to one on another level, her
// own `column`'s, she never set off for it and her screen says no seat
// to be (a real niri, 2026-12-17: her window taken into a column, she
// fell down its upper row's face to her seat on the lower). To the
// puppy it's her leaving for that seat, over the tiles as they're
// heard, so it goes after her by the ways there are and never by the
// air once she sits.
function leaves(now, drawn, column) {
    const sunk = Boolean(drawn && now.home && now.place && now.heard && column) && !now.bound
        && !(now.departing || now.sitting || now.moving || now.riding || now.held || now.landed)
        && Math.abs(now.home.y - drawn.y) >= 0.5;
    return sunk ? Object.assign({}, now, { departing: true, bound: { x: now.home.x,
        y: now.home.y, left: 0, column, tops: null, tiles: now.tiles } }) : now;
}

// How long a fall of so `deep` has lasted at a fall's `speed`
// (Ways.fallen, turned about), in seconds.
function lasted(speed, deep) {
    return deep <= speed.reaches ? Math.sqrt((2 * Math.max(0, deep)) / speed.gravity)
        : speed.until + (deep - speed.reaches) / speed.most;
}

// One turn of a row's fall, its ground gone (reads()): the letters, the
// laid bag and the puppy go down as one piece, all at one speed, at
// her fall's weight (Ways.falling, for a cat of her `cell` and `tall`),
// and beside her wherever she's straight over or under where the row
// is drawn (`her`, else null): as she falls, since she set off first,
// and as she rides the edge of a window niri grows into the place,
// which is faster than a fall and would have the row behind that
// window, the ledge being drawn under the windows. Where a window
// grown from under her lifts her, it rises with her. From `fall`, how
// it fell so far ({ from, at }, null as it begins), the row's `y` now
// and the y it lands at (`to`), by the `clock` in ms: its new `y`,
// whether it's `landed`, and the `fall` to give the next turn, counted
// from where it is so a row she leaves goes on down with no hitch.
function falls(fall, at) {
    const speed = Ways.falling({ cell: at.cell, tall: at.tall });
    const begun = fall ?? { from: at.y, at: at.clock };
    if (at.her !== null && at.her < at.y) {
        return { y: at.her, landed: false, fall: { from: at.her, at: at.clock } };
    }
    const own = begun.from + Ways.fallen(speed, (at.clock - begun.at) / 1000);
    const y = Math.min(at.to, Math.max(at.y, own, at.her ?? at.y));
    return { y, landed: y >= at.to - 0.5, fall: { from: begun.from,
        at: at.clock - lasted(speed, y - begun.from) * 1000 } };
}

// The drawings it falls and lands in with its bag off. Stand-ins until
// the cat's session has drawn its seated fall and its landing: true
// from its stand and from lying, a change of body in one frame from a
// sit.
const BARE = { drops: ["puppyDroppingA", "puppyDroppingB"], lands: "puppyLanding" };

// How near the ground its legs come down for it, in the screen's pixels.
const NEARS = 48;

// The drawings for a puppy as the ledge `stands`: its bag on, a letter
// in its jaws too, or neither.
function drawn(stands) {
    const laden = stands.puppy.set === "laden";
    return laden ? Rounds.ALOFT[stands.held === null ? "bag" : "both"] : BARE;
}

// The ledge as it `stood` when its ground went, the puppy now in its
// falling drawing, legs out and, `left` so far to fall, down for the
// ground; all else as it lay.
function aloft(stood, left) {
    return stood.puppy === null ? stood : Object.assign(Mail.copied(stood), { beat: "falls",
        puppy: Object.assign({}, stood.puppy,
            { pose: drawn(stood).drops[left <= NEARS ? 1 : 0] }) });
}

// Its landing as a showing (Posts.shows), from how the ledge `stood`
// when its ground went: the squash, held as any landing of its is, and
// then as it was, so what's wanted next is planned from there.
function thuds(stood, at) {
    const to = Mail.script(stood, at);
    if (stood.puppy !== null) {
        Mail.show(to, Rounds.AIRS.lands, "lands",
            { puppy: Object.assign({}, stood.puppy, { pose: drawn(stood).lands }) });
    }
    return { steps: to.steps, ends: to.steps.reduce((ms, step) => ms + step.ms, 0),
        done: Mail.copied(stood) };
}
