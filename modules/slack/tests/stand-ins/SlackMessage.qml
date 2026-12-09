// A Slack message's row, for tests/search.qml: its key and the stand-in
// whose light it takes, which is all the case reads of a message found,
// and no note worked out for it.
pragma Singleton
import Quickshell
import QtQuick

Singleton {
    function noted(one, words) {
        return `${one.key} by ${words}`;
    }

    function row(one, thing, found) {
        return thing({ key: one.key, steadyAs: found.takesOver, count: one.matched });
    }
}
