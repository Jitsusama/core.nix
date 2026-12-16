// The margin's puppy, visiting the cat once Joel has left the keys (Joel,
// 2026-11-12: "bat balls of yarn and stuff? And maybe throw in a little
// puppy too?"): it comes onto her window's top by the screen's edge or
// from over its top (comes), trots to her, stands
// a moment as the cat notices it, goes down into a bow to play, its tail
// wagging, as the cat eyes it, gets up and sits as the cat answers with a
// hop where it sits, looks up after her as she's in the air and wags as
// she flicks an ear, then gets up, turns about, trots back and goes the
// way it came as the cat watches it go. No pose of it is one drawing held, and
// none is swapped for the next: it's brought from each into the next
// (Joel, 2026-12-15 19:39Z: "i want more attention on the dog"). The cat
// never leaves its seat. Its beats are the cat's way (MarginCatWays.js),
// so they keep the rules every play keeps, and the puppy is on a track of
// its own beside them, as the yarn is (MarginCatGames.js), and it never
// appears or goes in open space. MarginCatPlays.js says when it comes.
// Imported as Puppy.
.pragma library
.import "MarginCat.js" as MarginCat
.import "MarginCatGames.js" as Games
.import "MarginCatPosed.js" as Posed
.import "MarginCatWays.js" as Ways

// How long each beat it holds lasts, in ms at the theme's pace: the cat's
// ears going up as it stands, and the cat's eyes on it as it bows (as long
// as the cat thinks, besides). The cat's hop, and its ear after, are the
// hop and the look every play has (Games.HOP, Games.LOOKS).
const NOTICES = 160;
const BOWS = 650;
// How many of the cat's cells it stops short of the cat.
const NEAR = 2;
// Its trot, eight drawings in turn at the cat's size (Joel, 2026-12-14, of
// the four it walked in: "the puppy while walking looks like shit"): each
// fore leg goes with the hind leg across from it, its trunk dips as a pair
// lands, its head nods, its ear flops and its tail wags, so nothing of it
// is carried stiff. The theme's check reads this one line for the drawings
// it holds to that (modules/theme/checks.nix's puppyTrot), so it stays as
// it's written. Stopped, it stands on all four paws (STANDS), which takes
// the place of the stride its trot would show next (STOOD).
const TROTS = ["A", "AOn", "B", "BOn", "C", "COn", "D", "DOn"].map(on => "puppyTrotting" + on);
const STANDS = "puppyStanding";
const STOOD = "puppyTrottingB";
// Its bow to her, its own drawing: the ledge's puppy bows in another. It goes down into it
// through DOWN and wags in it, its tail swung between the two of WAGS_BOWED.
const BOWING = "puppyPlayBowing";
const DOWN = ["puppyCrouchingA", "puppyCrouchingB"];
const WAGS_BOWED = [BOWING, "puppyPlayBowingWag"];
// Its sit by her, turned three quarters her way and never square on to Joel (Joel,
// 2026-12-15 19:39Z: "he just starees at me"); its head up after her as she hops; and its
// tail wagging as she looks at it, swung between the two of WAGS_SAT.
const SITS = "puppySettling";
const LOOKS_UP = "puppyLookingUp";
const WAGS_SAT = ["puppySettlingWag", SITS];
// Stood three quarters round: what it rises into from its bow before it sits, and from its
// sit to go, drawn facing the way it came and then the way it goes. It stood side on between
// each, so it swung side on, round, side on (Joel, 2026-12-16 06:19Z: "natural flow").
const TURNING = "puppyTurning";
// Its turn about goes through its head square on, its body still the way it came and
// then the way it goes, as its round's does: it went from facing her to facing away in
// one mirrored step (Joel, 2026-12-16 06:19Z: "quality of its animations").
const VEERS = "puppyVeering";
// How long it shows each drawing between two poses, how long it's up before it turns,
// and each swing of its tail, in ms at the theme's pace: none under two frames at 60 Hz,
// and a wag about four swings a second.
const SHIFTS = 70;
const RISES = 100;
const WAGS = 130;
// How long her eyes are on it as it nears her, and after it has turned to go.
const EYED = 1500;
// Its ways onto her top and off it, where her room's end isn't the screen's
// edge (Joel, 2026-12-16 06:19Z: "i see things like balls and butterflies
// disappearing at a window edge instead of a screen edge"; 2026-12-14: "I
// want them to be brought in"). An end within LEAPS of its own length of
// the screen's edge it bounds to from past that edge, in one drawing, ARC
// of its height over the ground at the most. Any other it drops in beside
// from wholly over the screen's top, as her yarn does: its legs out, then
// down for the ground, a fall of its own height taking `own` ms and no
// fall over `most`; squashed as it lands, its tail swung once as it
// settles; and it goes by a gather and a spring back up over the top.
const LEAPS = 1.5;
const ARC = 0.25;
const BOUNDS = "puppyBounding";
const FALLS = ["puppyDroppingA", "puppyDroppingB"];
const LANDS = "puppyLanding";
const SETTLES = "puppyStandingWag";
const GATHERS = "puppySquatting";
const SPRINGS = "puppySpringing";
const DROPS = { own: 150, most: 600, lands: 90, settles: 90, gathers: 90 };

