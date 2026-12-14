// The margin cat's plays that cover ground, once Joel has left the keys (MarginCatPlays.js
// draws which): hops along its window's top, a dash to the far end of it and back, and a
// string drawn along the top that it runs after and pounces on (Joel, 2026-12-14: "hopping
// around, chasing string, dashing around", "not so confined and static"). Each is a way of
// the walk's own beats, as MarginCatGames.js's plays are, and keeps their rules; its runs are
// MarginCatRuns.js's gallop, and the string goes on a track beside the cat's beats as the
// yarn does, drawn by Games.frame. Every other play is handed on to Games. Imported as Chases.
.pragma library
.import "MarginCat.js" as MarginCat
.import "MarginCatGames.js" as Games
.import "MarginCatRuns.js" as Runs
.import "MarginCatWays.js" as Ways

// Its hops along the top: how far each goes and how high, in cells, half its own length and
// an eighth of it, as high as the gap leaves clear over its ears, so they read as hops rather
// than leaps and the screen's edge cuts none on the top row; how many, as its room allows;
// and how long it crouches before each and after, in ms, quicker than a lone hop's, since it
// bounces on.
const HOPS = { cells: 8, rises: 2, least: 2, most: 3, crouches: 150, lands: 110 };
// Its dash: how far it runs out, in cells, from three of its lengths to fifteen, two
// seconds' run at the most, stopping a length short of its room's end; how far past where it
// sat it runs back, two lengths where there's room; and how long it looks about at each end,
// in ms.
const DASH = { least: 48, most: 240, short: 16, past: 32, looks: 400 };
// The string: how far past its paws it stops, in cells, as the yarn does; how far it darts
// each time it slips away, three of the cat's lengths, a short run; how many times at the
// most; and how long its sliding in, each dart and its whisking off take at the least, in ms,
// longer from further off (Games.rolls).
const STRING = { near: 2, darts: 48, most: 3, comes: 1200, slips: 300, goes: 900 };
// The string's drawings by the theme's names, lying and as it goes, turning as the yarn's do.
const DRAWN = { still: "string", moving: ["stringWigglingA", "stringWigglingB"] };

// A run of `cells` the way `dir`, a beat named runs.
function runs(way, dir, cells) {
    const to = { x: way.x + dir * cells * way.at.cell, y: way.y };
    Ways.leg(way, "holds", to, Runs.leg(cells, way.at.slowdown, "runs"));
}

// Two or three hops the way `dir`, each from a crouch to a crouch, as many as fit in the
// room `ahead`; null where two don't.
function hops(at, dir, ahead) {
    const times = Math.min(HOPS.most, Math.floor(ahead / (HOPS.cells * at.cell) + 1e-6));
    if (times < HOPS.least) {
        return null;
    }
    const way = Ways.begun(Object.assign({}, at, { facing: dir }), at.seat);
    for (let i = 0; i < times; i++) {
        Ways.holds(way, "crouches", HOPS.crouches);
        Ways.leap(way, { x: way.x + dir * HOPS.cells * at.cell, y: way.y }, HOPS.rises, "hops");
        Ways.holds(way, "lands", HOPS.lands);
    }
    return Games.played("hops", way, dir);
}

// A dash the way `dir`: its ears go up, it eyes the far end as long as it thinks, gathers
// itself, and runs for it, stopping dead in a crouch a length short; looks about; turns, and
// runs back past where it sat as far as the room `behind` lets it, to stop crouched and look
// about again. Null with too little room `ahead` to run, or none behind to draw back into.
function dash(at, dir, ahead, behind) {
    const c = at.cell;
    const out = Math.min(DASH.most, Math.floor(ahead / c + 1e-6) - DASH.short);
    if (out < DASH.least || behind < 2 * c) {
        return null;
    }
    const past = Math.max(0, Math.min(DASH.past, Math.floor(behind / c + 1e-6) - 1));
    const way = Ways.begun(Object.assign({}, at, { facing: dir }), at.seat);
    Ways.holds(way, "notices", Games.NOTICES);
    Ways.holds(way, "eyes", Games.EYES + (at.pause ?? 0));
    Games.gathers(way, dir);
    runs(way, dir, out);
    Ways.holds(way, "lands", MarginCat.LANDS);
    Ways.holds(way, "looks", DASH.looks);
    way.facing = -dir;
    Ways.holds(way, "turns", MarginCat.TURNS);
    runs(way, -dir, out + past);
    Ways.holds(way, "lands", MarginCat.LANDS);
    Ways.holds(way, "looks", DASH.looks);
    return Games.played("dash", way, -dir);
}

