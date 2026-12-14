// The margin cat at a run: the gallop it's drawn in and how fast it goes (Joel, 2026-12-14:
// "dashing around"). It runs only inside a chase, a dash or after its butterfly
// (MarginCatChases.js), and never after the keys, where it galloped a long way for half a
// day until he saw it: "i don't want her running at an insane pace unless she is chasing
// somethiyng, and even then i want it to look nicer". A run is a leg of a way
// (MarginCatWays.js), so it keeps the rules every way keeps: its art lands in whole cells, and
// no drawing shows for less than two frames at 60 Hz. It imports nothing. Imported as Runs.
.pragma library

// A gallop's drawings in order, by the theme's names: gathered under itself, launched off its
// hind legs, stretched out in flight, and landed on its fore paws.
const RUNNING = ["runningA", "runningB", "runningC", "runningD"];
// Its pace at a run, in cells a second: seven and a half of its own lengths, a little over
// twice its trot, so a chase is quick and still followed by the eye, where 25 lengths a
// second was a blur. And how long each drawing of the gallop shows, in ms at the theme's
// pace: three frames at 60 Hz, so each is seen, and the four cover a length and a half, a
// bound.
const PACE = 120;
const EACH = 50;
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
