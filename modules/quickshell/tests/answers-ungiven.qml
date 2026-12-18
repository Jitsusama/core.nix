// What the launcher says of an answer of his that reached nobody, run in
// Qt's own JavaScript engine, the one the shell runs it in. The
// `an-answer-that-reached-nobody-is-a-row-to-read` check copies
// launcher/AnswersUngiven.js, tests/lib/Expect.js and tests/lib/Beside.js
// beside this file, with launcher/Agents.qml as agents-view.txt, and
// runs `qml -platform offscreen answers-ungiven.qml`. The records are the
// agents daemon's as ruled on 2026-12-17 (kind `answer-ungiven`, no `row`),
// made up here: which of the daemon's records are one, what a row and its
// drawer say of one whose answer is held and one whose isn't, what came of
// his clearing it and what the foot says then, and the shell's own count.
import QtQuick
import "AnswersUngiven.js" as Ungiven
import "Beside.js" as Beside
import "Expect.js" as Expect

QtObject {
    // The words as launcher/words/on.json's on:waiting:ungiven says them.
    readonly property var said: ({
            kind: "an answer that reached nobody",
            kindMay: "an answer that may not have arrived",
            side: "you answered {answer} \u00b7 it reached nobody",
            sideMay: "you answered {answer} \u00b7 it may not have arrived",
            sideWhen: "you answered {clock} \u00b7 it reached nobody",
            sideWhenMay: "you answered {clock} \u00b7 it may not have arrived",
            wordsGone: "given {clock} \u00b7 its words are held no more",
            notCleared: "the agents daemon didn't clear it, so its row stays \u00b7 press Return"
                + " to try again",
            refused: "the agents daemon refused to clear it: {why} \u00b7 its row stays",
            unasked: "the agents daemon isn't answering, so it wasn't cleared \u00b7 press"
                + " Return once it is"
        })

    // A time as these cases say one, so none reads a clock or a zone.
    function clock(at) {
        return `t${at}`;
    }

    // One as the daemon serves it: the want as last served under `ask`,
    // when he answered, why it reached nobody and when it was let go.
    function record(fields) {
        return Object.assign({
            kind: "answer-ungiven",
            key: "answer-ungiven:agents:WANTA:question@1:100",
            address: "wanta",
            ask: { kind: "want", key: "want:agents:wanta", address: "wanta",
                title: "Sign the Commits", asked: "Which way?", said: "Which way?",
                whole: "Which way?\n\nNorth is shorter.", wants: "question" },
            answeredAt: 100,
            answerRefused: "its session ended before it asked again",
            letGoAt: 200
        }, fields);
    }

    function listing() {
        const held = {
            // A want the daemon keeps says when he answered too, and is no such record.
            "want:agents:WANTA": { kind: "want", key: "want:agents:WANTA", address: "WANTA",
                unheard: true, answeredAt: 50, answerRefused: "it asked something else" },
            "row:agents:WANTA": { key: "row:agents:WANTA", row: { row: "agent:WANTA" } },
            late: record({ key: "late", letGoAt: 300 }),
            early: record({ key: "early", letGoAt: 100 }),
            twin: record({ key: "atwin", letGoAt: 300 }),
            unkeyed: record({ key: "" }),
            untimed: record({ key: "untimed", answeredAt: "then" })
        };
        Expect.same("only the daemon's records of the kind, keyed and saying when he answered,"
            + " are listed, the longest let go first and those alike by their keys",
            Ungiven.listed(held).map(one => one.key), ["early", "atwin", "late"]);
        Expect.same("a daemon holding nothing lists none",
            [Ungiven.listed(null), Ungiven.listed({})], [[], []]);
    }

    function telling() {
        const one = Ungiven.told(record({ answerLabel: " North " }));
        Expect.same("a record tells whose it was by its ask's title, what was asked on one line,"
            + " the ask whole, his answer's label, when and why",
            one, { key: "answer-ungiven:agents:WANTA:question@1:100", address: "WANTA",
                name: "Sign the Commits", asked: "Which way?",
                whole: "Which way?\n\nNorth is shorter.", label: "North", words: "",
                answered: 100, letGo: 200, why: "its session ended before it asked again",
                mayHaveGone: false });
        const bare = Ungiven.told(record({ ask: { address: "wanta", asked: "Sign the\nCommits" },
            answerWords: " go west\nthen north " }));
        Expect.same("an ask with no title is named by the address, and its words stand whole",
            [bare.name, bare.asked, bare.whole, bare.label, bare.words],
            ["WANTA", "Sign the Commits", "", "", "go west\nthen north"]);
        const titled = Ungiven.told(record({ ask: { title: "Sign the Commits",
            asked: "Sign the Commits" } }));
        Expect.same("an ask that says only its title is said once, as its name",
            [titled.name, titled.asked], ["Sign the Commits", ""]);
        // An answer that found no ask at all carries only whose it was, what kind it
        // answered and since when (the daemon's half, 2026-12-17).
        const found = Ungiven.told(record({ ask: { address: "wanta", wants: "question",
            since: "2026-12-15T12:00:00.000Z" }, answerLabel: "north" }));
        Expect.same("an answer that found no ask is named by the address and says no asked words",
            [found.name, found.asked, found.whole, found.label],
            ["WANTA", "", "", "north"]);
    }

    function rows() {
        const chose = Ungiven.told(record({ answerLabel: "North" }));
        Expect.same("a row's side says the choice he answered by its label",
            Ungiven.sideOf(chose, said, clock), "you answered North \u00b7 it reached nobody");
        const long = "take the northern road past the mill and then the second left after it";
        const worded = Ungiven.told(record({ answerWords: long }));
        Expect.same("his own words are cut at a whole word inside sixty letters, on an ellipsis",
            Ungiven.sideOf(worded, said, clock), "you answered take the northern road past the"
                + " mill and then the second\u2026 \u00b7 it reached nobody");
        Expect.same("short ones are said whole, on one line, and one long word is cut at sixty",
            [Ungiven.cut(" go west\nthen north "), Ungiven.cut("a".repeat(70))],
            ["go west then north", `${"a".repeat(60)}\u2026`]);
        const gone = Ungiven.told(record({}));
        Expect.same("where the daemon holds his answer no more, the side says when he gave it",
            Ungiven.sideOf(gone, said, clock), "you answered t100 \u00b7 it reached nobody");
        Expect.same("the drawer says his answer, when, why and when it was let go",
            Ungiven.factsOf(chose, said, clock), [
                { id: "answeredBefore", value: "North" },
                { id: "ungiven:answered", value: "t100" },
                { id: "ungiven:why", value: "its session ended before it asked again" },
                { id: "ungiven:letGo", value: "t200" }]);
        Expect.same("his own words are whole in the drawer",
            Ungiven.factsOf(worded, said, clock)[0], { id: "answeredBefore", value: long });
        Expect.same("an answer held no more says when it was given and that its words are gone,"
            + " and a fact the record doesn't say is left out",
            Ungiven.factsOf(Ungiven.told(record({ answerRefused: "", letGoAt: null })), said,
                clock), [
                { id: "answeredBefore", value: "given t100 \u00b7 its words are held no more" },
                { id: "ungiven:answered", value: "t100" }]);
    }

    // A record's mark, `answerRefusedBy`, says whether its answer may have gone
    // (ruled 2026-12-17): the row and its drawer read that word, never the why's
    // sentence, which here says the same of every one.
    function marked() {
        const why = "it was on its way, and nothing says it arrived";
        const shown = fields => {
            const one = Ungiven.told(record(Object.assign({ answerLabel: "North",
                answerRefused: why }, fields)));
            return [Ungiven.sideOf(one, said, clock), Ungiven.kindOf(one, said),
                Ungiven.factsOf(one, said, clock)[2]];
        };
        const reached = ["you answered North \u00b7 it reached nobody",
            "an answer that reached nobody", { id: "ungiven:why", value: why }];
        const may = ["you answered North \u00b7 it may not have arrived",
            "an answer that may not have arrived", { id: "ungiven:whyMay", value: why }];
        Expect.same("a record bearing no mark reached nobody, whatever its why says",
            shown({}), reached);
        Expect.same("one marked as sent may not have arrived: its side, its drawer's eyebrow"
            + " and the heading over its why say so, and none says it reached nobody",
            shown({ answerRefusedBy: "sent" }), may);
        Expect.same("one whose mark says a word this shell doesn't know, or nothing, is said"
            + " the softer way too",
            ["unsettled", "", 7].map(by => shown({ answerRefusedBy: by })), [may, may, may]);
        Expect.same("each of the daemon's five words for an answer let go reached nobody",
            ["reworded", "aged", "raised", "ended", "node"]
                .map(by => shown({ answerRefusedBy: by })),
            [reached, reached, reached, reached, reached]);
        Expect.same("where his answer is held no more, the side says when, and that it may not"
            + " have arrived",
            Ungiven.sideOf(Ungiven.told(record({ answerRefusedBy: "sent" })), said, clock),
            "you answered t100 \u00b7 it may not have arrived");
    }

    function clearing() {
        Expect.same("the daemon reading every key sent is a clear, and the foot says nothing",
            [Ungiven.came({ read: 1 }, 1), Ungiven.footOf(Ungiven.came({ read: 1 }, 1), said)],
            [{ how: "cleared", read: 1, sent: 1, why: "" }, ""]);
        Expect.same("reading fewer than were sent leaves the row, and the foot says so",
            [Ungiven.came({ read: 0 }, 1), Ungiven.came({ read: 1 }, 2), Ungiven.came({}, 1),
                Ungiven.footOf(Ungiven.came({ read: 0 }, 1), said)],
            [{ how: "fewer", read: 0, sent: 1, why: "" }, { how: "fewer", read: 1, sent: 2,
                why: "" }, { how: "fewer", read: 0, sent: 1, why: "" }, said.notCleared]);
        Expect.same("a count past the keys sent, or no count at all, clears no more than sent",
            [Ungiven.came({ read: 7 }, 1).read, Ungiven.came({ read: "all" }, 1),
                Ungiven.came({ read: -1 }, 1).how],
            [1, { how: "fewer", read: 0, sent: 1, why: "" }, "fewer"]);
        const refused = Ungiven.came({ error: { code: "not-kept",
            message: "no such answer is kept" } }, 1);
        Expect.same("a refusal is said with the daemon's why, whole, and the row stays",
            [refused, Ungiven.footOf(refused, said)],
            [{ how: "refused", read: 0, sent: 1, why: "no such answer is kept" },
                "the agents daemon refused to clear it: no such answer is kept \u00b7 its row"
                    + " stays"]);
        Expect.same("a refusal that says no why is said as not cleared",
            Ungiven.footOf(Ungiven.came({ error: { code: "x" } }, 1), said), said.notCleared);
        Expect.same("no daemon to ask is said as not answering",
            [Ungiven.came(null, 1), Ungiven.footOf(Ungiven.came(null, 1), said)],
            [{ how: "unasked", read: 0, sent: 1, why: "" }, said.unasked]);
    }

    function counts() {
        const none = Ungiven.counting();
        const first = Ungiven.shownTo(none, ["a", "b", "a"]);
        Expect.same("each key shown as a row counts once", [first.shown, first.cleared], [2, 0]);
        Expect.expect("rows made again count nothing, the count the same one",
            Ungiven.shownTo(first, ["b", "a"]) === first, "another count was made");
        const more = Ungiven.shownTo(first, ["c", "a"]);
        Expect.same("a key not shown before counts", [more.shown, first.shown], [3, 2]);
        const cleared = Ungiven.clearedBy(more, 1);
        Expect.same("what the daemon read cleared is counted, and what was shown stays",
            [cleared.shown, cleared.cleared, more.cleared], [3, 1, 0]);
        Expect.expect("a clear that read none counts nothing",
            Ungiven.clearedBy(cleared, 0) === cleared, "another count was made");
        Expect.same("one cleared and served again by a daemon that kept it isn't shown anew",
            Ungiven.shownTo(cleared, ["a"]).shown, 3);
    }

    Component.onCompleted: Expect.run(() => {
        listing();
        telling();
        rows();
        clearing();
        marked();
        counts();
        refusals();
        watched();
    })

    // A daemon from before the record refuses the watch of its kind, each time it is
    // sent: said once a hello, with the daemon's own why.
    function refusals() {
        const refused = { id: "all", error: { code: "unknown-kind",
            message: "no kind answer-ungiven here" } };
        const first = Ungiven.refusedOnce(refused, false);
        Expect.same("the watch refused is said with the daemon's message, whole",
            first, { said: true, why: "no kind answer-ungiven here" });
        Expect.same("refused again on the same connection, it is said no more",
            Ungiven.refusedOnce(refused, first.said), { said: true, why: null });
        const greeted = Ungiven.refusedOnce({ id: "hello", state: "answering" }, true);
        Expect.same("a hello, as a daemon starting says, has the next refusal said again",
            [greeted, Ungiven.refusedOnce(refused, greeted.said).why],
            [{ said: false, why: null }, "no kind answer-ungiven here"]);
        Expect.same("a refusal with no message is said by its code",
            Ungiven.refusedOnce({ id: "all", error: { code: "unknown-kind" } }, false).why,
            "unknown-kind");
        Expect.same("a watch answered, a change told and a clear refused say nothing of it",
            [{ id: "all", records: [] }, { id: "all", changed: [] },
                { id: 7, error: { code: "refused", message: "what asked isn't the launcher" } }]
                .map(answer => Ungiven.refusedOnce(answer, false)),
            [{ said: false, why: null }, { said: false, why: null },
                { said: false, why: null }]);
    }

    // Agents' view as the check copies it beside this file: no check makes it with
    // the agents daemon behind it short of the desktop's, which waits on the daemon
    // serving the record, so until then its wiring is read from its source. The kind
    // is named by a watch of its own and by no other, since a daemon that knows no
    // such kind refuses whole the watch that names it; that watch is paced, a move
    // of one tells whatever reads the list, the list is of what that watch holds,
    // and a clear is the ruled ask with the keys as given, on that connection, heard
    // by whoever asked, null where no daemon is.
    function watched() {
        const view = Beside.viewed(Qt.resolvedUrl("agents-view.txt"));
        const wired = [
            "readonly property var ungivenKind: ungivenLink.item",
            "Daemon { socket: `${Quickshell.env(\"XDG_RUNTIME_DIR\")}/daemons/agents.sock` "
                + "kind: [AnswersUngiven.KIND] watching: provider.launcherOpen "
                + '? ({ place: "agents" }) '
                + ': ({ place: "agents", every: provider.shutPace }) paced: provider.launcher '
                + "answersWhole: true onHeard: () => provider.ungivenMoves += 1 "
                + "onTold: answer => provider.ungivenTold(answer) }",
            "function ungivenTold(answer) { const refused = AnswersUngiven.refusedOnce(answer, "
                + "ungivenRefusalSaid); ungivenRefusalSaid = refused.said; "
                + "if (refused.why !== null) console.info(",
            "readonly property var answersUngiven: { void ungivenMoves; return "
                + "AnswersUngiven.listed(ungivenKind?.held ?? {}); }",
            "function clearUngiven(keys, then) { if (!ungivenKind) { then(null); return; } "
                + 'ungivenKind.ask({ ask: "answer-ungiven-read", keys: keys }, then); }'
        ];
        Expect.same("Agents watches the kind in a paced watch of its own, says that watch "
            + "refused once a hello, lists what it holds anew as one moves, and clears by the "
            + "ruled ask with the keys as given",
            wired.map(line => view.split(line).length - 1), [1, 1, 1, 1, 1]);
        Expect.same("and names the kind in that watch alone, never among the rows' kinds",
            view.split("AnswersUngiven.KIND").length - 1, 1);
    }
}