// Its trot over `cells` of the cat's: at the pace the cat walks a way that
// long (MarginCat.js), so a short way is an amble and a long one never
// past a hurry, in `ms`; and its `stride`, the cells each drawing covers,
// two to three as each of the cat's covers, so its paws are always seen
// moving: it's drawn once a stride where she's drawn STEPS times, so its
// stride is the cells its pace covers in one of her steps' time, rounded
// up as her walk rounds them (MarginCatWays.js), so no drawing shows for
// less.
function trot(cells) {
    const pace = MarginCat.pace(cells);
    const steps = MarginCat.STEPS;
    const stride = Math.min(Math.max(Math.ceil((pace * MarginCat.STRIDE_SECONDS) / steps - 1e-6),
        MarginCat.SHORTEST_STRIDE / steps), MarginCat.LONGEST_STRIDE / steps);
    return { ms: (cells / pace) * MarginCat.MS, stride };
}

// How it comes onto her top from the side `dir` of the cat at `at`, her
// room `ahead` that way: `cells` past her to where its way begins, and
// what it `trots` from there. Where her room ends at her top's own end,
// at the screen's edge or within LEAPS of its length of it, that's just
// past the screen's edge, the room it's drawn within `wider` by the gap,
// which it `leaps`: past `edge` its middle is over open air, `span`
// across from where it's first whole past the screen's edge. Else it
// `drops` there, `from` that far over its ground in `ms`, its trot whole
// strides so none shows short where it lands.
function comes(at, dir, ahead) {
    const c = at.cell;
    const end = dir > 0 ? at.seat.x + at.wide + ahead : at.seat.x - ahead;
    const top = dir > 0
        ? Math.min(at.across, at.column ? at.column.left + at.column.width : at.across)
        : Math.max(0, at.column?.left ?? 0);
    const gap = Math.abs((dir > 0 ? at.across : 0) - end);
    if (Math.abs(end - top) < 0.5 && gap <= LEAPS * at.wide) {
        const cells = Math.floor((ahead + gap) / c) + 1;
        const leaps = gap > 0 ? {
            edge: end, span: gap + at.wide / 2, way: dir, arc: ARC * at.tall, wide: at.wide
        } : null;
        return { cells, trots: trot(cells - NEAR), wider: gap, leaps, drops: null };
    }
    const most = Math.floor((ahead - at.wide) / c);
    const cells = most - (most - NEAR) % trot(most - NEAR).stride;
    const from = at.seat.y + at.tall;
    const ms = Math.min(DROPS.most, DROPS.own * Math.sqrt(from / at.tall));
    return { cells, trots: trot(cells - NEAR), wider: 0, leaps: null, drops: { from, ms } };
}

