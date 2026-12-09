// A source's answer that throws for real, asked through
// modules/quickshell/launcher/Thrown.js under Quickshell itself, the runner
// the shell runs on: the `the-launcher-outlives-a-sources-throw` check
// copies Thrown.js beside this file as shell.qml and runs `qs -p shell.qml`.
// Quickshell names its files `qs:@/qs/…`, an address holding an `@`, and a
// frame read as holding one `@` alone had every throw of the live shell
// said with no place, where thrown.qml's hand-built frame kept its own (a
// council, 2026-12-09). It exits 0 once the throw is said by its kind and
// place, and otherwise 1, saying what was said.
import Quickshell
import QtQuick
import "Thrown.js" as Thrown

ShellRoot {
    id: root

    // Quickshell hears Qt.exit only once the shell has loaded, so the case
    // runs just after.
    Component.onCompleted: Qt.callLater(root.run)

    // A case that throws ends as a failure saying what threw, as thrown.qml's
    // does: left bare, its throw reached no Qt.exit and the shell sat out the
    // check's sixty seconds with no FAIL line (a council, 2026-12-09).
    function run() {
        try {
            cases();
        } catch (error) {
            console.warn(`FAIL the case threw: ${error}`);
            Qt.callLater(() => Qt.exit(1));
        }
    }

    // A member read off nothing, as a slip in a source reads one.
    function answer(words) {
        return words.none.length;
    }

    function cases() {
        const said = [];
        const source = { settings: { name: "units" }, answer: root.answer };
        const heard = Thrown.answeredBy(source, "255 in constructor", Object.create(null),
            line => said.push(line));
        const lead = "units's answer threw: ";
        const placed = /^TypeError: thrown at answer@qs:@\/qs\/shell\.qml:\d+$/;
        const held = heard === null && said.length === 1 && said[0].startsWith(lead)
            && placed.test(said[0].slice(lead.length));
        if (!held)
            console.warn(`FAIL a throw under Quickshell is said by its kind and place: got`
                + ` ${JSON.stringify([heard, said])}`);
        console.log(`thrown in the shell: ${held ? 0 : 1} of the cases failed`);
        Qt.callLater(() => Qt.exit(held ? 0 : 1));
    }
}
