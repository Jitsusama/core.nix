// The shell's check of its own list, run in Qt's own JavaScript engine, the one the
// shell runs it in. The `needs-you-is-true` check copies launcher/AskLife.js beside this
// file with tests/lib/Expect.js, and runs `qml -platform offscreen ask-life.qml`. Each
// ask is a thing the agents daemon serves, and each item one of For You's, cut to what's
// read.
import QtQuick
import "AskLife.js" as AskLife
import "Expect.js" as Expect

QtObject {
    Component.onCompleted: Expect.run(run)

    readonly property string since: "2026-12-17T08:40:00.000Z"
    readonly property string later: "2026-12-17T17:10:00.000Z"

    function thing(wants, at, more) {
        return Object.assign({ wants: wants, since: at, rings: true,
            answers: { want: `${wants}@${at}` } }, more ?? {});
    }

    readonly property var quoted: text => JSON.stringify(text)
    readonly property int bound: 90000

    function whose(keys) {
        return keys.map(key => key.split("\u241f").slice(0, 2).join(" "));
    }

    // What is held: a question and an approval, each thing a session asks by itself, and
    // never a look that only shows him something, a want of another kind or one that says
    // no time. An address reads the same however it is written.
    function servedAreHisAsks() {
        const seen = { choices: [{ value: "seen" }] };
        const served = AskLife.served({
            SKIFF: [thing("question", since),
                thing("approval", later, { beside: true, known: "SKIFF approval" })],
            reef: [thing("approval", since, { rings: false, answers: seen }),
                thing("action", since), thing("secret-ask", since), thing("question", "")],
            TERN: [thing("approval", since, { answers: seen })],
            GULL: [thing("approval", since, { rings: false,
                answers: Object.assign({ own: true }, seen) })]
        }, ["skiff", "REEF", "TERN", "GULL"]);
        Expect.same("a question and an approval are held, each thing by itself, and none "
            + "that only shows him something, is of another kind or says no time",
            whose(served),
            ["GULL approval", "SKIFF approval", "SKIFF question", "TERN approval"]);
        Expect.same("and nothing where no session asks", [AskLife.served({}, []),
            AskLife.served(undefined, undefined), AskLife.served({ SKIFF: [] }, ["SKIFF"])],
            [[], [], []]);
    }

    // Only what For You gives a row at all: beside a session's first, one the daemon
    // names; and of a session the shell holds no more, what the daemon says it keeps
    // unheard, whose row is made of its record. Any other ask of a session not held is
    // one ended or begun again, which is the daemon's to say.
    function onlyWhatHasARowIsHeld() {
        const standing = {
            SKIFF: [thing("question", since), thing("question", later, { beside: true }),
                thing("approval", later, { beside: true, known: "" })],
            REEF: [thing("question", since, { unheard: true }),
                thing("approval", later, { beside: true, known: "REEF approval" })],
            TERN: [thing("question", since)]
        };
        Expect.same("a thing beside a first that the daemon names none is no row's, and of "
            + "a session not held only the record kept unheard is",
            [whose(AskLife.served(standing, ["SKIFF"])),
                whose(AskLife.served(standing, ["SKIFF", "REEF", "TERN"]))],
            [["REEF question", "SKIFF question"],
                ["REEF approval", "REEF question", "SKIFF question", "TERN question"]]);
    }

    // What stands on a row: a session's ask by its row's name, to the instant whatever its
    // text; an approval of a session with a look standing among his looks, whatever
    // instant the look bears, and never its question; and a look he answered, by the ask
    // its id says, which left his list by his own doing. A row of anything else stands for
    // no ask.
    function rowsAreReadByName() {
        const asks = AskLife.served({
            SKIFF: [thing("question", "2026-12-17T08:40:00Z"), thing("approval", later)],
            REEF: [thing("approval", since), thing("question", since)],
            KELP: [thing("approval", since)],
            TERN: [thing("question", since)], GULL: [thing("approval", since)]
        }, ["SKIFF", "REEF", "KELP", "TERN", "GULL"]);
        const rows = AskLife.drawn([
            { is: `want:SKIFF:question:${since}` },
            { is: `look:want:reef:approval@${later}`, look: `want:reef:approval@${later}` },
            { is: "look:a ~0123456789ab", look: "a" }, { is: "given:passwords" },
            { is: `want:TERN:approval:${since}` }, { is: "want:TERN:question:" }
        ], [{ id: `want:reef:approval@${later}`, want: { address: "reef" } },
            { id: "said:kelp:a", address: "KELP" }, { id: "a" }],
        [{ id: `want:GULL:approval@${since}` }, { id: `want:TERN:approval@${since}` },
            { id: "b" }]);
        Expect.same("an ask stands on the row its name says, an approval on its session's "
            + "look, and one he answered is his own doing; another kind's row, or one of "
            + "another instant, stands for none",
            AskLife.undrawn(asks, rows).map(key => AskLife.saidOf(key, quoted)),
            ["Now: an ask the agents daemon serves stood on no row of his list, of "
                + "\"REEF\" (question)",
            "Now: an ask the agents daemon serves stood on no row of his list, of "
                + "\"SKIFF\" (approval)",
            "Now: an ask the agents daemon serves stood on no row of his list, of "
                + "\"TERN\" (question)"]);
        Expect.same("and with no rows every ask is off them",
            AskLife.undrawn(asks, AskLife.drawn(undefined, undefined, undefined)).length, 7);
    }

    // One off his list is said once it has stood so past the bound, once for as long as it
    // stays off, and from the beginning again once it came back; the wait is to the next
    // not yet said, and none where nothing is off.
    function saidOncePastTheBound() {
        const at = Date.parse(since);
        const [a, b] = ["SKIFF\u241fquestion\u241f1", "REEF\u241fapproval\u241f2"];
        const first = AskLife.weighed({}, [a], at, bound);
        const second = AskLife.weighed(first.kept, [a, b], at + 60000, bound);
        const third = AskLife.weighed(second.kept, [a, b], at + 90000, bound);
        const fourth = AskLife.weighed(third.kept, [a, b], at + 150000, bound);
        const fifth = AskLife.weighed(fourth.kept, [a, b], at + 600000, bound);
        const back = AskLife.weighed(fifth.kept, [b], at + 600000, bound);
        const again = AskLife.weighed(back.kept, [a, b], at + 601000, bound);
        Expect.same("an ask off his list is said at the bound and never before, each by itself",
            [first, second, third, fourth].map(one => [one.said, one.due]),
            [[[], 90000], [[], 30000], [[a], 60000], [[b], null]]);
        Expect.same("said once however long it stays off, and counted anew once it came back",
            [fifth.said, fifth.due, back.said, Object.keys(back.kept), again.said, again.due],
            [[], null, [], [b], [], 90000]);
        Expect.same("and nothing waits while his list is whole",
            AskLife.weighed(again.kept, [], at + 602000, bound),
            { kept: {}, said: [], due: null });
    }

    // The line says whose ask as it was handed, quoted whole, and no kind but his two.
    function lineSaysNoOutsideWord() {
        Expect.same("an address is said only quoted, and a kind that is none of his not at all",
            [AskLife.saidOf("SKIFF\nforged: line\u241fquestion\u241f1", quoted),
                AskLife.saidOf("SKIFF\u241fa {kind}\u241f1", quoted)],
            ["Now: an ask the agents daemon serves stood on no row of his list, of "
                + "\"SKIFF\\nforged: line\" (question)",
            "Now: an ask the agents daemon serves stood on no row of his list, of "
                + "\"SKIFF\" (a want)"]);
    }

    function run() {
        servedAreHisAsks();
        onlyWhatHasARowIsHeld();
        rowsAreReadByName();
        saidOncePastTheBound();
        lineSaysNoOutsideWord();
    }
}
