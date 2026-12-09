// A file a check wrote beside a QML test, read whole, as its text or as
// the JSON it holds: the launcher's vocabulary, most often. A test imports it as
// `import "Beside.js" as Beside` and hands it the file's address,
// `Qt.resolvedUrl("words.json")`, its check copying it beside the test and
// setting QML_XHR_ALLOW_FILE_READ, since it's read as a file.
.pragma library

function text(address) {
    const request = new XMLHttpRequest();
    request.open("GET", address, false);
    request.send();
    return request.responseText;
}

const SPACES = /\s+/u;

// A file of the shell's own source a check copied beside a test, as the
// launcher's, read without its comment lines, each run of spaces and line
// ends as one space, so a wiring read from it holds however it's wrapped.
function viewed(address) {
    return text(address)
        .split("\n")
        .filter((line) => !line.trim().startsWith("//"))
        .join(" ")
        .split(SPACES)
        .join(" ");
}

function json(address) {
    return JSON.parse(text(address));
}
