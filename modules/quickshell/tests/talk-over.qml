// The session a line of Super+S's is said over where the agents daemon names none for
// its window, run in Qt's own JavaScript engine, the one the shell runs it in: the cell
// a portal shows now, read from the kitty pane the node says it's joined from, and
// nobody wherever it could be another's. The
// `the-talk-line-says-what-became-of-its-words` check copies modules/quickshell/TalkOver.js
// and tests/lib/Expect.js beside this file and runs `qml -platform offscreen talk-over.qml`
// after talk-starts.qml.
import QtQuick
import "Expect.js" as Expect
import "TalkOver.js" as Over

QtObject {
    Component.onCompleted: Expect.run(() => {
        // A kitty's pid is in its socket's name, as Sessions.qml's kittyPid reads it.
        const pidOf = socket => (String(socket).match(/kitty-(\d+)$/u) ?? [])[1];
        const pane = (pid, id) => ({ socket: `unix:@kitty-${pid}`, window: id });
        const session = (address, kitty, window) => ({ address, title: `${address}'s work`,
            kitty, window: window ?? null });
        // His portal in a kitty of its own, as it stood on 9 December: opened by hand, so
        // by no app id of a session's, and moved inside to a hosted cell, which the node
        // says is joined from that kitty's first pane.
        const portal = { id: 41, pid: 131573, opened: "kitty" };
        const editor = { id: 7, pid: 900, opened: "kitty" };
        const hosted = session("REEF01", pane(131573, 1));
        const elsewhere = session("TERN02", pane(900, 3), editor);
        const paneless = session("SKIFF3", null);
        const seen = sessions => ({ sessions, windows: [portal, editor], pidOf });
        Expect.same("the cell a portal shows is the one joined from the kitty drawing its window",
            Over.shownIn(portal, seen([elsewhere, hosted, paneless]))?.address, "REEF01");
        Expect.same("and is named as the daemon would name it, by its address and its title",
            [Over.named(hosted), Over.named({ address: "REEF01", title: "" }), Over.named(null),
                Over.named({ title: "no address" })],
            [{ to: "REEF01", name: "REEF01's work" }, { to: "REEF01", name: "REEF01" }, null,
                null]);
        // Never a guess: nobody joined from it, two that could be, or a kitty drawing
        // other windows that could be the one's.
        Expect.same("a window nobody is joined from, or two could be, is nobody's",
            [Over.shownIn(portal, seen([elsewhere, paneless])),
                Over.shownIn(portal, seen([hosted, session("WHELK4", pane(131573, 2))])),
                Over.shownIn(portal, seen([])), Over.shownIn(portal, undefined)],
            [null, null, null, null]);
        const beside = { id: 42, pid: 131573, opened: "kitty" };
        Expect.same("one of two windows a kitty draws is nobody's, which pane is whose unknown",
            Over.shownIn(portal, { sessions: [hosted], windows: [portal, beside], pidOf }), null);
        Expect.same("a session with a window of its own elsewhere isn't the one in this window",
            Over.shownIn(portal, seen([session("REEF01", pane(131573, 1), editor)])), null);
        Expect.same("one whose own window this is, is",
            Over.shownIn(portal, seen([session("REEF01", pane(131573, 1), portal)]))?.address,
            "REEF01");
        // Opened by the launcher, a portal is a window of the sessions' kitty, which draws
        // every session's: its app id says it's a portal's, so the one cell joined from
        // that kitty with no window of its own is the one it shows.
        const named = { id: 43, pid: 131573, opened: "pi-session.00008700067" };
        const own = { id: 44, pid: 131573, opened: "pi-session.1796558100" };
        const many = { sessions: [hosted, session("WHELK4", pane(131573, 2), own)],
            windows: [named, own], pidOf };
        Expect.same("a portal's window among a kitty's many shows the cell with none of its own",
            [Over.shownIn(named, many)?.address, Over.shownIn(own, many)?.address,
                Over.shownIn({ id: 45, pid: 131573, opened: "pi-session.1796558101" }, many)],
            ["REEF01", undefined, null]);
        Expect.same("a window with no pid, or none at all, is nobody's",
            [Over.shownIn({ id: 41, pid: null, opened: "kitty" }, seen([hosted])),
                Over.shownIn(null, seen([hosted])), Over.shownIn(undefined, seen([hosted]))],
            [null, null, null]);
    })
}
