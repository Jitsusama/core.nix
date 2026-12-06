// A JSON file a check wrote beside a QML test, read whole: the launcher's
// vocabulary, most often. A test imports it as
// `import "Beside.js" as Beside` and hands it the file's address,
// `Qt.resolvedUrl("words.json")`, its check copying it beside the test and
// setting QML_XHR_ALLOW_FILE_READ, since it's read as a file.
.pragma library

function json(address) {
    const request = new XMLHttpRequest();
    request.open("GET", address, false);
    request.send();
    return JSON.parse(request.responseText);
}
