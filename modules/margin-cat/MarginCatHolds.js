// Where the letter in the puppy's jaws is drawn: where its jaws are
// (Mail.jaws), and with its bag on a little further out the way it
// faces, so the letter's end stands clear of the bag on its near side.
// There the two met edge to edge and read as one shape, the bag the
// larger for it (Joel, 2026-12-17: "Even his bag changes sizes when it
// is on or off him"). Only the drawing moves: the ledge plans from where
// its jaws are, so no script or plan sees this.
.pragma library
.import "MarginCatMail.js" as Mail
.import "MarginCatWaits.js" as Waits

// How far out of its jaws' place the letter is drawn with its bag on,
// in its pixels: two columns of its chest between them.
const CLEAR = 2;

// The drawings that take less: three quarters round one, since its
// jaws are nearer its middle there; square on to him none, the letter
// laid over it (Mail.fronts); and sat looking up one, its head back.
const NEARER = { [Mail.DRAWN.veers.both]: 1, [Mail.DRAWN.bearsAbout]: 0,
    [Waits.SAT.both.looks]: 1 };

// How far out the letter is drawn as the ledge `stands` (Posts.frame):
// nothing with no letter in its jaws, or with its bag lying, which is
// then nowhere near them.
function out(stands) {
    return !stands.held || !stands.puppy || stands.bag !== null ? 0
        : NEARER[stands.puppy.pose] ?? CLEAR;
}

// The letter in its jaws as it's drawn, as the ledge `stands`.
function drawn(stands) {
    const by = out(stands);
    return by === 0 ? stands.held
        : Object.assign({}, stands.held, { x: stands.held.x + stands.puppy.faces * by });
}
