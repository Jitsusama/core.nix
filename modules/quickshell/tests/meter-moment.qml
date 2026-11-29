// A meter's moment (modules/quickshell/Moment.qml), timed in Qt's own
// engine. The `a-meter-stays-its-moment-once-seen` check copies Moment.qml
// and tests/lib/Expect.js beside this file and runs it offscreen, its moment
// a tenth of a meter's so the cases take a second or so. Each case shows a
// moment, does what it says at its times, and is held to when it's spent.
import QtQuick
import "Expect.js" as Expect

Item {
    id: root

    // A tenth of a meter's: 150 ms once seen, and 1 s at most.
    readonly property int lasts: 150
    readonly property int atMost: 1000
    // How far before its time a spending may come, and how far after, its
    // time counted from when the step that began it really ran. A QML Timer
    // is stepped by the animation driver's ticks, about 16 ms apart
    // offscreen, and starts from the last one, so it ends up to a tick
    // either side of the wall clock this reads. Each wrong rule the cases
    // guard against (timed from showing or the change, never restarted,
    // kept seen once hidden) spends 100 ms or more earlier than right, or
    // at the 1 s cap, and a meter lasting twice its moment 150 ms late.
    readonly property int early: 30
    readonly property int late: 70
    // A busy builder holds this thread for as long as it likes, as one
    // fired the first case's spending 68 ms late (2026-11-27). Held where a
    // case's time is made, it fires the spending late, or runs a step after
    // the spending it was meant to come before, so what the case would
    // judge is the builder, not the meter. A late step alone moves
    // nothing: the meter is told each step as it's timed, and a spending is
    // judged from when its step really ran. So a case is tried again rather
    // than judged only when a step meant to come before the spending ran
    // more than `stepLate` late (past a driver's tick and the cases' own
    // 5 ms tick) and after it, when its time fell past the case's span, or
    // when the cases' tick saw the thread held more than `held` within its
    // spending's bounds. A case fails so only when its time was moved on
    // every try.
    readonly property int held: 40
    readonly property int stepLate: 25
    readonly property int tries: 5

    // Each case: what's done when, in ms from showing; and when it's spent,
    // as the step it lasts from (-1 for showing) and how long after, or
    // null for never within the case's span, with whether it was seen.
    readonly property var cases: [
        { name: "never shown a frame, it's spent at the most it lasts, unseen",
          does: [], from: -1, after: root.atMost, seen: false, span: 1300 },
        { name: "shown a frame 300 ms on, it lasts from then, not from showing",
          does: [[300, "shown"]], from: 0, after: root.lasts, seen: true, span: 800 },
        { name: "changed before its frame, it waits for its frame",
          does: [[50, "again"], [400, "shown"]], from: 1, after: root.lasts, seen: true,
          span: 900 },
        { name: "changed once seen, it lasts from the change",
          does: [[20, "shown"], [120, "again"]], from: 1, after: root.lasts, seen: true,
          span: 600 },
        { name: "hidden before it's spent, it's never spent",
          does: [[20, "shown"], [80, "hide"]], after: null, seen: true, span: 1300 },
        { name: "shown again once hidden, it waits for a frame anew",
          does: [[20, "shown"], [80, "hide"], [100, "show"], [600, "shown"]], from: 3,
          after: root.lasts, seen: true, span: 1100 }
    ]

    property int at: 0
    property int tried: 0
    property double began: 0
    property var heard: null
    property int done: 0
    // When each of the case's steps really ran, and each time the thread
    // was held more than `held` between two ticks, in ms from showing.
    property var did: []
    property double ticked: 0
    property var holds: []

    function fail(why) {
        console.warn(`FAIL ${why}`);
        Qt.callLater(Qt.exit, 1);
    }

    function begin() {
        if (at === cases.length) {
            Qt.exit(0);
            return;
        }
        heard = null;
        done = 0;
        did = [];
        holds = [];
        moment.showing = false;
        began = Date.now();
        ticked = began;
        moment.showing = true;
        tick.start();
    }

    function act(what) {
        did = did.concat([Date.now() - began]);
        if (what === "shown")
            moment.shown();
        else if (what === "again")
            moment.again();
        else
            moment.showing = what === "show";
    }

    function judged(one) {
        if (one.after === null) {
            Expect.expect(one.name, heard === null, `spent at ${heard?.after} ms`);
            return;
        }
        const due = (one.from < 0 ? 0 : did[one.from]) + one.after;
        Expect.expect(one.name, heard !== null, `never spent, due at ${due} ms`);
        const off = heard.after - due;
        Expect.expect(one.name, off >= -early && off <= late,
            `spent at ${heard.after} ms, ${off} ms off its time of ${due} ms, `
                + `held to ${early} ms early and ${late} ms late`);
        Expect.same(`${one.name}, seen`, heard.seen, one.seen);
    }

    // What moved the case's time, or "" when nothing did.
    function moved(one) {
        if (heard !== null) {
            for (let step = 0; step < one.does.length; step++) {
                const meant = one.does[step][0];
                const behind = did[step] - meant;
                if (meant < heard.after && did[step] >= heard.after && behind > stepLate)
                    return `its step ${step} ran ${behind} ms late, after the spending`;
            }
        }
        if (one.after === null)
            return "";
        const due = (one.from < 0 ? 0 : did[one.from]) + one.after;
        if (due + late > one.span)
            return `its time of ${due} ms fell past its span of ${one.span} ms`;
        const hold = holds.find(([from, to]) => from < due + late && to > due - early);
        return hold === undefined ? ""
            : `the thread was held ${hold[1] - hold[0]} ms at its time of ${due} ms`;
    }

    function judge() {
        const one = cases[at];
        const why = moved(one);
        if (why !== "") {
            tried += 1;
            if (tried < tries) {
                console.log(`${one.name}: ${why}, so it's tried again`);
                begin();
                return;
            }
            fail(`${one.name}: its time was moved on each of ${tries} tries, `
                + `on the last as ${why}, so nothing was judged`);
            return;
        }
        try {
            judged(one);
        } catch (error) {
            fail(error.message);
            return;
        }
        at += 1;
        tried = 0;
        begin();
    }

    Moment {
        id: moment
        lasts: root.lasts
        atMost: root.atMost
        onSpent: wasSeen => {
            if (root.heard === null)
                root.heard = { after: Date.now() - root.began, seen: wasSeen };
        }
    }

    Timer {
        id: tick
        interval: 5
        repeat: true
        onTriggered: {
            const one = root.cases[root.at];
            const wall = Date.now();
            if (wall - root.ticked > root.held)
                root.holds = root.holds.concat([[root.ticked - root.began, wall - root.began]]);
            root.ticked = wall;
            const now = wall - root.began;
            while (root.done < one.does.length && one.does[root.done][0] <= now) {
                root.act(one.does[root.done][1]);
                root.done += 1;
            }
            if (now >= one.span) {
                stop();
                root.judge();
            }
        }
    }

    Component.onCompleted: begin()
}
