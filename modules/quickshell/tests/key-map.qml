// Drives the launcher's Shortcuts (modules/quickshell/launcher/KeyMap.qml)
// through Quickshell itself, over an account's own shortcuts, Neovim's and
// pi's among them, with niri stood in for: its top is the layers, pi's named
// Agents and found by that name alone, each a place saying its count at its
// right, nothing after its name, and its groups in its drawer; a layer holds its groups, then what no group takes; typing finds a
// group by its name before every chord it starts, flat, at the top and
// inside a layer, a group found from the top saying its layer, and one
// found further down saying the group holding it; a group can hold
// groups, Code's each a dozen or fewer; and the window the launcher opened
// over, as the launcher says it as Shortcuts opens, puts its program's
// layers first, its own chord opening on the first of them, until the
// launcher closes; a program's desktop entry holds its own layer, one run
// in the terminal, as Neovim, btop or the portal is, by its entry rather
// than its window; a terminal the portal runs in leads with the portal's layer,
// and Shortcuts kept shut is drawn again over one; and a key that sends
// its own modifiers, as the Copilot key does, is said as the one key. It
// exits 0 once every case holds, and otherwise 1, saying which case didn't.
import qs
import Quickshell
import QtQuick
import "launcher"
import "launcher/KeyGroups.js" as KeyGroups