// The visit from where the cat sits, `at`, as Games.play takes it. It
// comes from the side with more room, which must hold the puppy and the
// gap it stops short by; null where it has too little, so the scene moves
// on. `puppy` is its track by the cat's beats, from `gone`, where its way
// in begins (comes), to `near` the cat, facing it, and back.
function visit(at) {
    const spare = Games.room(at);
    if (spare === null) {
        return null;
    }
    const c = at.cell;
    const dir = spare.right >= spare.left ? 1 : -1;
    const ahead = dir > 0 ? spare.right : spare.left;
    if (ahead < NEAR * c + at.wide) {
        return null;
    }
    const x = at.seat.x;
    const past = cells => (dir > 0 ? x + at.wide + cells * c : x - at.wide - cells * c);
    const inward = comes(at, dir, ahead);
    const gone = past(inward.cells);
    const near = past(NEAR);
    const trots = inward.trots;
    const drops = inward.drops;
    const still = (more, ms) => Object.assign({ from: near, to: near, facing: -dir, ms }, more);
    const eyed = BOWS + (at.pause ?? 0);
    const leaves = [[TURNING, RISES, -dir], [VEERS, SHIFTS, -dir], [VEERS, SHIFTS, dir],
        [TURNING, SHIFTS, dir]];
    const lands = drops ? drops.ms + DROPS.lands + DROPS.settles : 0;
    const springs = drops ? DROPS.gathers + drops.ms : 0;
    const parts = trots.ms + RISES + 3 * SHIFTS + springs;
    const puppy = {
        within: {
            left: x - spare.left - (dir < 0 ? inward.wider : 0),
            right: x + at.wide + spare.right + (dir > 0 ? inward.wider : 0)
        },
        stride: trots.stride,
        near,
        leaps: inward.leaps,
        tracks: {
            waits: Object.assign({ from: gone, to: near, facing: -dir }, drops ? {
                first: [[FALLS[0], 0.6 * drops.ms], [FALLS[1], 0.4 * drops.ms],
                    [LANDS, DROPS.lands], [SETTLES, DROPS.settles]],
                falls: drops, ms: lands + trots.ms
            } : {}),
            notices: still({ pose: STANDS }),
            eyes: still({ first: DOWN.map(pose => [pose, SHIFTS]), wags: WAGS_BOWED }, eyed),
            crouches: still({ first: [[DOWN[1], SHIFTS], [TURNING, SHIFTS]], pose: SITS },
                Games.HOP.crouches),
            hops: still({ pose: LOOKS_UP }), lands: still({ pose: SITS }),
            looks: still({ wags: WAGS_SAT }, Games.LOOKS),
            watches: Object.assign({ from: near, to: gone, facing: dir, first: leaves, ms: parts },
                drops ? {
                    last: [[GATHERS, DROPS.gathers], [SPRINGS, drops.ms]], springs: drops
                } : {})
        }
    };
    const way = Ways.begun(Object.assign({}, at, { facing: at.facedIn ?? 0 }), at.seat);
    Ways.holds(way, "waits", lands + trots.ms);
    followed(way, dir, lands + trots.ms - EYED, Infinity);
    way.facing = dir;
    Ways.holds(way, "notices", NOTICES);
    Ways.holds(way, "eyes", eyed);
    Ways.holds(way, "crouches", Games.HOP.crouches);
    Ways.leap(way, at.seat, Games.HOP.rises, "hops");
    Ways.holds(way, "lands", Games.HOP.lands);
    Ways.holds(way, "looks", Games.LOOKS);
    Ways.holds(way, "watches", parts);
    followed(way, dir, 0, RISES + 3 * SHIFTS + EYED);
    return Object.assign(Ways.timed(way), { kind: "puppy", way: dir, yarn: null, puppy });
}

// In the beat `way` was last given her eyes are on it, on the side `dir` of her, from
// `from` ms into it until `until`, at the theme's pace: she sat staring out past it all
// its way in and all its way off, so it came and went looked at by nobody (Joel,
// 2026-12-16 06:19Z: "natural flow of what it does"). Sat as she is, in the drawing
// with her eyes that way, or the other where she's drawn mirrored.
function followed(way, dir, from, until) {
    const beat = way.legs[way.legs.length - 1];
    const slow = way.at.slowdown ?? 1;
    const eyed = MarginCat.glances(true, way.facing > 0 ? -dir : dir, true);
    beat.posed = into => (into >= from * slow && into < until * slow ? eyed : beat.pose);
}

