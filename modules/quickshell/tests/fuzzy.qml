// What the launcher's matcher must find, and how fast, run in Qt's own
// JavaScript engine, the one the shell runs it in. The
// `the-launcher-finds-what-is-meant` check copies Fuzzy.js beside this file
// and runs `qml -platform offscreen fuzzy.qml`, over a fixed list shaped like
// a real desktop's: its actions, programs and session commands. Each query
// names the row that has to come first, leaves few rows, or finds nothing.
// It copies fuzzy.json beside it too, every case the daemons' matcher is
// held to, each scored and marked as it says.
import QtQuick
import "Fuzzy.js" as Fuzzy

QtObject {
    readonly property var names: [
        "Open a terminal",
        "Open a terminal below this window",
        "Open the next window below this one",
        "Show these shortcuts",
        "Close the window",
        "Focus the column to the left, or the screen past it",
        "Focus the column to the right, or the screen past it",
        "Focus the window above, or the workspace past it",
        "Focus the window below, or the workspace past it",
        "Focus the first column",
        "Focus the last column",
        "Find a window",
        "Focus the floating windows, or the tiled ones",
        "Move the column left, or onto the screen past it",
        "Move the column right, or onto the screen past it",
        "Move the column to the workspace above",
        "Move the column to the workspace below",
        "Move the column to the start",
        "Move the column to the end",
        "Move the window into the column on the left, or out of its own",
        "Move the window into the column on the right, or out of its own",
        "Move the window up, or onto the workspace past it",
        "Move the window down, or onto the workspace past it",
        "Focus the screen to the left",
        "Focus the screen to the right",
        "Focus the screen above",
        "Focus the screen below",
        "Move the column to the screen to the left",
        "Move the column to the screen to the right",
        "Move the column to the screen above",
        "Move the column to the screen below",
        "Move the window to the screen to the left",
        "Move the window to the screen to the right",
        "Move the window to the screen above",
        "Move the window to the screen below",
        "Go to the workspace above",
        "Go to the workspace below",
        "Move the workspace up",
        "Move the workspace down",
        "Move the window to the workspace above",
        "Move the window to the workspace below",
        "Move the workspace to the screen before",
        "Move the workspace to the screen after",
        "Show every workspace",
        "Cycle the column's width",
        "Cycle the window's height",
        "Widen the column",
        "Narrow the column",
        "Make the window taller",
        "Make the window shorter",
        "Give the window back its share of the column's height",
        "Make the column as wide as the screen, or put it back",
        "Widen the column into the space beside it",
        "Stretch the window to the screen's edges, or put it back",
        "Fill the screen with the window, or put it back",
        "Float the window, or tile it again",
        "Tell the window it fills the screen, but keep it in its tile",
        "Show the column's windows as tabs, or stacked",
        "Centre the window",
        "Centre every column in view",
        "Give every key to the window, or take them back",
        "Turn the volume up",
        "Turn the volume down",
        "Mute the speakers, or unmute them",
        "Mute the microphone, or unmute it",
        "Play or pause the music",
        "Play the next track",
        "Play the previous track",
        "Brighten the screen",
        "Dim the screen",
        "Take a screenshot of a region",
        "Take a screenshot of the screen",
        "Take a screenshot of the window",
        "kitty",
        "Google Chrome",
        "Slack",
        "Neovim",
        "1Password",
        "btop",
        "Files",
        "Settings",
        "Lock the screen",
        "Suspend the machine",
        "Log out",
        "Reboot the machine",
        "Power off the machine",
        "Join a Wi-Fi network",
        // Two words written with hyphens, and one whose first letter's
        // lower case is two letters, so it's made ready the long way.
        "Jean-Luc Picard-Smith",
        "\u0130zmir Caf\u00e9-Bar"
    ].concat([1, 2, 3, 4, 5, 6, 7, 8, 9].reduce((all, n) => all.concat([
        `Go to workspace ${n}`,
        `Move the column to workspace ${n}`,
        `Move the window to workspace ${n}`
    ]), []))

    readonly property var firsts: ({
        "vol up": "Turn the volume up",
        "vol": "Turn the volume up",
        "vol down": "Turn the volume down",
        "loc": "Lock the screen",
        "lock": "Lock the screen",
        "workspace up": "Move the workspace up",
        "below": "Focus the screen below",
        "tab": "Show the column's windows as tabs, or stacked",
        "float": "Float the window, or tile it again",
        "close": "Close the window",
        "term": "Open a terminal",
        "open term": "Open a terminal",
        "term below": "Open a terminal below this window",
        "kit": "kitty",
        // A word written with a hyphen, typed without it, is the same word.
        "wifi": "Join a Wi-Fi network",
        "join wifi": "Join a Wi-Fi network",
        "wi-fi": "Join a Wi-Fi network",
        "jeanluc": "Jean-Luc Picard-Smith",
        "picardsmith": "Jean-Luc Picard-Smith",
        "jean picard": "Jean-Luc Picard-Smith",
        "caf\u00e9bar": "\u0130zmir Caf\u00e9-Bar",
        "caf\u00e9-bar": "\u0130zmir Caf\u00e9-Bar",
        "chr": "Google Chrome",
        "chrome": "Google Chrome",
        "sl": "Slack",
        "neo": "Neovim",
        "1p": "1Password",
        "pass": "1Password",
        "workspace 3": "Go to workspace 3",
        "screenshot": "Take a screenshot of a region",
        "screenshot win": "Take a screenshot of the window",
        "dim": "Dim the screen",
        "bright": "Brighten the screen",
        "mute mic": "Mute the microphone, or unmute it",
        "next": "Play the next track",
        "prev": "Play the previous track",
        "pause": "Play or pause the music",
        "music": "Play or pause the music",
        "sus": "Suspend the machine",
        "reb": "Reboot the machine",
        "off": "Power off the machine",
        "log": "Log out",
        "cent": "Centre the window",
        // The word typed whole beats the word it begins.
        "wide": "Make the column as wide as the screen, or put it back",
        "widen": "Widen the column",
        "every key": "Give every key to the window, or take them back"
    })
    // Letters that start no word find nothing, initials and letters
    // inside a word among them.
    readonly property var nothing: ["zz", "qx", "xylophone", "kc", "zq", "gc", "vu", "lck", "shot", "rome", "nv"]
    readonly property var atMost: ({
        "close": 1,
        "tab": 1,
        "wide": 3,
        "float": 2,
        "lock": 1,
        "kit": 1,
        "sl": 1
    })

    function rank(things, query) {
        const words = Fuzzy.words(query);
        const need = Fuzzy.letters(words);
        const found = [];
        for (const item of things) {
            if ((item.mask & need) !== need)
                continue;
            const m = Fuzzy.match(item, words, false);
            if (m.score >= 0)
                found.push({ item: item, score: m.score, grade: m.grade });
        }
        return Fuzzy.keep(found).map(f => f.item.text);
    }

    function quoted(value) {
        return JSON.stringify(value);
    }

    // A case that throws would leave qml waiting on nothing, and the check
    // with it, so a throw fails it as a wrong answer does.
    Component.onCompleted: {
        try {
            judged();
        } catch (error) {
            console.warn(`the test threw: ${error}`);
            Qt.exit(1);
        }
    }

    function judged() {
        const things = names.map(Fuzzy.prepare);
        const failures = [];
        for (const query in firsts) {
            const found = rank(things, query);
            if (found[0] !== firsts[query])
                failures.push(`"${query}" put first ${quoted(found[0])}, not "${firsts[query]}"; `
                    + `then ${quoted(found.slice(1, 4))}`);
        }
        for (const query of nothing) {
            const found = rank(things, query);
            if (found.length > 0)
                failures.push(`"${query}" found ${quoted(found.slice(0, 3))}, but nothing should`);
        }
        for (const query in atMost) {
            const found = rank(things, query);
            if (found.length > atMost[query])
                failures.push(`"${query}" left ${found.length} rows, more than ${atMost[query]}: `
                    + quoted(found.slice(0, 5)));
        }

        // Passing over a thing whose words don't start as a typed word
        // does loses nothing: every query and every prefix of one, each a
        // letter of the alphabet alone too, finds the same things with the
        // word starts tested first as it does with them not (a match that
        // wants its positions tests neither mask), and a text's starts say
        // the same as its prepared self's.
        const alone = Array.from("abcdefghijklmnopqrstuvwxyz0123456789");
        const prefixes = Object.keys(firsts).concat(nothing, Object.keys(atMost))
            .reduce((all, q) => all.concat(Array.from(q, (_, i) => q.slice(0, i + 1))), alone);
        let unstarted = 0;
        for (const query of prefixes) {
            const words = Fuzzy.words(query);
            for (const item of things) {
                const quick = Fuzzy.match(item, words, false).score >= 0;
                if (quick !== Fuzzy.match(item, words, true).score >= 0)
                    failures.push(`"${query}" ${quick ? "found" : "missed"} "${item.text}"`
                        + " only when tested by its word starts");
                if (!Fuzzy.begins(item.starts, words))
                    unstarted++;
            }
        }
        for (const item of things)
            if (Fuzzy.starts(item.text) !== item.starts)
                failures.push(`"${item.text}" starts its words differently said alone`);
        if (unstarted === 0)
            failures.push("no thing was passed over by its word starts");
        // The letters after an apostrophe are the word's own, as in
        // "what's" or "you'll", so they're never a word typed whole: "s"
        // lands on the S that starts "Show what's on" or "Settings", which
        // the find washes, not on the s of "what's" or "Joel's". They still
        // start a word to be found by, so "roll" finds "rock'n'roll".
        for (const [query, text, at] of [["s", "Show what's on", 0],
            ["s", "Joel's Settings", 7], ["roll", "Play rock'n'roll", 12]]) {
            const landed = Fuzzy.match(Fuzzy.prepare(text), Fuzzy.words(query), true).positions;
            if ((landed ?? [])[0] !== at)
                failures.push(`"${query}" landed at ${quoted(landed)} in "${text}", not at ${at}`);
        }
        // A mark past ASCII ends a word as ASCII's do, so the word after a
        // curled quote, a long dash, an inverted mark or a bullet starts
        // there and is found by its start; with no case each was taken
        // for a letter, and the word after it began nothing. The curled
        // apostrophe reads as the straight one. Each is found as the
        // launcher asks too, its word starts tested first, where a start
        // left out of them would pass the row over without a word.
        const afterMark = [["quar", "\u201cQuarterly\u201d plan", 1],
            ["draft", "Plan\u2014draft", 5], ["hola", "\u00a1Hola!", 1],
            ["more", "Budget\u2022more", 7], ["done", "2026\u201327\u2026done", 8],
            ["roll", "Play rock\u2019n\u2019roll", 12], ["s", "Joel\u2019s Settings", 7]];
        for (const [query, text, at] of afterMark) {
            const made = Fuzzy.prepare(text);
            const landed = Fuzzy.match(made, Fuzzy.words(query), true).positions;
            if ((landed ?? [])[0] !== at)
                failures.push(`"${query}" landed at ${quoted(landed)} in "${text}", not at ${at}`);
            if (Fuzzy.match(made, Fuzzy.words(query), false).score < 0)
                failures.push(`"${query}" missed "${text}" with its word starts tested first`);
        }
        // An unseen character is a letter still, so the joiner inside an
        // emoji starts no word: the half after it is found by nothing,
        // where a joiner taken for a mark would start one there, scored
        // under a word after a space, so the miss itself is asked.
        const unseen = [["b", "a\u200db c"],
            ["\ud83d\udcbb", "\ud83d\udc69\u200d\ud83d\udcbb coder"],
            ["width", "zero\u200bwidth"], ["joiner", "word\u2060joiner"]];
        for (const [query, text] of unseen)
            if (Fuzzy.match(Fuzzy.prepare(text), Fuzzy.words(query), true).score >= 0)
                failures.push(`"${query}" started a word after an unseen character in "${text}"`);
        // A hyphen or an apostrophe past ASCII is typed as a keyboard's:
        // these are the words Provider.qml's thing closes up among a
        // row's keywords, so a name written with one gains what one
        // written in ASCII does.
        const alike = Fuzzy.words("Join a Wi\u2011Fi e\u2010mail What\u2019s").join(" ");
        if (alike !== "join a wi-fi e-mail what's")
            failures.push(`a hyphen and an apostrophe past ASCII were typed as "${alike}"`);

        // A row found by a word its name doesn't say shows that word after
        // its name, and none its name says already: a word typed that
        // starts one of the name's, wherever the matcher starts one and
        // with a hyphen closed up, or one of them in the plural, which was
        // printed on every review's row. A word that only ends in s, or
        // runs on from a name's word some other way, or is the plural of
        // a word too short to have one, or an -es after no hiss, is still
        // shown, and so is a word of the row's own that starts as an -es
        // plural does.
        const suspend = ["Suspend the machine", "suspend the machine sleep hibernate"];
        const review = ["Review jsama/tern#12",
            "review jsama/tern#12 reviews asked to review pull requests changes"];
        const wifi = ["Join a Wi-Fi network", "join a wi-fi network wifi wireless"];
        const box = ["Box", "box boxes boxed crate"];
        const marked = ["(Review) tern: now", "(review) tern: now reviews terns changes"];
        const short = ["Do it as a guest", "do it as a guest its does guests login"];
        const writer = ["LibreOffice Writer", "LibreOffice Writer word processor offices"];
        const noted = ["Not now", "not now note notes notebook later"];
        const fenced = ["[Review] ~tern~ {(Wi-Fi)} `box`_",
            "[review] ~tern~ {(wi-fi)} `box`_ reviews terns wifi boxes changes"];
        const curled = ["\u201cReview\u201d tern", "\u201creview\u201d tern reviews changes"];
        const dashed = ["Plan\u2014draft now", "plan\u2014draft now drafts later"];
        const unbroken = ["Join a Wi\u2011Fi network", "join a wi\u2011fi network wifi wireless"];
        const long = `a${"!".repeat(20000)}b Review`;
        // Review ends inside what's read of a name and tern one letter past it.
        const edged = `${"a ".repeat(95)}Review tern`;
        const echoes = [["sleep", suspend, "sleep"],
            ["sl", suspend, "sleep"], ["sus", suspend, ""], ["sus hib", suspend, "hibernate"],
            ["reviews", review, ""], ["review", review, ""], ["REVIEWS jsama", review, ""],
            ["pull req", review, "pull requests"], ["reviews ch", review, "changes"],
            ["asked", review, "asked"], ["wifi", wifi, ""], ["wire", wifi, "wireless"],
            ["re", review, ""],
            ["boxes", box, ""], ["cr", box, "crate"], ["", suspend, ""],
            ["sleep", ["Suspend", ""], ""],
            // Not narrowed to less than the plural, nor widened past it.
            ["changes", review, "changes"], ["requests", review, "requests"],
            ["wireless", wifi, "wireless"], ["boxed", box, "boxed"],
            ["boxers", ["Box", "box boxers crate"], "boxers"],
            ["reviewers", ["Review tern", "review tern reviewers"], "reviewers"],
            ["its", short, "its"], ["does", short, "does"], ["doe", short, "does"],
            ["guests", short, ""],
            // One letter short of an -es plural shows nothing, unless a
            // word of the row's own starts so; and -es is no plural after
            // a letter that doesn't hiss.
            ["boxe", ["Box", "box boxes crate"], ""], ["boxe", box, "boxed"],
            ["boxe", ["Box", "box boxed crate"], "boxed"],
            ["note", noted, "note"], ["notes", noted, "notes"], ["noteb", noted, "notebook"],
            ["note", ["Not now", "not now notebook"], "notebook"],
            // Each hiss makes an -es plural the name's, and an h that
            // isn't one of them makes none.
            ["buses", ["Bus", "bus buses"], ""], ["buzzes", ["Buzz", "buzz buzzes"], ""],
            ["watches", ["Watch", "watch watches"], ""],
            ["brushes", ["Brush", "brush brushes"], ""],
            ["bathes", ["Bath", "bath bathes"], "bathes"],
            // A name's word starts where the matcher starts one, so a
            // word typed from inside one is the name's and the others'
            // echo stands, whichever was typed first.
            ["tern ch", review, "changes"], ["tern pull", review, "pull"],
            ["pull tern", review, "pull"], ["terns ch", review, "changes"],
            ["office word", writer, "word"], ["offices", writer, ""],
            ["offices", ["OfficeWriter", "OfficeWriter offices"], ""],
            ["reviews", ["Reviewer tern", "reviewer tern reviews"], "reviews"],
            ["libreo proc", writer, "processor"],
            // At a digit and at a mark inside a word too, and in a name
            // whose lower case isn't letter for letter.
            ["10 songs", ["Top10", "top10 songs"], "songs"],
            ["#12 ch", ["Review jsama/tern#12", "review jsama/tern#12 #12 changes"], "changes"],
            ["reviews", ["\u0130stanbul Review", "review reviews changes"], ""],
            ["reviews ch", ["\u0130stanbul Review", "review reviews changes"], "changes"],
            // The row's other words are read the same way, so one found
            // from inside is said whole, as the row writes it.
            ["wifi", ["Join a network", "join a network wi-fi"], "wi-fi"],
            ["fi", ["Join a network", "join a network wi-fi"], "wi-fi"],
            ["mail", ["Thunderbird", "thunderbird e-mail"], "e-mail"],
            ["gtk", ["Text Editor", "text editor (GTK) cross-platform"], "(gtk)"],
            ["platform gtk", ["Text Editor", "text editor (GTK) cross-platform"], "cross-platform"],
            ["office", ["Writer", "writer LibreOffice"], "libreoffice"],
            ["proc", ["Writer", "\u0130stanbul writer processor"], "processor"],
            // Letters from the middle of a word land on neither.
            ["view", ["Review tern", "review tern viewer"], "viewer"], ["eep", suspend, ""],
            // Marks of every kind around a name's word, and a hyphen
            // behind one, leave it the name's.
            ["reviews", marked, ""], ["terns", marked, ""], ["review", marked, ""],
            ["reviews", fenced, ""], ["terns", fenced, ""], ["wifi", fenced, ""],
            ["boxes", fenced, ""], ["[review] ch", fenced, "changes"],
            // A mark past ASCII too: a word in curled quotes or after a
            // long dash is the name's, as its plural is.
            ["reviews", curled, ""], ["reviews ch", curled, "changes"],
            ["drafts", dashed, ""], ["draft la", dashed, "later"],
            // A hyphen past ASCII closes up as ASCII's does, and a word
            // of the row's own is said as the row writes it, its hyphen
            // or apostrophe past ASCII kept, also where a letter's lower
            // case is two and the text is made from its codes.
            ["wifi", unbroken, ""],
            ["mail", ["Thunderbird", "thunderbird e\u2010mail"], "e\u2010mail"],
            ["what's", ["News", "news what\u2019s new"], "what\u2019s"],
            ["what", ["Writer", "\u0130stanbul writer what\u2019s"], "what\u2019s"],
            // A name another program wrote is read no further than a row
            // draws it, however long its run of marks, and its other
            // words no further than a bounded run: a word past either is
            // not the name's, and past the second is not read at all.
            ["reviews", [long, `reviews ${long}`], "reviews"],
            ["review", [long, `reviews ${long}`], "reviews"],
            ["reviews", [long, `${long} reviews`], ""],
            ["reviews", [edged, "review tern reviews terns"], ""],
            ["terns", [edged, "review tern reviews terns"], "terns"],
            // A word that starts none of its own is passed over; and where
            // no run of them says the rest in order, the first one's is
            // shown.
            ["sleep zzz", suspend, "sleep"], ["zzz sleep", suspend, "sleep"],
            ["sleep zzz hib", suspend, "sleep hibernate"], ["hib sl", suspend, "hibernate"],
            ["zzz", suspend, ""]];
        for (const [typed, [name, keywords], want] of echoes) {
            const said = Fuzzy.saidAs(typed, name, keywords);
            if (said !== want)
                failures.push(`"${typed}" over "${name}" said ${quoted(said)} after its name, `
                    + `not ${quoted(want)}`);
        }

        // A text kept ready is made once while it reads the same, and
        // matches as one made afresh does.
        const once = Fuzzy.kept("Open a terminal");
        if (Fuzzy.kept("Open a terminal") !== once || Fuzzy.kept("Open a window") === once)
            failures.push("a text kept ready was made again, or kept for another");
        if (Fuzzy.match(once, Fuzzy.words("open term"), false).score
            !== Fuzzy.match(Fuzzy.prepare("Open a terminal"), Fuzzy.words("open term"), false).score)
            failures.push("a text kept ready matched otherwise than one made afresh");

        // How long a query takes, against the least any search could: one
        // look for its first word in each thing. A machine busy with other
        // work slows both alike, so the ratio holds where a time in
        // milliseconds wouldn't, and it still catches the matcher growing
        // slower in kind. On a laptop at rest a query over this list, the
        // size of a desktop's main search, takes about 0.1 ms, three looks'
        // worth, against the 8.3 ms of a frame at 120 Hz, since matching
        // by words is a look for each word and a sum. Every query is
        // typed a letter at a time, as a person types it, each searching
        // the whole list, though the launcher narrows the last results as a
        // query grows; over a list three times the size too. The fastest of
        // five batches counts. How fast the engine runs the matcher differs
        // from one process to the next by as much as half, which no batch
        // within one can even out, so a matcher too slow exits 2 and the
        // check runs it again in a fresh process (checks.nix); a ranking
        // that's wrong exits 1 and is never run again. At rest it's 3.6 to
        // 4.3 times (2026-10-29, one core alone or shared with a busy loop),
        // and a machine loaded past its cores raises it to 5, since the
        // matcher's allocations share caches and memory the floor's plain
        // look hardly uses; a matcher grown slower in kind costs a multiple,
        // which 6 still catches.
        const most = 6;
        const many = things.concat(
            names.map(n => Fuzzy.prepare(n + " again")),
            names.map(n => Fuzzy.prepare("another " + n)));
        const typed = Object.keys(firsts)
            .reduce((all, q) => all.concat(Array.from(q, (_, i) => q.slice(0, i + 1))), []);
        const rounds = 4;
        const timed = work => {
            const started = Date.now();
            for (let r = 0; r < rounds; r++)
                for (const query of typed)
                    work(query);
            return (Date.now() - started) / (rounds * typed.length);
        };
        const slow = [];
        for (const list of [things, many]) {
            let each = Infinity;
            let floor = Infinity;
            for (let batch = 0; batch < 5; batch++) {
                floor = Math.min(floor, timed(query => {
                    const first = Fuzzy.words(query)[0];
                    let seen = 0;
                    for (const item of list)
                        if (item.folded.indexOf(first) >= 0)
                            seen++;
                    return seen;
                }));
                each = Math.min(each, timed(query => rank(list, query)));
            }
            const times = each / Math.max(floor, 0.001);
            console.warn(`${typed.length} queries over ${list.length} things: `
                + `${each.toFixed(3)} ms each, ${times.toFixed(1)} times the least a search could take`);
            if (times > most)
                slow.push(`a query over ${list.length} things took ${times.toFixed(1)} times `
                    + `the least a search could, more than ${most}`);
        }

        // A text still asked for stays kept however many others come and
        // go, as a row shown is among a desktop's changing names: forgotten
        // with them all at once, every collection made everything ready
        // again on the same key. After the timings, so the texts made here
        // don't weigh on them.
        const others = 25000;
        const asking = 500;
        for (let at = 0; at < others; at += 1) {
            Fuzzy.kept(`another name ${at}`);
            if (at % asking === 0 && Fuzzy.kept("Open a terminal") !== once) {
                failures.push(`a text still asked for was made again after ${at} others`);
                break;
            }
        }

        // A kept text is found again at once however many are kept, against
        // the least finding it could take, a look in an object by its text.
        // The last kept are the ones a table that looks through them all
        // finds last: kept in a Map, Qt's engine compared each with every
        // text before it, 89 times the least, while by name it's 1.1 to
        // 1.5 times (2026-10-30).
        const fewest = 20;
        const recent = Array.from({ length: 1000 }, (_, at) => `another name ${others - 1 - at}`);
        const looked = Object.create(null);
        for (const text of recent)
            looked[text] = true;
        const finding = work => {
            const started = Date.now();
            for (let r = 0; r < 50; r++)
                for (const text of recent)
                    work(text);
            return Date.now() - started;
        };
        let found = Infinity;
        let least = Infinity;
        for (let batch = 0; batch < 5; batch++) {
            least = Math.min(least, finding(text => looked[String(text)]));
            found = Math.min(found, finding(text => Fuzzy.kept(text)));
        }
        const keptTimes = found / Math.max(least, 1);
        console.warn(`finding a kept text again: ${keptTimes.toFixed(1)} times `
            + "the least it could take");
        if (keptTimes > fewest)
            slow.push(`finding a kept text again took ${keptTimes.toFixed(1)} times the least, `
                + `more than ${fewest}`);

        // The letters a match brings forward are washed as runs, letters
        // side by side run together, so a word found is one find.
        const ran = JSON.stringify(Fuzzy.runs(
            Fuzzy.match(Fuzzy.prepare("Open a terminal"), Fuzzy.words("op term"), true)
                .positions));
        if (ran !== "[[0,2],[7,11]]" || JSON.stringify(Fuzzy.runs([])) !== "[]")
            failures.push(`"op term" in "Open a terminal" ran as ${ran}, not [[0,2],[7,11]]`);

        // A row's letters to wash are worked out only for the rows drawn,
        // as each is drawn or what's typed changes, but even every row of
        // a 400-row list keeps inside half a key's 4 ms (docs/design.md):
        // each match with its letters, then its runs. The fastest of five
        // batches counts, and too slow exits 2, to be run again in a fresh
        // process, as the timings above are.
        const rows = Array.from({ length: 400 },
            (_, at) => Fuzzy.prepare(`${names[at % names.length]} ${at}`));
        const washQuery = Fuzzy.words("fo wi");
        let washing = Infinity;
        for (let batch = 0; batch < 5; batch++) {
            const started = Date.now();
            for (let r = 0; r < 10; r++)
                for (const row of rows)
                    Fuzzy.runs(Fuzzy.match(row, washQuery, true).positions ?? []);
            washing = Math.min(washing, (Date.now() - started) / 10);
        }
        console.warn(`the letters to wash in 400 rows: ${washing.toFixed(2)} ms`);
        if (washing > 4)
            slow.push(`the letters to wash in 400 rows took ${washing.toFixed(2)} ms, more than 4`);

        // Every text against every query scores and marks as fuzzy.json
        // says, the cases the daemons' own matcher is held to too
        // (modules/ready-rows/src/fuzzy.rs), so the launcher and a daemon
        // answering its search find and rank alike. A text a query's list
        // leaves out misses. Each is asked as the launcher asks as well,
        // its letters and word starts tested first, and scores the same.
        const request = new XMLHttpRequest();
        request.open("GET", Qt.resolvedUrl("fuzzy.json"), false);
        request.send();
        const cases = JSON.parse(request.responseText);
        const shared = cases.texts.map(text => Fuzzy.prepare(text));
        for (const query in cases.found) {
            const said = {};
            for (const [at, score, positions] of cases.found[query])
                said[at] = JSON.stringify([score, positions]);
            shared.forEach((item, at) => {
                const got = Fuzzy.match(item, Fuzzy.words(query), true);
                const reads = got.score >= 0 ? JSON.stringify([got.score, got.positions]) : "none";
                if (reads !== (said[at] ?? "none"))
                    failures.push(`"${query}" in "${cases.texts[at]}" gave ${reads}, `
                        + `where fuzzy.json says ${said[at] ?? "none"}`);
                const quick = Fuzzy.match(item, Fuzzy.words(query), false).score;
                if (quick !== got.score)
                    failures.push(`"${query}" in "${cases.texts[at]}" scored ${quick} with its`
                        + ` word starts tested first, and ${got.score} without`);
            });
        }

        // Said as warnings, since Qt keeps ordinary logging quiet.
        for (const failure of failures.concat(slow))
            console.warn(failure);
        const asked = Object.keys(firsts).length + nothing.length + Object.keys(atMost).length + 9
            + afterMark.length + unseen.length + 1
            + Object.keys(cases.found).length + echoes.length;
        console.warn(failures.length > 0 ? `${failures.length} of ${asked} went wrong`
            : slow.length > 0 ? `${slow.length} of ${asked} too slow in this process`
            : `all ${asked} held`);
        Qt.exit(failures.length > 0 ? 1 : slow.length > 0 ? 2 : 0);
    }
}
