// SCRATCH, never merged: what each named piece of the margin's work took of the shell's
// thread and made in its heap, summed until it's said (MarginCatLedge.qml's `probe`).
.pragma library

const sums = {};

// Adds one run of the piece `name`: its milliseconds and the megabytes it made.
function add(name, ms, mb) {
    const sum = sums[name] ?? (sums[name] = { n: 0, ms: 0, mb: 0, worst: 0 });
    sum.n += 1;
    sum.ms += ms;
    sum.mb += mb;
    if (ms > sum.worst)
        sum.worst = ms;
}

// Gives the sums so far, rounded, and begins them anew.
function take() {
    const said = {};
    for (const name in sums) {
        const sum = sums[name];
        said[name] = [sum.n, Math.round(sum.ms * 10) / 10, Math.round(sum.mb * 1000) / 1000,
            Math.round(sum.worst * 10) / 10];
        delete sums[name];
    }
    return said;
}
