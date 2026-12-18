// How the shell takes a place's rows as its daemon serves them ready,
// run in Qt's own JavaScript engine, the one the shell runs it in. The
// `the-launcher-words-each-ready-row-it-is-served` check copies the
// launcher's files checks/ready-rows.nix names, with what each imports in
// turn as checks/imports.nix says (checks/helpers.nix's copied), and
// tests/lib/Expect.js beside this file, and runs `qml -platform offscreen ready-rows.qml` over
// records made up here in the crate's wrapped form. Long because every
// case holds one form, the ready rows' (attachments' ready-rows.md), which
// changes as one, a copy asked for at Return with it.
import QtQuick
import "launcher/FirstRead.js" as FirstRead
import "launcher/Found.js" as Found
import "launcher/ReadyRows.js" as Ready
import "launcher/Presented.js" as Presented
import "launcher/KeysServed.js" as KeysServed
import "launcher/ActForms.js" as Forms
import "launcher/Moved.js" as Moved
import "launcher/Beneath.js" as Beneath
import "launcher/EmojiDrawer.js" as EmojiDrawer
import "launcher/EmojiSearch.js" as EmojiSearch
import "Fuzzy.js" as Fuzzy
import "Expect.js" as Expect

QtObject {
    // The launcher's words for times, as words.json's field.times gives
    // them, with the calendar's names and a zone said by its name.
    readonly property var said: ({
            now: "just now",
            minutes: "{minutes} min ago",
            yesterday: "yesterday",
            tomorrow: "tomorrow",
            today: "today",
            happening: "now",
            soon: "in {minutes} min",
            at: "at {time}",
            opened: "opened {when}",
            on: "on {day}",
            date: (date, format) => Qt.formatDate(date, format),
            zone: zone => `${zone}'s time`
        })

    // A test that throws ends as a failure, rather than leaving qml running.
    Component.onCompleted: {
        try {
            placing();
            wording();
            sides();
            drawers();
            ticking();
            insides();
            acting();
            moving();
            copyingAsked();
            beneath();
            keywording();
            searching();
            foundHead();
            emojiAsked();
            madeInside();
            firstRead();
            Qt.exit(0);
        } catch (error) {
            Expect.fail(`${error}`);
        }
    }

    function record(key, order) {
        return { key: key, kind: "row", row: { thing: `quest:${key}`, order: order } };
    }

    // An unread side waiting for its first figure of a watch (launcher/FirstRead.js), the
    // clock stepped here: what a row draws at each moment after the watch's first answer.
    function firstRead() {
        const unread = [{ said: "\u2026", muted: true }];
        const side = said => [{ said: said }];
        // The one row these cases watch, served `items` at its side and `parts` with it.
        const drawn = (rows, items, now, parts) =>
            FirstRead.drawn(rows, "health", { items, parts }, now);
        // What the row draws at each of `steps`, `[now, served]`, of a watch begun over a
        // row that last drew `held`, or nothing where `held` is null.
        const watched = (held, steps) => {
            const rows = FirstRead.unwatched();
            if (held !== null) {
                drawn(rows, side(held), 0);
            }
            FirstRead.begun(rows);
            return steps.map(([now, served]) => {
                if (served !== null) {
                    FirstRead.heard(rows, now);
                }
                const drew = drawn(rows, served ?? unread, now);
                return [drew.items.map(one => one.said).join(" "), drew.wait];
            });
        };
        const first = 1000;
        Expect.same("a figure 20 ms after an unread first answer is drawn as if first, no mark",
            watched(null, [[first, unread], [first + 20, side("19+")]]), [["", 120], ["19+", 0]]);
        Expect.same("no figure by 200 ms, the mark is drawn from 120 ms and stands",
            watched(null, [[first, unread], [first + 119, null], [first + 120, null],
                [first + 200, null]]), [["", 120], ["", 1], ["\u2026", 0], ["\u2026", 0]]);
        Expect.same("a row that drew a figure at the last watch keeps it until this one's comes",
            watched("257", [[first, unread], [first + 20, side("19+")]]),
            [["257", 120], ["19+", 0]]);
        Expect.same("and no longer than the wait: the mark stands from 120 ms, the old figure gone",
            watched("257", [[first, unread], [first + 119, null], [first + 120, null]]),
            [["257", 120], ["257", 1], ["\u2026", 0]]);
        Expect.same("a first answer that says a figure, or nothing, is drawn at once",
            [watched("257", [[first, side("none")]]), watched("257", [[first, []]])],
            [[["none", 0]], [["", 0]]]);
        Expect.same("a figure that goes unread later in the watch says so at once",
            watched(null, [[first, side("7")], [first + 10, unread]]), [["7", 0], ["\u2026", 0]]);
        Expect.same("and so does one that came inside the wait and went again inside it",
            watched(null, [[first, unread], [first + 20, side("7")], [first + 40, unread]]),
            [["", 120], ["7", 0], ["\u2026", 0]]);
        Expect.same("a second answer begins no wait of its own: the mark stands from the first's",
            watched(null, [[first, unread], [first + 60, unread], [first + 120, null]]),
            [["", 120], ["", 60], ["\u2026", 0]]);
        // What a row draws with its side, its mark, hue, graph and note, waits with it: held
        // alone, Health's words stood while its mark, colour and strip went and came back
        // with the figure (B3QV1X, 2026-12-15). Each step says which look it drew, told by
        // what the look holds and never by which object it is, and its side: `ill` is what
        // the row last drew, `well` what its figure comes wearing, and `unsaid` what the
        // daemon serves it unread.
        const looks = {
            ill: { glyph: "caution", hue: "alert", graph: { shape: "strip" }, note: "3 fail" },
            well: { glyph: "fine", hue: "program", graph: { shape: "bar" }, note: "" },
            unsaid: { glyph: "agent", hue: "muted", note: "" }
        };
        const lookNamed = parts => Object.keys(looks).find(name =>
            JSON.stringify(looks[name]) === JSON.stringify(parts)) ?? "none";
        const wearing = name => JSON.parse(JSON.stringify(looks[name]));
        // `held` is the side the row last drew, "" for a row drawn with none.
        const looked = (held, steps) => {
            const rows = FirstRead.unwatched();
            if (held !== null) {
                drawn(rows, held === "" ? [] : side(held), 0, wearing("ill"));
            }
            FirstRead.begun(rows);
            return steps.map(([now, served]) => {
                if (served !== null) {
                    FirstRead.heard(rows, now);
                }
                const figure = served !== null && served !== unread;
                const drew = drawn(rows, served ?? unread, now,
                    wearing(figure ? "well" : "unsaid"));
                return `${lookNamed(drew.parts)} ${drew.items.map(one => one.said).join(" ")}`;
            });
        };
        Expect.same("a row keeps the mark, hue, graph and note it drew with the side it keeps,"
            + " and lets them go with it: its figure inside the wait comes wearing its own",
            looked("257", [[first, unread], [first + 20, side("19+")]]), ["ill 257", "well 19+"]);
        Expect.same("with no figure all stand as drawn for the wait, then the unread row whole",
            looked("257", [[first, unread], [first + 119, null], [first + 120, null],
                [first + 200, null]]), ["ill 257", "ill 257", "unsaid \u2026", "unsaid \u2026"]);
        Expect.same("a row that drew nothing before is drawn as served but for its side, held"
            + " empty", looked(null, [[first, unread], [first + 20, side("19+")]]),
            ["unsaid ", "well 19+"]);
        Expect.same("a row that drew its look beside no side keeps the look, its side empty",
            looked("", [[first, unread], [first + 20, side("19+")]]), ["ill ", "well 19+"]);
        // A place may give a row a part of its look itself, made of the row served, as
        // Firmware gives a row with no hue the machine's: what it gave is kept beside the
        // served parts, and stands over what it gives of the row served unread.
        const strip = { shape: "strip" };
        Expect.same("a row's parts are its mark, hue, graph and note as served, and as its own"
            + " those of them its place gives it, no other field",
            [FirstRead.partsOf({ glyph: "caution", hue: "alert", graph: strip, note: "n",
                name: "Health" }, { hue: "machine", stays: true }),
                FirstRead.partsOf({ glyph: "agent" }, undefined)],
            [{ glyph: "caution", hue: "alert", graph: strip, note: "n", own: { hue: "machine" } },
                { glyph: "agent", hue: undefined, graph: undefined, note: undefined, own: {} }]);
        const worn = { glyph: "!", hue: "alert", note: "3 fail", graph: strip };
        Expect.same("a waiting row wears what its place gave it last over what it gives now, a"
            + " part given only now as kept, and nothing where its place gives none",
            [FirstRead.over(worn, { hue: "machine" }, { hue: "muted", stays: true }),
                FirstRead.over(worn, {}, { hue: "muted", note: "" }),
                FirstRead.over(worn, { graph: null }, undefined), FirstRead.over(worn, {}, {})],
            [{ hue: "machine" }, { hue: "alert", note: "3 fail" }, { graph: null }, {}]);
        const again = FirstRead.unwatched();
        FirstRead.heard(again, first);
        drawn(again, side("257"), first);
        FirstRead.begun(again);
        const later = first + 5000;
        FirstRead.heard(again, later);
        const kept = drawn(again, unread, later);
        Expect.same("a figure of the watch before isn't this watch's, whose wait runs from its"
            + " own first answer", [kept.items, kept.wait], [side("257"), 120]);
        drawn(again, side("19+"), later + 10);
        FirstRead.gone(again, "health");
        const back = drawn(again, unread, later + 20);
        Expect.same("a row gone and served again inside the wait has no figure of the watch",
            [back.items, back.wait], [[], 100]);
        const rows = FirstRead.unwatched();
        Expect.same("before its watch has answered a row is drawn as it's held, the mark too",
            drawn(rows, unread, first).items, unread);
        FirstRead.heard(rows, first);
        Expect.same("and a mark it last drew is what it keeps, never an empty slot after it",
            drawn(rows, unread, first + 1).items, unread);
        FirstRead.gone(rows, "health");
        Expect.same("a row gone from its place keeps nothing it drew",
            drawn(rows, unread, first + 2).items, []);
        Expect.same("a side saying the mark beside a figure is no unread side",
            [FirstRead.unread(unread), FirstRead.unread(unread.concat(side("7"))),
                FirstRead.unread([])], [true, false, false]);
    }

    // The rows made inside others, which a place lets go as the launcher
    // closes, its own rows kept (ReadyRows.qml's letGoInside, Beneath.js's madeInside).
    function madeInside() {
        const rows = {
            group: { name: "Animals" },
            cat: { name: "Cat", parent: "group" },
            loose: { name: "Loose", parent: "" },
            typed: { name: "Dog", parent: "group" }
        };
        const made = { group: {}, cat: {}, loose: {}, typed: null, gone: {} };
        Expect.same("only those inside another, made or made as nothing, are let go",
            Beneath.madeInside(made, key => rows[key] ?? null), ["cat", "typed"]);
    }

    // What Emoji lists while the history's answer to a key is asked
    // (launcher/EmojiSearch.js): the last answer's rows holding every
    // letter typed, only where what's typed goes on from that answer.
    function emojiAsked() {
        const emoji = (name, keywords) => ({
                name: name,
                prepared: Fuzzy.prepare(name),
                keywords: Fuzzy.prepare(keywords)
            });
        const last = [emoji("Grinning face", "cheerful grin"), emoji("Grinning cat", "pet"),
            emoji("Party popper", "tada")];
        const names = rows => rows.map(row => row.name);
        Expect.same("a row stands where its name or its meaning holds every letter typed",
            names(EmojiSearch.holding(last, "grin c")), ["Grinning face", "Grinning cat"]);
        Expect.same("and none where neither does",
            names(EmojiSearch.holding(last, "grin z")), []);
        Expect.same("what's typed goes on from the last answer's words, folded as matched",
            [EmojiSearch.goesOn("Grin", "grin  c"), EmojiSearch.goesOn("grin c", "grin")],
            [true, false]);
        Expect.same("nothing goes on before any answer has come",
            EmojiSearch.goesOn(null, "grin"), false);
        const standing = EmojiSearch.whileAsked(last, "grinning c");
        Expect.same("those standing are graded as found by where words start",
            [names(standing.rows), standing.grade], [["Grinning face", "Grinning cat"], 0]);
        Expect.same("none standing is graded as a search finding nothing",
            EmojiSearch.whileAsked([], "grin"), { rows: [], grade: 3 });
    }

    function placing() {
        const held = {
            a: record("a", 1024),
            b: record("b", 2048),
            c: record("c", 3072),
            "summary:quests": { key: "summary:quests", kind: "summary", summary: { said: "3" } }
        };
        Expect.same("a record wrapped as a row gives its row", Ready.rowOf(held.a), held.a.row);
        Expect.same("a summary beside the rows gives none", Ready.rowOf(held["summary:quests"]),
            null);
        // An answer of his that reached nobody rides the agents daemon's listing under
        // a kind of its own with no `row` (ruled 2026-12-17), so a place that is told
        // one, a shell from before it among them, makes no row of it.
        const ungiven = { key: "answer-ungiven:agents:GONEA:question@1:1",
            kind: "answer-ungiven", address: "GONEA", answeredAt: 1, letGoAt: 2,
            ask: { key: "want:agents:GONEA", kind: "want", title: "Ended" } };
        Expect.same("an answer that reached nobody gives no row and is placed nowhere",
            [Ready.rowOf(ungiven), Ready.placed([], Object.assign({ [ungiven.key]: ungiven },
                held), [ungiven.key, "a"], [])], [null, ["a"]]);
        let keys = Ready.placed([], held, ["c", "summary:quests", "a", "b"], []);
        Expect.same("a whole answer is placed by order, and only its rows", keys,
            ["a", "b", "c"]);
        held.c = record("c", 1536);
        const before = keys;
        keys = Ready.placed(keys, held, ["c"], []);
        Expect.same("a row moved midway between two goes between them", keys, ["a", "c", "b"]);
        Expect.same("and the list before is left as it was", before, ["a", "b", "c"]);
        held.d = record("d", 0);
        delete held.b;
        keys = Ready.placed(keys, held, ["d"], ["b"]);
        Expect.same("a new row takes its place and a row gone is let go", keys,
            ["d", "a", "c"]);
        held.e = record("e", 1024);
        keys = Ready.placed(keys, held, ["e"], []);
        Expect.same("a row ordered as another goes after it", keys, ["d", "a", "e", "c"]);
    }

    function wording() {
        const now = new Date(2026, 10, 11, 14, 0).getTime();
        const at = (day, hour, minute) => new Date(2026, 10, day, hour, minute).getTime();
        const minutes = count => now - count * 60_000;
        const say = time => Ready.timeSaid(time, now, said);
        Expect.same("came within a minute", say({ at: now - 30_000, as: "came" }), "just now");
        Expect.same("came within the hour", say({ at: minutes(12), as: "came" }), "12 min ago");
        Expect.same("came earlier today", say({ at: at(11, 9, 5), as: "came" }), "09:05");
        Expect.same("came yesterday", say({ at: at(10, 9, 5), as: "came" }), "yesterday");
        Expect.same("opened", say({ at: minutes(12), as: "opened" }), "opened 12 min ago");
        Expect.same("a meeting on", say({ at: minutes(10), until: minutes(-20), as: "meeting" }),
            "now");
        Expect.same("a meeting within the hour", say({ at: minutes(-20), as: "meeting" }),
            "in 20 min");
        Expect.same("a meeting later today", say({ at: at(11, 16, 0), as: "meeting" }),
            "at 16:00");
        Expect.same("a meeting tomorrow", say({ at: at(12, 9, 0), as: "meeting" }),
            "tomorrow at 09:00");
        Expect.same("an all-day meeting today",
            say({ at: at(11, 0, 0), allDay: true, as: "meeting" }), "today");
        Expect.same("a meeting over today says when it was held",
            say({ at: at(11, 10, 0), until: at(11, 11, 0), as: "meeting" }), "10:00");
        Expect.same("a meeting over before today says its day and time",
            say({ at: at(10, 10, 0), until: at(10, 11, 0), as: "meeting" }), "yesterday 10:00");
        Expect.same("a moment today", say({ at: at(11, 9, 5), as: "moment" }), "09:05");
        Expect.same("a moment on another day", say({ at: at(10, 9, 5), as: "moment" }),
            "yesterday 09:05");
        // A copy that's a time is worded as Return copies it, by the clock
        // then, not as it was served (Y2YBTS, 2026-11-14, be74ab9e).
        const moment = { at: at(11, 9, 5), as: "moment" };
        Expect.same("a copy that's a time copies what its side says",
            Ready.copyOf({ key: "verb:copy", copy: moment }, now, said),
            Ready.itemSaid(moment, now, said));
        Expect.same("a copy of words copies them as served",
            Ready.copyOf({ key: "verb:copy", copy: "6,500 K" }, now, said), "6,500 K");
        const sunrise = { key: "verb:copy", copy: { at: at(12, 7, 12), as: "moment" } };
        Expect.same("served before midnight and copied then, it's tomorrow",
            Ready.copyOf(sunrise, at(11, 23, 50), said), "tomorrow 07:12");
        Expect.same("copied after midnight, it's today",
            Ready.copyOf(sunrise, at(12, 0, 10), said), "07:12");
        Expect.same("dated this year", say({ at: at(11, 9, 5), as: "dated" }),
            "Wednesday 11 November, 09:05");
        Expect.same("dated another year",
            say({ at: new Date(2025, 0, 5, 9, 5).getTime(), as: "dated" }),
            "Sunday 5 January 2025, 09:05");
        Expect.same("ago", say({ at: minutes(180), as: "ago" }), "3 h");
        Expect.same("lasted", say({ at: now - (3 * 24 + 2) * 3_600_000, as: "lasted" }),
            "3 d 2 h");
        Expect.same("a day this year", say({ at: new Date(2026, 9, 22).getTime(), as: "day" }),
            "22 Oct");
        Expect.same("a day another year",
            say({ at: new Date(2025, 0, 5).getTime(), as: "day" }), "5 Jan 2025");
        // A day alone in a note, as the Home Network's last speed test is
        // said, the whole phrase the shell's, so today never reads "on today".
        Expect.same("on a day today", say({ at: at(11, 9, 5), as: "on" }), "today");
        Expect.same("on a day yesterday", say({ at: at(10, 9, 5), as: "on" }), "yesterday");
        Expect.same("on a day this week", say({ at: at(5, 10, 52), as: "on" }), "on Thursday");
        Expect.same("on a day this year", say({ at: new Date(2026, 9, 28).getTime(), as: "on" }),
            "on 28 Oct");
        Expect.same("on a day another year",
            say({ at: new Date(2025, 10, 13).getTime(), as: "on" }), "on 13 Nov 2025");
        Expect.same("a time somewhere else", say({ zone: "Europe/Oslo", as: "zone" }),
            "Europe/Oslo's time");
        Expect.same("a form it doesn't know says nothing", say({ at: now, as: "someday" }), "");
    }

    function sides() {
        const now = new Date(2026, 10, 11, 14, 0).getTime();
        const morning = new Date(2026, 10, 11, 9, 5).getTime();
        const side = [{ said: "3 sessions" }, { at: now - 3 * 3_600_000, as: "ago" }, { said: "" }];
        Expect.same("a side's items are joined by a dot, those saying nothing left out",
            Ready.sideSaid(side, now, said), "3 sessions \u00b7 3 h");
        Expect.same("no side says nothing", Ready.sideSaid(undefined, now, said), "");
        Expect.same("each item is kept apart with its width and its hue", Ready.sideItems([
                { said: "71 \u00b0C", keep: 3 }, { said: "29 \u00b0C below high", hue: "warning" },
                { said: "" }
            ], now, said), [{ said: "71 \u00b0C", keep: 3 },
                { said: "29 \u00b0C below high", hue: "warning" }]);
        // An answered secret ask's side, as secret-asks serves it: how it
        // stands, then when it came, each with the width it keeps.
        Expect.same("an answered ask's side says how it stands and when it came",
            Ready.sideItems([{ said: "released", keep: 2 }, { at: morning, as: "came", keep: 1 }],
                now, said), [{ said: "released", keep: 2 }, { said: "09:05", keep: 1 }]);
        // A folder said among other words, as a closed orchestrator's gone one, names its
        // path, so a narrow row folds the path from its middle (Reading.js's itemWays) and
        // keeps the words about it, where a cut from the right lost "is gone" first.
        const gone = { said: "~/src/lamp-room is gone", keep: 4, path: "~/src/lamp-room" };
        Expect.same("a side item's path passes through with what it keeps",
            Ready.sideItems([gone], now, said), [gone]);
        Expect.same("a time worded into its words",
            Ready.itemSaid({ at: morning, as: "moment", said: "since {time}" }, now, said),
            "since 09:05");
        // An answer's fact is the cell's own words, then the daemon's place for when it
        // came: a cell that says {time} itself is quoted as it said it (a council,
        // 2026-12-14).
        Expect.same("a time is worded into the last place its words hold for one",
            Ready.itemSaid({ at: morning, as: "moment",
                said: "It says closed {time} on its row \u00b7 {time}" }, now, said),
            "It says closed {time} on its row \u00b7 09:05");
        Expect.same("a time whose words hold no place for it is said alone",
            Ready.itemSaid({ at: morning, as: "moment", said: "since" }, now, said), "09:05");
        Expect.same("a note of words is said as it is",
            Ready.noteSaid("a password", now, said), "a password");
        Expect.same("a note that's a time is worded",
            Ready.noteSaid({ at: morning, as: "moment", said: "since {time}" }, now, said),
            "since 09:05");
        Expect.same("a note of items is said as a side is", Ready.noteSaid([{ said: "11.9 Mb/s up" },
            { at: now - 86_400_000, as: "on" }, { said: "" }, { said: "1 outage" }], now, said),
            "11.9 Mb/s up \u00b7 yesterday \u00b7 1 outage");
        // A meeting's Maybe says in the foot how Joel stands (the google daemon's).
        Expect.same("a row's state is said as served",
            Ready.stateOf({ state: "going" })(), "going");
        Expect.same("a row serving none has none", Ready.stateOf({ name: "Maybe" }), undefined);
    }

    function drawers() {
        const now = new Date(2026, 10, 11, 14, 0).getTime();
        Expect.same("no drawer served is none", Ready.drawerOf(undefined, now, said), null);
        const drawer = Ready.drawerOf({
            eyebrow: "quest",
            title: "A Launcher That Fits",
            facts: [
                { heading: "Sessions" },
                { name: "Touched", at: now - 12 * 60_000, as: "came" },
                { name: "Id", said: "Y2YBTS", identifies: true, qualifier: "quest", hue: "alert" }
            ],
            body: "Rows served ready."
        }, now, said);
        Expect.same("a drawer is drawn with its facts worded", drawer, {
            title: "A Launcher That Fits",
            facts: [
                { heading: "Sessions" },
                { label: "Touched", value: "12 min ago" },
                { label: "Id", value: "Y2YBTS", qualifier: "quest", identifies: true, hue: "alert" }
            ],
            body: "Rows served ready.",
            eyebrow: "quest"
        });
        // A node's who joined and left: each fact named by when, worded
        // as its value's time is.
        Expect.same("a fact named by a time has it worded", Ready.drawerOf({
            title: "Den",
            facts: [{ name: { at: now - 12 * 60_000, as: "ago" }, said: "phone 1 left" }]
        }, now, said).facts, [{ label: "12 min", value: "phone 1 left" }]);
        // A budget's: its eyebrow names it as written, a fact says words,
        // and one carries its meter.
        const meter = { shape: "stroke", values: [0.4], warn: false };
        Expect.same("a drawer naming the world keeps its meters and words", Ready.drawerOf({
            eyebrow: "Personal",
            eyebrowNames: true,
            title: "This Week",
            facts: [
                { name: "Used", said: "$40 of $100", figure: meter },
                { name: "Covers", said: "Personal work", words: true }
            ]
        }, now, said), {
            title: "This Week",
            facts: [
                { label: "Used", value: "$40 of $100", figure: meter },
                { label: "Covers", value: "Personal work", words: true }
            ],
            body: "",
            eyebrow: "Personal",
            eyebrowNames: true
        });
        // A Slack message's: its body is prose, as served, and a drawer
        // saying anything else of it isn't.
        Expect.same("a drawer of prose says so", Ready.drawerOf({
            title: "Ada Lovelace",
            body: "can you check the build",
            prose: true
        }, now, said), {
            title: "Ada Lovelace",
            facts: [],
            body: "can you check the build",
            prose: true
        });
        Expect.same("only a drawer served as prose is", Ready.drawerOf({
            title: "Ada Lovelace",
            prose: "yes"
        }, now, said), { title: "Ada Lovelace", facts: [], body: "" });
        // A cell's while it asks him: its name whole over its ask, which is cut to its
        // lines at rest, and a landing's that asks, whole with its prose.
        Expect.same("a drawer whose title is whole says so", Ready.drawerOf({
            title: "A Quest Named at Length",
            body: "Which way?",
            prose: true,
            wholeTitle: true
        }, now, said), {
            title: "A Quest Named at Length",
            facts: [],
            body: "Which way?",
            prose: true,
            wholeTitle: true
        });
        Expect.same("a drawer shown whole says so", Ready.drawerOf({
            title: "A Landing",
            prose: true,
            whole: true
        }, now, said), { title: "A Landing", facts: [], body: "", prose: true, whole: true });
        // An emoji's: its code points are raw, folded behind za.
        const code = [{ label: "Code Points", value: "U+1F469 U+200D U+1F4BB" }];
        Expect.same("a drawer keeps its nerdy bits", Ready.drawerOf({
            title: "Woman technologist",
            nerd: code
        }, now, said), { title: "Woman technologist", facts: [], body: "", nerd: code });
        // The agents daemon's three drawers, a cell's, a network's and a
        // machine's, fold facts: one shape wherever a fact sits, so a time
        // behind the fold is worded as one in front is (B3QV1X, 2026-12-14).
        const changed = new Date(2026, 10, 11, 9, 5).getTime();
        const folds = (title, nerd) => Ready.drawerOf({ title, nerd }, now, said).nerd;
        Expect.same("a cell's fold is its facts, one that identifies kept so",
            folds("Tide Tables", [{ name: "Model", said: "claude-opus-5" },
                { name: "Session", said: "s-tide01", identifies: true }]),
            [{ label: "Model", value: "claude-opus-5" },
                { label: "Session", value: "s-tide01", identifies: true }]);
        Expect.same("a network's fold words when it last changed",
            folds("Reef Survey", [{ name: "Shape", said: "working together" },
                { name: "Last Changed", as: "moment", at: changed }]),
            [{ label: "Shape", value: "working together" },
                { label: "Last Changed", value: "09:05" }]);
        Expect.same("a machine's fold is its facts",
            folds("heron", [{ name: "Name", said: "heron" }]),
            [{ label: "Name", value: "heron" }]);
        const items = [{ said: "in ~/Videos/Recordings", keep: 2, path: "~/Videos/Recordings" },
            { said: "video", keep: 1 }];
        const shown = Ready.drawerOf({
            title: "take.mp4",
            facts: [],
            preview: { picture: "/run/frame.png", across: 640, down: 360 },
            eyebrowItems: items,
            eyebrowNames: true
        }, now, said);
        Expect.same("a drawer's picture and its eyebrow's parts pass through as served", shown, {
            title: "take.mp4",
            facts: [],
            body: "",
            preview: { picture: "/run/frame.png", across: 640, down: 360 },
            eyebrowItems: items,
            eyebrowNames: true
        });
        Expect.same("nothing served of them is none",
            Object.keys(Ready.drawerOf({ title: "plain" }, now, said)), ["title", "facts", "body"]);
        Expect.same("a notice's drawer keeps how its words are drawn", Ready.drawerOf({
            eyebrow: "Slack", eyebrowNames: true, title: "Ana", body: "<b>hi</b>",
            styled: true, prose: true, picture: "file:///p.png", facts: []
        }, now, said), { title: "Ana", facts: [], body: "<b>hi</b>", eyebrow: "Slack",
            styled: true, picture: "file:///p.png", eyebrowNames: true, prose: true });
    }

    function insides() {
        const held = {
            net: record("net", 1024),
            off: record("off", 2048),
            band: { key: "band", kind: "row", row: { parent: "net", order: 1024 } },
            ip: { key: "ip", kind: "row", row: { parent: "net", order: 512 } },
            "drawer:wifi:net": { key: "drawer:wifi:net", kind: "drawer",
                drawer: { title: "Lantern" } }
        };
        const keys = Ready.placed([], held, Object.keys(held), []);
        Expect.same("a place's own rows are those inside none", Ready.inside(keys, held, ""),
            ["net", "off"]);
        Expect.same("the rows inside one are those naming it, in their order",
            Ready.inside(keys, held, "net"), ["ip", "band"]);
        Expect.same("a row with none inside has none", Ready.inside(keys, held, "off"), []);
        Expect.same("a drawer served apart is read by the key its row names",
            Ready.drawerServed({ drawer: "drawer:wifi:net" }, held), { title: "Lantern" });
        Expect.same("a drawer named but not yet served is none yet",
            Ready.drawerServed({ drawer: "drawer:wifi:gone" }, held), null);
        Expect.same("a drawer of the row's own is its own",
            Ready.drawerServed({ drawer: { title: "Own" } }, held), { title: "Own" });
        Expect.same("a row saying only that it has a drawer has the one its place makes of it",
            Ready.drawerServed({ drawer: true, name: "Grin" }, held, row => ({ title: row.name })),
            { title: "Grin" });
        Expect.same("one whose place makes none has none",
            Ready.drawerServed({ drawer: true }, held), null);

        // An emoji's drawer, made by the shell from the row the clipboard's history serves
        // (launcher/EmojiDrawer.js), as it served each one beside its row until 2026-11-23.
        const drawerWords = { keywords: "Keywords", code: "Code Points" };
        const technologist = {
            name: "Woman technologist",
            keywords: ["coder", "software"],
            drawer: true,
            held: { emoji: "\u{1F469}\u200D\u{1F4BB}", group: "People & Body" }
        };
        Expect.same("an emoji's drawer says its group, its name, its keywords and its code points",
            EmojiDrawer.made(technologist, drawerWords), {
                eyebrow: "People & Body",
                eyebrowNames: true,
                title: "Woman technologist",
                facts: [{ name: "Keywords", said: "coder, software", words: true }],
                nerd: [{ label: "Code Points", value: "U+1F469 U+200D U+1F4BB" }]
            });
        Expect.same("one with no keywords says none",
            EmojiDrawer.made({ name: "Melting face", keywords: [],
                held: { emoji: "\u{1FAE0}", group: "Smileys & Emotion" } }, drawerWords).facts,
            []);
        Expect.same("a code point under four hex digits is padded to four, as a keycap's",
            EmojiDrawer.points("#\uFE0F\u20E3"), "U+0023 U+FE0F U+20E3");

        // What a row's parts are made of, so a closing makes again only the
        // spots of a row whose stamp moved (launcher/Spots.js).
        const stamp = Ready.stampOf(keys, held, "net");
        Expect.same("a row's stamp holds while nothing it's made of changes",
            Ready.stampOf(keys, held, "net"), stamp);
        const banded = Object.assign({}, held, {
            band: { key: "band", kind: "row", row: { parent: "net", order: 1024, name: "5 GHz" } }
        });
        Expect.same("a part inside it changing moves it",
            Ready.stampOf(keys, banded, "net") === stamp, false);
        const drawn = Object.assign({}, held, { net: { key: "net", kind: "row",
            row: { thing: "quest:net", order: 1024, drawer: "drawer:wifi:net" } } });
        const drawnStamp = Ready.stampOf(keys, drawn, "net");
        drawn["drawer:wifi:net"] = { key: "drawer:wifi:net", kind: "drawer",
            drawer: { title: "Lantern 5G" } };
        Expect.same("so does the drawer it names apart",
            Ready.stampOf(keys, drawn, "net") === drawnStamp, false);
        Expect.same("another row changing leaves it",
            Ready.stampOf(keys, Object.assign({}, held, { off: record("off", 4096) }), "net"),
            stamp);
        Expect.same("a key holding no row has none", Ready.stampOf(keys, held, "drawer:wifi:net"),
            null);
    }

    // A copy whose words its daemon gives only at Return, as a spend
    // report's whole markdown, which changes with each of its figures:
    // answered, refused or not answered in time, each said, never a
    // silent nothing (Y2YBTS, 2026-11-18, 00b48fb4).
    function copyingAsked() {
        const asking = { ask: "copy", report: "today/model" };
        const report = { key: "verb:copy", copy: { ask: asking } };
        Expect.same("a copy asked for is a copy, Return's to do and y's to take",
            [Ready.actForm(report), Forms.copyAsked(report)], ["copy", true]);
        Expect.same("and it carries no words of its own",
            Ready.copyOf(report, 0, said), "");
        // A Wayland program sets the clipboard only while it holds the keys,
        // so Return keeps the launcher until the answer, where a copy
        // carrying its words closes it.
        Expect.same("Return keeps the launcher for a copy asked for, and only that copy",
            [Ready.leaving(report), Ready.leaving({ key: "verb:copy", copy: "hi" }).stays],
            [{ stays: true, now: false, later: false }, false]);
        Expect.same("a copy carrying its words, or a time, asks nothing",
            [{ key: "verb:copy", copy: "hi" }, { key: "verb:copy", copy: { at: 0, as: "moment" } },
                { key: "verb:copy", copy: { ask: "copy" } }].map(Forms.copyAsked),
            [false, false, false]);
        Expect.same("a copy asking anything but its words, as an act, isn't one",
            Forms.copyAsked({ key: "verb:copy", copy: { ask: { ask: "act", act: "run" } } }),
            false);
        const heard = [];
        const answering = answer => ({ ask: (sent, then) => {
            heard.push(sent);
            then(answer);
        } });
        const ended = [];
        const copied = words => ended.push(["copied", words]);
        const refused = answer => ended.push(["refused", answer]);
        Forms.askCopy(report, answering({ id: "ask-1", copy: "## Spend" }), copied, refused)();
        Expect.same("answered, it copies the answer's words, once, even past the wait",
            [heard, ended], [[asking], [["copied", "## Spend"]]]);
        ended.length = 0;
        const no = { id: "ask-2", error: { code: "no-line", said: "no longer there" } };
        Forms.askCopy(report, answering(no), copied, refused);
        Expect.same("refused, it says the daemon's refusal and copies nothing", ended,
            [["refused", no]]);
        ended.length = 0;
        Forms.askCopy(report, answering({ id: "ask-3", done: true }), copied, refused);
        Expect.same("an answer with no words is said as no answer", ended, [["refused", null]]);
        ended.length = 0;
        Forms.askCopy(report, answering({ id: "ask-3", copy: "" }), copied, refused);
        Expect.same("nor do empty words copy, said as no answer", ended, [["refused", null]]);
        ended.length = 0;
        let late = null;
        const waiting = { ask: (sent, then) => {
            late = then;
        } };
        const gaveUp = Forms.askCopy(report, waiting, copied, refused);
        Expect.same("still waiting, nothing is said yet", ended, []);
        gaveUp();
        late({ id: "ask-4", copy: "## Spend" });
        Expect.same("not answered in time, it says so, and a late answer copies nothing", ended,
            [["refused", null]]);
        ended.length = 0;
        const overtaken = Forms.askCopy(report, waiting, copied, refused);
        overtaken(true);
        late({ id: "ask-5", copy: "## Spend" });
        Expect.same("overtaken by a newer copy, it ends saying nothing and copies nothing", ended,
            []);
        Forms.askCopy(report, null, copied, refused)();
        Expect.same("with no connection it says no answer at once, and only once", ended,
            [["refused", null]]);
        ended.length = 0;
        const closed = { error: { code: "closed", said: "closed first" } };
        Forms.askCopy(report, waiting, copied, refused)(closed);
        late({ id: "ask-6", copy: "## Spend" });
        Expect.same("ended by the launcher closing, it says why, and a late answer copies nothing",
            ended, [["refused", closed]]);
        const stood = ["spend", 1, "cut", "return:copy", null, false, 3, false];
        const moved = at => stood.map((part, here) => here === at ? "other" : part);
        Expect.same("standing still, it hasn't moved on; any one part changed, it has",
            [Forms.movedOn(stood, stood.slice())].concat([0, 1, 2, 3, 4, 5, 6]
                .map(at => Forms.movedOn(stood, moved(at)))),
            [false, true, true, true, true, true, true, true]);
        Expect.same("rows held still counts only as begun since, as y over visual ends it",
            [Forms.movedOn(stood, moved(7)), Forms.movedOn(moved(7), stood)], [true, false]);
        const at = () => ({ typed: "spend", held: [{ row: { key: "week" } }],
            matches: [{ key: "model" }, { key: "return:copy" }], current: 1, acted: null,
            lettingGo: false, holdingRows: false });
        const moves = [
            l => { l.typed = "spend x"; }, l => { l.held = []; },
            l => { l.held = [{ row: { key: "day" } }]; }, l => { l.current = 0; },
            l => { l.acted = { key: "return:copy" }; }, l => { l.lettingGo = true; },
            l => { l.holdingRows = true; }];
        const was = Forms.standing(at(), 3);
        Expect.same("each part of where he stands, changed, is moving on",
            moves.map(move => {
                const now = at();
                move(now);
                return Forms.movedOn(was, Forms.standing(now, 3));
            }).concat([Forms.movedOn(was, Forms.standing(at(), 4))]),
            [true, true, true, true, true, true, true, true]);
        const above = at();
        above.matches = [{ key: "day" }].concat(above.matches);
        above.current = 2;
        Expect.same("rows come above it, he's still on the row he was",
            Forms.movedOn(was, Forms.standing(above, 3)), false);
        Expect.same("a flash after the wait finds its rows where they've moved, the gone left out",
            Forms.placesOf(["return:copy", "gone", "model"], above.matches), [2, 1]);
        yankingAsked();
    }

    // y over rows holding a copy asked for: it copies the rest, says it,
    // and flashes only what it copied (ActForms.js's yanking).
    function yankingAsked() {
        const words = { alone: "alone", allAlone: "all alone", noCopy: "none" };
        const copy = (at, alone) => ({ at, action: { alone } });
        const two = [copy(0, false), copy(1, true), copy(2, false)];
        const did = done => [done.text, done.run === null, done.says, done.flashed, done.later];
        Expect.same("y over the rest copies their words, says one copies alone, flashes the rest",
            did(Forms.yanking(two, "a\nc", words)), ["a\nc", true, "alone", [0, 2], []]);
        Expect.same("y over copies all asked for copies nothing, says so, flashes none",
            did(Forms.yanking([copy(0, true), copy(1, true)], "", words)),
            ["", true, "all alone", [], []]);
        Expect.same("y over one asked for and one with no words says there's nothing to copy",
            did(Forms.yanking([copy(0, true), copy(1, false)], "", words)),
            ["", true, "none", [], []]);
        const one = copy(4, true);
        const alone = Forms.yanking([one], "", words);
        Expect.same("y over one asked for runs its own act, flashing it only once it's copied",
            [alone.run === one.action, alone.says, alone.flashed, alone.later],
            [true, "", [], [4]]);
        const picture = copy(5, false);
        const own = Forms.yanking([picture], "", words);
        Expect.same("y over one with no words, as a picture, runs its own act and flashes it",
            [own.run === picture.action, own.flashed, own.later], [true, [5], []]);
        Expect.same("y over plain copies says nothing more and flashes each",
            did(Forms.yanking([copy(0, false), copy(1, false)], "a\nb", words)),
            ["a\nb", true, "", [0, 1], []]);
        Expect.same("y over copies with no words says there's nothing to copy",
            did(Forms.yanking([copy(0, false), copy(1, false)], "", words)),
            ["", true, "none", [], []]);
    }

    function acting() {
        const acts = [
            { key: "verb:wifi-leave", ask: { ask: "act", act: "leave" } },
            { key: "verb:copy:copy", copy: "10.0.0.2" },
            { key: "verb:open", open: "https://example.org" },
            { key: "verb:details", step: "drawer" },
            { key: "verb:more", step: "rows" },
            { key: "verb:spawn", run: ["sh"] },
            { ask: { ask: "act" } },
            { key: "verb:open", open: "" },
            { key: "verb:notice:goTo", go: "Slack" },
            { key: "verb:notice:goTo", go: "" },
            { key: "verb:copy:sunrise", copy: { at: 0, as: "moment" } },
            { key: "verb:copy:said", copy: { said: "07:12" } }
        ];
        Expect.same("each act is known by its form", acts.map(Ready.actForm),
            ["ask", "copy", "open", "step", "step", "", "", "", "go", "", "copy", ""]);
        Expect.same("only the acts the shell can do are offered, in their order",
            Ready.actsOf({ acts: acts }).map(act => act.key), ["verb:wifi-leave",
                "verb:copy:copy", "verb:open", "verb:details", "verb:more",
                "verb:notice:goTo", "verb:copy:sunrise"]);
        const going = acts[8];
        const slack = { id: "Slack" };
        Expect.same("going to a program with a window open goes to its window",
            Ready.going(going, { slack: { id: 9 } }, slack), { window: 9 });
        Expect.same("with only its entry, it opens the program",
            Ready.going(going, { foot: { id: 7 } }, slack), { entry: slack });
        Expect.same("with neither, Return does nothing", Ready.going(going, {}, null), null);
        const roles = { agent: "A", bell: "B" };
        Expect.same("a mark is its role's glyph, or its own code point served in hex",
            ["agent", { code: "f198" }, "absent", { code: "" }, { code: "zz" }, null]
                .map(glyph => Ready.glyphOf(glyph, roles)),
            ["A", "\uf198", "", "", "", ""]);
        const worded = { name: "Open the Link", glyph: "L" };
        Expect.same("an act is said in its key's words where it's served none",
            Ready.actWorded(acts[0], worded, roles),
            { name: "Open the Link", glyph: "L", side: "", actKey: "" });
        Expect.same("and in its sender's where it is", Ready.actWorded({
            key: "verb:notice:reply", name: "Reply", glyph: "agent" }, worded, roles),
            { name: "Reply", glyph: "A", side: "", actKey: "" });
        Expect.same("an act takes the key its words give it", Ready.actWorded({
            key: "verb:refuse" }, { name: "Refuse It", glyph: "L", actKey: "r" }, roles),
            { name: "Refuse It", glyph: "L", side: "", actKey: "r" });
        const reads = { ask: "mark", notices: [7], read: true };
        Expect.same("an act the shell does sends its also once done", [
            { key: "verb:notice:goTo", go: "slack", also: reads },
            { key: "verb:open", open: "https://example.org", also: reads },
            { key: "verb:copy", copy: "hi", also: reads }].map(Ready.alsoOf),
            [reads, reads, reads]);
        Expect.same("and one served saying a key made it is sent saying none, as no key did",
            Ready.alsoOf({ key: "verb:copy", copy: "hi",
                also: { ask: "pause", address: "TIDE01", keyed: true } }),
            { ask: "pause", address: "TIDE01" });
        Expect.same("an ask, a step or an act with none sends nothing besides", [
            { key: "verb:a", ask: { ask: "act" }, also: reads },
            { key: "verb:more", step: "rows", also: reads },
            { key: "verb:copy", copy: "hi" }].map(Ready.alsoOf), [null, null, null]);
        Expect.same("a link says its host at its side", Ready.actWorded({
            key: "verb:notice:link", side: "github.com" }, worded, roles),
            { name: "Open the Link", glyph: "L", side: "github.com", actKey: "" });
        const linkTo = href => ({ key: "verb:notice:link", open: href });
        const repeated = {};
        Expect.same("a key a row holds once stays bare, and two alike go by their targets",
            Ready.actKeys([linkTo("https://a.org"), linkTo("https://b.org"),
                { key: "verb:notice:read", ask: { ask: "mark" } }], repeated),
            ["verb:notice:link:https://a.org", "verb:notice:link:https://b.org",
                "verb:notice:read"]);
        Expect.same("the first link gone, the second keeps its key, so the cursor stays on it",
            Ready.actKeys([linkTo("https://b.org")], repeated), ["verb:notice:link:https://b.org"]);
        Expect.same("two alike with no target of their own go by their place",
            Ready.actKeys([{ key: "verb:more", step: "rows" },
                { key: "verb:more", step: "rows" }], {}), ["verb:more:0", "verb:more:1"]);
        Expect.same("another row's keys are its own", Ready.actKeys([linkTo("https://b.org")], {}),
            ["verb:notice:link"]);
        const asking = { key: "verb:notice:open", ask: { ask: "invoke", id: 4 }, token: true };
        Expect.same("an ask that takes a token is sent with it",
            Forms.tokened(asking, "abc"), { ask: "invoke", id: 4, token: "abc" });
        Expect.same("and never without one", [Forms.tokened(asking, ""),
            Forms.tokened(asking, undefined)], [null, null]);
        Expect.same("an ask that takes none is sent as served", Forms.tokened(acts[0], "abc"),
            acts[0].ask);
        Expect.same("a row serving no acts offers none", Ready.actsOf({}), []);
        // A document opens in Google's window, not the browser, so its
        // open names the program it opens in (Y2YBTS, de23ba21).
        const link = "https://docs.google.com/document/d/d1/edit";
        const inGoogle = { key: "verb:docs:open", open: link, in: "google-opens" };
        const inGone = { key: "verb:docs:open", open: link, in: "gone" };
        const has = id => id === "google-opens";
        Expect.same("an open in a program here is offered, one in a program gone isn't",
            Ready.actsOf({ acts: [inGoogle, inGone] }, has).length, 1);
        Expect.same("and it opens its link in that program, the link after its command",
            Ready.opening(inGoogle, id => (has(id) ? ["/bin/google-opens"] : null)),
            ["/bin/google-opens", link]);
        Expect.same("never elsewhere, once its program's gone",
            Ready.opening(inGone, () => null), null);
        // Its program gone between listing and Return, it opens nothing
        // and says why, never failing silently (Y2YBTS on #3313).
        const becoming = { missing: "{program} is gone" };
        Expect.same("an open whose program is here runs its opening, saying nothing",
            Ready.opened(inGoogle, () => ["/bin/google-opens"], becoming),
            { run: ["/bin/google-opens", link], why: "" });
        Expect.same("one whose program went runs nothing and says why, naming it as it was shown",
            Ready.opened(Object.assign({ program: "Google" }, inGone), () => null, becoming),
            { run: null, why: "Google is gone" });
        Expect.same("an open naming none opens as any link",
            Ready.opening({ key: "verb:open", open: link }, () => null), ["xdg-open", link]);
        Expect.same("an act's verb is its words' where they say one",
            Ready.verbOf(acts[0], "disconnect"), "disconnect");
        Expect.same("else its form's", [1, 2, 3, 4].map(at => Ready.verbOf(acts[at], "")),
            ["copy", "open", "read", "more"]);
        Expect.same("an act named by its daemon says that name, as the foot says verbs",
            Ready.verbOf({ key: "sound:mute", name: "Unmute", ask: {} }, "mute"), "unmute");
        const words = { noAnswer: "no answer", couldNot: "couldn't" };
        Expect.same("an ask done says nothing", Ready.refusal({ done: true }, words), "");
        Expect.same("one refused says the daemon's words",
            Ready.refusal({ error: { said: "not connected" } }, words), "not connected");
        Expect.same("one refused with only a message for the journal says the launcher's",
            Ready.refusal({ error: { code: "busy", message: "spend-watch can't act yet" } },
                words), "couldn't");
        Expect.same("one refused unworded says the launcher's",
            Ready.refusal({ error: { code: "NotJoined" } }, words), "couldn't");
        Expect.same("one unanswered says so", Ready.refusal(null, words), "no answer");
        Expect.same("a mark served as its code points is their characters, joined ones too",
            ["1F600", "1F469 200D 1F4BB", "2764 FE0F"].map(code => Ready.glyphOf({ code }, roles)),
            ["\u{1F600}", "\u{1F469}\u200D\u{1F4BB}", "\u2764\uFE0F"]);
        Expect.same("and one among them that isn't a code point makes none",
            [{ code: "1F469 zz" }, {}].map(glyph => Ready.glyphOf(glyph, roles)), ["", ""]);
        closing();
    }

    function closing() {
        const paste = { key: "verb:copy:paste", ask: { ask: "paste", copy: 3 }, closes: true };
        const both = Object.assign({ becomes: { key: "row:copies:3" } }, paste);
        Expect.same("an ask that shuts the launcher is still an ask", Ready.actForm(paste),
            "ask");
        Expect.same("and shuts it", Ready.closes(paste), true);
        Expect.same("an ask that doesn't, doesn't",
            Ready.closes({ key: "verb:wifi-leave", ask: { ask: "act" } }), false);
        Expect.same("only an ask shuts it",
            Ready.closes({ key: "verb:copy:copy", copy: "a", closes: true }), false);
        Expect.same("one that shuts it is done in Return's turn, the launcher let go",
            Ready.leaving(paste), { stays: false, now: true, later: false });
        Expect.same("one that asks without shutting it keeps it, to show what it became",
            Ready.leaving({ key: "verb:wifi-leave", ask: { ask: "act" } }),
            { stays: true, now: false, later: false });
        Expect.same("one that brings its sender forward is done while the keys are held",
            Ready.leaving({ key: "verb:notice:open", ask: { ask: "invoke" }, token: true }),
            { stays: false, now: true, later: false });
        Expect.same("one that copies leaves it as a value's row does",
            Ready.leaving({ key: "verb:copy:copy", copy: "a" }),
            { stays: false, now: false, later: false });
        Expect.same("going to a program is done once the launcher's gone",
            Ready.leaving({ key: "verb:go", go: "kitty" }),
            { stays: false, now: false, later: true });
        // A row is made with its thing, else its key, as its daemon wrote
        // them, but never as one of the launcher's own kinds, whose keys
        // the journal says whole as the launcher's ids (Presented.keyShown).
        Expect.same("a served row is made with its thing",
            KeysServed.keyMade({ thing: "mail:7" }, "row:mail:7"), "mail:7");
        Expect.same("or its key where it has none", KeysServed.keyMade({}, "row:wifi:eduroam"),
            "row:wifi:eduroam");
        Expect.same("but a thing claiming a place is kept under its daemon's row:",
            KeysServed.keyMade({ thing: "place:eduroam" }, "row:wifi:eduroam"),
            "row:place:eduroam");
        Expect.same("as is a key claiming a collection",
            KeysServed.keyMade({}, "collection:Harbour"), "row:collection:Harbour");
        Expect.same("or a category", KeysServed.keyMade({ thing: "category:x" }, "k"),
            "row:category:x");
        // A row made from its daemon's key alone, as Timers', Runs' and
        // OnSelection's are, whose `thing` is no key, is made the same way.
        Expect.same("a served key is kept as its daemon wrote it",
            KeysServed.keyServed("timer:7"), "timer:7");
        for (const kind of ["place", "category", "collection"])
            Expect.same(`but one claiming a ${kind} is kept under row:`,
                KeysServed.keyServed(`${kind}:x`), `row:${kind}:x`);
        // Only the programs daemon's `program:<id>` is said whole with reports off, so another
        // daemon's row claiming a program says only its kind.
        Expect.same("another daemon's row keyed as a program is said by its kind alone",
            Presented.keyShown(KeysServed.keyMade({ thing: "program:firefox" }, "k",
                "daemons/agents.sock"), false), "program");
        Expect.same("as is one whose daemon isn't named",
            Presented.keyShown(KeysServed.keyMade({}, "program:firefox"), false), "program");
        Expect.same("but the programs daemon's is said whole",
            Presented.keyShown(KeysServed.keyMade({ thing: "program:firefox" }, "k",
                "daemons/programs.sock"), false), "program:firefox");
        // Every served key comes in by keyServed, rows a daemon is read for without ReadyRows,
        // as Timers' and Runs', and acts among them, so none claims a program or an own kind.
        Expect.same("a served key claiming a program is kept under row:",
            KeysServed.keyServed("program:firefox"), "row:program:firefox");
        Expect.same("and said by its kind alone",
            Presented.keyShown(KeysServed.keyServed("program:firefox"), false), "program");
        Expect.same("as is one claiming a place", KeysServed.keyServed("place:x", ""),
            "row:place:x");
        Expect.same("but a daemon's own key is kept as served",
            KeysServed.keyServed("verb:agent:talk", "daemons/agents.sock"), "verb:agent:talk");
        Expect.same("as is the programs daemon's program",
            KeysServed.keyServed("program:firefox", "daemons/programs.sock"), "program:firefox");
        // Which daemon served a row is its socket below the runtime folder, matched whole.
        Expect.same("the programs daemon is named by its socket below the runtime folder",
            KeysServed.servedBy("/run/user/1000/daemons/programs.sock", "/run/user/1000"),
            "daemons/programs.sock");
        Expect.same("not one ending as its socket does elsewhere",
            KeysServed.servedBy("/elsewhere/daemons/programs.sock", "/run/user/1000"), "");
        Expect.same("nor one in a folder only starting as the runtime folder does",
            KeysServed.servedBy("/run/user/10000/daemons/programs.sock", "/run/user/1000"), "");
        Expect.same("nor any with no runtime folder",
            KeysServed.servedBy("/daemons/programs.sock", ""), "");
        Expect.same("so such a daemon's program is said by its kind alone",
            Presented.keyShown(KeysServed.keyMade({ thing: "program:firefox" }, "k",
                KeysServed.servedBy("/elsewhere/daemons/programs.sock", "/run/user/1000")),
                false), "program");
        Expect.same("an ask is read by its act's words in the key language",
            Ready.wordsOf({ key: "verb:firmware:install", ask: { ask: "install" } }),
            "verb:firmware:install");
        Expect.same("but one that shuts the launcher isn't, so Return does it from the find",
            Ready.wordsOf(paste), "");
        Expect.same("nor any other act", Ready.wordsOf({ key: "verb:copy:copy", copy: "a" }), "");
        // A row that is an act, as an orchestration's Stop inside it, is that act's
        // whatever its form, as the shell's own act rows are, so Stop writes :interrupt.
        const stop = { key: "verb:agent:stop", ask: { ask: "stop" }, closes: true };
        Expect.same("a served act row is read by its act's words, whatever its form",
            Ready.wordsOf(stop, "act"), "verb:agent:stop");
        Expect.same("a copy as well, inside a meeting",
            Ready.wordsOf({ key: "verb:copy:copy", copy: "a" }, "act"), "verb:copy:copy");
        Expect.same("while a thing's row keeps its rule", Ready.wordsOf(stop, "row"), "");
        Expect.same("shutting it and saying what it becomes is refused", Forms.misformed(both),
            "closes and becomes");
        Expect.same("so it's no act at all", Ready.actForm(both), "");
        Expect.same("and isn't offered", Ready.actsOf({ acts: [both, paste] }).map(act => act.key),
            ["verb:copy:paste"]);
        Expect.same("a well-formed act says nothing", Forms.misformed(paste), "");
        fields();
    }

    // An ask that asks for words first, in order, each set at its place in the ask, a dotted
    // one in an object along it, the ask served left as it was (ready-rows.md's fields).
    function fields() {
        const account = [{ ask: "wifi:asks:identity", into: "account.identity" },
            { ask: "wifi:asks:password", into: "password", secret: true }];
        const join = { key: "verb:wifi-join", streams: true, fields: account,
            ask: { ask: "act", act: "join", network: "Campus", account: { method: "peap" } } };
        Expect.same("an ask's fields are asked in the order served",
            Forms.fieldsOf(join).map(field => field.ask), ["wifi:asks:identity",
                "wifi:asks:password"]);
        Expect.same("an act asking for none has none", Forms.fieldsOf(paste()), []);
        const named = Forms.answeredInto(join.ask, "account.identity", "ada");
        Expect.same("a dotted into sets the answer inside, keeping what's beside it",
            named.account, { method: "peap", identity: "ada" });
        Expect.same("and leaves the ask served as it was", join.ask.account, { method: "peap" });
        Expect.same("a plain into sets it at the top", Object.keys(Forms.answeredInto(named,
            "password", "x")), ["ask", "act", "network", "account", "password"]);
        Expect.same("one along a path not there yet makes it",
            Forms.answeredInto({}, "a.b", "c"), { a: { b: "c" } });
        Expect.same("a well-formed ask asking for words says nothing", Forms.misformed(join), "");
        Expect.same("fields or streaming on an act that isn't an ask are refused", [
            Forms.misformed({ key: "verb:copy", copy: "a", fields: account }),
            Forms.misformed({ key: "verb:copy", copy: "a", streams: true })],
            ["fields without an ask", "streams without an ask"]);
        Expect.same("a field missing its words or its place is refused", [
            Forms.misformed(Object.assign({}, join, { fields: [{ into: "password" }] })),
            Forms.misformed(Object.assign({}, join, { fields: [{ ask: "wifi:asks:password" }] }))],
            ["a field without its ask or into", "a field without its ask or into"]);
        Expect.same("so is one that shuts the launcher, which would hold no field",
            Forms.misformed(Object.assign({ closes: true }, join)), "closes and asks for words");
        Expect.same("an act's note is served or its words'", [
            Ready.actWorded({ key: "verb:wifi-trust", note: "served" }, { note: "words" }, {}).note,
            Ready.actWorded({ key: "verb:wifi-trust" }, { note: "words" }, {}).note,
            "note" in Ready.actWorded({ key: "verb:wifi-forget" }, {}, {})],
            ["served", "words", false]);
    }

    function paste() {
        return { key: "verb:copy:paste", ask: { ask: "paste", copy: 3 }, closes: true };
    }

    // Whether a row holds nothing beneath its Return but what the keys do,
    // so it opens no list of one verb (Joel, 2026-11-11 22:00).
    function beneath() {
        const copy = { key: "verb:copy", copy: "512 MB" };
        const details = { key: "verb:details", step: "drawer" };
        Expect.same("a row that only copies holds nothing beneath", Beneath.actsOnly([copy]),
            true);
        Expect.same("nor does one that also reads its details", Beneath.actsOnly([copy,
            details]), true);
        Expect.same("nor one whose Return does its own act and y copies", Beneath.actsOnly([
            { key: "verb:go", go: "window:3" }, copy]), true);
        Expect.same("one stepping into rows holds them", Beneath.actsOnly([copy,
            { key: "verb:more", step: "rows" }]), false);
        Expect.same("one with a second act of its own keeps it reached", Beneath.actsOnly([
            copy, { key: "verb:open", open: "https://example.org" }]), false);
        Expect.same("one with no acts holds what it holds", Beneath.actsOnly([]), false);
        // An emoji's copy is asked of the history rather than set here,
        // so its row says what the acts alone can't (ready-rows.md).
        const asked = [{ key: "verb:emoji:paste", ask: { ask: "paste", text: "🙂" } },
            { key: "verb:emoji:copy", ask: { ask: "copy", text: "🙂" } }, details];
        Expect.same("one its daemon says holds only acts holds none",
            Beneath.actsOnly(asked, true), true);
        Expect.same("while one it doesn't keeps its second act reached",
            Beneath.actsOnly(asked, undefined), false);
        Expect.same("nor one whose Return steps into a row inside it", Beneath.actsOnly([
            { key: "verb:calendar:see", step: "rows", into: "row:calendar:m:see" }, copy]),
            false);
        // A meeting with nothing to join steps into its Show in Calendar on
        // Return, entered as the meeting and leading its acts, as the shell
        // made it (VKCF3Z's 74464630).
        const meeting = { key: "calendar:meeting:m", name: "Standup" };
        const see = { key: "calendar:meeting:m:see", name: "Show in Calendar",
            verbs: () => ["at ten"] };
        const join = { key: "calendar:meeting:m:join", name: "Join the Meeting" };
        const entered = Beneath.entered(meeting, see);
        Expect.same("a step into a row inside enters it under the row's own name",
            [entered.name, entered.key, entered.verbs()], ["Standup", see.key, ["at ten"]]);
        Expect.same("and with none named, the row itself",
            Beneath.entered(meeting, null) === meeting, true);
        Expect.same("the row Return steps into leads the rows inside",
            Beneath.led([join, see], see).map(one => one.name), ["Show in Calendar",
                "Join the Meeting"]);
        Expect.same("and with none, they keep their order",
            Beneath.led([join, see], null).map(one => one.name), ["Join the Meeting",
                "Show in Calendar"]);
    }

    // Whether a row told again moved only, as a daemon making room between
    // two rows tells every row it moved, so what was made of it stands.
    function moving() {
        const was = { thing: "sound:a", name: "Speakers", order: 1024,
            side: [{ said: "50%" }], held: { volume: 0.5, muted: false } };
        const moved = Object.assign({}, was, { order: 1536 });
        Expect.same("a row whose order alone moved moved only", Moved.movedOnly(was, moved),
            true);
        Expect.same("one told alike moved only too", Moved.movedOnly(was,
            JSON.parse(JSON.stringify(was))), true);
        Expect.same("one whose words moved did more", Moved.movedOnly(was,
            Object.assign({}, moved, { side: [{ said: "60%" }] })), false);
        Expect.same("as one whose held facts moved did", Moved.movedOnly(was,
            Object.assign({}, moved, { held: { volume: 0.5, muted: true } })), false);
        Expect.same("and one that gained a field", Moved.movedOnly(was,
            Object.assign({}, moved, { note: "new" })), false);
        Expect.same("or lost one", Moved.movedOnly(was, { thing: "sound:a", name: "Speakers",
            order: 1536, side: [{ said: "50%" }] }), false);
        Expect.same("a list is not an object of its indexes", Moved.movedOnly({ side: ["a"] },
            { side: { 0: "a" } }), false);
        Expect.same("a row never made moved nowhere", Moved.movedOnly(undefined, moved), false);
    }

    // What a served row is found by beyond its name, from the daemon and
    // its place, in one text the launcher makes ready to match once.
    function keywording() {
        Expect.same("a row with none is found by none", Ready.keywordsOf(undefined, undefined),
            "");
        Expect.same("a daemon's list is its words in turn",
            Ready.keywordsOf(["grinning", "face"], undefined), "grinning face");
        Expect.same("a place's text is searched, as a screen's name is",
            Ready.keywordsOf(undefined, "Scale 100%"), "Scale 100%");
        Expect.same("both are, the daemon's first", Ready.keywordsOf("radio", "DP-1"),
            "radio DP-1");
        Expect.same("words a place made ready already are read for their text",
            Ready.keywordsOf(null, { text: "eDP-1", mask: 3 }), "eDP-1");
        Expect.same("a list's other values say nothing",
            Ready.keywordsOf(["fan", 3, null], ""), "fan");
    }

    // A search's answer, its found rows the watch never served among them
    // (ready-rows.md's search, RTOIMQ, d482d399).
    function searching() {
        const none = Found.foundOf("shot", null);
        Expect.same("no answer yet finds nothing, for no words", [none.words, none.keys],
            [null, []]);
        const found = Found.foundOf("shot", {
            keys: ["b", "far", "lost"],
            marks: { far: [[0, 4]] },
            rows: { far: { thing: "quest:far", name: "Shot far" } }
        });
        Expect.same("an answer holds its words, its order and its marks",
            [found.words, found.keys, found.marks], ["shot", ["b", "far", "lost"],
                { far: [[0, 4]] }]);
        Expect.same("one that says no grade is graded 0, and one that says is as said",
            [found.grade, Found.foundOf("shot", { keys: ["b"], grade: 1 }).grade], [0, 1]);
        Expect.same("one that says no count found its keys, and one that says found as said",
            [none.found, found.found, Found.foundOf("shot", { keys: ["b"], found: 838 }).found],
            [0, 3, 838]);
        const held = { b: record("b", 2048) };
        Expect.same("a row it found that the watch serves is the watch's",
            Found.foundRecord(found, held, "b"), held.b);
        Expect.same("one the watch never served is the answer's, read as any record",
            Ready.rowOf(Found.foundRecord(found, held, "far")),
            { thing: "quest:far", name: "Shot far" });
        held.far = record("far", 1024);
        Expect.same("and a change naming it since replaces the answer's",
            Found.foundRecord(found, held, "far"), held.far);
        Expect.same("a key served by neither is none", Found.foundRecord(found, held, "lost"),
            null);
        Expect.same("a row placed or let go asks the search again",
            [Found.reranks(["a"], ["a", "b"], ["b"]), Found.reranks(["a", "b"], ["a"], ["b"])],
            [true, true]);
        Expect.same("a found row served whole with no order, or a drawer, leaves it standing",
            Found.reranks(["a"], ["a"], ["far", "drawer:taken:a"]), false);
        Expect.same("a headline's stamp unlike the one held says what's found among changed, "
            + "an earlier one as a later",
            [Found.stamped(5000, 5001), Found.stamped(5000, 4000)], [true, true]);
        Expect.same("the same stamp, none said and the first one heard say nothing moved",
            [Found.stamped(5000, 5000), Found.stamped(5000, undefined),
                Found.stamped(5000, null), Found.stamped(null, 5000)],
            [false, false, false, false]);
        // Home lists one row of a place's find, so it's told which to make: the one picked
        // most for what's typed, by the key its row is made with, else the best found.
        const as = key => `made:${key}`;
        const picks = (b, c) => ({ "made:b": { weight: b }, "made:c": { weight: c } });
        Expect.same("home's one row is the best found, the one picked most before it, the "
            + "first of those picked alike, and none where nothing was found",
            [Found.best(["a", "b", "c"], {}, as),
                Found.best(["a", "b", "c"], picks(1, 2), as),
                Found.best(["a", "b", "c"], picks(2, 2), as),
                Found.best([], picks(2, 2), as)], ["a", "c", "b", null]);
        // A search that finds among more than its watch's rows is asked again as they
        // move, and its answer is drawn only where it found something else.
        const cell = side => ({ keys: ["c"], rows: { c: { name: "Cell", side: side } } });
        const stood = Found.foundOf("ce", cell("moving"));
        Expect.same("an answer asked again that found the same is the same, and one whose "
            + "row reads otherwise, that found another or none, or more past them, isn't",
            [Found.same(stood, Found.foundOf("ce", cell("moving"))),
                Found.same(stood, Found.foundOf("ce", cell("quiet"))),
                Found.same(stood, Found.foundOf("ce", { keys: ["c", "d"], rows: {} })),
                Found.same(stood, Found.foundOf("ce", { keys: [] })),
                Found.same(stood, Found.foundOf("ce",
                    Object.assign(cell("moving"), { found: 60 })))],
            [true, false, false, false, false]);
        // Every row made of what was found was let go as any answer differed, so one
        // cell's change made each found row again (a council, 2026-12-14).
        const two = (c, d) => Found.foundOf("ce", { keys: ["c", "d"],
            rows: { c: { name: "Cell", side: c }, d: { name: "Dell", side: d } } });
        Expect.same("an answer asked again lets go only the rows it writes otherwise or "
            + "no longer holds, none where only their order or how many were found moved",
            [Found.rewritten(two("moving", "quiet"), two("moving", "stuck")),
                Found.rewritten(two("moving", "quiet"), stood),
                Found.rewritten(two("moving", "quiet"), Object.assign(two("moving", "quiet"),
                    { keys: ["d", "c"], found: 60 }))],
            [["d"], ["d"], []]);
    }

    // The find's head counted the rows a steadying refresh kept dimmed
    // where they were, gone from what their source answers last, so it
    // said more were found than the find found (ZINAWZ's F8).
    function foundHead() {
        const field = { found: "{count} found", foundOf: "{count} of {all} found" };
        const rows = [{ name: "a" }, { name: "b", gone: true, went: true }, { name: "c" }];
        Expect.same("the head counts only the rows the find found, not those kept where they went",
            Found.foundSaid(rows, 0, field), "2 found");
        Expect.same("and so does what the daemon found past them add to",
            Found.foundSaid(rows, 5, field), "2 of 7 found");
        Expect.same("a head whose every row went says nothing",
            Found.foundSaid([{ name: "b", gone: true, went: true }], 5, field), "");
        Expect.same("nor does one with no rows", Found.foundSaid([], 0, field), "");
        Expect.same("a row its source draws dimmed itself is still found",
            Found.foundSaid([{ name: "a", gone: true }, { name: "c" }], 0, field), "2 found");
    }

    function ticking() {
        const now = new Date(2026, 10, 11, 14, 0).getTime();
        Expect.same("a row saying no time never ticks", Ready.ticks({ side: [{ said: "3" }] }),
            "");
        Expect.same("a row saying only days ticks as the day turns",
            Ready.ticks({ side: [{ at: now, as: "day" }, { at: now, as: "moment" }] }), "day");
        Expect.same("a row saying how long ago ticks each minute",
            Ready.ticks({ side: [{ at: now, as: "day" }, { at: now, as: "came" }] }), "minute");
        Expect.same("a drawer's time counts", Ready.ticks({
                drawer: { facts: [{ name: "Up", at: now, as: "lasted" }] }
            }), "minute");
        Expect.same("a note's time counts", Ready.ticks({ note: { at: now, as: "moment" } }),
            "day");
        Expect.same("a note's items count, a day alone turning with the day",
            Ready.ticks({ note: [{ said: "1 outage" }, { at: now, as: "on" }] }), "day");
    }
}
