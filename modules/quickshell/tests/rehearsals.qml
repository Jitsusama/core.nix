// What the shell makes of a rehearsal's want, run in Qt's own JavaScript
// engine, the one the shell runs it in. The
// `a-rehearsals-want-is-told-from-his` check copies
// modules/quickshell/Rehearsals.js, PiSource.js and tests/lib/Expect.js
// beside this file and runs it offscreen. Only a `want` bearing the mark at
// its top level, and bearing it true, is turned away. A session is marked
// only where its node's record and its presence's want both say so and it
// asks a question or says a blocked run, and is left off only while no want
// of it is served; the node's word comes off its record's top level, never
// from a presence. One back says the one cause that holds. A want turned
// away is said once an ask, by the daemon's name of it, whatever else of it
// moves, a key every object has among them, and an address or a name from
// outside can forge no line.
import QtQuick
import "Expect.js" as Expect
import "PiSource.js" as Pi
import "Rehearsals.js" as Rehearsals

QtObject {
    Component.onCompleted: Expect.run(cases)

    function want(more) {
        return Object.assign({ key: "want:agents:KESTRL", kind: "want", address: "KESTRL",
            known: "KESTRL question-1", since: "2026-12-01T00:00:00.000Z" }, more);
    }
    function session(wants, more) {
        return Object.assign({ address: "KESTRL", presence: { addresses: ["KESTRL"], wants } },
            more);
    }
    readonly property var asked: ({ kind: "question", said: "Which tide?", rehearsal: true })

    function cases() {
        Expect.same("a want bearing the mark is turned away, and no other record",
            [want({ rehearsal: true }), want({}), want({ rehearsal: false }),
                want({ rehearsal: "true" }), want({ answers: { rehearsal: true } }),
                want({ kind: "row", rehearsal: true }), null, undefined, {}]
                .map(one => Rehearsals.turnedAway(one)),
            [true, false, false, false, false, false, false, false, false]);

        Expect.same("a session is marked only where its node and its want both say so and "
            + "it asks in words or says a blocked run",
            [session(asked, { rehearsal: true }), session(asked, {}),
                session({ kind: "question" }, { rehearsal: true }),
                session({ kind: "blocked", rehearsal: true }, { rehearsal: true }),
                session({ kind: "approval", rehearsal: true }, { rehearsal: true }),
                session({ kind: "action", rehearsal: true }, { rehearsal: true }),
                session(undefined, { rehearsal: true }), { rehearsal: true }, null]
                .map(one => Rehearsals.marked(one)),
            [true, false, false, true, false, false, false, false, false]);

        const marked = session(asked, { rehearsal: true });
        Expect.same("one marked is left off only while no want of it is served",
            [Rehearsals.leftOut(marked, undefined), Rehearsals.leftOut(marked, null),
                Rehearsals.leftOut(marked, want({})), Rehearsals.leftOut(session(asked, {}),
                    undefined)],
            [true, true, false, false]);

        Expect.same("one back says the one cause that holds, a want served first",
            [Rehearsals.backSince(marked, want({})),
                Rehearsals.backSince(session(asked, {}), want({})),
                Rehearsals.backSince(session(asked, {}), undefined),
                Rehearsals.backSince(session({ kind: "question" }, { rehearsal: true }),
                    undefined)],
            ["the agents daemon now serves a want of it",
                "the agents daemon now serves a want of it",
                "its node no longer says it a rehearsal",
                "its presence's want no longer bears the mark"]);

        // The node's word, off the top level of its record alone.
        const record = more => Object.assign({ id: "s-kestrel", standing: "running",
            here: true, presence: { session: "s-kestrel", addresses: ["KESTRL"],
                rehearsal: true, wants: asked } }, more);
        Expect.same("the node's word is its record's own, never its presence's, here, "
            + "elsewhere and parked",
            [record({ rehearsal: true }), record({}), record({ rehearsal: "yes" }),
                record({ rehearsal: true, here: false, machine: "lighthouse" }),
                record({ rehearsal: true, standing: "parked" })]
                .map(one => Pi.placed("session:s-kestrel", one).entry.rehearsal),
            [true, undefined, undefined, true, true]);

        const line = "sessions: kept a want of KESTRL (\"KESTRL question-1\") off the "
            + "person's lists, bell and counts: the agents daemon served it as a want "
            + "bearing a rehearsal's mark, and a rehearsal's want is never the person's; a "
            + "real ask so marked is answered in its session's window";
        Expect.same("a want turned away is said whole, once an ask however it moves, and "
            + "again as its session asks another",
            [Rehearsals.said(want({ rehearsal: true }), 80),
                Rehearsals.said(want({ rehearsal: true }), 80),
                Rehearsals.said(want({ rehearsal: true, said: "Which shore?", rings: true }),
                    80),
                Rehearsals.said(want({ rehearsal: true, known: "KESTRL question-2" }), 80)
                    .includes("(\"KESTRL question-2\")"),
                Rehearsals.said(want({ rehearsal: true, known: "KESTRL question-2" }), 80)],
            [line, "", "", true, ""]);
        Expect.same("a key every object has is a key of its own, said once",
            [Rehearsals.said(want({ key: "__proto__", rehearsal: true }), 80) !== "",
                Rehearsals.said(want({ key: "__proto__", rehearsal: true }), 80),
                Rehearsals.said(want({ key: "constructor", rehearsal: true }), 80) !== ""],
            [true, "", true]);
        const forged = Rehearsals.said(want({ key: "want:agents:FORGED",
            address: "X\nsessions: rang", known: "a\nsessions: b", rehearsal: true }), 80);
        Expect.expect("an address or a name from outside forges no line of its own",
            forged.startsWith("sessions: kept a want of ") && !forged.includes("\n"), forged);

        Expect.same("those left off are said by address, with what brings one back",
            Rehearsals.leftOff(["GANNET", "KESTRL"], 80),
            ["sessions: left off what waits on the person as a rehearsal's want, its node "
                + "and its own presence both saying so; back once the agents daemon serves a "
                + "want of it: GANNET KESTRL"]);
        Expect.same("one back is said with why, and none left off or back says nothing",
            [Rehearsals.back("its node no longer says it a rehearsal", ["KESTRL"], 80),
                Rehearsals.leftOff([], 80), Rehearsals.back("anything", [], 80)],
            [["sessions: back in what waits on the person, no longer left off as a "
                + "rehearsal's want, since its node no longer says it a rehearsal: KESTRL"],
                [], []]);
        const many = Array.from({ length: 21 }, (one, at) => `CELL${at}`);
        Expect.same("past twenty they are said over lines, each saying which it is",
            Rehearsals.leftOff(many, 80).map(one => one.slice(one.lastIndexOf(": ") + 2)),
            [`${many.slice(0, 20).join(" ")} (1 of 2)`, "CELL20 (2 of 2)"]);
    }
}
