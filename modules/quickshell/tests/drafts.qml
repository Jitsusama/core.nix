// What Joel's words in a talk's field become as he types, sends and is
// delivered to, and as the shell starts again, run in Qt's own JavaScript
// engine, the one the shell runs it in. The
// `a-talks-words-outlive-the-shell` check copies
// modules/quickshell/launcher/Drafts.js and tests/lib/Expect.js beside this
// file and runs it offscreen.
import QtQuick
import "Expect.js" as Expect
import "launcher/Drafts.js" as Drafts

QtObject {
    // A case that doesn't hold throws, and ends the test as a failure.
    Component.onCompleted: {
        try {
            cases();
            far();
            Qt.exit(0);
        } catch (error) {
            Expect.fail(error.message ?? String(error));
        }
    }

    readonly property real day: 24 * 60 * 60 * 1000
    readonly property real now: 1e12

    // Words kept for a session this machine only hears of (HeardOf.js): a talk's the
    // node refused are his draft again or wait under what he typed since, nothing ages
    // them out, and only his own key lets them go (DM2UB0's ruling, 2026-12-18).
    function far() {
        const none = Drafts.empty();
        const lives = key => (key === "SKIFF" ? "kestrel" : "");
        const sent = Drafts.sent(none, "SKIFF", "mind the reef ", now);
        const back = Drafts.refused(sent, "SKIFF", "mind the reef", now);
        Expect.same("a talk's words its node refused are what's being typed again, whole, "
            + "their caret at their end, and wait on no talk",
            [Drafts.kept(back, "SKIFF", now), back.sending],
            [{ text: "mind the reef", caret: 13 }, {}]);
        const typedOn = Drafts.typed(sent, "SKIFF", { text: "and the tide", caret: 3 }, now);
        const under = Drafts.refused(typedOn, "SKIFF", "mind the reef", now);
        Expect.same("where he has typed on they stay not delivered under what he typed, "
            + "which is never written over",
            [Drafts.kept(under, "SKIFF", now), under.sending.SKIFF.map(one => one.text)],
            [{ text: "and the tide", caret: 3 }, ["mind the reef"]]);
        Expect.same("words kept nowhere before are kept all the same: his draft, or under "
            + "what he typed",
            [Drafts.held(Drafts.refused(none, "SKIFF", "hold fast", now), "SKIFF"),
                Drafts.held(Drafts.refused(Drafts.typed(none, "SKIFF",
                    { text: "and", caret: 3 }, now), "SKIFF", "hold fast", now), "SKIFF")],
            [["hold fast"], ["and", "hold fast"]]);
        // Disk's talk row and Ask's keep no draft of their own: what they send is
        // written as sent to its session at their Return, so a refusal holds it.
        const beside = Drafts.saidBeside(typedOn, "SKIFF", " clear the hold ", now);
        Expect.same("words sent from a row that is no field of its session's wait to be "
            + "delivered as a field's do, and leave what is being typed to it",
            [Drafts.kept(beside, "SKIFF", now), beside.sending.SKIFF.map(one => one.text),
                Drafts.settled(beside, { SKIFF: [{ words: "clear the hold",
                    stage: "delivered" }] }).sending.SKIFF.map(one => one.text)],
            [{ text: "and the tide", caret: 3 }, ["mind the reef", "clear the hold"],
                ["mind the reef"]]);
        const twice = Drafts.sent(under, "SKIFF", "a third", now);
        Expect.same("the words kept for an address are each piece whole: what's typed, "
            + "then those not delivered, newest first",
            [Drafts.held(Drafts.typed(twice, "SKIFF", { text: "typing", caret: 0 }, now),
                "SKIFF"), Drafts.held(none, "SKIFF")],
            [["typing", "a third", "mind the reef"], []]);

        const marked = Drafts.livesFar(back, lives);
        Expect.same("an address words are kept for that reads far is named with its "
            + "machine, and no other",
            [marked.far, Drafts.livesFar(Drafts.sent(none, "DORY", "ahoy", now), lives).far,
                Drafts.livesFar(none, lives).far],
            [{ SKIFF: "kestrel" }, {}, {}]);
        Expect.expect("rows that change nothing change no state, so nothing is written",
            Drafts.livesFar(marked, lives) === marked, "it was made anew");
        const near = Drafts.livesFar(marked, () => "");
        Expect.expect("it stays named though its session reads near again, or has no row",
            near === marked, JSON.stringify(near.far));
        Expect.same("and is named for the machine it lives on now",
            Drafts.livesFar(marked, () => "osprey").far, { SKIFF: "osprey" });
        const month = now + 30 * day;
        Expect.same("nothing ages them out: a month on they open as typed, a shell started "
            + "again reads them, and none is named as aged",
            [Drafts.kept(marked, "SKIFF", month),
                Drafts.kept(Drafts.read(JSON.stringify(marked), month), "SKIFF", month),
                Drafts.read(JSON.stringify(Drafts.livesFar(under, lives)), month)
                    .sending.SKIFF.map(one => one.text),
                Drafts.agedOut(JSON.stringify(marked), month)],
            [{ text: "mind the reef", caret: 13 }, { text: "mind the reef", caret: 13 },
                ["mind the reef"], []]);
        Expect.same("words for any other address still go at a week",
            Drafts.read(JSON.stringify(Drafts.sent(marked, "DORY", "ahoy", now)), month)
                .sending, {});

        // A shell started between the refusal and its judging holds no judgement: the
        // laying back is lost, never the words, which were written at their Return.
        const started = Drafts.read(JSON.stringify(sent), now + day);
        Expect.same("a shell started between a refusal and its judging still holds the "
            + "words, not delivered, and names them far once its rows are heard",
            [Drafts.held(started, "SKIFF"), started.far,
                Drafts.kept(Drafts.livesFar(started, lives), "SKIFF", month)],
            [["mind the reef"], {}, { text: "mind the reef", caret: 13 }]);

        // They leave by being sent, or by his own key, and the name with them.
        const gone = Drafts.letGo(Drafts.livesFar(twice, lives), "SKIFF");
        Expect.same("his own key lets go every piece kept for it, and its name as far",
            [Drafts.held(gone, "SKIFF"), gone.far, gone.drafts, gone.sending],
            [[], {}, {}, {}]);
        const resent = Drafts.sent(marked, "SKIFF", "mind the reef", now);
        const delivered = Drafts.settled(resent,
            { SKIFF: [{ words: "mind the reef", stage: "delivered" }] });
        Expect.same("sent by his Return once it can be typed to, and delivered, they are "
            + "kept no more and their address is named far no longer",
            [Drafts.held(delivered, "SKIFF"), Drafts.livesFar(delivered, () => "").far,
                Drafts.read(JSON.stringify(delivered), now).far], [[], {}, {}]);
        Expect.same("another address's words are left as they were",
            Drafts.held(Drafts.letGo(Drafts.sent(marked, "DORY", "ahoy", now), "SKIFF"),
                "DORY"), ["ahoy"]);
    }

    function cases() {
        const none = Drafts.empty();
        Expect.same("an address never typed to opens empty",
            Drafts.kept(none, "8GYNJ6", now), { text: "", caret: 0 });

        const typing = Drafts.typed(none, "8GYNJ6", { text: "what's on screen", caret: 7 },
            now);
        Expect.same("what's being typed opens again with its caret",
            Drafts.kept(typing, "8GYNJ6", now + 1000), { text: "what's on screen", caret: 7 });
        Expect.same("another address's field is its own",
            Drafts.kept(typing, "P9R1KI", now), { text: "", caret: 0 });
        Expect.same("a field emptied keeps nothing",
            Drafts.kept(Drafts.typed(typing, "8GYNJ6", { text: "", caret: 0 }, now), "8GYNJ6",
                now),
            { text: "", caret: 0 });
        Expect.same("a draft a week old isn't given back",
            Drafts.kept(typing, "8GYNJ6", now + 7 * day), { text: "", caret: 0 });

        // Return never clears his words: until his talk says they were
        // delivered, a shell started again gives them back.
        const sending = Drafts.sent(typing, "8GYNJ6", "what's on screen ", now);
        Expect.same("words sent and not yet delivered open again",
            Drafts.kept(sending, "8GYNJ6", now), { text: "what's on screen", caret: 16 });
        Expect.same("what he types after sending opens rather than what he sent",
            Drafts.kept(Drafts.typed(sending, "8GYNJ6", { text: "and", caret: 3 }, now),
                "8GYNJ6", now),
            { text: "and", caret: 3 });

        const delivered = { "8GYNJ6": [{ words: "what's on screen", stage: "delivered" }] };
        Expect.same("words delivered go",
            Drafts.kept(Drafts.settled(sending, delivered), "8GYNJ6", now),
            { text: "", caret: 0 });
        Expect.same("words replied to go, a step past delivered",
            Drafts.settled(sending, { "8GYNJ6": [{ words: "what's on screen", stage: "replied" }] })
                .sending, {});
        Expect.same("words that failed to go are kept",
            Drafts.settled(sending, { "8GYNJ6": [{ words: "what's on screen", stage: "failed" }] })
                .sending["8GYNJ6"].length, 1);
        Expect.same("another talk's words leave these kept",
            Drafts.settled(sending, { "8GYNJ6": [{ words: "earlier", stage: "delivered" }] })
                .sending["8GYNJ6"].length, 1);
        Expect.expect("nothing settled is the same state, so nothing is written",
            Drafts.settled(sending, {}) === sending, "a new state for nothing settled");

        // Words that went nowhere are laid back as typed, caret and all, and wait
        // on no talk: left waiting, they stood as sent for a week, since no talk
        // would ever say they were delivered.
        const typedAs = { text: "what's on screen ", caret: 4 };
        const laid = Drafts.gaveBack(sending, "8GYNJ6", typedAs, now);
        Expect.same("words laid back open as they were typed, their caret where it was",
            [Drafts.kept(laid, "8GYNJ6", now), laid.sending],
            [{ text: "what's on screen ", caret: 4 }, {}]);
        const twice = Drafts.sent(Drafts.sent(none, "8GYNJ6", "first", now), "8GYNJ6",
            "second", now);
        Expect.same("only the words laid back stop waiting, those sent before them wait on",
            Drafts.gaveBack(twice, "8GYNJ6", { text: "second", caret: 6 }, now)
                .sending["8GYNJ6"].map(one => one.text), ["first"]);
        Expect.same("words laid back that were never waiting are kept as typed all the same",
            Drafts.kept(Drafts.gaveBack(none, "P9R1KI", { text: "hold", caret: 2 }, now),
                "P9R1KI", now), { text: "hold", caret: 2 });
        Expect.same("they outlive a shell starting again",
            Drafts.kept(Drafts.read(JSON.stringify(laid), now + day), "8GYNJ6", now + day),
            { text: "what's on screen ", caret: 4 });

        // As written and read again by a shell starting.
        const back = Drafts.read(
            JSON.stringify(Drafts.typed(sending, "8GYNJ6", { text: "and", caret: 3 }, now)),
            now + day);
        Expect.same("a shell starting again reads the draft",
            Drafts.kept(back, "8GYNJ6", now + day), { text: "and", caret: 3 });
        Expect.same("and the words still being delivered",
            back.sending["8GYNJ6"].map(one => one.text), ["what's on screen"]);
        Expect.same("a week-old file gives nothing back",
            Drafts.read(JSON.stringify(sending), now + 8 * day), Drafts.empty());
        Expect.same("a file not written here gives nothing back",
            Drafts.read("not json", now), Drafts.empty());
        Expect.same("nor does none at all", Drafts.read("", now), Drafts.empty());
        // What read leaves out for its age is named, so words kept there that went with
        // it are said (Drafts.qml), never dropped in silence.
        const aging = JSON.stringify({ drafts: {
            old: { text: "a", caret: 0, at: now - 7 * day },
            older: { text: "b", caret: 0, at: now - 9 * day },
            fresh: { text: "c", caret: 0, at: now - 7 * day + 1 },
            undated: { text: "d", caret: 0 },
            wordless: { caret: 0, at: now - 9 * day } }, sending: {} });
        Expect.same("the drafts a week old or older are named, which read leaves out",
            [Drafts.agedOut(aging, now), Object.keys(Drafts.read(aging, now).drafts),
                Drafts.agedOut("not json", now), Drafts.agedOut("", now)],
            [["old", "older", "undated"], ["fresh"], [], []]);
    }
}
