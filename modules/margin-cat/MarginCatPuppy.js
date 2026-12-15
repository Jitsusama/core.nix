// The margin's puppy, visiting the cat once Joel has left the keys (Joel,
// 2026-11-12: "bat balls of yarn and stuff? And maybe throw in a little
// puppy too?"): it trots in from behind the edge of the cat's room, stands
// a moment as the cat notices it, bows to play as the cat eyes it, sits
// as the cat answers with a hop where it sits and flicks an ear, then
// turns and trots back behind the edge as the cat watches it go. The cat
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
// Its bow to her, its own drawing: the ledge's puppy bows in another.
const BOWING = "puppyPlayBowing";
// Its sit by her, turned three quarters her way and never square on to Joel (Joel,
// 2026-12-15 19:39Z: "he just starees at me").
const SITS = "puppySettling";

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
    const still = pose => ({ from: near, to: near, pose, facing: -dir });
    const sits = still(SITS);
    const puppy = {
        within: { left: x - spare.left, right: x + at.wide + spare.right },
        stride: trots.stride,
        near,
        tracks: {
            waits: { from: gone, to: near, facing: -dir }, notices: still(STANDS),
            eyes: still(BOWING), crouches: sits, hops: sits, lands: sits, looks: sits,
            watches: { from: near, to: gone, facing: dir }
        }
    };
    const way = Ways.begun(Object.assign({}, at, { facing: at.facedIn ?? 0 }), at.seat);
    Ways.holds(way, "waits", trots.ms);
    way.facing = dir;
    Ways.holds(way, "notices", NOTICES);
    Ways.holds(way, "eyes", BOWS + (at.pause ?? 0));
    Ways.holds(way, "crouches", Games.HOP.crouches);
    Ways.leap(way, at.seat, Games.HOP.rises, "hops");
    Ways.holds(way, "lands", Games.HOP.lands);
    Ways.holds(way, "looks", Games.LOOKS);
    Ways.holds(way, "watches", trots.ms);
    return Object.assign(Ways.timed(way), { kind: "puppy", way: dir, yarn: null, puppy });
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
    const p = (t - beat.begins) / (beat.ends - beat.begins);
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
        pose: track.pose ?? TROTS[taken % TROTS.length],
        facing: track.facing,
        within: playing.puppy.within
    };
}
