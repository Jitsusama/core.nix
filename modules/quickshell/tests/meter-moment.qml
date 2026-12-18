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
    // either side of the wall clock this reads. A hold too short to be
    // counted as one (up to `held`) just before a step moves that tick
    // back by the hold, so `early` covers both, as `late` does a hold
    // between a step and its spending. Each wrong rule the cases guard
    // against (timed from showing or the change, never restarted, kept
    // seen once hidden) spends 100 ms or more earlier than right, or at the
    // 1 s cap, and a meter lasting twice its moment 150 ms late, past
    // either bound even with such a hold.
    readonly property int early: 50
    readonly property int late: 70
    // A busy builder holds this thread for as long as it likes, as one
    // fired the first case's spending 68 ms late (2026-11-27). Held where a
    // case's time is made, it fires the spending late, runs a step after
    // the spending it was meant to come before, or, held just before a
    // step, has the meter's Timer count from the driver's tick before the
    // hold and so spend early. Then what the case judges is the builder, not
    // the meter. A spending in its bounds was moved by nothing that matters,
    // so a case is judged first. Only one judged wrong is asked what moved
    // it: a step that ran more than `stepLate` late (past a driver's tick
    // and the cases' own 5 ms tick), a time past the case's span, or the
    // thread held more than `held` (two of the driver's ticks, so one it
    // missed isn't a hold) before the spending. One judged right is asked
    // only whether a step ran late, or a hold set its spending's time, by
    // enough to carry a wrong rule into its bounds (`sure`, see `unsure`).
    // Either is then tried again, and fails, naming both, only when that was
    // so on every try. A wrong one that nothing moved fails at once.
    readonly property int held: 34
    readonly property int stepLate: 25
    readonly property int tries: 5
    // How far a step run late, or a hold, may move a pass before it could
    // have carried a wrong rule's spending into the bounds: each wrong rule
    // is 100 ms early or 150 ms late, so it takes a move of what's left past
    // `early` or `late`. A step a missed tick or two behind, as a steadily
    // loaded builder runs them, moves nothing a wrong rule needs, so a
    // right pass spends no try on it.
    readonly property int sure: Math.min(100 - early, 150 - late)

    // Each case: what's done when, in ms from showing; and when it's spent,
    // as the step it lasts from (-1 for showing) and how long after, or
    // null for never within the case's span, with whether it was seen. One
    // whose frame comes late in its most says its own `lasts`, twice the
    // rest's, so that its frame, even from a step run `stepLate` late,
    // comes clear of the earliest its most may fire, and the wrong rule,
    // spent at the most, is 150 ms early.
    readonly property var cases: [
        { name: "never shown a frame, it's spent at the most it lasts, unseen",
          does: [], from: -1, after: root.atMost, seen: false, span: 1300 },
        { name: "shown a frame 300 ms on, it lasts from then, not from showing",
          does: [[300, "shown"]], from: 0, after: root.lasts, seen: true, span: 800 },
        { name: "shown a frame late in its most, it lasts from then, not to its most",
          does: [[850, "shown"]], from: 0, lasts: 300, after: 300, seen: true, span: 1500 },
        { name: "changed before its frame, it waits for its frame",
          does: [[50, "again"], [400, "shown"]], from: 1, after: root.lasts, seen: true,
          span: 900 },
        { name: "changed once seen, it lasts from the change",
          does: [[20, "shown"], [120, "again"]], from: 1, after: root.lasts, seen: true,
          span: 600 },
        { name: "taken by another once seen, it waits for the other's frame",
          does: [[20, "shown"], [120, "afresh"], [500, "shown"]], from: 2, after: root.lasts,
          seen: true, span: 1000 },
        { name: "taken by another whose frame never shows, it's spent at its most, unseen",
          does: [[20, "shown"], [120, "afresh"]], from: 1, after: root.atMost, seen: false,
          span: 1500 },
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
    // The last hold the ticks saw, `[from, to]` on the wall clock, which
    // the next case takes as its own when its last tick ended it.
    property var lastHold: null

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
        // The meter's Timer counts from the driver's last tick, so a hold
        // the last tick ended, or one since it, is this case's own: from
        // before it began, it can move a spending timed from showing.
        const now = Date.now();
        holds = [lastHold, [ticked, now]]
            .filter(hold => hold !== null && hold[0] > 0 && hold[1] >= ticked
                && hold[1] - hold[0] > held)
            .map(([from, to]) => [from - now, to - now]);
        lastHold = null;
        moment.showing = false;
        began = now;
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
        else if (what === "afresh")
            moment.afresh();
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
        // Spent by its moment once seen, and by its most only when never
        // seen, as the desktop test reads it from what the meter says.
        Expect.same(`${one.name}, lasted its moment`, heard.lasted, one.seen);
    }

    // The first of the case's steps that ran more than `bound` late, or ""
    // when each ran on time.
    function lateStep(one, bound) {
        for (let step = 0; step < did.length; step++) {
            const behind = did[step] - one.does[step][0];
            if (behind > bound)
                return `its step ${step} ran ${behind} ms late`;
        }
        return "";
    }

    // What moved the case's time, or "" when nothing did.
    function moved(one) {
        const step = lateStep(one, stepLate);
        if (step !== "")
            return step;
        if (one.after !== null) {
            const due = (one.from < 0 ? 0 : did[one.from]) + one.after;
            if (due + late > one.span)
                return `its time of ${due} ms fell past its span of ${one.span} ms`;
        }
        const until = heard === null ? one.span : heard.after;
        const hold = holds.find(([from]) => from < until);
        return hold === undefined ? ""
            : `the thread was held ${hold[1] - hold[0]} ms from ${hold[0]} ms`;
    }

    // What set the time of a spending in its bounds, other than the meter,
    // or "" when nothing did: a step run late, which moves a wrong rule's
    // time as well as the right one's; a hold it came as the thread was let
    // go from; or one just before the step it lasts from (showing, at 0,
    // for a case timed from it), which has the meter's Timer count from the
    // driver's tick before the hold. Each, `sure` ms or more, can carry a
    // wrong meter's spending into its bounds, so such a pass says nothing.
    function unsure(one) {
        if (heard === null)
            return "";
        const ranLate = lateStep(one, sure - 1);
        if (ranLate !== "")
            return ranLate;
        const step = one.from < 0 ? 0 : did[one.from];
        const hold = holds.find(([from, to]) => to - from >= sure
            && ((from < heard.after && heard.after <= to + stepLate)
                || (from < step && step <= to + stepLate)));
        return hold === undefined ? ""
            : `its spending was timed by the thread held ${hold[1] - hold[0]} ms `
                + `from ${hold[0]} ms`;
    }

    function judge() {
        const one = cases[at];
        let judgment = "";
        let why = "";
        try {
            judged(one);
            why = unsure(one);
            judgment = `${one.name}: spent in its bounds`;
        } catch (error) {
            judgment = error.message;
            why = moved(one);
            if (why === "") {
                fail(judgment);
                return;
            }
        }
        if (why === "") {
            at += 1;
            tried = 0;
            begin();
            return;
        }
        tried += 1;
        if (tried < tries) {
            console.log(`${judgment}; ${why}, so it's tried again`);
            begin();
            return;
        }
        fail(`${judgment}, and on each of ${tries} tries its time was moved, `
            + `on the last as ${why}`);
    }

    Moment {
        id: moment
        lasts: root.cases[root.at]?.lasts ?? root.lasts
        atMost: root.atMost
        onSpent: (wasSeen, lasted) => {
            if (root.heard === null)
                root.heard = { after: Date.now() - root.began, seen: wasSeen, lasted };
        }
    }

    Timer {
        id: tick
        interval: 5
        repeat: true
        onTriggered: {
            const one = root.cases[root.at];
            const wall = Date.now();
            if (wall - root.ticked > root.held) {
                root.lastHold = [root.ticked, wall];
                root.holds = root.holds.concat([[root.ticked - root.began, wall - root.began]]);
            }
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
