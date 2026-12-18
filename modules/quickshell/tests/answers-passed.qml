// What the launcher says of an answer of his that the agents daemon kept and
// gave to the same ask once its session raised it again, run in Qt's own
// JavaScript engine, the one the shell runs it in. The
// `a-kept-answer-that-was-used-is-a-row-of-its-own` check copies
// launcher/AnswersPassed.js, tests/lib/Expect.js and tests/lib/Beside.js
// beside this file, with launcher/Agents.qml as agents-view.txt, and runs
// `qml -platform offscreen answers-passed.qml`. The records are the agents
// daemon's as their names were agreed with its cell (kind `answer-passed`, no
// `row`), made up here: which of the daemon's records are one and in what
// order, what a row and its drawer say of one, of one whose act may have run
// twice and of one bearing no label, and how Agents' view watches them.
import QtQuick
import "AnswersPassed.js" as Passed
import "Beside.js" as Beside
import "Expect.js" as Expect

QtObject {
    // The words as launcher/words/on.json's on:waiting:passed says them.
    readonly property var said: ({
            kind: "an answer kept and used",
            side: "used {used} \u00b7 you answered {answer} {answered}",
            sideWhen: "used {used} \u00b7 you answered {answered}",
            sideTwice: "may have run twice \u00b7 used again {used} \u00b7 you answered {answer}"
                + " {answered}",
            sideTwiceWhen: "may have run twice \u00b7 used again {used} \u00b7 you answered"
                + " {answered}",
            why: "the agents daemon kept your answer and gave it to the same ask once its"
                + " session raised it again",
            twice: "the agents daemon gave this answer once before, and no word of its session"
                + " says it read it"
        })

    // A time as these cases say one, so none reads a clock or a zone.
    function clock(at) {
        return `t${at}`;
    }

    // One as the daemon serves it: the want as its session said it at the
    // giving under `ask`, when he answered, when his answer was used, what he
    // chose, the start and raising of the ask his row showed him as he answered,
    // and whether an earlier giving was taken with no word that it was read.
    function record(fields) {
        return Object.assign({
            kind: "answer-passed",
            key: "answer-passed:agents:WANTA:approval@1:200",
            address: "wanta",
            ask: { kind: "want", key: "want:agents:wanta", address: "wanta",
                title: "Merge Cell", asked: "Merge it?", said: "Merge it?",
                whole: "Merge it?\n\nIts checks passed.", wants: "approval",
                answers: ["Yes, Merge It", "No"] },
            answeredAt: 100,
            passedAt: 200,
            answerLabel: "Yes, Merge It",
            shownSince: 90,
            shownRaised: 95,
            handedAgain: false
        }, fields);
    }

    function listing() {
        const held = {
            // A want the daemon keeps says when he answered too, and an answer
            // that reached nobody is another record: neither is one.
            "want:agents:WANTA": { kind: "want", key: "want:agents:WANTA", address: "WANTA",
                answeredAt: 50, passedAt: 60 },
            ungiven: { kind: "answer-ungiven", key: "ungiven", answeredAt: 50, letGoAt: 60 },
            early: record({ key: "early", passedAt: 150 }),
            late: record({ key: "late", passedAt: 300 }),
            twin: record({ key: "atwin", passedAt: 300 }),
            unkeyed: record({ key: "" }),
            unanswered: record({ key: "unanswered", answeredAt: "then" }),
            unused: record({ key: "unused", passedAt: null })
        };
        Expect.same("only the daemon's records of the kind, keyed and saying both when he"
            + " answered and when it was used, the latest used first and twins by their keys",
            Passed.listed(held).map(one => one.key), ["atwin", "late", "early"]);
        Expect.same("no records held lists none",
            [Passed.listed(null), Passed.listed({})], [[], []]);
    }

    function telling() {
        Expect.same("a record tells whose ask it was, what was asked, his answer, both moments"
            + " and that its act ran once",
            Passed.told(record({ answerLabel: " Yes,\nMerge It " })),
            { key: "answer-passed:agents:WANTA:approval@1:200", address: "WANTA",
                name: "Merge Cell", asked: "Merge it?", whole: "Merge it?\n\nIts checks passed.",
                label: "Yes, Merge It", answered: 100, used: 200, twice: false });
        const bare = Passed.told(record({ ask: { address: "wanta", asked: "Merge\nit?" },
            answerLabel: null }));
        Expect.same("an ask with no title is named by its address, and no label is none",
            [bare.name, bare.asked, bare.whole, bare.label], ["WANTA", "Merge it?", "", ""]);
        const titled = Passed.told(record({ ask: { title: "Merge Cell", said: "Merge Cell" } }));
        Expect.same("an ask that says only its title says nothing asked beside it",
            [titled.name, titled.asked], ["Merge Cell", ""]);
        Expect.same("only a record saying so outright may have run twice",
            [true, "true", 1, undefined].map(again =>
                Passed.told(record({ handedAgain: again })).twice),
            [true, false, false, false]);
    }

    function rows() {
        const once = Passed.told(record({}));
        Expect.same("a row's side says when it was used, then what he answered and when",
            Passed.sideOf(once, said, clock), "used t200 \u00b7 you answered Yes, Merge It t100");
        const twice = Passed.told(record({ handedAgain: true }));
        Expect.same("one whose act may have run twice says so first, and that it was used again",
            Passed.sideOf(twice, said, clock),
            "may have run twice \u00b7 used again t200 \u00b7 you answered Yes, Merge It t100");
        const bare = Passed.told(record({ answerLabel: "" }));
        Expect.same("one bearing no label says when he answered, once or twice",
            [Passed.sideOf(bare, said, clock),
                Passed.sideOf(Passed.told(record({ answerLabel: "", handedAgain: true })), said,
                    clock)],
            ["used t200 \u00b7 you answered t100",
                "may have run twice \u00b7 used again t200 \u00b7 you answered t100"]);
        Expect.same("its drawer says his answer, when he answered, when it was used and why",
            Passed.factsOf(once, said, clock), [
                { id: "answeredBefore", value: "Yes, Merge It" },
                { id: "ungiven:answered", value: "t100" },
                { id: "passed:used", value: "t200" },
                { id: "passed:why", value: said.why }]);
        Expect.same("one that may have run twice says why it may, last",
            Passed.factsOf(twice, said, clock).slice(3), [
                { id: "passed:why", value: said.why },
                { id: "passed:twice", value: said.twice }]);
        Expect.same("a fact the record doesn't say is left out",
            Passed.factsOf(bare, said, clock).map(fact => fact.id),
            ["ungiven:answered", "passed:used", "passed:why"]);
    }

    // A clock's seconds, which a drawer says after each moment's minute, since
    // an answer and its use can stand in one minute.
    function seconds() {
        const minute = new Date(2025, 10, 13, 19, 12, 0).getTime();
        Expect.same("a moment's seconds are said in two digits after a colon",
            [0, 7000, 59999].map(after => Passed.seconds(minute + after)),
            [":00", ":07", ":59"]);
    }

    function counts() {
        const all = [record({}), record({ handedAgain: true }), record({ handedAgain: "yes" })];
        Expect.same("those whose act may have run twice are those saying so outright",
            [Passed.twice(all).length, Passed.twice([]).length, Passed.twice(null).length],
            [1, 0, 0]);
    }

    Component.onCompleted: Expect.run(() => {
        listing();
        telling();
        rows();
        seconds();
        counts();
        watched();
    })

    // Agents' view as the check copies it beside this file: no check makes it
    // with the agents daemon behind it short of the desktop's, which waits on
    // the daemon serving the record, so until then its wiring is read from its
    // source. The kind is named by a watch of its own and by no other, since a
    // daemon that knows no such kind refuses whole the watch that names it;
    // that watch is paced, its refusal is said once a hello, a move of one
    // tells whatever reads the list, the list is of what that watch holds, and
    // nothing asks the daemon to clear one.
    function watched() {
        const view = Beside.viewed(Qt.resolvedUrl("agents-view.txt"));
        const wired = [
            "readonly property var passedKind: passedLink.item",
            "Daemon { socket: `${Quickshell.env(\"XDG_RUNTIME_DIR\")}/daemons/agents.sock` "
                + "kind: [AnswersPassed.KIND] watching: provider.launcherOpen "
                + '? ({ place: "agents" }) '
                + ': ({ place: "agents", every: provider.shutPace }) paced: provider.launcher '
                + "answersWhole: true onHeard: () => provider.passedMoves += 1 "
                + "onTold: answer => provider.passedTold(answer) }",
            "function passedTold(answer) { const refused = AnswersUngiven.refusedOnce(answer, "
                + "passedRefusalSaid); passedRefusalSaid = refused.said; "
                + "if (refused.why !== null) console.info(",
            "readonly property var answersPassed: { void passedMoves; return "
                + "AnswersPassed.listed(passedKind?.held ?? {}); }"
        ];
        Expect.same("Agents watches the kind in a paced watch of its own, says that watch "
            + "refused once a hello, and lists what it holds anew as one moves",
            wired.map(line => view.split(line).length - 1), [1, 1, 1, 1]);
        Expect.same("and names the kind in that watch alone, and asks the daemon nothing of one",
            [view.split("AnswersPassed.KIND").length - 1, view.split("passedKind.ask").length - 1],
            [1, 0]);
    }
}
