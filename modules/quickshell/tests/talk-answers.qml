// Talk to It on a session that asks Joel something, run in Qt's own JavaScript engine, the one
// the shell runs it in: what it asks shown whole as the talk's first exchange, with what it
// takes; his words answering it, a choice by its label or value or his own words where it
// takes them, and nothing where it takes neither; and his answer sent, then answered or
// working, or not delivered and why; and the id his answer names its talk by, minted and
// known at the edges of the agents daemon's rule. The `a-talk-answers-what-its-session-asks`
// check copies launcher/AnswerIds.js and launcher/TalkAnswers.js, with the files they read,
// and tests/lib/Expect.js beside this file and runs `qml -platform offscreen
// talk-answers.qml`. Long because every case is built on the one want, its answers and the
// answers given to it that the cases before it made, so each reads against what it follows.
// Last, his own words refused for naming a want replaced, which one Return on their entry
// sends on as a plain line and never twice (launcher/TalkSentOn.js).
import QtQuick
import "Expect.js" as Expect
import "launcher/AnswerIds.js" as AnswerIds
import "launcher/ForYouAsks.js" as Asks
import "launcher/TalkAnswers.js" as Answers
import "launcher/TalkReceipts.js" as Receipts
import "launcher/TalkSentOn.js" as SentOn

