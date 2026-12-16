// The margin's puppy, visiting the cat once Joel has left the keys (Joel,
// 2026-11-12: "bat balls of yarn and stuff? And maybe throw in a little
// puppy too?"): it trots in from behind the edge of the cat's room, stands
// a moment as the cat notices it, goes down into a bow to play, its tail
// wagging, as the cat eyes it, gets up and sits as the cat answers with a
// hop where it sits, looks up after her as she's in the air and wags as
// she flicks an ear, then gets up, turns about and trots back behind the
// edge as the cat watches it go. No pose of it is one drawing held, and
// none is swapped for the next: it's brought from each into the next
// (Joel, 2026-12-15 19:39Z: "i want more attention on the dog"). The cat
// never leaves its seat. Its beats are the cat's way (MarginCatWays.js),
// so they keep the rules every play keeps, and the puppy is on a track of
// its own beside them, as the yarn is (MarginCatGames.js), drawn only
// within the cat's room, so it never appears or goes in open space.
// MarginCatPlays.js says when it comes. Imported as Puppy.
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
// Turned about on the spot to go, drawn facing the way it came and then the way it goes.
const TURNING = "puppyTurning";
// How long it shows each drawing between two poses, how long it stands before it turns,
// and each swing of its tail, in ms at the theme's pace: none under two frames at 60 Hz,
// and a wag about four swings a second.
const SHIFTS = 70;
const RISES = 100;
const WAGS = 130;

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

// The visit from where the cat sits, `at`, as Games.play takes it. It
// comes from the side with more room, which must hold the puppy and the
// gap it stops short by; null where it has too little, so the scene moves
// on. `puppy` is its track by the cat's beats, from `gone`, its left just
// behind the room's edge, to `near` the cat, facing it, and back.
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
    const far = Math.floor(ahead / c) + 1;
    const gone = past(far);
    const near = past(NEAR);
    const trots = trot(far - NEAR);
    const still = (more, ms) => Object.assign({ from: near, to: near, facing: -dir, ms }, more);
    const eyed = BOWS + (at.pause ?? 0);
    const leaves = [[STANDS, RISES, -dir], [TURNING, SHIFTS, -dir], [TURNING, SHIFTS, dir]];
    const parts = trots.ms + RISES + 2 * SHIFTS;
    const puppy = {
        within: { left: x - spare.left, right: x + at.wide + spare.right },
        stride: trots.stride,
        near,
        tracks: {
            waits: { from: gone, to: near, facing: -dir }, notices: still({ pose: STANDS }),
            eyes: still({ first: DOWN.map(pose => [pose, SHIFTS]), wags: WAGS_BOWED }, eyed),
            crouches: still({ first: [[DOWN[1], SHIFTS], [STANDS, SHIFTS]], pose: SITS },
                Games.HOP.crouches),
            hops: still({ pose: LOOKS_UP }), lands: still({ pose: SITS }),
            looks: still({ wags: WAGS_SAT }, Games.LOOKS),
            watches: { from: near, to: gone, facing: dir, first: leaves, ms: parts }
        }
    };
    const way = Ways.begun(Object.assign({}, at, { facing: at.facedIn ?? 0 }), at.seat);
    Ways.holds(way, "waits", trots.ms);
    way.facing = dir;
    Ways.holds(way, "notices", NOTICES);
    Ways.holds(way, "eyes", eyed);
    Ways.holds(way, "crouches", Games.HOP.crouches);
    Ways.leap(way, at.seat, Games.HOP.rises, "hops");
    Ways.holds(way, "lands", Games.HOP.lands);
    Ways.holds(way, "looks", Games.LOOKS);
    Ways.holds(way, "watches", parts);
    return Object.assign(Ways.timed(way), { kind: "puppy", way: dir, yarn: null, puppy });
}

// What a `track` shows `since` ms into its beat, at the theme's pace: each of its `first`
// drawings for as long as it says, facing as it says, then its `wags` in turn, the time
// left shared evenly among whole swings so none is cut short, or else its one `pose`;
// null where it has neither, and trots on.
function held(track, since) {
    let left = since;
    for (const [pose, ms, facing] of track.first ?? []) {
        if (left < ms) {
            return { pose, facing: facing ?? track.facing, left: 0 };
        }
        left -= ms;
    }
    if (track.wags) {
        const rest = track.ms - (since - left);
        const swing = rest / Math.max(1, Math.round(rest / WAGS));
        const pose = track.wags[Math.floor(left / swing + 1e-9) % track.wags.length];
        return { pose, facing: track.facing, left };
    }
    return { pose: track.pose ?? null, facing: track.facing, left };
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
    const share = (t - beat.begins) / (beat.ends - beat.begins);
    const shown = held(track, track.ms ? share * track.ms : 0);
    const p = track.ms ? shown.left / (track.ms - (share * track.ms - shown.left)) : share;
    const on = track.from + (track.to - track.from) * p;
    const x = Posed.onCells(on, track.from, track.to, playing.grain ?? c);
    const near = playing.puppy.near;
    const coming = track.to === near && track.from !== near;
    const strides = cells => Math.floor(Math.max(cells, 0) / playing.puppy.stride + 1e-6);
    const seen = Math.abs(x - near) / c - (coming ? 1 : 0);
    const n = TROTS.length;
    const arrives = (TROTS.indexOf(STOOD) + n - 1) % n;
    const taken = coming ? ((arrives - strides(seen)) % n + n) % n : strides(seen);
    return {
        x,
        y: playing.from.y,
        pose: shown.pose ?? TROTS[taken % TROTS.length],
        facing: shown.facing,
        within: playing.puppy.within
    };
}
