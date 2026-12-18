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
// the screen's pixels, half the puppy's square on his laptop: a
// column's row is narrower than the lone window was, and at a quarter
// the row fell alone from beside her, nine pixels of the puppy past the
// end of the top that stood under it, she up there yet (a real niri,
// 2026-12-18; E6N55C: "a fall is only for ground truly gone").
const SHORT = 16;

// Whether `one` is a tile among `tiles`, each a { left, top, width }.
function among(tiles, one) {
    return Boolean(one) && (tiles ?? []).some(tile => tile && Math.abs(tile.left - one.left) < 1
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
// gone, and it stands on its own. Her screen says the tiles as they're
// seen on the glass, one cut by its edge as far as it's seen and one
// scrolled off it not at all, so only the part of the row on the glass,
// which is `across` so far, is asked a top: none of it there, as where
// niri scrolls its window off, it stands on its own too.
function under(tiles, on, spans, across) {
    const seen = { from: Math.max(0, spans?.from ?? 0), to: Math.min(across, spans?.to ?? 0) };
    if (!on || on.floors || !tiles || seen.to <= seen.from || among(tiles, on)) {
        return on ?? null;
    }
    return tiles.find(tile => Math.abs(tile.top - on.top) < 1 && holds(tile, seen)) ?? null;
}

// Whether the row's ground is gone from under it (under()).
function gone(tiles, on, spans, across) {
    return Boolean(on) && under(tiles, on, spans, across) === null;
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

// Whether the puppy is all there is of a row, as the ledge `stands`:
// packed, its bag on, stood or in a stride on the ledge's own level,
// nothing laid and no bag down, as it is on its way after her (a real
// niri under load, 2026-12-17: her window was taken into a column as it
// ran the last of its way to her, and it ran on, hailed and stood where
// no window was).
function afoot(stands) {
    return ["laden", "afoot"].includes(stands.puppy?.set) && (stands.puppy.lifted ?? 0) === 0
        && stands.lie.length === 0 && stands.bag === null;
}

// The stretch of the screen a row takes up, the ledge as it `lies`
// drawn at her seat `drawn`, she so `wide` and the `puppy` on it as
// the ledge stands, or null: her seat and all out to its far edge. With
// no seat `drawn`, as for a puppy afoot with nothing laid at her seat to
// be (afoot()), its own square alone.
function taken(lies, drawn, wide, puppy) {
    const his = puppy ? Letters.put(lies, puppy.x) : drawn.x;
    if (drawn === null) {
        return { from: his, to: his + Letters.SQUARE * lies.pixel };
    }
    return { from: Math.min(drawn.x, his),
        to: Math.max(drawn.x + wide, his + (puppy ? Letters.SQUARE * lies.pixel : 0)) };
}

// Whether she's on her ground yet, sat or on a wander along it, from
// what she does `now`: not off for another window, between workspaces,
// riding her window, in his hand or let go. With no seat said for her
// so, niri is laying her window out anew (a real niri, 2026-12-18: her
// window was taken into a column as she wandered along its top, and
// pile and puppy were gone in that frame, the puppy back by the
// screen's top).
function stays(now) {
    return Boolean(now.place)
        && !(now.departing || now.moving || now.riding || now.held || now.landed);
}

// Whether the row lingers where it's `laid`: her seat is said elsewhere, her
// `home`, as niri lays her window out anew under her, and she's neither there
// nor on her walk to it, sat by the row yet or at play. The puppy packs as she
// sets off for a seat and not as one is said (E6N55C, 2026-12-18): packed at
// that word it sprang off over the screen's top beside a cat who played on,
// and was seated again where she was.
function lingers(home, laid, now) {
    return Boolean(home && laid) && !now.walking && stays(now)
        && !Letters.there(now.place, home) && !Letters.there(laid, home);
}

// Where a row that's `hers` (laid by her, or the puppy afoot on her
// top) is drawn as niri moves her own window with her on it, from what
// she does `now`: at her place, each frame, for as long as her screen
// says she's `borne` by it, so the row is on her window and goes where
// her window goes, nothing fallen and nothing packed (Joel, 2026-12-16
// 06:19Z: "instead of staying fixed on the window it is perched on,
// same with the dog & mail &etc"; a real niri, 2026-12-18: her window
// put out of its stack, she rode it and pile, bag and puppy fell to the
// floor), and once more the turn after she `bore` it, set down where
// her window rests: niri's slide ends between two frames, so the last
// she's borne is short of it (a real niri, 2026-12-18: by 148 px and 88
// down, the puppy left in the air behind her). It keeps the `lead` it
// had of her as her ride began (what she last `bore`, null before it),
// drawn `at` her seat and she strolled off it, so it goes as far as
// she goes and no further: borne to her place it leapt that lead in
// one frame, past her window's edge (a real niri, 2026-12-18: 120 px,
// the letter out of sight and the bag cut in half). Null where she
// isn't, or the row isn't hers.
function borne(now, hers, bore, at) {
    if (!(hers && (now.borne || bore) && now.place)) {
        return null;
    }
    const lead = bore ? bore.lead : at.x - now.place.x;
    return { x: now.place.x + lead, y: now.place.y, lead };
}

// What the ledge makes of the ground under a row that's up, drawn `on`
// a tile with no top of the puppy's own apart from it (`kept`: that
// tile, what the row `spans` of a screen so far `across`, and whether
// her seat is said), as she
// does `now` over her own `column`. Her screen hears every tile only
// while somebody asks, and her own always (MarginCat.travels), so the
// row `asks` wherever its tile is no longer hers, and judges nothing
// until they're `heard`. Then it's `on` the tile under it (under()),
// which it `holds` to, nothing planned, for as long as she's there
// with no seat said (stays()), as for the moment niri takes her window
// into a column (a real niri, 2026-12-17: pile and puppy were gone in
// that frame), though never while she's away, in the overview or a
// shared screen, where it's gone with her as ever; and with none under
// it, it `falls`, ground gone beating that hold, but where her seat is
// said `level` with it yet: her window made narrower is no ground
// gone, and it goes to her along her top as ever. A puppy `afoot`
// (afoot()) is no row laid by her, and its top gone it falls even so.
// Landed on the floor, which is nobody's tile, it's held to there as
// she's unsaid yet. And where her seat is said elsewhere and she sits
// where she sat yet, it's her own window niri has moved from under them
// both and she not yet off with it: the row `holds` as she does, that
// ground moved and not gone (a real niri at a sixteenth of its pace,
// 2026-12-18: her window taken back into its stack, the tiles were
// heard before she rode, and pile, bag and puppy fell and shook).
function reads(kept, now, column) {
    const asks = Boolean(kept.on) && !kept.on.floors && !among([column], kept.on);
    const unsat = !kept.seated && stays(now);
    if (!(asks && now.heard)) {
        return { asks, on: kept.on, holds: Boolean(kept.on?.floors) && unsat, falls: false,
            waits: asks };
    }
    const on = under(now.tiles, kept.on, kept.spans, kept.across);
    const bides = on === null && kept.seated && Boolean(now.sitting && now.home && now.place)
        && stays(now) && !Letters.there(now.place, now.home);
    const drops = on === null && !bides && (kept.afoot || !kept.level);
    return { asks, on: on ?? kept.on, holds: (on !== null && unsat) || bides, falls: drops,
        waits: false };
}

// What she does `now` as the ledge takes it, a row up and drawn at
// `drawn`: fallen or ridden from her seat to one on another level, her
// own `column`'s, she never set off for it and her screen says no seat
// to be (a real niri, 2026-12-17: her window taken into a column, she
// fell down its upper row's face to her seat on the lower). To the
// puppy it's her leaving for that seat, over the tiles as they're
// heard, so it goes after her by the ways there are and never by the
// air once she sits; and so it stays until she sits, the ledge drawn
// at that seat by then, which the seat to be it `last` heard, one that
// `fell` so, says.
function leaves(now, drawn, column, last) {
    const free = Boolean(drawn && now.home && now.place && now.heard && column) && !now.bound
        && !(now.departing || now.sitting || now.moving || now.riding || now.held || now.landed);
    const sunk = free && (Math.abs(now.home.y - drawn.y) >= 0.5
        || (Boolean(last?.fell) && Letters.there(last, now.home)));
    return sunk ? Object.assign({}, now, { departing: true, bound: { x: now.home.x,
        y: now.home.y, left: 0, column, tops: null, tiles: now.tiles, fell: true } }) : now;
}

// What she does `now` as the ledge takes it, a row up and `drawn` where
// she's bound and she there herself, in her landing yet (a real niri,
// 2026-12-17: her last window closed, the row came down beside her and
// the puppy packed it for the seat it lay at, and sprang): to the
// ledge she sits there already, so the row lies as it lay.
function arrives(now, drawn) {
    const down = Boolean(drawn && now.bound && now.place)
        && Letters.there(now.bound, drawn) && Letters.there(now.place, drawn);
    return down ? Object.assign({}, now, { home: { x: drawn.x, y: drawn.y }, sitting: true,
        departing: false, bound: null }) : now;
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
// is drawn (`her`, else null), at her height however she comes down:
// she set off first, and they fall in front of the window niri grows
// into the place as one piece (MarginCat.inFront raises her surface,
// the ledge on it, for the fall's leg), so a row behind her would be
// two falls. Where a window grown from under her lifts her, it rises
// with her. From `fall`, how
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
    // Beside her it's at her height and no lower: its own fall would edge
    // it past her a turn and back the next.
    const own = at.her ?? begun.from + Ways.fallen(speed, (at.clock - begun.at) / 1000);
    const down = Math.min(at.to, Math.max(at.y, own));
    // Landed, it's on its ground to the pixel, not the half a pixel short it was let land at.
    const landed = down >= at.to - 0.5;
    const y = landed ? at.to : down;
    return { y, landed, fall: { from: begun.from,
        at: at.clock - lasted(speed, y - begun.from) * 1000 } };
}

// The drawings it falls and lands in with its bag off: from its sit
// side on to him or facing out, ears flown up and paws hanging, down on
// its haunches as it lands, its head two rows lower there, so a letter
// in its jaws goes as far `down`; and from lying or afoot, as it drops
// from the screen's top, legs out and then down for the ground.
const BARE = {
    sat: { drops: ["puppySettlingFalling", "puppySettlingFalling"],
        lands: "puppySettlingLanding", down: 2,
        shakes: ["puppySettlingShakingA", "puppySettlingShakingB"] },
    out: { drops: ["puppyWaitingFalling", "puppyWaitingFalling"],
        lands: "puppyWaitingLanding", down: 2,
        shakes: ["puppyWaitingShakingA", "puppyWaitingShakingB"] },
    low: { drops: ["puppyDroppingA", "puppyDroppingB"], lands: "puppyLanding", down: 0 }
};

// Its shake after a fall, the six turns of her own over 320 ms
// (MarginCatFalls.js's SHAKES) in whole frames.
const SHAKES = [3, 3, 4, 3, 3, 3];

// How near the ground its legs come down for it, in the screen's pixels.
const NEARS = 48;

// The drawings for a puppy as the ledge `stands`: its bag on, a letter
// in its jaws too, or its bag off as it sits or doesn't.
function poses(stands) {
    const { set, pose } = stands.puppy;
    if (set === "laden") {
        return Object.assign({ down: 0 }, Rounds.ALOFT[stands.held === null ? "bag" : "both"]);
    }
    const sat = set === "sat" || set === "offering";
    return BARE[!sat ? "low" : pose === Mail.DRAWN.turned ? "out" : "sat"];
}

// The ledge as it `stood` when its ground went, a puppy afoot stood
// with its bag on where it was in its stride (afoot()), so that's what
// it falls from and is as it's landed; all else as it stood.
function halted(stood) {
    if (!afoot(stood)) {
        return stood;
    }
    const to = { now: Mail.copied(stood) };
    Rounds.stood(to, stood.puppy.x, stood.puppy.faces);
    to.now.puppy.past = stood.puppy.past ?? 0;
    return Object.assign(to.now, { beat: "" });
}

// The ledge as it `stood` when its ground went, the puppy now in its
// falling drawing, legs out and, `left` so far to fall, down for the
// ground; all else as it lay.
function aloft(stood, left) {
    return stood.puppy === null ? stood : Object.assign(Mail.copied(stood), { beat: "falls",
        puppy: Object.assign({}, stood.puppy,
            { pose: poses(stood).drops[left <= NEARS ? 1 : 0] }) });
}

// Its landing as a showing (Posts.shows), from how the ledge `stood`
// when its ground went: the squash, held as any landing of its is, and
// then as it was, so what's wanted next is planned from there. Sat,
// its jaws free, it shakes the fall off first as she does hers, once
// and only here (Joel, 2026-12-17: "way less care and attention than
// the kitty"): the two drawings of its shake turn about, its body and
// feet the landed drawing's own, so nothing by it moves.
function thuds(stood, at) {
    const to = Mail.script(stood, at);
    const kind = poses(stood);
    Mail.show(to, Rounds.AIRS.lands, "lands", {
        puppy: Object.assign({}, stood.puppy, { pose: kind.lands }),
        held: stood.held && Object.assign({}, stood.held, { y: stood.held.y + kind.down })
    });
    if (kind.shakes && stood.held === null) {
        SHAKES.forEach((held, turn) => {
            Mail.show(to, held, "shakes",
                { puppy: Object.assign({}, stood.puppy, { pose: kind.shakes[turn % 2] }) });
        });
    }
    return { steps: to.steps, ends: to.steps.reduce((ms, step) => ms + step.ms, 0),
        done: Mail.copied(stood) };
}
