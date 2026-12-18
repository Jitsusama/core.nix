// Which letter Super+N opens next and what an opened one says, run in Qt's
// own JavaScript engine, the one the shell runs it in. The
// `super-n-opens-the-next-letter` check copies
// modules/quickshell/launcher/Letters.js and Order.js, which it imports,
// and AskChanged.js and AskedAgain.js, which a letter's last lines are read by,
// beside this file and runs `qml -platform offscreen letters.qml`. Each case
// is one of E6N55C's rulings of 2026-12-15 on Joel's words of the day before:
// what a thing wants of him sets its kind, never where it came from; his
// answers open first, the oldest leading, then what only he can do, then
// what is only to read; the pile holds still while the launcher is open, a
// newcomer joining at its end; ending a letter opens the next, and ]b and [b
// step and leave it lying; only what can say all six parts opens as a
// letter; and one whose session left out what led to it says so. Then
// the head an opened letter says above its rows: what led to it, how it
// stands and since when, and nothing a letter doesn't have.
import QtQuick
import "AskChanged.js" as AskChanged
import "AskedAgain.js" as AskedAgain
import "Letters.js" as Letters

QtObject {
    // A case that throws fails the run, where qml would else stay up waiting.
    Component.onCompleted: {
        try {
            run();
        } catch (error) {
            console.warn(`the test threw: ${error}`);
            Qt.exit(1);
        }
    }

    // The words a letter is said in, as words.json's `on:waiting:next` holds
    // them.
    readonly property var said: ({
            count: "{at} of {of}",
            onPath: "\u00b7 {count}",
            next: "next",
            holds: "holds up {name}",
            holdsOwn: "holds up its own work",
            by: "with {names}",
            began: "began {ago}",
            ledLeftOut: "{name} didn't say what led to this"
        })

    function check(failures, what, got, want) {
        const [had, wanted] = [JSON.stringify(got), JSON.stringify(want)];
        if (had !== wanted)
            failures.push(`${what}: got ${had}, wanted ${wanted}`);
    }

    function names(things) {
        return things.map(thing => thing.is).join(" ");
    }

    function kinds(failures) {
        const cases = [
            ["somebody waiting on his word wants his answer", { asks: true }, "answer"],
            ["and still his answer where only he can give it", { asks: true, does: true },
                "answer"],
            ["what only he can do wants an act", { does: true }, "do"],
            ["what wants neither is only to read", {}, "read"],
            ["as is nothing at all", null, "read"]
        ];
        for (const [what, thing, kind] of cases)
            check(failures, what, Letters.kindOf(thing), kind);
        check(failures, "what a session asks, a thing to do, a meeting and the machine's own "
            + "open as letters; Slack, mail and a look open where they came from",
            ["session", "todo", "meeting", "machine", "slack", "mail", "look", "", undefined]
                .map(from => Letters.opened({ from })),
            [true, true, true, true, false, false, false, false, false]);
    }

    function order(failures) {
        const at = minutes => Date.parse("2026-12-15T12:00:00Z") - minutes * 60000;
        const things = [
            { is: "battery", does: true, since: at(1) },
            { is: "timer", since: at(50) },
            { is: "receipts", asks: true, since: at(12) },
            { is: "sign-in", does: true, since: at(60) },
            { is: "backup", asks: true, since: "2026-12-15T09:00:00Z" },
            { is: "lease", since: at(5) }
        ];
        check(failures, "his answers open first, then what only he can do, then what is only to "
            + "read, the one that has waited longest leading each",
            names(Letters.pile(things)), "backup receipts sign-in battery timer lease");
        check(failures, "each says its kind",
            Letters.pile(things).map(thing => thing.kind).join(" "),
            "answer answer do do read read");
        check(failures, "one saying no time follows every one that does, and those alike keep "
            + "the order they came",
            names(Letters.pile([{ is: "a", asks: true }, { is: "b", asks: true, since: at(1) },
                { is: "c", asks: true }, { is: "d", asks: true, since: at(1) }])), "b d a c");
        check(failures, "among what only he can do, what people wait on leads the machine's "
            + "own, however long that has waited, as a meeting begun leads a battery about to go",
            names(Letters.pile([{ is: "battery", does: true, from: "machine", since: at(30) },
                { is: "disk", does: true, from: "machine" },
                { is: "meeting", does: true, from: "meeting", since: at(2) },
                { is: "sign-in", does: true, from: "todo" }])), "meeting sign-in battery disk");
        check(failures, "a thing named twice is one letter, and one with no name is none",
            names(Letters.pile([{ is: "a" }, { is: "a", asks: true }, { is: "" }, {}])), "a");
        check(failures, "no thing is an empty pile", Letters.pile(null), []);
    }

    // An ask leaves the pile once the node has put his answer to it, and never before.
    function answered(failures) {
        const put = { want: "question@1", says: "asks this", stage: "answered", talk: "t1" };
        const by = (list, says) => Letters.withSession({ list }, { want: "question@1", says },
            50000);
        check(failures, "an ask is answered by an answer to it that the node has put, and by "
            + "none that's only sent, failed or unheard, that its session took nothing of, "
            + "that was to another ask or to what it asked before, nor by no answer at all",
            [by([put], "asks this"), by([Object.assign({}, put, { stage: "sent" })], "asks this"),
                by([Object.assign({}, put, { stage: "failed" })], "asks this"),
                by([Object.assign({}, put, { stage: "unheard" })], "asks this"),
                by([Object.assign({}, put, { untaken: true })], "asks this"),
                by([Object.assign({}, put, { want: "question@2" })], "asks this"),
                by([put], "asks that"), by([], "asks this"), by(undefined, "asks this")],
            [true, false, false, false, false, false, false, false, false]);
        check(failures, "where the answer or the ask says nothing of what's asked, the id "
            + "alone tells; and an ask naming no want is answered by nothing",
            [by([{ want: "question@1", stage: "answered" }], "asks this"), by([put], undefined),
                Letters.withSession({ list: [put] }, { says: "asks this" }, 50000),
                Letters.withSession({ list: [Object.assign({}, put, { want: "" })] },
                    { want: "", says: "asks this" }, 50000)],
            [true, true, false, false]);
        const taken = (at, list) => Letters.withSession({ list: list ?? [put],
            took: { t1: 30000 } }, { want: "question@1", says: "asks this" }, at);
        check(failures, "an answer its session has taken holds its ask for the hold after "
            + "that was first heard and no longer, so an ask asked again as it was is "
            + "his again; one taken is told by its own talk, a later answer to the same "
            + "ask holding it anew",
            [taken(30000), taken(30000 + Letters.takenHolds() - 1),
                taken(30000 + Letters.takenHolds()), taken(90000),
                taken(90000, [Object.assign({}, put, { talk: "t2" }), put])],
            [true, true, false, false, true]);
        const written = fields => Letters.withSession({ list: [], took: {} },
            Object.assign({ want: "question@1", says: "asks this" }, fields), 50000);
        check(failures, "an ask that says he has written to it waits on its session with "
            + "no answer kept, as for a line typed in its window, and only while it "
            + "says so as a time",
            [written({ writtenTo: "2026-12-16T16:20:00Z" }), written({ writtenTo: "" }),
                written({ writtenTo: null }), written({})],
            [true, false, false, false]);
        const before = (took, list) => Letters.answeredBefore({ list: list ?? [put], took },
            { want: "question@1", says: "asks this" });
        check(failures, "the answer an ask is asked again past is his newest to it that its "
            + "session took, and none where it took none, none is kept, or it took nothing "
            + "of the one that is",
            [before({ t1: 30000 }), before({}), before({ t1: 30000 }, []),
                before({ t1: 30000 }, [Object.assign({}, put, { untaken: true })]),
                before({ t1: 1, t2: 2 }, [Object.assign({}, put, { talk: "t2" }), put])?.talk],
            [put, null, null, null, "t2"]);
        const tells = { answered: "You answered {part}, {clock} \u00b7 it asks again.",
            answeredOwn: "You answered \u201c{part}\u201d, {clock} \u00b7 it asks again." };
        const again = fields => Letters.againSaid(Object.assign({ at: 7 }, fields), tells,
            at => `11:5${at}`).map(line => line.said);
        const own = "split it by the days each trip covers, but only where the receipt names "
            + "a day at all";
        check(failures, "a letter asked again says what he answered and when: an answer by "
            + "its label, his own words in quotes and cut at a whole word, on one line; "
            + "and nothing where no answer is kept",
            [again({ words: "The First Trip" }), again({ words: "file it\nby day", own: true }),
                again({ words: own, own: true }), Letters.againSaid(null, tells, String)],
            [["You answered The First Trip, 11:57 \u00b7 it asks again."],
                ["You answered \u201cfile it by day\u201d, 11:57 \u00b7 it asks again."],
                ["You answered \u201csplit it by the days each trip covers, but only where "
                    + "the\u2026\u201d, 11:57 \u00b7 it asks again."], []]);
        const under = Letters.headSaid({ led: "Eleven name two trips.", labelled:
            Letters.againSaid({ words: "The First Trip", at: 7 }, tells, String) }, said, "");
        check(failures, "that line stands last under what led to it, half a line apart, "
            + "and is the one line the head keeps where it cuts",
            [under.led.split("\n").length, under.apart, under.hung, under.keeps],
            [2, [false, true], [false, false], 1]);
        const changedTells = {
            changedAfter: "It asks something else since your word there, {clock}." };
        const changed = want => AskChanged.line(want, changedTells, at => `11:5${at % 10}`);
        check(failures, "a letter whose ask was raised changed after his word says so and "
            + "when, last and apart as an answer asked again past is; and nothing where its "
            + "want says no such time",
            [changed({ changedAfterPersonsWord: "1970-01-01T00:00:00.007Z" }),
                changed({ changedAfterPersonsWord: "after his line" }), changed({}),
                changed(null)],
            [[{ said: "It asks something else since your word there, 11:57.", hung: false,
                apart: true, kept: true }], [], [], []]);
        askedAgain(failures);
        check(failures, "an ask he has answered is none of the pile, though it's asked still",
            names(Letters.pile([{ is: "a", asks: true, answered: true }, { is: "b", asks: true },
                { is: "c", asks: true, answered: false }])), "b c");
    }

    // An ask its session raised anew after a word of his ended the one before says that
    // it is asked again, from its want's own fields: a question or a block that says
    // when it first stood, earlier than its start, and bears no mark that he has
    // written to it since. A yes of his is asked for once (his words, 2026-12-18), so
    // one truly raised again must say so, or it reads as his answer lost.
    function askedAgain(failures) {
        const first = "1970-01-01T00:00:00.003Z";
        const since = "1970-01-01T00:00:00.007Z";
        const want = fields => Object.assign({ wants: "question", since, firstSince: first },
            fields);
        const clock = at => `11:5${at % 10}`;
        const side = one => AskedAgain.said(one, "asked again {clock} after your answer",
            clock);
        check(failures, "a question or a block that first stood before its start, with no "
            + "mark that he wrote to it since, says it is asked again and when it was, a "
            + "mark of an answer that is no time and says no why being no mark",
            [side(want({})), side(want({ wants: "blocked" })), side(want({ writtenTo: "" })),
                side(want({ writtenTo: null })), side(want({ answeredAt: "soon" })),
                side(want({ answerRefused: "  " }))],
            Array(6).fill("asked again 11:57 after your answer"));
        check(failures, "one that says no first standing, or none earlier than its start, "
            + "says today's words, as does one that is no time, an approval, whose session "
            + "was cut off and no word of his behind it, one he has written to since, which "
            + "is answered, one raised changed, which says that, one the daemon marks as "
            + "bearing an answer of his that reached no session, which says that and "
            + "is no answer its session took, and no want at all",
            [side({ wants: "question", since }), side(want({ firstSince: since })),
                side(want({ firstSince: "1970-01-01T00:00:00.009Z" })),
                side(want({ firstSince: "an hour ago" })), side(want({ firstSince: 3 })),
                side(want({ since: "just now" })), side(want({ wants: "approval" })),
                side(want({ wants: "look" })), side(want({ wants: undefined })),
                side(want({ writtenTo: "1970-01-01T00:00:00.008Z" })),
                side(want({ changedAfterPersonsWord: "1970-01-01T00:00:00.005Z" })),
                side(want({ answeredAt: 5 })),
                side(want({ answeredAt: 5, answerRefused: "its session ended" })),
                side(want({ answerRefused: "its session ended" })),
                side(null), side(undefined)],
            Array(16).fill(""));
        check(failures, "and nothing where it has no words for it",
            AskedAgain.said(want({}), undefined, clock), "");
        // An answer of his the daemon let go, never given, reached nobody, so nothing says
        // the ask is raised again after it: what the row says of that answer leads, and
        // that it is asked again, and when, follows (DM2UB0's ruling, 2026-12-18).
        const ungiven = want({ answeredAt: 5, answerRefused: "its session ended" });
        const led = "your answer could not be given: its session ended";
        const after = (one, said) => AskedAgain.after(one, "{said} \u00b7 asked again {clock}",
            clock, said);
        check(failures, "one raised again bearing the mark of an answer that reached no "
            + "session says that first and then that it is asked again, and its moment "
            + "alone; what a row says of any other ask stands as it was, and has no moment",
            [after(ungiven, led), AskedAgain.when(ungiven, clock),
                after(want({ answeredAt: 5 }), "answered 11:50"), after(ungiven, ""),
                after(want({}), led), after(null, led),
                after({ wants: "question", since, answeredAt: 5 }, led),
                after(want({ wants: "approval", answeredAt: 5 }), led),
                AskedAgain.after(ungiven, undefined, clock, led),
                AskedAgain.when(want({}), clock), AskedAgain.when(null, clock),
                AskedAgain.when(want({ wants: "approval", answeredAt: 5 }), clock)],
            [`${led} \u00b7 asked again 11:57`, "11:57", "answered 11:50 \u00b7 asked again 11:57",
                "", led, led, led, led, led, "", "", ""]);
        const tells = { askedAgain: "It asks again after your answer, {clock}.",
            askedAgainUngiven: "It asks again, {clock}." };
        const answered = [{ said: "You answered Yes, 11:50 \u00b7 it asks again." }];
        check(failures, "its letter says so last and apart, as one raised changed does; one "
            + "that says what he answered says that alone, one never asked again nothing, "
            + "and one whose answer reached no session that it asks again, of no answer",
            [AskedAgain.line(want({}), tells, clock), AskedAgain.line(want({}), tells, clock, []),
                AskedAgain.line(want({}), tells, clock, answered),
                AskedAgain.line({ wants: "question", since }, tells, clock),
                AskedAgain.line(ungiven, tells, clock),
                AskedAgain.line(ungiven, tells, clock, answered)],
            [[{ said: "It asks again after your answer, 11:57.", hung: false, apart: true,
                kept: true }], [{ said: "It asks again after your answer, 11:57.",
                hung: false, apart: true, kept: true }], [], [],
                [{ said: "It asks again, 11:57.", hung: false, apart: true, kept: true }],
                []]);
    }

    function stillness(failures) {
        const first = Letters.held([], ["a", "b", "c", "d"]);
        check(failures, "the pile is held as it first opened", first, ["a", "b", "c", "d"]);
        // b was answered and left; e came and would sort ahead of everything.
        const later = Letters.held(first, ["e", "a", "c", "d"]);
        check(failures, "a newcomer joins at the end and one that left is counted no more, the "
            + "rest in the order they stood", later, ["a", "c", "d", "e"]);
        check(failures, "so the one after an answered 1 of 3 is 1 of 2",
            Letters.placed(Letters.held(["a", "b", "c"], ["b", "c"]), "b"), { at: 1, of: 2 });
        check(failures, "where he is counts from one, among all it holds",
            [Letters.placed(first, "a"), Letters.placed(later, "c"), Letters.placed(later, "e")],
            [{ at: 1, of: 4 }, { at: 2, of: 4 }, { at: 4, of: 4 }]);
        check(failures, "and one it never held is nowhere", Letters.placed(first, "z"), null);
        const chord = Letters.chordSaid([{ text: "Super" }, { text: "N" }]);
        check(failures, "a chord is said as the launcher draws one, a key pressed after "
            + "another a space apart",
            [chord, Letters.chordSaid([{ text: "g" }, { text: "t", after: true }]),
                Letters.chordSaid(undefined)], ["Super+N", "g t", ""]);
        check(failures, "said after the letter's name on the path, and not at all for one "
            + "the pile doesn't hold",
            [Letters.countSaid(Letters.placed(first, "a"), said),
                Letters.countSaid(Letters.placed(first, "d"), said),
                Letters.countSaid(null, said)],
            ["\u00b7 1 of 4", "\u00b7 4 of 4", ""]);
        check(failures, "the foot names the key that opens the next only while one stands "
            + "after it, and only where a chord opens it",
            [Letters.nextKey(chord, said, true), Letters.nextKey(chord, said, false),
                Letters.nextKey("", said, true)],
            [["Super+N", "next"], null, null]);
    }

    function steps(failures) {
        const held = ["a", "b", "c", "d"];
        check(failures, "Super+N opens the first still standing",
            [Letters.nextOf(held, held), Letters.nextOf(held, ["c", "d"]),
                Letters.nextOf(held, [])],
            ["a", "c", ""]);
        check(failures, "ending a letter opens the next still standing after it",
            [Letters.nextOf(held, ["a", "c", "d"], "b"), Letters.nextOf(held, ["a", "d"], "b")],
            ["c", "d"]);
        check(failures, "after the last, one he stepped past is come back to, and with none "
            + "left nothing opens",
            [Letters.nextOf(held, ["a", "b"], "d"), Letters.nextOf(held, [], "d")], ["a", ""]);
        check(failures, "a newcomer is after all it held, and the first for a pile not yet held",
            [Letters.nextOf(held, ["a", "e"], "d"), Letters.nextOf([], ["e", "f"], "")],
            ["e", "e"]);
        check(failures, "]b steps to the next still standing and [b to the one before, past any "
            + "that left",
            [Letters.besideOf(held, ["a", "c", "d"], { from: "a", by: 1 }),
                Letters.besideOf(held, ["a", "c", "d"], { from: "c", by: -1 })], ["c", "a"]);
        check(failures, "a step never wraps, so the pile has an end, and from a letter it "
            + "doesn't hold it goes nowhere",
            [Letters.besideOf(held, held, { from: "d", by: 1 }),
                Letters.besideOf(held, held, { from: "a", by: -1 }),
                Letters.besideOf(held, held, { from: "z", by: 1 })], ["", "", ""]);
        check(failures, "a newcomer come while the last is open is the one after it, and the "
            + "last is before it",
            [Letters.besideOf(held, held.concat(["e"]), { from: "d", by: 1 }),
                Letters.besideOf(held, held.concat(["e"]), { from: "e", by: -1 })], ["e", "d"]);
    }

    function parts(failures) {
        const whole = "Eleven of March's receipts name two trips.\n\n"
            + "Nothing on them says which trip paid.\n\n"
            + "Where does a receipt go that names two trips?\n";
        const line = "Where does a receipt go that names two trips?";
        check(failures, "what led to an ask is its whole question but its own line",
            Letters.ledBy(line, whole),
            "Eleven of March's receipts name two trips.\n\nNothing on them says which trip paid.");
        check(failures, "its line found in the middle leaves what stood around it, a paragraph "
            + "apart", Letters.ledBy("Which?", "Before.\nWhich?\nAfter."), "Before.\n\nAfter.");
        check(failures, "a whole that doesn't hold the line is all of what led to it",
            Letters.ledBy("Which trip?", "The receipts name two."), "The receipts name two.");
        check(failures, "and one saying no more than the line led to nothing",
            [Letters.ledBy(line, line), Letters.ledBy(line, ""), Letters.ledBy(line, undefined),
                Letters.ledBy(line, `  ${line}\n`)], ["", "", "", ""]);

        const noon = Date.parse("2026-12-15T12:00:00Z");
        const ago = at => `${Math.round((noon - at) / 60000)} min ago`;
        check(failures, "since when is said with how long ago",
            Letters.sinceSaid(Date.parse("2026-12-15T11:48:00Z"), () => "11:48", ago),
            "11:48 \u00b7 12 min ago");
        heads(failures);

        const letter = { triggered: "Receipts Filed by Trip", is: line, led: "Eleven name two." };
        check(failures, "a letter saying what led to it says nothing was left out",
            Letters.leftSaid(letter, said), "");
        const bare = Object.assign({}, letter, { led: "  " });
        check(failures, "an ask that doesn't say what led to it says plainly who left it out",
            Letters.leftSaid(bare, said), "Receipts Filed by Trip didn't say what led to this");
        check(failures, "but never of the thing itself, nor of nobody, as a thing to do with "
            + "no session is",
            [Letters.leftSaid({ triggered: "Sign In", is: "Sign In" }, said),
                Letters.leftSaid({ is: "Sign In" }, said), Letters.leftSaid(null, said)],
            ["", "", ""]);
    }

    // What a letter says above its rows (Letters.headSaid).
    function heads(failures) {
        const since = "11:48 \u00b7 12 min ago";
        const asked = { triggered: "Receipts Filed by Trip", is: "Which trip?",
            led: "Eleven of March's receipts\nname two trips.\n\n  Nothing says which paid.",
            holds: "March's other 140 receipts" };
        check(failures, "a letter's head says what led to it as one run of words, its lines "
            + "the head's to break, what it holds up and since when",
            Letters.headSaid(asked, said, since),
            { led: "Eleven of March's receipts name two trips. Nothing says which paid.",
                left: "", stands: "holds up March's other 140 receipts", when: since,
                hung: [false], apart: [false], keeps: 0 });
        check(failures, "one holding up only the thing its path names says its own work "
            + "waits, never that name again",
            Letters.headSaid(Object.assign({}, asked, { holds: "Receipts Filed by Trip" }),
                said, since).stands, "holds up its own work");
        check(failures, "one whose session left out what led to it says so in that place, "
            + "and one saying no time says none",
            Letters.headSaid({ triggered: "Receipts Filed by Trip", is: "Which trip?", led: " " },
                said, ""),
            { led: "", left: "Receipts Filed by Trip didn't say what led to this", stands: "",
                when: "", hung: [], apart: [], keeps: 0 });
        check(failures, "what began says who is in it and when it began, never what it "
            + "holds up",
            [Letters.headSaid({ began: true, holds: "Ana Lima and 2 others" }, said, since),
                Letters.headSaid({ began: true }, said, since)],
            [{ led: "", left: "", stands: "with Ana Lima and 2 others",
                    when: "began 11:48 \u00b7 12 min ago", hung: [], apart: [], keeps: 0 },
                { led: "", left: "", stands: "", when: "began 11:48 \u00b7 12 min ago", hung: [],
                    apart: [], keeps: 0 }]);
        check(failures, "what says what he's to do leaves that to its row, and says here "
            + "only what happens otherwise",
            Letters.headSaid({ triggered: "Battery", is: "8% left", holds: "Reef Quest",
                does: "plug in to keep going", led: "left unplugged, the machine stops" },
                said, ""),
            { led: "left unplugged, the machine stops", left: "", stands: "", when: "",
                hung: [false], apart: [false], keeps: 0 });
        check(failures, "a head saying nothing takes no room, and one saying any part does",
            [Letters.headSays(Letters.headSaid({ is: "Sign In" }, said, "")),
                Letters.headSays(null),
                Letters.headSays(Letters.headSaid({ is: "Sign In" }, said, since)),
                Letters.headSays(Letters.headSaid(asked, said, ""))],
            [false, false, true, true]);
    }

    function ways(failures) {
        const key = id => ({ key: `verb:on:waiting:${id}:on:waiting:want:AB12CD` });
        const asked = [key("answer:0"), key("deal"), key("own"), key("go"), key("notNow")];
        check(failures, "what a session asks is gone into at its session, never by an answer",
            Letters.wayOf("session", asked), key("go"));
        check(failures, "a thing to do is gone into where it's done, and else at its session",
            [Letters.wayOf("todo", [key("deal"), key("go"), key("done")]),
                Letters.wayOf("todo", [key("deal"), key("done")]),
                Letters.wayOf("todo", [key("done"), key("notNow")])],
            [key("go"), key("deal"), null]);
        check(failures, "a meeting is gone into by its first act, its call",
            Letters.wayOf("meeting", [{ name: "Join" }, { name: "Open in Calendar" }]),
            { name: "Join" });
        check(failures, "the machine's own is gone into at a place of the launcher's, never "
            + "by an act that changes how things stand",
            [Letters.wayOf("machine", [{ name: "Save Power", into: "" }]),
                Letters.wayOf("machine", [{ name: "Stop" }, { name: "Show", into: "timers" }]),
                Letters.wayOf("machine", [])],
            [null, { name: "Show", into: "timers" }, null]);
        const cell = { key: "verb:agent:cell:AB12CD" };
        check(failures, "under what it is a letter lists what he chooses among: never its "
            + "way in, which is Return there, nor the door to its cell's page",
            [Letters.listed("session", [key("answer:0"), key("deal"), cell, key("go"),
                key("notNow")]),
                Letters.listed("meeting", [{ name: "Join" }, { name: "Open in Calendar" }]),
                Letters.listed("machine", [{ name: "Save Power", into: "" }])],
            [[key("answer:0"), key("deal"), key("notNow")], [{ name: "Open in Calendar" }],
                [{ name: "Save Power", into: "" }]]);
        const long = "It counts in both totals, which doubles March's spend in the summary "
            + "until the split is mended.";
        check(failures, "what follows an answer is said on one line, as a row says it",
            [Letters.oneLine("it counts in that trip alone"),
                Letters.oneLine(`  ${long.replace("which", "\n which")} `),
                Letters.oneLine(""), Letters.oneLine(undefined)],
            ["it counts in that trip alone", long, "", ""]);
        const labels = { options: "Options: {part}.", chooses: "I'd choose: {part}." };
        const apart = { options: "the first trip; both trips", recommended: "the first trip" };
        const line = (words, hung) => ({ said: words, hung: hung === true,
            apart: hung !== true });
        check(failures, "an ask that serves no answers says the one its session would choose "
            + "and then the options it listed, each apart under its label; options parted "
            + "with a semicolon each take a line under the label's, hung, begun with a "
            + "capital and without the semicolon, and one alone stays on the label's, ended "
            + "as a sentence",
            [Letters.labelled(apart, labels),
                Letters.labelled({ options: " keep it; drop it? " }, labels),
                Letters.labelled({ options: "keep it" }, labels),
                Letters.labelled(null, labels), Letters.labelled({}, labels)],
            [[line("I'd choose: the first trip."), line("Options:"),
                    line("The first trip", true), line("Both trips", true)],
                [line("Options:"), line("Keep it", true), line("Drop it?", true)],
                [line("Options: keep it.")], [], []]);
        const asks = { led: "Eleven name\n\ntwo trips. ",
            labelled: Letters.labelled(apart, labels) };
        const head = Letters.headSaid(asks, {}, "");
        const bare = Letters.headSaid({ labelled: asks.labelled }, {}, "");
        check(failures, "its head says each on a line of its own under what led to it, "
            + "whose own lines are the head's to break, the choice half a line under that, "
            + "the options' label half a line under the choice and the options hung; whole, "
            + "they're a paragraph under what led to it",
            [head.led, head.hung, head.apart, Letters.ledWhole(asks), bare.led, bare.hung,
                bare.apart, Letters.ledWhole({ led: " Eleven. " })],
            ["Eleven name two trips.\nI'd choose: the first trip.\nOptions:\nThe first trip\n"
                + "Both trips", [false, false, false, true, true],
                [false, true, true, false, false],
                "Eleven name\n\ntwo trips.\n\nI'd choose: the first trip.\nOptions:\n"
                + "The first trip\nBoth trips",
                "I'd choose: the first trip.\nOptions:\nThe first trip\nBoth trips",
                [false, false, true, true], [false, true, false, false], "Eleven."]);
    }

    // The choice he may agree to at a press (Letters.goesWith): only of a want that
    // lists no answer, takes his own words and says the one it would choose.
    function agrees(failures) {
        const yes = "Yes, go with your choice: {part}.";
        const worded = { want: "question@1", choices: [], own: true };
        const asks = (answers, recommended) => Letters.goesWith({ answers,
            parts: recommended === undefined ? undefined : { recommended } }, yes);
        check(failures, "an ask that lists no answer, takes his words and says the one it "
            + "would choose is agreed to in words that say the choice as its session wrote "
            + "it, ended once",
            [asks(worded, " the first trip "), asks(worded, "Keep both."),
                asks(worded, "keep it\u2026")],
            [{ choice: "the first trip", words: "Yes, go with your choice: the first trip." },
                { choice: "Keep both.", words: "Yes, go with your choice: Keep both." },
                { choice: "keep it\u2026", words: "Yes, go with your choice: keep it\u2026" }]);
        const listing = Object.assign({}, worded,
            { choices: [{ value: "first", label: "The First Trip" }] });
        check(failures, "and no other is: one saying no choice, one that takes no words of "
            + "his, one listing answers, whose choice is a row, one serving none at all, "
            + "and none where the words that agree are gone",
            [asks(worded, " "), asks(worded), asks(Object.assign({}, worded, { own: false }),
                "the first trip"), asks(listing, "the first trip"), asks(null, "the first trip"),
                Letters.goesWith({ answers: worded, parts: { recommended: "x" } }, undefined),
                Letters.goesWith(null, yes)],
            [null, null, null, null, null, null, null]);
        // Words that agree go as his own, and no words of his reach a session this
        // machine only hears of: its record takes none, served with its choices or
        // with no answers at all (the agents daemon's wants/relayed.rs), so its
        // letter offers no press that sends words.
        const far = answers => Letters.goesWith({ answers, relayedFrom: "kestrel",
            parts: { recommended: "the first trip" } }, yes);
        check(failures, "nor is an ask of a session this machine only hears of, as the "
            + "daemon serves one",
            [far({ want: "question@1", own: false, choices: [{ value: "first" }] }), far(null)],
            [null, null]);
    }

    // How a letter's card is laid (Letters.laid), in the sizes Joel's card has: a row's
    // band 48 with 12 over one set apart, a line of what led to it 24, with 12 over and
    // under them all and one line under them saying how it stands.
    function rooms(failures) {
        const head = lines => ({ lines, more: 1, pad: 24, pitch: 24, least: 3 });
        const row = (tall, below) => ({ tall, below });
        // What it is, its answers, then Deal With It set apart, In Your Own Words and
        // Put It Off.
        const asks = answers => [row(48, false)]
            .concat(Array.from({ length: answers }, () => row(48, false)))
            .concat([row(60, true), row(48, true), row(48, true)]);
        const laid = (answers, lines, most) =>
            Letters.laid(asks(answers), head(lines), { home: 444, most });
        check(failures, "a letter whose words and rows the card holds as it opened stands "
            + "as tall as it opened, all of both on the glass",
            [laid(2, 3, 600), laid(1, 1, Infinity)],
            [{ tall: 444, lines: 3, rows: 6 }, { tall: 444, lines: 1, rows: 5 }]);
        check(failures, "one they don't fit makes the card taller by what is missing, up to "
            + "what its screen gives, before anything is cut: three answers, then four, "
            + "then four under six lines",
            [laid(3, 3, 600), laid(4, 3, 600), laid(4, 6, 600)],
            [{ tall: 468, lines: 3, rows: 7 }, { tall: 516, lines: 3, rows: 8 },
                { tall: 588, lines: 6, rows: 8 }]);
        check(failures, "where the screen's room ends first its other acts go below the "
            + "fold, the last first, the card at whole rows and its words still whole",
            [laid(4, 7, 600), laid(4, 9, 600), laid(4, 11, 600)],
            [{ tall: 564, lines: 7, rows: 7 }, { tall: 564, lines: 9, rows: 6 },
                { tall: 552, lines: 11, rows: 5 }]);
        check(failures, "only then are its words cut, to the lines its question and answers "
            + "leave them, and never under three",
            [laid(4, 14, 600), laid(4, 14, 380), laid(0, 30, 600)],
            [{ tall: 600, lines: 13, rows: 5 }, { tall: 360, lines: 3, rows: 5 },
                { tall: 600, lines: 21, rows: 1 }]);
        check(failures, "on a screen too small even for three lines over them the lines "
            + "stay and an answer scrolls, what it is never; fewer than three are whole",
            [laid(4, 14, 300), laid(4, 14, 100), laid(4, 2, 300)],
            [{ tall: 264, lines: 3, rows: 3 }, { tall: 168, lines: 3, rows: 1 },
                { tall: 288, lines: 2, rows: 4 }]);
        const piece = [row(48, false), row(48, false)];
        check(failures, "a letter none of whose rows may go below keeps them all, its words "
            + "cut first, and one with nothing over its rows takes no room for it",
            [Letters.laid(piece, head(9), { home: 96, most: 240 }),
                Letters.laid(piece, { lines: 0, more: 0, pad: 24, pitch: 24, least: 3 },
                    { home: 444, most: 600 })],
            [{ tall: 240, lines: 4, rows: 2 }, { tall: 444, lines: 0, rows: 2 }]);
    }

    function run() {
        const failures = [];
        rooms(failures);
        agrees(failures);
        ways(failures);
        kinds(failures);
        order(failures);
        answered(failures);
        stillness(failures);
        steps(failures);
        parts(failures);
        for (const failure of failures)
            console.warn(failure);
        console.log(`letters: ${failures.length} of the cases failed`);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }
}
