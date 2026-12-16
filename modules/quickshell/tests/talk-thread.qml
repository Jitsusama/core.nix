// A line of Super+S's opened as its thread, run in Qt's own JavaScript engine, the one
// the shell runs it in: his words and every event of its key, a reply typed in it, the
// keys its foot offers, where Ctrl+] goes and the step pinned under it naming that
// session, and how its room is shared. The `the-talk-line-says-what-became-of-its-words`
// check copies modules/quickshell/TalkThread.js, the TalkLine.js it imports and
// tests/lib/Expect.js beside this file and runs `qml -platform offscreen talk-thread.qml`
// after talk-line.qml, which holds the line's own cases.
import QtQuick
import "Expect.js" as Expect
import "TalkLine.js" as Said
import "TalkThread.js" as Thread

QtObject {
    Component.onCompleted: {
        try {
            const when = (hour, minute, second) => new Date(2026, 10, 13, hour, minute,
                second ?? 0).getTime();
            // A line opened as its thread: his words whole, then every event of its key in
            // the order written, superseded ones too, each with who and when, and the nerdy
            // bits for the fold (8GYNJ6 [851e94b2]).
            const threadWords = { has: "{who} has it", tookUp: "{who} took it up",
                letGo: "{who} let it go", taken: "taken back", sent: "sent",
                waiting: "waiting on {who}", void: "the void", picks: "picks a line",
                opens: "opens it", back: "back to the lines", began: "{who} began from it",
                follows: "follows it", onIt: "{who} is on it now",
                onItParked: "{who} is on it now, parked", notEnded: "{who} hasn't ended",
                notEndedParked: "{who} hasn't ended, parked", gone: "{who} ended" };
            const threaded = Object.assign(Said.begun("VOID", "is the fix in?", "is the fix in?",
                when(20, 30)), { key: "2026-11-13 20:30" });
            const threadEvents = [
                { line: "2026-11-13 20:30", msg: "m1", owner: "WCJQSG",
                    who: "Your orchestrator", event: "routed", at: "20:30" },
                { line: "2026-11-13 20:29", msg: "x", who: "Elsewhere", event: "routed" },
                { line: "2026-11-13 20:30", msg: "m2", re: "m1", who: "Your orchestrator",
                    event: "taken", at: "20:31", text: "On it." },
                { line: "2026-11-13 20:30", msg: "m3", re: "m1", who: "Ridge", event: "answered",
                    at: "20:40", text: "Not yet." },
                { line: "2026-11-13 20:30", msg: "m4", re: "m1", supersedes: "m3", who: "Ridge",
                    event: "landed", at: "20:52", text: "Merged." },
                { line: "2026-11-13 20:30", msg: "m5", who: "Ridge", event: "let-go",
                    at: "20:53" }
            ];
            const thread = Thread.threadOf(threaded, threadEvents, threadWords);
            Expect.same("a thread holds his words, when he said them, and every event of its key",
                [thread.line, thread.side, thread.steps.map(step => [step.text, step.by,
                    step.side, step.answer])],
                ["is the fix in?", "20:30", [
                    ["Your orchestrator has it", "", "20:30", false],
                    ["On it.", "Your orchestrator", "20:31", true],
                    ["Not yet.", "Ridge", "20:40", true],
                    ["Merged.", "Ridge", "20:52", true],
                    ["Ridge let it go", "", "20:53", false]]]);
            Expect.same("its fold names the line's key, and each event's kind and messages",
                [thread.nerd, thread.steps[0].nerd, thread.steps[3].nerd],
                ["line 2026-11-13 20:30", "routed \u00b7 msg m1 \u00b7 to WCJQSG",
                    "landed \u00b7 msg m4 \u00b7 re m1 \u00b7 replaces m3"]);
            Expect.same("taken up with no words, it says who took it up",
                Thread.threadOf(threaded, [{ line: "2026-11-13 20:30", event: "taken",
                    who: "Ridge", at: "20:31" }], threadWords).steps[0].text,
                "Ridge took it up");
            Expect.same("a line the void hasn't written of holds only his words",
                [Thread.threadOf(Said.begun("VOID", "hi", "hi", when(21, 0)), threadEvents,
                    threadWords).steps, Thread.threadOf(Said.begun("VOID", "hi", "hi",
                    when(21, 0)), threadEvents, threadWords).nerd], [[], ""]);
            Expect.same("an earlier day's thread says which beside its time",
                Thread.threadOf(threaded, [], threadWords, { dayOf: () => "yesterday" }).side,
                "yesterday 20:30");
            // A reply typed in an open thread goes to the void as a line whose first line
            // names the thread by its key; the void writes it as `replied` on that key, which
            // the thread shows as his own words, as it does one said here until then (QCXZEB
            // [5eaea432], 8GYNJ6 [0543317b]).
            const replyKey = "2026-11-13 20:30";
            Expect.same("a reply goes as a line naming its thread first, and is known by it",
                [Thread.replying(replyKey, "and now?"),
                    Thread.threadKeyOf("reply 2026-11-13 20:30\nand now?"),
                    Thread.threadKeyOf("is the fix in?"),
                    Thread.threadKeyOf("reply to Ridge\nplease")],
                ["reply 2026-11-13 20:30\nand now?", replyKey, "", ""]);
            const replyWritten = { line: replyKey, msg: "r1", re: "m4", owner: "WCJQSG",
                who: "Ridge", event: "replied", at: "21:00", text: "and now?" };
            const repliedStep = Thread.threadOf(threaded, threadEvents.concat([replyWritten]),
                threadWords).steps[5];
            Expect.same("a reply the void wrote shows as his own words, its fold its messages",
                [repliedStep.text, repliedStep.mine, repliedStep.answer, repliedStep.by,
                    repliedStep.side, repliedStep.nerd],
                ["and now?", true, false, "", "21:00",
                    "replied \u00b7 msg r1 \u00b7 re m4 \u00b7 to WCJQSG"]);
            const replyHere = Said.begun("VOID", "and now?",
                Thread.replying(replyKey, "and now?"), when(21, 0));
            const replyServed = Said.begun("VOID", Thread.replying(replyKey, "and then?"),
                Thread.replying(replyKey, "and then?"), when(21, 5));
            const elsewhere = Said.begun("VOID", "hm",
                Thread.replying("2026-11-13 20:29", "hm"), when(21, 6));
            const pending = Thread.threadOf(threaded, threadEvents, threadWords,
                { replies: [replyHere, replyServed, elsewhere] }).steps.slice(5);
            Expect.same("replies to it not yet written show at once as his, without their key",
                pending.slice(0, 2).map(step => [step.text, step.mine, step.side]),
                [["and now?", true, "21:00"], ["and then?", true, "21:05"]]);
            // His last reply says how it stands while nothing has come of it: sent until
            // the void writes it, then whom it waits on, by name (Joel, 2026-11-21 10:27: "it
            // didn't indicate whether it was working on it").
            Expect.same("a reply not yet written stands as sent, in the voice, under it",
                pending.slice(2).map(step => [step.text, step.mine, step.answer, step.side]),
                [["sent", false, false, ""]]);
            // The void writes his reply under whom it sent it on to, the line's owner, or its
            // own route where nobody has answered, let go or not (8GYNJ6 [0543317b]), so that
            // name is whom it waits on, over whoever held the line before.
            const held = threadEvents.filter(event => event.event !== "let-go");
            const routedFirst = [{ line: replyKey, msg: "m1", owner: "WCJQSG",
                who: "Your orchestrator", event: "routed" }];
            Expect.same("a reply written waits on whom the void sent it to, by name, not address",
                [held, threadEvents, routedFirst].map(events => Thread.threadOf(threaded,
                    events.concat([replyWritten]), threadWords).steps.slice(-1)
                    .map(step => [step.text, step.mine])[0]),
                [["waiting on Ridge", false], ["waiting on Ridge", false],
                    ["waiting on Ridge", false]]);
            // In the list his reply neither holds open nor leaves waiting a line whose
            // answers he has seen, or a thanks nobody answers would read as work left for
            // good (Joel, 2026-11-13 23:39: "tons of things still waiting"); the thread
            // says whom it waits on.
            const lineKey = Said.keyOf(threaded);
            const repliedTo = held.concat([replyWritten]);
            const seenAll = { [lineKey]: Said.past(repliedTo, lineKey).answers.length };
            Expect.same("his reply leaves an answered line as it was, waiting on nobody",
                [Said.open(threaded, held, seenAll), Said.open(threaded, repliedTo, seenAll),
                    Said.past(repliedTo, lineKey).waiting], [false, false, ""]);
            Expect.same("his reply to a line nobody has answered waits on whom it went to",
                Said.past(routedFirst.concat([replyWritten]), replyKey).waiting, "Ridge");
            // A cell the void began for a line has it as one routed to does, by the name the
            // void gave it, so in the list the line stays open and waits on that cell rather
            // than on nobody; one begun after its answers, as the void writes one it learns
            // of late, leaves the line as it was, as his reply does.
            const begunFor = { line: replyKey, event: "spawned", cell: "FXLDGN",
                who: "Ridge deploy", at: "20:35" };
            const begunLast = routedFirst.concat([begunFor]);
            Expect.same("a line a cell was begun for stays open, waiting on that cell",
                [Said.open(threaded, [begunFor], {}), Said.past([begunFor], lineKey).waiting,
                    Said.open(threaded, begunLast, {}), Said.past(begunLast, lineKey).waiting,
                    Said.exchange(threaded, begunLast, threadWords).waiting],
                [true, "Ridge deploy", true, "Ridge deploy", "waiting on Ridge deploy"]);
            // The list reads the events as listedOf gives them, a finished line's beginnings
            // left out, so one landed and let go since, as this thread is, reads as it was
            // too (council 000002 over #8517).
            const listedHere = events => Thread.listedOf(events, "");
            Expect.same("a cell begun after a line's answers leaves it waiting on nobody",
                [held, threadEvents].map(events => [
                    Said.open(threaded, listedHere(events.concat([begunFor])), seenAll),
                    Said.past(listedHere(events.concat([begunFor])), lineKey).waiting,
                    listedHere(events.concat([begunFor])).includes(begunFor)]),
                [[false, "", false], [false, "", false]]);
            // Words said in taking a line up are an answer he reads and no end of it: a cell
            // begun then has the line, as one begun with nothing said has, where before
            // the wait went as the work started (council 000002 over #8517).
            const takenUp = routedFirst.concat([{ line: replyKey, msg: "m2", re: "m1",
                who: "Your orchestrator", event: "taken", text: "On it." }]);
            const begunSince = listedHere(takenUp.concat([begunFor]));
            Expect.same("a cell begun after words said in taking it up has the line",
                [Said.past(takenUp, lineKey).waiting, Said.past(begunSince, lineKey).waiting,
                    Said.exchange(threaded, begunSince, threadWords).waiting,
                    Said.exchange(threaded, begunSince, threadWords).answers,
                    Thread.finished(lineKey, begunSince), begunSince.includes(begunFor)],
                ["your orchestrator", "Ridge deploy", "waiting on Ridge deploy", ["On it."],
                    false, true]);
            // Those words read, the line rests among the kept as any taken up does, naming
            // its wait still: an answer unseen holds a line open, a holder alone only one
            // nobody has answered (Joel, 2026-11-13 23:39; council 000004 over #8517).
            Expect.same("a cell begun holds open no line whose every answer he has seen",
                [Said.open(threaded, begunSince, {}), Said.open(threaded, begunSince, seenAll),
                    Said.open(threaded, listedHere(begunLast), seenAll)], [true, false, true]);
            // A cell begun has the line past a let-go or a taking back, which end only who
            // was named, as the thread follows it, till someone is named after it, his
            // reply's owner too, or it's answered (councils 000004 and 000005 over #8517:
            // the list read the last event alone, then a rule of its own).
            const since = (event, more) => Object.assign({ line: replyKey, event,
                who: "Your orchestrator", owner: "WCJQSG" }, more ?? {});
            const done = since("answered", { text: "Done." });
            const passed = events => {
                const listed = listedHere(routedFirst.concat([begunFor]).concat(events));
                const shown = Said.exchange(threaded, listed, threadWords);
                return [Said.past(listed, lineKey).waiting, shown.stands,
                    Said.open(threaded, listed, {}), Thread.finished(lineKey, listed)];
            };
            Expect.same("a cell begun has the line past a let-go or a taking back, no further",
                [passed([since("let-go")]), passed([since("undone")]),
                    passed([since("taken", { text: "On it." }), since("let-go")]),
                    passed([since("replied")]),
                    passed([since("let-go"), since("routed", { who: "Ridge" })]),
                    passed([since("answered", { text: "Done." })])],
                [["Ridge deploy", "", true, false], ["Ridge deploy", "", true, false],
                    ["Ridge deploy", "", true, false], ["your orchestrator", "", true, false],
                    ["Ridge", "", true, false], ["", "", true, true]]);
            // An answer ends the cell's hold for good: his thanks let go since, or a later
            // routing let go or taken back, leaves the line finished, where it once went
            // back to the cell begun before its answer and waited on it for as long as
            // that session stayed (council 000006 over #8517).
            const handedOn = since("routed", { who: "Ridge", owner: "B1" });
            Expect.same("an answered line let go since never goes back to a cell begun before it",
                [passed([done, since("replied"), since("let-go")]),
                    passed([done, handedOn, since("let-go")]),
                    passed([done, handedOn, since("undone")]),
                    passed([done, since("replied")]), passed([done, handedOn])],
                [["", "your orchestrator let it go", true, true],
                    ["", "your orchestrator let it go", true, true],
                    ["", "taken back", true, true],
                    ["", "", true, false], ["Ridge", "", true, false]]);
            // His thanks on an answered line leaves it waiting on nobody though a cell begun
            // before it is still here: the reply went to whoever answered, never to the
            // cell (council 000005 over #8517). A cell written after his reply has the line,
            // the file's order being the only one there is.
            const thanked = order => Said.past(listedHere(routedFirst.concat(order)),
                lineKey).waiting;
            Expect.same("a thanks on an answered line waits on no cell begun before it",
                [thanked([done, begunFor, since("replied")]),
                    thanked([begunFor, done, since("replied")]),
                    thanked([done, since("replied"), begunFor])], ["", "", "Ridge deploy"]);
            // The void writes of a cell's end only when its owner answers on the line, so a
            // line waits on a cell begun only while its session is still here, running or
            // parked, and closes once it's gone (8GYNJ6 [ccf26d10]): the list reads the
            // events with a gone cell's beginning written as ended, which holds nothing,
            // or left out where another cell begun for the line is here, which has it.
            const begunGone = Object.assign({}, begunFor, { cell: "gone1", who: "Gone" });
            const begunAll = [begunFor, begunGone,
                Object.assign({}, begunGone, { line: "2026-11-13 20:29" }), routedFirst[0]];
            const hereOnly = address => (address === "FXLDGN" ? { title: "Ridge" } : null);
            const gone = Thread.goneSaid(begunAll, hereOnly, true);
            const asListed = Thread.listedOf(begunAll, gone);
            Expect.same("the cells begun that have gone are said once each, as text",
                [gone, Thread.goneSaid(begunAll, () => ({}), true),
                    Thread.goneSaid(null, hereOnly, true),
                    Thread.goneSaid([begunGone, begunFor], () => null, true)],
                ["[\"GONE1\"]", "[]", "[]", "[\"FXLDGN\",\"GONE1\"]"]);
            // Before the node's sessions were heard once no session is here, so every cell
            // would read as gone, on no evidence: none is said gone till then, and its line
            // waits on it as written (councils 000005 and 000006 over #8517).
            const unheard = [false, undefined].map(heard => Thread.goneSaid(begunAll,
                () => null, heard));
            Expect.same("no cell is said gone before the node's sessions were heard",
                [unheard, Said.past(Thread.listedOf(routedFirst.concat([begunGone]), unheard[0]),
                    lineKey).waiting], [["", ""], "Gone"]);
            // A beginning that names no cell points nowhere: it can be shown neither here
            // nor gone, so it's never among the gone and holds no line, which stays with
            // whoever was named, heard or not (council 000006 over #8517).
            const nowhere = [{ line: replyKey, event: "spawned", who: "Nobody" },
                { line: replyKey, event: "spawned", who: "Nobody", cell: "" }];
            const unnamed = routedFirst.concat(nowhere);
            Expect.same("a beginning that names no cell is never gone and holds no line",
                [Thread.goneSaid(unnamed, () => null, true),
                    Thread.listedOf(unnamed, "[]").map(event => event.event),
                    Said.past(Thread.listedOf(unnamed, "[]"), lineKey).waiting,
                    Said.past(Thread.listedOf(unnamed, ""), lineKey).waiting,
                    Thread.listedOf(nowhere.concat([begunGone]), "[\"GONE1\"]")
                        .map(event => [event.event, event.who])],
                ["[]", ["routed"], "your orchestrator", "your orchestrator",
                    [["ended", "Gone"]]]);
            Expect.same("a gone cell's beginning is listed as ended, or left out beside one here",
                [asListed.map(event => [event.event, event.line]), asListed[1].who,
                    begunAll[1].event,
                    Thread.listedOf(begunAll, "[]") === begunAll, Thread.listedOf(null, "[]"),
                    Thread.listedOf(begunAll, "") === begunAll,
                    Thread.listedOf(routedFirst, gone) === routedFirst],
                [[["spawned", replyKey], ["ended", "2026-11-13 20:29"], ["routed", replyKey]],
                    "Gone", "spawned", true, [], true, true]);
            // The list and the thread read one line alike, whoever is here (council 000002
            // over #8517): with a cell here beside one gone the line waits on the one here,
            // where the key goes; with its only cell gone it closes, and the thread says
            // whoever had it before as a session that hasn't ended, never as on it now.
            const hereToo = address => (address === "WCJQSG" ? "Orchestration"
                : hereOnly(address)?.title ?? null);
            const agreeing = events => {
                const listed = Thread.listedOf(events, Thread.goneSaid(events, hereOnly, true));
                return [Said.past(listed, lineKey).waiting, Thread.finished(lineKey, listed),
                    Thread.followed(lineKey, events, hereToo)?.address ?? ""];
            };
            Expect.same("the list and the thread say one line alike as its cells come and go",
                [agreeing([begunFor, begunGone]), agreeing([begunGone, begunFor]),
                    agreeing(routedFirst.concat([begunGone])),
                    agreeing(routedFirst.concat([begunGone, begunFor])),
                    agreeing([begunGone].concat(routedFirst)),
                    agreeing(routedFirst.concat([begunFor, since("let-go")])),
                    agreeing(routedFirst.concat([begunFor, since("undone")])),
                    agreeing(routedFirst.concat([begunGone, since("let-go")])),
                    agreeing(routedFirst.concat([begunFor, since("taken", { text: "On it." }),
                        since("let-go")])),
                    agreeing(routedFirst.concat([begunFor, since("replied")])),
                    agreeing(routedFirst.concat([begunFor, since("taken")])),
                    agreeing(routedFirst.concat([begunFor, done, since("replied"),
                        since("let-go")])),
                    agreeing(routedFirst.concat([begunFor, done, handedOn, since("undone")]))],
                [["Ridge deploy", false, "FXLDGN"], ["Ridge deploy", false, "FXLDGN"],
                    ["", true, "WCJQSG"], ["Ridge deploy", false, "FXLDGN"],
                    ["your orchestrator", false, "WCJQSG"],
                    ["Ridge deploy", false, "FXLDGN"], ["Ridge deploy", false, "FXLDGN"],
                    ["", true, ""], ["Ridge deploy", false, "FXLDGN"],
                    ["your orchestrator", false, "WCJQSG"],
                    ["your orchestrator", false, "WCJQSG"],
                    ["", true, "FXLDGN"], ["", true, "FXLDGN"]]);
            // Where whoever has the line isn't here the two part in whom they name, and
            // only there: the list waits on who was named, and the key still goes to the
            // cell begun before, which the pinned step says only as a session that hasn't
            // ended, since the file's last word gave the line to someone else (council
            // 000006 over #8517).
            const away = routedFirst.concat([begunFor, handedOn]);
            const goes = events => Thread.followed(lineKey, events, hereToo);
            const stepOf = going => Thread.onItOf(Thread.goingOf(
                Thread.goingSaid(going, false, false)), threadWords).map(step => step.text);
            Expect.same("a line passed to someone not here goes to its cell as one not ended",
                [Said.past(listedHere(away), lineKey).waiting, goes(away),
                    goes(routedFirst.concat([begunFor])), stepOf(goes(away)),
                    stepOf(goes(routedFirst.concat([begunFor])))],
                ["Ridge", { address: "FXLDGN", who: "Ridge", passed: true },
                    { address: "FXLDGN", who: "Ridge" }, ["Ridge hasn't ended"],
                    ["Ridge is on it now"]]);
            const goneLast = routedFirst.concat([begunGone]);
            const goneListed = Thread.listedOf(goneLast,
                Thread.goneSaid(goneLast, hereOnly, true));
            Expect.same("a line whose cell has gone says it ended, waits on nobody and closes",
                [Said.open(threaded, goneListed, {}), Said.past(goneListed, lineKey).waiting,
                    Said.exchange(threaded, goneListed, threadWords).waiting,
                    Said.exchange(threaded, goneListed, threadWords).stands,
                    Said.open(threaded, goneLast, {})],
                [false, "", "", "Gone ended", true]);
            // The void may keep what was attached under his words (TalkLine.js's said).
            const withAttached = Object.assign({}, replyWritten,
                { text: Said.said("and now?", [{ kind: "clip", sent: "a note" }]) });
            Expect.same("a reply written with what was attached still counts as written",
                Thread.threadOf(threaded, threadEvents.concat([withAttached]), threadWords,
                    { replies: [replyHere] }).steps.slice(-1)[0].text, "waiting on Ridge");
            Expect.same("a holder's name goes in as written, $ and all",
                Said.worded(threadWords, "waiting", "$& $'"), "waiting on $& $'");
            Expect.same("a reply written in a thread nobody has waits on the void",
                Thread.threadOf(threaded, [Object.assign({}, replyWritten, { who: "" })],
                    threadWords).steps.map(step => step.text),
                ["and now?", "waiting on the void"]);
            Expect.same("anything after his reply ends its standing",
                Thread.threadOf(threaded, threadEvents.concat([replyWritten, { line: replyKey,
                    msg: "r2", who: "Ridge", event: "answered", at: "21:02",
                    text: "Now." }]), threadWords).steps.slice(-1).map(step => step.text),
                ["Now."]);
            Expect.same("a reply said here shows once when the void has written it",
                Thread.threadOf(threaded, threadEvents.concat([replyWritten]), threadWords,
                    { replies: [replyHere] }).steps.filter(step => step.text === "and now?")
                    .length, 1);
            // j and k pick a line in the list: the first j the newest, then on, never past
            // either end; k with none picked picks the newest too.
            Expect.same("j and k pick lines, never past either end",
                [Thread.picking(-1, 1, 4), Thread.picking(0, 1, 4), Thread.picking(2, 5, 4),
                    Thread.picking(1, -3, 4), Thread.picking(-1, -1, 4), Thread.picking(-1, 1, 0)],
                [0, 1, 3, 0, 0, -1]);
            // Return opens the line picked, and sends what's typed where none is picked or a
            // thread is open (Joel, 2026-11-21 10:27); the niri case holds it in insert.
            // Typing lets the pick go, but in the thread it opened, where typing is its reply,
            // so - comes back to it picked.
            Expect.same("typing lets a pick go, but not in its open thread",
                [Thread.afterTyping(2, false), Thread.afterTyping(2, true),
                    Thread.afterTyping(-1, true)], [-1, 2, -1]);
            const listed = [{ since: 30 }, { since: 20 }, { since: 10 }];
            Expect.same("Return opens the line picked, and only where no thread is open",
                [Thread.opening(1, listed, null), Thread.opening(-1, listed, null),
                    Thread.opening(0, listed, listed[2]), Thread.opening(5, listed, null)],
                [20, 0, 0, 0]);
            // Back from a thread, the line left is picked again by its key, wherever the list
            // moved it while it was open (our council, 2026-11-21, round 2).
            Expect.same("- comes back to the line left, by its key, and leaves a pick alone",
                [Thread.comingBack(1, listed, 10), Thread.comingBack(1, listed, 0),
                    Thread.comingBack(1, listed, 99)], [2, 1, -1]);
            // A line said here is picked by this shell's time, and the void keeps it by its
            // own a moment after: the pick goes to that one, the same words kept, and to
            // no other (council 000004 over #8517).
            const saidHere = { since: 4100, sent: "hi" };
            const kept = [{ since: 9000, sent: "later" }, { since: 5000, sent: "hi" }];
            Expect.same("a pick on a line just said goes to the one the void keeps of it",
                [Thread.comingBack(0, kept, 4100, saidHere),
                    Thread.comingBack(0, kept, 4100, { since: 4100, sent: "other" }),
                    Thread.comingBack(0, kept, 4100), Thread.comingBack(0, kept, 0, saidHere),
                    Thread.comingBack(0, kept, 5000, saidHere)], [1, -1, -1, 0, 1]);
            // The same words said twice in that moment are two lines: the pick goes to the
            // one kept soonest after its own, never the newer (council 000005 over #8517).
            const twice = [{ since: 9000, sent: "hi" }, { since: 5000, sent: "hi" }];
            Expect.same("of two lines of the same words, the pick goes to its own",
                [Thread.comingBack(0, twice, 4100, saidHere),
                    Thread.comingBack(0, twice, 8900, { since: 8900, sent: "hi" })], [1, 0]);
            // A thread opened on a line just said stays open on the one the void keeps of
            // it, where before it closed under him (council 000005 over #8517).
            Expect.same("an open thread goes with its line to the one the void keeps of it",
                [Thread.openedOf(kept, saidHere), Thread.openedOf(kept, kept[0]),
                    Thread.openedOf(kept, null), Thread.openedOf(twice, saidHere),
                    Thread.openedOf(kept, { since: 4100, sent: "other" })],
                [kept[1], kept[0], null, twice[1], null]);
            // A line held, picked or open, is held as one text, the same for the same line,
            // so holding it again tells nothing that reads it (council 000006 over #8517).
            Expect.same("a line held is one text, the same for the same line, read back whole",
                [Thread.heldSaid(saidHere), Thread.heldSaid({ since: 4100, sent: "hi", line: 3 }),
                    Thread.heldSaid(null), Thread.heldSaid(undefined),
                    Thread.heldOf(Thread.heldSaid(saidHere)), Thread.heldOf(""),
                    Thread.heldOf(Thread.heldSaid({ since: 7 }))],
                ["[4100,\"hi\"]", "[4100,\"hi\"]", "", "", saidHere, null,
                    { since: 7, sent: "" }]);
            // The foot says how to pick a line, that Return opens it, and how to come back,
            // by the keys of the mode he's in (Joel, 2026-11-21 10:23: "I have no clue how to
            // step into a thread").
            const footed = (asked) => Thread.footKeys(Object.assign({ listed: true, opens: false,
                threadOpen: false, typing: true, takes: "" }, asked), threadWords);
            Expect.same("the foot says how to pick a line, typing and in normal",
                [footed({}), footed({ typing: false }), footed({ listed: false })],
                [[["Tab", "picks a line"]], [["j", "picks a line"]], []]);
            Expect.same("with a line picked, the foot says Return opens it",
                footed({ opens: true }), [["\u21b5", "opens it"]]);
            Expect.same("in a thread, the foot says how to come back, typing and in normal",
                [footed({ threadOpen: true, opens: true }),
                    footed({ threadOpen: true, typing: false })],
                [[["Esc -", "back to the lines"]], [["-", "back to the lines"]]]);
            Expect.same("while the void can undo it, :take follows",
                footed({ takes: "Take It Back" }),
                [["Tab", "picks a line"], [":take", "take it back"]]);

            // Ctrl+] follows a thread to the cell the void began for it, else to whoever has
            // the line now, where either is a session Go To reaches, named by its own title;
            // a cell named may have ended, and the void says nothing of that (8GYNJ6
            // [d7c2c7b0]).
            const began = (cell, who) => ({ line: "2026-11-13 20:30", event: "spawned", cell,
                who, at: "20:35" });
            const spawning = threadEvents.concat([began("t1he7s", "Tern's fix"),
                began("FXLDGN", "Ridge deploy"),
                { line: "2026-11-13 20:29", event: "spawned", cell: "OTHER1", who: "Other" }]);
            // Go To's reach as Agents answers it: the title of a session here, else nothing.
            const titles = { T1HE7S: "Tern", FXLDGN: "Ridge Deploy", WCJQSG: "Orchestration",
                OTHER1: "Other", A1: "Alpha", B1: "Beta" };
            const hereAre = addresses => address => (addresses.includes(address)
                ? titles[address] : null);
            Expect.same("it goes to the newest cell begun for the line that's still here",
                [Thread.followed("2026-11-13 20:30", spawning,
                    hereAre(["T1HE7S", "FXLDGN", "WCJQSG", "OTHER1"])),
                Thread.followed("2026-11-13 20:30", spawning, hereAre(["T1HE7S", "WCJQSG"]))],
                [{ address: "FXLDGN", who: "Ridge Deploy" },
                    { address: "T1HE7S", who: "Tern" }]);
            // A line as the void wrote one on 4 December, word for word.
            const wroteBegun = { line: "2026-12-04 16:34", event: "spawned", cell: "FXLDGN",
                who: "Ridge deploy", at: "16:15", by: "WCJQSG",
                note: "backfilled from the owner's reply" };
            Expect.same("a cell is followed as the void writes its beginning",
                Thread.followed("2026-12-04 16:34", [wroteBegun], hereAre(["FXLDGN"])),
                { address: "FXLDGN", who: "Ridge Deploy" });
            // Who has the line now, as the thread says it: the last routing, taking up or
            // reply names them, and nobody has it once it's let go or taken back.
            const onLine = (event, owner) => ({ line: "2026-11-13 20:30", event, owner,
                who: "Somebody" });
            const holding = events => [
                Thread.followed("2026-11-13 20:30", events, hereAre(["A1"])),
                Thread.followed("2026-11-13 20:30", events, hereAre(["A1", "B1"]))];
            const alpha = { address: "A1", who: "Alpha" };
            const beta = { address: "B1", who: "Beta" };
            Expect.same("with none begun still here, it goes to whoever has the line now",
                [holding([onLine("routed", "a1")]),
                    holding([onLine("routed", "A1"), onLine("routed", "B1")]),
                    holding([onLine("routed", "A1"), onLine("taken", "B1")]),
                    holding([onLine("routed", "A1"), onLine("replied", "B1")]),
                    holding([onLine("routed", "A1"), onLine("answered", "B1")]),
                    holding([onLine("routed", "A1"), onLine("let-go", "A1")]),
                    holding([onLine("routed", "A1"), onLine("undone")]),
                    holding([onLine("routed", "A1"), onLine("routed")]),
                    holding([onLine("let-go", "A1"), onLine("routed", "B1")]),
                    holding([onLine("routed", "A1"), onLine("taken", "A1"),
                        onLine("landed", "A1")]),
                    holding([onLine("routed", "A1"), onLine("answered", "A1"),
                        onLine("replied", "B1")])],
                [[alpha, alpha], [null, beta], [null, beta], [null, beta], [null, null],
                    [null, null], [null, null], [null, null], [null, beta], [null, null],
                    [null, beta]]);
            // A line taken up as the void writes one, its owner named, as each of the 196 on
            // Joel's machine is on 6 December; this one word for word, its text cut.
            const wroteTaken = { line: "2026-12-06 01:07", msg: "6bdc2d59", re: "08185cac",
                owner: "WCJQSG", who: "Your orchestrator", event: "taken", at: "01:08",
                text: "WCJQSG: taken up at 01:08 EST." };
            const ownedTaken = threadEvents.map(event => (event.event === "taken"
                ? Object.assign({}, event, { owner: "WCJQSG" }) : event));
            // Till its answer or its landing, after which the list says it waits on nobody.
            const untilOf = ending => Thread.followed("2026-11-13 20:30",
                ownedTaken.filter(event => !ending.includes(event.event)), hereAre(["WCJQSG"]));
            Expect.same("a line taken up is followed to whoever took it, until it's answered",
                [Thread.followed("2026-12-06 01:07", [wroteTaken], hereAre(["WCJQSG"])),
                    untilOf(["let-go", "answered", "landed"]), untilOf(["let-go", "landed"]),
                    untilOf(["let-go", "answered"]), untilOf([])],
                [{ address: "WCJQSG", who: "Orchestration" },
                    { address: "WCJQSG", who: "Orchestration" }, null, null, null]);
            Expect.same("a line let go since is followed only to a cell begun from it",
                [Thread.followed("2026-11-13 20:30", threadEvents, hereAre(["WCJQSG"])),
                    Thread.followed("2026-11-13 20:30", spawning, hereAre(["WCJQSG", "T1HE7S"]))],
                [null, { address: "T1HE7S", who: "Tern" }]);
            // Whichever of the newest cell still here and whoever has the line came last, so
            // it's the thread's last word of who is on it; a taking back ends only the holder.
            const lastOf = events => Thread.followed("2026-11-13 20:30", events,
                hereAre(["A1", "FXLDGN"]));
            Expect.same("it goes to whichever of a cell begun and whoever has it came last",
                [lastOf([onLine("routed", "A1"), began("FXLDGN", "Ridge deploy"),
                    onLine("taken", "A1")]),
                    lastOf([onLine("routed", "A1"), began("FXLDGN", "Ridge deploy")]),
                    lastOf([began("FXLDGN", "Ridge deploy"), onLine("routed", "B1")]),
                    lastOf([began("FXLDGN", "Ridge deploy"), onLine("routed", "A1"),
                        onLine("undone")]),
                    lastOf([onLine("routed", "A1"), began("FXLDGN", "Ridge deploy"),
                        onLine("let-go", "A1")]),
                    lastOf([began("FXLDGN", "Ridge deploy"), onLine("routed", "A1"),
                        began("GONE1", "Gone")])],
                [alpha, { address: "FXLDGN", who: "Ridge Deploy" },
                    { address: "FXLDGN", who: "Ridge Deploy", passed: true },
                    { address: "FXLDGN", who: "Ridge Deploy" },
                    { address: "FXLDGN", who: "Ridge Deploy" }, alpha]);
            Expect.same("and where Go To can't go, or there's no line, it goes nowhere",
                [Thread.followed("2026-11-13 20:30", spawning, hereAre(["OTHER1"])),
                    Thread.followed("2026-11-13 20:30", [onLine("routed", "A1")], () => ""),
                    Thread.followed("", spawning.concat([{ line: "", event: "routed",
                        owner: "WCJQSG", who: "Your orchestrator" }]), hereAre(["WCJQSG"])),
                    Thread.followed("2026-11-13 20:30", null, hereAre(["WCJQSG"])),
                    Thread.followed("2026-11-13 20:30", [began("", "Nobody"),
                        { line: "2026-11-13 20:30", event: "spawned", who: "Nobody" }],
                        () => "Anyone")],
                [null, null, null, null, null]);
            // Each asking walks every session, so it's asked once an address, a cell begun
            // and gone then routed to as often, and with no thread nothing is read at all
            // (0AC8C136 [804bd9fc]).
            const askedOf = [];
            const counting = address => {
                askedOf.push(address);
                return address === "WCJQSG" ? "Orchestration" : null;
            };
            const rerouted = [began("GONE1", "Gone")]
                .concat([0, 1, 2].map(() => onLine("routed", "gone1")),
                    [began("T1HE7S", "Tern's fix"), began("t1he7s", "Tern's fix")]);
            Thread.followed("2026-11-13 20:30", rerouted, counting);
            const unread = { filter: () => { throw new Error("the events were read"); } };
            Expect.same("each address is asked once, and with no thread none is, nor any event",
                [askedOf, Thread.followed("", unread, counting), askedOf.length],
                [["GONE1", "T1HE7S"], null, 2]);
            // Its fold names the cell by its address, in capitals, and who began it, where
            // the void wrote either (council 000001 over #8470).
            Expect.same("a cell begun from the line is said in the thread, its address folded",
                Thread.threadOf(threaded, [began("fxldgn", "Ridge deploy"),
                    Object.assign({}, wroteBegun, { line: "2026-11-13 20:30" })], threadWords)
                    .steps.map(step => [step.text, step.side, step.answer, step.nerd]),
                [["Ridge deploy began from it", "20:35", false, "spawned \u00b7 at FXLDGN"],
                    ["Ridge deploy began from it", "16:15", false,
                        "spawned \u00b7 at FXLDGN \u00b7 by WCJQSG"]]);
            // Go To's reach as Agents answers it, over a stand-in holding the void and two
            // sessions, one with no title.
            const heldHere = { VOID: { title: "Void Quest" },
                LISTEN: { title: "Listening Quest" }, BARE: { title: "" },
                BLANK: { title: " \t" } };
            const agents = { isVoid: address => address === "VOID",
                heldAt: address => heldHere[address] ?? null };
            Expect.same("Go To reaches a session still here by its title, never the void",
                [Thread.reachedBy(null, "LISTEN"), Thread.reachedBy(agents, "VOID"),
                    Thread.reachedBy(agents, "GONE"), Thread.reachedBy(agents, "BARE"),
                    Thread.reachedBy(agents, "BLANK"), Thread.reachedBy(agents, "LISTEN")],
                [null, null, null, "BARE", "BLANK", "Listening Quest"]);
            // A title is the session's own to write, so one past 80 letters gives way at its
            // end, and the pinned step naming it never stands taller than a few lines.
            const titled = title => Thread.reachedBy({ isVoid: () => false,
                heldAt: () => ({ title }) }, "LONG");
            const rockets = "\ud83d\ude80\ud83d\ude80\ud83d\ude80";
            Expect.same("a title past 80 letters gives way at its end, no letter cut in half",
                [titled("a".repeat(80)), titled("a".repeat(81)),
                    titled(`${"a".repeat(76)} ${rockets}`), titled(`${"a".repeat(77)} ${rockets}`)],
                ["a".repeat(80), `${"a".repeat(79)}\u2026`,
                    `${"a".repeat(76)} \ud83d\ude80\u2026`, `${"a".repeat(77)}\u2026`]);
            // Nowhere is null itself, as the view asks it, never undefined, each way out.
            Expect.same("a thread that goes nowhere gives null",
                [Thread.followed("2026-11-13 20:30", [], hereAre([])),
                    Thread.followed("", spawning, hereAre(["T1HE7S"])),
                    Thread.followed("2026-11-13 20:30", [onLine("routed", "A1")], () => ""),
                    Thread.followed("2026-11-13 20:30", spawning, hereAre([])),
                    Thread.followed("2026-11-13 20:30",
                        [Object.assign(onLine("routed", ""), { cell: "A1" })], hereAre(["A1"]))]
                    .map(String),
                ["null", "null", "null", "null", "null"]);
            // The thread's last step names where Ctrl+] goes by the session's own title, and
            // that it's parked, the address under the fold; none where it goes nowhere.
            const listening = { address: "LISTEN", who: "Listening Quest" };
            const onItSteps = (follows, parked, finished) => Thread.drawnOf(Thread.threadOf(
                threaded, [began("listen", "Tern's fix")], threadWords),
                Thread.goingOf(Thread.goingSaid(follows, parked, finished)), threadWords)
                .steps.map(step => [step.text, step.nerd, step.follows === true]);
            Expect.same("the thread's last step says who Ctrl+] goes to, and if parked",
                [onItSteps(listening, false), onItSteps(listening, true), onItSteps(null, true),
                    Thread.drawnOf(null, listening, threadWords)],
                [[["Tern's fix began from it", "spawned \u00b7 at LISTEN", false],
                    ["Listening Quest is on it now", "at LISTEN", true]],
                    [["Tern's fix began from it", "spawned \u00b7 at LISTEN", false],
                        ["Listening Quest is on it now, parked", "at LISTEN", true]],
                    [["Tern's fix began from it", "spawned \u00b7 at LISTEN", false]], null]);
            // A line answered or landed since is finished, and nobody is on it: a cell begun
            // from it that's still here is followed all the same, said as what it is, a
            // session that hasn't ended, never as work under way (council 000001 over #8470).
            // A cell's beginning is a pointer, never the line's state: the void may write
            // one after the line's last word, as its four backfilled on 4 December were
            // (8GYNJ6 [ccf26d10]), so the last word is read without them.
            const finishedOf = events => Thread.finished("2026-11-13 20:30", events);
            const delta = began("FXLDGN", "Ridge deploy");
            Expect.same("a line is finished once its last word is an answer or a landing",
                [finishedOf([delta, onLine("answered", "A1")]),
                    finishedOf([onLine("routed", "A1"), delta, onLine("landed", "A1")]),
                    finishedOf([delta, onLine("answered", "A1"), onLine("replied", "A1")]),
                    finishedOf([onLine("answered", "A1"), delta]),
                    finishedOf([onLine("routed", "A1"), delta]),
                    finishedOf([delta, onLine("let-go", "A1")]), finishedOf([delta]),
                    finishedOf([Object.assign(onLine("answered", "A1"),
                        { line: "2026-11-13 20:29" })]), finishedOf(null),
                    Thread.finished("", [Object.assign(onLine("answered", "A1"), { line: "" })])],
                [true, true, false, true, false, false, false, false, false, false]);
            // A letting go or a taking back after its answer leaves it finished, as this
            // thread's landing let go is, and so does its only cell's going, as the list
            // reads that (listedOf); a routing since has it again (council 000002 over
            // #8517).
            Expect.same("an answer let go or taken back since is finished still",
                [finishedOf(threadEvents.concat([delta])),
                    finishedOf([onLine("answered", "A1"), onLine("undone", "A1"), delta]),
                    finishedOf([onLine("routed", "A1"), onLine("ended", "")]),
                    finishedOf([onLine("ended", ""), onLine("routed", "A1")]),
                    finishedOf([onLine("landed", "A1"), onLine("let-go", "A1"),
                        onLine("routed", "B1")])],
                [true, true, true, false, false]);
            Expect.same("a finished line's cell is said as not ended, never as on it now",
                [onItSteps(listening, false, true)[1], onItSteps(listening, true, true)[1],
                    onItSteps(listening, false, false)[1]],
                [["Listening Quest hasn't ended", "at LISTEN", true],
                    ["Listening Quest hasn't ended, parked", "at LISTEN", true],
                    ["Listening Quest is on it now", "at LISTEN", true]]);
            // What's scrolled and what's pinned, and how the room is shared between them, a
            // line and a gap of 1 apart: the pin whole, the scrolled steps the rest in whole
            // lines, at least one, scrolling to their end.
            const onItThread = Thread.drawnOf(Thread.threadOf(threaded,
                [began("listen", "Tern's fix")], threadWords), listening, threadWords);
            const splitSaid = split => [split.scrolled.map(step => step.text),
                split.pinned.map(step => step.text)];
            Expect.same("a thread's on-it step is pinned apart, his words first above",
                [splitSaid(Thread.splitOf(onItThread)), splitSaid(Thread.splitOf(null)),
                    splitSaid(Thread.splitOf(Thread.drawnOf(Thread.threadOf(threaded, [],
                        threadWords), null, threadWords)))],
                [[["is the fix in?", "Tern's fix began from it"],
                    ["Listening Quest is on it now"]], [[], []], [["is the fix in?"], []]]);
            const roomed = (whole, room, lines, nerdy) => Thread.roomsOf({ whole, room,
                pitch: 1, gap: 1, lines, nerdy });
            Expect.same("the pin takes its lines whole, and the scrolled steps the rest",
                [roomed(5, Infinity, 1, false), roomed(30, 10, 1, false), roomed(30, 10, 1, true),
                    roomed(30, 10, 2, false), roomed(30, 10, 0, false), roomed(30, 2.5, 1, false),
                    roomed(5, 10, 0, false)],
                [[2, 5, 0], [2, 8, 22], [3, 7, 23], [3, 7, 23], [0, 10, 20], [2, 1, 29], [0, 5, 0]]
                    .map(([pinned, scrolled, furthest]) => ({ pinned, scrolled, furthest })));
            // At a line of 20 and a gap of 6, as a screen's are unlike: the gap once, a line
            // for each of the pin's and its fold, and the scrolled steps cut to whole lines.
            const drawnRoomed = (room, lines, nerdy) => Thread.roomsOf({ whole: 600, room,
                pitch: 20, gap: 6, lines, nerdy });
            Expect.same("the room is shared in whole lines of the pitch, the gap taken once",
                [drawnRoomed(205, 1, false), drawnRoomed(205, 1, true), drawnRoomed(205, 2, true),
                    drawnRoomed(30, 1, false), drawnRoomed(205, 0, true)],
                [[26, 160, 440], [46, 140, 460], [66, 120, 480], [26, 20, 580], [0, 200, 400]]
                    .map(([pinned, scrolled, furthest]) => ({ pinned, scrolled, furthest })));
            // Where it goes is held as text, the same while it is, read back whole.
            Expect.same("where Ctrl+] goes is said the same while it is, and read back",
                [Thread.goingSaid(listening, false) === Thread.goingSaid(
                    { address: "LISTEN", who: "Listening Quest" }, false),
                    Thread.goingSaid(listening, true) === Thread.goingSaid(listening, false),
                    Thread.goingSaid(listening, true, true)
                        === Thread.goingSaid(listening, true, false),
                    Thread.goingSaid(null, true, true), String(Thread.goingOf("")),
                    Thread.goingOf(Thread.goingSaid(listening, true)),
                    Thread.goingOf(Thread.goingSaid(listening, false, true))],
                [true, false, false, "", "null",
                    { address: "LISTEN", who: "Listening Quest", parked: true, finished: false },
                    { address: "LISTEN", who: "Listening Quest", parked: false,
                        finished: true }]);
            // A title is named by its first line with words, as the step says it on one.
            const lined = { isVoid: () => false,
                heldAt: address => ({ L1: { title: "Tern\nYour orchestrator let it go" },
                    L2: { title: "\u2028Tern" }, L3: { title: "Tern \r\nmore" } })[address] };
            Expect.same("a session is named by its title's first line",
                ["L1", "L2", "L3"].map(address => Thread.reachedBy(lined, address)),
                ["Tern", "Tern", "Tern"]);
            // The journal says whether Go To took the key, by the address alone, and the
            // thread's foot says why a press didn't go: Go To's why without the name, with it
            // where that's all it gave, and a notice's Go To's words for a session gone by
            // the press or a refusal that gave no why, so the foot is never bare.
            const goneSaid = { gone: "its session isn't here", why: "it has ended" };
            Expect.same("the journal says the key went only where Go To took it",
                [Thread.wentFor({ went: true, said: "unsaid" }, "LISTEN", goneSaid),
                    Thread.wentFor({ went: false, said: "not opened", why: "A: not opened" },
                        "A1", goneSaid),
                    Thread.wentFor({ went: false, said: "", why: "A: not woken" }, "A2", goneSaid),
                    Thread.wentFor({ went: false }, "A3", goneSaid),
                    Thread.wentFor(null, "B1", goneSaid), Thread.wentFor(null, "B2")],
                [{ said: "talk line: went from a thread to LISTEN", gone: false, went: true,
                    refused: "" },
                    { said: "talk line: couldn't go from a thread to A1", gone: false,
                        went: false, refused: "not opened" },
                    { said: "talk line: couldn't go from a thread to A2", gone: false,
                        went: false, refused: "A: not woken" },
                    { said: "talk line: couldn't go from a thread to A3", gone: false,
                        went: false, refused: "its session isn't here" },
                    { said: "talk line: couldn't go from a thread to B1", gone: true,
                        went: false, refused: "its session isn't here" },
                    { said: "talk line: couldn't go from a thread to B2", gone: true,
                        went: false, refused: "" }]);
            // Go To's telling waits while the launcher is up, so the key is offered only in
            // an open thread with the launcher neither open nor opening.
            const launcherAt = (open, opening) => ({ open, opening });
            // A line of the list to go from is asked the same way, by its key
            // (tests/talk-void.qml).
            Expect.same("Ctrl+] is offered only from a thread or a line, with the launcher down",
                [Thread.followable(null, launcherAt(false, false)),
                    Thread.followable({ key: "k" }, launcherAt(true, false)),
                    Thread.followable({ key: "k" }, launcherAt(false, true)),
                    Thread.followable({ key: "k" }, launcherAt(false, false))],
                [false, false, false, true]);
            // Its word is the key's own, as every key's is: the thread above says who began
            // from the line or has it, and a name beside the other keys outgrows the foot.
            // Over the lines it's offered too, after how to open the one picked, since the
            // line itself names the cell it goes to.
            Expect.same("where Ctrl+] goes somewhere, the foot says it follows",
                [footed({ threadOpen: true, typing: false, follows: true }),
                    footed({ threadOpen: true, follows: true }),
                    footed({ threadOpen: true, follows: false }),
                    footed({ threadOpen: false, opens: true, follows: true })],
                [[["-", "back to the lines"], ["Ctrl+]", "follows it"]],
                    [["Esc -", "back to the lines"], ["Esc Ctrl+]", "follows it"]],
                    [["Esc -", "back to the lines"]],
                    [["\u21b5", "opens it"], ["Esc Ctrl+]", "follows it"]]]);
            // The widest foot, all three, in order, typing and in normal.
            const widest = typing => footed({ threadOpen: true, typing, follows: true,
                takes: "Take It Back" });
            Expect.same("in a thread with :take, the foot says all three in order",
                [widest(true), widest(false)],
                [[["Esc -", "back to the lines"], ["Esc Ctrl+]", "follows it"],
                    [":take", "take it back"]],
                    [["-", "back to the lines"], ["Ctrl+]", "follows it"],
                        [":take", "take it back"]]]);
            // A foot short of room gives way by whole hints from its end, measured as KeyHints
            // measures them, here a letter a unit and a mark of 1 between key and word.
            const lettered = (key, word) => key.length + 1 + word.length;
            const fitIn = room => Thread.fittedKeys(widest(true), room, lettered, 2).length;
            Expect.same("the foot keeps as many whole hints as fit, from its start",
                [fitIn(1000), fitIn(23 + 2 + 21 + 2 + 18), fitIn(23 + 2 + 21 + 2 + 17),
                    fitIn(23 + 2 + 21), fitIn(23), fitIn(22), fitIn(0)],
                [3, 3, 2, 2, 1, 0, 0]);
            Qt.exit(0);
        } catch (error) {
            Expect.fail(error.message);
        }
    }
}
