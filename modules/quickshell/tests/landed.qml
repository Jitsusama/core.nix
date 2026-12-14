// What Agents' Landed says at its own row's side and at each landing's, and
// which landing he's on, run in Qt's own JavaScript engine, the one the
// shell runs it in. The `the-launcher-says-how-each-landing-stands` check
// copies modules/quickshell/launcher/Landed.js beside this file, with the
// launcher's words, and runs `qml -platform offscreen landed.qml`. Which
// landings are listed, whose each is, each one's drawer and the ask that
// takes a review back are the agents daemon's (modules/agents/src/landed.rs
// and approval.rs), proven in its crate.
import QtQuick
import "Landed.js" as Landed
import "Beside.js" as Beside

QtObject {
    // A case that throws is one more failure, so qml ends and says it.
    Component.onCompleted: {
        const failures = [];
        try {
            cases(failures);
        } catch (error) {
            failures.push(`a case threw: ${error}`);
        }
        for (const failure of failures)
            console.warn(`FAIL ${failure}`);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }

    function cases(failures) {
        // Landed's row says at its right how many landed today, never
        // how many are to read, which For You alone counts.
        const standing = { today: "{count} today", none: "none today" };
        const stood = [5, 0].map(today => Landed.stands(today, standing));
        if (JSON.stringify(stood) !== JSON.stringify(["5 today", "none today"]))
            failures.push(`Landed stands: ${JSON.stringify(stood)}`);
        // Its row's side is when it landed, its time today and its day
        // before.
        const landedSaid = {
            clock: at => new Date(at).toISOString().slice(11, 16),
            day: at => at < Date.parse("2026-11-07T00:00:00Z") ? "yesterday" : ""
        };
        // Its row's side is worked out once for each moment a day, since
        // Landed lists over a thousand landings at every opening, and anew
        // once the day turns, when today's may read as yesterday.
        let worked = 0;
        const counted = Object.assign({}, landedSaid, { day: at => {
            worked += 1;
            return landedSaid.day(at);
        } });
        const landedSides = { day: "", sides: {} };
        const sided = ["2026-11-07T11:19:00Z", "2026-11-07T11:19:00Z", "2026-11-06T09:00:00Z", ""]
            .map(at => Landed.landedSide(landedSides, at, "2026-11-07", counted)).join(" | ");
        if (sided !== "11:19 | 11:19 | yesterday | " || worked !== 2)
            failures.push(`a landing's side, worked ${worked} times: "${sided}"`);
        Landed.landedSide(landedSides, "2026-11-07T11:19:00Z", "2026-11-08", counted);
        if (worked !== 3)
            failures.push(`a landing's side kept past its day: worked ${worked} times`);
        const going = [{ at: "2026-11-07T11:19:00Z", saying: "replying" },
            { at: "2026-11-07T11:19:00Z", saying: "" }, { at: "2026-11-07T11:19:00Z" }]
            .map(one => Landed.sideOf(one, landedSides, "2026-11-07", counted)).join(" | ");
        if (going !== "replying | 11:19 | 11:19")
            failures.push(`a landing's side while Joel's words go: "${going}"`);
        // The landing he's on is the one whose drawer is out, or else the
        // one whose step he stands in, so a step into it reads nothing.
        const inFold = [{ row: { key: "fold" } }];
        const inStep = inFold.concat([{ row: { key: "row", readsLanding: "a" } }]);
        const onNow = [[{ readsLanding: "a" }, []], [null, inStep], [{ readsLanding: "b" }, inStep],
            [{ key: "other" }, inFold], [null, inFold], [null, []]]
            .map(([drawn, steps]) => Landed.on(drawn, steps)).join(" | ");
        if (onNow !== "a | a | b |  |  | ")
            failures.push(`the landing he's on, by its drawer or its step: "${onNow}"`);
        approvals(failures, Object.assign({}, landedSaid, { approval: launchersWords() }));
    }

    // Landed's words as the launcher's vocabulary holds them, so a word a
    // side needs and the vocabulary doesn't name fails here.
    function launchersWords() {
        const things = Beside.json(Qt.resolvedUrl("words.json")).things;
        return things.find(thing => thing.id === "agents:landed")?.said ?? {};
    }

    // A review a session approved for him says at its row's side how it
    // stands once that is other than approved, each in the vocabulary's own
    // words; its record carries the ask that takes it back, and a refusal
    // to send that is told in the daemon's words.
    function approvals(failures, said) {
        const words = said.approval;
        const needed = ["withdrawn", "notWithdrawn", "notWithdrawnUnsaid", "unsent",
            "unwritten", "unanswered"]
            .filter(word => String(words[word] ?? "") === "");
        if (needed.length > 0)
            failures.push(`the vocabulary names each word a review's side says: ${needed} unnamed`);
        const whyless = ["notWithdrawn", "unsent"]
            .filter(word => !String(words[word] ?? "").includes("{why}"));
        if (whyless.length > 0)
            failures.push(`each word that tells a why has its place for it: ${whyless} have none`);
        const ask = { ask: "withdraw-review", landing: "s core.nix#7 at" };
        const taken = { at: 5, taken: true };
        const stands = [
            ["approved, and it can be taken back", { approval: { withdraw: ask } }, "11:19"],
            ["a landing that approved nothing", {}, "11:19"],
            ["an approval that is no record", { approval: "yes" }, "11:19"],
            ["taken back", { approval: { withdrawn: taken } }, words.withdrawn],
            ["approved, with no ask its session could be sent now", { approval: {} }, "11:19"],
            ["said ended, which the daemon serves of no session", { approval: { ended: true } },
                "11:19"],
            ["refused in the host's words, a $& among them",
                { approval: { withdraw: ask, withdrawn: { at: 5, taken: false, why: "$& no" } } },
                String(words.notWithdrawn).replace("{why}", () => "$& no")],
            ["refused in no words",
                { approval: { withdraw: ask, withdrawn: { at: 5, taken: false, why: "" } } },
                words.notWithdrawnUnsaid],
            ["his words on it going, whatever it approved",
                { saying: "replying", approval: { withdrawn: taken } }, "replying"]
        ];
        const sides = { day: "", sides: {} };
        for (const [which, more, wanted] of stands) {
            const one = Object.assign({ at: "2026-11-07T11:19:00Z" }, more);
            const side = Landed.sideOf(one, sides, "2026-11-07", said);
            if (side !== wanted || side === "")
                failures.push(`a review's side, ${which}: "${side}", not "${wanted}"`);
        }
        const asks = [{ approval: { withdraw: ask } }, { approval: { withdraw: "withdraw" } },
            { approval: { withdraw: {} } }, { approval: { ended: true } }, {}, undefined]
            .map(one => Landed.withdrawOf(one));
        if (asks[0] !== ask || asks.slice(1).some(other => other !== null))
            failures.push(`the ask a record carries, whole or none: ${JSON.stringify(asks)}`);
        const doings = [[{ approval: { withdraw: ask } }, true],
            [{ approval: { withdraw: ask } }, false], [{ approval: { withdraw: ask } }, undefined],
            [{}, true], [{ approval: { ended: true } }, false]]
            .map(([one, own]) => Landed.withdrawal(one, own, "only at his own Return"));
        const refused = JSON.stringify({ refused: "only at his own Return" });
        if (doings[0]?.ask !== ask || JSON.stringify(doings[1]) !== refused
            || JSON.stringify(doings[2]) !== refused || doings[3] !== null || doings[4] !== null)
            failures.push(`his Withdraw sends the ask only at his own Return: ${
                JSON.stringify(doings)}`);
        const why = "the review on core.nix#7 was taken back already, so $& was sent";
        const silent = "the node didn't answer: it took too long";
        const unsent = reason => String(words.unsent).split("{why}").join(reason);
        const answers = [[{ steered: { machine: "skiff" } }, ""],
            [{ error: { code: "unsteered", message: why } }, unsent(why)],
            [{ error: { code: "unsteered" } }, unsent("unsteered")],
            [{ error: { code: "unanswered", message: silent } }, silent],
            [{ error: { code: "refused", message: silent } }, silent],
            [{ error: { message: silent } }, silent], [{ error: silent }, silent],
            [{ error: { code: "unreached" } }, "unreached"], [{ error: {} }, null],
            [{ error: true }, null], [{}, null], [{ steered: null }, null],
            [{ steered: true }, null], [{ ok: true }, null], [null, null], [undefined, null],
            [{ steered: {} }, null], [{ steered: { machine: "" } }, null],
            [{ steered: { machine: "skiff" }, error: { message: silent } }, silent]];
        // Shown so that null, undefined and no words read apart, in the case and its line.
        const shown = one => one === undefined ? "undefined" : JSON.stringify(one);
        const wrong = answers
            .map(([answer, wants]) => [answer, shown(Landed.unsentOf(answer, words)), shown(wants)])
            .filter(([, told, wants]) => told !== wants)
            .map(([answer, told, wants]) => `${shown(answer)} told ${told}, not ${wants}`);
        if (wrong.length > 0)
            failures.push(`only an answer naming the machine it was steered to is told as ${
                ""}sent, only what the daemon itself refused as not sent, with why, any ${
                ""}other error in its own words or its code, and one that says none of ${
                ""}these as not known: ${wrong.join("; ")}`);
        const bare = Landed.unsentOf({ error: { code: "unsteered", message: why } }, {});
        if (bare !== why)
            failures.push(`a refusal is told in its own words where the vocabulary has no ${
                ""}sentence for it, never as nothing: ${shown(bare)}`);
        const went = { steered: { machine: "skiff" } };
        const feet = [[false, went, words.unwritten], [undefined, null, words.unwritten],
            [true, null, words.unanswered], [true, {}, words.unanswered], [true, went, ""],
            [true, { error: { message: silent } }, silent]]
            .map(([wrote, answer, wants]) => [Landed.footOf(wrote, answer, words), wants])
            .filter(([foot, wants]) => foot !== wants)
            .map(([foot, wants]) => `${shown(foot)}, not ${shown(wants)}`);
        const wordless = [Landed.footOf(false, went, {}), Landed.footOf(true, null, {})];
        if (feet.length > 0 || wordless[0] !== "" || wordless[1] !== "")
            failures.push(`the foot says a Withdraw never written wasn't sent, one whose ${
                ""}answer leaves nothing known got none, and nothing of one sent, or where ${
                ""}the vocabulary has no sentence: ${feet.join("; ")}; wordless ${wordless}`);
        const wires = [{ wire: {} }, { wire: null }, {}, null, undefined]
            .map(daemon => Landed.written(daemon));
        if (wires[0] !== true || wires.slice(1).some(other => other !== false))
            failures.push(`an ask is written only to a daemon that holds a wire: ${wires}`);
    }
}
