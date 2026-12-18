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
        approvals(failures, Object.assign({}, landedSaid, { approval: launchersWords() }));
        posts(failures);
    }

    // The words for what a post made in his name went on, as its record
    // says it: a phrase of its own for each word a record has held, saying
    // that word and a piece of each ground the bare word stands for, each
    // whole, so a ground dropped, a phrase copied over its neighbour or
    // one put back as it read before fails here. Held by one word and one
    // piece each, a typed word's phrase passed with its weaker ground cut
    // off, and a list's with the change being his gone (a council,
    // 2026-12-14). What is held is those pieces, not the sentence: a
    // phrase reworded around them passes.
    //
    // The five are the record's history: the harness's gate writes own,
    // list, line and start today (harness/lib/core/review/posting/
    // posted.ts), and word is what an older road wrote, which nothing
    // prunes. A list is also what it writes where nothing was kept. A
    // sixth reads as unknown, which is the way it's meant to fail, and a
    // phrase added for one fails here until this case holds it. A start
    // folds one he asked and one a cell vouched for, since the landing a
    // session says keeps the bare word alone (its sayPosted, in
    // harness/extensions/review-integration/tools/posted-said.ts).
    //
    // Nothing in the launcher reads them. What reads them, the agents
    // daemon serving the word (modules/agents/src/posted.rs), is to pick
    // among the five by a list of its own, never by a key made of the
    // record's word, to leave no double quote mark in a word it quotes,
    // since one would end the quotation early, and to fill the place
    // once, so a brace in the word fills nothing.
    function posts(failures) {
        const said = launchersWords();
        const phrase = key => String(said[key] ?? "");
        const keyOf = word => `posted${word[0].toUpperCase()}${word.slice(1)}`;
        // Whether a phrase says a piece whole: a letter, a figure or a
        // hyphen at either end makes it part of another word.
        const whole = (found, piece) =>
            new RegExp(`(^|[^\\w-])${piece}($|[^\\w-])`).test(found);
        const grounds = {
            own: ["your own"],
            list: ["yours", "posting list", "no reason kept"],
            line: ["taken as yours", "came from"],
            start: ["node says", "asked for", "cell"],
            word: ["type", "started on"]
        };
        const words = Object.keys(grounds);
        for (const word of words) {
            const found = phrase(keyOf(word));
            if (found === "") {
                failures.push(`a word a post's record says has no phrase: ${keyOf(word)}`);
                continue;
            }
            for (const piece of [word].concat(grounds[word])) {
                if (!whole(found, piece))
                    failures.push(`${keyOf(word)} doesn't say "${piece}" whole: "${found}"`);
            }
            if (found.includes("{"))
                failures.push(`${keyOf(word)} has a place to fill: "${found}"`);
        }
        const keys = words.map(keyOf).concat(["postedUnknown", "postedUnshown"]);
        // The vocabulary holds these seven and no other, so a phrase added
        // for a sixth word is held here or fails.
        const kept = Object.keys(said).filter(key => key.startsWith("posted")).sort();
        if (JSON.stringify(kept) !== JSON.stringify(keys.slice().sort()))
            failures.push(`a post's phrases are the seven this case holds: ${kept}`);
        // None holds another, whole or with words added: a neighbour's
        // phrase with one word more passed as its own.
        for (const key of keys) {
            const holds = keys.filter(other => other !== key && phrase(other) !== ""
                && phrase(key).includes(phrase(other)));
            if (holds.length > 0)
                failures.push(`each of a post's phrases is its own: ${key} holds ${holds}`);
        }
        // A word with no phrase is quoted last and once, after words that
        // say the launcher has none, and one that can't be shown opens with
        // those same words and then says so, with no place to fill. Neither
        // names one of the five, since every word the launcher doesn't
        // know reads by them: cut to the bare quoted word, the record's
        // text stood alone as the reason, and reworded to a known ground,
        // a forged word read as that ground, and each case passed.
        const unknown = phrase("postedUnknown");
        const lead = unknown.endsWith("\"{word}\"")
            ? unknown.slice(0, -8).replace(/[^\w]+$/, "") : "";
        const quoted = lead !== "" && unknown.indexOf("{") === unknown.lastIndexOf("{");
        const names = text => words.filter(word => whole(text, word));
        const sound = quoted && whole(lead, "no words") && names(lead).length === 0;
        if (!quoted)
            failures.push("a record's word with no phrase is quoted last, and once, after the"
                + ` launcher's own words: "${unknown}"`);
        else if (!whole(lead, "no words"))
            failures.push(`a record's word with no phrase is said to have none: "${unknown}"`);
        const unshown = phrase("postedUnshown");
        // Held against the unknown phrase's opening, so only where that
        // phrase is sound: its own fault is said once, in its own name.
        if (sound && (!unshown.startsWith(lead) || unshown.length === lead.length))
            failures.push("a word that can't be shown opens as an unknown one does, and says"
                + ` more: "${unshown}"`);
        if (!whole(unshown, "couldn't show") || unshown.includes("{"))
            failures.push("a word that can't be shown is said so, with no place to fill:"
                + ` "${unshown}"`);
        for (const [key, text] of [["postedUnknown", lead], ["postedUnshown", unshown]]) {
            if (names(text).length > 0)
                failures.push(`${key} names a word a record says, ${names(text)}: "${text}"`);
        }
        // The reason's name says it is the record's, which is all that
        // marks a known word as a claim, so it is held whole: any name
        // with Recorded in it passed, one reading as a place among them.
        const things = Beside.json(Qt.resolvedUrl("words.json")).things;
        const nameOf = id => String(things.find(thing => thing.id === id)?.name ?? "");
        if (nameOf("agents:posted-on") !== "Recorded Reason")
            failures.push("a post's reason is named as the record's reason: "
                + `"${nameOf("agents:posted-on")}"`);
        if (nameOf("agents:posted-count") === "")
            failures.push("the count a post's drawer leads with has a name: it has none");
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
        const silent = "the node didn't answer: Resource temporarily unavailable (os error 11)";
        const unsent = reason => String(words.unsent).split("{why}").join(reason);
        const answers = [[{ steered: { machine: "skiff" } }, ""],
            [{ error: { code: "unsteered", message: why } }, unsent(why)],
            [{ error: { code: "unsteered" } }, unsent("unsteered")],
            [{ error: { code: "unanswered", message: silent } }, null],
            [{ steered: { machine: true } }, null], [{ steered: { machine: 7 } }, null],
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
            [true, { error: { message: silent } }, silent], [1, went, words.unwritten],
            ["yes", went, words.unwritten],
            [true, { error: { code: "unsteered", message: why } }, unsent(why)],
            [true, { error: { code: "unanswered", message: silent } }, words.unanswered]]
            .map(([wrote, answer, wants]) => [[wrote, answer],
                Landed.footOf(wrote, answer, words), wants])
            .filter(([, foot, wants]) => foot !== wants)
            .map(([given, foot, wants]) => `${shown(given)} said ${shown(foot)}, not ${
                shown(wants)}`);
        const wordless = [Landed.footOf(false, went, {}), Landed.footOf(true, null, {})];
        if (feet.length > 0 || wordless[0] !== "" || wordless[1] !== "")
            failures.push(`the foot says a Withdraw never written wasn't sent, one whose ${
                ""}answer leaves nothing known got none, and nothing of one sent, or where ${
                ""}the vocabulary has no sentence: ${feet.join("; ")}; wordless ${wordless}`);
        const names = [[{ name: "Approved tide#12", what: "other" }, "Approved tide#12"],
            [{ what: "Approved tide#12" }, "Approved tide#12"],
            [{ name: "one\nlauncher: a Withdraw was sent" }, "one launcher: a Withdraw was sent"],
            [{ name: "one\r\ntwo" }, "one two"], [{ name: "one\u2028two" }, "one two"],
            [{ name: "one\u2029two" }, "one two"], [{ name: "one\rtwo" }, "one two"],
            [{ name: "a\tb\u202ec\u200bd\u001b[2Je\u0085f\u00adg\u2066h\ufeffi" },
                "a b c d [2Je f g h i"],
            [{ name: "tide#\u061c12 a\u{e0041}b \u3164c \u007fd" }, "tide# 12 a b c d"],
            [{ name: "say \"this\": it" }, "say 'this': it"],
            [{ name: "caf\u00e9 \u2013 don\u2019t\u2026 ~!" },
                "caf\u00e9 \u2013 don\u2019t\u2026 ~!"],
            [{ name: "say \u201cthis\u201d \u00abthat\u00bb \u201eso\u201f" },
                "say 'this' 'that' 'so'"],
            [{ name: `\u00a0a\u00a1b\u024fc\u0250d\u05d0e\u0301f\u200cg${
                ""}\u200dh\u2010i\u2027j\u007ek` },
                "a\u00a1b\u024fc d e f g h\u2010i\u2027j~k"],
            [{ name: "a\u009fb\u2028c\u2029d\u200fe\u202af\u1f60g" }, "a b c d e f g"],
            [{ name: "x".repeat(80) }, "x".repeat(80)],
            [{ name: "x".repeat(200) }, `${"x".repeat(79)}\u2026`],
            [{ name: `${"x".repeat(78)} yz` }, `${"x".repeat(78)}\u2026`],
            [{ name: "y".repeat(400) }, `${"y".repeat(79)}\u2026`],
            [{ name: `short${" ".repeat(400)}tail` }, "short\u2026"],
            [{ name: `${" ".repeat(400)}late`, what: "other" }, "other"],
            [{ name: `x${"\u{1f600}".repeat(100)}` }, "x"],
            [{ name: "\u{1f600}".repeat(100), what: "Approved" }, "Approved"],
            [{ name: `${" ".repeat(80)}late`, what: "other" }, "late"],
            [{ name: "\nreal" }, "real"], [{ name: 7, what: "\u200b", ref: "tide#7 review" },
                "tide#7 review"], [{}, "Withdraw"], [null, "Withdraw"],
            [{ name: "\u200b", what: "\u0434\u0430", ref: "\u4e2d" }, "Withdraw"]]
            .map(([one, wants]) => [one, Landed.named(one, "Withdraw"), wants])
            .filter(([, name, wants]) => name !== wants)
            .map(([one, name, wants]) => `${shown(one)} named ${shown(name)}, not ${
                shown(wants)}`);
        if (names.length > 0)
            failures.push(`a Withdraw's lines name its landing by at most 80 plain letters ${
                ""}on one line, dots where cut, its name, else what landed, else its ref, ${
                ""}else the launcher's own word: ${names.join("; ")}`);
        if (Landed.named({}) !== "")
            failures.push(`a landing with no name and no word given for it is named by ${
                ""}nothing: ${shown(Landed.named({}))}`);
        const opening = "launcher: a Withdraw on \"tide#12\" ";
        const row = "its row in Landed says how it stands once its session answers";
        const lines = [[false, went, `${opening}wasn't sent, the agents daemon not being ${
            ""}connected: Withdraw on its row sends it once that daemon answers again`],
            [undefined, null, `${opening}wasn't sent, the agents daemon not being ${
                ""}connected: Withdraw on its row sends it once that daemon answers again`],
            [true, { error: { code: "unanswered", message: "it \"hung\"\nup" } },
                `${opening}was sent to its node, which gave the agents daemon no answer ${
                    ""}("it 'hung' up"), so whether the review was taken back isn't ${
                    ""}known: ${row}, and Withdraw there, while its row offers it, sends ${
                    ""}it again`],
            [true, null, `${opening}got no answer from the agents daemon that says it was ${
                ""}sent or why not, so whether the review was taken back isn't known: ${row}`],
            [true, {}, `${opening}got no answer from the agents daemon that says it was ${
                ""}sent or why not, so whether the review was taken back isn't known: ${row}`],
            [true, went, ""], [true, { error: { code: "unsteered", message: why } }, ""],
            [true, { error: { message: silent } }, ""]]
            .map(([wrote, answer, wants]) => [[wrote, answer],
                Landed.journalled("tide#12", wrote, answer, words), wants])
            .filter(([, line, wants]) => line !== wants)
            .map(([given, line, wants]) => `${shown(given)} journalled ${shown(line)}, not ${
                shown(wants)}`);
        if (lines.length > 0)
            failures.push(`the journal gets one line of a Withdraw never written, of one ${
                ""}its node didn't answer and of one not known, and none of one sent or ${
                ""}refused: ${lines.join("; ")}`);
        // A backslash is plain, so `named` and `unheard` leave it: said between quotes as it
        // came, one at a name's end read as escaping the quote that closes it.
        const slashed = Landed.journalled("tide\\", true,
            { error: { code: "unanswered", message: "gone\\" } }, words);
        if (!slashed.startsWith("launcher: a Withdraw on \"tide\\\\\" was sent")
            || !slashed.includes("(\"gone\\\\\"), so whether"))
            failures.push(`a backslash in a landing's name or in the daemon's words is ${
                ""}escaped, so neither string runs past the quote that closes it: ${
                shown(slashed)}`);
        const unheard = [[{ error: { code: "unanswered", message: silent } }, silent],
            [{ error: { code: "unanswered", message: "it \"hung\"\nup" } }, "it 'hung' up"],
            [{ error: { code: "unanswered", message: "y".repeat(300) } },
                `${"y".repeat(199)}\u2026`],
            [{ error: { code: "unanswered" } }, ""],
            [{ error: { code: "unsteered", message: silent } }, null],
            [{ error: silent }, null], [went, null], [{}, null], [null, null]]
            .map(([answer, wants]) => [answer, Landed.unheard(answer), wants])
            .filter(([, told, wants]) => told !== wants)
            .map(([answer, told, wants]) => `${shown(answer)} gave ${shown(told)}, not ${
                shown(wants)}`);
        if (unheard.length > 0)
            failures.push(`only an ask the daemon sent and its node didn't answer has words ${
                ""}for the journal, those the daemon gave, as a line may quote them: ${
                unheard.join("; ")}`);
        const wires = [{ wire: {} }, { wire: null }, {}, null, undefined]
            .map(daemon => Landed.written(daemon));
        if (wires[0] !== true || wires.slice(1).some(other => other !== false))
            failures.push(`an ask is written only to a daemon that holds a wire: ${wires}`);
        toTry(failures);
    }

    // The daemon's records as the launcher holds them, by key: a landing's, and the `try`
    // that says it waits in For You or was read there (modules/agents/src/landed.rs).
    function landing(key, order, fields) {
        return { kind: "landed", key, order, landed: Object.assign({ key, what: key }, fields) };
    }
    function trying(landed, order, read) {
        return { kind: "try", key: `try:${landed}`, order, try: { landing: landed, read } };
    }

    // What For You holds of the landings is the daemon's `try` records and nothing a
    // landing's own record says, so one its sender took back before he read it, which the
    // daemon serves no `try` for, is in To Try nowhere and in no count of it; and once he
    // has read it in Landed, when the daemon serves its `try` with that time, it is one line
    // of History and still no row of To Try (DM2UB0, 2026-12-17).
    function toTry(failures) {
        const shown = value => JSON.stringify(value);
        const ordered = served => served.slice().sort((one, other) => one.order - other.order);
        const readAt = Date.parse("2026-12-17T03:00:00Z");
        const tookBack = Date.parse("2026-12-17T02:26:08Z");
        // The records by key, as Daemon.qml holds them.
        const heldBy = records => Object.assign({},
            ...records.map(one => ({ [one.key]: one })));
        const held = withdrawn => heldBy([
            landing("landed:waits", 3, { read: null }), trying("landed:waits", 2, null),
            landing("landed:was-read", 2, { read: readAt }), trying("landed:was-read", 1, readAt),
            trying("landed:gone", 4, null)
        ].concat(withdrawn));
        const sifted = records => {
            const each = Landed.sifted(Landed.tries(records, ordered));
            return [each.waiting.map(one => one?.key ?? null),
                each.read.map(tried => [tried.one?.key ?? null, tried.read])];
        };
        const others = [["landed:waits"], [["landed:was-read", readAt]]];
        const unread = sifted(held([landing("landed:taken-back", 1,
            { read: null, withdrawn: tookBack })]));
        if (shown(unread) !== shown(others))
            failures.push(`a landing taken back unread, served with no try, is in To Try and ${
                ""}History nowhere, and the others stand in the order served, one whose ${
                ""}landing isn't held left out: gave ${shown(unread)}, meant ${shown(others)}`);
        const read = sifted(held([landing("landed:taken-back", 1,
            { read: readAt, withdrawn: tookBack }), trying("landed:taken-back", 0, readAt)]));
        const meant = [others[0], [["landed:taken-back", readAt]].concat(others[1])];
        if (shown(read) !== shown(meant))
            failures.push(`a landing taken back and read since is one line of History and no ${
                ""}row of To Try: gave ${shown(read)}, meant ${shown(meant)}`);
        // A page's row of a landing steps to it by its own key (the seam's
        // `landing/<key>`): found in Agents' place, which holds the last day's, else in
        // the day he is in, and nowhere else, so an older one's row holds no step.
        const key = "s-tide01 kelp#41 2026-12-14T11:10:00Z";
        const near = landing(`landed:agents:${key}`, 1, { key });
        const older = landing("landed:2026-11-07:s-tide01 kelp#12", 1, { key: "s-tide01 kelp#12" });
        const found = [Landed.recordOf(key, heldBy([near]), {}),
            Landed.recordOf("s-tide01 kelp#12", heldBy([near]), heldBy([older])),
            Landed.recordOf("s-tide01 kelp#12", heldBy([near]), {}),
            Landed.recordOf(key, {}, heldBy([trying("landed:x", 1, null)]))];
        const places = found.map(one => one === null ? null
            : [one.landed.key, Landed.ofOwnPlace(one)]);
        const where = [[key, true], ["s-tide01 kelp#12", false], null, null];
        if (shown(places) !== shown(where))
            failures.push(`a landing is found by its own key in Agents' place, else in the ${
                ""}day he is in, and not where neither holds it: gave ${shown(places)}`);
        const odd = sifted(heldBy([landing("landed:odd", 1, { read: null }),
            trying("landed:odd", 1, undefined)]));
        if (shown(odd) !== shown([[], []]))
            failures.push(`a try that says neither that it waits nor when it was read is in ${
                ""}neither: gave ${shown(odd)}`);
    }
}
