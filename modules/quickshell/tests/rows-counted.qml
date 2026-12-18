// The journal's lines naming the rows For You's head counts, run in Qt's own JavaScript
// engine, the one the shell runs them in. The `the-journal-names-the-rows-for-you-counts`
// check copies launcher/RowsCounted.js beside this file with tests/lib/Expect.js, and runs
// `qml -platform offscreen rows-counted.qml`. Each item is one of For You's, cut to what's
// read, and each figure one of its head's, as Now.qml hands them.
import QtQuick
import "RowsCounted.js" as Counted
import "Expect.js" as Expect

QtObject {
    Component.onCompleted: Expect.run(run)

    readonly property string since: "2026-12-17T08:40:00.000Z"
    readonly property string opening: "Now: For You's head counts "
    readonly property string first: ", its rows as this shell first heard its sources: "
    readonly property string moved: ", moved by these rows: "

    function ask(address, kind, more) {
        return Object.assign({ kind: "agent", is: `want:${address}:${kind}:${since}` },
            more ?? {});
    }
    function toDo(quest, id, title) {
        return { kind: "do", is: `item:${quest}:${id ?? title} ~0123456789ab`,
            toDo: { quest: quest, id: id, title: title } };
    }
    function look(id) {
        return { kind: "look", is: `look:${id} ~0123456789ab`, look: id };
    }
    function landing(key) {
        return { kind: "try", is: `given:on:waiting:try:${key}` };
    }

    // The head as Now.qml hands it: each figure by the words the journal says it in, what
    // it counts and the rows it counts.
    function head(toDos, looks, tries, counts) {
        return Counted.stood([
            { says: "to do", count: counts?.[0] ?? toDos.length, rows: toDos },
            { says: "to look at", count: counts?.[1] ?? looks.length, rows: looks },
            { says: "to try", count: counts?.[2] ?? tries.length, rows: tries }]);
    }

    // How long the rows stand still before the first line, and how long a source is
    // waited for, in milliseconds, as Now.qml hands them.
    readonly property int quiet: 3000
    readonly property int bound: 60000

    function weighed(kept, standing, unheard, at) {
        return Counted.weighed(kept, standing, unheard,
            { now: at, quiet: quiet, bound: bound });
    }

    // The first line of a shell that heard every source and whose rows stood still.
    function firstOf(standing) {
        return weighed(weighed({}, standing, "", 0).kept, standing, "", quiet);
    }

    // What a shell keeps once its first line was said of `standing`.
    function told(standing) {
        return firstOf(standing).kept;
    }

    // A row is named by what it is and where it came from: a session's ask by its address
    // and kind, and by which of the three feeds gave it, so two of one name are one thing
    // twice; a to-do by its hypha and id; a look and a notice by its id; a landing by its
    // key; a session standing by its address; another source's row by the launcher's key.
    function aRowIsNamedByWhereItCameFrom() {
        Expect.same("an ask says its session, its kind and what feeds it, and never since when",
            [Counted.named(ask("skiff", "question")),
                Counted.named(ask("SKIFF", "approval", { wants: "approval" })),
                Counted.named(ask("REEF", "question", { wants: "question",
                    unheard: { address: "REEF" } }))],
            ["ask:SKIFF:question", "ask-beside:SKIFF:approval", "ask-kept:REEF:question"]);
        Expect.same("a to-do, a look, a notice and a session standing each by its id",
            [Counted.named(toDo("QEST-1", "t3", "Call the bank")), Counted.named(look("L_9")),
                Counted.named(look(`want:SKIFF:approval@${since}`)),
                Counted.named({ kind: "notice", is: "notice:412 ~0123456789ab" }),
                Counted.named({ is: "critical-notice:418" }),
                Counted.named({ kind: "do", is: `stands:SKIFF:${since}` }),
                Counted.named({ kind: "do", is: "agents:to-reopen" })],
            ["to-do:QEST-1:t3", "look:L_9", `look:want:SKIFF:approval@${since}`, "notice:412",
                "critical-notice:418", "stands:SKIFF", "reopen"]);
        Expect.same("a landing by its key, a space of it an underscore, and another "
            + "source's row by the launcher's own key",
            [Counted.named(landing("s-01 core.nix#15545 2026-12-18T16:40:00Z")),
                Counted.named({ kind: "try", is: "given:on:sound:offer" })],
            ["landing:s-01_core.nix#15545_2026-12-18T16:40:00Z", "given:on:sound:offer"]);
        // The head counts it with what might interest him, so it is named as the rest are.
        Expect.same("an answer that reached nobody by the key the agents daemon keeps it "
            + "by, and none of it where that holds words",
            [Counted.named({ kind: "read",
                is: "answer-ungiven:agents:SKIFF:question:2026-12-18T16:40:00Z" }),
                Counted.named({ kind: "read", is: "answer-ungiven:agents:SKIFF:the blue key" })],
            ["answer-ungiven:agents:SKIFF:question:2026-12-18T16:40:00Z",
                "answer-ungiven:unnamed"]);
    }

    // No name holds a word of its row: a to-do with no id is told from another by its
    // title, which is never said, and an id or a key holding anything but an id's letters
    // is one somebody wrote words in. A name stops at its cap.
    function aNameNeverHoldsARowsWords() {
        Expect.same("a to-do with no id, its title one word or several, or whose id holds "
            + "words, says only its hypha",
            [Counted.named(toDo("QEST-1", undefined, "Call the bank")),
                Counted.named(toDo("QEST-1", undefined, "Dentist")),
                Counted.named(toDo("QEST-1", "call the bank", "Call the bank")),
                Counted.named({ kind: "do", is: "item:QEST-1:Call the bank ~0123456789ab" })],
            ["to-do:QEST-1:unnamed", "to-do:QEST-1:unnamed", "to-do:QEST-1:unnamed",
                "to-do:unnamed:unnamed"]);
        Expect.same("a look, a landing, a given row and an ask whose part holds words say "
            + "none of them",
            [Counted.named(look("Read this one")),
                Counted.named(landing("s-01 the bank's letter is in 2026-12-18T16:40:00Z")),
                Counted.named({ kind: "try", is: "given:on:thing:Call the bank" }),
                Counted.named(ask("SKIFF", "a kind\nforged: line"))],
            ["look:unnamed", "landing:unnamed", "given:unnamed", "ask:SKIFF:unnamed"]);
        Expect.same("a row of a shape unknown says its kind alone, where that is a word",
            [Counted.named({ kind: "read", is: "answer:Call the bank" }),
                Counted.named({ kind: "a kind", is: "Call the bank" }), Counted.named(null)],
            ["unnamed:read", "unnamed", "unnamed"]);
        Expect.same("the caps: names a line and letters a name",
            [Counted.NAMES_MOST, Counted.NAME_MOST,
                Counted.named(look("L".repeat(200))).length], [64, 96, 96]);
    }

    // What stands is each figure with what it counts and its rows' names in one order,
    // however the rows came, the second of one name numbered so a gain and a letting go of
    // it can't cancel by eye.
    function whatStandsIsTheSameHoweverItCame() {
        Expect.same("the rows in one order, and one name twice numbered",
            JSON.parse(head([toDo("QEST-1", "t3"), ask("SKIFF", "question"),
                ask("SKIFF", "question"), ask("SKIFF", "question")], [], [look("L4")])),
            [{ says: "to do", count: 4, names: ["ask:SKIFF:question", "ask:SKIFF:question:2",
                "ask:SKIFF:question:3", "to-do:QEST-1:t3"] },
            { says: "to look at", count: 0, names: [] },
            { says: "to try", count: 1, names: ["look:L4"] }]);
        Expect.same("the same words whatever order they came in, and other words once a "
            + "row is another",
            [head([ask("SKIFF", "question"), look("L9")], [], [])
                === head([look("L9"), ask("SKIFF", "question")], [], []),
                head([look("L9")], [], []) === head([look("L8")], [], [])], [true, false]);
    }

    // The first line waits until every source was heard and the rows then stood still,
    // so a source's catch-up writes none, and names every row each figure counts.
    function theFirstLineWaitsForItsSources() {
        const empty = head([], [], []);
        const one = head([ask("SKIFF", "question")], [], []);
        const whole = head([ask("SKIFF", "question"), toDo("QEST-1", "t3")], [look("L4")],
            [landing("s-01 core.nix#15545 2026-12-18T16:40:00Z")]);
        const begun = weighed({}, empty, "the sessions, the to-dos and the looks", 0);
        const heard = weighed(begun.kept, one, "", 1000);
        const caught = weighed(heard.kept, whole, "", 2000);
        const early = weighed(caught.kept, whole, "", 4000);
        const still = weighed(early.kept, whole, "", 5000);
        Expect.same("nothing while a source is unheard or the rows still move, a timer set "
            + "for the bound and then for the rows' standing still",
            [begun, heard, caught, early].map(each => [each.said, each.due]),
            [[null, bound], [null, quiet], [null, quiet], [null, 1000]]);
        Expect.same("then every figure with its count, and each row it counts by name",
            [still.said, still.due],
            [`${opening}2 to do, 1 to look at, 1 to try${first}`
                + "to do =ask:SKIFF:question =to-do:QEST-1:t3; to look at =look:L4; "
                + "to try =landing:s-01_core.nix#15545_2026-12-18T16:40:00Z", null]);
        Expect.same("said once: nothing more while the rows stand",
            weighed(still.kept, whole, "", 9000).said, null);
        Expect.same("a head that counts nothing says so", firstOf(empty).said,
            `${opening}0 to do, 0 to look at, 0 to try${first}none`);
    }

    // A source that never answers keeps the line no longer than the bound, and the line
    // then names exactly what wasn't heard.
    function aSourceUnheardIsNamedAtTheBound() {
        const one = head([ask("SKIFF", "question")], [], []);
        const unheard = Counted.unheard(true, false, false);
        const begun = weighed({}, one, unheard, 0);
        const waited = weighed(begun.kept, one, unheard, bound - 1);
        const atBound = weighed(waited.kept, one, unheard, bound);
        Expect.same("nothing before the bound, and at it the rows with what wasn't heard",
            [waited.said, waited.due, atBound.said],
            [null, 1, `${opening}1 to do, 0 to look at, 0 to try, its rows with the to-dos `
                + "and the looks not yet heard: to do =ask:SKIFF:question"]);
        Expect.same("each source by the launcher's word for it, and none where all were heard",
            [Counted.unheard(false, false, false), Counted.unheard(false, true, true),
                Counted.unheard(true, true, false), Counted.unheard(true, true, true)],
            ["the sessions, the to-dos and the looks", "the sessions", "the looks", ""]);
    }

    // After the first, a line at each change of the counted rows: every figure's count in
    // its opening, zero too, then only the figures that moved, each with what it counted
    // and counts, the rows it gained and those it let go.
    function aChangeSaysWhatWasGainedAndLetGo() {
        const before = head([ask("SKIFF", "question"), look("L2")], [look("L4")], []);
        const after = head([ask("SKIFF", "question"), toDo("QEST-1", "t3"),
            toDo("QEST-1", "t4"), ask("SKIFF", "approval", { wants: "approval" })],
            [look("L4")], [landing("s-01 a#1 1"), landing("s-01 a#2 2")]);
        const change = weighed(told(before), after, "", 70000);
        Expect.same("the figures that moved, a row gained with + and one let go with -",
            [change.said, change.due],
            [`${opening}4 to do, 1 to look at, 2 to try${moved}to do 2>4 `
                + "+ask-beside:SKIFF:approval +to-do:QEST-1:t3 +to-do:QEST-1:t4 -look:L2; "
                + "to try 0>2 +landing:s-01_a#1_1 +landing:s-01_a#2_2", null]);
        Expect.same("and the next change is told from what that one left",
            weighed(change.kept, before, "the looks", 71000).said,
            `${opening}2 to do, 1 to look at, 0 to try${moved}to do 4>2 +look:L2 `
                + "-ask-beside:SKIFF:approval -to-do:QEST-1:t3 -to-do:QEST-1:t4; "
                + "to try 2>0 -landing:s-01_a#1_1 -landing:s-01_a#2_2");
    }

    // A row swapped for another is a line though no count moved, and nothing is said
    // while the counted rows are the same ones: a row the head doesn't count is in no
    // figure handed here, so its coming and going moves nothing.
    function onlyACountedRowMovingIsALine() {
        const before = head([ask("SKIFF", "question")], [look("L4")], []);
        const swapped = head([ask("REEF", "question")], [look("L4")], []);
        const kept = told(before);
        Expect.same("a swap at the same count is a line",
            weighed(kept, swapped, "", 70000).said,
            `${opening}1 to do, 1 to look at, 0 to try${moved}to do 1>1 +ask:REEF:question `
                + "-ask:SKIFF:question");
        Expect.same("no line while the counted rows are the same, in any order",
            [weighed(kept, before, "", 70000),
                weighed(kept, head([ask("SKIFF", "question")], [look("L4")], []),
                    "the looks", 80000)].map(each => [each.said, each.due, each.kept === kept]),
            [[null, null, true], [null, null, true]]);
    }

    // A line names no more rows than its cap, and each figure cut says how many more.
    function aLineNamesNoMoreThanItsCap() {
        const many = count => Array.from({ length: count }, (_, at) => look(`L${100 + at}`));
        const whole = firstOf(head(many(60), many(10), many(3))).said;
        const parts = whole.split(first)[1].split("; ");
        Expect.same("the first figures whole, the one the cap falls in cut, the rest counted",
            [parts.length, parts[0].split(" =").length - 1, parts[1],
                parts[2], whole.split(" =").length - 1],
            [3, 60, "to look at =look:L100 =look:L101 =look:L102 =look:L103 and 6 more",
                "to try and 3 more", 64]);
        const gained = weighed(told(head([], [], [])), head(many(70), [], []), "", 70000).said;
        Expect.same("a change the same, what it gained and let go counted together",
            [gained.split(" +").length - 1, gained.endsWith(" +look:L163 and 6 more")],
            [64, true]);
    }

    // The names are the rows a figure counts, so a figure whose count is another number
    // than its rows is a fault, which the line says rather than hides.
    function aCountThatIsNotItsRowsIsSaid() {
        const faulty = head([ask("SKIFF", "question")], [], [], [2, 0, 0]);
        Expect.same("the count as the head says it, with how many rows were named",
            firstOf(faulty).said,
            `${opening}2 to do (1 rows), 0 to look at, 0 to try${first}`
                + "to do =ask:SKIFF:question");
        Expect.same("and a count that moved with no row is a line of its figure alone",
            weighed(told(head([ask("SKIFF", "question")], [], [])), faulty, "", 70000).said,
            `${opening}2 to do (1 rows), 0 to look at, 0 to try${moved}to do 1>2`);
    }

    function run() {
        aRowIsNamedByWhereItCameFrom();
        aNameNeverHoldsARowsWords();
        whatStandsIsTheSameHoweverItCame();
        theFirstLineWaitsForItsSources();
        aSourceUnheardIsNamedAtTheBound();
        aChangeSaysWhatWasGainedAndLetGo();
        onlyACountedRowMovingIsALine();
        aLineNamesNoMoreThanItsCap();
        aCountThatIsNotItsRowsIsSaid();
    }
}
