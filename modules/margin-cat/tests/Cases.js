// How a file of the cat's cases runs and ends, kept once rather than as the opening and the
// close each file would otherwise repeat: the-margin-cat-sits-above-its-column copies it
// beside them.
.pragma library

// Runs `cases` over an `expect` that keeps each case whose answer isn't the one wanted, then
// says each kept and ends qml failed where there is one, passed where there's none. Cases that
// throw end it failed too, with what was thrown, rather than leaving qml running.
function run(cases) {
    const failures = [];
    const expect = (name, got, want) => {
        if (JSON.stringify(got) !== JSON.stringify(want))
            failures.push(`${name}: ${JSON.stringify(got)}, not ${JSON.stringify(want)}`);
    };
    try {
        cases(expect);
    } catch (error) {
        failures.push(`the test threw: ${error}`);
    }
    for (const failure of failures)
        console.warn(failure);
    Qt.exit(failures.length === 0 ? 0 : 1);
}
