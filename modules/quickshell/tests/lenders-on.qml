// Each collection Agents hears, so a row it stood in for is made again as
// that collection's things change (launcher/Mycelium.js's lenders), is a
// place the launcher has on by that very name, run in Qt's own JavaScript
// engine. Agents finds each among the launcher's sources by the name it is
// turned on under (Agents.qml's source), so one named otherwise is never
// heard and the row stands a line, with no other case the wiser: the seam's
// case stands in for the collection under a name it gives itself. The
// `each-collection-agents-hears-is-a-place-on` check copies
// modules/quickshell/launcher/Mycelium.js and tests/lib/Expect.js beside
// this file, with places-on.json as a machine holding every module is given
// it, and runs it offscreen.
import QtQuick
import "Expect.js" as Expect
import "launcher/Mycelium.js" as Mycelium

QtObject {
    Component.onCompleted: Expect.run(cases)

    // The places on, by the names they're turned on under, as the check copied them.
    function placesOn() {
        const request = new XMLHttpRequest();
        request.open("GET", Qt.resolvedUrl("places-on.json"), false);
        request.send();
        return JSON.parse(request.responseText).on;
    }

    function cases() {
        const on = placesOn();
        const heard = Mycelium.lenders();
        Expect.expect("the launcher has places on, and Agents hears some of them",
            on.length > 0 && heard.length > 0, `${on.length} on, ${heard.length} heard`);
        // Either a collection named in Mycelium.js's OURS or OURS_BY is named other than
        // its provider under jitsusama.quickshell.launcher.providers, or the check's
        // machine (checks/turned-on.nix) lacks the module that turns that provider on.
        Expect.same("each collection launcher/Mycelium.js has Agents hear is a place on, by"
            + " the name its provider is turned on under; these are none",
            heard.filter(name => !on.includes(name)), []);
    }
}
