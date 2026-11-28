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
    // A busy builder holds this thread for as long as it likes, as it held
    // the first case's for 68 ms (2026-11-27). A held thread fires every
    // timer late and may run a case's steps after the spending they were
    // meant to come before, so what the case would judge is the builder,
    // not the meter. The cases' own tick sees it, as a gap between its
    // ticks longer than `held`. Such a case is tried again rather than
    // judged, and fails only when the thread was held on every try.
    readonly property int held: 40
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
    // When each of the case's steps really ran, in ms from showing, and
    // the longest the thread was held between two ticks.
    property var did: []
    property double ticked: 0
    property double longest: 0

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
        longest = 0;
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

    function judge() {
        const one = cases[at];
        if (longest > held) {
            tried += 1;
            if (tried < tries) {
                console.log(`${one.name}: the thread was held ${longest} ms, so it's tried again`);
                begin();
                return;
            }
            fail(`${one.name}: the thread was held on each of ${tries} tries, `
                + `${longest} ms on the last, so nothing was judged`);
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
            root.longest = Math.max(root.longest, wall - root.ticked);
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