ShellRoot {
    id: root

    function expect(what, holds, said) {
        if (!holds)
            throw new Error(`${what}: ${said}`);
    }

    function names(rows) {
        return rows.map(row => row.name);
    }

    // A row of a level by its name.
    function row(rows, name) {
        return rows.find(one => one.name === name) ?? null;
    }

    KeyMap {
        id: map

        launcher: opener
    }

    // The launcher, as far as Shortcuts asks it: whether it's open, and the
    // window it opened over, which each case sets before Shortcuts opens.
    QtObject {
        id: opener

        property bool open: true
        property var under: null

        function cameFrom() {
            return under;
        }
    }

    // Shortcuts opened over a window, or over none, as the launcher opens it.
    function over(appId, title) {
        opener.under = appId === null ? null : { app_id: appId, title: title };
        map.opened();
    }

    Component.onCompleted: Qt.callLater(run)

    function run() {
        try {
            const top = map.everything();
            expect("the layers", names(top).join(", ")
                === "Desktop, Terminal, Neovim, Agents, Processes, Ostiole, Picture Viewer, Markdown Reader, Document Viewer, Player, Browser, Mail, Calendar, Meet, Docs, Sheets, Slides, Drive, GitHub, Slack, Passwords, Picture Editor, Drawing Editor, Music",
                names(top).join(", "));
            const desktop = top[0];
            // Counted as rows: two chords for one act are one.
            const binds = KeyGroups.merged("desktop", Shortcuts.layers[0].binds).length;
            // A place: nothing after its name, its count at its right, and
            // its groups for its drawer (VKCF3Z, dae7fb67).
            expect("the desktop's count and its groups", desktop.side === String(binds)
                && desktop.count === ""
                && desktop.heldNames.slice(0, 3).join(", ") === "Windows, Columns, Workspaces",
                `${desktop.count}|${desktop.heldNames} ${desktop.side}`);
            // The touchscreen's swipes are the desktop's: one doing what a
            // chord does is that chord's row, the swipe in words in its
            // drawer, its note saying only where (VKCF3Z, 358703a5), and
            // found by "swipe".
            const below = map.all.filter(one => one.name === "Go to the workspace below"
                && String(one.key).startsWith("shortcut:desktop:"));
            expect("a swipe joins its chord's row", below.length === 1
                && below[0].note === "on this desktop", below.map(one => one.note).join("; "));
            // Every chord's drawer says a little more than its line: its
            // keys, every other way to do it, where it works and what it
            // runs (docs/design.md, Every row says a little more beside it).
            const facts = one => (typeof one.drawer === "function" ? one.drawer().facts : [])
                .map(fact => fact.label).join(", ");
            expect("a chord's drawer says its keys and each other way, one a line",
                facts(below[0]).startsWith("Keys, Also, ") && !facts(below[0]).includes("Works"),
                facts(below[0]));
            // As its row draws them, and its eyebrow says where it works, so
            // Works is there only where it narrows that (VKCF3Z, 358703a5).
            const plate = below[0].drawer();
            const values = plate.facts.map(fact => fact.value);
            expect("a chord's drawer writes its keys as its row does",
                / \+ /u.test(values[0]) && !/\S\+/u.test(values.join(" "))
                    && values.includes("3 fingers up"), values.join(" | "));
            expect("a desktop chord's eyebrow says where",
                plate.eyebrow === "on this desktop \u00b7 shortcut", plate.eyebrow);
            // Seen together, the row and its drawer spell the place one way
            // (Y2YBTS's review of #3659): each reads it from the words.
            const spelled = map.all.filter(one => String(one.key).startsWith("shortcut:")
                && !one.verbs && typeof one.drawer === "function"
                && !one.drawer().eyebrow.startsWith(String(one.note).split(", ")[0]));
            expect("a chord's row and drawer name its place alike", spelled.length === 0,
                spelled.slice(0, 3).map(one => `${one.note} / ${one.drawer().eyebrow}`).join("; "));
            const undrawn = map.all.filter(one => !one.verbs && facts(one) === "");
            expect("every chord has a drawer", undrawn.length === 0,
                names(undrawn.slice(0, 3)).join(", "));
            const processes = map.all.find(one => String(one.key).startsWith("shortcut:btop:"));
            expect("a program's chord works in it, by its name",
                (processes?.note ?? "").startsWith("in Processes")
                    && processes.drawer().eyebrow === "in Processes \u00b7 shortcut",
                processes?.note ?? "none");
            expect("a swipe found by its word", map.search("swipe below").rows
                .some(one => one.name === "Go to the workspace below"),
                names(map.search("swipe below").rows.slice(0, 3)).join(", "));
            const swiped = map.spelled([{ text: "4", written: "4 fingers down" }, { text: "x" }]);
            expect("a swipe in words", swiped === "4 fingers down", swiped);
            // A chord doing one thing in several places is one row.
            const total = Shortcuts.layers.reduce((all, layer) => all
                + KeyGroups.merged(layer.name, layer.binds).length, 0);
            expect("home counts every chord", map.counted() === String(total).replace(
                /\B(?=(\d{3})+(?!\d))/g, ","), map.counted());
            // A second chord for one act is said in the first's note.
            const spelt = map.spelled([{ text: "Super" }, { text: "L" }, { text: "g", after: true }]);
            expect("a chord as words", spelt === "Super+L g", spelt);
            // The Copilot key, which sends its own Shift and Super, is said
            // as the one key pressed.
            const copilot = Shortcuts.layers[0].binds.find(bind => bind.keys
                === "super+shift+xf86touchpadoff");
            const pressed = map.spelled(copilot?.chord);
            expect("the Copilot key as one key", pressed === "Copilot", pressed);
            // And no two rows read alike: one act in one place is one row.
            const read = map.all.map(one => `${one.name} (${one.note})`);
            const twice = read.filter((one, at) => read.indexOf(one) !== at);
            expect("no two rows read alike", twice.length === 0, twice.join("; "));

            expect("Agents found by its name", map.search("agents").rows[0].name === "Agents",
                names(map.search("agents").rows.slice(0, 3)).join(", "));
            expect("and never by the program's name", map.search("pi").rows.every(one =>
                one.name !== "Agents"), names(map.search("pi").rows.slice(0, 3)).join(", "));
            expect("Agents not by a letter", map.search("p").rows.every(one => one.name
                !== "Agents"), "found");

            const work = map.search("work").rows;
            expect("a group before its chords", work[0].name === "Workspaces"
                && work.some(one => one.name === "Go to workspace 3"),
                names(work.slice(0, 3)).join(", "));
            const tabs = map.search("tabs").rows.filter(one => one.name === "Tabs");
            expect("a group from the top says what holds it",
                tabs.map(one => one.count).join(", ") === "Terminal, Files, Browser",
                tabs.map(one => one.count).join(", "));
            expect("a chord at the top, flat", map.search("open a terminal").rows[0].name
                === "Open a terminal", map.search("open a terminal").rows[0].name);

            const inside = desktop.from;
            expect("the desktop's groups", names(inside.everything()).slice(0, 3).join(", ")
                === "Windows, Columns, Workspaces", names(inside.everything()).join(", "));
            const there = inside.search("work").rows;
            expect("a group inside a layer before its chords", there[0].name === "Workspaces"
                && there.some(one => one.name === "Go to workspace 3")
                && there.every(one => !String(one.key).startsWith("shortcut:neovim")),
                names(there.slice(0, 3)).join(", "));
            const workspaces = row(inside.everything(), "Workspaces");
            expect("a big group holds groups, then what none takes",
                names(workspaces.verbs()).join(", ") === "Focus, The Column, The Window, "
                + "Above and Below, Move the workspace up, Move the workspace down, "
                + "Show every workspace, Stop showing every workspace",
                names(workspaces.verbs()).join(", "));
            const going = row(workspaces.verbs(), "Focus");
            expect("a group holds its chords", going.verbs().some(one => one.name
                === "Go to workspace 3") && going.verbs().every(one => !one.verbs),
                names(going.verbs()).join(", "));
            expect("a group's chords found inside it", workspaces.from.search("3").rows.some(
                one => one.name === "Go to workspace 3"), "not found");

            const neovim = top[2];
            const code = row(neovim.verbs(), "Code");
            expect("Code in groups of a dozen or fewer", code.verbs().every(one => one.verbs
                && Number(one.side) <= 12) && names(code.verbs()).slice(0, 2).join(", ")
                === "Definitions and Calls, Hints and Fixes", names(code.verbs()).join(", "));
            // Windows, Columns, Workspaces and Screens each have Focus, so
            // each found from above says what holds it.
            const holders = rows => rows.filter(one => one.name === "Focus")
                .map(one => one.count).sort().join(", ");
            const focus = "Columns, Screens, Windows, Workspaces";
            expect("a group found from the top says what holds it",
                holders(map.search("focus").rows) === focus, holders(map.search("focus").rows));
            expect("and found inside its layer",
                holders(desktop.from.search("focus").rows) === focus,
                holders(desktop.from.search("focus").rows));
            // Reacting in a pull request, an issue or a review's thread is
            // one row, saying all three.
            const reacting = map.search("react with a heart").rows.filter(one => one.name
                === "React with a heart");
            expect("one chord in several places, one row", reacting.length === 1
                && reacting[0].note.endsWith("a pull request or a review's thread"),
                reacting.map(one => one.note).join(" | "));
            const own = row(neovim.from.search("code").rows, "Code");
            expect("a level's own group found inside it holds its groups",
                own !== null && own.count === ""
                && own.heldNames.join(", ") === code.heldNames.join(", ")
                && code.heldNames[0] === "Definitions and Calls",
                own ? `${own.count}|${own.heldNames}` : "not found");
            const github = row(neovim.verbs(), "GitHub");
            expect("a group holding groups", names(github.verbs()).slice(0, 4).join(", ")
                === "Issues, People and Labels, Comments, Reactions",
                names(github.verbs()).join(", "));
            const pulls = row(neovim.verbs(), "Changes");
            expect("changes, by what they hold", names(pulls.verbs()).slice(0, 4)
                .join(", ") === "Finding Changes, The Change, Merging, Checks",
                names(pulls.verbs()).join(", "));
            const held = top[1].verbs();
            const loose = held.findIndex(one => !one.verbs);
            expect("what no group takes, after the groups", loose > 0
                && held.slice(loose).every(one => !one.verbs), names(held).join(", "));

            // Over Neovim in the terminal, its layers lead, and the chord
            // opens on Neovim's, its row saying it's that window's; over
            // pi, Agents; over nothing, the desktop, and nothing to open on.
            // Each is what the launcher says it opened over, read as
            // Shortcuts opens (KeyMap.qml's opened).
            over("kitty", "\u{1F4DD} notes.md");
            expect("over Neovim, its layers first", names(map.everything()).join(", ")
                === "Neovim, Terminal, Desktop, Agents, Processes, Ostiole, Picture Viewer, Markdown Reader, Document Viewer, Player, Browser, Mail, Calendar, Meet, Docs, Sheets, Slides, Drive, GitHub, Slack, Passwords, Picture Editor, Drawing Editor, Music",
                names(map.everything()).join(", "));
            const lead = map.leading();
            expect("the chord opens on Neovim's", lead !== null && lead.name === "Neovim"
                && lead.verbs().some(one => one.name === "Code") && lead.note !== "",
                lead ? `${lead.name} ${lead.note}` : "nothing");
            expect("its chords searched first", String(map.all[0].key)
                .startsWith("shortcut:neovim:"), map.all[0].key);
            // A program's own layer, by its desktop entry: Neovim's,
            // btop's and the portal's, though their windows are the
            // terminal's, a window's own by its app id, and the desktop's
            // for one with none; Neovim's, btop's and the portal's layer
            // rows say whose they are. The portal's is read here over
            // Neovim, so its row holds its keys with no portal open.
            for (const entry of [["nvim", "neovim"], ["btop", "btop"], ["portal", "portal"],
                ["kitty", "terminal"],
                ["swayimg", "swayimg"], ["google-chrome", "chrome"], ["slack", "slack"],
                ["virt-manager", "desktop"]])
                expect(`${entry[0]}'s own layer`, map.ofProgram(entry[0]) === entry[1],
                    map.ofProgram(entry[0]));
            const neovimKeys = map.layerOf("nvim");
            expect("nvim holds Neovim's keys", neovimKeys !== null && neovimKeys.layer === "neovim",
                neovimKeys ? neovimKeys.layer : "nothing");
            const btopKeys = map.layerOf("btop");
            expect("btop holds its own keys", btopKeys !== null && btopKeys.layer === "btop",
                btopKeys ? btopKeys.layer : "nothing");
            // The portal's row holds what the portal's own file of keys
            // groups them as (modules/portal/keys.toml), by its entry, with
            // no title read: Neovim's window is the one in front here.
            const portalKeys = map.layerOf("portal");
            const portalHeld = portalKeys ? names(portalKeys.verbs()).join(", ") : "nothing";
            const portalGroups = "Cells, Moving, Scrolling, Searching, Selecting, Copying, "
                + "Finder, Command Line";
            expect("portal holds the portal's keys by its entry, in their groups",
                portalKeys !== null && portalKeys.layer === "portal"
                && portalHeld === portalGroups, portalHeld);
            over("kitty", "\u03C0 - core.nix");
            expect("over pi, Agents first", names(map.everything()).slice(0, 3).join(", ")
                === "Agents, Terminal, Desktop", names(map.everything()).join(", "));
            over("kitty", "btop");
            expect("over btop, Processes first", names(map.everything()).slice(0, 3).join(", ")
                === "Processes, Terminal, Desktop", names(map.everything()).join(", "));
            // A terminal the portal runs in, by the theme's mark opening its
            // title, has the portal's keys first though its cell runs pi,
            // whose letter follows the mark; and its chords say where
            // they work.
            over("kitty", `${Theme.glyph.portal} \u03C0 - core.nix`);
            expect("over the portal, Ostiole first", names(map.everything()).slice(0, 3).join(", ")
                === "Ostiole, Terminal, Desktop", names(map.everything()).join(", "));
            const portals = map.all.find(one => String(one.key).startsWith("shortcut:portal:"));
            expect("the portal's chord works in it, by its name",
                (portals?.note ?? "").startsWith("in the ostiole"), portals?.note ?? "none");
            // Kept shut, Shortcuts follows the same reading of a window,
            // so it's drawn again over a portal where pi's terminal was.
            const kept = title => map.keptOver({ app_id: "kitty", title: title });
            const keptBoth = [kept(`${Theme.glyph.portal} \u03C0 - core.nix`),
                kept("\u03C0 - core.nix")].join("; ");
            expect("kept shut, it follows the portal's layers apart from pi's",
                keptBoth === "portal terminal desktop; pi terminal desktop", keptBoth);
            over("kitty", "~");
            expect("over the terminal, its own", map.leading().name === "Terminal"
                && names(map.everything())[1] === "Desktop", names(map.everything()).join(", "));
            // Opened again over the terminal, it leads with the same layers,
            // so none of them is made again.
            const layered = map.ranked;
            const chords = map.all;
            over("kitty", "notes");
            expect("opened over the terminal again, its layers kept",
                map.ranked === layered && map.all === chords, names(map.everything()).join(", "));
            // Each of these after the terminal led, so a window read wrong
            // would leave it leading. A program in a window of its own with
            // keys of its own leads with them, then the desktop's.
            over("swayimg", "holiday.jpg");
            expect("over the picture viewer, its own", map.leading()?.name === "Picture Viewer"
                && names(map.everything())[1] === "Desktop", names(map.everything()).join(", "));
            over("reader", "README.md");
            expect("over the markdown reader, its own", map.leading()?.name === "Markdown Reader"
                && names(map.everything())[1] === "Desktop", names(map.everything()).join(", "));
            over("org.pwmt.zathura", "paper.pdf");
            expect("over the document viewer, its own", map.leading()?.name === "Document Viewer"
                && names(map.everything())[1] === "Desktop", names(map.everything()).join(", "));
            over("mpv", "holiday.mkv - mpv");
            expect("over the player, its own", map.leading()?.name === "Player"
                && names(map.everything())[1] === "Desktop", names(map.everything()).join(", "));
            // Chrome's own window and one it opens for a site are the browser's.
            over("google-chrome", "New Tab - Google Chrome");
            expect("over the browser, its own", map.leading()?.name === "Browser"
                && names(map.everything())[1] === "Desktop", names(map.everything()).join(", "));
            over("kitty", "~");
            // One of Google's programs leads with its own keys, then the
            // browser's, in a window of its own or in a tab.
            over("chrome-calendar.google.com__calendar_r-Default", "Calendar");
            expect("over Calendar's window, its own, then the browser's",
                names(map.everything()).slice(0, 3).join(", ") === "Calendar, Browser, Desktop",
                names(map.everything()).join(", "));
            over("google-chrome", "Notes - Google Docs - Google Chrome");
            expect("over a Docs tab, its own, then the browser's",
                names(map.everything()).slice(0, 3).join(", ") === "Docs, Browser, Desktop",
                names(map.everything()).join(", "));
            // Mail says what it needs to work, leading or not, and on its page.
            over("chrome-mail.google.com__-Default", "Inbox - joel@example.com - Gmail");
            const mail = map.everything()[0];
            const needs = "works once Gmail's keyboard shortcuts are on";
            expect("leading, Mail says what it needs", mail.name === "Mail" && mail.note === needs,
                `${mail.name}: ${mail.note}`);
            expect("and on its page", mail.standing() === needs, mail.standing());
            over("kitty", "~");
            const placed = map.everything().find(row => row.name === "Mail");
            expect("not leading, still", placed.note === needs, placed.note);
            const mailKeys = map.layerOf("google-mail");
            expect("Mail holds its keys", mailKeys !== null && mailKeys.layer === "google-mail",
                mailKeys ? mailKeys.layer : "nothing");
            over("slack", "general (Channel) - Slack");
            expect("over Slack, its own", map.leading()?.name === "Slack"
                && names(map.everything())[1] === "Desktop", names(map.everything()).join(", "));
            over("gimp", "[Untitled]-1.0 (RGB color 8-bit gamma integer, GIMP built-in sRGB, 1 layer) 1920x1080 - GIMP");
            expect("over GIMP, its own", map.leading()?.name === "Picture Editor"
                && names(map.everything())[1] === "Desktop", names(map.everything()).join(", "));
            over("org.inkscape.Inkscape", "drawing.svg - Inkscape");
            expect("over Inkscape, its own", map.leading()?.name === "Drawing Editor"
                && names(map.everything())[1] === "Desktop", names(map.everything()).join(", "));
            over("spotify", "Spotify Premium");
            expect("over Spotify, its own", map.leading()?.name === "Music"
                && names(map.everything())[1] === "Desktop", names(map.everything()).join(", "));
            over("com.onepassword.OnePassword", "1Password");
            expect("over 1Password, its own", map.leading()?.name === "Passwords"
                && names(map.everything())[1] === "Desktop", names(map.everything()).join(", "));
            over("virt-manager", "");
            expect("over another program, the desktop's", map.leading() === null
                && names(map.everything())[0] === "Desktop", names(map.everything()).join(", "));
            over("kitty", "~");
            over(null, "");
            expect("no window, the desktop first", names(map.everything())[0] === "Desktop"
                && map.leading() === null, names(map.everything()).join(", "));
            // What it opened over is that opening's alone: closed, the
            // desktop leads again.
            over("kitty", "~");
            opener.open = false;
            expect("closed, the desktop's again", map.leading() === null
                && names(map.everything())[0] === "Desktop", names(map.everything()).join(", "));
            opener.open = true;
            // With no launcher open to close, as the shell warms, it's over
            // a window only while what's given runs, though that throws.
            opener.open = false;
            const ledOver = [];
            map.whileOver({ app_id: "kitty", title: "~" },
                () => ledOver.push(map.leading()?.name ?? ""));
            ledOver.push(map.leading()?.name ?? "");
            try {
                map.whileOver({ app_id: "kitty", title: "~" }, () => {
                    ledOver.push(map.leading()?.name ?? "");
                    throw new Error("planted");
                });
            } catch (planted) {
                ledOver.push(planted.message);
            }
            ledOver.push(map.leading()?.name ?? "", names(map.everything())[0]);
            opener.open = true;
            expect("over a window only while what's given runs, the desktop's after, though"
                + " it threw",
                ledOver.join(" | ") === "Terminal |  | Terminal | planted |  | Desktop",
                ledOver.join(" | "));

            const lock = map.search("lock the screen").rows[0];
            lock.run();
            expect("a desktop shortcut runs", Niri.spawned.join(" ") === "qs ipc call lock lock",
                Niri.spawned.join(" "));
            Qt.callLater(() => Qt.exit(0));
        } catch (error) {
            console.warn(`FAIL ${error.message}`);
            Qt.callLater(() => Qt.exit(1));
        }
    }
}