// The string's track on each of `way`'s legs from the one numbered `first`: lying at `x`,
// its left, the way it last went.
function lies(way, first, x, facing) {
    for (const one of way.legs.slice(first)) {
        one.track = { from: x, to: x, facing };
    }
}

// The string, the way `dir`: it slides out from behind its room's edge to lie by the cat's
// paws as it sits; its ears go up, it eyes it, and reaches a paw for it, and the string slips
// off a short run ahead; it runs after it, gathers itself, leaps and pins it, and the string
// slips away again, as many times as fit in the room `ahead`, three at the most; then it's
// whisked off behind the edge as the cat sits and watches it go. Each beat holds the string's
// own track, since they come round again and a track by a beat's name would hold only one.
// Null with no room for the string to lie and slip away once.
function string(at, dir, ahead, within) {
    const c = at.cell;
    const x = at.seat.x;
    const reach = Math.floor((ahead - at.wide) / c + 1e-6) - STRING.near - 1;
    const times = Math.min(STRING.most, Math.floor(reach / STRING.darts));
    if (times < 1) {
        return null;
    }
    const past = cells => (dir > 0 ? x + at.wide + cells * c : x - at.wide - cells * c);
    const far = Math.floor(ahead / c) + 1;
    const way = Ways.begun(Object.assign({}, at, { facing: 0 }), at.seat);
    const last = () => way.legs[way.legs.length - 1];
    let lain = past(STRING.near);
    Ways.holds(way, "waits", Games.rolls(far - STRING.near, STRING.comes));
    last().track = { from: past(far), to: lain };
    way.facing = dir;
    let from = way.legs.length;
    Ways.holds(way, "notices", Games.NOTICES);
    Ways.holds(way, "eyes", Games.EYES + (at.pause ?? 0));
    Ways.holds(way, "bats", Games.BATS);
    lies(way, from, lain, -dir);
    for (let i = 1; i <= times; i++) {
        const slipped = past(STRING.near + i * STRING.darts);
        Ways.holds(way, "follows", Games.rolls(STRING.darts, STRING.slips));
        last().track = { from: lain, to: slipped };
        lain = slipped;
        from = way.legs.length;
        // Up to the string, as far short of it as it first lay, then onto it, its front paws
        // on the string's drawing, as it lands on the yarn.
        const stands = lain - dir * (STRING.near * c + at.wide);
        runs(way, dir, Math.round(Math.abs(stands - way.x) / c));
        Games.gathers(way, dir);
        Ways.leap(way, { x: lain - dir * (at.wide / 2), y: at.seat.y }, Games.LEAPS_UP);
        Ways.holds(way, "lands", MarginCat.LANDS);
        Ways.holds(way, "pins", Games.PINS);
        lies(way, from, lain, dir);
    }
    const gone = Math.round(Math.abs(past(far) - lain) / c);
    Ways.holds(way, "sends", Games.rolls(gone, STRING.goes));
    last().track = { from: lain, to: past(far) };
    return Games.played("string", way, dir, { within, drawn: DRAWN });
}

// A play from where the cat sits, `at` as Games.play takes it: "hops", "dash" or "string",
// toward the more room, null where there's too little for it; any other `kind` is Games's.
// It ends where it stops, and the scene walks it back from there.
function play(kind, at) {
    if (kind !== "hops" && kind !== "dash" && kind !== "string") {
        return Games.play(kind, at);
    }
    const spare = Games.room(at);
    if (spare === null) {
        return null;
    }
    const dir = spare.right >= spare.left ? 1 : -1;
    const ahead = dir > 0 ? spare.right : spare.left;
    const behind = dir > 0 ? spare.left : spare.right;
    if (kind === "hops") {
        return hops(at, dir, ahead);
    }
    if (kind === "dash") {
        return dash(at, dir, ahead, behind);
    }
    const within = { left: at.seat.x - spare.left, right: at.seat.x + at.wide + spare.right };
    return string(at, dir, ahead, within);
}
