// The margin cat at a run: the gallop it's drawn in, how fast it goes and how long a level way
// must be before it runs it rather than walks it (Joel, 2026-12-14: "definitely chasing after
// whichever window is active when switching", "dashing around"). A run is a leg of a way
// (MarginCatWays.js), so it keeps the rules every way keeps: its art lands in whole cells, and
// no drawing shows for less than two frames at 60 Hz. It imports nothing, so the ways can run
// by it and its plays (MarginCatChases.js) can too. Imported as Runs.
.pragma library

// A gallop's drawings in order, by the theme's names: gathered under itself, launched off its
// hind legs, stretched out in flight, and landed on its fore paws.
const RUNNING = ["runningA", "runningB", "runningC", "runningD"];
// Its pace at a run, in cells a second: 25 of its own lengths, about a cat's sprint, and near
// four times its walk's hurry, so a window half a screen away is three seconds off where it
// was twelve. And how long each drawing of the gallop shows, in ms at the theme's pace: two
// frames at 60 Hz and a little, so none flashes for one, and the four cover about three and a
// half of its lengths, as a cat's gallop does.
const PACE = 300;
const EACH = 36;
// The shortest level way it runs when it follows the keys, in cells: five of its own lengths.
// Nearer than that it walks, as a cat crossing a room doesn't bolt.
const FROM = 60;
const MS = 1000;

// What makes a leg of `cells` a run, as Ways.leg takes it: a beat named `name` that glides at
// its pace from its first frame to its last, never easing, since a cat is at its run at once
// and stops dead from it rather than sliding (Joel, 2026-11-14 17:19: "i never want the kitty
// to skid into place"); its drawings turning by the clock, each EACH long at the theme's
// `slow`, so its paws never stop while it moves ("i always want to see its paws moving when
// it is walking or running"); and lasting a whole number of them, a gallop at the least, so
// the last shows as long as the rest.
function leg(cells, slow, name) {
    const drawings = Math.max(RUNNING.length, Math.ceil((cells / PACE) * (MS / EACH) - 1e-6));
    const each = EACH * (slow ?? 1);
    return {
        kind: "holds",
        name,
        pose: RUNNING[0],
        ms: drawings * EACH,
        ease: null,
        posed: into => RUNNING[Math.floor(into / each + 1e-6) % RUNNING.length]
    };
}

// What makes `way`'s next leg, to `x` at `y`, a run rather than a walk, or null where it walks:
// only on a way that `runs`, as one after the keys does and a scene's stroll doesn't, over
// level ground, and from FROM cells. It keeps the name a walk's leg has, "goes", so a way's
// beats read the same whether it ran them or walked them.
function over(way, x, y) {
    const cells = Math.abs(x - way.x) / way.at.cell;
    const runs = way.at.runs === true && Math.abs(y - way.y) < 1e-6 && cells >= FROM;
    return runs ? leg(cells, way.at.slowdown, "goes") : null;
}
