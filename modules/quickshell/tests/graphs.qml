// Draws a row's graph (Graph.qml) through Quickshell itself, in the theme's
// own face and sizes, and holds it to what design.md says of one: braille,
// ten characters whatever it shows, over a dim track of every dot, a bar
// filling from the left, a spark from the right with the newest last, a
// strip a reading for each member from the left, and the warning colour at
// 95% or when the row says it warns, never when it says it doesn't. Then
// rows (Choice.qml) at a panel's width: their graphs stand in one column
// clear of the words either side, and a figure wears no glyph unless it's
// marked, while a row holding more wears its glyph muted, as one that
// does nothing does, but for a warning's or an alert's hue, which it keeps. A side of items beside a
// graph gives way by keep, and then the graph, before the name loses a
// letter, and a name too long for the row alone is cut, never dropped. An
// item of a side that names an ink of its own is drawn in it, alone or
// beside another, on a row of another hue, under the cursor and not. It
// exits 0 once every case holds, and otherwise 1, saying which didn't.
import Quickshell
import QtQuick

ShellRoot {
    id: root

    // Joel's panel, in logical pixels.
    readonly property int panel: 677
    readonly property string empty: "\u2800"
    readonly property string full: "\u28ff"

    FloatingWindow {
        visible: true
        implicitWidth: root.panel
        implicitHeight: 400
        color: "black"

        Column {
            width: root.panel

            Graph { id: none; reading: ({ shape: "bar", values: [0] }) }
            Graph { id: half; reading: ({ shape: "bar", values: [0.5] }) }
            Graph { id: whole; reading: ({ shape: "bar", values: [1] }) }
            Graph { id: calm; reading: ({ shape: "bar", values: [1], warn: false }) }
            Graph { id: warned; reading: ({ shape: "bar", values: [0.2], warn: true }) }
            Graph { id: spark; reading: ({ shape: "spark", values: [0, 0.25, 0.5, 0.75, 1, 0.5] }) }
            Graph { id: strip; reading: ({ shape: "strip", values: [1, 0.5, 0, 0.1] }) }
            Graph { id: nothing }

            Choice {
                id: short
                name: "Today"
                side: "40%"
                glyph: "$"
                sort: "figure"
                graph: ({ shape: "bar", values: [0.4] })
                // As long as the longest's, as the launcher counts it.
                figures: 26
            }
            Choice {
                id: long
                name: "Heavy turns in Walgit Push Policy: Protect the Main Branch"
                side: "the screen, 19200 of 19200"
                glyph: "$"
                hue: Theme.machine
                sort: "holds"
                graph: ({ shape: "spark", values: [0.1, 0.9] })
                figures: 26
            }
            Choice {
                id: act
                name: "Mute it"
                glyph: "$"
                hue: Theme.action
            }
            // Rows that say how they stand by their marks' hue, as a budget
            // and its windows do: holding more past its warning, holding
            // more over, and a figure marked, at rest and past its warning.
            Choice { id: holdsWarning; name: "Claude Pro"; glyph: "$"; hue: Theme.warning
                sort: "holds" }
            Choice { id: holdsAlert; name: "Claude Pro"; glyph: "$"; hue: Theme.alert
                sort: "holds" }
            Choice { id: markedResting; name: "Week"; side: "40%"; glyph: "$"
                hue: Theme.muted; sort: "figure"; marked: true }
            Choice { id: markedWarning; name: "5 Hours"; side: "85%"; glyph: "$"
                hue: Theme.warning; sort: "figure"; marked: true }
            // Rows that do nothing and hold nothing, as Footprint's Traffic
            // before anything reads it: at rest, and saying a warning.
            Choice { id: idleResting; name: "Traffic"; side: "\u2026"; glyph: "$"
                hue: Theme.machine; idle: true }
            Choice { id: idleWarning; name: "Health"; side: "1 stuck"; glyph: "$"
                hue: Theme.warning; idle: true }
            // Rows as the agents daemon serves them, a side of items beside
            // a graph: a machine named in 34 letters, two parts whose sides
            // run past the list's column, and a name no row could hold.
            Choice {
                id: machine
                name: "harbour-light-keeper-north-1796442"
                side: "3 cells \u00b7 11% of 96 cores"
                sideItems: [{ said: "3 cells", keep: 2 }, { said: "11% of 96 cores", keep: 1 }]
                glyph: "$"
                sort: "holds"
                graph: ({ shape: "bar", values: [0.11] })
                figures: 47
            }
            Choice {
                id: crowded
                name: "Footprint"
                side: "11% of 96 cores \u00b7 30.2 GB of 406 GB \u00b7 disk 1%"
                sideItems: [{ said: "11% of 96 cores", keep: 3 },
                    { said: "30.2 GB of 406 GB", keep: 2 }, { said: "disk 1%", keep: 1 }]
                glyph: "$"
                sort: "holds"
                graph: ({ shape: "bar", values: [0.11] })
                figures: 47
            }
            Choice {
                id: brief
                name: "Cells"
                side: "3 cells \u00b7 1 moving"
                sideItems: [{ said: "3 cells", keep: 2 }, { said: "1 moving", keep: 1 }]
                glyph: "$"
                sort: "holds"
                graph: ({ shape: "strip", values: [1, 0.5, 0] })
                figures: 47
            }
            Choice {
                id: endless
                name: "harbour-light-keeper-north-1796442-".repeat(4)
                side: "3 cells \u00b7 11% of 96 cores"
                sideItems: [{ said: "3 cells", keep: 2 }, { said: "11% of 96 cores", keep: 1 }]
                glyph: "$"
                sort: "holds"
                graph: ({ shape: "bar", values: [0.11] })
                figures: 47
            }
            // Rows of a program's hue whose sides say what needs him, as
            // the agents daemon serves Cells and a machine: one item in the
            // alert's ink alone, and one beside an item in the warning's.
            Choice {
                id: needing
                name: "Machines"
                side: "1 needs you"
                sideItems: [{ said: "1 needs you", keep: 3, hue: "alert" }]
                glyph: "$"
                hue: Theme.program
                sort: "holds"
            }
            Choice {
                id: pressed
                name: "Listening Quest"
                side: "1 needs you \u00b7 84% full"
                sideItems: [{ said: "1 needs you", keep: 3, hue: "alert" },
                    { said: "84% full", keep: 2, hue: "warning" }]
                glyph: "$"
                hue: Theme.program
                sort: "holds"
            }
            // Sides whose item names a role this theme has none of, as a daemon restarted
            // ahead of the shell may serve: one said alone, and one beside an alert.
            Choice {
                id: unroled
                name: "Footprint"
                side: "2 adrift"
                sideItems: [{ said: "2 adrift", keep: 3, hue: "a role no theme has" }]
                glyph: "$"
                hue: Theme.program
                sort: "holds"
            }
            Choice {
                id: unroledBeside
                name: "Health"
                side: "1 needs you \u00b7 2 adrift"
                sideItems: [{ said: "1 needs you", keep: 3, hue: "alert" },
                    { said: "2 adrift", keep: 2, hue: "a role no theme has" }]
                glyph: "$"
                hue: Theme.program
                sort: "holds"
            }
            // A side that is only muted, said alone: it stays the side's own text, which
            // rests muted and reads whole under the cursor.
            Choice {
                id: quiet
                name: "Traffic"
                side: "none yet"
                sideItems: [{ said: "none yet", keep: 3, hue: "muted" }]
                glyph: "$"
                hue: Theme.program
                sort: "holds"
            }
        }
    }

    function expect(what, holds, shown) {
        if (!holds)
            throw new Error(`${what}: ${shown}`);
    }

    function codes(text) {
        return Array.from(text).map(c => c.codePointAt(0).toString(16)).join(" ");
    }

    function draws(graph, what, characters, tones) {
        expect(`${what} draws ten characters`, Array.from(graph.drawn).length === 10,
            codes(graph.drawn));
        expect(what, graph.drawn === characters, `${codes(graph.drawn)}, not ${codes(characters)}`);
        const told = graph.characters.map(character => character.tone).join(" ");
        expect(`${what}'s tones`, told === tones, told);
    }

    // Every piece of text drawn under an item, with where it's drawn, a
    // graph inside a row as one piece.
    function drawn(item, into, whole = false) {
        for (const child of item.children) {
            if (whole && child.drawn !== undefined) {
                if (child.visible) {
                    const at = child.mapToItem(null, 0, 0);
                    into.push({ text: child.drawn, color: child.ink, from: at.x,
                        to: at.x + child.width });
                }
                continue;
            }
            if (child.visible && typeof child.text === "string" && child.text !== ""
                && child.contentWidth !== undefined) {
                const at = child.mapToItem(null, 0, 0);
                into.push({ text: child.text, color: child.color, from: at.x,
                    to: at.x + child.contentWidth, cut: child.truncated });
            }
            drawn(child, into, whole);
        }
        return into;
    }

    // A row's name as it's drawn, and what it says at its right.
    function nameOf(row) {
        return drawn(row, [], true).find(t => t.text === row.name);
    }

    function sideOf(row) {
        return drawn(row, [], true).filter(t => t.cut !== undefined && t.text !== row.name
            && t.text !== row.glyph).map(t => t.text).join("");
    }

    function graphOf(row) {
        return row.children.find(child => child.drawn !== undefined);
    }

    // Whether every word and graph of a row stands clear of the next and
    // inside the row.
    function apart(row) {
        const texts = drawn(row, [], true).sort((a, b) => a.from - b.from);
        expect(`${row.name}'s words clear of each other, inside its row`,
            texts.every((t, i) => (i === 0 || texts[i - 1].to <= t.from + 0.5)
                && t.to <= row.width), said(texts));
    }

    function said(texts) {
        return texts.map(t => `"${t.text}" ${Math.round(t.from)} to ${Math.round(t.to)}`).join(", ");
    }

    function check() {
        try {
            const inks = n => Array(n).fill("ink").join(" ");
            const hots = n => Array(n).fill("hot").join(" ");
            draws(none, "a bar at 0", root.empty.repeat(10), inks(10));
            draws(half, "a bar at 0.5", root.full.repeat(5) + root.empty.repeat(5), inks(10));
            draws(whole, "a bar at 1", root.full.repeat(10), hots(10));
            draws(calm, "a full bar that says it doesn't warn", root.full.repeat(10), inks(10));
            draws(warned, "a bar that warns", root.full.repeat(2) + root.empty.repeat(8), hots(10));
            // The newest last: 0 and 0.25, then 0.5 and 0.75, then 1 and 0.5.
            draws(spark, "a spark", root.empty.repeat(7) + "\u2880\u28f4\u28e7",
                `${inks(7)} ink ink hot`);
            // 1 and 0.5, then nothing and a little, which still lights a dot.
            draws(strip, "a strip", "\u28e7\u2880" + root.empty.repeat(8), `hot ${inks(9)}`);
            expect("no graph draws nothing", !nothing.visible, nothing.drawn);

            // Every graph as wide as its track, and as every other.
            const widths = [none, half, whole, spark, strip].map(graph => drawn(graph, [])
                .map(t => Math.round(t.to - t.from)));
            const flat = widths.reduce((all, each) => all.concat(each), []);
            expect("every graph as wide as its track", flat.every(w => w === flat[0]) && flat[0] > 0,
                JSON.stringify(widths));

            // Rows' graphs in one column, between their words and what they
            // say at the right, each clear of the other.
            // A graph by what it draws: a name reads on too (ReadsOn.qml),
            // and stands before it among a row's children.
            const at = choice => choice.children.find(child => child.drawn !== undefined)
                .mapToItem(null, 0, 0).x;
            expect("graphs stand in one column", Math.abs(at(short) - at(long)) < 0.5,
                `${at(short)} and ${at(long)}`);
            for (const row of [short, long]) {
                const texts = drawn(row, [], true).sort((a, b) => a.from - b.from);
                const clear = texts.every((t, i) => i === 0 || texts[i - 1].to <= t.from + 0.5);
                const inside = texts.every(t => t.to <= row.width);
                expect(`${row.name}'s words clear of its graph`, clear && inside, said(texts));
            }

            // A side of items beside a graph gives way by keep, to the
            // column its list's graphs share, so the name stays whole.
            for (const row of [crowded, brief]) {
                expect(`${row.name} is named whole`, nameOf(row)?.cut === false,
                    said(drawn(row, [], true)));
                expect(`${row.name} keeps its graph`, graphOf(row).visible, sideOf(row));
                apart(row);
            }
            expect("a side past its column keeps its most kept item",
                sideOf(crowded) === "11% of 96 cores", sideOf(crowded));
            expect("a side within its column is whole", sideOf(brief) === brief.side,
                sideOf(brief));
            expect("their graphs stand in one column", Math.abs(at(crowded) - at(brief)) < 0.5,
                `${at(crowded)} and ${at(brief)}`);
            // A machine named in 34 letters is named whole, whatever its
            // side and its graph give up for it, and still says its cells.
            expect("a long name is whole", nameOf(machine)?.cut === false,
                said(drawn(machine, [], true)));
            expect("a long name's row says its most kept item",
                sideOf(machine).startsWith("3 cells"), sideOf(machine));
            apart(machine);
            // A name no row could hold is cut at its end, never dropped: the
            // graph has given way, and the side says what it kept.
            const cut = nameOf(endless);
            expect("a name too long is cut, not dropped",
                cut?.cut === true && cut.to - cut.from > endless.width / 2,
                said(drawn(endless, [], true)));
            expect("its graph gives way first", !graphOf(endless).visible, sideOf(endless));
            expect("its side still says its most kept item", sideOf(endless) === "3 cells",
                sideOf(endless));
            apart(endless);

            // An item that names an ink of its own is drawn in it whatever
            // hue its row wears: alone, where no dot stands beside it, and
            // beside another in its own, under the cursor and not, so a
            // count of what needs him reads as an alert as he comes in.
            const inked = (words, ink) => `<font color="${String(ink)}">${words}</font>`;
            const dot = ` ${inked("\u00b7", Theme.muted)} `;
            for (const selected of [false, true]) {
                needing.selected = selected;
                pressed.selected = selected;
                const where = selected ? "under the cursor" : "at rest";
                expect(`an alert said alone is drawn in the alert's ink ${where}`,
                    sideOf(needing) === inked("1 needs you", Theme.alert), sideOf(needing));
                expect(`an alert and a warning are each drawn in their ink ${where}`,
                    sideOf(pressed) === inked("1 needs you", Theme.alert) + dot
                        + inked("84% full", Theme.warning), sideOf(pressed));
                unroled.selected = selected;
                unroledBeside.selected = selected;
                quiet.selected = selected;
                // A role the theme lacks read as the text "undefined", which was drawn
                // as a colour (a council, 2026-12-14).
                expect(`an item of a role the theme lacks is the side's plain text ${where}`,
                    sideOf(unroled) === "2 adrift", sideOf(unroled));
                expect(`and beside an alert it is plain while the alert keeps its ink ${where}`,
                    sideOf(unroledBeside) === inked("1 needs you", Theme.alert) + dot + "2 adrift",
                    sideOf(unroledBeside));
                expect(`an item that is only muted, said alone, is the side's plain text ${where}`,
                    sideOf(quiet) === "none yet", sideOf(quiet));
            }

            // A figure wears no glyph, a row holding more its glyph muted,
            // never the edge colour the cursor's ground hides, and an act its
            // glyph in its hue.
            const glyphOf = row => drawn(row, []).find(t => t.text === "$");
            expect("a figure wears no glyph", glyphOf(short) === undefined, said(drawn(short, [])));
            expect("a row holding more wears the muted colour",
                Qt.colorEqual(glyphOf(long).color, Theme.muted), glyphOf(long).color);
            expect("an act wears its hue", Qt.colorEqual(glyphOf(act).color, Theme.action),
                glyphOf(act)?.color);
            // A mark saying a warning or an alert keeps it, holding more or
            // not, so the row's standing reads at a glance (VKCF3Z,
            // 2026-11-07, on the budgets); a figure marked wears its mark.
            for (const [row, hue, what] of [[holdsWarning, Theme.warning, "warning"],
                [holdsAlert, Theme.alert, "alert"], [markedResting, Theme.muted, "muted"],
                [markedWarning, Theme.warning, "warning"], [idleResting, Theme.muted, "muted"],
                [idleWarning, Theme.warning, "warning"]]) {
                const glyph = glyphOf(row);
                const sort = row.idle ? "doing nothing" : row.sort;
                expect(`${row.name} (${sort}) wears its mark in the ${what} colour`,
                    glyph !== undefined && Qt.colorEqual(glyph.color, hue),
                    glyph === undefined ? said(drawn(row, [])) : glyph.color);
            }
            Qt.callLater(() => Qt.exit(0));
        } catch (error) {
            console.warn(`FAIL ${error.message}`);
            Qt.callLater(() => Qt.exit(1));
        }
    }

    Timer {
        interval: 500
        running: true
        onTriggered: root.check()
    }
}