QtObject {
    Component.onCompleted: {
        try {
            // The words as launcher/words/agents.json's verb:agent:talk says them, with the
            // stages Orchestrators' talks say.
            const words = { asks: "{name} asks you", choices: "{choices}, or your own words",
                only: "{choices}", ownOnly: "your own words", sent: "sent",
                unsent: "not delivered", answered: "answered",
                working: "working on it", unheard: "not known whether it arrived",
                answeredTo: "{words} \u00b7 to: {asked}",
                alsoAsks: "{name} also asks, each on its row in For You",
                alsoMore: "and {more} more" };
            // As the agents daemon serves a want (modules/agents/src/wants.rs), for the
            // session Joel was asked by from the realm's map on 24 November.
            const asked = "2. The signing pause: yes, no or partly? The commits stay unsigned "
                + "until you say, and partly keeps the old ones as they are.";
            // Its id is its kind and when it began, as wants.rs names it.
            const since = new Date(2026, 10, 24, 13, 9).toISOString();
            const want = { title: "Sign the Commits", asked, said: asked, since,
                answers: { want: `question@${since}`, own: true, choices: [
                    { value: "yes", label: "Yes", recommended: true },
                    { value: "no", label: "No" },
                    { value: "partly", label: "Partly" }] } };
            const dayOf = () => "";
            // As Agents.qml's answersOf hands it over: the want, and whether it's asking.
            const asks = (shown, asking) => ({ want: shown, asking });

            // Joel at 13:15 on 2026-11-24: "talking to the agent is worse than talking to the
            // void via that interface. no feedback at all".
            Expect.same("what it asks is the talk's first exchange, whole, with what it takes",
                Answers.question(asks(want, true), "Sign the Commits", words, dayOf), {
                    line: "Sign the Commits asks you", answers: [asked], waiting: "",
                    stands: "", by: "",
                    takes: "Yes \u00b7 No \u00b7 Partly, or your own words", side: "13:09" });
            // A long question is elided at eight lines (TalkSpoken.qml); what it takes is a
            // field of its own, which TalkSpoken draws whole under it, so a long question
            // never pushes it out of the elided answers.
            const long = Array.from({ length: 12 }, (_, at) => `line ${at}`).join("\n");
            const longAsked = Answers.question(asks(Object.assign({}, want, { whole: long }),
                true), "S", words, dayOf);
            Expect.same("a long question keeps what it takes in a field of its own",
                [longAsked.answers, longAsked.takes],
                [[long], "Yes \u00b7 No \u00b7 Partly, or your own words"]);
            const untitled = { line: "S asks you", answers: [], waiting: "", stands: "",
                by: "", takes: "Yes \u00b7 No \u00b7 Partly, or your own words", side: "13:09" };
            Expect.same("one saying nothing of what it asks still says what it takes",
                Answers.question(asks(Object.assign({}, want, { asked: "Sign the Commits",
                    said: "" }), true), "S", words, dayOf), untitled);
            Expect.same("one whose short line is only spaces still says what it takes",
                Answers.question(asks(Object.assign({}, want, { asked: "  ", said: "  " }),
                    true), "S", words, dayOf), untitled);
            Expect.same("one blank, offering no answers, shows nothing",
                Answers.question(asks(Object.assign({}, want, { asked: " ", said: "",
                    answers: null }), true), "S", words, dayOf), null);
            Expect.same("one whose short line is its title but says more shows its line",
                Answers.question(asks(Object.assign({}, want, { asked: "Sign the Commits",
                    said: "Sign them?" }), true), "S", words, dayOf).answers,
                ["Sign the Commits"]);
            Expect.same("one taking only its choices says only them",
                Answers.question(asks(Object.assign({}, want, { answers: Object.assign({},
                    want.answers, { own: false }) }), true), "S", words, dayOf).takes,
                "Yes \u00b7 No \u00b7 Partly");
            Expect.same("one offering no answers still shows what it asks, and no takes",
                ["answers", "takes"].map(key => Answers.question(asks(Object.assign({}, want,
                    { answers: null }), true), "S", words, dayOf)[key]), [[asked], ""]);
            // Its whole question, as the harness keeps it beside the short line (85PKB2,
            // 2026-11-24): its lines and indentation kept, its blank lines before and spaces
            // after let go.
            const wholly = "Which signing pause?\n\n- Yes: sign all\n  - the old ones too\n- No";
            Expect.same("a want saying more than its short line shows it whole",
                Answers.question(asks(Object.assign({}, want, { whole: `\n${wholly}  \n` }), true),
                    "S", words, dayOf).answers, [wholly]);
            Expect.same("a whole question is told where its short line is the title",
                Answers.question(asks(Object.assign({}, want, { asked: "Sign the Commits",
                    said: "", whole: wholly }), true), "S", words, dayOf).answers[0], wholly);
            Expect.same("a whole question that is only the title says nothing of what it asks",
                Answers.question(asks(Object.assign({}, want, { asked: "Sign the Commits",
                    said: "", whole: "Sign the Commits" }), true), "S", words, dayOf).answers,
                []);
            Expect.same("its first line's indentation is kept, its blank lines around dropped",
                Answers.whole({ whole: "\n \n  - low\n- high \n" }), "  - low\n- high");
            Expect.same("no want, no whole", Answers.whole(null), "");
            Expect.same("a blank whole leaves the short line",
                Answers.question(asks(Object.assign({}, want, { whole: " \n " }), true), "S",
                    words, dayOf).answers[0], asked);
            Expect.same("a name with $& in it goes in as written",
                Answers.question(asks(want, true), "A $& B", words, dayOf).line,
                "A $& B asks you");
            Expect.same("a day before the clock where it's another day",
                Answers.question(asks(want, true), "S", words, () => "yesterday").side,
                "yesterday 13:09");
            for (const [why, shown, asking] of [
                ["nothing while it asks nothing", want, false],
                ["nothing for no want", null, true],
                ["nothing where it says nothing of what nor offers answers", Object.assign({},
                    want, { asked: "Sign the Commits", said: "", answers: null }), true]
            ]) {
                Expect.same(why, Answers.question(asks(shown, asking), "S", words, dayOf),
                    null);
            }

            Expect.same("its answers while it asks, with what the want says as it's read",
                Answers.asked(want, true),
                Object.assign({}, want.answers, { says: Answers.asksOf(want) }));
            for (const [why, shown, asking] of [
                ["one not asking, whose words go as a talk", want, false],
                ["no answers", Object.assign({}, want, { answers: null }), true],
                ["no choices", Object.assign({}, want, { answers: { want: "q@1", choices: [] } }),
                    true],
                ["no want id", Object.assign({}, want, { answers: Object.assign({},
                    want.answers, { want: "" }) }), true]
            ]) {
                Expect.same(`nothing to answer for ${why}`, Answers.asked(shown, asking), null);
            }

            const answers = want.answers;
            Expect.same("a choice by its label alone, in any case",
                Answers.answerOf("  some of THEM ", { want: "q@1", own: false, choices: [
                    { value: "partly", label: "Some of them" }] }),
                { value: "partly", label: "Some of them" });
            Expect.same("a label before another choice's value",
                Answers.answerOf("no", { want: "q@1", own: false, choices: [
                    { value: "no", label: "Not now" }, { value: "never", label: "No" }] }),
                { value: "never", label: "No" });
            Expect.same("a choice by its value",
                Answers.answerOf("NO", { want: "q@1", own: false, choices: [
                    { value: "no", label: "Not now" }] }), { value: "no", label: "Not now" });
            Expect.same("his own words where it takes them",
                Answers.answerOf("yes, but only the last three", answers),
                { other: "yes, but only the last three", label: "yes, but only the last three" });
            Expect.same("nothing where it takes only its choices",
                Answers.answerOf("maybe", Object.assign({}, answers, { own: false })), null);
            Expect.same("nothing for blanks", Answers.answerOf("   ", answers), null);
            // An ask that lists no choice and takes his words (wants/own_words.rs), as a
            // session's closing line asks: his words to its Talk answer it.
            const worded = Object.assign({}, want, { answers: { want: "q@1", choices: [],
                own: true } });
            const wording = Answers.asked(worded, true);
            Expect.same("an ask with no choice that takes his words is one to answer",
                wording, Object.assign({}, worded.answers, { says: Answers.asksOf(worded) }));
            Expect.same("his words answer it, and blanks don't",
                [Answers.answerOf(" the ebb, then ", wording), Answers.answerOf(" ", wording)],
                [{ other: "the ebb, then", label: "the ebb, then" }, null]);
            Expect.same("and what it takes is his own words alone",
                Answers.question(asks(worded, true), "S", words, dayOf).takes,
                "your own words");

            const at = new Date(2026, 10, 24, 13, 20).getTime();
            const one = Answers.said(" Partly ", at, answers.want);
            Expect.same("an answer reads sent until the node puts it",
                Answers.shown(one, false, words, dayOf),
                { line: "Partly", answers: [], waiting: "", stands: "sent", by: "",
                    side: "13:20" });
            const put = Answers.put(one, true, "");
            Expect.same("then answered once it's in the session's inbox",
                Answers.shown(put, false, words, dayOf).stands, "answered");
            Expect.same("working, breathing, while the session works on it",
                [Answers.shown(put, true, words, dayOf).waiting,
                    Answers.shown(put, true, words, dayOf).stands], ["working on it", ""]);
            Expect.same("not delivered, and why, where the node didn't put it",
                Answers.shown(Answers.put(one, false, "its want has gone"), true, words, dayOf)
                    .stands, "not delivered \u00b7 its want has gone");
            Expect.same("not delivered alone where no why came",
                Answers.shown(Answers.put(one, false, ""), false, words, dayOf).stands,
                "not delivered");
            // The agents daemon gone while it was asked: the node may have put it or not.
            const unheard = Answers.put(one, false, "", true);
            Expect.same("not known whether it arrived where no answer came back",
                Answers.shown(unheard, true, words, dayOf).stands,
                "not known whether it arrived");
            Expect.same("never not delivered where it may have been, though a why came",
                Answers.shown(Answers.put(one, false, "it hung up", true), false, words, dayOf)
                    .stands, "not known whether it arrived");
            Expect.same("one not known shows under a later ask for a quarter hour",
                [at + 1000, at + 20 * 60 * 1000].map(nowMs =>
                    Answers.standing([unheard], "q@2", nowMs)), [[unheard], []]);

            // A session's answers kept and shown (Agents.qml's answerIn and answerTalks).
            const later = Answers.said("No", at + 1000, answers.want);
            Expect.same("a new answer goes first", Answers.kept([one], later), [later, one]);
            Expect.same("one put stays in its place, a newer one said since kept first",
                Answers.kept([later, one], put), [later, put]);
            const three = [3, 2, 1].map(n => Answers.said(`${n}`, at + n * 1000, "q@2"));
            Expect.same("only the newest three are kept",
                Answers.kept(three, later).map(kept => kept.words), ["No", "3", "2"]);
            Expect.same("one dropped never comes back once put",
                Answers.kept(three, Answers.put(Answers.said("0", at, "q@2"), true, "")),
                three);
            const shownAt = at + 20 * 60 * 1000;
            // Read inside the quarter hour, so the other is let go for its want alone.
            Expect.same("while it asks, only answers to what it asks show",
                Answers.standing([three[0], put], answers.want, at + 5 * 60 * 1000), [put]);
            Expect.same("once it asks nothing, one said a quarter hour ago no longer shows",
                [at + 15 * 60 * 1000 - 1, at + 15 * 60 * 1000].map(nowMs =>
                    Answers.standing([put], "", nowMs)), [[put], []]);
            Expect.same("once it asks nothing, those said in the last quarter hour show",
                Answers.standing([three[0], put], "", at + 10 * 60 * 1000), [three[0], put]);
            Expect.same("and none said longer ago", Answers.standing([put], "", shownAt), []);
            Expect.same("while it asks what he can't answer here, none answered show",
                Answers.standing([put], null, at + 1000), []);
            // Refused for answering an ask since replaced, as the node refuses one (wants.rs).
            const refused = Answers.put(one, false, "it asks something else now");
            Expect.same("one not delivered shows under the ask that replaced its own",
                Answers.standing([three[0], refused], "q@2", at + 1000), [three[0], refused]);
            Expect.same("and under one he can't answer here",
                Answers.standing([refused], null, at + 1000), [refused]);
            Expect.same("but not once a quarter hour has gone",
                Answers.standing([refused], "q@2", shownAt), []);

            // What the Talk shows answers to (Agents.qml's answerTalks).
            Expect.same("the id of what it asks while it asks one he can answer",
                Answers.shownWant(asks(want, true), answers), answers.want);
            Expect.same("null while it asks one he can't answer here",
                Answers.shownWant(asks(Object.assign({}, want, { answers: null }), true), null),
                null);
            Expect.same("nothing once it asks nothing, parked among them",
                Answers.shownWant(asks(want, false), null), "");

            // What his Return answers (Agents.qml's talked): what the Talk held drew, or for a
            // walk from a terminal, which draws none, what it asks now.
            const first = { want: "q@1", own: false, choices: [{ value: "a", label: "A" }] };
            const second = Object.assign({}, first, { want: "q@2" });
            Expect.same("a held Talk that drew one ask answers it though it asks another now",
                Answers.answering("ASKS", "ASKS", { ASKS: first }, second), first);
            Expect.same("a held Talk that drew it asking nothing to answer talks to it",
                Answers.answering("ASKS", "ASKS", { ASKS: null }, second), null);
            Expect.same("a walk, with no Talk held, answers what it asks now",
                Answers.answering(undefined, "ASKS", { ASKS: first }, second), second);
            Expect.same("as does one while another's Talk is held",
                Answers.answering("OTHER", "ASKS", { ASKS: first }, second), second);
            Expect.same("a held Talk that drew nothing yet answers nothing, though it asks",
                Answers.answering("ASKS", "ASKS", {}, second), null);

            // What his Return does (Agents.qml's given).
            Expect.same("his own Return answers what the Talk drew",
                Answers.onReturn(first, true), { act: "answer", answers: first });
            Expect.same("a walk that would answer is refused",
                Answers.onReturn(second, false), { act: "refused" });
            Expect.same("his Return to a Talk that drew no question talks",
                Answers.onReturn(null, true), { act: "talk" });
            Expect.same("as does a walk to one asking nothing",
                Answers.onReturn(undefined, false), { act: "talk" });

            // Whether he answered an ask already (Agents.qml's answerIn).
            Expect.same("an ask with his answer sent is answered",
                Answers.answeredAlready([three[0], one], answers.want, at + 1000), true);
            Expect.same("as is one with it put in the session's inbox",
                Answers.answeredAlready([put], answers.want, at + 60 * 60 * 1000), true);
            Expect.same("one with his answer not delivered is his to answer again",
                Answers.answeredAlready([refused], answers.want, at + 1000), false);
            // One not known to have arrived may have, so it holds as one sent does.
            Expect.same("one not known to have it holds a second as long as one sent",
                [at + 30000 - 1, at + 30000].map(nowMs =>
                    Answers.answeredAlready([refused, unheard], answers.want, nowMs)),
                [true, false]);
            Expect.same("as is one whose only answers are to another ask",
                Answers.answeredAlready(three, answers.want, at + 1000), false);
            Expect.same("and one he never answered",
                Answers.answeredAlready(undefined, answers.want, at + 1000), false);
            // The daemon waits 5 seconds on the node, so one sent half a minute ago never
            // heard back, and holds no later Return.
            Expect.same("one sent half a minute ago and never heard of is his to answer again",
                [at + 30000 - 1, at + 30000].map(nowMs =>
                    Answers.answeredAlready([one], answers.want, nowMs)), [true, false]);
            // A session's next ask of a kind is said under the id of the last while that
            // one stands, so his answer to the last holds only what it asked.
            const asksNow = Answers.asksOf(want);
            const gate = Object.assign({}, want, { said: "Run it?" });
            const putTo = Object.assign({}, put, { says: asksNow });
            Expect.same("what a want asks tells it from another under its id by its line, its"
                + " whole or what it offers, and no want says nothing of what's asked",
                [Answers.asksOf(Object.assign({}, want)) === asksNow,
                    Answers.asksOf(gate) === asksNow,
                    Answers.asksOf(Object.assign({}, want, { whole: "More." })) === asksNow,
                    Answers.asksOf(Object.assign({}, want, { answers: Object.assign({},
                        want.answers, { choices: [{ value: "yes", label: "Yes" }] }) }))
                        === asksNow,
                    Answers.asksOf(null) === undefined], [true, false, false, false, true]);
            Expect.same("an ask he answered holds a second to it, and none to another ask said"
                + " under its id; one kept with nothing of what it asked holds by its id",
                [Answers.answeredAlready([putTo], answers.want, at + 1000, asksNow),
                    Answers.answeredAlready([putTo], answers.want, at + 1000,
                        Answers.asksOf(gate)),
                    Answers.answeredAlready([Object.assign({}, one, { says: asksNow })],
                        answers.want, at + 1000, Answers.asksOf(gate)),
                    Answers.answeredAlready([put], answers.want, at + 1000,
                        Answers.asksOf(gate))], [true, false, false, true]);
            Expect.same("and its refusal reads what the ask says",
                [Answers.answerRefused(true, { list: [putTo], want: answers.want,
                    nowMs: at + 1000, says: asksNow }, { answeredAlready: "again" }, "Skiff"),
                    Answers.answerRefused(true, { list: [putTo], want: answers.want,
                        nowMs: at + 1000, says: Answers.asksOf(gate) },
                        { answeredAlready: "again" }, "Skiff")], ["again", null]);
            // What he was shown, kept as it was drawn (asked's `says`), against what the want
            // held at his Return says: the session's next ask, said under the same id, is one
            // he never saw, and the daemon, reading the id alone, would hand his answer to it.
            const drew = Answers.asked(want, true);
            const gateNow = Answers.asksOf(gate);
            Expect.same("an ask moved where what was drawn and what's asked now both say, and"
                + " say otherwise; never where either says nothing",
                [Answers.askMoved(drew, gateNow), Answers.askMoved(drew, asksNow),
                    Answers.askMoved(want.answers, gateNow), Answers.askMoved(drew, undefined),
                    Answers.askMoved(null, gateNow)], [true, false, false, false, false]);
            const movedTo = { list: [], want: answers.want, nowMs: at + 1000, says: asksNow,
                drawn: drew, asksNow: gateNow };
            const moved = { answerMoved: "{name} moved", answeredAlready: "again",
                answerWalked: "walked" };
            Expect.same("an answer to an ask he was shown that its session asks no longer goes"
                + " nowhere, saying so; to the one it still asks it goes; a walk's is refused"
                + " first",
                [Answers.answerRefused(true, movedTo, moved, "Skiff"),
                    Answers.answerRefused(true, Object.assign({}, movedTo,
                        { asksNow: asksNow }), moved, "Skiff"),
                    Answers.answerRefused(false, movedTo, moved, "Skiff")],
                ["Skiff moved", null, "walked"]);
            // His words left the field at such a refusal with only the foot to say why, gone
            // at his next key: its Talk shows them, not delivered, under the ask that replaced
            // theirs, and they're never given back to answer it.
            const pressed = Object.assign(Answers.said("Partly", at + 500, answers.want),
                { says: asksNow });
            const heldTo = Object.assign({}, movedTo, { list: [putTo] });
            Expect.same("which refusal an answer meets is read once, a walk's first, then an"
                + " ask that moved, then one answered already, and none where it goes",
                [Answers.refusal(false, heldTo), Answers.refusal(true, heldTo),
                    Answers.refusal(true, Object.assign({}, heldTo, { asksNow: asksNow })),
                    Answers.refusal(true, Object.assign({}, movedTo, { asksNow: asksNow }))],
                ["walked", "moved", "already", null]);
            const unsent = Answers.refusedKept(pressed, true, heldTo, "it asked else");
            Expect.same("his answer refused for its ask having moved is kept not delivered,"
                + " with why, first among his answers and the one shown under what it asks"
                + " now, its words never given back, and it holds no second answer to the ask"
                + " it was pressed for",
                [unsent.map(each => each.stage), unsent[0].why, unsent[0].words,
                    Answers.standing(unsent, answers.want, at + 1000, gateNow)
                        .map(each => each.stage),
                    Answers.shown(unsent[0], false, words, dayOf).stands,
                    Answers.stale(unsent, answers.want, gateNow),
                    Answers.answeredAlready([unsent[0]], answers.want, at + 1000, asksNow)],
                [["failed", "answered"], "it asked else", "Partly", ["failed"],
                    "not delivered \u00b7 it asked else", [], false]);
            // A session may ask a second thing while its first stands (the daemon's `also`),
            // and For You gives it a row whose answers name that thing's own want. His answer
            // is held to what that thing says (ForYouAsks.js's heldTo, as Agents.qml's
            // answerKept asks it): held to the first's, as it was, every answer from such a
            // row was refused as answering an ask he was never shown.
            const pushAsk = { said: "Push it?", answers: { want: "approval@2", raised: 6,
                choices: [{ value: "yes", label: "Push" }] } };
            const twoAsks = { said: "Delete the branch?", answers: { want: "question@1",
                raised: 4, choices: [{ value: "yes", label: "Delete" }] }, also: [pushAsk] };
            const pushDrew = Object.assign({}, pushAsk.answers, { says: Answers.asksOf(pushAsk) });
            const firstDrew = Object.assign({}, twoAsks.answers,
                { says: Answers.asksOf(twoAsks) });
            const goes = (record, drew, list) => Answers.refusal(true, Object.assign(
                { list, nowMs: at + 1000 }, Asks.heldTo(record, drew, Answers.asksOf)));
            const putOn = drew => [Object.assign(Answers.said("Yes", at, drew.want),
                { says: drew.says, stage: "answered" })];
            const raisedAnew = Object.assign({}, twoAsks, { also: [Object.assign({}, pushAsk,
                { answers: Object.assign({}, pushAsk.answers, { raised: 7 }) })] });
            Expect.same("an answer to a thing asked beside the first is held to that thing: it"
                + " goes while that thing says what he was shown, the first answered or not,"
                + " as one to the first goes with the thing beside answered; raised anew or"
                + " gone it is refused as moved, and a second to it as answered already",
                [goes(twoAsks, pushDrew, []), goes(twoAsks, pushDrew, putOn(firstDrew)),
                    goes(twoAsks, firstDrew, putOn(pushDrew)), goes(raisedAnew, pushDrew, []),
                    goes(Object.assign({}, twoAsks, { also: [] }), pushDrew, []),
                    goes(twoAsks, pushDrew, putOn(pushDrew)),
                    Asks.heldTo(twoAsks, { want: "approval@2" }, Answers.asksOf).says],
                [null, null, null, "moved", "moved", "already", Answers.asksOf(pushAsk)]);
            // Such an answer is kept with the line its row drew, so its session's Talk, which
            // draws the first's question alone, shows it under that for a quarter hour, his
            // words and then what they were to: it showed nothing of one that went, and one
            // that didn't as not delivered under the first's question. The line is what he
            // was shown, whatever its session asks by his press, its first line, cut short;
            // one to the first says none, as before, and so does one whose row drew none.
            const heldPush = Asks.heldTo(twoAsks, pushDrew, Answers.asksOf);
            const onRow = line => ({ label: "Push", typed: "push", answers: pushDrew,
                beside: line });
            const pushed = Answers.saidTo(onRow("Push it?"), heldPush, at);
            const deleted = Answers.saidTo({ label: "Delete", typed: "delete",
                answers: firstDrew }, Asks.heldTo(twoAsks, firstDrew, Answers.asksOf), at);
            const goneBy = Asks.heldTo(Object.assign({}, twoAsks, { also: [] }), pushDrew,
                Answers.asksOf);
            const lineOf = each => Answers.shown(each, false, words, dayOf).line;
            Expect.same("an answer to a thing beside the first is kept with the line its row "
                + "drew, its first line cut short, the thing gone by his press or not, and "
                + "with what he typed; one to the first, and one whose row drew none, says none",
                [[pushed.beside, pushed.says, pushed.want, pushed.typed],
                    Answers.saidTo(onRow(" Push it?\nTo main. "), goneBy, at).beside,
                    Answers.saidTo(onRow("b".repeat(200)), heldPush, at).beside.length,
                    [deleted.beside, deleted.typed],
                    Answers.saidTo(onRow(" \n"), heldPush, at).beside],
                [["Push it?", Answers.asksOf(pushAsk), "approval@2", "push"], "Push it?", 80,
                    [undefined, "delete"], undefined]);
            const bracedBoth = Answers.saidTo({ label: "say {asked}", typed: "say {asked}",
                answers: pushDrew, beside: "what {words}?" }, heldPush, at);
            Expect.same("it reads as his words and then what they were to, each laid where the "
                + "words name it and nowhere in the other; one to the first as his words alone",
                [lineOf(pushed), lineOf(deleted), lineOf(bracedBoth)],
                ["Push \u00b7 to: Push it?", "Delete", "say {asked} \u00b7 to: what {words}?"]);
            const quarter = at + Answers.SHOWN_AFTER_MS;
            const wentPush = Answers.put(pushed, true, "");
            const lostPush = Answers.put(pushed, false, "its want has gone");
            Expect.same("it shows under the first's question, and under one he can't answer "
                + "here, for a quarter hour and no longer, and past that only as an answer to "
                + "what its session asks by then; not delivered, its words are never taken "
                + "from his field as stale, nor marked let go",
                [Answers.standing([wentPush], "question@1", quarter - 1).length,
                    Answers.standing([wentPush], null, quarter - 1).length,
                    Answers.standing([wentPush], "question@1", quarter).length,
                    Answers.standing([wentPush], "approval@2", quarter,
                        Answers.asksOf(pushAsk)).length,
                    Answers.stale([lostPush], "question@1"),
                    Answers.letGo([lostPush], "question@1")[0].letGo,
                    Answers.stale([Answers.put(deleted, false, "no")], "approval@2")],
                [1, 1, 0, 1, [], undefined, ["delete"]]);
            // Refused as moved, the thing gone by his press, it is kept not delivered with
            // that line still: read off what its session asks by then, it had none, and
            // showed under the first's question as an answer to that.
            const unsentPush = Answers.refusedKept(pushed, true,
                Object.assign({ list: [], nowMs: at + 1000 }, goneBy), "it asked else");
            Expect.same("one refused as its thing went is kept saying what it was to",
                [unsentPush.map(each => [each.stage, each.beside]), lineOf(unsentPush[0])],
                [[["failed", "Push it?"]], "Push \u00b7 to: Push it?"]);
            // The words of one the node hadn't put, taken since, go back to his field to be
            // taken from it (turned's back): never one given on a row beside, which his
            // field kept nothing of, or the same words kept there for the first went.
            const talked = each => Object.assign({}, Answers.put(each, false, "no"),
                { talk: "answer-1-1" });
            const tookIt = [{ id: "answer-1-1", stage: "taken", why: "" }];
            const backOf = each => Receipts.turned([talked(each)],
                Receipts.receipted([talked(each)], tookIt, "x"), tookIt, "SKIFF")[0].back;
            Expect.same("words to take back from his field are never those of an answer "
                + "given on a row beside the first", [backOf(pushed), backOf(deleted)],
                ["", "delete"]);
            // Its Talk said nothing of a thing asked beside until he had answered it. What
            // else it asks now stands in one short exchange after his answers to the first,
            // each thing by its line and none with choices, since his Return there answers
            // the first alone and the launcher's Talk is clipped and doesn't scroll.
            const shipAsk = { said: "  ", whole: "\nShip it?\n\nTo the fleet.\n" };
            const offAsk = { said: "Put me off?", putOff: true };
            const unsaidAsk = { said: "  ", answers: pushAsk.answers };
            const longAsk = { said: "b".repeat(200) };
            const alsoOf = (also, asking) => Answers.alsoAsked(
                { want: Object.assign({}, twoAsks, { also }), asking }, "Skiff", words);
            const alsoSaid = lines => ({ line: "Skiff also asks, each on its row in For You",
                answers: lines, waiting: "", stands: "", by: "", takes: "", side: "" });
            Expect.same("what a session asks beside its first stands in its Talk as one "
                + "exchange: who asks and where each is answered, then each thing's line, its "
                + "first line where it says only a whole, with no choices; one he put off and "
                + "one saying nothing of what it asks aren't said",
                alsoOf([pushAsk, offAsk, shipAsk, unsaidAsk], true),
                alsoSaid(["Push it?", "Ship it?"]));
            Expect.same("three things beside are each said, and of more the first two and "
                + "how many more, so it's never past three lines; a long line is cut short",
                [alsoOf([pushAsk, shipAsk, { said: "Third?" }], true).answers,
                    alsoOf([pushAsk, shipAsk, { said: "Third?" }, { said: "Fourth?" },
                        { said: "Fifth?" }], true).answers,
                    alsoOf([longAsk], true).answers[0].length],
                [["Push it?", "Ship it?", "Third?"], ["Push it?", "Ship it?", "and 3 more"],
                    80]);
            Expect.same("none is said of a session asking nothing, one asking its first "
                + "alone, one whose every thing beside is put off, or one whose want isn't held",
                [alsoOf([pushAsk], false), alsoOf([], true), alsoOf([offAsk, unsaidAsk], true),
                    Answers.alsoAsked({ want: null, asking: true }, "Skiff", words)],
                [null, null, null, null]);
            const rowedOf = rowed => Answers.alsoAsked({ want: Object.assign({}, twoAsks,
                { also: [Object.assign({}, pushAsk, { known: "push" }),
                    Object.assign({}, shipAsk, { known: "ship" })] }), asking: true },
                "Skiff", words, rowed);
            Expect.same("where For You's rows are named, only a thing with a row is said, "
                + "and nothing where none beside has one",
                [rowedOf(["ship"])?.answers, rowedOf(["push", "ship"])?.answers, rowedOf([])],
                [["Ship it?"], ["Push it?", "Ship it?"], null]);
            // Each press of a stale row is refused again: one is kept a session, the newest,
            // so a run of them never pushes out the answers that hold a second Return.
            const earlier = stamp => Object.assign({}, putTo,
                { at: new Date(at - stamp).toISOString() });
            const full = [earlier(1000), earlier(2000), earlier(3000)];
            const again = Object.assign({}, pressed, { at: new Date(at + 900).toISOString() });
            const twice = Answers.refusedKept(again, true,
                Object.assign({}, movedTo, { list: unsent }), "it asked else");
            const crowded = Answers.refusedKept(again, true, Object.assign({}, movedTo,
                { list: Answers.refusedKept(pressed, true,
                    Object.assign({}, movedTo, { list: full }), "it asked else") }),
                "it asked else");
            Expect.same("a second refused the same way takes the first's place, and over a"
                + " full list the two cost one answer between them, not two",
                [twice.map(each => [each.stage, each.at]),
                    crowded.map(each => [each.stage, each.at])],
                [[["failed", again.at], ["answered", putTo.at]],
                    [["failed", again.at], ["answered", full[0].at],
                        ["answered", full[1].at]]]);
            const late = at + 500 + Answers.SHOWN_AFTER_MS;
            Expect.same("a kept refusal shows a quarter hour and no longer, the ask it was"
                + " pressed for standing again or not",
                [Answers.standing(unsent, answers.want, late - 1, asksNow)
                    .map(each => each.stage),
                    Answers.standing(unsent, answers.want, late, asksNow)
                        .map(each => each.stage),
                    Answers.standing(unsent, answers.want, late, gateNow)],
                [["failed", "answered"], ["answered"], []]);
            Expect.same("and nothing is kept of one refused any other way: a walk's, one to"
                + " the ask it still asks, or one where nothing says what was drawn",
                [Answers.refusedKept(pressed, false, heldTo, "walked"),
                    Answers.refusedKept(pressed, true, Object.assign({}, heldTo,
                        { asksNow: asksNow }), "again"),
                    Answers.refusedKept(pressed, true, { list: [] }, "again")],
                [null, null, null]);
            // The node says an answer is put as its steer is written; its session reads it
            // after, and takes nothing of one to an ask it has raised again since. It says so
            // on the talk the answer named, and the answer then reads not delivered.
            const named = Object.assign({}, putTo, { talk: AnswerIds.minted(at, 3) });
            const both = [named, putTo];
            const untaken = [{ id: named.talk, stage: "failed", why: "nothing here waits" }];
            const turned = Receipts.receipted(both, untaken, "it had moved on");
            Expect.same("an answer its session took nothing of reads not delivered, with the"
                + " why its session gave, its words never given back, and holds no second"
                + " answer; one taken, one naming no talk and one turned already stay as"
                + " they were",
                [named.talk, turned.map(each => each.stage), turned[0].why,
                    Answers.shown(turned[0], false, words, dayOf).stands,
                    Answers.stale(turned, answers.want, gateNow),
                    Answers.answeredAlready([turned[0]], answers.want, at + 1000, asksNow),
                    Receipts.receipted(both, [{ id: named.talk, stage: "taken", why: "" }],
                        "x") === both,
                    Receipts.receipted([putTo], untaken, "x").map(each => each.stage),
                    Receipts.receipted(turned, untaken, "x") === turned,
                    Receipts.receipted(undefined, untaken, "x") === undefined],
                [`answer-${at}-3`, ["failed", "answered"], "nothing here waits",
                    "not delivered \u00b7 nothing here waits", [], false, true, ["answered"], true,
                    true]);
            // The why is its session's own, whole and on one line; where it gave none, or
            // one that is no text, the launcher's own words stand in, never an empty why.
            const gaveOf = why => {
                const one = Receipts.receipted(both,
                    [{ id: named.talk, stage: "failed", why: why }], "it had moved on")[0];
                return [one.why, one.gave];
            };
            const longGiven = `it asks\n  something else ${"now ".repeat(60)}`;
            Expect.same("his Talk says the why its session gave, whole and on one line, and"
                + " the launcher's own words where it gave none or one that is no text",
                [gaveOf("gone"), gaveOf(longGiven), gaveOf(""), gaveOf(" \n "), gaveOf(7),
                    gaveOf(undefined)],
                [["gone", "gone"],
                    Array(2).fill(`it asks something else ${"now ".repeat(60)}`.trim()),
                    ["it had moved on", ""], ["it had moved on", ""], ["it had moved on", ""],
                    ["it had moved on", ""]]);
            // Which of them its session turned back just now, and whether the node had
            // spoken of each by then: one it had is told to nobody as the node answers,
            // so the foot says it as its receipt comes.
            const backsOf = (list, receipts) => Receipts.turnedBack(list,
                Receipts.receipted(list, receipts, "x"));
            Expect.same("an answer its session turned back is told once, by its want, when"
                + " he gave it and its session's why, late where the node had spoken of it;"
                + " none is told of one taken, one turned already or no answers at all",
                [backsOf(both, untaken),
                    backsOf([Object.assign({}, named, { stage: "sent" })], untaken),
                    backsOf([Answers.put(named, false, "no")],
                        [{ id: named.talk, stage: "failed", why: 7 }]),
                    backsOf(both, [{ id: named.talk, stage: "taken", why: "" }]),
                    backsOf(turned, untaken), backsOf(undefined, untaken)],
                [[{ want: named.want, at: named.at, gave: "nothing here waits", late: true }],
                    [{ want: named.want, at: named.at, gave: "nothing here waits", late: false }],
                    [{ want: named.want, at: named.at, gave: "", late: true }], [], [], []]);
            // The agents daemon takes only this shape as an answer's talk and refuses any
            // other (receipts.rs's is_answers), so a mint that parted from it would lose the
            // answer: two whole numbers written as themselves, at most 48 letters in all, a
            // part of a millisecond rounded away. The mint is held to the shell's one
            // recogniser, and to a copy of the shape that is this test's own.
            const minted = [AnswerIds.minted(at + 0.4, 7), AnswerIds.minted(0, 1),
                AnswerIds.minted(8640000000000000, 4294967295)];
            Expect.same("an answer's talk is named in the shape the agents daemon takes",
                minted.map(id => [AnswerIds.names(id),
                    /^answer-(0|[1-9]\d*)-(0|[1-9]\d*)$/.test(id) && id.length <= 48]),
                [[true, true], [true, true], [true, true]]);
            Expect.same("a part of a millisecond is rounded away", minted[0],
                `answer-${at}-7`);
            // The recogniser at the edges of the daemon's rule, the shell's one table of
            // them: one as minted, the least and the most it counts in, and one past it in
            // either part, a number longer than any it counts in, a zero before a number,
            // a sign or a gap in one, a part missing or one too many, other letters before,
            // after or in another case, a line end after it, and what isn't text.
            const most = "18446744073709551615";
            const known = ["answer-1796851844785-2", "answer-0-0", `answer-1-${most}`,
                `answer-${most}-1`, `answer-${most}-${most}`];
            const unknown = ["answer-1-18446744073709551616", "answer-18446744073709551616-1",
                "answer-100000000000000000000-1", "answer-01-1", "answer-1-01", "answer-+7-1",
                "answer-7 -1", "answer-1-", "answer--1", "answer-1", "answer-1-2-3",
                "Answer-1-2", "t-answer-1-2", "answer-1-2 ", "answer-1-1\n", "",
                ["answer-1-1"], 11, null, undefined];
            Expect.same("an answer's id is known by the agents daemon's rule, and only as text",
                [known.filter(id => !AnswerIds.names(id)),
                    unknown.filter(id => AnswerIds.names(id))], [[], []]);
            // A receipt turns the answer whose talk it names, and no other that names one,
            // wherever it sits among a session's receipts, which the daemon serves three
            // of: it guards this lookup, since one read by the first receipt alone, or by
            // any that failed, turns an answer its session took to not delivered.
            const namedAfter = Object.assign({}, putTo,
                { at: new Date(at + 2000).toISOString(), talk: AnswerIds.minted(at + 2000, 4) });
            const sentAfter = Object.assign({}, namedAfter, { stage: "sent" });
            const twoSaid = [{ id: namedAfter.talk, stage: "taken", why: "" }, untaken[0]];
            Expect.same("a receipt turns the answer whose talk it names and no other naming one,"
                + " wherever it sits among its session's receipts",
                [Receipts.receipted([namedAfter, named], untaken, "x").map(each => each.stage),
                    Receipts.receipted([sentAfter, named], twoSaid, "x").map(each => each.stage),
                    Receipts.receipted([sentAfter, named], twoSaid.slice().reverse(), "x")
                        .map(each => [each.stage, each.taken === true])],
                [["answered", "failed"], ["answered", "failed"],
                    [["answered", true], ["failed", false]]]);
            // Its session may say of an answer before the node does. What it said stands,
            // whichever came first: laid over by the node's word, one it took nothing of
            // read answered again. And one it took reads answered though the node said
            // nothing of putting it, where it stayed not known to have arrived and, half a
            // minute on, held no second Return.
            const sentTo = Object.assign({}, one,
                { says: asksNow, talk: AnswerIds.minted(at, 5) });
            const refusedBy = [{ id: sentTo.talk, stage: "failed", why: "gone" }];
            const takenBy = [{ id: sentTo.talk, stage: "taken", why: "" }];
            const unheardTo = Answers.put(sentTo, false, "", true);
            const unputBy = Answers.put(sentTo, false, "no");
            const early = Receipts.receipted([sentTo], refusedBy, "it took nothing");
            const tookSent = Receipts.receipted([sentTo], takenBy, "x");
            const tookUnheard = Receipts.receipted([unheardTo], takenBy, "x");
            Expect.same("what its session said of an answer stands whichever came first, its"
                + " word or the node's: one it took nothing of stays not delivered under the"
                + " node's put, and one it took reads answered and holds a second Return,"
                + " though the node says nothing or that it wasn't put, before or after",
                [early.map(each => each.stage),
                    Answers.kept(early, Answers.put(sentTo, true, ""))
                        .map(each => [each.stage, each.why, each.untaken]),
                    Receipts.receipted(Answers.kept([sentTo], Answers.put(sentTo, true, "")),
                        refusedBy, "it took nothing").map(each => each.stage),
                    tookSent.map(each => [each.stage, each.taken]),
                    tookUnheard.map(each => [each.stage, each.taken]),
                    Answers.kept(tookSent, unheardTo).map(each => each.stage),
                    Answers.kept(tookSent, unputBy).map(each => each.stage),
                    Receipts.receipted([unputBy], takenBy, "x").map(each => each.stage),
                    Answers.answeredAlready(tookUnheard, answers.want, at + 60000, asksNow),
                    Answers.answeredAlready([unheardTo], answers.want, at + 60000, asksNow)],
                [["failed"], [["failed", "gone", true]], ["failed"],
                    [["answered", true]], [["answered", true]], ["answered"], ["answered"],
                    ["answered"], true, false]);
            // A receipt may read taken and then failed, as its session's lines grow: the
            // refusal stands from then, under the node's put too.
            const tookThenRefused = Receipts.receipted(tookSent, refusedBy, "it took nothing");
            Expect.same("an answer its session took and then refused reads not delivered, and"
                + " stays so under the node's put",
                [tookThenRefused.map(each => [each.stage, each.untaken]),
                    Answers.kept(tookThenRefused, Answers.put(sentTo, true, ""))
                        .map(each => each.stage)],
                [[["failed", true]], ["failed"]]);
            // The node's word of an answer laid in, and what whoever gave it is told: that
            // it's answered where its session said first that it took it, and refused, with
            // the foot's sentence of it, or the why its Talk reads where none is given, and
            // whether the node put it, where it said first that it took nothing of it,
            // whatever the node says; else the node's own word. By the answer itself among
            // a session's several, and of one no longer kept.
            const nodePut = { put: true, why: "", unheard: false };
            const nodeSilent = { put: false, why: "", unheard: true };
            const nodeNo = { put: false, why: "no", unheard: false };
            const tookOther = Object.assign({}, tookSent[0],
                { at: new Date(at + 5000).toISOString(), talk: AnswerIds.minted(at + 5000, 6) });
            const sentOther = Object.assign({}, tookOther, { stage: "sent", taken: false });
            const answeredTold = { put: true, why: "", unheard: false };
            const refusedTold = { put: true, why: "gone", unheard: false, refused: true };
            const refusedUnput = Object.assign({}, refusedTold, { put: false });
            const laidAs = (list, node, said) => {
                const heard = Answers.laid(list, sentTo, node, said);
                return [heard.kept.map(each => each.stage),
                    heard.told === node ? "the node's" : heard.told];
            };
            Expect.same("the giver of an answer is told it's answered where its session took"
                + " it first, and refused where it took nothing of it first, whatever the"
                + " node says, else the node's own word, by that answer among its session's",
                [laidAs(early, nodePut), laidAs(tookSent, nodeSilent), laidAs(tookSent, nodeNo),
                    laidAs([sentTo], nodeSilent), laidAs([tookOther, sentTo], nodeSilent),
                    laidAs([sentOther, tookSent[0]], nodeSilent), laidAs(undefined, nodePut),
                    laidAs([tookOther], nodeNo), laidAs(tookThenRefused, nodePut),
                    laidAs(early, nodeSilent), laidAs(early, nodeNo),
                    laidAs(early, nodePut, "Skiff took nothing"),
                    laidAs(tookSent, nodePut, "Skiff took nothing")],
                [[["failed"], refusedTold], [["answered"], answeredTold],
                    [["answered"], answeredTold], [["unheard"], "the node's"],
                    [["answered", "unheard"], "the node's"],
                    [["sent", "answered"], answeredTold], [[], "the node's"],
                    [["answered"], "the node's"], [["failed"], refusedTold],
                    [["failed"], refusedUnput], [["failed"], refusedUnput],
                    [["failed"], Object.assign({}, refusedTold, { why: "Skiff took nothing" })],
                    [["answered"], answeredTold]]);
            // What the journal says of each answer turned, once: by its talk, what the node
            // had said of it, and its session's own why by that talk's receipt, cut short.
            // And the words to take back from his field: those of one the node said it
            // hadn't put, which its session took all the same.
            const longWhy = "w".repeat(200);
            const saidLong = [{ id: "answer-0-0", stage: "failed", why: "another's" },
                { id: sentTo.talk, stage: "failed", why: longWhy }];
            const turnedLong = Receipts.receipted([sentTo, putTo], saidLong, "x");
            const lineTook = node => `launcher: SKIFF took the answer ${sentTo.talk}, which the`
                + ` node ${node}: its Talk says answered`;
            const turnedOf = (list, receipts) => Receipts.turned(list,
                Receipts.receipted(list, receipts, "x"), receipts, "SKIFF");
            Expect.same("the journal's word of answers turned: one for each, by its talk, with"
                + " what the node had said and its own receipt's why cut short, none read"
                + " again; and the words of one the node hadn't put, taken since, to take back",
                [turnedOf([sentTo, putTo], saidLong), turnedOf([unputBy], takenBy),
                    turnedOf([sentTo], takenBy), turnedOf([unheardTo], takenBy),
                    turnedOf(turnedLong, saidLong),
                    turnedOf(Answers.kept([sentTo], Answers.put(sentTo, true, "")), refusedBy)
                        .map(each => each.line)],
                [[{ talk: sentTo.talk, line: `launcher: SKIFF took nothing of the answer`
                    + ` ${sentTo.talk}, which the node hadn't yet said it put, saying`
                    + ` ${JSON.stringify("w".repeat(120))}: its Talk says it wasn't delivered`,
                    back: "" }],
                    [{ talk: sentTo.talk, line: lineTook("said it hadn't put"),
                        back: sentTo.typed }],
                    [{ talk: sentTo.talk, line: lineTook("hadn't yet said it put"), back: "" }],
                    [{ talk: sentTo.talk, line: lineTook("never said it put"), back: "" }], [],
                    [`launcher: SKIFF took nothing of the answer ${sentTo.talk}, which the node`
                        + " said it put, saying \"gone\": its Talk says it wasn't delivered"]]);
            Expect.same("while it asks its next under the id, his answer to its last no longer"
                + " shows as answering it; one kept with nothing of what it asked still does",
                [Answers.standing([putTo], answers.want, at + 1000, asksNow),
                    Answers.standing([putTo], answers.want, at + 1000, gateNow),
                    Answers.standing([put], answers.want, at + 1000, gateNow)],
                [[putTo], [], [put]]);
            const unputTo = Object.assign({}, Answers.put(one, false, "no"), { says: asksNow });
            Expect.same("words not delivered to its last ask are let go under its next, said"
                + " under the same id, and kept while it asks the same",
                [Answers.stale([unputTo], answers.want, gateNow),
                    Answers.stale([unputTo], answers.want, asksNow),
                    Answers.letGo([unputTo], answers.want, gateNow)[0].letGo === true,
                    Answers.stale(Answers.letGo([unputTo], answers.want, gateNow), answers.want,
                        gateNow),
                    Answers.keepsWords(false, Answers.asked(gate, true), drew),
                    Answers.keepsWords(false, Answers.asked(want, true), drew)],
                [["Partly"], [], true, [], false, true]);
            // A session that counts each raising says the count with its answers: then the
            // count tells its asks apart, two alike in every word among them, and one it
            // only worded again is the same ask still. His answer names the raising drawn.
            const counted = raised => Object.assign({}, want,
                { answers: Object.assign({}, want.answers, { raised: raised }) });
            const shown = Answers.asked(counted(7), true);
            Expect.same("a want whose session counts its raisings asks by the count alone: the"
                + " same words raised again are another ask, and other words under one raising"
                + " the same; a count that's no number is none",
                [Answers.askMoved(shown, Answers.asksOf(counted(8))),
                    Answers.askMoved(shown, Answers.asksOf(Object.assign({}, counted(7),
                        { said: "Run it?" }))),
                    Answers.askMoved(shown, Answers.asksOf(counted(7))),
                    ["7", null, 0, 1.5, -2].map(none =>
                        Answers.asksOf(counted(none)) === asksNow)],
                [true, false, false, [true, true, true, true, true]]);
            Expect.same("an answer names its want, and the raising drawn where there is one",
                [Answers.naming(shown), Answers.naming(drew),
                    Answers.naming(Answers.asked(counted("7"), true)),
                    Answers.naming(Answers.asked(counted(0), true))],
                [{ want: answers.want, raised: 7 }, { want: answers.want },
                    { want: answers.want }, { want: answers.want }]);
            // An ask of no choices that takes his words says the count of its raising for
            // them to name, under a name of its own (the daemon's wants/own_words.rs): his
            // words name it as a pick names its, and his Return is held by what the ask
            // says, never by that count, which moves where the ask doesn't.
            const wordsAt = raised => Answers.asked(Object.assign({}, want, { answers: {
                want: answers.want, own: true, choices: [], ownRaised: raised } }), true);
            Expect.same("his own words to an ask of no choices name the raising drawn, a count"
                + " alone; a later raising of the same words is the same ask to his Return;"
                + " and an ask that lists a choice names its own count as ever",
                [Answers.naming(wordsAt(7)), ["7", 0, undefined].map(none =>
                    Answers.naming(wordsAt(none))), Answers.askMoved(wordsAt(7),
                    wordsAt(8).says),
                    Answers.naming(Object.assign({}, shown, { ownRaised: 9 })),
                    Answers.naming(Object.assign({}, drew, { ownRaised: 9 }))],
                [{ want: answers.want, raised: 7 }, [{ want: answers.want },
                    { want: answers.want }, { want: answers.want }], false,
                    { want: answers.want, raised: 7 }, { want: answers.want }]);
            // A row that read an ask off its session's presence, as a look raised as a want
            // is, draws it by its id and count: held then to the raising as the Talk's is.
            Expect.same("a row drawing an ask by its id and count is held to that raising, as"
                + " one drawn off the daemon's want; with no count, to the id alone",
                [Answers.drawnAt(answers.want, 7), Answers.drawnAt(answers.want, 7).says
                    === shown.says, Answers.askMoved(Answers.drawnAt(answers.want, 7),
                    Answers.asksOf(counted(8))), Answers.drawnAt(answers.want, "7"),
                    Answers.drawnAt(answers.want, undefined)],
                [{ want: answers.want, raised: 7, says: "{\"raised\":7}" }, true, true,
                    { want: answers.want }, { want: answers.want }]);

            // Whether his words stay to be given back (Agents.qml's answerIn).
            Expect.same("words refused under the same ask stay",
                Answers.keepsWords(false, first, first), true);
            Expect.same("words put go", Answers.keepsWords(true, first, first), false);
            Expect.same("words refused once it asks another go",
                Answers.keepsWords(false, second, first), false);
            Expect.same("words refused once it asks nothing go",
                Answers.keepsWords(false, null, first), false);
            const lost = Answers.put(Answers.said("A", at, "q@1"), false, "it asks something else");
            const lostToo = Answers.put(Answers.said("B", at, "q@1"), false, "", true);
            const meant = Answers.put(Answers.said("C", at, "q@2"), false, "");
            Expect.same("words kept for an ask it no longer asks are let go",
                Answers.stale([lost, lostToo, meant, put], "q@2"), ["A", "B"]);
            Expect.same("as are all kept once it asks nothing",
                Answers.stale([lost, meant], ""), ["A", "C"]);
            // His field keeps what he typed, which a choice's label may not be.
            const typedLow = Answers.put(Answers.said("Yes", at, "q@1", " yes "), false, "");
            Expect.same("words let go are those he typed, not the choice they matched",
                Answers.stale([typedLow], "q@2"), ["yes"]);
            Expect.same("and his own words are their own",
                Answers.said(" both ", at, "q@1").typed, "both");
            const goneOnce = Answers.letGo([lost, meant, put], "q@2");
            Expect.same("once let go, none is let go again, so a later talk in them stays",
                Answers.stale(goneOnce, "q@2"), []);
            Expect.same("letting go keeps them shown, and leaves the rest as they were",
                [goneOnce.length, goneOnce[0].stage, goneOnce[0].letGo, goneOnce[1], goneOnce[2]],
                [3, "failed", true, meant, put]);

            // What the agents daemon's reply says of an answer (Agents.qml's answerWant).
            Expect.same("no reply where it was sent is unheard", Answers.unheard(true, null), true);
            Expect.same("as is the node sent it but never answering (acts.rs)",
                Answers.unheard(true, { error: { code: "unanswered", message: "hung up" } }),
                true);
            Expect.same("never a tell's unheard, which says nothing was sent (tell.rs)",
                Answers.unheard(true, { error: { code: "unheard", message: "no session" } }),
                false);
            Expect.same("a refusal is heard",
                Answers.unheard(true, { error: { code: "unsteered", message: "no node" } }),
                false);
            Expect.same("as is one put", Answers.unheard(true, { steered: {} }), false);
            Expect.same("and none where there was no daemon to send it to",
                Answers.unheard(false, null), false);
            // What that reply made of the answer, each word by its name (Agents.qml's
            // answerWant): one the daemon kept for a session the node couldn't tell just then
            // is held, neither put nor refused, and never read as a steer's answer (the
            // daemon's unreached.rs); one nothing said of is unheard; else it's the node's
            // word, read once as a steer's is (`steered`, Sessions.qml's), put or why not.
            const steers = [];
            const steered = reply => {
                steers.push(reply);
                return reply?.steered?.machine !== undefined;
            };
            const repliedAs = (sent, reply) => Receipts.repliedAs(sent, reply, steered);
            const keptFor = { kept: "WANTE" };
            const refusedFar = { error: { code: "refused", message: "out of reach" } };
            const heldSaid = { put: false, why: "", unheard: false, held: true };
            const unputSaid = { put: false, why: "out of reach", unheard: false, held: false };
            Expect.same("a reply naming whom it's kept for says the daemon holds it, and is"
                + " read as no steer's answer",
                [repliedAs(true, keptFor), steers.length], [heldSaid, 0]);
            Expect.same("a refusal says none held: it's the node's word, read as a steer's",
                [repliedAs(true, refusedFar), steers], [unputSaid, [refusedFar]]);
            Expect.same("nor does one put, which says so",
                [repliedAs(true, { steered: { machine: "skiff" } }), steers.length],
                [{ put: true, why: "", unheard: false, held: false }, 2]);
            Expect.same("no reply where it was sent is unheard, read as no steer's, and none"
                + " where no daemon was there to send it to is not put, as a steer's none is",
                [repliedAs(true, null), steers.length, repliedAs(false, null), steers.length],
                [{ put: false, why: "", unheard: true, held: false }, 2,
                    { put: false, why: "", unheard: false, held: false }, 3]);
            Expect.same("the node never answering is unheard, with what the daemon said of it",
                repliedAs(true, { error: { code: "unanswered", message: "hung up" } }),
                { put: false, why: "hung up", unheard: true, held: false });
            Expect.same("and a reply saying both kept and an error is the error's, held nowhere",
                repliedAs(true, Object.assign({}, keptFor, refusedFar)), unputSaid);
            // That word laid among its session's answers (Agents.qml's answerKept): one the
            // daemon holds stands as sent, the node having said nothing of putting it, the
            // list itself, and its giver is told held by name, never put, refused or unheard.
            // Any other is laid as the node's word is.
            const bothSent = [sentOther, sentTo];
            const heldLaid = Receipts.toldOf(bothSent, sentTo, heldSaid, "Skiff took");
            const unputLaid = Receipts.toldOf(bothSent, sentTo, unputSaid, "Skiff took");
            Expect.same("an answer the daemon holds stands as sent among its session's, and"
                + " its giver is told it's held: not put, not refused, not unheard",
                [heldLaid.kept.map(each => each.stage), heldLaid.kept === bothSent,
                    heldLaid.told, Receipts.toldOf(undefined, sentTo, heldSaid, "").kept],
                [["sent", "sent"], true, heldSaid, undefined]);
            Expect.same("and one the node refused is laid not delivered, its giver told the"
                + " node's word",
                [unputLaid.kept.map(each => [each.stage, each.why]), unputLaid.told],
                [[["sent", ""], ["failed", "out of reach"]], unputSaid]);
            // What the Talk's foot says once its giver is told (Agents.qml's answerIn), in
            // words of this case's own, and whether his words went, or may have, so his
            // field gives none of them back.
            const footWords = { unheardWhy: "{name} may not have it", answerKept: "{label} kept" };
            const footOf = told => Receipts.footOf(told, footWords,
                { name: "Skiff", label: "Yes" });
            const refusedFoot = { put: true, why: "Skiff took nothing", unheard: false,
                refused: true };
            Expect.same("the foot says an answer held is kept, by the choice's label",
                footOf(heldSaid), "Yes kept");
            Expect.same("one refused says why, were it put or not, and nothing kept",
                [footOf(refusedFoot), footOf(Object.assign({}, refusedFoot, { put: false })),
                    footOf({ put: false, why: "", unheard: false, refused: true })],
                ["Skiff took nothing", "Skiff took nothing", ""]);
            Expect.same("one nothing said of says it may not have arrived, by its session",
                footOf(repliedAs(true, null)), "Skiff may not have it");
            Expect.same("one the node didn't put says the node's why, and goes on saying sent"
                + " where the node gave none, as one put does",
                [footOf(unputSaid), footOf(repliedAs(false, null)),
                    footOf({ put: true, why: "", unheard: false })],
                ["out of reach", null, null]);
            Expect.same("his words went where it was put, held or may have arrived, and not"
                + " where the node refused it",
                [{ put: true, why: "", unheard: false }, heldSaid, repliedAs(true, null),
                    unputSaid].map(told => Receipts.went(told)), [true, true, true, false]);

            // Whether an answer goes at all, from any row, asked before it's kept (Agents.qml's
            // answerKept), so a refused one never shows in its Talk as his.
            const refusals = { answerWalked: "{name} is answered only by you",
                answeredAlready: "you answered {name} already" };
            const sentNow = [Answers.said("Yes", new Date(1000).toISOString(), "q@1")];
            const firstTo = { list: [], want: "q@1", nowMs: 2000 };
            const againTo = { list: sentNow, want: "q@1", nowMs: 2000 };
            Expect.same("his first answer to an ask goes",
                Answers.answerRefused(true, firstTo, refusals, "Skiff"), null);
            Expect.same("a walk's is refused before anything else",
                Answers.answerRefused(false, againTo, refusals, "Skiff"),
                "Skiff is answered only by you");
            Expect.same("a second to an ask he answered goes nowhere, For You's choices too",
                Answers.answerRefused(true, againTo, refusals, "Skiff"),
                "you answered Skiff already");
            Expect.same("one to a newer ask goes",
                Answers.answerRefused(true, { list: sentNow, want: "q@2", nowMs: 2000 },
                    refusals, "Skiff"), null);
            Expect.same("one with no words for why still refuses",
                Answers.answerRefused(false, firstTo, {}, "Skiff"), "");
            Expect.same("his own Return's answer goes",
                Answers.walkRefused(true, "{name} is answered only by you", "Skiff"), null);
            Expect.same("a walk's is refused, saying why",
                Answers.walkRefused(false, "{name} is answered only by you", "Skiff"),
                "Skiff is answered only by you");
            Expect.same("as is one where it can't be told whose it is",
                Answers.walkRefused(undefined, "{name}", "Skiff"), "Skiff");

            // His own words to what a session asked, refused for naming a want it asks no
            // more, stood in its Talk not delivered and he typed them again (DM2UB0's ruling
            // of 2026-12-18): one Return on that entry sends them on as a plain line. They
            // are kept as they went only where they are his words and no pick.
            const own = "Partly, keep the old ones";
            const ownSaid = SentOn.saidAs(Answers.said(own, at + 700, answers.want),
                { want: answers.want, other: own });
            const pickSaid = Answers.said("Partly", at + 800, answers.want);
            Expect.same("his own words are kept as they went; a pick keeps none, nor words sent"
                + " beside a choice's value, words that say nothing or what is no text",
                [ownSaid.ownWords, SentOn.saidAs(pickSaid, { value: "partly" }) === pickSaid,
                    SentOn.saidAs(pickSaid, { other: own, value: "partly" }) === pickSaid,
                    SentOn.saidAs(pickSaid, { other: "  " }) === pickSaid,
                    SentOn.saidAs(pickSaid, { other: 7 }) === pickSaid],
                [own, true, true, true, true]);
            // The mark, as the agents daemon says it inside its error (wants/gave_way.rs):
            // the key hangs on that word alone, never on the code a refused pick bears too,
            // nor on the sentence, and a word this shell doesn't know offers nothing.
            const elseNow = "SKIFF asks something else now";
            const refusedFor = by => ({ error: Object.assign({ code: "not-an-ask",
                message: elseNow }, by === undefined ? {} : { refusedBy: by }) });
            Expect.same("the kind of a refusal is its own word where this shell knows it, and"
                + " none for the same code and sentence without it, a word it doesn't know, an"
                + " empty one, what is no text, one said outside the error and no reply",
                [refusedFor("replaced"), refusedFor(undefined), refusedFor("moved"),
                    refusedFor(""), refusedFor(null), refusedFor(["replaced"]),
                    { refusedBy: "replaced" }, null].map(reply => SentOn.refusedBy(reply)),
                ["replaced", "", "", "", "", "", "", ""]);
            Expect.same("what a reply made of an answer says that kind where it's known, and"
                + " bears no word of it where it isn't",
                [repliedAs(true, refusedFor("replaced")), repliedAs(true, refusedFor("moved")),
                    repliedAs(true, refusedFor(undefined))],
                [{ put: false, why: elseNow, unheard: false, held: false, refusedBy: "replaced" },
                    { put: false, why: elseNow, unheard: false, held: false },
                    { put: false, why: elseNow, unheard: false, held: false }]);
            // Laid among its session's answers, such a refusal marks his own words to go on,
            // and nothing else: not a pick, were it marked; not his words refused any other
            // way; not ones its session said it took nothing of, which went as an answer.
            const marked = repliedAs(true, refusedFor("replaced"));
            const laidOf = (one, heard) => Receipts.toldOf([one], one, heard, "").kept[0];
            const offered = laidOf(ownSaid, marked);
            const untakenOwn = Object.assign({}, ownSaid, { stage: "failed", untaken: true,
                why: "took nothing" });
            Expect.same("his own words the daemon refused for naming a want replaced stand not"
                + " delivered and offer their Return; a pick so refused offers none, nor his"
                + " words refused with no such word, nor ones its session took nothing of",
                [[offered.stage, offered.why, offered.goesOn, SentOn.offers(offered)],
                    SentOn.offers(laidOf(pickSaid, marked)),
                    SentOn.offers(laidOf(ownSaid, repliedAs(true, refusedFor(undefined)))),
                    SentOn.offers(laidOf(ownSaid, unputSaid)),
                    SentOn.offers(laidOf(untakenOwn, marked))],
                [["failed", elseNow, true, true], false, false, false, false]);
            // The shell's own refusal before anything went keeps an answer only where its
            // ask was replaced (refusedKept), so it tells that reason from every other, and
            // his own words refused so offer the same Return; a pick doesn't.
            const ownPressed = Object.assign({}, ownSaid, { says: asksNow });
            const offeredHere = SentOn.offeredHere(
                Answers.refusedKept(ownPressed, true, heldTo, "it asked else"));
            const pickHere = SentOn.offeredHere(
                Answers.refusedKept(pressed, true, heldTo, "it asked else"));
            Expect.same("his own words the shell refused for their ask having been replaced"
                + " offer their Return, first among his answers and alone in offering; a pick"
                + " refused so offers none; and a refusal that kept nothing still keeps none",
                [offeredHere.map(each => SentOn.offers(each)),
                    pickHere.map(each => SentOn.offers(each)),
                    SentOn.offeredHere(Answers.refusedKept(ownPressed, false, heldTo, ""))],
                [[true, false], [false, false], null]);
            // What goes is the words alone, as a line typed in a Talk says them: it names no
            // want, no raising, no value and no words of an answer, so it is never the
            // answer to what its session asks now (VV0WMB's term of 2026-12-18).
            Expect.same("the line his words go on as says them whole and nothing else",
                [SentOn.lineOf(own), Object.keys(SentOn.lineOf(own))],
                [{ text: own }, ["text"]]);
            // His Return hands them on once: the entry bears the handing and offers nothing
            // more, whatever comes of it, so a second Return finds nothing to send.
            const handedAt = at + 5000;
            const going = SentOn.handing([offered], offered, handedAt);
            Expect.same("his Return hands on the words the shell holds of that send, whole, the"
                + " entry being handed from then and offering nothing more; a second Return"
                + " hands nothing, nor one on an answer that never offered",
                [going.words, going.list[0].sentOn, SentOn.offers(going.list[0]),
                    SentOn.handing(going.list, offered, handedAt + 1),
                    SentOn.handing([laidOf(pickSaid, marked)], pickSaid, handedAt)],
                [own, { stage: "handing", at: new Date(handedAt).toISOString() }, false,
                    null, null]);
            // What came of it, by the daemon's reply to the steer: put, not known, or
            // refused with its error; none where no daemon was there.
            const unsteered = { code: "unsteered", message: "SKIFF isn't parked on this machine" };
            Expect.same("a handing ends sent where the node says it put it, not known where"
                + " nothing says or the node never answered, and not sent with the error"
                + " that refused it, or with none where no daemon was there",
                [SentOn.endOf(true, { steered: { machine: "skiff" } }), SentOn.endOf(true, null),
                    SentOn.endOf(true, { error: { code: "unanswered", message: "hung up" } }),
                    SentOn.endOf(true, {}), SentOn.endOf(true, { error: unsteered }),
                    SentOn.endOf(false, null)],
                [{ stage: "sent" }, { stage: "unknown" }, { stage: "unknown" },
                    { stage: "unknown" }, { stage: "unsent", error: unsteered },
                    { stage: "unsent", error: null }]);
            const sentOn = SentOn.handed(going.list, offered, { stage: "sent" });
            const unknownOn = SentOn.handed(going.list, offered, { stage: "unknown" });
            const unsentOn = SentOn.handed(going.list, offered,
                { stage: "unsent", why: "isn't parked on this machine" });
            Expect.same("its end is laid on the entry being handed, with when it was handed and"
                + " a refusal's why; no later word moves one already said, and none offers"
                + " its Return again",
                [sentOn[0].sentOn, unknownOn[0].sentOn.stage, unsentOn[0].sentOn,
                    SentOn.handed(sentOn, offered, { stage: "unsent", why: "late" }) === sentOn,
                    [sentOn, unknownOn, unsentOn].map(list => SentOn.offers(list[0])
                        || SentOn.handing(list, offered, handedAt + 9) !== null)],
                [{ stage: "sent", at: new Date(handedAt).toISOString() }, "unknown",
                    { stage: "unsent", at: new Date(handedAt).toISOString(),
                        why: "isn't parked on this machine" }, true, [false, false, false]]);
            // One not known is no end: its session's talks as the daemon serves them say
            // whether the words arrived, and the entry follows them by itself.
            const servedAs = (stage, since, said) => [{ id: "talk-1",
                at: new Date(since).toISOString(), words: said, stage, reply: "",
                why: stage === "failed" ? "its inbox was full" : "" }];
            const cameSent = SentOn.arrived(unknownOn, servedAs("delivered", handedAt + 400, own));
            const cameFailed = SentOn.arrived(unknownOn, servedAs("failed", handedAt + 400, own));
            const cameOther = SentOn.arrived(unknownOn,
                servedAs("delivered", handedAt + 400, "Partly"));
            const cameEarlier = SentOn.arrived(unknownOn,
                servedAs("delivered", handedAt - 60000, own));
            Expect.same("one not known reads sent once its words stand among its session's"
                + " talks served since it was handed, and not sent with that talk's why where"
                + " it failed; other words, or the same served before, turn nothing, and one"
                + " already said sent is moved by no talk",
                [[cameSent.list[0].sentOn.stage, cameSent.turned],
                    [cameFailed.list[0].sentOn.stage, cameFailed.list[0].sentOn.why,
                        cameFailed.turned],
                    [cameOther.list === unknownOn, cameOther.turned],
                    [cameEarlier.list === unknownOn, cameEarlier.turned],
                    SentOn.arrived(sentOn, servedAs("failed", handedAt + 400, own)).list
                        === sentOn],
                [["sent", [{ stage: "sent" }]],
                    ["unsent", "its inbox was full",
                        [{ stage: "unsent", why: "its inbox was full" }]],
                    [true, []], [true, []], true]);
            // How the entry reads, in words of this case's own; the clock is its handing's.
            const onWords = { unsent: "not delivered", sendsOn: "Return here sends it on",
                sendingOn: "sending it on", sentOn: "sent on {clock}",
                handedOn: "handed on {clock} \u00b7 not known", notSentOn: "not sent on",
                sessionEnded: "its session has ended" };
            const clockOf = when => (when === new Date(handedAt).toISOString() ? "03:12" : "?");
            const standsOf = (one, gone) => SentOn.standsOf(one, gone, onWords, clockOf);
            Expect.same("the entry says not delivered, why, and that Return here sends it on;"
                + " that its session has ended where it has, with no key; then being sent on,"
                + " sent on and when, handed on with nothing known, or not sent on and why;"
                + " and any other answer reads as ever",
                [standsOf(offered, false), standsOf(offered, true),
                    standsOf(SentOn.ended([offered], offered)[0], false),
                    SentOn.offers(SentOn.ended([offered], offered)[0]),
                    standsOf(going.list[0], false), standsOf(sentOn[0], false),
                    standsOf(unknownOn[0], true), standsOf(unsentOn[0], false),
                    standsOf(SentOn.handed(going.list, offered, { stage: "unsent" })[0], false),
                    standsOf(laidOf(pickSaid, marked), false),
                    standsOf(laidOf(ownSaid, unputSaid), false)],
                [`not delivered \u00b7 ${elseNow} \u00b7 Return here sends it on`,
                    `not delivered \u00b7 ${elseNow} \u00b7 its session has ended`,
                    `not delivered \u00b7 ${elseNow} \u00b7 its session has ended`, false,
                    "sending it on", "sent on 03:12", "handed on 03:12 \u00b7 not known",
                    "not sent on \u00b7 isn't parked on this machine", "not sent on", null, null]);
            // The journal's line of each end, the first the one the hour counts: none says
            // his words, and a refusal's why comes quoted by whoever hands it.
            Expect.same("the journal says once how his words went on, by how it ended",
                ["sent", "unknown", "unsent"]
                    .map(stage => SentOn.journalled("SKIFF1", stage, "\"why\"")),
                ["launcher: his words to SKIFF1, not sent for another want, went on as a line"
                    + " at his Return",
                    "launcher: his words to SKIFF1, not sent for another want, were handed on"
                    + " as a line at his Return, and nothing said whether they arrived",
                    "launcher: his words to SKIFF1, not sent for another want, were not sent"
                    + " on as a line at his Return: \"why\""]);

            // His words refused where their session isn't heard have no Talk to stand in
            // and the daemon keeps none of them: the shell keeps them beside the address,
            // pins them to the first ask that isn't the one they were typed to, and that
            // ask's row says them as an answer let go is said (DM2UB0, 2026-12-18).
            const typedTo = "SKIFF1 question 2026-12-18T04:00:00Z";
            const replacedBy = "SKIFF1 question 2026-12-18T04:05:00Z";
            const keptAt = Date.parse("2026-12-18T04:06:00Z");
            const keptNow = SentOn.keptUnheard("the port side", "SKIFF1 asks something else now",
                keptAt, typedTo);
            const pinned = SentOn.besideAsk(keptNow, replacedBy);
            Expect.same("words refused unheard pin to the ask that replaced theirs, and no other",
                [keptNow.on, SentOn.besideAsk(keptNow, typedTo) === keptNow,
                    SentOn.besideAsk(keptNow, "") === keptNow, pinned.on,
                    SentOn.besideAsk(pinned, "SKIFF1 question 2026-12-18T05:00:00Z") === pinned,
                    SentOn.besideAsk(null, replacedBy), SentOn.besideAsk(undefined, replacedBy)],
                [null, true, true, replacedBy, true, null, null]);
            const nothingBefore = { side: "", whole: "", words: "", wordsCut: null,
                sameAsk: false, turned: [], changed: { side: "", there: "", whole: "" } };
            const onSaid = { answerRefused: "your answer could not be given: {why}",
                answerRefusedWhole: "given {clock} \u00b7 could not be given: {why}" };
            const rowSays = (kept, known) => SentOn.unheardBefore(nothingBefore, kept, known,
                { said: onSaid, clock: at => `at ${new Date(at).toISOString().slice(11, 16)}` });
            Expect.same("the row of the ask that replaced theirs says them whole, and why",
                rowSays(pinned, replacedBy),
                Object.assign({}, nothingBefore, {
                    side: "your answer could not be given: SKIFF1 asks something else now",
                    whole: "given at 04:06 \u00b7 could not be given: SKIFF1 asks something else"
                        + " now",
                    words: "the port side", wordsCut: false, sameAsk: false, turned: [],
                    here: true }));
            Expect.same("no other ask's row says them, nor one before they are pinned",
                [rowSays(pinned, typedTo), rowSays(pinned, "SKIFF1 question 2026-12-18T05:00:00Z"),
                    rowSays(keptNow, replacedBy), rowSays(null, replacedBy)]
                    .map(before => before === nothingBefore),
                [true, true, true, true]);
            // Kept among his drafts under a key no field opens by, read back as written;
            // what isn't one of these is no words of his.
            Expect.same("kept words are read back from their draft as they were kept",
                [SentOn.keptKey("skiff1"), SentOn.keptRead(SentOn.keptText(pinned)),
                    SentOn.keptText(null), SentOn.keptRead(""), SentOn.keptRead("the port side"),
                    SentOn.keptRead(JSON.stringify({ words: "", why: "", at: 1, typedTo: "",
                        on: null })),
                    SentOn.keptRead(JSON.stringify({ words: "w", why: "", typedTo: "",
                        on: null }))],
                ["refused-unheard:SKIFF1", pinned, "", null, null, null, null]);
            // A second refusal while the first are kept: both, the earlier above the later
            // on lines of their own, and all else the later's, pinned to nothing yet.
            const laterNow = SentOn.keptUnheard("or the starboard", "why later", keptAt + 9,
                typedTo);
            Expect.same("words refused again are kept with the earlier, each on its own line",
                [SentOn.keptWith(null, laterNow) === laterNow,
                    SentOn.keptWith(undefined, laterNow) === laterNow,
                    SentOn.keptWith(pinned, laterNow)],
                [true, true, { words: "the port side\nor the starboard", why: "why later",
                    at: keptAt + 9, typedTo: typedTo, on: null }]);
            // A week passes over them as over every draft of his (Drafts.js): the shell's
            // start finds the address of each by its key, and the journal counts it.
            Expect.same("a draft's key names the address kept words stand beside, and no other",
                [SentOn.keptAddress(SentOn.keptKey("skiff1")), SentOn.keptAddress("SKIFF1"),
                    SentOn.keptAddress("verb:on:waiting:own:on:waiting:want:SKIFF1")],
                ["SKIFF1", "", ""]);
            Expect.same("the journal says kept words aged out with no answer, never the words",
                SentOn.agedSaid("SKIFF1"),
                "launcher: his words to SKIFF1, kept beside its row from a refusal unheard,"
                    + " aged out at seven days with no answer given there");
            Expect.same("the journal says his words were kept beside its row, never the words",
                SentOn.keptSaid("SKIFF1"),
                "launcher: his words to SKIFF1, refused unheard for another want, were kept"
                    + " beside its row");

            // What the top rows' Talk to It does (Agents.qml's topTalk).
            Expect.same("on the void it opens the talk line",
                Answers.topTalkAct(true, true), "line");
            Expect.same("on one asking what he can answer here it answers",
                Answers.topTalkAct(false, true), "answer");
            Expect.same("else it talks", [Answers.topTalkAct(false, false),
                Answers.topTalkAct(undefined, undefined)], ["talk", "talk"]);
            Qt.exit(0);
        } catch (error) {
            Expect.fail(error.message);
        }
    }
}
