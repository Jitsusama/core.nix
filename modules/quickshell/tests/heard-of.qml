// What the shell makes of a session this machine only hears of: which acts its row
// offers, what is said of words kept from going to it, and when what it asks next
// rings, run in Qt's own JavaScript engine, the one the shell runs it in. The
// `a-far-session-loses-no-words` check copies modules/quickshell/HeardOf.js, what it
// imports, tests/lib/Expect.js and Beside.js and the launcher's vocabulary beside this
// file and runs it offscreen.
import QtQuick
import "Beside.js" as Beside
import "Expect.js" as Expect
import "HeardOf.js" as HeardOf
import "WantRaisings.js" as WantRaisings

QtObject {
    // A case that doesn't hold throws, and ends the test as a failure.
    Component.onCompleted: {
        try {
            offered();
            laidBack();
            rings();
            next();
            Qt.exit(0);
        } catch (error) {
            Expect.fail(error.message ?? String(error));
        }
    }

    // When the shell began, and moments before and after it.
    readonly property real began: Date.parse("2026-12-18T09:00:00.000Z")
    readonly property string before: "2026-12-18T08:00:00.000Z"
    readonly property string after: "2026-12-18T09:30:00.000Z"

    // A thing SKIFF asks from kestrel, raised at `since`, reached here at `reached`.
    function far(since, reached, more) {
        return Object.assign({ address: "SKIFF", wants: "question", since,
            known: `SKIFF question@${since} raised:1`, relayedFrom: "kestrel",
            reachedHere: reached, answers: { raised: 1 } }, more ?? {});
    }

    function offered() {
        Expect.same("the machine a session only heard of lives on is its presence's word",
            [HeardOf.livesOn({ relayedFrom: "kestrel" }), HeardOf.livesOn({}),
                HeardOf.livesOn(null), HeardOf.livesOn({ relayedFrom: 7 }),
                HeardOf.livesOn({ relayedFrom: " kes\ntrel " }),
                HeardOf.livesOn({ relayedFrom: "k".repeat(90) }).length],
            ["kestrel", "", "", "", "kes trel", 64]);
        const ids = ["switch", "answer", "talk", "map", "pause", "resume", "park", "wake",
            "carry", "stop", "close", "details", "more", "favourite"];
        Expect.same("such a session is offered no act that steers it, Talk among them",
            ids.filter(id => HeardOf.offers("kestrel", id)),
            ["switch", "map", "details", "more", "favourite"]);
        Expect.same("any other session is offered every act",
            ids.filter(id => HeardOf.offers("", id)), ids);
        Expect.same("while its row isn't held the shell lists Go To alone, and only with "
            + "a window to open", [HeardOf.acts(true), HeardOf.acts(false)], [["switch"], []]);
    }

    // What the vocabulary says of a thing, by its id.
    function worded(id) {
        return Beside.json(Qt.resolvedUrl("words.json")).things.find(thing => thing.id === id);
    }

    function laidBack() {
        const said = worded("agents:machine").said;
        // Each sentence is true only beside what it says: Go To is named where the row
        // offers it and nowhere else, by the name its act wears, and words are said to
        // be kept only where a field kept them (Y2YBTS's terms, 2026-12-18).
        const goTo = worded("verb:agent:switch").name;
        Expect.same("on a row that offers Go To, words kept from going are said kept, then "
            + "where their session lives, then that Go To opens it",
            HeardOf.stays(said, "SKIFF", "kestrel", HeardOf.acts(true)),
            `your words are kept \u00b7 SKIFF lives on kestrel \u00b7 ${goTo} opens it`);
        Expect.same("on a row that offers none, no Go To is said",
            [HeardOf.acts(false), ["map"], undefined]
                .map(ids => HeardOf.stays(said, "SKIFF", "kestrel", ids)),
            Array(3).fill("your words are kept \u00b7 SKIFF lives on kestrel"));
        Expect.same("what he must read comes first, since a row's say gives way from its end",
            [said.stays, said.kept].map(one => one.split(" \u00b7 ")[0]),
            Array(2).fill("your words are kept"));
        Expect.same("an ask from outside, which typed no words, is told none are kept",
            HeardOf.lives(said, "SKIFF", "kestrel"),
            "SKIFF lives on kestrel: only its choices can be picked from here");
        Expect.same("a name that holds a pattern's marks is said as it is",
            HeardOf.lives({ lives: "{name} on {machine}" }, "$&", "$1"), "$& on $1");
        // The words stay in the field beside the sentence: a field told they went
        // nowhere is answered that they stay in it, and empties for nothing else.
        const told = [];
        const hands = went => ({
            talk: () => went,
            went: () => told.push("went"),
            stayed: () => told.push("stayed")
        });
        Expect.same("words that went nowhere stay in their field, which is told so; words "
            + "that went, and no words, leave it as it was",
            [HeardOf.given("mind the reef", hands(false)), HeardOf.given("mind the reef",
                hands(true)), HeardOf.given("  ", hands(false)), told],
            [HeardOf.STAYS, undefined, undefined, ["stayed", "went"]]);
        const line = HeardOf.keptBack("SKIFF", "kestrel", "Talk", 60);
        Expect.same("the journal says whose they were for and where it lives, and no word typed",
            line, "launcher: words of the person's for a session on another machine, SKIFF "
            + "on \"kestrel\", were sent nowhere and laid back where typed (Talk)");
        Expect.expect("an address out of a plain word's shape is quoted",
            HeardOf.keptBack("SK\nIFF", "kestrel", "Talk", 60).includes("\"SK\\nIFF\""),
            "said bare");
    }

    function rings() {
        // What it asks next was raised before the shell began and reached here after:
        // weighed by its raising it stood before the shell, silent and unsaid.
        Expect.same("a far ask is weighed by when it reached here, any other by its raising",
            [HeardOf.stoodBefore(far(before, after), began),
                HeardOf.stoodBefore(far(before, before), began),
                HeardOf.stoodBefore(far(after, after), began),
                HeardOf.stoodBefore({ since: before, reachedHere: after }, began),
                HeardOf.stoodBefore({ since: after }, began),
                HeardOf.stoodBefore(far(before, undefined), began)],
            [false, true, false, true, false, true]);
        // A shell that starts again rings nothing for it: its time here is the
        // daemon's, kept through either's start, and is before the new shell began.
        Expect.same("a shell begun after it reached here rings nothing for it again",
            HeardOf.stoodBefore(far(before, after), Date.parse(after) + 60000), true);
        // The ask beneath the one that went by the bell, under the same want and
        // counted lower, which its session leads with once the first is answered.
        const want = `question@${before}`;
        const first = far(before, before, { answers: { want, raised: 4 } });
        const belled = WantRaisings.wantBelled({}, "SKIFF", first);
        const lower = far(before, after, { answers: { want, raised: 2 } });
        Expect.same("the case is one the bell reads as come up from beneath",
            WantRaisings.wantBeneath(belled, "SKIFF", lower), true);
        Expect.same("a far session's next ask rings whatever it is counted; a home "
            + "session's from beneath does not, and one said again by a later start rings "
            + "for neither",
            [HeardOf.hushed(lower, true, false),
                HeardOf.hushed({ since: after, answers: { raised: 2 } }, true, false),
                HeardOf.hushed(lower, false, true), HeardOf.hushed(lower, true, true),
                HeardOf.hushed(lower, false, false)],
            ["", "beneath", "again", "again", ""]);
    }

    function next() {
        const first = far(before, before);
        const heard = HeardOf.heardNext({}, "skiff", first);
        Expect.same("the first ask told of a far session is no next ask",
            [heard.next, heard.told], [false, { SKIFF: first.known }]);
        const again = HeardOf.heardNext(heard.told, "SKIFF", first);
        Expect.expect("the same ask told again moves nothing",
            again.next === false && again.told === heard.told, "it was kept anew");
        const second = far(after, after, { wants: "blocked",
            known: `SKIFF blocked@${after} raised:1` });
        const then = HeardOf.heardNext(heard.told, "SKIFF", second);
        Expect.same("another ask of it is its next, whatever its kind",
            [then.next, then.told], [true, { SKIFF: second.known }]);
        const home = HeardOf.heardNext(heard.told, "DORY", { known: "DORY question@x" });
        Expect.expect("a session linked from here is told nothing of",
            home.next === false && home.told === heard.told, "it was kept");
        let told = {};
        for (let at = 0; at < 80; at += 1) {
            told = HeardOf.heardNext(told, `S${at}`, far(before, before,
                { known: `S${at} question` })).told;
        }
        Expect.same("the last ask of sixty-four sessions is kept, the oldest let go",
            [Object.keys(told).length, told.S15, told.S16], [64, undefined, "S16 question"]);
        Expect.same("a next ask that went by the bell says so once, rung or kept from sounding",
            [HeardOf.nextSaid("rung", "SKIFF", second, 60),
                HeardOf.nextSaid("held", "SKIFF", second, 60),
                HeardOf.nextSaid("", "SKIFF", second, 60)],
            ["sessions: a next ask of a session on another machine went by the want bell, "
                + "SKIFF on \"kestrel\": rung",
            "sessions: a next ask of a session on another machine went by the want bell, "
                + "SKIFF on \"kestrel\": kept from sounding (held)", ""]);
    }
}
