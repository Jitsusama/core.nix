pragma ComponentBehavior: Bound
// Presses his Reopen Them All's ostiole to each of its ends
// (modules/quickshell/Sessions.qml's ostioleForAll), with niri stood in
// and the one address every ostiole answers at stood in beside it
// (tests/stand-ins/ostioles-at.qml), while the files two ostioles that run
// and one killed outright would have left lie under the runtime folder,
// read by nothing. With nothing at the address an ostiole is opened,
// whether the shell had found that out by the press or does after it; an
// address that drops an ask and stays is asked again once it greets, and
// one that goes for good while asked is nothing at the address, as is a
// name left there that takes no connection, read back as the plain file
// it is. While nothing answers there the window taken for the one opened
// is raised for as long as the desk has it, however long after, and none
// more is opened; and a press made as the address is back at its name,
// before the shell has tried it again, tries it and lists those open.
// Else the one raised is the one used last among those the address lists,
// never the terminal a dead one's file still names, though it was used
// after them all. With none listed one is opened, once, however often he
// presses while it is asked for or on its way, a terminal he already had
// or another program's window being none of its own; once its window is
// listed a press raises that, and once he has closed it a press asks
// afresh, as one does once the wait for an opened one's window is over,
// saying then that its window never came, a terminal of his opened past
// that wait being taken for none. A
// press again while the address is asked is the press his keys are judged
// by. An answer that comes after his keys moved raises none and opens
// none, and nor does one that never comes, one to an ask that had ended
// or an error in a list's place, each said to the journal, as a press
// that asked nothing again is; and with no Ostiole installed none is
// opened. It exits 0 once that holds, and otherwise 1, saying what
// didn't. The check reads what the shell said for the same lines, since
// the journal here is the stand-in's and his machine's is the console.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "Expect.js" as Expect
import "go-to-cases.js" as GoToCases
import "Ostioles.js" as Ostioles

