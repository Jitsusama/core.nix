// What a key's sources found after its search, gathered and taken in once
// the shell is back at its event loop, so answers heard together search
// again together (Launcher.qml's foundMore): each searched every source
// again and laid the list out, four times in 55 ms after Joel's "kee",
// holding his next key (perf on his shell, 2026-11-14). tests/gathering.qml
// holds it in Qt's own engine.
import QtQuick

QtObject {
    id: gathering

    // What's gathered is taken in, for what was typed as the last came, and
    // fresh when any of them came fresh.
    signal takeIn(bool fresh, string text)

    property var due: null

    // A source found more for `text`.
    function found(fresh, text) {
        gathering.due = { fresh: fresh || (gathering.due?.fresh ?? false), text: text };
        Qt.callLater(gathering.takeInNow);
    }

    // A search under way takes in all that's gathered where it is a key's own
    // (`own`), so none is left waiting after it. A list only said again in
    // place, as a refresh's is, leaves it gathered: said in place, an answer
    // come late goes in under what stood for it, and only taking it in lists
    // it in its place's own order (Launcher.qml's moreFoundNow). A refresh
    // made in the turn an answer came dropped it: "neap 13" typed in Agents
    // kept Neap 12, gone, under the cursor and the cell asked for below it
    // for as long as it stayed typed (a check on niri, 2026-12-15).
    function searched(own) {
        if (own)
            gathering.due = null;
    }

    function takeInNow() {
        const due = gathering.due;
        gathering.due = null;
        if (due !== null)
            gathering.takeIn(due.fresh, due.text);
    }
}
