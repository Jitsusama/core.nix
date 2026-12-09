// The shell's words, for tests/search.qml: each name, verb and glyph is
// its key, a name filled with words saying them after it, and what a
// Slack message says and tells are the few sentences Search Slack reads.
pragma Singleton
import Quickshell
import QtQuick

Singleton {
    function name(key, state, fill) {
        return fill?.words === undefined ? key : `${key} ${fill.words}`;
    }

    function verb(key) {
        return key;
    }

    function glyph(key) {
        return key;
    }

    function of(id) {
        return id !== "slack:message" ? {} : {
            said: { searching: "searching Slack", you: "you" },
            tells: { none: "nothing found for {words}", busy: "busy", down: "down",
                failed: "failed" }
        };
    }
}
