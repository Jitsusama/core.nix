pragma ComponentBehavior: Bound
// Presses his Reopen Them All's ostiole to each of its ends
// (modules/quickshell/Sessions.qml's ostioleForAll), with niri stood in
// and the one address every ostiole answers at stood in beside it
// (tests/stand-ins/ostioles-at.qml), while the files two ostioles that run
// and one killed outright would have left lie under the runtime folder,
// read by nothing. With no daemon at the address an ostiole is opened.
// Else the one raised is the one used last among those the address lists,
// never the terminal a dead one's file still names, though it was used
// after them all. With none listed one is opened, once, however often he
// presses while it is asked for or on its way, a terminal he already had
// or another program's window being none of its own; once its window is
// listed a press raises that, and once he has closed it a press asks
// afresh. An answer that comes after his keys moved raises none and opens
// none, and nor does one that never comes, each said to the journal; and
// with no Ostiole installed none is opened. It exits 0 once that holds,
// and otherwise 1, saying what didn't.
import qs
import Quickshell
import QtQuick
import "Expect.js" as Expect
import "Ostioles.js" as Ostioles

ShellRoot {
    id: root

    // The Ostiole's entry as the launcher would read it.
    readonly property var entry: ["ostiole", "--hold"]
    // What the journal says of a press, after what it did.
    readonly property string of: "for those his press reopens"
    // How long an ask of the address is waited for in the step whose
    // answer never comes: long enough for the ask to reach the stand-in,
    // and far short of the twenty seconds the shell begins with.
    readonly property int shortPatience: 500

    // The desk as niri and the windows daemon tell of it, each window a
    // terminal's one, given as [id, pid, order], `order` greater the later
    // he used it. 50 and 51 each draw an ostiole that runs, 52 draws none,
    // and 53 is the terminal an ostiole killed outright ran in.
    readonly property var terminals: [[50, 500, 5], [51, 600, 9], [52, 700, 20], [53, 650, 30]]
    function stands(given) {
        const kept = Object.create(null);
        const listed = Object.create(null);
        for (const [id, pid, order] of given) {
            kept[`window:${id}`] = { key: `window:${id}`, id, pid, opened: "kitty",
                workspace: 40, column: id, down: 1, order };
            listed[id] = { id, pid, workspace_id: 40, opened: "kitty",
                layout: { pos_in_scrolling_layout: [id, 1] } };
        }
        Sessions.windowsKept = kept;
        Niri.windows = listed;
        Niri.revision += 1;
    }
    // A window as the one address lists it (modules/portal/contract).
    function window(process, terminal, address) {
        return { key: `window:${process}`, kind: "window", process, terminal,
            shows: address === "" ? null : { address, session: "s", name: address,
                machine: null },
            opening: null, typing: "window", focused: false, touched: 1796680000000 + process,
            buffers: [], since: 1796680000000 };
    }
    // The two that run: one on a cell in 50's terminal, one on none in 51's.
    readonly property var running: [window(9001, 500, "LATELY"), window(9002, 600, "")]

    // What niri and the journal had been told as the step was pressed.
    property var pressed: ({ acts: 0, spawns: 0, said: 0, at: 0 })
    function press() {
        pressed = { acts: Niri.acts.length, spawns: Niri.spawns.length,
            said: Report.said.length, at: Date.now() };
        Sessions.ostioleForAll();
    }
    // What came of the last press: the windows raised, the programs
    // begun, the journal's lines, how many lists the address was asked in
    // all, and what the shell holds as coming.
    function came() {
        const coming = Sessions.ostioleComing;
        return { raised: Niri.acts.slice(pressed.acts).filter(act => act.FocusWindow)
                .map(act => act.FocusWindow.id),
            begun: Niri.spawns.slice(pressed.spawns), said: Report.said.slice(pressed.said),
            lists: at.lists,
            coming: coming ? `opened ${coming.opened}, came ${coming.came}` : "none" };
    }
    readonly property string opens: `kitty ${entry.join(" ")}`

    // Each press in turn: `sets` lays what it stands on, `unpressed` says
    // the step only lets something go, and `meant` is what came of the
    // last press once the step has ended.
    readonly property var steps: [
        { path: "pressed with no daemon at the one address",
            sets: () => root.stands(root.terminals),
            meant: () => ({ raised: [], begun: [root.opens],
                said: [`opened an ostiole ${root.of}`], lists: 0,
                coming: "opened true, came null" }),
            clears: () => {
                Sessions.ostioleComing = null;
                at.active = true;
            } },
        { path: "the address greeted once it is there", unpressed: true,
            ended: () => at.greeted > 0,
            meant: () => root.came() },
        { path: "pressed with the terminal of an ostiole killed outright used last",
            sets: () => {
                at.windows = root.running;
            },
            meant: () => ({ raised: [51], begun: [],
                said: [`raised the ostiole in window 51 ${root.of}`], lists: 1,
                coming: "none" }) },
        { path: "pressed with the one on a cell used after the one on none",
            sets: () => root.stands(root.terminals.map(one => one[0] === 50 ? [50, 500, 40]
                : one)),
            meant: () => ({ raised: [50], begun: [],
                said: [`raised the ostiole in window 50 ${root.of}`], lists: 2,
                coming: "none" }) },
        { path: "pressed twice with none open, the address slow to answer",
            sets: () => {
                at.windows = [];
                at.keeps = true;
            },
            then: () => Sessions.ostioleForAll(),
            ended: () => at.kept.length > 0,
            meant: () => ({ raised: [], begun: [], said: [], lists: 3,
                coming: "opened false, came null" }) },
        { path: "its answer, that none is open", unpressed: true,
            sets: () => {
                at.keeps = false;
                at.answers();
            },
            meant: () => ({ raised: [], begun: [root.opens],
                said: [`opened an ostiole ${root.of}`], lists: 3,
                coming: "opened true, came null" }) },
        // Niri tells of a window as it changes too, and of every
        // program's: a terminal he had at the press that says a new title
        // and another program's new window are neither the one opened.
        { path: "pressed again as a terminal he had changes and another program opens",
            atOnce: true,
            sets: () => {
                const other = { id: 62, pid: 900, workspace_id: 40, opened: "firefox",
                    layout: { pos_in_scrolling_layout: [62, 1] } };
                Niri.windowOpenedOrChanged(Niri.windows["50"]);
                Niri.windows = Object.assign({}, Niri.windows, { "62": other });
                Niri.revision += 1;
                Niri.windowOpenedOrChanged(other);
            },
            meant: () => ({ raised: [], begun: [], said: [], lists: 3,
                coming: "opened true, came null" }) },
        { path: "pressed once the one opened has its window", atOnce: true,
            sets: () => {
                const opened = { id: 61, pid: 800, workspace_id: 40, opened: "kitty",
                    layout: { pos_in_scrolling_layout: [61, 1] } };
                Niri.windows = Object.assign({}, Niri.windows, { "61": opened });
                Niri.revision += 1;
                Niri.windowOpenedOrChanged(opened);
            },
            meant: () => ({ raised: [61], begun: [], said: [], lists: 3,
                coming: "opened true, came 61" }) },
        { path: "pressed after he closed the one opened",
            sets: () => root.stands(root.terminals),
            meant: () => ({ raised: [], begun: [root.opens],
                said: [`opened an ostiole ${root.of}`], lists: 4,
                coming: "opened true, came null" }),
            clears: () => {
                Sessions.ostioleComing = null;
            } },
        { path: "pressed with two that run, the address slow to answer",
            sets: () => {
                at.windows = root.running;
                at.keeps = true;
            },
            ended: () => at.kept.length > 0,
            meant: () => ({ raised: [], begun: [], said: [], lists: 5,
                coming: "opened false, came null" }) },
        { path: "its answer, his keys in another window by then", unpressed: true,
            sets: () => {
                Niri.focused = 52;
                Niri.current = 52;
                at.keeps = false;
                at.answers();
            },
            meant: () => ({ raised: [], begun: [], said: [`left the ostiole in window 51 `
                + `where it is ${root.of}: the focus moved since the press`], lists: 5,
                coming: "none" }) },
        { path: "pressed with none open, the address slow to answer",
            sets: () => {
                at.windows = [];
                at.keeps = true;
            },
            ended: () => at.kept.length > 0,
            meant: () => ({ raised: [], begun: [], said: [], lists: 6,
                coming: "opened false, came null" }) },
        { path: "its answer, a layer having taken his keys by then", unpressed: true,
            sets: () => {
                Niri.focused = null;
                at.keeps = false;
                at.answers();
            },
            meant: () => ({ raised: [], begun: [], said: [`opened no ostiole ${root.of}: `
                + "the focus moved since the press"], lists: 6, coming: "none" }),
            clears: () => {
                Niri.current = null;
            } },
        { path: "pressed where the address never answers",
            sets: () => {
                Sessions.ostiolePatience = root.shortPatience;
                at.windows = root.running;
                at.keeps = true;
            },
            meant: () => ({ raised: [], begun: [], said: [`opened no ostiole ${root.of}: `
                + "those open were never listed"], lists: 7, coming: "none" }),
            // Its answer comes after all, to an ask that has ended: the
            // next press reads that nothing came of it.
            clears: () => {
                at.keeps = false;
                at.answers();
            } },
        { path: "pressed with no Ostiole installed and none open",
            sets: () => {
                Sessions.portalWords = [];
                at.windows = [];
            },
            meant: () => ({ raised: [], begun: [], said: [`opened no ostiole ${root.of}: `
                + "no Ostiole is installed"], lists: 8, coming: "none" }) }
    ]
    property int step: -1

    // What the one address lists, read into what Ostioles chooses among;
    // read last, so a shell that asks the address nothing is said by
    // what its press did and not by a reader it lacks.
    function reads() {
        const records = [window(9001, 500, "LATELY"), window(9002, 600, ""),
            Object.assign(window(9003, 700, "AFLOAT"), { terminal: null }),
            Object.assign(window(9004, 700, "REEF"), { kind: "session" }),
            Object.assign(window(9005, 700, "SHOAL"), { process: "9005" }), null, "a line"];
        Expect.same("only a window in a terminal that says its process is one to raise",
            Ostioles.listed(records).map(one => `${one.pid}:${one.kitty}:${one.cell}`),
            ["9001:500:LATELY", "9002:600:"]);
        Expect.same("an answer with no records lists none, whatever it holds instead",
            [undefined, null, "none", { records: [] }].map(one => Ostioles.listed(one).length),
            [0, 0, 0, 0]);
        const heard = [];
        const first = Ostioles.once(answer => heard.push(answer));
        first("an answer");
        first(undefined);
        Expect.same("an ask is ended by whichever came first, and only by that", heard,
            ["an answer"]);
    }

    function begin(one) {
        (one.sets ?? (() => {}))();
        if (one.unpressed === true)
            return;
        press();
        (one.then ?? (() => {}))();
        if (one.atOnce === true)
            Expect.same(`${one.path}, at once`, came(), one.meant());
    }
    function check() {
        try {
            if (step < 0) {
                Sessions.portalWords = entry;
                step = 0;
                begin(steps[0]);
                return;
            }
            const one = steps[step];
            const ended = one.ended ? one.ended()
                : JSON.stringify(came()) === JSON.stringify(one.meant());
            // Every end here comes of a stand-in that answers at once, or
            // of the patience a step set short.
            if (!ended && Date.now() - pressed.at < 10000)
                return;
            Expect.same(one.path, came(), one.meant());
            (one.clears ?? (() => {}))();
            step += 1;
            if (step === steps.length) {
                reads();
                console.log("his reopen them all ends in an ostiole that answers");
                Qt.exit(0);
                return;
            }
            begin(steps[step]);
        } catch (error) {
            Expect.fail(error.message);
        }
    }

    // The one address, stood in, there only once the first step has ended.
    OstiolesAt {
        id: at

        active: false
    }

    Timer {
        running: true
        repeat: true
        interval: 100
        onTriggered: root.check()
    }
}
