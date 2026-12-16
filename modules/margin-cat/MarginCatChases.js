// The margin cat's plays that cover ground, once Joel has left the keys (MarginCatPlays.js
// draws which): hops along its window's top, a dash to the far end of it and back, and a
// butterfly that flies in along the top, which it runs after and pounces at and never
// catches (Joel, 2026-12-14: "hopping around, chasing string, dashing around", "not so
// confined and static"; and of the string first drawn for it, a line lying in waves: "there
// was also something that looked like a snake or something? not a fan of that"). Each is a
// way of the walk's own beats, as MarginCatGames.js's plays are, and keeps their rules; its
// runs are MarginCatRuns.js's gallop, and the butterfly goes on a track beside the cat's
// beats as the yarn does, drawn by Games.frame. Every other play is handed on to Games.
// Imported as Chases.
.pragma library
.import "MarginCat.js" as MarginCat
.import "MarginCatGames.js" as Games
.import "MarginCatRuns.js" as Runs
.import "MarginCatWays.js" as Ways

// Its hops along the top: how far each goes and how high, in cells, half its own length and
// a quarter of it, a cell under what its leap's drawings leave clear over its ears
// (Ways.ROOM_OVER), so the screen's edge cuts none on the top row (Joel, 2026-12-14: "the
// cat's jump looks very low"); how many, as its room allows; and how long it crouches before
// each and after, in ms, quicker than a lone hop's, since it bounces on.
const HOPS = { cells: 8, rises: 4, least: 2, most: 3, crouches: 150, lands: 110 };
// Its dash: how far it runs out, in cells, from three of its lengths to fifteen, two
// seconds' run at the most, stopping a length short of its room's end; how far past where it
// sat it runs back, two lengths where there's room; and how long it looks about at each end,
// in ms.
const DASH = { least: 48, most: 240, short: 16, past: 32, looks: 400 };
// The butterfly: how far past its paws it comes down, in cells, as the yarn stops; how far
// it flits each time it gets away, three of the cat's lengths, a short run; how many times at
// the most; and how long its flying in, each flit and its flying off take at the least, in
// ms, longer from further off (Games.rolls).
const BUTTERFLY = { near: 2, flits: 48, most: 3, comes: 1200, slips: 300, goes: 900 };
// The butterfly's drawings by the theme's names: resting side on, its wings shut over its
// back and parted now and then, as one perched fans them, never spread flat (Joel,
// 2026-12-16: "it often still reminds me of a beetle"); and flying, seen from behind, its
// wings up, half down, spread and half up by turns, each held about `beats` ms however fast
// it goes, so they never glide still as it slows; and how high it flies, in the cat's cells,
// about her eyes' height as she sits.
const DRAWN = { still: "butterfly", fanned: "butterflyFanned", flies: 6, beats: 60,
    moving: ["butterflyUp", "butterflyHalf", "butterflyOpen", "butterflyHalf"] };
// Perched, how long its wings stay `shut` before they part, how long `parted`, how often
// after (`every`), and how long before it flies they're shut again at the least (`clear`),
// in ms.
const FANS = { shut: 500, parted: 240, every: 740, clear: 100 };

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

// The butterfly's track on each of `way`'s legs from the one numbered `first`: resting at
// `x`, its left, the way it last went.
function lies(way, first, x, facing) {
    for (const one of way.legs.slice(first)) {
        one.track = { from: x, to: x, facing };
    }
}

// When, through a play's `beats`, the butterfly parts its wings: from FANS.shut ms after it
// comes down, FANS.parted long each FANS.every, and never within FANS.clear of flying again,
// so no drawing of it shows for a moment only.
function fans(beats) {
    const found = [];
    let since = null;
    for (const beat of beats) {
        const perched = beat.track && beat.track.from === beat.track.to;
        if (perched && since === null) {
            since = beat.begins;
        } else if (!perched && since !== null) {
            const last = beat.begins - FANS.clear - FANS.parted;
            for (let at = since + FANS.shut; at <= last; at += FANS.every) {
                found.push([at, at + FANS.parted]);
            }
            since = null;
        }
    }
    return found;
}

