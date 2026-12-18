.pragma library

// The agents daemon's sum of all an ask says (`sum`, its
// wants/summed.rs), as what is kept of an ask is held to it
// (WantsLeft.js).
//
// The daemon stopped summing a look's kind of notice with the rest of
// what it says, the kind saying where his list files the look and not
// what it shows, so a look that says one sums otherwise than it did.
// The daemon serves the sum such a look had beside the one it has
// (`sumWas`), and an ask kept under that one is the ask still: held to
// the sum it has alone, each look he had put off stood again once, at
// the update that changed the summing. A gate that says the call it
// is for is served the sum it had before gates said one the same way,
// that call being summed so two calls that read alike are two asks.

const SUM = /^[0-9a-f]{16}$/u;

// Whether `said` is a sum as the daemon serves one of an ask: sixteen
// hex digits. Anything else, or nothing, is none.
function isSum(said) {
    return typeof said === "string" && SUM.test(said);
}

// Whether the daemon sums `ask` as `entry`, what is kept of one, says:
// by the sum the ask has, or by the one it had.
function alike(entry, ask) {
    return entry.sum === ask?.sum || (isSum(ask?.sumWas) && entry.sum === ask.sumWas);
}

// `entry` under the sum its ask among `asks` has now, where it is kept
// under the one that ask had, and as it is otherwise. So it holds its
// ask all the same once the daemon says the sum it had no more.
function summedNow(entry, asks) {
    const stood = isSum(entry.sum) ? asks.find(one => isSum(one?.sum)
        && one.sum !== entry.sum && one.sumWas === entry.sum) : undefined;
    return stood === undefined ? entry : Object.assign({}, entry, { sum: stood.sum });
}
