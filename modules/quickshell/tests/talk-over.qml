// The session a line of Super+S's is said over where the agents daemon names none for
// its window, run in Qt's own JavaScript engine, the one the shell runs it in: the cell
// whose own window it is, else the cell a portal shows now, read from the kitty pane the
// node says it's joined from, and nobody wherever it could be another's. The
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
        // A portal's app id is told by Sessions.qml's aPortalsName, handed in: the name its
        // portalNamed writes for REEF01, each letter's code in five digits after a 0.
        const portalOf = "pi-session.0001140010100101001020004800049";
        const isPortal = named => named === portalOf;
        const seen = sessions => ({ sessions, windows: [portal, editor], pidOf, isPortal });
        // One with no window of its own joined from another kitty's pane is that kitty's.
        const far = session("WHELK9", pane(900, 4));
        Expect.same("the cell a portal shows is the one joined from the kitty drawing its window",
            Over.shownIn(portal, seen([elsewhere, far, hosted, paneless]))?.address, "REEF01");
        Expect.same("and is named as the daemon would name it, by its address and its title",
            [Over.named(hosted), Over.named({ address: "REEF01", title: "" }), Over.named(null),
                Over.named({ title: "no address" })],
            [{ to: "REEF01", name: "REEF01's work" }, { to: "REEF01", name: "REEF01" }, null,
                null]);
        // A session elsewhere writes its own address, and the void is told it on a line
        // of its own, so only the shape of one is said, in capitals as the daemon's is.
        Expect.same("an address is said in capitals, and one not the shape of one is nobody",
            [Over.named({ address: "reef01", title: "" }),
                Over.named({ address: "REEF01\nstart: more", title: "t" }),
                Over.named({ address: "REEF01 AND MORE", title: "t" }),
                Over.named({ address: "ABCDEFGHIJKLM", title: "t" })],
            [{ to: "REEF01", name: "REEF01" }, null, null, null]);
        // Its shape is tested before it's put in capitals: a long s and a sharp s aren't
        // letters of an address, and in capitals they'd read as S and SS, another's.
        Expect.same("an address that only reads as one once in capitals is nobody",
            [Over.named({ address: "ree\u017f01", title: "t" }),
                Over.named({ address: "stra\u00dfe", title: "t" })], [null, null]);
        // A session's title is its own to write, and is said over the line and in a
        // start's seed.
        Expect.same("a session's name is its title on one line, cut where it runs long",
            [Over.named({ address: "REEF01", title: "mend\n  start a cell\tin reef " }).name,
                Over.named({ address: "REEF01", title: "a".repeat(120) }).name.length,
                Over.named({ address: "REEF01", title: "a".repeat(121) }).name
                    === `${"a".repeat(119)}\u2026`,
                Over.named({ address: "REEF01", title: " \n " }).name],
            ["mend start a cell in reef", 120, true, "REEF01"]);
        // Read again as the sessions move, the line keeps whom it was said over where
        // nothing of them moved, so the rows over it aren't made again.
        const was = { to: "REEF01", name: "REEF01's work" };
        Expect.same("a reading that names the same session by the same name keeps the last",
            [Over.keptOver(was, { to: "REEF01", name: "REEF01's work" }) === was,
                Over.keptOver(was, { to: "REEF01", name: "mended" }),
                Over.keptOver(was, { to: "TERN02", name: "REEF01's work" }).to,
                Over.keptOver(was, null), Over.keptOver(null, null),
                Over.keptOver(undefined, was) === was],
            [true, { to: "REEF01", name: "mended" }, "TERN02", null, null, true]);
        // Never a guess: nobody joined from it, two that could be, or a kitty drawing
        // other windows that could be the one's.
        Expect.same("a window nobody is joined from, or two could be, is nobody's",
            [Over.shownIn(portal, seen([elsewhere, paneless])),
                Over.shownIn(portal, seen([hosted, session("WHELK4", pane(131573, 2))])),
                Over.shownIn(portal, seen([])), Over.shownIn(portal, undefined)],
            [null, null, null, null]);
        const beside = { id: 42, pid: 131573, opened: "kitty" };
        Expect.same("one of two windows a kitty draws is nobody's, which pane is whose unknown",
            Over.shownIn(portal, { sessions: [hosted], windows: [portal, beside], pidOf,
                isPortal }), null);
        Expect.same("a session with a window of its own elsewhere isn't the one in this window",
            Over.shownIn(portal, seen([session("REEF01", pane(131573, 1), editor)])), null);
        Expect.same("one whose own window this is, is",
            Over.shownIn(portal, seen([session("REEF01", pane(131573, 1), portal)]))?.address,
            "REEF01");
        // Opened by the launcher, a portal is a window of the sessions' kitty, which draws
        // every session's: its app id says it's a portal's, so the one cell joined from
        // that kitty with no window of its own is the one it shows.
        const named = { id: 43, pid: 131573, opened: portalOf };
        const own = { id: 44, pid: 131573, opened: "pi-session.1796558100" };
        // A cell on another machine, joined in a window of its own that the sessions'
        // kitty draws: the node says no pane for it, and the shell found its window.
        const joinedFar = { id: 46, pid: 131573, opened: "pi-hosted.gull05" };
        const many = { sessions: [hosted, session("WHELK4", pane(131573, 2), own),
            session("GULL05", null, joinedFar)], windows: [named, own, joinedFar], pidOf,
            isPortal };
        Expect.same("a portal's window among a kitty's many shows the cell with none of its own",
            [Over.shownIn(named, many)?.address,
                Over.shownIn({ id: 45, pid: 131573, opened: "pi-session.1796558101" }, many)],
            ["REEF01", null]);
        // Which app id is a portal's is the sessions' to say, by the one rule that writes
        // them, and this file's stand-in for it says yes to one name alone: what's proven
        // is that the reading asks what it's handed and keeps no rule of its own. The
        // name here is one Sessions.qml's aPortalsName refuses too, a 0 and four digits.
        Expect.same("a window is a portal's only where the sessions say its name is",
            Over.shownIn({ id: 47, pid: 131573, opened: "pi-session.01234" }, many), null);
        Expect.same("a cell's own window among a kitty's many is that cell's, pane said or not",
            [Over.shownIn(own, many)?.address, Over.shownIn(joinedFar, many)?.address,
                Over.shownIn({ id: 46, pid: null, opened: "pi-hosted.gull05" }, many)?.address],
            ["WHELK4", "GULL05", "GULL05"]);
        Expect.same("a window two say is their own is nobody's",
            Over.shownIn(own, { sessions: [session("WHELK4", pane(131573, 2), own),
                session("GULL05", null, own)], windows: [own], pidOf, isPortal }), null);
        // A session elsewhere says its window by its own record, so one held here that
        // says the same window is believed over it; two elsewhere are nobody still.
        const farToo = Object.assign(session("GULL05", null, own), { here: false });
        Expect.same("a session held here outranks one elsewhere saying its window",
            [Over.shownIn(own, { sessions: [farToo, session("WHELK4", pane(131573, 2), own)],
                windows: [own], pidOf, isPortal })?.address,
                Over.shownIn(own, { sessions: [farToo, Object.assign(session("TERN02", null,
                    own), { here: false })], windows: [own], pidOf, isPortal }),
                Over.shownIn(own, { sessions: [farToo], windows: [own], pidOf,
                    isPortal })?.address],
            ["WHELK4", null, "GULL05"]);
        // The daemon names nobody for a session whose machine can't be reached, and
        // neither does this reading, by its own window or by its pane.
        const unreached = one => Object.assign({}, one, { reachable: false });
        Expect.same("a cell whose machine can't be reached is nobody",
            [Over.shownIn(own, { sessions: [unreached(session("WHELK4", null, own))],
                windows: [own], pidOf, isPortal }),
                Over.shownIn(portal, seen([unreached(hosted)]))], [null, null]);
        // Until the windows daemon answers no session has a window of its own, and one
        // that has would read as the cell joined from a pane.
        Expect.same("nobody is read until the windows daemon has answered",
            [Over.shownIn(portal, Object.assign(seen([hosted]), { unheard: true })),
                Over.shownIn(portal, Object.assign(seen([hosted]),
                    { unheard: false }))?.address], [null, "REEF01"]);
        Expect.same("a window with no pid, or none at all, is nobody's",
            [Over.shownIn({ id: 41, pid: null, opened: "kitty" }, seen([hosted])),
                Over.shownIn(null, seen([hosted])), Over.shownIn(undefined, seen([hosted]))],
            [null, null, null]);
    })
}