// The butterfly, the way `dir`: it flies in over the screen's edge on that side (Joel,
// 2026-12-16: "disappearing at a window edge instead of a screen edge"), already as high as
// it flies (`aloft` from there), to come down by the
// cat's paws as it sits; its ears go up, it eyes it, and reaches a paw for it, and the
// butterfly flits off a short run ahead; it runs after it, gathers itself and leaps at it,
// and as it lands the butterfly is off again from under its nose, as many times as fit in
// the room `ahead`, three at the most; the last time it flies off over the screen's edge, still
// up as it goes (`aloft` to there), as the cat sits and watches it go. It's never pinned:
// what she catches is the yarn. Each beat holds
// the butterfly's own track, since they come round again and a track by a beat's name would
// hold only one. Null with no room for the butterfly to come down and get away once.
function butterfly(at, dir, ahead, within) {
    const c = at.cell;
    const x = at.seat.x;
    const reach = Math.floor((ahead - at.wide) / c + 1e-6) - BUTTERFLY.near - 1;
    const times = Math.min(BUTTERFLY.most, Math.floor(reach / BUTTERFLY.flits));
    if (times < 1) {
        return null;
    }
    const past = cells => (dir > 0 ? x + at.wide + cells * c : x - at.wide - cells * c);
    // Wholly past the screen's edge on the side it plays.
    const off = dir > 0 ? at.across : -at.wide;
    const way = Ways.begun(Object.assign({}, at, { facing: at.facedIn ?? 0 }), at.seat);
    const last = () => way.legs[way.legs.length - 1];
    let lain = past(BUTTERFLY.near);
    Ways.holds(way, "waits", Games.rolls(Math.abs(off - lain) / c, BUTTERFLY.comes));
    last().track = { from: off, to: lain, aloft: "from" };
    way.facing = dir;
    let from = way.legs.length;
    Ways.holds(way, "notices", Games.NOTICES);
    Ways.holds(way, "eyes", Games.EYES + (at.pause ?? 0));
    Games.stares(way);
    Games.bats(way);
    lies(way, from, lain, -dir);
    for (let i = 1; i <= times; i++) {
        const slipped = past(BUTTERFLY.near + i * BUTTERFLY.flits);
        Ways.holds(way, "follows", Games.rolls(BUTTERFLY.flits, BUTTERFLY.slips));
        if (i === 1) {
            Games.setsDown(way);
        }
        last().track = { from: lain, to: slipped };
        lain = slipped;
        from = way.legs.length;
        // Up to the butterfly, as far short of it as it first came down, then at it, its
        // front paws on the butterfly's square, as it lands on the yarn.
        const stands = lain - dir * (BUTTERFLY.near * c + at.wide);
        runs(way, dir, Math.round(Math.abs(stands - way.x) / c));
        Games.gathers(way, dir);
        Ways.leap(way, { x: lain - dir * (at.wide / 2), y: at.seat.y }, Games.LEAPS_UP);
        Ways.holds(way, "lands", MarginCat.LANDS);
        lies(way, from, lain, dir);
    }
    Ways.holds(way, "sends", Games.rolls(Math.abs(off - lain) / c, BUTTERFLY.goes));
    last().track = { from: lain, to: off, aloft: "to" };
    const playing = Games.played("butterfly", way, dir, { within, drawn: DRAWN });
    playing.yarn.fans = fans(playing.beats);
    return playing;
}

// A play from where the cat sits, `at` as Games.play takes it: "hops", "dash" or
// "butterfly", toward the more room, null where there's too little for it; any other `kind`
// is Games's. It ends where it stops, and the scene walks it back from there.
function play(kind, at) {
    if (kind !== "hops" && kind !== "dash" && kind !== "butterfly") {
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
    return butterfly(at, dir, ahead, { left: 0, right: at.across });
}
