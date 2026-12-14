// How a file of the cat's cases runs, kept once rather than as the opening each file would
// otherwise repeat: the-margin-cat-sits-above-its-column copies it beside them.
.pragma library

// Runs `cases` over an `expect` that keeps each case whose answer isn't the one wanted, and
// gives back what it kept, for the file to say and end qml failed on. Cases that throw are
// kept too, with what was thrown, rather than leaving qml running.
function failed(cases) {
    const failures = [];
    const expect = (name, got, want) => {
        if (JSON.stringify(got) !== JSON.stringify(want)) {
            failures.push(`${name}: ${JSON.stringify(got)}, not ${JSON.stringify(want)}`);
        }
    };
    try {
        cases(expect);
    } catch (error) {
        failures.push(`the test threw: ${error}`);
    }
    return failures;
}
