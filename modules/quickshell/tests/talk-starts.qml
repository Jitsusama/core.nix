// A line of Super+S's that begins a start, run in Qt's own JavaScript engine, the one the
// shell runs it in: which lines begin one and which go to the void as they always did,
// the place one starts at, how it stands as Agents says it, what the void is told of it,
// and how it shows under the line while it starts. The
// `the-talk-line-says-what-became-of-its-words` check copies modules/quickshell/TalkStarts.js,
// the TalkColon.js that tries which word a colon after would start a line that asks by,
// the launcher/Sprouting.js it reads a seed's lines by, the TalkLine.js the last cases read
// it through, tests/lib/Expect.js and Agents' own words as words.json beside this file and
// runs `qml -platform offscreen talk-starts.qml` after talk-thread.qml. Long because every
// case reads his words against the same lists of places, zones and starts made, set up
// once, and where a place is put and where a start then begins are told apart by them.
import QtQuick
import "Expect.js" as Expect
import "TalkColon.js" as Colon
import "TalkLine.js" as Said
import "TalkStarts.js" as Starts

QtObject {
    id: root

    // What the line says, as Agents' own words, which the check copies beside this file
    // as words.json, hold it.
    function shippedSaid() {
        const request = new XMLHttpRequest();
        request.open("GET", Qt.resolvedUrl("words.json"), false);
        request.send();
        const thing = JSON.parse(request.responseText).things
            .find(one => one.id === "agents:line");
        return thing?.said ?? {};
    }

    Component.onCompleted: Expect.run(() => {
        // Joel's own line of 9 December, and the ways one is begun: only how it begins is read.
        const begun = ["startup a cell to holistically review this change",
            "start a cell to review the launcher", "Start a session on the net page",
            "please spin up a cloud cell to look at the gate", "start up a cell: tidy the rows",
            "sprout a cell for this", "spawn two cells, one for each", "START-UP a new cell",
            "  start   a\tcell  now", "start a fresh cloud pi session for it",
            "start 3 cells", "start 12 cells", "start me another cell",
            "start a cell: is the gate red?", "start a cell to ask: why is the gate red?",
            // A task that asks is still a task where a colon sets it off: on the thing
            // however short the line, standing alone after it, or on one of the three
            // words after the thing where three or more stand past it up to the one
            // that asks.
            "start a cell: gate red?", "start 10 cells", "start a cell : gate red ?",
            "start a cell for this: is it red?", "start a cell now: is it red?",
            "please start a cell : is the gate red ?",
            "start a cell to review this: is it right?",
            "start a cell now: is it red? it was green before",
            "please spin up a cloud cell to mend this: why is it red?",
            // A task that only bears a mark starts by the colon the foot names, and a
            // colon that only spells its word hides none after it that sets a task off.
            "start a cell: mend the a ?? b fallback",
            "start a session re: the gate: is it red?",
            // A colon on the thing sets the task off whatever marks stand after it:
            // held to the marks that close round a word, a line pasted in bold asked.
            "**start a cell:** why is the gate red?", "start a cell:- is it red?",
            // The wide colon a pasted line may bear sets a task off as his own does.
            "start a cell\uff1a is the gate red?", "start a cell \uff1a gate red?",
            // So does one with plain marks or a curly quote's closing after it, as far
            // in as its word's last twelve characters.
            "start a cell:\u201d is the gate red?", "start a cell:\u2019 is the gate red?",
            "start a cell:*********** is it red?",
            // A mark that is no question mark asks nothing, nor does one against a letter
            // after it, which is its word's own as in a link.
            "start a cell to mend the gate! it is red",
            "start a cell to read https://example.com/?q=1 for me",
            // A dash, an ampersand and a face are none of the three words a colon may
            // stand on: counted, each of these asked.
            "start a cell - to review this: is it right?",
            "start a cell & then mend this: is it red?",
            "start a cell :) to review this: is it right?",
            // Nor is a dash, an arrow or a picture a pasted line may bear: his own
            // marks alone left out, the first of these asked.
            "start a cell \u2014 to review this: is it right?",
            "start a cell \u2192 to review this: is it right?",
            "start a cell \ud83d\ude42 to review this: is it right?"];
        Expect.same("a line that begins by starting a cell or a session begins a start",
            begun.filter(line => !Starts.begins(line)), []);
        // Any other line goes to the void as it always did: one that only mentions a cell,
        // one whose cell comes too late, a verb that only looks like one, a polite word twice.
        const voids = ["is this the right fix for the cut title?", "the cell you started is stuck",
            "why did the start of that cell fail", "start the review of the launcher",
            "start a really very thorough and long cell", "restart a cell", "starting a cell",
            "can you start a cell", "please please start a cell", "start", "", "   ",
            "spin a cell up", "started a cell yesterday", "cell start", "start upcell"];
        // A line that names a cell or a session among its first words for another reason
        // is the void's too, each of these started as a cloud cell of his own before: one
        // that forbids, one about a session there already. A count of none forbids.
        const turned = ["start no cells until I say so", "start by reviewing the cell layout",
            "start with session TERN02: ask it why it stalled", "start the session over",
            "spawn nothing, the cells are fine", "please start without a session",
            "start 300 cells", "start 0 cells until I say so", "start 00 cells",
            // A mark standing alone before the thing names none: were one passed over,
            // the thing would stand a word later in his words than in those read for
            // what asks, which join such a mark to the word before it.
            "start ! a cell: mend it", "start a : cell", "please ! start a cell"];
        Expect.same("a line whose start verb turns elsewhere before its cell is the void's",
            turned.filter(line => Starts.begins(line)), []);
        // A question asks however its mark is set: on the thing, rounded by more,
        // standing alone, or ending a line that is only its beginning.
        const queried = ["start a cell? or wait", "start a cell ?",
            "start a cell ? or wait for the gate to end", "start a cell?!", "start a cell?\"",
            "start a cell now?", "start a cell for this?", "please start a session (now)?",
            "start a cell or wait?", "start a cell?! and then tell me how it went today",
            // Six words in all that end by asking ask, however many follow the thing: told
            // by those alone, each began a paid cell (a council, 2026-12-09).
            "start a cell or not yet?", "start a cell for the gate?",
            "spawn cells or hold off first?", "start a session for me, yes?",
            "start a cell to review this?", "start cells for all of these?",
            // What leads the thing makes a line longer, never less a question: counted
            // from its first word, each of these began a paid cell (a council, 2026-12-10).
            "please spin up a cloud cell now?", "please spin up a cloud cell for this?",
            "please spin up a cloud cell or not yet?", "please start a cell to review this?",
            "start up a new cloud cell for the gate?",
            // A mark standing alone further on is its word's, and a mark with more said
            // after it still asks.
            "start a cell or not yet ?", "please start a new cell for this ?",
            "start a cell now? or wait for the gate", "start a session or not? I can't tell",
            "please start a cell or wait ?! the gate is still red",
            "start a cell or not yet? I can't tell which",
            "start a cell or not yet ? I can't tell which",
            "start a cell or not yet ?! I can't tell which",
            // A mark asks however far it stands from the thing, at the line's end or in
            // a word of its task: read no further than the third word, each of these
            // began a paid cell, a task typed as a question among them (a council,
            // 2026-12-10). So a task that asks is the void's unless a colon sets it off.
            "start a cell or wait for the gate?", "start a cell or not just yet?",
            "start a cell in the world repo?", "start a cell for this, or not yet?",
            "please start a cell or is it too early?", "start a cell to review this change?",
            "please spin up a cloud cell to see why it is red?",
            "please start a new cell to review this change?",
            "start a cell to add \"?\" to the unwraps", "start a cell or wait\uff1f",
            // A colon on a word after the thing sets no task off where fewer than three
            // words stand past it up to the one that asks, nor further on than the third
            // word after the thing, and the word that bears it asks where it bears a
            // mark, as one before it does: read on any word, the first of these began a
            // paid cell where it had asked (a council, 2026-12-10). Counted to the line's
            // end, what he said after the question made a start of it, and a colon on the
            // third word left one word to ask it (a council, 2026-12-10).
            "start a cell now: gate red?", "start a session re: the gate?",
            "start a cell now: gate red? thanks", "start a cell now: red? it was green before",
            "start a cell for the gate: thoughts?", "start a cell to mend this: ok?",
            "start a cell :) or not?", "start a cell or wait a bit: thoughts?",
            "start a cell :) or is it not the time yet?",
            "start a cell or should I wait?",
            "start a cell to ask?: why is the gate red",
            "start a cell now? then: tell me how it went", "start a cell?: mend the gate",
            // A mark on any word asks where no colon before it sets the task off, whatever
            // is said after it: a remark, a sign-off, a face, a dash. Read on the last word
            // alone past the third, each of these began a paid cell (a council, 2026-12-10).
            "start a cell to review this change? then merge it",
            "start a cell or should I wait? not sure", "start a cell or wait for the gate? :)",
            "start a cell or wait for the gate? thanks", "start a cell or not just yet? -",
            "start a cell - or not yet? I can't tell which",
            // Nor is a dash or a face one of the words that must stand past a colon, his
            // own or one a pasted line may bear, nor a pasted mark that asks standing
            // alone: each a word, these began a paid cell (a council, 2026-12-10).
            "start a cell now: gate - red?", "start a cell now: gate :) red?",
            "start a cell now: gate \u2014 red?", "start a cell now: gate \ud83d\ude42 red?",
            "start a cell now: gate red \u2753", "start a cell now: gate \u2026 red \u203d",
            // A face typed against a word is no colon after it.
            "start a cell right now:-) or wait?",
            // A word that turns the line stands first after the colon too, or joined to
            // another by a stroke, and more words than one only spell with a colon.
            "start a cell now: or should I wait?", "start a cell: or wait?",
            "start a cell and/or wait: what do you think?", "start a cell wrt: the red gate?",
            "start a cell fyi: the red gate?", "start a cell ps: the red gate?",
            "start a cell nb: the red gate?",
            // A dash, an ellipsis or a face after the colon hides no word that turns the
            // line: read as the very next word, each of these began a paid cell (a
            // council, 2026-12-10).
            "start a cell: - or wait?", "start a cell now: \u2026 or should I wait?",
            "start a cell: :) or wait?", "start a cell: \ud83d\ude42 or wait?",
            // A mark against a letter asks in any word but a link, and in a link's word
            // before the link begins; a link's last mark asks, and a word with no "://"
            // is no link, so its mark asks as any word's does.
            "start a cell or not?i can't tell", "start a cell or wait?thoughts",
            "start a cell or wait?https://example.com/run",
            "start a cell or read https://example.com/a?",
            "start a cell or read https://example.com/?q=1?",
            "start a cell to read example.com/?q=1 for me",
            // Nor is one before an ellipsis or a letter of another script, nor one
            // further in than a word's last twelve characters.
            "start a cell right now:\u2026 or wait?", "start a cell for caf:\u00e9 or wait?",
            "start a cell:************ or not?",
            // A colon sets no task off after a word that turns the line into a choice, nor
            // where it only spells its word, however long the line.
            "start a cell or wait: what do you think?", "start a cell or not: what do you think?",
            "start a cell or just wait: thoughts?", "start a session re: the red gate?",
            "start a session re: the gate being red?",
            "start a cell now or later: what do you think?",
            "start a cell (or wait): what do you think?",
            // What leads the thing shortens no line: counted from its first word, a colon
            // set a task off in each of these (a council, 2026-12-10).
            "please spin up a cloud cell now: gate red?", "start a new cloud cell now: gate red?",
            // A mark asks inside a word too, against what is no letter, and so do the
            // marks a pasted line may bear, joined to a word or alone.
            "start a cell or wait?(y/n)", "start a cell or wait\u2753",
            // A mark before the thing asks as one on it does.
            "start? a cell", "start a? cell to mend the gate", "please? start a cell now"];
        Expect.same("a line that asks as it begins is the void's, however led or marked",
            queried.filter(line => Starts.begins(line)), []);
        // Each asks by its marks and nothing else: one that named no thing to start would
        // be the void's whatever the rule, and held nothing of it.
        const marks = /[?\uff1f\u2753\u203d]/gu;
        Expect.same("and each of those lines begins a start once its marks are gone",
            queried.filter(line => !Starts.begins(line.replace(marks, ""))), []);
        const pasted = ["\uff1f", "\ufe56", "\ufe16", "\u2047", "\u2048", "\u2049", "\u2753",
            "\u2754", "\u061f", "\u203d", "\u2e2e", "\u037e"];
        Expect.same("each mark a pasted line may bear asks, on a word or standing alone",
            pasted.filter(mark => Starts.begins(`start a cell or wait${mark}`)
                || Starts.begins(`start a cell or wait ${mark}`)), []);
        Expect.same("and standing alone it is no word a colon may count",
            pasted.filter(mark => Starts.begins(`start a cell now: gate red ${mark}`)), []);
        // Written from what he may type, not from the rule: eyes of his colon or the
        // wide one, with a nose or a tear or none, and a mouth of a bracket or a stroke.
        const faces = [":)", ":(", ":-)", ":-(", ":/", ":|", ":\\", ":]", ":[", ":>", ":}",
            ":')", ":'(", ":^)", ":-]", "\uff1a)"];
        // What follows asks by its mark alone, so only the face's colon read as one
        // typed after the thing could start it: a turn after it would ask either way.
        Expect.same("a face typed against the thing is no colon after it",
            faces.filter(face => Starts.begins(`start a cell${face} is the gate red?`)), []);
        // How far a colon after the thing reaches, a pair at a time, each pair apart by
        // the one thing named: how many words stand past the colon up to the one that
        // asks, on its first word and on its third and with more said after, which word
        // bears the colon, a word that turns the line before the colon and after it, a
        // colon that only spells with one after it, and what leads the thing, which
        // changes nothing.
        const reach = [["start a cell now: gate red?", false],
            ["start a cell now: is it red?", true],
            ["start a cell for the gate: thoughts?", false],
            ["start a cell for the gate: is it red?", true],
            ["start a cell now: gate red? thanks", false],
            ["start a cell now: is it red? thanks", true],
            ["start a cell now: or should I wait?", false],
            ["start a cell now: order the rows by date?", true],
            ["start a session re: the gate?", false],
            ["start a session re: the gate: is it red?", true],
            ["start a cell to review this: is it right?", true],
            ["start a cell to review this change: is it right?", false],
            ["start a cell for this: what do you think?", true],
            ["start a cell or this: what do you think?", false],
            ["please spin up a cloud cell now: gate red?", false],
            ["please spin up a cloud cell now: is it red?", true]];
        Expect.same("a colon after the thing sets a task off only as near and as led as it says",
            reach.map(([line]) => Starts.begins(line)), reach.map(([, begins]) => begins));
        Expect.same("a line that doesn't begin by starting one is the void's",
            voids.filter(line => Starts.begins(line)), []);
        Expect.same("nothing typed, or no words at all, begins nothing",
            [Starts.begins(undefined), Starts.begins(null), Starts.begins(7)],
            [false, false, false]);

        // The place it starts at: where the session it's said over works, by the deepest
        // place holding its folder, else the one its repository names; else the place of
        // his last start from Start New Work; else none.
        const wheres = [{ folder: "/home/j/src/core.nix", name: "core.nix", start: "core.nix" },
            { folder: "/home/j/world", name: "world", start: "world" },
            { folder: "/home/j/world/areas/reef", name: "reef", start: "//areas/reef" },
            { folder: "/home/j/src/tidepool", name: "tidepool", start: "tidepool" }];
        const made = [
            { key: "verb:agents:start-new-work:cloud:/home/j/src/tidepool", words: "a" },
            { key: "verb:agents:start-new-work:link", words: "b" },
            { key: "verb:agents:start-new-work:in:/home/j/gone", words: "c" }];
        const at = (session, starts) => Starts.placeOf(session, starts, wheres);
        Expect.same("a start said over a pi session begins where that session works",
            [at({ cwd: "/home/j/src/core.nix" }, made),
                at({ cwd: "/home/j/world/areas/reef/src" }, made),
                at({ cwd: "/home/j/world/tools" }, made),
                at({ cwd: "/home/j/src/core.nix-old" }, made)],
            ["core.nix", "//areas/reef", "world", "tidepool"]);
        Expect.same("a session working in no place listed begins where its repository names",
            [at({ cwd: "/tmp/trees/t1", repo: "core.nix" }, []),
                at({ cwd: "/tmp/trees/t1", repo: "elsewhere" }, []), at({ repo: "world" }, [])],
            ["core.nix", "", "world"]);
        Expect.same("over no session it begins where he last started work from a row still listed",
            [at(null, made), at(null, made.slice(1)), at(null, []), at(null, undefined),
                at(null, [{ key: "verb:agents:start-new-work:in:/home/j/world" }].concat(made))],
            ["tidepool", "", "", "", "tidepool"]);
        Expect.same("with no places listed it begins nowhere",
            [Starts.placeOf({ cwd: "/home/j/src/core.nix", repo: "core.nix" }, made, []),
                Starts.placeOf({ cwd: "/home/j/src/core.nix" }, made, undefined)], ["", ""]);

        // His words may name the place outright, where they put it as one: a zone's
        // //path right after the thing they start, or a repository listed there after
        // "in". Joel's line of 22:58Z, said over Slack, named its zone and was told to
        // say which repository.
        const zones = [
            { folder: "/home/j/world/system/scm/lagoon", start: "//system/scm/lagoon" },
            { folder: "/home/j/world/system/reef", start: "//system/reef" }].concat(wheres);
        // The node's own names for its zones: one of them, //areas/shoal, two checkouts
        // here share, so In the Cloud's rows don't hold it, and one the rows hold too.
        const nodes = Starts.zonesNamed([{ kind: "zone", name: "//areas/shoal" },
            { kind: "zone", name: "//pond" }, { kind: "checkout", name: "//not/a/zone" },
            { kind: "zone", name: "shoal" }, { kind: "zone", name: "//ends/so/" }, null,
            { kind: "zone", name: "//two words/lagoon" },
            { kind: "zone", name: "//un\u200bseen/lagoon" },
            { kind: "zone", name: "//system/scm/lagoon" }]);
        Expect.same("the node's zones are the places it calls one and names by a //path",
            [nodes, Starts.zonesNamed(undefined)],
            [["//areas/shoal", "//pond", "//two words/lagoon", "//un\u200bseen/lagoon",
                "//system/scm/lagoon"], []]);
        const saidIn = (text, cut) => Starts.placeSaid(text, zones, cut, nodes);
        Expect.same("a zone's path put right after the thing started names the place, rounded",
            [saidIn("start a cell for the //system/scm/lagoon world zone to mend the merge"),
                saidIn("Please start 2 new cells at //areas/reef: say hello"),
                saidIn("start a cell in `//system/scm/lagoon`."),
                saidIn("start a session //system/reef/ now"),
                saidIn("start a cell under //pond"),
                saidIn("start a cell on the //areas/shoal zone"),
                saidIn("START A CELL INSIDE //pond")].map(one => one.place),
            ["//system/scm/lagoon", "//areas/reef", "//system/scm/lagoon", "//system/reef",
                "//pond", "//areas/shoal", "//pond"]);
        // Whose it is and what he calls it may stand before it, and a repository's name
        // may lead to its zone: put one word later, a place named none, and one mistyped
        // there started where the session works (a council, 2026-12-10).
        Expect.same("a place put past whose it is, what he calls it or its repository is the place",
            [saidIn("start a cell in zone //system/reef to mend it"),
                saidIn("start a cell in my //system/reef"),
                saidIn("start a cell for the zone //areas/shoal"),
                saidIn("start a cell in the world zone //system/scm/lagoon now"),
                saidIn("start a cell in world //system/reef"),
                saidIn("start a cell in repo World"),
                saidIn("start a cell in the repository core.nix, please"),
                saidIn("start a cell in the zone //areas/scm/lagoon"),
                saidIn("start a cell in this repo to mend //system/reef"),
                saidIn("start a cell in world to mend //system/reef")]
                .map(one => [one.place, one.named]),
            [["//system/reef", "//system/reef"], ["//system/reef", "//system/reef"],
                ["//areas/shoal", "//areas/shoal"],
                ["//system/scm/lagoon", "//system/scm/lagoon"],
                ["//system/reef", "//system/reef"], ["world", "world"],
                ["core.nix", "core.nix"], ["", "//areas/scm/lagoon"], ["", ""],
                ["world", "world"]]);
        // Every word that may stand between is held, the comment's own among them:
        // with nine of them gone the cases stayed green (a council, 2026-12-10).
        // Each is typed after "for", which puts no place further on, and before a
        // zone that's none listed: typed after "in" before a listed one, the task's
        // own reading answered where this one had gone (a council, 2026-12-10).
        const leads = ["the", "my", "our", "this", "that", "a", "zone", "repo", "repository",
            "folder", "directory", "checkout", "place"];
        Expect.same("each word for whose it is or what he calls it is passed over",
            leads.map(lead => saidIn(`start a cell for ${lead} //tools/reef`).named)
                .concat([saidIn("start a cell in my repo world").place,
                    saidIn("start a cell in The Zone //areas/shoal").place]),
            Array(13).fill("//tools/reef").concat(["world", "//areas/shoal"]));
        Expect.same("each such word is passed over further on, in the task, as well",
            leads.map(lead => saidIn(`start a cell to look in ${lead} //system/reef`).place),
            Array(13).fill("//system/reef"));
        // A listed repository leads to its zone after any word that puts a place,
        // however he capitalises it and however the list does.
        const capital = text => Starts.placeSaid(text, [{ start: "Tidepool" },
            { start: "//areas/reef" }], false, []);
        Expect.same("a listed repository leads to its zone, whatever its capitals",
            [saidIn("start a cell on tidepool //system/reef"),
                saidIn("start a cell in the tidepool repo //system/reef now"),
                saidIn("start a cell in World //system/reef"),
                saidIn("start a cell in the World zone //system/scm/lagoon"),
                saidIn("start a cell in World //system/reef/main.rs"),
                capital("start a cell in tidepool //areas/reef"),
                capital("start a cell in tidepool //areas/reef/main.rs"),
                capital("start a cell in TIDEPOOL")].map(one => [one.place, one.named]),
            [["//system/reef", "//system/reef"], ["//system/reef", "//system/reef"],
                ["//system/reef", "//system/reef"],
                ["//system/scm/lagoon", "//system/scm/lagoon"], ["", "//system/reef/main.rs"],
                ["//areas/reef", "//areas/reef"], ["", "//areas/reef/main.rs"],
                ["Tidepool", "Tidepool"]]);
        // A word that's no listed repository leads only to a zone that's listed, one
        // word on past what he calls it: any other path there is the task's. Read
        // from any word, a file the task named was put as the place and the start
        // refused; with no listed zone read there, one he named behind a repository
        // mistyped started unsaid where the session works (councils, 2026-12-10).
        Expect.same("a word that's no repository leads to a listed zone alone, one word on",
            [saidIn("start a cell in the same zone //system/reef"),
                saidIn("start a cell in wrold //system/reef"),
                saidIn("start a cell in world's //system/reef"),
                saidIn("start a cell in the harbour //system/reef"),
                saidIn("start a cell in Joel's zone //areas/shoal"),
                saidIn("start a cell for mending //system/reef"),
                saidIn("start a cell in wrold //system/reef/main.rs"),
                saidIn("start a cell for mending //areas/nowhere"),
                saidIn("start a cell in wrold the gate //system/reef"),
                saidIn("start a cell in wrold, //system/reef is red"),
                saidIn("start a cell in wrold: //system/reef is red"),
                saidIn("start a cell in wrold (//system/reef is red)")]
                .map(one => [one.place, one.named]),
            Array(4).fill(["//system/reef", "//system/reef"])
                .concat([["//areas/shoal", "//areas/shoal"], ["//system/reef", "//system/reef"]])
                .concat(Array(6).fill(["", ""])));
        // A mark after a repository ends the place there as a colon does, and a
        // bracket sets the next word aside: read on past them, the file a task
        // opened with was put as the place, and "(//system/reef is red)" the zone
        // (a council, 2026-12-10). With nothing between, the path is put, so a zone
        // mistyped after its repository is said and never passed by.
        Expect.same("a mark after a repository ends the place; with none the path is put",
            [saidIn("start a cell in core.nix, //system/reef/main.rs won't build"),
                saidIn("start a cell in core.nix, //system/reef/main.rs won't build", true),
                saidIn("start a cell in core.nix. //system/reef is red"),
                saidIn("start a cell in core.nix; //system/reef is red"),
                saidIn("start a cell in core.nix! //system/reef is red"),
                saidIn("start a cell in core.nix (//system/reef is red)"),
                saidIn("start a cell in core.nix [//system/reef]"),
                saidIn("start a cell in (core.nix) //system/reef is red"),
                saidIn("start a cell in core.nix : //system/reef is red"),
                saidIn("start a cell in core.nix :) //system/reef is red"),
                saidIn("start a cell in `core.nix` //system/reef"),
                saidIn("start a cell in core.nix \"//system/reef\""),
                saidIn("start a cell in core.nix //system/reef/main.rs won't build"),
                saidIn("start a cell in world //areas/reef/BUILD is missing a dep")]
                .map(one => [one.place, one.named]),
            Array(10).fill(["core.nix", "core.nix"])
                .concat([["//system/reef", "//system/reef"], ["//system/reef", "//system/reef"],
                    ["", "//system/reef/main.rs"], ["", "//areas/reef/BUILD"]]));
        // What rounds a word is read over its last twelve characters, so a line-long
        // run of marks pasted in is never read from each of them: a mark further in
        // than that ends nothing.
        Expect.same("a mark ends the place within its word's last twelve characters alone",
            [saidIn(`start a cell in core.nix,${"'".repeat(11)} //system/reef`),
                saidIn(`start a cell in core.nix,${"'".repeat(12)} //system/reef`)]
                .map(one => one.place), ["core.nix", "//system/reef"]);
        // A repository may be called what he calls any: it's still named, with
        // another such word after it or not, and only after "in".
        const called = text => Starts.placeSaid(text, [{ start: "checkout" },
            { start: "world" }, { start: "//areas/reef" }], false, []).place;
        Expect.same("a listed repository named as what he calls one is the place",
            [called("start a cell in checkout"), called("start a cell in the checkout to mend it"),
                called("start a cell in checkout: mend it"),
                called("start a cell in checkout\uff1a mend it"),
                called("start a cell in checkout:\u201d mend it"),
                called("start a cell in checkout world"),
                called("start a cell in checkout //areas/reef"),
                called("start a cell in the place to be"),
                called("start a cell in the checkout repo"),
                called("start a cell in the checkout repo to mend it"),
                called("start a cell in this Checkout place: mend it"),
                called("start a cell in the checkout repo mend //areas/reef"),
                called("start a cell on checkout"), called("start a cell for the checkout repo")],
            ["checkout", "checkout", "checkout", "checkout", "checkout", "world",
                "//areas/reef", "", "checkout",
                "checkout", "checkout", "checkout", "", ""]);
        // A colon after the thing sets the task off, so a path it opens with is the
        // task's, whatever marks stand after the colon.
        Expect.same("a task set off by a colon after the thing puts no place right after it",
            [saidIn("start a cell: //system/reef/main.rs won't build"),
                saidIn("start a cell: //system/reef is red"),
                saidIn("START A CELL: //system/reef"),
                saidIn("**start a cell:** //system/reef/main.rs won't build"),
                saidIn("start a cell:- //system/reef is red"),
                saidIn("start a cell:* //system/reef")].map(one => [one.place, one.named]),
            Array(6).fill(["", ""]));
        // Only a colon between the word that puts it and the zone parts them, the
        // line's first or not: weighed by the first alone, the second of these put
        // the zone across its own colon (a council, 2026-12-10).
        Expect.same("a zone the task itself puts after in is still the place, across no colon",
            [saidIn("Start a cell: in //system/reef the gate is red"),
                saidIn("start a cell: mend the merge in //system/reef"),
                saidIn("start a cell: note: mend the merge in //system/reef"),
                saidIn("start a cell: the logs are in: //system/reef"),
                saidIn("start a cell: look in the zone: //system/reef"),
                saidIn("start a cell to look in the zone: //system/reef"),
                saidIn("start a cell to look in : //system/reef")].map(one => one.place),
            ["//system/reef", "//system/reef", "//system/reef", "", "", "", ""]);
        Expect.same("a line that starts nothing names no place at all",
            [saidIn("mend the merge in //system/reef"),
                saidIn("what would start a cell in //system/reef do?")]
                .map(one => [one.place, one.named]), [["", ""], ["", ""]]);
        // So does a colon one word later: the place ends where he typed it, and the
        // path that opens the task is the task's. Its colon rounded off before it was
        // read, "in core.nix: //system/reef/main.rs" put the file (a council, 2026-12-10).
        Expect.same("a colon after the place, or before one is put, sets the rest off as task",
            [saidIn("start a cell in core.nix: //system/reef/main.rs won't build"),
                saidIn("start a cell in core.nix: //system/reef is red"),
                saidIn("start a cell in the repo world: //system/reef is red"),
                saidIn("start a cell in //areas/shoal: //system/reef is red"),
                saidIn("start a cell in `core.nix`:, //system/reef is red"),
                saidIn("start a cell in the zone: //system/reef is red"),
                saidIn("start a cell in: //system/reef is red"),
                saidIn("start a cell in my: world")]
                .map(one => [one.place, one.named]),
            [["core.nix", "core.nix"], ["core.nix", "core.nix"], ["world", "world"],
                ["//areas/shoal", "//areas/shoal"], ["core.nix", "core.nix"], ["", ""],
                ["", ""], ["", ""]]);
        // A colon typed as a label, after the word that puts a place or what he
        // calls it, sets the rest off too, with a task after it or none: the place
        // is then the session's, which the foot says ahead of his Return.
        Expect.same("a colon typed as a label before a place sets it off as the task",
            [saidIn("start a cell in zone: //system/reef"),
                saidIn("start a cell at: //system/reef"),
                saidIn("start a cell in repo: world"),
                saidIn("start a cell for the zone: //system/reef to mend the merge"),
                saidIn("start a cell in the zone : //system/reef")]
                .map(one => [one.place, one.named]), Array(5).fill(["", ""]));
        // Further on, in the task, only a listed zone right after "in" or "inside" is
        // the place: a path he mentions isn't where he said to start.
        Expect.same("in the task only a listed zone after in or inside names the place",
            [saidIn("start a cell to mend the merge in //system/scm/lagoon today"),
                saidIn("start a cell now inside the //areas/shoal, please"),
                saidIn("start a cell: look at (//areas/reef), then say"),
                saidIn("start a cell to move //system/reef beside //areas/reef"),
                saidIn("start a cell to mend the merge in //system/scm/lagoon/src/main.rs"),
                saidIn("start a cell to read what's in //host/share and in //example.com/a"),
                saidIn("start a cell to fix the merge in //areas/nowhere/at-all"),
                saidIn("start a cell to fix the merge in //areas/nowhere/at-all", true),
                saidIn("start a cell to wait for //system/reef on //areas/reef under //pond"),
                saidIn("start a cell to copy what's in //areas/reef and in //system/reef"),
                saidIn("start a cell to look IN THE //pond"),
                saidIn("start a cell now in the zone //system/reef"),
                saidIn("start a cell to mend what's inside my repo //areas/shoal"),
                saidIn("start a cell to mend the zone //system/reef")]
                .map(one => [one.place, one.named]),
            [["//system/scm/lagoon", "//system/scm/lagoon"], ["//areas/shoal", "//areas/shoal"],
                ["", ""], ["", ""], ["", ""], ["", ""], ["", ""], ["", ""], ["", ""],
                ["//areas/reef", "//areas/reef"], ["//pond", "//pond"],
                ["//system/reef", "//system/reef"], ["//areas/shoal", "//areas/shoal"],
                ["", ""]]);
        Expect.same("the place put first is the one, whatever the task goes on to name",
            [saidIn("start a cell in core.nix to copy what's in //system/reef"),
                saidIn("start a cell for //areas/reef to mend what's in //system/reef")]
                .map(one => one.place), ["core.nix", "//areas/reef"]);
        // The node starts only at a place it lists, so one it doesn't is no place, and
        // the foot can offer the one listed zone that ends as his does.
        Expect.same("a zone that's none listed is no place, with the one listed zone near it",
            [saidIn("start a cell for the //areas/scm/lagoon world zone"),
                saidIn("start a cell for //tools/reef now"),
                saidIn("start a cell for //areas/nowhere/at-all"),
                saidIn("start a cell for //tools/shoal")],
            [{ place: "", named: "//areas/scm/lagoon", near: "//system/scm/lagoon" },
                { place: "", named: "//tools/reef", near: "" },
                { place: "", named: "//areas/nowhere/at-all", near: "" },
                { place: "", named: "//tools/shoal", near: "//areas/shoal" }]);
        // He put it as the place, so one mistyped is said, never started where the
        // session works: a stray character, a step alone, a comment's word.
        Expect.same("a path put as the place that's the shape of no zone is named and no place",
            [saidIn("start a cell for //system/scm/lagoon@main"),
                saidIn("start a cell in //lagoon"), saidIn("start a cell for //TODO cleanup"),
                saidIn("start a cell for //system/scm/lagoon@main", true)]
                .map(one => [one.place, one.named, one.near]),
            [["", "//system/scm/lagoon@main", ""], ["", "//lagoon", "//system/scm/lagoon"],
                ["", "//TODO", ""], ["", "//system/scm/lagoon@main", ""]]);
        Expect.same("a list the node cut short may want his zone, so the node is left to say",
            [saidIn("start a cell for the //areas/scm/lagoon world zone", true),
                saidIn("start a cell for the //areas/scm/lagoon world zone", false),
                saidIn("start a cell for the //areas/scm/lagoon world zone", 2000),
                saidIn("start a cell for the //areas/scm/lagoon world zone")],
            [{ place: "//areas/scm/lagoon", named: "//areas/scm/lagoon", near: "" },
                { place: "", named: "//areas/scm/lagoon", near: "//system/scm/lagoon" },
                { place: "", named: "//areas/scm/lagoon", near: "//system/scm/lagoon" },
                { place: "", named: "//areas/scm/lagoon", near: "//system/scm/lagoon" }]);
        // What he named that's no place is said back and told the void, so a mark
        // unseen in it is shown as one and a line's length of it is cut, its end kept.
        Expect.same("a named path that's no place is said plain and no longer than a line",
            [saidIn("start a cell in //areas/re\u200bef").named,
                saidIn("start a cell in //areas/\u202ereef").named,
                saidIn("start a cell in //areas/caf\u00e9").named,
                saidIn(`start a cell in //${"a".repeat(400)}/reef`).named.length,
                saidIn(`start a cell in //${"a".repeat(400)}/reef`).named.slice(0, 1),
                saidIn(`start a cell in //${"a".repeat(400)}/reef`).named.slice(-7),
                saidIn(`start a cell in //${"a".repeat(58)}`).named,
                saidIn(`start a cell in //${"a".repeat(59)}`).named,
                saidIn("start a cell in //areas/re\u200bef").place],
            ["//areas/re?ef", "//areas/?reef", "//areas/caf?", 60, "\u2026", "aa/reef",
                `//${"a".repeat(58)}`, `\u2026${"a".repeat(59)}`, ""]);
        // A zone the node lists is his to name whatever its letters; only the one
        // offered as near his is held to plain ones, by whichever list it came, and
        // to one said whole: cut at its front, the zone offered named nothing, and
        // typed back it started where the session works (a council, 2026-12-10).
        const widest = `//${"c".repeat(53)}/tarn`;
        const odd = (text, wheres) => Starts.placeSaid(text, wheres, false,
            ["//areas/caf\u00e9", "//two words/lagoon", `//${"b".repeat(400)}/shoal`, widest,
                `//${"d".repeat(54)}/mere`]);
        Expect.same("a listed zone past plain letters is named, and none unplain is offered near",
            [odd("start a cell in //areas/caf\u00e9", []).place,
                odd("start a cell in //x/caf\u00e9", []).near,
                odd("start a cell in //x/lagoon", []).near,
                odd("start a cell in //x/lagoon", [{ start: "//un seen/lagoon" }]).near,
                odd("start a cell in //x/shoal", []).near, odd("start a cell in //x/mere", []).near,
                odd("start a cell in //x/tarn", []).near, widest.length],
            ["//areas/caf\u00e9", "", "", "", "", "", widest, 60]);
        // Both at their longest, the why the void is told still ends as it's worded.
        const longest = odd(`start a cell in //${"a".repeat(400)}/tarn`, []);
        Expect.same("the longest named path and the longest near it fit the void's one line",
            Starts.told({ started: false, why: Starts.whyNowhere({ named: longest.named,
                near: longest.near }, shippedSaid()) }, "x").slice(-21),
            "which is his to say\nx");
        // The one listed zone that ends as his does is told from the others by where
        // it ends alone, a zone listed twice being one, and two that end alike none.
        Expect.same("the zone near his is the one that ends alike, listed once or twice",
            [Starts.placeSaid("start a cell in //x/pond", [{ start: "//pond" }], false,
                ["//pond", "//a/pond"]).near,
                Starts.placeSaid("start a cell in //x/shoal", [{ start: "//areas/shoal" }], false,
                    ["//areas/shoal", "//areas/shoal", "//pond"]).near],
            ["", "//areas/shoal"]);
        Expect.same("a comment's slashes, a link and bare slashes name no zone",
            [saidIn("start a cell to fix the //TODO in main"),
                saidIn("start a cell to read https://example.com/a/b"),
                saidIn("start a cell // then wait"), saidIn("start a cell in ///"),
                saidIn(""), saidIn(undefined)].map(one => [one.place, one.named]),
            [["", ""], ["", ""], ["", ""], ["", ""], ["", ""], ["", ""]]);
        // A plain word is a place's name only by the list, so a repository counts only
        // where his words put the place: "world" is one here, and "in the world" in a
        // task, or after any word but "in", is not where he said to start.
        Expect.same("a repository listed is named right after the thing and in, and only there",
            [saidIn("start a cell in core.nix to mend the gate"),
                saidIn("start a cell in the World repo, for the merge queue"),
                saidIn("start a cell for world peace"), saidIn("start a cell in time for tea"),
                saidIn("start a cell in elsewhere"),
                saidIn("start a cell to find the best gate in the world"),
                saidIn("start a cell to mend what broke in core.nix"),
                saidIn("start a cell on world")].map(one => one.place),
            ["core.nix", "world", "", "", "", "", "", ""]);
        // What his words name comes first, and one that's no place listed never falls
        // back to where the session works: he said where.
        const begunBy = (text, session) => Starts.placeBy({ text, session, made }, zones,
            false, nodes);
        Expect.same("his words' place comes before the session's, and an unlisted one is nowhere",
            [begunBy("start a cell for //areas/reef", { cwd: "/home/j/src/core.nix" }),
                begunBy("start a cell to mend the gate", { cwd: "/home/j/src/core.nix" }),
                begunBy("start a cell for //areas/scm/lagoon", { cwd: "/home/j/src/core.nix" }),
                begunBy("start a cell to mend the gate", null),
                begunBy("start a cell for //areas/shoal", { cwd: "/home/j/src/core.nix" }),
                begunBy("start a cell to read //system/reef/README.md",
                    { cwd: "/home/j/src/core.nix" })],
            [{ place: "//areas/reef", named: "//areas/reef", near: "" },
                { place: "core.nix", named: "", near: "" },
                { place: "", named: "//areas/scm/lagoon", near: "//system/scm/lagoon" },
                { place: "tidepool", named: "", near: "" },
                { place: "//areas/shoal", named: "//areas/shoal", near: "" },
                { place: "core.nix", named: "", near: "" }]);

        // What the foot goes by, of how the places stand as Agents holds them: coming
        // while asked for or never asked, none once an ask is answered with no place.
        const stand = (places, asking, asked, unlisted) => {
            const by = Starts.aheadOf("", false, { places, asking, asked, unlisted });
            return [by.coming, by.listed, by.none, by.unlisted];
        };
        Expect.same("the places are coming while asked for or never yet asked",
            [stand(0, true, true, ""), stand(0, false, false, ""), stand(3, true, true, ""),
                stand(0, true, true, "the node is gone")],
            [[true, false, false, ""], [true, false, false, ""], [true, true, false, ""],
                [true, false, false, "the node is gone"]]);
        Expect.same("an ask answered with no place is none listed, never coming for good",
            stand(0, false, true, ""), [false, false, true, ""]);
        Expect.same("an ask that failed says why only while no list is held",
            [stand(0, false, true, "the node is gone"), stand(3, false, true, "the node is gone"),
                stand(3, false, false, undefined)],
            [[false, false, false, "the node is gone"], [false, true, false, ""],
                [false, true, false, ""]]);
        Expect.same("it keeps what his words named that's no place, only where it has none",
            [Starts.aheadOf("", false, { places: 2, named: "//a/b", near: "//c/b" }),
                Starts.aheadOf("//c/b", false, { places: 2, named: "//c/b", near: "" }),
                Starts.aheadOf("", false, { places: 2 })].map(one => [one.named, one.near]),
            [["//a/b", "//c/b"], ["", ""], ["", ""]]);
        Expect.same("it keeps the place and whether it's said over a session",
            [Starts.aheadOf("core.nix", true, { places: 2 }),
                Starts.aheadOf(undefined, null, { places: 2, asked: true })]
                .map(by => [by.place, by.over]), [["core.nix", true], ["", false]]);

        // The place the foot named as he pressed is the one asked for, once the cloud's
        // offers are heard and waiting on no list; only where it said the places were
        // coming is it the one worked out once they're heard; and where it said nothing
        // would start, nothing does, at once.
        const named = { place: "core.nix", coming: false };
        const coming = { place: "", coming: true };
        const nothing = { place: "", coming: false, none: true };
        const now = { place: "tidepool", coming: false };
        const still = { place: "tidepool", coming: true };
        const unheard = { place: "", coming: true };
        const all = { offers: true, anyway: false };
        const unoffered = { offers: false, anyway: false };
        const late = { offers: false, anyway: true };
        const asked = (kept, heard, by) => Starts.askedAt(kept, heard, by);
        const whyOf = at => Starts.whyNowhere(at.by, { startUnheard: "not heard in time" });
        Expect.same("a start begins where the foot said it would, whatever is worked out later",
            [asked(named, all, now), asked(named, all, still), asked(named, late, now),
                asked(named, all, { place: "" })].map(at => [at.place, at.by === named]),
            [["core.nix", true], ["core.nix", true], ["core.nix", true], ["core.nix", true]]);
        Expect.same("and waits only on what the cloud offers",
            [asked(named, unoffered, now), asked(named, unoffered, still)], [null, null]);
        Expect.same("a start the foot said starts nothing starts nothing, and waits on none",
            [asked(nothing, all, now), asked(nothing, unoffered, still)]
                .map(at => [at.place, at.by === nothing]), [["", true], ["", true]]);
        Expect.same("one said while the places were coming waits on them and the offers",
            [asked(coming, all, still), asked(coming, unoffered, now),
                asked(coming, unoffered, still)], [null, null, null]);
        Expect.same("and then begins where it's worked out by what stands then",
            [asked(coming, all, now), asked(coming, late, now), asked(coming, late, still)]
                .map(at => [at.place, at.by === now, at.by === still]),
            [["tidepool", true, false], ["tidepool", true, false], ["tidepool", false, true]]);
        // Nothing the cloud offers would give it a place, and waiting on that he read
        // "starting" for most of a minute before the no.
        Expect.same("heard with no place to begin at, it's nowhere at once, waiting on no offers",
            [asked(coming, unoffered, nothing), asked(coming, all, nothing)]
                .map(at => [at.place, at.by === nothing]), [["", true], ["", true]]);
        // One reading says whether the places are heard, the one the foot goes by: with
        // none asked for and none ever answered, a second one kept here let the start
        // go, to be told they weren't heard in time before any time had run.
        Expect.same("the places still unheard, it waits its patience out before it says so",
            [asked(coming, all, unheard), asked(coming, unoffered, unheard)], [null, null]);
        Expect.same("and then begins nowhere, the places not heard in time",
            [asked(coming, late, unheard)].map(at => [at.place, at.by === unheard, whyOf(at)]),
            [["", true, "not heard in time"]]);
        // The record is what holds a start to what the foot said, so one with none
        // starts nothing: read as places coming, it began wherever was worked out later.
        Expect.same("a start with no record of what the foot said begins nowhere, to be said again",
            [asked(null, all, now), asked(undefined, late, now), asked(null, unoffered, still),
                asked(coming, late, undefined), asked(coming, late, null)]
                .map(at => [at.place, whyOf(at)]),
            [["", "not heard in time"], ["", "not heard in time"], ["", "not heard in time"],
                ["", "not heard in time"], ["", "not heard in time"]]);

        // Where the session works is kept as it stood at his Return, a copy and never
        // the record the session goes on writing.
        const presence = { cwd: "/home/j/src/core.nix", repo: "core.nix", title: "logs" };
        const asItStood = Starts.worked(presence);
        presence.cwd = "/home/j/world";
        Expect.same("where a session works is kept as it stood, whatever it says after",
            [asItStood, Starts.worked({ repo: 7 }), Starts.worked(null), Starts.worked(undefined)],
            [{ cwd: "/home/j/src/core.nix", repo: "core.nix" }, { cwd: "", repo: "7" }, null,
                null]);
        // The foot asks the places again only while it stands on an ask that failed.
        const foot = (places, asking, unlisted) => Starts.failed(
            Starts.aheadOf("", false, { places, asking, asked: true, unlisted }));
        Expect.same("the foot stands on a failed ask only while it says why and no list is held",
            [foot(0, false, "the node is gone"), foot(0, true, "the node is gone"),
                foot(3, false, "the node is gone"), foot(0, false, ""), foot(0, true, ""),
                Starts.failed(null), Starts.failed(undefined)],
            [true, true, false, false, false, false, false]);

        // Every start typed on the line is asked on one key, so what Agents says on it is
        // the line's only where it's of the start asked: how the ask ended while the line
        // holds none yet, and a session up or lost only by the hold it started under.
        const up = held => ({ started: true, up: true, address: "TERN02", machine: "osprey",
            held });
        const lost = held => ({ started: false, why: "it wasn't up in time", held });
        const none = { held: "", machine: "" };
        const h2 = { held: "h2", machine: "osprey" };
        Expect.same("how the ask ended is the line's while it holds no start yet",
            [Starts.mine({ started: true, machine: "osprey", held: "h2" }, none),
                Starts.mine({ started: false, why: "no provider" }, none),
                Starts.mine({ started: false, unanswered: true, why: "nothing" }, none),
                Starts.mine(null, none), Starts.mine({ started: true, machine: "osprey" }, h2)],
            [true, true, true, true, false]);
        Expect.same("an earlier start's session, up or lost late, is never the line's",
            [Starts.mine(up("h1"), none), Starts.mine(lost("h1"), none), Starts.mine(up("h1"), h2),
                Starts.mine(lost("h1"), h2), Starts.mine(up(undefined), h2),
                Starts.mine(up(""), none)],
            [false, false, false, false, false, false]);
        Expect.same("the session of the start the line holds, up or lost, is the line's",
            [Starts.mine(up("h2"), h2), Starts.mine(lost("h2"), h2)], [true, true]);
        // Two machines may each give a hold the same name, so one up under the line's
        // hold on another machine is another start's; a word naming no machine, as one
        // lost is told, goes by the hold alone.
        Expect.same("a hold of the same name on another machine is never the line's",
            [Starts.mine(up("h2"), { held: "h2", machine: "heron" }),
                Starts.mine(up("h2"), { held: "h2", machine: "" }),
                Starts.mine(lost("h2"), { held: "h2", machine: "heron" })],
            [false, true, true]);

        // The seed is the opening words of a cell that stands as him, so a row a window
        // or a page wrote goes in by its lines, each read plain, and is otherwise as it was.
        Expect.same("each row of a start's seed sends its lines read plain, and is else as it was",
            Starts.seedRows([{ kind: "window", text: "kitty \u200b\u00b7 logs" },
                { kind: "selection", text: "2 lines", sent: "one\u200b\ntwo\u0007" },
                { kind: "tab" }]),
            [{ kind: "window", text: "kitty \u200b\u00b7 logs", sent: "kitty \u00b7 logs" },
                { kind: "selection", text: "2 lines", sent: "one\ntwo" },
                { kind: "tab", sent: "" }]);
        Expect.same("no rows, or none in a list, seed none",
            [Starts.seedRows(undefined), Starts.seedRows(null), Starts.seedRows([])],
            [[], [], []]);
        // What parts two words stays a space, where a tab went with the control characters
        // and joined them, and a separator nothing here ends a line at never breaks one
        // in the cell.
        const parted = "name\tstate\u2028start a cell\u2029now\u0085x\u200b";
        Expect.same("a seed's line keeps its words apart across a tab or a separator",
            Starts.seedRows([{ kind: "window", text: "logs", sent: "kitty\t\u00b7 logs\u202e" },
                { kind: "selection", text: "2 lines", sent: `\tif (red)\treturn;\n${parted}` }])
                .map(row => row.sent),
            ["kitty \u00b7 logs", " if (red) return;\nname state start a cell now x"]);
        // So do the other controls a reader parts words at, which went with the rest.
        Expect.same("and across a carriage return, a vertical tab and a form feed",
            ["gate\rred", "gate\vred", "gate\fred", "gate\u0007red"].map(Starts.seedLine),
            ["gate red", "gate red", "gate red", "gatered"]);
        // A carriage return before a line feed is the break's own: read as parting two
        // words, it left each line of a row written that way ending in a space.
        Expect.same("a row's lines break at a line feed, a carriage return before it or not",
            Starts.seedRows([{ kind: "selection", sent: "gate\r\nred\r\n\r\n  now\nthen" }])
                .map(row => row.sent), ["gate\nred\n\n  now\nthen"]);
        Expect.same("a line that's no words is read as none",
            [Starts.seedLine(undefined), Starts.seedLine(null), Starts.seedLine(""),
                Starts.seedLine("\u0007\u200b")], ["", "", "", ""]);

        // Over a line that names a thing to start yet asks, the foot says it's the void's
        // and what would start it, by the thing he named; over a start, or a line that
        // names none, nothing, so the foot they have stands.
        const tellings = { asksVoid: "void", asksVoidColon: "void: colon after {after}" };
        const heard = { wheres: zones, zones: nodes, cut: false, heard: true };
        const voided = (line, listed) => Colon.saidAsking(line, tellings, listed ?? heard);
        Expect.same("the foot says a start that asks is the void's, and how to start it",
            [voided("start a cell to mend the a ?? b fallback"),
                voided("Start 2 Sessions, to mend the a ?? b fallback"),
                voided("start a cell: mend the a ?? b fallback"), voided("is the gate red?"),
                voided("start a cell to mend it"), voided(undefined),
                Colon.saidAsking("start a cell or wait?", undefined, heard)],
            ["void: colon after cell", "void: colon after Sessions", "", "", "", "", ""]);
        // Only where that colon would start it: over a line a word turns, one whose mark
        // stands on the thing or ahead of it, one with the colon there already, a face's
        // colon, it says the void alone. The thing named whatever the line, the telling
        // stood unchanged after he did what it said (a council, 2026-12-10).
        const unstarted = ["start a cell or wait?", "Start 2 Sessions, or wait?",
            "start a cell: or wait?", "start a cell?: mend the gate",
            "start a? cell to mend the gate", "please? start a cell now",
            "start a cell:) or not?", "start a cell ?"];
        Expect.same("over a line no colon would start, it says the void alone",
            unstarted.filter(line => voided(line) !== "void"), []);
        // The word it names is one the line begins a start by with a colon typed after
        // it, at the place the line puts: the thing where it puts none or puts a zone
        // further on, which no colon sets off, and the place where it puts one right
        // after the thing, which a colon on the thing would set off as task. Where the
        // place it puts is none listed, no colon starts it and none is named.
        const colons = [["start a cell in core.nix to mend the a ?? b fallback", "core.nix"],
            ["start a cell in the world repo to mend the a ?? b fallback", "world"],
            ["start a cell at //system/reef to mend the a ?? b fallback", "//system/reef"],
            ["start a cell in //nowhere/listed to mend the a ?? b fallback", ""],
            ["start a cell in \u201ccore.nix\u201d to mend the a ?? b fallback", "core.nix"],
            ["start a cell in the morning to mend the a ?? b fallback", "cell"],
            ["start a cell to mend the a ?? b fallback in //system/reef", "cell"],
            ["start a cell now: gate red?", "cell"]];
        Expect.same("the word it names is the one a colon after keeps the place by",
            colons.map(([line]) => voided(line)),
            colons.map(([, after]) => after === "" ? "void" : `void: colon after ${after}`));
        // The colon typed as he'd type it reading the foot: right after the first place
        // his line holds the word named, whatever rounds it. Typed after what rounds it,
        // as the try once was, a closing bracket made a face of it.
        const typedAt = (line, after) => line.replace(after, () => `${after}:`);
        const strays = lines => lines.filter(([line, after]) => {
            const now = saidIn(line, false);
            const then = saidIn(typedAt(line, after), false);
            return !Starts.begins(typedAt(line, after)) || now.place !== then.place
                || now.named !== then.named;
        });
        Expect.same("and each of those lines, the colon typed there, starts at the same place",
            strays(colons.filter(([, after]) => after !== "")), []);
        // A word named inside a bracket or a quote takes its colon ahead of what closes
        // it, where a colon after the bracket's closing is tried no more: "(cell:)" is a
        // face and starts nothing, so over that line the foot names a word further on,
        // as it does past "[core.nix]", whose closing is a face's mouth too. And a word
        // that stands earlier in his line too is never the one named: the colon typed
        // after the first of them is another line than the one tried.
        const rounded = [["start a (cell) to mend the a ?? b fallback", "to"],
            ["start a \"cell\" to mend the a ?? b fallback", "cell"],
            ["start a cell in [core.nix] to mend the a ?? b fallback", "to"],
            ["start a cell (in core.nix) to mend the a ?? b fallback", "to"],
            ["start a cell in core.nix, core.nix being red: why a ?? b", "core.nix"]];
        Expect.same("a word named in a bracket or a quote is one a colon inside it starts by",
            rounded.map(([line]) => voided(line)),
            rounded.map(([, after]) => `void: colon after ${after}`));
        Expect.same("and each of those, the colon typed there, starts at the same place",
            strays(rounded), []);
        Expect.same("a word that stands earlier in his line too is not the one named",
            voided("start a cell in [core.nix] core.nix to mend the a ?? b fallback"), "void");
        Expect.same("a word it names is said as any of his is, what isn't plain a mark",
            voided("start a cell in caf\u00e9 to mend the a ?? b fallback",
                { wheres: [{ start: "caf\u00e9" }], zones: [], cut: false, heard: true }),
            "void: colon after caf?");
        // A place is one only by the list: with the places not heard, a line putting
        // something by "in", or holding a //path past its thing whatever word puts it,
        // is told the void alone, and any other as before.
        const awaited = { wheres: [], zones: [], cut: false, heard: false };
        const lagoon = "start a cell on zone //system/scm/lagoon to mend the a ?? b";
        Expect.same("with the places unheard, a line that puts one by in names no colon",
            [voided("start a cell in core.nix to mend the a ?? b fallback", awaited),
                voided(lagoon, awaited),
                voided("start a cell to mend the a ?? b fallback in //system/reef", awaited),
                voided("start a cell to mend the a ?? b fallback", awaited),
                Colon.saidAsking("start a cell to mend the a ?? b fallback", tellings, undefined)],
            ["void", "void", "void", "void: colon after cell", "void: colon after cell"]);
        // Heard, the zone is the word named; and one put too far past the thing for a
        // colon after it to set a task off has no colon that keeps it, so none is named.
        Expect.same("heard, the same line names the zone it puts, where a colon there starts",
            [voided(lagoon), voided(lagoon.replace("on zone", "on the world zone"))],
            ["void: colon after //system/scm/lagoon", "void"]);
        // A list cut short may lack a repository for good, so by "in" it names none
        // either; a //path it passes on to the node unlisted, so that one it still names.
        const short = { wheres: zones, zones: nodes, cut: true, heard: true };
        Expect.same("with the list cut short, a line that puts one by in names no colon",
            [voided("start a cell in core.nix to mend the a ?? b fallback", short),
                voided("start a cell in the morning to mend the a ?? b fallback", short),
                voided("start a cell at //system/reef to mend the a ?? b fallback", short),
                voided("start a cell to mend the a ?? b fallback", short)],
            ["void", "void", "void: colon after //system/reef", "void: colon after cell"]);
        // Where the line says the start a colon would make begins nowhere, none is
        // named: asked with the very words tried, and only of a try that would start.
        const triedSo = [];
        const beginning = say => Object.assign({}, heard, { begun: tried => {
            triedSo.push(tried);
            return say;
        } });
        Expect.same("a colon whose start would begin nowhere is never named",
            [voided("start a cell to mend the a ?? b fallback", beginning(false)),
                voided("start a cell to mend the a ?? b fallback", beginning(true)),
                voided("start a cell or wait?", beginning(true)), triedSo],
            ["void", "void: colon after cell", "void",
                ["start a cell: to mend the a ?? b fallback",
                    "start a cell to: mend the a ?? b fallback",
                    "start a cell: to mend the a ?? b fallback"]]);
        // It begins somewhere at a place worked out for it, or where Return asks him
        // where; nowhere with the places on their way, unlisted or none.
        const somewhere = (place, how) => Colon.somewhere(Starts.aheadOf(place, false, how),
            ["core.nix", "world"]);
        Expect.same("a start begins somewhere at a place, or where Return asks him where",
            [somewhere("core.nix", { places: 4, asking: false, asked: true, unlisted: "" }),
                somewhere("", { places: 4, asking: false, asked: true, unlisted: "" }),
                somewhere("", { places: 4, asking: true, asked: true, unlisted: "" }),
                somewhere("", { places: 0, asking: false, asked: true, unlisted: "" }),
                somewhere("", { places: 0, asking: false, asked: true, unlisted: "down" }),
                somewhere("", { places: 4, asking: false, asked: true, unlisted: "",
                    named: "nowhere" }),
                Colon.somewhere(null, ["core.nix", "world"]),
                Colon.somewhere(Starts.aheadOf("", false, { places: 4, asked: true }),
                    ["core.nix"])],
            [true, true, false, false, false, false, false, false]);
        // The places count as heard as a start's own foot counts them: a list held is
        // one, whatever became of an ask since, and with none held only an ask answered.
        Expect.same("the places are heard with a list held, or an ask answered with none",
            [Colon.heard({ places: 3, asking: true, asked: false, unlisted: "down" }),
                Colon.heard({ places: 0, asking: false, asked: true, unlisted: "" }),
                Colon.heard({ places: 0, asking: true, asked: true, unlisted: "" }),
                Colon.heard({ places: 0, asking: false, asked: false, unlisted: "" }),
                Colon.heard({ places: 0, asking: false, asked: true, unlisted: "down" })],
            [true, true, false, false, false]);
        // What rounds a place's name is walked off each end and nothing further in,
        // and a //path's ending slashes likewise.
        Expect.same("a word is rounded at its ends alone, and a //path loses its ending slashes",
            [Starts.roundedPlace("(\u201ccore.nix\u201d)."), Starts.roundedPlace("a)b"),
                Starts.roundedPlace(")))"), Starts.roundedPlace(undefined),
                Starts.roundedPlace(`${")".repeat(4000)}x`), Starts.roundedPlace("(cell:)")],
            ["core.nix", "a)b", "", "", `${")".repeat(4000)}x`, "cell"]);
        Expect.same("and Agents' own words say so",
            [Colon.saidAsking("start a cell to mend the a ?? b fallback", shippedSaid(), heard),
                Colon.saidAsking("start a cell or wait?", shippedSaid(), heard)],
            ["asks the void, and starts nothing: a colon after cell starts it",
                "asks the void, and starts nothing"]);
        // A thing rounded by more marks than any word bears is read as none, so a run of
        // them a line long is rounded at no key.
        Expect.same("a thing behind a run of marks longer than any word is none",
            [Starts.begins(`start a cell${"!".repeat(5)} now`),
                Starts.begins(`start a cell${"!".repeat(24)} now`)], [true, false]);

        // Ahead of his Return the foot names the place, which he never typed: said over
        // no session it's the one he last started work in, and that went unsaid.
        const feet = { starts: "starts", startsIn: "starts in {place}",
            startsNowhere: "starts nothing: no session",
            startsUnlisted: "starts nothing: no list" };
        const ahead = (place, coming, listed) => Starts.saidAhead(place, { coming, listed }, feet);
        Expect.same("the foot names the place a start begins at, whatever the places' state",
            [ahead("core.nix", false, true), ahead("//areas/reef", true, false),
                ahead("$& tidepool", false, true)],
            ["starts in core.nix", "starts in //areas/reef", "starts in $& tidepool"]);
        Expect.same("with no place it says it starts only while the places are coming",
            [ahead("", true, false), ahead("", true, true)], ["starts", "starts"]);
        Expect.same("with none to begin at it says nothing would, and for want of which",
            [ahead("", false, true), ahead("", false, false)],
            ["starts nothing: no session", "starts nothing: no list"]);
        Expect.same("words it wasn't given say nothing",
            [Starts.saidAhead("core.nix", { coming: false, listed: true }, undefined),
                Starts.saidAhead("", { coming: false, listed: false }, {})], ["", ""]);
        // Said over a session that works in no place listed, as a hosted one whose folder
        // is his home, it was told to say it over a session's window, which he had.
        const unread = Object.assign({ startsUnread: "starts nothing: its session's unlisted",
            startsNone: "starts nothing: none listed" }, feet);
        // A node that answers with no place to start in lists none, which isn't the list
        // failing to come.
        Expect.same("with none listed by a node that answered it says so, over a session or not",
            [Starts.saidAhead("", { coming: false, listed: false, none: true }, unread),
                Starts.saidAhead("", { coming: false, listed: false, none: true, over: true },
                    unread), Starts.saidAhead("", { coming: true, listed: false, none: true },
                    unread)],
            ["starts nothing: none listed", "starts nothing: none listed", "starts"]);
        const over = (coming, listed) => Starts.saidAhead("", { coming, listed, over: true },
            unread);
        Expect.same("over a session working in no place listed it says that, not to find one",
            [over(false, true), over(false, false), over(true, true),
                Starts.saidAhead("core.nix", { coming: false, listed: true, over: true }, unread)],
            ["starts nothing: its session's unlisted", "starts nothing: no list", "starts",
                "starts in core.nix"]);
        // He said where, so what he needs is the name that would have worked: said
        // ahead of anything about a session, once the places are listed.
        const strange = Object.assign({ startsUnknown: "starts nothing: {place} unlisted",
            startsUnknownNear: "starts nothing: {place} unlisted, {near} is" }, unread);
        const footFor = by => Starts.saidAhead("", by, strange);
        Expect.same("a place his words named that's none listed is said, with the zone near it",
            [footFor({ listed: true, named: "//a/b", near: "//c/b", over: true }),
                footFor({ listed: true, named: "//a/$&", near: "" }),
                footFor({ listed: true, named: "//a/{near}", near: "//c/b" }),
                footFor({ coming: true, listed: true, named: "//a/b" }),
                footFor({ listed: false, named: "//a/b" }),
                footFor({ listed: false, none: true, named: "//a/b" })],
            ["starts nothing: //a/b unlisted, //c/b is", "starts nothing: //a/$& unlisted",
                "starts nothing: //a/{near} unlisted, //c/b is", "starts",
                "starts nothing: no list", "starts nothing: none listed"]);
        const whys = { startUnplaced: "say it over a session", startNone: "none listed",
            startUnknown: "{place} unlisted", startUnknownNear: "{place} unlisted; {near} is",
            startUnread: "its session's unlisted", startUnlisted: "not listed: {why}",
            startUnheard: "not heard in time" };
        Expect.same("the void is told none is listed where the node answered with none",
            [Starts.whyNowhere({ over: true, unlisted: "", none: true }, whys),
                Starts.whyNowhere({ over: false, none: true }, whys),
                Starts.whyNowhere({ over: true, unlisted: "the node is gone", none: true }, whys),
                Starts.whyNowhere({ over: true, coming: true }, whys),
                Starts.whyNowhere({ coming: true, unlisted: "the node is gone" }, whys)],
            ["none listed", "none listed", "not listed: the node is gone", "not heard in time",
                "not listed: the node is gone"]);
        Expect.same("the void is told the place his words named is none listed, and the one near",
            [Starts.whyNowhere({ over: true, named: "//a/b", near: "//c/b" }, whys),
                Starts.whyNowhere({ named: "//a/b", near: "" }, whys),
                Starts.whyNowhere({ named: "//a/b", coming: true }, whys),
                Starts.whyNowhere({ named: "//a/b", unlisted: "the node is gone" }, whys)],
            ["//a/b unlisted; //c/b is", "//a/b unlisted", "not heard in time",
                "not listed: the node is gone"]);
        // The words shipped say each state apart, the place where it has one, and that
        // nothing starts wherever nothing would: a made-up table alone held none of them.
        const shipped = root.shippedSaid();
        const footOf = by => Starts.saidAhead(by.place ?? "", by, shipped);
        const feetSaid = [footOf({ place: "//areas/reef" }), footOf({ coming: true }),
            footOf({ listed: false, none: true }), footOf({ listed: false }),
            footOf({ listed: true, over: true }), footOf({ listed: true }),
            footOf({ listed: true, named: "//a/b" }),
            footOf({ listed: true, named: "//a/b", near: "//c/b" })];
        Expect.same("the shipped words say each state of the foot, and each apart",
            [feetSaid.every(one => one !== ""), new Set(feetSaid).size,
                feetSaid[0].endsWith("in //areas/reef"),
                feetSaid.slice(2).every(one => one.startsWith("starts nothing: ")),
                feetSaid.slice(0, 2).some(one => one.startsWith("starts nothing"))],
            [true, 8, true, true, false]);
        // The foot is cut at its end where it runs long, so the zone that would work
        // comes first and what he typed, which he knows, last.
        Expect.same("and name the place he said, the zone near it first",
            [feetSaid[6].includes("//a/b"), feetSaid[7].endsWith("//a/b isn't"),
                feetSaid[7].startsWith("starts nothing: //c/b is")], [true, true, true]);
        const whysSaid = [Starts.whyNowhere({ unlisted: "the node is gone" }, shipped),
            Starts.whyNowhere({ none: true }, shipped),
            Starts.whyNowhere({ over: true }, shipped), Starts.whyNowhere({}, shipped),
            Starts.whyNowhere({ over: true, coming: true }, shipped),
            Starts.whyNowhere({ named: "//a/b" }, shipped),
            Starts.whyNowhere({ named: "//a/b", near: "//c/b" }, shipped)];
        Expect.same("and each why the void is told of a start with no place",
            [whysSaid.every(one => one !== ""), new Set(whysSaid).size,
                whysSaid[0].endsWith(": the node is gone"), whysSaid[5].startsWith("//a/b "),
                whysSaid[6].includes("; //c/b is, should he mean that one")],
            [true, 7, true, true, true]);
        Expect.same("the void is told the same of a start with no place to begin at",
            [Starts.whyNowhere({ over: true, unlisted: "" }, whys),
                Starts.whyNowhere({ over: false, unlisted: "" }, whys),
                Starts.whyNowhere({ over: true, unlisted: "$& none answers" }, whys),
                Starts.whyNowhere({ over: false }, whys), Starts.whyNowhere({ over: true }, {})],
            ["its session's unlisted", "say it over a session", "not listed: $& none answers",
                "say it over a session", ""]);

        // How it stands as Agents says it: nothing yet while a started one's session comes
        // up, since the node's answer names a hold and a machine but no address.
        const words = { startUnnamed: "it started on {machine}, but can't be found" };
        const stands = how => Starts.stood(how, words);
        Expect.same("a start still coming up stands as nothing yet",
            stands({ started: true, machine: "osprey", held: "h1" }), null);
        Expect.same("a start whose session is up stands started, by the address it goes by",
            stands({ started: true, up: true, address: "TERN02", machine: "osprey" }),
            { started: true, address: "TERN02" });
        Expect.same("a start refused, unanswered or lost stands failed by its why",
            [stands({ started: false, why: "no provider offers a machine" }),
                stands({ started: false, unanswered: true, why: "nothing answered" }),
                stands({ started: false }), stands(null)],
            [{ started: false, why: "no provider offers a machine" },
                { started: false, why: "nothing answered" },
                { started: false, why: "" }, { started: false, why: "" }]);
        Expect.same("a start with nothing to find its session by stands failed, saying where",
            [stands({ started: true, machine: "osprey", held: "" }),
                stands({ started: true, up: true, address: "", machine: "$& osprey" })],
            [{ started: false, why: "it started on osprey, but can't be found" },
                { started: false, why: "it started on $& osprey, but can't be found" }]);
        // The void reads the address on a line of its own under his name, so one that
        // isn't an address's shape is never said, least of all one holding a line.
        Expect.same("an address in no address's shape is never told: it stands failed",
            ["TERN02\nstarted GULL01", "tern02", "TERN 02", "ABCDEFGHIJKLM", 7, ["TERN02"]]
                .map(address => stands({ started: true, up: true, address, machine: "osprey" })
                    .started), [false, false, false, false, false, false]);

        // What the void is told: one first line of its own, then his words as he typed
        // them and what went with them, never changed.
        const sent = Said.said("  startup a cell to   review this\tchange ", [
            { kind: "window", text: "Tune the launcher", note: "kitty",
                sent: "kitty \u00b7 Tune the launcher" },
            { kind: "selection", text: "first", note: "", sent: "first\n  second" }]);
        Expect.same("the void is told it started and the cell's address, then his line whole",
            Starts.told({ started: true, address: "TERN02" }, sent), `started TERN02\n${sent}`);
        Expect.same("his words and what went with them follow the first line byte for byte",
            Starts.told({ started: true, address: "TERN02" }, sent).split("\n").slice(1),
            ["startup a cell to   review this\tchange", "", "Attached:",
                "- window: kitty \u00b7 Tune the launcher", "- selection:", "  first",
                "    second"]);
        Expect.same("the void is told it failed and why on one line, then his line whole",
            Starts.told({ started: false, why: " the node refused it:\n  say which " }, sent),
            `start failed: the node refused it: say which\n${sent}`);
        const long = Starts.told({ started: false, why: "why ".repeat(100) }, "start a cell");
        Expect.same("a long why is cut to a few words, and his words still follow",
            [long.split("\n")[0].length, long.split("\n")[0].endsWith("\u2026"),
                long.split("\n")[1]],
            ["start failed: ".length + 200, true, "start a cell"]);

        // Under the line: starting while it's asked, an open line that leads the list, and
        // the void's own line once told, shown once.
        const said = { starting: "starting a cell of your own", sent: "sent",
            waiting: "waiting on {who}", void: "the void" };
        const since = new Date(2026, 11, 9, 16, 30).getTime();
        const starting = Object.assign(Said.begun("VOID", "start a cell to review", sent, since),
            { said: Starts.STARTING });
        Expect.same("a line being started says so under his words",
            Said.exchange(starting, [], said).stands, "starting a cell of your own");
        const older = Said.begun("VOID", "an older line", "an older line", since - 60000);
        Expect.same("a line being started is open, so it leads the list",
            [Said.open(starting, [], {}), Said.gathered([older, starting], [], [])
                .map(one => one.line)],
            [true, ["start a cell to review", "an older line"]]);
        const told = Starts.told({ started: true, address: "TERN02" }, sent);
        const kept = Said.fromServed("VOID", { id: `talk-${since + 5000}`, words: told });
        Expect.same("once told, the line is the one the void keeps, its first line leading",
            [kept.line.split("\n")[0], kept.sent === told, kept.said], ["started TERN02", true,
                "sent"]);
        Expect.same("the void's keeping of it shows once beside the line told here",
            Said.gathered([kept], [Said.fromServed("VOID", { id: `talk-${since + 6000}`,
                words: told })], []).length, 1);
    })
}
