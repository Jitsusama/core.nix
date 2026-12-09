// What more than one place's cases for the launcher's answers use: how a
// value is quoted in a failure, an instant from its minute in UTC, a row's
// parts as lines, the check every figure takes, a file read beside
// ../answers.qml, and the run of every place's cases in turn.
.pragma library

function quoted(value) {
    return JSON.stringify(value);
}

// An instant, from its minute in UTC written as ISO writes it.
function at(when) {
    return Date.parse(`${when}:00Z`);
}

// Each part as a line: its id, or a split's subnet or a character of
// several, then what it says and its note.
function parted(rows) {
    return rows.map(r => [r.id ?? r.name, r.side, r.note].filter(said => said).join(" "));
}

// A figure's check: counted as asked, and a failure saying what it gave
// when it isn't what's expected.
function checker(failures, ask) {
    return (what, got, expected) => {
        ask();
        if (quoted(got) !== quoted(expected)) {
            failures.push(`${what} gave ${quoted(got)}, not ${quoted(expected)}`);
        }
    };
}

// A file the check copies beside ../answers.qml, as its text, found from
// there since that's the file the check runs.
function read(fromRoot, file) {
    const request = new XMLHttpRequest();
    request.open("GET", fromRoot.url(file), false);
    request.send();
    return request.responseText;
}

// A throw as a failure says it: what it says of itself and the first line of where it
// threw, which is the case that broke. Saying it is guarded, since a thrown value may
// throw as it's read, and a throw let out of the root never reaches Qt.exit, so the
// check sat out its limit and said nothing (a council, 2026-12-09).
function thrownAs(error) {
    try {
        const where = `${error?.stack ?? ""}`.split("\n")[0];
        return `${error}${where === "" ? "" : ` at ${where}`}`;
    } catch (_unsaid) {
        return "a throw that can't be said";
    }
}

// Every place's cases run in turn, giving how many were asked. A place whose cases
// throw is said by its file and where it threw, and the places after it still run;
// its own cases after the throw went unasked and uncounted, which the failure says,
// since a count short of them would otherwise read as all of them held. Here rather
// than in the root, so throws.js can hand it places that throw.
function inTurn(places, failures, fromRoot) {
    let asked = 0;
    for (const [name, place] of Object.entries(places)) {
        try {
            asked += place.run(failures, fromRoot);
        } catch (error) {
            failures.push(`answers/${name}.js threw, its cases from there on unasked: `
                + thrownAs(error));
        }
    }
    return asked;
}
