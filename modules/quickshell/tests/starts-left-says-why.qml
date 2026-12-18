pragma ComponentBehavior: Bound
// Drives the cells Joel left (modules/quickshell/launcher/StartsLeft.qml)
// through Quickshell itself, with the sessions, niri and Agents stood in,
// so each road a cell's row goes from For You by is walked as the shell
// walks it: his Return on the row, which Go To tells Agents of before it
// returns, as Sessions' visit does, his d there, an act of his on its cell
// told the same way with no Return on the row going, a line he typed in its
// window, a stay, the cell's end as the launcher opens and its end as
// another cell comes up. The `a-left-cells-row-says-why-it-went` check
// runs it and then reads what the shell said (starts-left-says-why.sh): the
// sentences themselves are held in Qt's own engine (starts-left.qml), and
// this holds that each road says its own and no other. It exits 0 once
// every case holds, and otherwise 1, saying which didn't.
import QtQuick
import Quickshell
import "launcher" as Launcher
import "Expect.js" as Expect

ShellRoot {
    id: root

    // Agents as the cells left read it: a row is what it's made of, no
    // daemon serves, and Go To finds every cell and tells he was at it
    // before it returns, by the address in capitals, as Sessions' visit
    // tells Agents and Agents tells these (its onVisited).
    QtObject {
        id: theAgents

        property var openings: []
        property var rowsKind: null
        readonly property var launcher: ({ serves: true })

        function thing(made) {
            return made;
        }
        function member(made) {
            return made;
        }
        function goToFor(address) {
            left.visited(String(address).toUpperCase());
            return { went: true };
        }
    }

    Launcher.StartsLeft {
        id: left

        agents: theAgents
    }

    // After the cells left have read their file, which holds none.
    Component.onCompleted: Qt.callLater(() => Expect.run(root.cases))

    function listed(address) {
        return { address, machine: "laptop", reachable: true, presence: {} };
    }
    function held() {
        return left.shown.map(each => each.one.address);
    }
    function rowOf(address) {
        return left.rows((_key, _sign, make) => make()).map(each => each.row)
            .find(row => row.key === `on:waiting:started:${address}`);
    }

    function cases() {
        const all = ["RETURN", "CLEARS", "TALKED", "TYPED1", "STAYED", "ENDED1", "ENDED2"];
        Sessions.running = all.map(root.listed);
        all.forEach((address, at) => left.left({ address, title: `mend ${address}`,
            machine: "laptop", at: 1000 + at }));
        Expect.same("each cell he left is held, the oldest first", root.held(), all);

        root.rowOf("RETURN").returns.run();
        root.rowOf("CLEARS").verbs()[1].run();
        left.visited("TALKED");
        Expect.same("his Return on a row, his d on one and an act of his on a cell from "
            + "elsewhere each take that row", root.held(), all.slice(3));

        Sessions.running = Sessions.running.map(one => (one.address !== "TYPED1" ? one
            : Object.assign({}, one, { presence: { spoken_at: new Date(5000).toISOString() } })));
        left.typed();
        Expect.same("a line he typed in a cell's window takes its row", root.held(), all.slice(4));

        Sessions.shown = "STAYED";
        Niri.focused = { id: 1 };
        left.seen();
        Expect.same("a stay takes no row, and keeps when he was there",
            [root.held(), Number.isFinite(left.shown[0].one.there)], [all.slice(4), true]);

        Sessions.running = Sessions.running.filter(one => one.address !== "ENDED1");
        left.judged();
        Expect.same("a cell that ended is held no more as the launcher opens",
            root.held(), ["STAYED", "ENDED2"]);

        Sessions.running = Sessions.running.filter(one => one.address !== "ENDED2")
            .concat([root.listed("NEWONE")]);
        left.left({ address: "NEWONE", title: "mend NEWONE", machine: "laptop", at: 9000 });
        Expect.same("nor is one that ended as another comes up", root.held(),
            ["STAYED", "NEWONE"]);
    }
}
