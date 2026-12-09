// Drives the launcher's answers that name their parts from ids they build
// as they answer (Calculator.qml, Clocks.qml, Today.qml, Waits.qml,
// Vendors.qml, Networks.qml and Characters.qml) through Quickshell itself,
// so every part each can show is named as the vocabulary names it
// (launcher/words.json, Words.qml): an id the vocabulary doesn't know shows
// as the id itself, as "calculator:hex" would, so a typo on either side
// fails here rather than on screen. The time is told with tzdata's zones
// kept beside it, a character with Unicode's names, a network with no
// lookups, and Waits hears what the machine daemon would tell of lag-watch. Currency names its
// parts by the currencies alone, so it builds no id to check. The time
// here and the date share no part, since the clock is Time's and the
// calendar Date's (VKCF3Z's ruling, 2026-10-30: "Nothing repeats"), and
// each says its figures as Now does. The vocabulary's own tables are held
// to any word typed first (asTyped), before any case that reads the clock. It
// exits 0 once every case holds, and otherwise 1, saying which case
// didn't.
import qs
import Quickshell
import QtQuick
import "launcher" as Launcher
import "launcher/Held.js" as Held

ShellRoot {
    id: root

    function expect(what, holds, said) {
        if (!holds)
            throw new Error(`${what}: ${said}`);
    }

    Launcher.Calculator {
        id: calculator
    }

    Launcher.Clocks {
        id: clocks

        settings: ({ list: Quickshell.shellPath("zones.jsonl"), zone: "America/Toronto" })
    }

    Launcher.Today {
        id: today

        settings: ({ zone: "America/Toronto" })
    }

    // The launcher as a showing of Date reads it, for the cases followed
    // turn by turn (asShowing): open or shut, with Date as its answer or
    // a step held in it.
    QtObject {
        id: showing

        property bool open: false
        property bool cataloguing: false
        property var answer: null
        property var held: []
    }

    // How often the date shown has been answered again.
    property int answeredAgain: 0

    Launcher.Today {
        id: shownToday

        launcher: showing
        settings: ({ zone: "America/Toronto" })
        onAnswered: root.answeredAgain += 1
    }

    Launcher.Waits {
        id: waits
    }

    Launcher.Vendors {
        id: vendors
    }

    Launcher.Networks {
        id: networks

        settings: ({ lookups: false })
    }

    Launcher.Characters {
        id: characters

        settings: ({ names: Quickshell.shellPath("names.txt") })
    }

    // Each answer, what's typed to show every part it can, and the ids of
    // those parts within its scope.
    readonly property var asked: [
        { scope: "calculator", from: calculator, typed: ["0x1f", "255 in hex"],
            ids: ["binary", "decimal", "hex", "octal"] },
        { scope: "time", from: clocks, typed: ["time in tokyo", "time"],
            ids: ["apart", "clock", "day", "gps", "servers", "sidereal", "tai", "unix",
                "utc", "zone"] },
        { scope: "today", from: today, typed: ["date"],
            ids: ["calendars", "iso", "julian", "mjd", "moon", "ordinal", "quarter", "season",
                "unix-day", "week"] },
        { scope: "waits", from: waits, typed: ["lag"], ids: ["typical", "work"] },
        { scope: "vendors", from: vendors, typed: ["3c:22:fb:12:34:56"],
            ids: ["colons", "dotted", "kind"] },
        { scope: "networks", from: networks,
            typed: ["10.0.0.5/22", "2001:db8::1/48", "/22", "is 10.0.0.1 in 10.0.0.0/8"],
            ids: ["broadcast", "first", "full", "hosts", "kind", "last", "mask", "network",
                "range", "size", "subnets", "wildcard"] },
        { scope: "characters", from: characters, typed: ["ascii 65", "utf8 \u00e9"],
            ids: ["binary", "bits", "decimal", "escaped", "hex", "length", "name", "percent",
                "point", "points", "utf8"] }
    ]

    // Quickshell hears Qt.exit only once the shell has loaded, so the cases
    // run just after.
    Component.onCompleted: Qt.callLater(root.cases)

    function cases() {
        try {
            run();
        } catch (error) {
            console.warn(`FAIL ${error.message ?? error}`);
            Qt.callLater(() => Qt.exit(1));
            return;
        }
        turns(asShowing());
    }

    // Each step a turn of its own, so what a step left for later
    // (Qt.callLater) has run by the next, the last putting back what it
    // changed whether the rest held or not; then it exits.
    function turns(steps) {
        if (steps.length === 0) {
            Qt.callLater(() => Qt.exit(0));
            return;
        }
        try {
            steps[0]();
        } catch (error) {
            console.warn(`FAIL ${error.message ?? error}`);
            Qt.callLater(() => Qt.exit(1));
            try {
                steps[steps.length - 1]();
            } catch (again) {
                console.warn(`FAIL putting back: ${again.message ?? again}`);
            }
            return;
        }
        Qt.callLater(() => turns(steps.slice(1)));
    }

    function run() {
        // A thing the vocabulary knows is made once, in each of its states,
        // since rows' bindings ask it about a thousand times a key; an id it
        // doesn't know is said as itself.
        const radio = Words.of("bluetooth:radio");
        expect("a known thing is made once, however often it's asked",
            Words.of("bluetooth:radio") === radio, "it was made again");
        const off = Words.of("bluetooth:radio", "off");
        expect("a thing in a state is made once, and is its own",
            Words.of("bluetooth:radio", "off") === off && off !== radio, "made again or shared");
        expect("a state it hasn't is the thing itself",
            Words.of("bluetooth:radio", "floating") === radio, "made apart");
        const unknown = Words.of("nothing:known");
        expect("an id it doesn't know is said as itself",
            unknown.name === "nothing:known" && unknown.parts.length === 0, unknown.name);
        asTyped();
        for (const each of asked) {
            // What the vocabulary names each of its parts, or nothing for an
            // id it doesn't know.
            const named = each.ids.map(id => Words.things[`${each.scope}:${id}`]?.name ?? "");
            expect(`${each.scope}'s parts in the vocabulary`, named.every(name => name !== ""),
                each.ids.filter((id, at) => named[at] === "").join(", "));
            const shown = [];
            for (const typed of each.typed) {
                const said = each.from.answer(typed);
                expect(`"${typed}" answers`, said !== null && said.rows.length > 0,
                    JSON.stringify(said));
                for (const row of said.rows) {
                    if (!shown.includes(row.name))
                        shown.push(row.name);
                }
            }
            expect(`${each.scope}'s parts named as the vocabulary says`,
                shown.slice().sort().join(", ") === named.slice().sort().join(", "),
                `${shown.join(", ")}, not ${named.join(", ")}`);
        }
        const parts = said => said.rows.map(row => row.name);
        const clock = parts(clocks.answer("time"));
        const calendar = parts(today.answer("date"));
        expect("the time here holds no date", !clock.includes(Words.name("time:day")),
            clock.join(", "));
        expect("the time here and the date share no part",
            !clock.some(name => calendar.includes(name)),
            clock.filter(name => calendar.includes(name)).join(", "));
        asNowShows();
        asZoneDrawn();
        asKept();
        asUnkept();
        asZoneMisnamed();
        asAsked();
        const stoodIn = Calendars.reading;
        // Its day as it is before sunset, whenever the check runs.
        Calendars.reading = evening(stoodIn, Date.now() + 3600000);
        asReckoned();
        asTheDayEnds(stoodIn);
        Calendars.reading = stoodIn;
    }

    // A reading of the stood-in day whose sunset is at this moment, or
    // asked from nowhere, or with no sunset at all; the day before's sunset
    // a day before now unless it's said, or none from nowhere.
    function evening(reading, sunset, eve) {
        const asked = sunset === undefined ? null
            : { sunset: sunset, calendars: sunset === null ? [] : reading.evening.calendars };
        const before = sunset === undefined ? null
            : { sunset: eve ?? Date.now() - 86400000, calendars: reading.eve.calendars };
        return Object.assign({}, reading, { evening: asked, eve: before });
    }

    // The Hebrew and Islamic days begin at sunset where Date is seen from:
    // each plate says so just after its Day, "Day Begins \u00b7 17:42" in
    // the figures' face, and from sunset "Day Began" with the plate on the
    // day begun then; with nowhere to see it from, "at sunset", and on a day
    // with none, "no sunset today", each in the face words are read in
    // with the civil day kept. The other calendars' days begin at midnight.
    // Where the day before's sunset comes after midnight, far north in
    // summer, the day before's days are now's until it comes.
    function asTheDayEnds(stoodIn) {
        const said = Words.of("today:calendars").said ?? {};
        const dayEnds = (sunset, eve) => {
            Calendars.reading = evening(stoodIn, sunset, eve);
            const held = today.answer("date").rows
                .find(row => row.name === Words.name("today:calendars"));
            return held.verbs().map(each => {
                const plate = each.drawer();
                const at = plate.facts.findIndex(fact => fact.label
                    === Words.name("today:calendars:day"));
                const fact = plate.facts[at + 1];
                const begins = [Words.name("today:calendars:dayBegins"),
                    Words.name("today:calendars:dayBegan")].includes(fact?.label);
                const row = each.verbs()[at + 1];
                return {
                    side: `${each.name} ${each.side}`,
                    title: plate.title,
                    fact: begins ? `${fact.label} ${fact.value}` : "",
                    words: begins && fact.words === true,
                    row: begins ? `${row.name} ${row.side} ${row.copiesNothing === true}` : ""
                };
            });
        };
        const sides = days => days.map(day => day.side).join(", ");
        const facts = days => days.map(day => day.fact).join(", ");
        const clock = ms => Qt.formatTime(new Date(ms), "HH:mm");
        const later = Date.now() + 3600000;
        const before = dayEnds(later);
        expect("before sunset, each day that begins then says when",
            facts(before) === `, , ${Words.name("today:calendars:dayBegins")} ${clock(later)}, `
                + `${Words.name("today:calendars:dayBegins")} ${clock(later)}`, facts(before));
        expect("its row says it too, copying the time",
            before[2].row === `${Words.name("today:calendars:dayBegins")} ${clock(later)} false`,
            before[2].row);
        const earlier = Date.now() - 3600000;
        const after = dayEnds(earlier);
        expect("from sunset, the Hebrew and Islamic are on the day begun then",
            sides(after) === "Chinese 27 Ninth Month, Japanese Reiwa 8, Hebrew 26 Heshvan 5787, "
                + "Islamic 26 Jumada I 1448 AH", sides(after));
        expect("its plate is titled so",
            after[2].title === "\u05db\u05f4\u05d5 \u05d1\u05d7\u05e9\u05d5\u05d5\u05df "
                + "\u05d4\u05f3\u05ea\u05e9\u05e4\u05f4\u05d6", after[2].title);
        expect("and says the day began at sunset",
            after[3].fact === `${Words.name("today:calendars:dayBegan")} ${clock(earlier)}`,
            after[3].fact);
        const soon = Date.now() + 1800000;
        const unended = dayEnds(Date.now() + 86400000, soon);
        expect("before the day before's sunset after midnight, its days are still now's",
            sides(unended) === "Chinese 27 Ninth Month, Japanese Reiwa 8, Hebrew 24 Heshvan "
                + "5787, Islamic 24 Jumada I 1448 AH", sides(unended));
        expect("and they say they begin at that sunset",
            unended[2].fact === `${Words.name("today:calendars:dayBegins")} ${clock(soon)}`
                && unended[2].title === "\u05db\u05f4\u05d3 \u05d1\u05d7\u05e9\u05d5\u05d5\u05df "
                    + "\u05d4\u05f3\u05ea\u05e9\u05e4\u05f4\u05d6", JSON.stringify(unended[2]));
        const nowhere = dayEnds(undefined);
        // Said as words, it copies them all the same, since every row has a
        // Return act (Joel, 2026-10-26).
        expect("seen from nowhere, the day begins at sunset, the civil day kept",
            nowhere[2].side === "Hebrew 25 Heshvan 5787" && nowhere[3].fact
                === `${Words.name("today:calendars:dayBegins")} ${said.atSunset}`
                && nowhere[3].words && nowhere[3].row.endsWith(" false"),
            JSON.stringify(nowhere[3]));
        const none = dayEnds(null);
        expect("on a day with no sunset, it says so, the civil day kept",
            none[3].side === "Islamic 25 Jumada I 1448 AH" && none[2].fact
                === `${Words.name("today:calendars:dayBegins")} ${said.noSunset}`
                && none[2].words && none[2].row.endsWith(" false"),
            JSON.stringify(none[2]));
    }

    // Until the reader answers today, Date's Calendars says it's asking and
    // steps in all the same, to a place saying "..." that the calendars fill
    // as they come, so a Return on the way to them never closes the launcher
    // (Joel, 2026-11-07: "Now -> Date -> Calendars does not work from the
    // launcher"). Once the reader has refused, it says so, and its Return
    // only closes, with nothing to wait for. The step held on the asking
    // row is made again by Held.js as Date answers, finding its row by key
    // as the launcher's sameRow does, so the answer takes its place.
    function asAsked() {
        const stoodIn = Calendars.reading;
        const wasRefused = Calendars.refused;
        const hadAsked = today.askedThisShowing;
        const date = () => today.answer("date").rows;
        const calendarsOf = rows => rows
            .find(row => row.name === Words.name("today:calendars"));
        const ways = {
            same: (row, was) => row.key === was.key,
            into: thing => Held.offers(thing.verbs ? thing.verbs() : [], 0, thing.empty),
            keep: (step, into) => into
        };
        try {
            Calendars.reading = null;
            const asked = date();
            const asking = calendarsOf(asked);
            expect("asking, Calendars says so", asking?.side === "\u2026", asking?.side);
            expect("and its Return steps in rather than closing", asking?.verb === "more",
                asking?.verb);
            expect("keyed as the answer will be", asking?.key === "today:calendars", asking?.key);
            const steps = [{ row: { key: "date" }, rows: asked }, { row: asking, rows: [] }];
            const still = Held.remade(steps, 1, date(), ways);
            expect("held while still asking, the step stays, holding nothing yet",
                still.all && still.steps[1].rows.length === 0, JSON.stringify(still.leave));
            Calendars.reading = stoodIn;
            const answered = Held.remade(steps, 1, date(), ways);
            expect("as Date answers, the four calendars take its place",
                answered.all && answered.steps[1].rows.map(each => each.name).join(", ")
                    === "Chinese, Japanese, Hebrew, Islamic",
                answered.steps[1].rows.map(each => each.name).join(", "));
            Calendars.reading = null;
            Calendars.refused = true;
            today.askedThisShowing = false;
            const standing = calendarsOf(date());
            expect("with no launcher, as a check's, a refusal standing is said, and only closes",
                standing?.verb === "close", `${standing?.side} ${standing?.verb}`);
            today.askedThisShowing = true;
            Calendars.refused = false;
            const unrefused = calendarsOf(date());
            expect("asked, with nothing refused, it still reads as asking",
                unrefused?.side === "\u2026" && unrefused?.verb === "more",
                `${unrefused?.side} ${unrefused?.verb}`);
            Calendars.refused = true;
            const refusedRows = date();
            const refused = calendarsOf(refusedRows);
            const silent = (Words.of("today:calendars").said ?? {}).silent;
            expect("refused, it says the reader isn't answering",
                !!silent && refused?.side === silent, refused?.side);
            expect("and its Return only closes", refused?.verb === "close", refused?.verb);
            const left = Held.remade(steps, 1, refusedRows, ways);
            expect("held as it's refused, the step leaves by itself",
                !left.all && left.leave === 1, JSON.stringify(left.leave));
        } finally {
            today.askedThisShowing = hadAsked;
            Calendars.refused = wasRefused;
            Calendars.reading = stoodIn;
        }
    }

    // A showing of Date, turn by turn. Its first frame after a refusal
    // reads as asking, the refusal being an earlier one's; it asks a turn
    // on, clearing that, and answers Date again; a refusal then is its own,
    // whose Return closes. Shut, the next showing starts unasked, and with
    // nothing refused still answers Date again once it asks, since what it
    // opens on can be older than it. Held as a step, as Now holds it, it
    // reads and asks the same.
    function asShowing() {
        const stoodIn = Calendars.reading;
        const wasRefused = Calendars.refused;
        const calendarsNow = () => shownToday.answer("date").rows
            .find(row => row.name === Words.name("today:calendars"));
        const told = () => `${root.answeredAgain} answered`;
        let before = 0;
        const aTurn = () => {};
        return [
            () => {
                Calendars.reading = null;
                Calendars.refused = true;
                showing.answer = shownToday.answer("date");
                before = root.answeredAgain;
                showing.open = true;
                expect("shown, it hasn't asked yet", !shownToday.askedThisShowing, "it had");
                const first = calendarsNow();
                expect("its first frame after a refusal reads as asking, stepping in",
                    first?.side === "\u2026" && first?.verb === "more",
                    `${first?.side} ${first?.verb}`);
            },
            aTurn,
            () => {
                expect("a turn on, it has asked", shownToday.askedThisShowing, "it hadn't");
                expect("which cleared the earlier refusal", !Calendars.refused, "still refused");
                expect("and Date was answered again, here as the refusal cleared",
                    root.answeredAgain > before, told());
                Calendars.refused = true;
                const refused = calendarsNow();
                expect("a refusal once it has asked is its own, and Return only closes",
                    refused?.verb === "close", refused?.verb);
                showing.open = false;
                expect("shut, the showing is over, unasked", !shownToday.askedThisShowing,
                    "still asked");
                Calendars.refused = false;
                before = root.answeredAgain;
                showing.open = true;
            },
            aTurn,
            () => {
                expect("shown again with nothing refused, it asks and answers Date again",
                    shownToday.askedThisShowing && root.answeredAgain > before, told());
                showing.open = false;
                showing.answer = null;
                Calendars.refused = true;
                showing.held = [{ row: shownToday.answer("date") }];
                showing.open = true;
                const held = calendarsNow();
                expect("held, as from Now, its first frame after a refusal reads as asking",
                    held?.verb === "more", `${held?.side} ${held?.verb}`);
                const kept = showing.held[0].row.rows
                    .find(row => row.name === Words.name("today:calendars"));
                expect("and the rows it holds, made shut as a start warms them, read so too",
                    kept?.verb === "more", `${kept?.side} ${kept?.verb}`);
            },
            aTurn,
            () => {
                expect("held, a turn on, it has asked, clearing the refusal",
                    shownToday.askedThisShowing && !Calendars.refused, told());
                showing.open = false;
                showing.held = [];
                Calendars.refused = true;
                showing.cataloguing = true;
                const walked = calendarsNow();
                expect("walked from outside, as a terminal reads it, a refusal is said, closing",
                    walked?.verb === "close", `${walked?.side} ${walked?.verb}`);
                showing.cataloguing = false;
            },
            () => {
                showing.open = false;
                showing.cataloguing = false;
                showing.answer = null;
                showing.held = [];
                Calendars.refused = wasRefused;
                Calendars.reading = stoodIn;
            }
        ];
    }

    // The day in other calendars, from a reading as timekeeping gives it
    // (modules/quickshell/timekeeping/calendars-reading.json): Date's Calendars steps into the
    // Chinese, Japanese, Hebrew and Islamic, each a thing saying its date
    // in Latin letters, stepping into its figures, each named by the
    // vocabulary, and its plate in its own script: titled with its date
    // there, its figures there where it has them, a day it's reckoned from
    // as the launcher says a day, and a count in its words.
    function asReckoned() {
        const date = today.answer("date");
        // Date knows it's shown, and so asks for its calendars, by finding
        // itself in the answer or a step held in it.
        expect("the date says it's Date's, so it's known shown", date.live === today,
            String(date.live));
        const held = date.rows.find(row => row.name === Words.name("today:calendars"));
        expect("Date holds Calendars", held !== undefined && typeof held.verbs === "function",
            JSON.stringify(held));
        const calendars = held.verbs();
        expect("Calendars holds the Chinese, Japanese, Hebrew and Islamic, by their dates",
            calendars.map(each => `${each.name} ${each.side}`).join(", ")
                === "Chinese 27 Ninth Month, Japanese Reiwa 8, Hebrew 25 Heshvan 5787, "
                    + "Islamic 25 Jumada I 1448 AH",
            calendars.map(each => `${each.name} ${each.side}`).join(", "));
        const plates = calendars.map(each => each.drawer());
        expect("each plate has an eyebrow naming its calendar",
            plates.map(plate => plate.eyebrow ?? "").join(", ") === calendars.map(each => each.name)
                .join(", "), plates.map(plate => plate.eyebrow ?? "").join(", "));
        // A figure the calendar's script has no word for, as a count or a
        // day, is in Latin letters, so it's set in the theme's own face
        // rather than the script's, whose Latin is another's.
        const unmarked = [].concat(...plates.map(plate => plate.facts))
            .filter(fact => /^[\x20-\x7e]+$/.test(fact.value) !== (fact.latin === true));
        expect("a figure in Latin letters is marked so", unmarked.length === 0,
            JSON.stringify(unmarked));
        expect("each plate is in its own script",
            plates.map(plate => plate.script).join(", ") === "chinese, japanese, hebrew, arabic",
            plates.map(plate => plate.script).join(", "));
        expect("each plate is titled with its date there",
            plates[2].title === "\u05db\u05f4\u05d4 \u05d1\u05d7\u05e9\u05d5\u05d5\u05df "
                + "\u05d4\u05f3\u05ea\u05e9\u05e4\u05f4\u05d6", plates[2].title);
        // Which reckoning the Islamic months are by is the plate's to say:
        // a cursor row's note shows in the place's head, which isn't a row's.
        const reckoned = plates[3].facts[plates[3].facts.length - 1];
        expect("the Islamic plate ends with its reckoning",
            `${reckoned.label} ${reckoned.value}` === "Reckoning Umm al-Qura",
            JSON.stringify(reckoned));
        expect("no calendar says a note", calendars.every(each => each.note === ""),
            calendars.map(each => each.note).join(", "));
        const names = Object.keys(Words.things)
            .filter(id => Words.things[id].in === "today:calendars")
            .map(id => Words.things[id].name);
        const named = calendars.every(each => each.verbs().every(row => names.includes(row.name)));
        expect("each calendar's figures are named by the vocabulary", named,
            calendars.map(each => each.verbs().map(row => row.name).join(" ")).join(", "));
        const chinese = calendars[0];
        const figures = chinese.verbs().map(row => `${row.name} ${row.side}`);
        const term = Qt.formatDate(new Date(2026, 9, 23),
            new Date().getFullYear() === 2026 ? "d MMM" : "d MMM yyyy");
        expect("the Chinese figures are said in Latin letters, a count in its words",
            figures.join(", ") === "Year B\u01d0ngw\u01d4, Animal Horse, Month Ninth Month, "
                + `Day 27, Month Length 30 days, Solar Term Shu\u0101ngji\u00e0ng, Term Began ${
                    term}`, figures.join(", "));
        const facts = plates[0].facts.map(fact => `${fact.label} ${fact.value}`);
        expect("its plate says them in characters where they have them",
            facts.join(", ") === "Year \u4e19\u5348, Animal \u9a6c, Month \u4e5d\u6708, "
                + "Day \u5eff\u4e03\u65e5, Month Length \u5927\u6708, "
                + `Solar Term \u971c\u964d, Term Began ${term}`, facts.join(", "));
    }

    // How chrony keeps the clock, from a reading as timekeeping gives it
    // (tests/timekeeping-reading.json): Clock steps into every figure the
    // vocabulary names for it, Servers into each server, the chosen first,
    // and a server into every figure it has, each named as its drawer
    // names it; one that's answered none of its polls is out of reach.
    // Before chrony answers, and when nothing keeps the time, Clock is the
    // same thing, stepped into on Return, its side saying how it stands and
    // its inside why it holds nothing yet: a row that only said so did
    // nothing on Return, and changed kind under the cursor as the reading
    // came (Joel, 2026-10-26: every row has a Return act; VKCF3Z,
    // 2026-11-06).
    function asUnkept() {
        const reading = Timekeeping.reading;
        const kept = clocks.answer("time").rows.find(each => each.key === "time:clock");
        Timekeeping.reading = null;
        Timekeeping.watching = 1;
        const asked = clocks.answer("time").rows.find(each => each.key === "time:clock");
        Timekeeping.refused = true;
        const refused = clocks.answer("time").rows.find(each => each.key === "time:clock");
        Timekeeping.reading = reading;
        Timekeeping.watching = 0;
        Timekeeping.refused = false;
        for (const [when, clock, side, empty] of [
            ["asked", asked, "\u2026", "\u2026"],
            ["refused", refused, "nothing keeps the time", "Nothing keeps the time."]
        ]) {
            const said = `${clock?.verb} ${clock?.glyph === kept.glyph} ${clock?.side}`
                + ` ${clock?.verbs?.().length} ${clock?.empty}`;
            expect(`the clock ${when} steps in, saying why it holds nothing`,
                said === `more true ${side} 0 ${empty}`, said);
        }
    }

    // A clock's zone named for a member every object has is no zone, so the
    // time is told by the machine's offset: Clocks' own read of it, for the
    // zone's row, gave Object over its empty table when that was plain, and
    // telling its time threw. It's handed that table, then its own back: over
    // those Zones.js makes alone, a bare read passed (a council, 2026-12-09).
    function asZoneMisnamed() {
        const listed = clocks.loaded();
        Location.clockZone = "constructor";
        const told = [{ zones: {}, named: {} }, listed].map(table => {
            clocks.table = table;
            try {
                const time = clocks.answer("time");
                const zone = time.rows.find(row => row.key === "time:zone");
                return `${/^\d\d:\d\d$/.test(time.headline)} ${/^UTC/.test(zone?.side)}`;
            } catch (error) {
                return `a throw, ${error}`;
            }
        });
        Location.clockZone = "";
        expect("a clock's zone named for a member every object has is told by its offset",
            told.join("; ") === "true true; true true", told.join("; "));
    }

    function asKept() {
        const time = clocks.answer("time");
        const row = id => time.rows.find(each => each.name === Words.name(id));
        const ids = parent => Object.keys(Words.things)
            .filter(id => Words.things[id].in === parent).map(id => Words.things[id].name);
        const clock = row("time:clock");
        expect("the clock says it's synchronised", clock?.side === "synchronised",
            clock?.side);
        const inside = clock.verbs().map(each => each.name);
        expect("the clock holds each of its figures, in their order",
            inside.join(", ") === ids("time:clock").join(", "), inside.join(", "));
        // Its plate says where it's kept from, is named as itself, and
        // lists the same figures, never its side (VKCF3Z, 2026-11-07).
        const clockPlate = clock.thing === true ? clock.drawer() : null;
        expect("the clock's plate is via the chosen server, titled Clock",
            clockPlate?.eyebrow === "via time.harbour.test" && clockPlate?.title === "Clock",
            JSON.stringify(clockPlate));
        expect("the clock's plate says the same figures",
            clockPlate.facts.map(fact => fact.label).join(", ") === inside.join(", "),
            JSON.stringify(clockPlate.facts));
        const figure = id => clock.verbs().find(each => each.name === Words.name(id));
        const told = ["time:clock:rms-offset", "time:clock:stratum",
            "time:clock:update-interval"].map(id => figure(id)?.side).join(", ");
        expect("the clock says its RMS offset, stratum and update interval",
            told === "200 \u00b5s, 3, 1 min 4 s", told);
        // Its offset notes how far off it was at its last update, and a
        // clock never yet updated has chrony's 0 there, which isn't one, so
        // it notes none, as Now's plate does (Now.qml's placePlate).
        const lastNoted = figure("time:clock:offset")?.note;
        expect("the clock's offset notes its last update",
            lastNoted === "last update \u2212388 \u00b5s", lastNoted);
        const keptReading = Timekeeping.reading;
        Timekeeping.reading = Object.assign({}, keptReading, {
            clock: Object.assign({}, keptReading.clock, { lastOffset: 0, lastSync: null }) });
        const neverNoted = clocks.answer("time").rows.find(each => each.key === "time:clock")
            .verbs().find(each => each.name === Words.name("time:clock:offset"))?.note;
        // Its last update decides it, not the offset: one never updated
        // whose offset isn't 0 notes none either.
        Timekeeping.reading = Object.assign({}, keptReading, {
            clock: Object.assign({}, keptReading.clock, { lastSync: null }) });
        const unsyncedNoted = clocks.answer("time").rows.find(each => each.key === "time:clock")
            .verbs().find(each => each.name === Words.name("time:clock:offset"))?.note;
        Timekeeping.reading = keptReading;
        expect("a clock never yet updated notes no offset", neverNoted === "", neverNoted);
        expect("a clock never yet updated notes no offset, whatever its offset",
            unsyncedNoted === "", unsyncedNoted);
        const servers = row("time:servers").verbs();
        // A server never heard from says so on its side, so its note
        // doesn't say it again.
        const plates = servers.map(each => `${each.name} [${each.side}] ${each.note}`);
        expect("the servers are each a thing, the chosen first",
            plates[0].startsWith("time.harbour.test [") && plates[0].endsWith("] chosen")
                && plates[1] === "far.harbour.test [not answering] ",
            plates.join(", "));
        // The launcher knows a row by what it is, or else its key, keeping
        // the selection on it as the reading changes and taking two it knows
        // alike as one, so two servers known alike would pull it back to the
        // first.
        const known = servers.map(each => each.is ?? each.key);
        expect("each server is known as itself", new Set(known).size === servers.length,
            known.join(", "));
        const chosen = servers[0];
        const offset = chosen.verbs().find(each => each.name === Words.name("time:server:offset"));
        expect("a server's offset notes what was measured",
            offset?.note === "measured \u2212391 \u00b5s \u00b7 within 20.0 \u00b5s", offset?.note);
        const figures = chosen.verbs().map(each => each.name);
        const plate = chosen.drawer();
        // All but Why, which its note, "chosen", already says.
        const why = Words.name("time:server:why");
        expect("the chosen server holds every figure the vocabulary names for one but Why",
            figures.join(", ") === ids("time:server").filter(name => name !== why).join(", "),
            figures.join(", "));
        expect("its plate says the same figures",
            plate.facts.map(fact => fact.label).join(", ") === figures.join(", "),
            JSON.stringify(plate.facts));
        // Its row's side is its offset, so the plate's Offset says only
        // what was measured (Y2YBTS's review of #2489).
        const offsetFact = plate.facts.find(fact => fact.label === offset?.name);
        expect("its plate's offset doesn't say the side again",
            offsetFact?.value === offset?.note, JSON.stringify(offsetFact));
    }

    // The zone's drawer at fixed moments, as Zones.changesSaid's cases in
    // answers/times.js hold them: a zone that never changes says so once,
    // leaving After That out, and past the last change kept After That
    // says the years end, with nothing joined to it.
    function asZoneDrawn() {
        const table = clocks.loaded();
        const never = clocks.timeWord("time:zone", "never");
        // A zone missing from the table would read as one that never
        // changes, so each is first found there.
        expect("the zone table holds the zones the drawer is asked of",
            !!table.zones["Asia/Tokyo"] && !!table.zones["America/Toronto"],
            JSON.stringify(Object.keys(table.zones ?? {}).length));
        const facts = (id, when) => {
            const zone = clocks.zoneThing({ rows: [] }, table.zones[id], Date.parse(when));
            return typeof zone.drawer === "function" ? zone.drawer().facts : zone.drawer.facts;
        };
        const fact = (drawn, id) => drawn.find(one => one.label === Words.name(`time:zone:${id}`));
        const tokyo = facts("Asia/Tokyo", "2026-01-15T12:00:00Z");
        expect("a zone that never changes says so once, with no After That",
            never !== "" && fact(tokyo, "next")?.value === never && !fact(tokyo, "after"),
            JSON.stringify(tokyo));
        const late = facts("America/Toronto", "2045-04-01T12:00:00Z");
        expect("past the last change kept, After That says the years end",
            /^\d{1,2} [A-Z][a-z]{2}( \d{4})? \d{2}:\d{2} \u00b7 .+$/.test(fact(late, "next")?.value)
                && fact(late, "after")?.value === never,
            JSON.stringify(late));
    }

    // The time here and the date as Now shows them: each wearing its own
    // place's glyph, as every row of Now does; the zone a figure copying
    // its name, never a step of copies alone (Joel, 2026-11-11), its
    // drawer's next change said as the launcher says a day with its time
    // ("14 Mar 2027 03:00"), then what it turns to after a middle dot; the
    // zone's plate with an eyebrow, as every plate has; and a day's number
    // copied as a figure to paste, with nothing grouping it.
    function asNowShows() {
        const time = clocks.answer("time");
        const date = today.answer("date");
        expect("Time and Date wear their places' glyphs",
            !!Theme.glyph.clock && time.glyph === Theme.glyph.clock
                && !!Theme.glyph.date && date.glyph === Theme.glyph.date,
            `${time.glyph}, ${date.glyph}`);
        const zone = time.rows.find(row => row.name === Words.name("time:zone"));
        expect("the zone copies its name on Return",
            typeof zone.verbs !== "function" && zone.verb === "copy"
                && zone.copies() === zone.side, `${zone.verb} ${zone.side}`);
        const plate = typeof zone.drawer === "function" ? zone.drawer() : zone.drawer;
        const next = plate.facts.find(fact => fact.label === Words.name("time:zone:next"));
        expect("the zone's next change is a day and its time, then what it turns to",
            /^\d{1,2} [A-Z][a-z]{2}( \d{4})? \d{2}:\d{2}( \u00b7 .+)?$/.test(next?.value),
            JSON.stringify(next));
        // And the change after it, so Toronto's whole year shows: it turns
        // the zone back to the offset it stands at now, which the next
        // change doesn't. Zones.js's own cases hold the moments; this one
        // reads the clock, so it fails once the years zones.nix keeps end
        // within a year of the day it runs.
        const labels = plate.facts.map(fact => fact.label);
        const after = plate.facts.find(fact => fact.label === Words.name("time:zone:after"));
        const standing = plate.facts.find(fact => fact.label === Words.name("time:zone:offset"));
        const turnsBack = fact => (fact?.value ?? "").endsWith(`, ${standing?.value}`);
        expect("the change after the next follows it, turning the zone back",
            labels.indexOf(after?.label) === labels.indexOf(next?.label) + 1
                && /^\d{1,2} [A-Z][a-z]{2}( \d{4})? \d{2}:\d{2} \u00b7 .+$/.test(after?.value)
                && !!standing && turnsBack(after) && !turnsBack(next),
            JSON.stringify(plate.facts));
        // No field is shown twice between Time and Date (Joel), read from
        // the drawers and the rows the launcher draws.
        const fields = said => {
            const drawn = said.drawer();
            return drawn.facts.concat(drawn.nerd ?? []).map(fact => fact.label)
                .concat(said.rows.map(row => row.name));
        };
        const timeFields = fields(time);
        expect("no field is both Time's and Date's",
            timeFields.length > 0 && !fields(date).some(label => timeFields.includes(label)),
            `${timeFields.join(", ")} against ${fields(date).join(", ")}`);
        expect("the zone's plate has an eyebrow", (plate.eyebrow ?? "") !== "",
            JSON.stringify(plate));
        const numbers = ["today:unix-day", "today:julian", "today:mjd"].map(id => Words.name(id));
        const days = date.rows.filter(row => numbers.includes(row.name));
        expect("a day's number copies ungrouped",
            days.length === numbers.length && days.every(row => /^\d+$/.test(row.copy)),
            days.map(row => row.copy).join(", "));
    }

    // What the launcher reads by whatever is typed, or by a row's key: a
    // word every object has a member by names nothing, was called nothing
    // and is no thing of the vocabulary's, each table said by its name
    // where it fails; and what fills a name is said as it is. What the
    // tables should hold is read from the vocabulary rather than written
    // here, so a word renamed there fails nothing here.
    function asTyped() {
        const members = ["constructor", "__proto__", "toString", "hasOwnProperty"];
        const known = Object.keys(Words.things).map(id => Words.of(id));
        const answering = known.filter(thing => thing.answers.length > 0);
        const misnamed = answering.filter(thing =>
            thing.answers.some(word => Words.answerNames[word] !== thing.name));
        expect("answerNames names each word that asks an answer as its thing",
            answering.length > 0 && misnamed.length === 0,
            `${answering.length} asked, wrong for ${misnamed.map(thing => thing.id).join(", ")}`);
        const renamed = known.filter(thing => (thing.once ?? []).length > 0);
        const lost = renamed.filter(thing =>
            thing.once.some(old => Words.oldWords[old.toLowerCase()] !== old));
        expect("oldWords keeps each name a thing had as it was written",
            renamed.length > 0 && lost.length === 0,
            `${renamed.length} renamed, wrong for ${lost.map(thing => thing.id).join(", ")}`);
        const things = members.map(word => Words.of(word));
        expect("a row's key that is a member's name is said as itself",
            things.every((thing, at) => thing.id === members[at] && thing.name === members[at]
                && thing.parts.length === 0),
            things.map(thing => String(thing.name)).join(", "));
        const tables = [["answerNames", Words.answerNames], ["oldWords", Words.oldWords],
            ["things", Words.things], ["made", Words.made]];
        for (const [table, read] of tables) {
            const found = members.filter(word => read[word] !== undefined);
            expect(`${table} holds nothing for a member every object has`,
                found.length === 0, found.join(", "));
        }
        // The reads the launcher makes of the two by what's typed, as it
        // titles an answer and says a name had: a member's name titles
        // nothing and was no name, and the vocabulary's own words read as
        // the tables hold them.
        const read = members.map(word =>
            `${Words.answerTitled(word)} ${JSON.stringify(Words.namesHad(word))}`);
        expect("a member's name titles no answer and was no thing's name",
            read.every(one => one === "undefined []"), read.join(", "));
        const untitled = answering.filter(thing =>
            thing.answers.some(word => Words.answerTitled(word) !== thing.name));
        const unsaid = renamed.filter(thing => thing.once.some(old => {
            const had = Words.namesHad(old.toLowerCase());
            return had.length !== 1 || had[0] !== old;
        }));
        expect("a word that asks an answer titles it as its thing, and a name had is said",
            untitled.length === 0 && unsaid.length === 0,
            `untitled ${untitled.map(thing => thing.id).join(", ")},`
                + ` unsaid ${unsaid.map(thing => thing.id).join(", ")}`);
        const braced = known.find(thing => /\{[a-z]+\}/.test(thing.name));
        const key = /\{([a-z]+)\}/.exec(braced?.name ?? "")?.[1] ?? "";
        const typed = "$& $$ $' $` {" + key + "}";
        const filled = key === "" ? "" : Words.name(braced.id, undefined, { [key]: typed });
        expect("what fills a name is said as it is",
            key !== "" && filled === braced.name.split(`{${key}}`).join(typed), filled);
    }
}
