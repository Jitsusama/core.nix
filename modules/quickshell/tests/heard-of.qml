// What the shell makes of a session this machine only hears of: which acts its row
// offers, what is said of words kept from going to it, and when what it asks next
// rings, run in Qt's own JavaScript engine, the one the shell runs it in. The
// `a-far-session-loses-no-words` check copies modules/quickshell/HeardOf.js, what it
// imports, tests/lib/Expect.js and Beside.js and the launcher's vocabulary beside this
// file and runs it offscreen.
import QtQuick
import "Beside.js" as Beside
import "Expect.js" as Expect
import "HeardOf.js" as HeardOf
import "WantRaisings.js" as WantRaisings

QtObject {
    // A case that doesn't hold throws, and ends the test as a failure.
    Component.onCompleted: {
        try {
            offered();
            laidBack();
            refused();
            stands();
            rings();
            next();
            Qt.exit(0);
        } catch (error) {
            Expect.fail(error.message ?? String(error));
        }
    }

    // When the shell began, and moments before and after it.
    readonly property real began: Date.parse("2026-12-18T09:00:00.000Z")
    readonly property string before: "2026-12-18T08:00:00.000Z"
    readonly property string after: "2026-12-18T09:30:00.000Z"

    // A thing SKIFF asks from kestrel, raised at `since`, reached here at `reached`.
    function far(since, reached, more) {
        return Object.assign({ address: "SKIFF", wants: "question", since,
            known: `SKIFF question@${since} raised:1`, relayedFrom: "kestrel",
            reachedHere: reached, answers: { raised: 1 } }, more ?? {});
    }

    function offered() {
        Expect.same("the machine a session only heard of lives on is its presence's word",
            [HeardOf.livesOn({ relayedFrom: "kestrel" }), HeardOf.livesOn({}),
                HeardOf.livesOn(null), HeardOf.livesOn({ relayedFrom: 7 }),
                HeardOf.livesOn({ relayedFrom: " kes\ntrel " }),
                HeardOf.livesOn({ relayedFrom: "k".repeat(90) }).length],
            ["kestrel", "", "", "", "kes trel", 64]);
        const ids = ["switch", "answer", "talk", "map", "pause", "resume", "park", "wake",
            "carry", "stop", "close", "details", "more", "favourite"];
        Expect.same("such a session is offered no act that steers it, Talk among them",
            ids.filter(id => HeardOf.offers("kestrel", id)),
            ["switch", "map", "details", "more", "favourite"]);
        Expect.same("any other session is offered every act",
            ids.filter(id => HeardOf.offers("", id)), ids);
        Expect.same("while its row isn't held the shell lists Go To alone, and only with "
            + "a window to open", [HeardOf.acts(true), HeardOf.acts(false)], [["switch"], []]);
    }

    // What the vocabulary says of a thing, by its id.
    function worded(id) {
        return Beside.json(Qt.resolvedUrl("words.json")).things.find(thing => thing.id === id);
    }

    function laidBack() {
        const said = worded("agents:machine").said;
        // Each sentence is true only beside what it says: Go To is named where the row
        // offers it and nowhere else, by the name its act wears, and words are said to
        // be kept only where a field kept them (Y2YBTS's terms, 2026-12-18).
        const goTo = worded("verb:agent:switch").name;
        Expect.same("on a row that offers Go To, words kept from going are said kept, then "
            + "where their session lives, then that Go To opens it",
            HeardOf.stays(said, "SKIFF", "kestrel", HeardOf.acts(true)),
            `your words are kept \u00b7 SKIFF lives on kestrel \u00b7 ${goTo} opens it`);
        Expect.same("on a row that offers none, no Go To is said",
            [HeardOf.acts(false), ["map"], undefined]
                .map(ids => HeardOf.stays(said, "SKIFF", "kestrel", ids)),
            Array(3).fill("your words are kept \u00b7 SKIFF lives on kestrel"));
        Expect.same("what he must read comes first, since a row's say gives way from its end",
            [said.stays, said.kept].map(one => one.split(" \u00b7 ")[0]),
            Array(2).fill("your words are kept"));
        Expect.same("an ask from outside, which typed no words, is told none are kept",
            HeardOf.lives(said, "SKIFF", "kestrel"),
            "SKIFF lives on kestrel: only its choices can be picked from here");
        Expect.same("a name that holds a pattern's marks is said as it is",
            HeardOf.lives({ lives: "{name} on {machine}" }, "$&", "$1"), "$& on $1");
        // The words stay in the field beside the sentence: a field told they went
        // nowhere is answered that they stay in it, and empties for nothing else.
        const told = [];
        const hands = went => ({
            talk: () => went,
            went: () => told.push("went"),
            stayed: () => told.push("stayed")
        });
        Expect.same("words that went nowhere stay in their field, which is told so; words "
            + "that went, and no words, leave it as it was",
            [HeardOf.given("mind the reef", hands(false)), HeardOf.given("mind the reef",
                hands(true)), HeardOf.given("  ", hands(false)), told],
            [HeardOf.STAYS, undefined, undefined, ["stayed", "went"]]);
        const line = HeardOf.keptBack("SKIFF", "kestrel", "Talk", 60);
        Expect.same("the journal says whose they were for and where it lives, and no word typed",
            line, "launcher: words of the person's for a session on another machine, SKIFF "
            + "on \"kestrel\", were sent nowhere and laid back where typed (Talk)");
        Expect.expect("an address out of a plain word's shape is quoted",
            HeardOf.keptBack("SK\nIFF", "kestrel", "Talk", 60).includes("\"SK\\nIFF\""),
            "said bare");
    }

    // A talk the node refused in the moment it knew the session far and the row here
    // did not: judged as its answer comes and as that session's row changes (DM2UB0's
    // ruling, 2026-12-18).
    function refused() {
        const no = { error: { code: "refused", message: "SKIFF lives on kestrel" } };
        Expect.same("only the node's refusal in words is one: no answer, a steer put and "
            + "another failure refuse nothing so",
            [no, null, { steered: { machine: "kestrel" } },
                { error: { code: "unsteered", message: "no node" } }].map(HeardOf.refuses),
            [true, false, false, false]);
        const far = { address: "SKIFF", words: "mind the reef", machine: "kestrel" };
        Expect.same("a talk refused for a session that reads far by then is far at once, "
            + "and nothing waits",
            HeardOf.refusedTalk({}, "SKIFF", "mind the reef", "kestrel"),
            { pending: {}, far: [far] });
        const waits = HeardOf.refusedTalk({}, "SKIFF", "mind the reef", "").pending;
        const both = HeardOf.refusedTalk(waits, "SKIFF", "and the tide", "");
        Expect.same("one whose session doesn't read far yet waits by its address, each "
            + "talk of it in the order it was refused",
            [both.far, both.pending], [[], { SKIFF: ["mind the reef", "and the tide"] }]);
        const still = HeardOf.judged(both.pending, () => "");
        Expect.expect("a row that changes and still doesn't read far judges nothing",
            still.pending === both.pending && still.far.length === 0, "it was judged");
        Expect.same("once its row reads far each talk waiting is far, said once, and "
            + "waits no more",
            HeardOf.judged(both.pending, address => (address === "SKIFF" ? "kestrel" : "")),
            { pending: {}, far: [far, Object.assign({}, far, { words: "and the tide" })] });
        const two = HeardOf.refusedTalk(both.pending, "DORY", "hold fast", "").pending;
        Expect.same("a refusal of a session that never reads far and whose row is gone is "
            + "let go unsaid, as the node said it; another's waits on",
            HeardOf.judged(two, address => (address === "SKIFF" ? null : "")),
            { pending: { DORY: ["hold fast"] }, far: [] });
        Expect.same("the journal says each once: laid back where typed, or kept and shown "
            + "in no field, for whom and where it lives, and no word typed",
            [true, false].map(laid => HeardOf.refusedBack("SKIFF", "kestrel", laid, 60)),
            ["launcher: words of the person's for a session on another machine, SKIFF on "
                + "\"kestrel\", were refused by its node and laid back where typed (a talk)",
            "launcher: words of the person's for a session on another machine, SKIFF on "
                + "\"kestrel\", were refused by its node and are kept, shown in no field "
                + "(a talk)"]);
        const said = worded("agents:machine").said;
        Expect.same("words no field can show are said kept, then where their session "
            + "lives, then where they are read",
            HeardOf.held(said, "SKIFF", "kestrel"),
            "your words are kept \u00b7 SKIFF lives on kestrel \u00b7 its page holds them");
        const side = [{ said: "84% full", keep: 5 }, { said: "listening", keep: 4 }];
        const led = HeardOf.marked(side, said, true);
        Expect.same("the row of a session words are kept for leads its side with the mark; "
            + "any other row's side is as it was",
            [led.map(item => item.said), HeardOf.marked(side, said, false),
                HeardOf.marked(side, {}, true), HeardOf.marked(undefined, said, false)],
            [["words kept", "84% full", "listening"], side, side, []]);
        Expect.expect("the mark gives way last as the row narrows",
            side.every(item => led[0].keep > item.keep), JSON.stringify(led));
        Expect.same("his own key letting them go is said with how many pieces, and no word",
            HeardOf.forgot("SKIFF", "kestrel", 2, 60),
            "launcher: words of the person's kept for a session on another machine, SKIFF "
            + "on \"kestrel\", were deleted at the person's own key (2 pieces)");
        const forget = worded("verb:agent:forget");
        // The key language's ending is d's (Operators.js's endingOf), and no way back
        // hangs on that key: it ends by its own command, asked first (Y2YBTS, 2026-12-18).
        Expect.same("letting them go ends by its own command and is never d's ending",
            [forget.act ?? "", forget.command, forget.ends, forget.name],
            ["", "forget", "forget", "Forget Your Words"]);
    }

    // Words kept for such a session whose row has gone stand on a row of their own,
    // «Your Words», holding a row for each such session (launcher/Drafts.js's standing;
    // DM2UB0's ruling and Y2YBTS's words, 2026-12-18).
    function stands() {
        Expect.same("words that come to stand with no row are said once in the journal: "
            + "for whom, where it lived and how many pieces, and no word typed or title",
            HeardOf.stoodGone("SKIFF", "kestrel", 2, 60),
            "launcher: words of the person's kept for a session on another machine, SKIFF "
            + "on \"kestrel\", stand though its row is gone (2 pieces)");
        Expect.expect("an address that is no plain word is quoted there, as its machine is",
            HeardOf.stoodGone("SK\nIFF", "kes\"trel", 1, 60)
                .includes("\"SK\\nIFF\" on \"kes\\\"trel\""),
            HeardOf.stoodGone("SK\nIFF", "kes\"trel", 1, 60));
        const kept = worded("agents:kept");
        Expect.same("their row is named as each piece is, and says for how many sessions "
            + "they stand, one or many",
            [kept.name, HeardOf.standsFor(kept.said, 1), HeardOf.standsFor(kept.said, 3)],
            ["Your Words", "for 1 session now gone", "for 3 sessions now gone"]);
        Expect.same("its drawer says what it holds and what becomes of each",
            kept.tells.holding,
            "Words you typed for a session on another machine, kept after its row went. "
            + "Read and copy each here; each stays until you forget it.");
        Expect.same("a session's row there is named by the title its row last gave, and "
            + "by its address where none was kept",
            [HeardOf.stoodName({ address: "SKIFF", title: "Skiff Quest" }),
                HeardOf.stoodName({ address: "SKIFF", title: "" })],
            ["Skiff Quest", "SKIFF"]);
        const sides = [["kestrel", 1], ["kestrel", 4], ["", 1], ["", 2]]
            .map(([machine, pieces]) => HeardOf.stoodSide(kept.said, machine, pieces));
        Expect.same("its side says where it was and how many are kept, the first left "
            + "out, never blank, where no machine's name was kept",
            sides.map(items => items.map(item => item.said).join(" \u00b7 ")),
            ["was on kestrel \u00b7 1 kept", "was on kestrel \u00b7 4 kept", "1 kept",
                "2 kept"]);
        Expect.expect("how many are kept gives way last as the row narrows",
            sides[0][1].keep > sides[0][0].keep, JSON.stringify(sides[0]));
        Expect.same("a machine's name that holds a pattern's letters is said as it is",
            HeardOf.stoodSide(kept.said, "$& {count}", 2)[0].said, "was on $& {count}");

        // Which sessions the row holds, by what stands and the steps he holds. A step
        // whose row is no longer offered is kept as it was, its rows as live as before
        // (launcher/Held.js's remade), so one he stands in is offered until he leaves.
        const skiff = { address: "SKIFF", machine: "kestrel", title: "Skiff Quest",
            pieces: ["mind the reef"] };
        const yawl = { address: "YAWL", machine: "osprey", title: "", pieces: ["ahoy"] };
        const top = { key: HeardOf.STOOD, name: "Your Words" };
        const inSkiff = { key: HeardOf.stoodKey("SKIFF"), name: "Skiff Quest" };
        Expect.same("the row is listed while words stand with no row, holding a row for "
            + "each session they stand for, and is not listed while none do",
            [HeardOf.stoodListed([skiff, yawl], []), HeardOf.stoodListed([], []),
                HeardOf.stoodListed([], [{ key: "agents", name: "Agents" },
                    { key: "fact:agent:kept:0", name: "Your Words" },
                    { key: "agents:keptive", name: "Kept" }])],
            [[skiff, yawl], null, null]);
        const went = { address: "SKIFF", machine: "", title: "Skiff Quest", pieces: [] };
        Expect.same("a session he holds a step into whose words went under him, forgotten "
            + "or its row come back, is offered still, after those that stand, named as "
            + "its row was and holding nothing, so its rows show gone where they left",
            [HeardOf.stoodListed([yawl], [top, inSkiff]), HeardOf.stoodListed([], [top, inSkiff])],
            [[yawl, went], [went]]);
        Expect.same("one he holds a step into whose words still stand is offered once, "
            + "as it stands", HeardOf.stoodListed([skiff, yawl], [top, inSkiff]),
            [skiff, yawl]);
        Expect.same("held with nothing standing and no step below, the row is listed and "
            + "holds nothing, which the launcher leaves", HeardOf.stoodListed([], [top]), []);
        Expect.same("a session's row that holds nothing says nothing at its side",
            HeardOf.stoodSide(kept.said, "", 0), []);
    }

    function rings() {
        // What it asks next was raised before the shell began and reached here after:
        // weighed by its raising it stood before the shell, silent and unsaid.
        Expect.same("a far ask is weighed by when it reached here, any other by its raising",
            [HeardOf.stoodBefore(far(before, after), began),
                HeardOf.stoodBefore(far(before, before), began),
                HeardOf.stoodBefore(far(after, after), began),
                HeardOf.stoodBefore({ since: before, reachedHere: after }, began),
                HeardOf.stoodBefore({ since: after }, began),
                HeardOf.stoodBefore(far(before, undefined), began)],
            [false, true, false, true, false, true]);
        // A shell that starts again rings nothing for it: its time here is the
        // daemon's, kept through either's start, and is before the new shell began.
        Expect.same("a shell begun after it reached here rings nothing for it again",
            HeardOf.stoodBefore(far(before, after), Date.parse(after) + 60000), true);
        // The ask beneath the one that went by the bell, under the same want and
        // counted lower, which its session leads with once the first is answered.
        const want = `question@${before}`;
        const first = far(before, before, { answers: { want, raised: 4 } });
        const belled = WantRaisings.wantBelled({}, "SKIFF", first);
        const lower = far(before, after, { answers: { want, raised: 2 } });
        Expect.same("the case is one the bell reads as come up from beneath",
            WantRaisings.wantBeneath(belled, "SKIFF", lower), true);
        Expect.same("a far session's next ask rings whatever it is counted; a home "
            + "session's from beneath does not, and one said again by a later start rings "
            + "for neither",
            [HeardOf.hushed(lower, true, false),
                HeardOf.hushed({ since: after, answers: { raised: 2 } }, true, false),
                HeardOf.hushed(lower, false, true), HeardOf.hushed(lower, true, true),
                HeardOf.hushed(lower, false, false)],
            ["", "beneath", "again", "again", ""]);
    }

    function next() {
        const first = far(before, before);
        const heard = HeardOf.heardNext({}, "skiff", first);
        Expect.same("the first ask told of a far session is no next ask",
            [heard.next, heard.told], [false, { SKIFF: first.known }]);
        const again = HeardOf.heardNext(heard.told, "SKIFF", first);
        Expect.expect("the same ask told again moves nothing",
            again.next === false && again.told === heard.told, "it was kept anew");
        const second = far(after, after, { wants: "blocked",
            known: `SKIFF blocked@${after} raised:1` });
        const then = HeardOf.heardNext(heard.told, "SKIFF", second);
        Expect.same("another ask of it is its next, whatever its kind",
            [then.next, then.told], [true, { SKIFF: second.known }]);
        const home = HeardOf.heardNext(heard.told, "DORY", { known: "DORY question@x" });
        Expect.expect("a session linked from here is told nothing of",
            home.next === false && home.told === heard.told, "it was kept");
        let told = {};
        for (let at = 0; at < 80; at += 1) {
            told = HeardOf.heardNext(told, `S${at}`, far(before, before,
                { known: `S${at} question` })).told;
        }
        Expect.same("the last ask of sixty-four sessions is kept, the oldest let go",
            [Object.keys(told).length, told.S15, told.S16], [64, undefined, "S16 question"]);
        Expect.same("a next ask that went by the bell says so once, rung or kept from sounding",
            [HeardOf.nextSaid("rung", "SKIFF", second, 60),
                HeardOf.nextSaid("held", "SKIFF", second, 60),
                HeardOf.nextSaid("", "SKIFF", second, 60)],
            ["sessions: a next ask of a session on another machine went by the want bell, "
                + "SKIFF on \"kestrel\": rung",
            "sessions: a next ask of a session on another machine went by the want bell, "
                + "SKIFF on \"kestrel\": kept from sounding (held)", ""]);
    }
}
