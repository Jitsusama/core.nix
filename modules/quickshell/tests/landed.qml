// What Agents' Landed says at its own row's side and at each landing's, and
// which landing he's on, run in Qt's own JavaScript engine, the one the
// shell runs it in. The `the-launcher-says-how-each-landing-stands` check
// copies modules/quickshell/launcher/Landed.js beside this file and runs
// `qml -platform offscreen landed.qml`. Which landings are listed, whose
// each is and each one's drawer are the agents daemon's
// (modules/agents/src/landed.rs), proven in its crate.
import QtQuick
import "Landed.js" as Landed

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
    }
}