ShellRoot {
    id: root

    // The Ostiole's entry as the launcher would read it.
    readonly property var entry: ["ostiole", "--hold"]
    // What the journal says of a press, after what it did.
    readonly property string of: "for those his press reopens"
    // What it says of a press made while one before it is still asked,
    // of one made while the ostiole opened is still to come, and of an
    // ask the address dropped or was down for.
    readonly property string listing: `asked nothing again ${of}: `
        + "those open are still being listed"
    readonly property string onItsWay: `asked nothing again ${of}: `
        + "the one opened is still coming"
    readonly property string waits: `waits to list those open ${of}: `
        + "the one address is not answering"
    // What it says at a press that finds the wait for an opened one's
    // window over.
    readonly property string gaveUp: `gave up on the ostiole opened ${of}: `
        + "its window never came"
    // Why one is opened, or the one opened raised, with the address away.
    readonly property string away: "nothing answers at the one address"
    readonly property string openedAway: `opened an ostiole ${of}: ${away}`
    readonly property string raisedAway: `raised the ostiole opened in window 64 ${of}: ${away}`
    // How long an ask of the address was waited for as the case began.
    property int fullPatience: 0
    // How often the address had been greeted as it last went.
    property int greetings: 0
    // The ostiole coming, as though asked for longer ago than a viewer's
    // window is waited for: the one way a press leaves an opened one
    // whose window never came.
    function aged() {
        Sessions.ostioleComing = Object.assign({}, Sessions.ostioleComing,
            { at: Date.now() - Sessions.viewPatience - 1 });
    }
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
        GoToCases.desk(Sessions, Niri, given);
    }
    // A window of `program`'s the desk gains, as niri tells of it.
    function gains(id, pid, program) {
        const gained = { id, pid, workspace_id: 40, opened: program,
            layout: { pos_in_scrolling_layout: [id, 1] } };
        Niri.windows = Object.assign({}, Niri.windows, { [id]: gained });
        Niri.revision += 1;
        Niri.windowOpenedOrChanged(gained);
    }
    // A window as the one address lists it (go-to-cases.js).
    function window(process, terminal, address) {
        return GoToCases.ostiole(process, terminal, address);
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
        // The shell's sessions begin as this case first names them, in
        // the turn of this press: its first try of the address is still
        // to come back, so the press waits to hear nothing is there.
        { path: "pressed before the shell has tried the one address, nothing there",
            sets: () => root.stands(root.terminals),
            meant: () => ({ raised: [], begun: [root.opens],
                said: [root.waits, root.openedAway], lists: 0,
                coming: "opened true, came null" }),
            clears: () => {
                root.aged();
                at.active = true;
            } },
        { path: "the address greeted once it is there", unpressed: true,
            ended: () => at.greeted > 0,
            saw: () => ({ greeted: at.greeted > 0 }),
            meant: () => ({ greeted: true }) },
        { path: "pressed with the terminal of an ostiole killed outright used last",
            sets: () => {
                at.windows = root.running;
            },
            meant: () => ({ raised: [51], begun: [],
                said: [root.gaveUp, `raised the ostiole in window 51 ${root.of}`], lists: 1,
                coming: "none" }) },
        { path: "pressed with the one on a cell used after the one on none",
            sets: () => root.stands(root.terminals.map(one => one[0] === 50 ? [50, 500, 40]
                : one)),
            meant: () => ({ raised: [50], begun: [],
                said: [`raised the ostiole in window 50 ${root.of}`], lists: 2,
                coming: "none" }) },
        { path: "pressed twice, from another window the second time, the address slow",
            sets: () => {
                at.keeps = true;
            },
            then: () => {
                Niri.focused = 52;
                Niri.current = 52;
                Sessions.ostioleForAll();
            },
            ended: () => at.kept.length > 0,
            meant: () => ({ raised: [], begun: [], said: [root.listing], lists: 3,
                coming: "opened false, came null" }) },
        { path: "its answer, his keys where he pressed last", unpressed: true,
            sets: () => {
                at.keeps = false;
                at.answers();
            },
            meant: () => ({ raised: [50], begun: [],
                said: [root.listing, `raised the ostiole in window 50 ${root.of}`], lists: 3,
                coming: "none" }),
            clears: () => {
                Niri.focused = null;
                Niri.current = null;
            } },
        { path: "pressed with two that run, the address slow and then dropping the ask",
            sets: () => {
                at.keeps = true;
            },
            ended: () => at.kept.length > 0,
            meant: () => ({ raised: [], begun: [], said: [], lists: 4,
                coming: "opened false, came null" }) },
        // The address is still there, as his is through a daemon starting
        // again: the ask it dropped is asked again as it greets.
        { path: "the ask dropped, the address greeting again", unpressed: true,
            sets: () => {
                at.keeps = false;
                at.drops();
            },
            meant: () => ({ raised: [50], begun: [],
                said: [root.waits, `raised the ostiole in window 50 ${root.of}`], lists: 5,
                coming: "none" }) },
        { path: "pressed with two that run, the address slow and then going",
            sets: () => {
                at.keeps = true;
            },
            ended: () => at.kept.length > 0,
            meant: () => ({ raised: [], begun: [], said: [], lists: 6,
                coming: "opened false, came null" }) },
        { path: "the address gone for good while asked", unpressed: true,
            sets: () => {
                at.keeps = false;
                root.greetings = at.greeted;
                at.drops();
                at.active = false;
            },
            meant: () => ({ raised: [], begun: [root.opens],
                said: [root.waits, root.openedAway], lists: 6,
                coming: "opened true, came null" }),
            clears: () => root.aged() },
        { path: "pressed with nothing at the one address, as the shell has found",
            meant: () => ({ raised: [], begun: [root.opens],
                said: [root.gaveUp, root.openedAway], lists: 6,
                coming: "opened true, came null" }),
            clears: () => {
                root.aged();
                at.active = true;
            } },
        { path: "the address greeted again once it is back", unpressed: true,
            ended: () => at.greeted > root.greetings,
            saw: () => ({ greeted: at.greeted > root.greetings }),
            meant: () => ({ greeted: true }) },
        // The one opened two presses back is past its wait by now: a
        // terminal he opens then is his own, and the press still says the
        // opened one's window never came.
        { path: "pressed with none open, a terminal of his opened past the wait, the address "
                + "slow and the ask ended meanwhile",
            sets: () => {
                root.gains(60, 940, "kitty");
                at.windows = [];
                at.keeps = true;
            },
            ended: () => at.kept.length > 0,
            meant: () => ({ raised: [], begun: [], said: [root.gaveUp], lists: 7,
                coming: "opened false, came null" }) },
        { path: "its answer, to an ask that had ended", unpressed: true,
            sets: () => {
                Sessions.ostioleComing = null;
                at.keeps = false;
                at.answers();
            },
            meant: () => ({ raised: [], begun: [],
                said: [root.gaveUp, `let an answer go ${root.of}: its ask had ended`], lists: 7,
                coming: "none" }) },
        { path: "pressed where the address answers an error in a list's place",
            sets: () => {
                at.refuses = "unknown-kind";
            },
            meant: () => ({ raised: [], begun: [], said: [`opened no ostiole ${root.of}: `
                + "those open were not listed, the address saying unknown-kind"], lists: 8,
                coming: "none" }),
            clears: () => {
                at.refuses = "";
            } },
        { path: "pressed twice with none open, the address slow to answer",
            sets: () => {
                at.keeps = true;
            },
            then: () => Sessions.ostioleForAll(),
            ended: () => at.kept.length > 0,
            meant: () => ({ raised: [], begun: [], said: [root.listing], lists: 9,
                coming: "opened false, came null" }) },
        // A terminal of his own that opened while the address was asked
        // is one the desk had as the ostiole was opened.
        { path: "its answer, that none is open, a terminal of his opened since the press",
            unpressed: true,
            sets: () => {
                root.gains(63, 950, "kitty");
                // The ask as old as a slow answer could make it: the wait
                // for the opened one's window is counted from its opening.
                Sessions.ostioleComing.at = Date.now() - Sessions.viewPatience - 1;
                at.keeps = false;
                at.answers();
            },
            meant: () => ({ raised: [], begun: [root.opens],
                said: [root.listing, `opened an ostiole ${root.of}`], lists: 9,
                coming: "opened true, came null" }) },
        // Niri tells of a window as it changes too, and of every
        // program's: a terminal he had at the press that says a new title
        // and another program's new window are neither the one opened.
        { path: "pressed again as a terminal he had changes and another program opens",
            atOnce: true,
            sets: () => {
                Niri.windowOpenedOrChanged(Niri.windows["50"]);
                Niri.windowOpenedOrChanged(Niri.windows["63"]);
                root.gains(62, 900, "firefox");
            },
            meant: () => ({ raised: [], begun: [], said: [root.onItsWay], lists: 9,
                coming: "opened true, came null" }) },
        { path: "pressed once the one opened has its window", atOnce: true,
            sets: () => root.gains(61, 800, "kitty"),
            meant: () => ({ raised: [61], begun: [],
                said: [`raised the ostiole opened in window 61 ${root.of}`], lists: 9,
                coming: "opened true, came 61" }) },
        { path: "pressed after he closed the one opened",
            sets: () => root.stands(root.terminals),
            meant: () => ({ raised: [], begun: [root.opens],
                said: [`opened an ostiole ${root.of}`], lists: 10,
                coming: "opened true, came null" }),
            clears: () => root.aged() },
        { path: "pressed with two that run, the address slow to answer",
            sets: () => {
                at.windows = root.running;
                at.keeps = true;
            },
            ended: () => at.kept.length > 0,
            meant: () => ({ raised: [], begun: [], said: [root.gaveUp], lists: 11,
                coming: "opened false, came null" }) },
        { path: "its answer, his keys in another window by then", unpressed: true,
            sets: () => {
                Niri.focused = 52;
                Niri.current = 52;
                at.keeps = false;
                at.answers();
            },
            meant: () => ({ raised: [], begun: [], said: [root.gaveUp,
                `left the ostiole in window 51 where it is ${root.of}: `
                + "the focus moved since the press"], lists: 11,
                coming: "none" }) },
        { path: "pressed with none open, the address slow to answer",
            sets: () => {
                at.windows = [];
                at.keeps = true;
            },
            ended: () => at.kept.length > 0,
            meant: () => ({ raised: [], begun: [], said: [], lists: 12,
                coming: "opened false, came null" }) },
        { path: "its answer, a layer having taken his keys by then", unpressed: true,
            sets: () => {
                Niri.focused = null;
                at.keeps = false;
                at.answers();
            },
            meant: () => ({ raised: [], begun: [], said: [`opened no ostiole ${root.of}: `
                + "the focus moved since the press"], lists: 12, coming: "none" }),
            clears: () => {
                Niri.current = null;
            } },
        { path: "pressed where the address never answers",
            sets: () => {
                root.fullPatience = Sessions.ostiolePatience;
                Sessions.ostiolePatience = root.shortPatience;
                at.windows = root.running;
                at.keeps = true;
            },
            meant: () => ({ raised: [], begun: [], said: [`opened no ostiole ${root.of}: `
                + "those open were never listed"], lists: 13, coming: "none" }),
            // Its answer comes after all, to an ask that has ended: the
            // next press reads that nothing came of it.
            clears: () => {
                at.keeps = false;
                at.answers();
            } },
        // The wait is still short, and over before the shell tries the
        // address again: the ask that ended is asked no more.
        { path: "pressed as the address drops the shell, greeting after the wait",
            sets: () => {
                root.greetings = at.greeted;
                at.drops();
            },
            meant: () => ({ raised: [], begun: [], said: [root.waits,
                `opened no ostiole ${root.of}: those open were never listed`], lists: 13,
                coming: "none" }) },
        { path: "the address greeted again, the ask that ended asked no more",
            unpressed: true,
            ended: () => at.greeted > root.greetings,
            saw: () => ({ greeted: at.greeted > root.greetings, lists: at.lists }),
            meant: () => ({ greeted: true, lists: 13 }) },
        { path: "pressed with no Ostiole installed and none open",
            sets: () => {
                Sessions.portalWords = [];
                at.windows = [];
            },
            meant: () => ({ raised: [], begun: [], said: [`opened no ostiole ${root.of}: `
                + "no Ostiole is installed"], lists: 14, coming: "none" }) },
        { path: "pressed with two that run, the address slow and then leaving its name",
            sets: () => {
                Sessions.ostiolePatience = root.fullPatience;
                Sessions.portalWords = root.entry;
                at.windows = root.running;
                at.keeps = true;
            },
            ended: () => at.kept.length > 0,
            meant: () => ({ raised: [], begun: [], said: [], lists: 15,
                coming: "opened false, came null" }) },
        // A name with nothing listening behind it, as a socket unit that
        // stopped or a service manager that crashed leaves: a connection
        // there is refused at every try, and waited on as a daemon
        // starting again is, the press opened none until its wait ended.
        { path: "the address gone while asked, its name left taking no connection",
            unpressed: true,
            sets: () => {
                at.keeps = false;
                at.drops();
                at.active = false;
                left.setText("nothing listens here\n");
            },
            // The name is read back: left a socket, or left nothing, the
            // steps from here on would be the nothing-there steps again.
            saw: () => Object.assign(root.came(), { name: GoToCases.nameRead(name) }),
            meant: () => ({ raised: [], begun: [root.opens],
                said: [root.waits, root.openedAway], lists: 15,
                coming: "opened true, came null", name: "nothing listens here" }),
            clears: () => root.aged() },
        { path: "pressed with the name still taking no connection",
            meant: () => ({ raised: [], begun: [root.opens],
                said: [root.gaveUp, root.openedAway], lists: 15,
                coming: "opened true, came null" }) },
        { path: "the one opened has its window, the name taking none still", unpressed: true,
            sets: () => root.gains(64, 810, "kitty"),
            saw: () => ({ coming: root.came().coming, name: GoToCases.nameRead(name) }),
            meant: () => ({ coming: "opened true, came 64", name: "nothing listens here" }) },
        // Past the wait for its window the one opened was let go, and
        // with nothing to list those open each press opened one more.
        { path: "pressed past the wait for the one opened, the name taking none still",
            sets: () => root.aged(),
            meant: () => ({ raised: [64], begun: [], said: [root.raisedAway], lists: 15,
                coming: "none" }) },
        { path: "pressed again, the name taking none still",
            meant: () => ({ raised: [64], begun: [], said: [root.raisedAway], lists: 15,
                coming: "none" }) },
        // The address is at its name again in the turn of the press, the
        // shell's own next try seconds off: read by its last try the press
        // took it for away and opened one beside the two that run.
        { path: "pressed as the address is back at its name, before the shell tried it again",
            sets: () => {
                at.active = true;
            },
            meant: () => ({ raised: [51], begun: [],
                said: [`raised the ostiole in window 51 ${root.of}`], lists: 16,
                coming: "none" }) }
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
        Expect.same("an answer with no list says its error's code, held to a code's shape",
            [null, undefined, { records: [] }, { error: { code: "unknown-kind" } },
                { error: { code: "Not a code\n" } }, {}].map(one => Ostioles.unlisted(one)),
            ["", "", "", "unknown-kind", "no list", "no list"]);
        const heard = [];
        const first = Ostioles.once(answer => heard.push(answer));
        first("an answer");
        first(undefined);
        Expect.same("an ask is ended by whichever came first, and only by that", heard,
            ["an answer"]);
    }

    function begin(one) {
        (one.sets ?? (() => {}))();
        if (one.unpressed === true) {
            // What the last press came to is still read from that press;
            // only the step's own wait begins now.
            pressed = Object.assign({}, pressed, { at: Date.now() });
            return;
        }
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
            const saw = one.saw ?? came;
            const ended = one.ended ? one.ended()
                : JSON.stringify(saw()) === JSON.stringify(one.meant());
            // Every end here comes of a stand-in that answers at once, of
            // the patience a step set short, or of the shell trying the
            // address again, two seconds after it dropped.
            if (!ended && Date.now() - pressed.at < 10000)
                return;
            Expect.same(one.path, saw(), one.meant());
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
    // Lays a plain file at the address's name once the stand-in has let
    // it go, before the turn is over: a connection to it is refused. It
    // is given words to hold, a file view writing nothing where it is
    // handed the nothing it already holds.
    FileView {
        id: left

        path: at.path
        preload: false
        blockWrites: true
        printErrors: false
    }
    // Reads the name back, apart from the view that laid it, which holds
    // the words it was given whether or not they reached the name.
    FileView {
        id: name

        path: at.path
        preload: false
        blockLoading: true
        printErrors: false
    }

    Timer {
        running: true
        repeat: true
        interval: 100
        onTriggered: root.check()
    }
}