// What a `track` shows `since` ms into its beat, at the theme's pace: each of its `first`
// drawings for as long as it says, facing as it says, then its `wags` in turn, the time
// left shared evenly among whole swings so none is cut short, or else its one `pose`,
// and each of its `last` as its beat ends; null where it has none of them, and trots
// on. `left` is how long it has been past its first, `of` the time between its first
// and its last.
function held(track, since) {
    const all = part => (part ?? []).reduce((sum, one) => sum + one[1], 0);
    const of = track.ms - all(track.first) - all(track.last);
    let left = since;
    for (const [pose, ms, facing] of track.first ?? []) {
        if (left < ms) {
            return { pose, facing: facing ?? track.facing, left: 0, of };
        }
        left -= ms;
    }
    let over = left - of;
    for (const [pose, ms, facing] of over >= 0 ? track.last ?? [] : []) {
        if (over < ms) {
            return { pose, facing: facing ?? track.facing, left: of, of };
        }
        over -= ms;
    }
    if (track.wags) {
        const swing = of / Math.max(1, Math.round(of / WAGS));
        const pose = track.wags[Math.floor(left / swing + 1e-9) % track.wags.length];
        return { pose, facing: track.facing, left, of };
    }
    return { pose: track.pose ?? null, facing: track.facing, left: Math.min(left, of), of };
}

// How far over its ground it is `since` ms into `track`, its left at `x`:
// falling in, faster as it falls, and sprung off, slower as it rises
// (comes); and `over` the open air a bound takes it across, null where
// it's over none, by where its middle is past her top's end (`leaps`).
function lifted(track, since, at) {
    if (track.falls && since < track.falls.ms) {
        return { by: track.falls.from * (1 - Math.pow(since / track.falls.ms, 2)), over: null };
    }
    const sprung = track.springs ? since - (track.ms - track.springs.ms) : -1;
    if (sprung > 0) {
        const short = 1 - sprung / track.springs.ms;
        return { by: track.springs.from * (1 - short * short), over: null };
    }
    const leaps = at.leaps;
    const beyond = leaps ? leaps.way * (at.x + leaps.wide / 2 - leaps.edge) : 0;
    if (beyond <= 0) {
        return { by: 0, over: null };
    }
    const share = Math.min(1, beyond / leaps.span);
    return { by: 4 * leaps.arc * share * (1 - share), over: BOUNDS };
}

// Where a play has the puppy `t` ms in: its left `x` and `y`, its drawing
// by the theme's name, the way it faces and the room it's drawn `within`,
// as the yarn is said (Games.frame); null where the play has none, or is
// done. Trotting, it steps in whole cells at a steady pace, its drawing
// the next of its strides each `stride` cells it covers. Coming in,
// they're counted back from where it stands near the cat, the cell before
// it, since that last cell is the notice's standing: so a way in that
// isn't whole strides leaves its short one behind the room's edge, not
// where it arrives in plain sight, and it always arrives in the stride
// before its standing, so the stand is its next step and only one pair of
// legs moves into it, as the cat never skids into place (Joel, 2026-11-14:
// "i never want the kitty to skid into place").
function frame(playing, t) {
    const beat = playing.puppy ? playing.beats.find(one => t < one.ends) : null;
    const track = beat ? playing.puppy.tracks[beat.name] : null;
    if (!track) {
        return null;
    }
    const c = playing.cell;
    const grain = playing.grain ?? c;
    const share = (t - beat.begins) / (beat.ends - beat.begins);
    const since = track.ms ? share * track.ms : 0;
    const shown = held(track, since);
    const p = track.ms ? (shown.of > 0 ? shown.left / shown.of : 1) : share;
    const on = track.from + (track.to - track.from) * p;
    const x = Posed.onCells(on, track.from, track.to, grain);
    const up = lifted(track, since, { x, leaps: playing.puppy.leaps });
    const near = playing.puppy.near;
    const coming = track.to === near && track.from !== near;
    const strides = cells => Math.floor(Math.max(cells, 0) / playing.puppy.stride + 1e-6);
    const seen = Math.abs(x - near) / c - (coming ? 1 : 0);
    const n = TROTS.length;
    const arrives = (TROTS.indexOf(STOOD) + n - 1) % n;
    const taken = coming ? ((arrives - strides(seen)) % n + n) % n : strides(seen);
    return {
        x,
        y: playing.from.y - Math.round(up.by / grain) * grain,
        pose: shown.pose ?? up.over ?? TROTS[taken % TROTS.length],
        facing: shown.facing,
        within: playing.puppy.within
    };
}
